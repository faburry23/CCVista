//! One line per turn: prompt, start, end, duration, and counts of commands, edits,
//! errors, files, the last test run, findings and an estimated cost (port of the
//! reference's `turnstats.py`).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use super::cost::{Rates, TokenSums};
use super::diff::{diffs_for, is_file_change};
use super::status::{CallStatus, result_status};
use super::testruns::{detect, launched, outcome, status_speaks};
use super::{Delta, Slice, upsert};
use crate::adapter::claude::time::{duration_ms, parse_ms};
use crate::model::{Event, EventBody, ToolCall};

/// Characters of a prompt the slice keeps: it goes out with every change of its turn,
/// and the messages pane has the whole text (review STA-6).
pub const PROMPT_MAX: usize = 8 * 1024;
/// Characters of the one-line preview.
pub const PREVIEW_MAX: usize = 300;

/// At most `max` characters: when there were more, the first `max - 1` and "…".
fn cut(text: &str, max: usize) -> String {
    if text.char_indices().nth(max).is_none() {
        return text.to_string();
    }
    let end = text
        .char_indices()
        .nth(max - 1)
        .map_or(text.len(), |(i, _)| i);
    format!("{}…", &text[..end])
}

/// How far a model's price per token moves before the turns are costed again: half a
/// percent. Every `cost-state` line gives a slightly different price (a running average),
/// and each one sent every turn again, prompt and all.
pub const REPRICE_SHARE: f64 = 0.005;

/// Tools counted as edits.
pub const EDIT_TOOLS: [&str; 4] = ["Edit", "Write", "MultiEdit", "NotebookEdit"];

/// The numbers of one turn.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TurnStats {
    /// The turn number, from 1.
    pub turn: u32,
    /// The prompt as typed, its first [`PROMPT_MAX`] characters.
    pub prompt: String,
    /// The prompt on one line, its first [`PREVIEW_MAX`] characters.
    pub preview: String,
    /// The prompt's timestamp.
    pub start: Option<String>,
    /// The timestamp of the turn's latest call, result or answer.
    pub end: Option<String>,
    /// Milliseconds from start to end.
    pub duration_ms: Option<u64>,
    /// Bash commands.
    pub commands: u32,
    /// Bash commands that failed (a denial or interruption is not a failure).
    pub failed: u32,
    /// Edits and writes.
    pub edits: u32,
    /// Other tool calls.
    pub tools: u32,
    /// Results that were errors.
    pub errors: u32,
    /// Calls without a result yet.
    pub running: u32,
    /// Lines added and removed per file.
    pub files: BTreeMap<String, [u64; 2]>,
    /// The last test run: "12 passed", "3 failed", "ran" or "failed" (no counts), or
    /// "result not known".
    pub tests: Option<String>,
    /// The last test run passed. `None` with `tests` set: it ran and nobody knows (no
    /// summary, and a pipe or `|| true` hid the runner's exit status).
    pub tests_ok: Option<bool>,
    /// AskUserQuestion calls.
    pub questions: u32,
    /// Output tokens.
    pub output_tokens: u64,
    /// Findings about this turn.
    pub flags: u32,
    /// Estimated cost in US dollars at the session's own rates (none before the first
    /// saved total, and none while the turn has tokens of a model the saved total has no
    /// price for).
    pub cost_usd: Option<f64>,
    #[serde(skip)]
    usage: TokenSums,
}

/// Every turn.
#[derive(Debug, Default, Serialize)]
pub struct Turns {
    turns: BTreeMap<u32, TurnStats>,
    /// The prices the turns are costed at: those of the first saved total, replaced by
    /// a later one's when one of them moved by [`REPRICE_SHARE`].
    #[serde(skip)]
    rates: Option<Rates>,
    #[serde(skip)]
    calls: HashMap<String, (ToolCall, u32)>,
}

impl Turns {
    /// The numbers of one turn.
    pub fn get(&self, turn: u32) -> Option<&TurnStats> {
        self.turns.get(&turn)
    }

    /// Every turn, oldest first.
    pub fn all(&self) -> impl Iterator<Item = &TurnStats> {
        self.turns.values()
    }

    /// Calls kept while they wait for their result (tests).
    pub fn pending(&self) -> usize {
        self.calls.len()
    }

    fn current(&self) -> Option<u32> {
        self.turns.keys().next_back().copied()
    }

    /// A new saved total: the turns whose cost it changed. None while every model's
    /// price stays within [`REPRICE_SHARE`] of the one in use.
    fn reprice(&mut self, newer: Rates) -> Vec<u32> {
        if self
            .rates
            .as_ref()
            .is_some_and(|r| !r.moved(&newer, REPRICE_SHARE))
        {
            return Vec::new();
        }
        let mut out = Vec::new();
        for t in self.turns.values_mut() {
            let cost = newer.turn_cost(&t.usage);
            if cost != t.cost_usd {
                t.cost_usd = cost;
                out.push(t.turn);
            }
        }
        self.rates = Some(newer);
        out
    }

    fn result(&mut self, event: &Event, r: &crate::model::ToolResult) -> Option<u32> {
        let (call, turn) = self.calls.remove(&r.tool_use_id)?;
        let t = self.turns.get_mut(&turn)?;
        t.running = t.running.saturating_sub(1);
        if r.is_error {
            t.errors += 1;
            t.failed +=
                u32::from(call.name == "Bash" && result_status(Some(r)) == CallStatus::Error);
        } else if is_file_change(&call, Some(r)) {
            for d in diffs_for(&call, Some(r)) {
                let f = t.files.entry(normalize(&d.path)).or_default();
                f[0] += d.added();
                f[1] += d.removed();
            }
        }
        let command = call
            .input
            .get("command")
            .and_then(|c| c.as_str())
            .unwrap_or("");
        // a run sent to the background has no result yet: it says nothing about the tests
        let ran = call.name == "Bash" && launched(r).is_none();
        if let Some(framework) = detect(command).filter(|_| ran) {
            let outcome = outcome(framework, r, status_speaks(command));
            (t.tests_ok, t.tests) = (outcome.ok, Some(outcome.label()));
        }
        extend_end(t, event);
        Some(turn)
    }

    fn other(&mut self, event: &Event, turn: u32) -> Option<u32> {
        let t = self.turns.get_mut(&turn)?;
        match &event.body {
            EventBody::ToolCall(c) => {
                match c.name.as_str() {
                    "Bash" => t.commands += 1,
                    n if EDIT_TOOLS.contains(&n) => t.edits += 1,
                    _ => t.tools += 1,
                }
                t.questions += u32::from(c.name == "AskUserQuestion");
                t.running += 1;
                // the input only where a result needs it: file counts, test runs
                let kept = if c.name == "Bash" || EDIT_TOOLS.contains(&c.name.as_str()) {
                    c.clone()
                } else {
                    super::slim(c)
                };
                self.calls.insert(c.id.clone(), (kept, turn));
            }
            EventBody::Usage(u) => {
                t.usage.add(u);
                t.output_tokens = t.output_tokens.saturating_add(u.output);
            }
            EventBody::AssistantText(_) => {}
            _ => return None,
        }
        extend_end(t, event);
        Some(turn)
    }
}

fn extend_end(t: &mut TurnStats, event: &Event) {
    let counts = matches!(
        event.body,
        EventBody::ToolCall(_) | EventBody::ToolResult(_) | EventBody::AssistantText(_)
    );
    // a line written late with an older time never moves the end back
    let earlier = |ts: &str| {
        let old = t.end.as_deref().and_then(parse_ms);
        parse_ms(ts).zip(old).is_some_and(|(new, old)| new < old)
    };
    if counts && event.ts.as_deref().is_some_and(|ts| !earlier(ts)) {
        t.end = event.ts.clone();
        t.duration_ms = duration_ms(t.start.as_deref(), t.end.as_deref());
    }
}

/// A path with `.` and `..` parts resolved, as the reference's `os.path.normpath`, and
/// with `/` between its parts ([`crate::paths::slash`]).
pub fn normalize(path: &str) -> String {
    let path = &crate::paths::slash(path);
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if absolute => {}
            p => parts.push(p),
        }
    }
    let joined = parts.join("/");
    match (absolute, joined.is_empty()) {
        (true, _) => format!("/{joined}"),
        (false, true) => ".".into(),
        (false, false) => joined,
    }
}

impl Turns {
    /// Take one event in; the turns it changed, in the order their deltas go out.
    fn take(&mut self, event: &Event) -> Vec<u32> {
        let changed = match &event.body {
            EventBody::UserPrompt(p) => {
                // a call of an earlier turn with no result yet never will run on: the calls
                // slice marks it stale (review STA-11)
                let mut out = Vec::new();
                self.calls
                    .retain(|_, (_, t)| super::still_pending(*t, event.turn));
                for t in self.turns.values_mut().filter(|t| t.running > 0) {
                    t.running = 0;
                    out.push(t.turn);
                }
                let stats = TurnStats {
                    turn: event.turn,
                    prompt: cut(&p.text, PROMPT_MAX),
                    preview: cut(&super::prompt_preview(&p.text), PREVIEW_MAX),
                    start: event.ts.clone(),
                    ..TurnStats::default()
                };
                self.turns.insert(event.turn, stats);
                out.push(event.turn);
                return out;
            }
            EventBody::CostState(c) => {
                return self.reprice(Rates::of(c));
            }
            EventBody::ToolResult(r) => self.result(event, r),
            EventBody::Finding(f) if f.text == crate::model::AWAITING_APPROVAL => None,
            EventBody::Finding(_) => {
                let turn = Some(event.turn)
                    .filter(|t| self.turns.contains_key(t))
                    .or(self.current());
                turn.and_then(|n| self.turns.get_mut(&n).map(|t| t.flags += 1).map(|_| n))
            }
            _ => self.current().and_then(|turn| self.other(event, turn)),
        };
        let Some(turn) = changed else {
            return Vec::new();
        };
        if matches!(event.body, EventBody::Usage(_))
            && let Some(rates) = &self.rates
            && let Some(t) = self.turns.get_mut(&turn)
        {
            t.cost_usd = rates.turn_cost(&t.usage);
        }
        vec![turn]
    }
}

impl Slice for Turns {
    const NAME: &'static str = "turns";

    fn apply(&mut self, event: &Event) -> Vec<Delta> {
        self.take(event)
            .into_iter()
            .filter_map(|n| self.turns.get(&n).map(|t| upsert(Self::NAME, n, t)))
            .collect()
    }

    /// The same change with no delta built: each one carries its turn's prompt.
    fn absorb(&mut self, event: &Event) {
        self.take(event);
    }
}
