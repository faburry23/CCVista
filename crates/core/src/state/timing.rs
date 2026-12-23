//! Where each turn's time went: tools by kind, the model (the rest), and the wait for
//! the next prompt (port of the reference's `timing.py` and timeline pane).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use super::{Delta, Slice, upsert};
use crate::adapter::claude::time::parse_ms;
use crate::model::{Event, EventBody};

/// A longer gap before the next prompt is a break, not waiting.
pub const WAIT_CAP_MS: u64 = 30 * 60 * 1000;

/// The kind of time a tool takes.
pub fn tool_kind(tool: &str) -> &'static str {
    match tool {
        "Bash" => "bash",
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => "edit",
        "Read" | "Grep" | "Glob" => "read",
        "WebFetch" | "WebSearch" => "web",
        _ => "other",
    }
}

/// One turn's time.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TurnTime {
    /// The turn.
    pub turn: u32,
    /// Milliseconds since 1970 of the prompt.
    pub start_ms: i64,
    /// Milliseconds since 1970 of the turn's last event.
    pub end_ms: i64,
    /// Milliseconds per kind: `model`, `bash`, `edit`, `read`, `web`, `other`.
    pub by_kind: BTreeMap<String, u64>,
    /// Milliseconds from the turn's end to the next prompt (capped at 30 minutes).
    pub waiting_ms: u64,
    /// Per kind, the time at least one call of that kind ran.
    #[serde(skip)]
    tools: BTreeMap<String, Spans>,
    /// The time at least one call of any kind ran.
    #[serde(skip)]
    busy: Spans,
}

/// Stretches of time, apart from each other and in order, and their length in all:
/// calls that ran side by side count the time once.
#[derive(Debug, Clone, Default, PartialEq)]
struct Spans {
    spans: Vec<(i64, i64)>,
    ms: u64,
}

impl Spans {
    /// Add the stretch from `from` to `to`; what it shares with those kept counts once.
    fn add(&mut self, mut from: i64, mut to: i64) {
        if to <= from {
            return;
        }
        // the usual case: after everything kept
        if self.spans.last().is_none_or(|last| last.1 < from) {
            self.spans.push((from, to));
            self.ms += (to - from) as u64;
            return;
        }
        let mut merged = 0;
        self.spans.retain(|&(a, b)| {
            let apart = b < from || a > to;
            if !apart {
                from = from.min(a);
                to = to.max(b);
                merged += (b - a) as u64;
            }
            apart
        });
        let at = self.spans.partition_point(|s| s.0 < from);
        self.spans.insert(at, (from, to));
        self.ms = self.ms - merged + (to - from) as u64;
    }
}

impl TurnTime {
    /// A call of `kind` ran from `from` to `to` in this turn.
    fn ran(&mut self, kind: &str, from: i64, to: i64) {
        self.tools
            .entry(kind.to_string())
            .or_default()
            .add(from, to);
        self.busy.add(from, to);
    }

    /// Each kind's own time (two kinds side by side each keep theirs), and for the
    /// model the turn's length less the time any tool ran: calls in parallel were
    /// added up, 20 s of bash in a turn of 12 s, and the model had none.
    fn refresh(&mut self) {
        let total = (self.end_ms - self.start_ms).max(0) as u64;
        self.by_kind = self
            .tools
            .iter()
            .map(|(kind, spans)| (kind.clone(), spans.ms))
            .collect();
        self.by_kind
            .insert("model".into(), total.saturating_sub(self.busy.ms));
    }
}

/// The timing slice.
#[derive(Debug, Default, Serialize)]
pub struct Timing {
    turns: BTreeMap<u32, TurnTime>,
    /// The calls running: their kind, when they started, and the turn that made them.
    #[serde(skip)]
    calls: HashMap<String, (&'static str, i64, u32)>,
}

impl Timing {
    /// One turn's time.
    pub fn get(&self, turn: u32) -> Option<&TurnTime> {
        self.turns.get(&turn)
    }
}

impl Slice for Timing {
    const NAME: &'static str = "timing";

    fn apply(&mut self, event: &Event) -> Vec<Delta> {
        let Some(t) = event.ts.as_deref().and_then(parse_ms) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if matches!(event.body, EventBody::UserPrompt(_)) {
            // a prompt queued while a call runs starts a turn before the call's result:
            // the call is kept, and its time is split between the two turns when the
            // result comes (issue 38: the calls were forgotten here and the rest was
            // counted as the model's). A call two turns back never gets its result
            // (review STA-12)
            self.calls
                .retain(|_, (_, _, turn)| super::still_pending(*turn, event.turn));
            if let Some(last) = self.turns.values_mut().next_back() {
                last.waiting_ms = ((t - last.end_ms).max(0) as u64).min(WAIT_CAP_MS);
                out.push(upsert(Self::NAME, last.turn, &*last));
            }
            let turn = TurnTime {
                turn: event.turn,
                start_ms: t,
                end_ms: t,
                ..TurnTime::default()
            };
            out.push(upsert(Self::NAME, event.turn, &turn));
            self.turns.insert(event.turn, turn);
            return out;
        }
        let Some((now, begun)) = self
            .turns
            .values()
            .next_back()
            .map(|c| (c.turn, c.start_ms))
        else {
            return out;
        };
        // (kind, the time from here on is the current turn's)
        let mut ended = None;
        match &event.body {
            EventBody::ToolCall(c) => {
                self.calls
                    .insert(c.id.clone(), (tool_kind(&c.name), t, event.turn));
            }
            EventBody::ToolResult(r) => {
                if let Some((kind, start, turn)) = self.calls.remove(&r.tool_use_id) {
                    // the call of a turn before this one (a prompt came while it ran):
                    // its time up to that turn's end is that turn's, the time since the
                    // prompt this one's. Given only now, with the result: a call whose
                    // result never comes adds no time (issue 39: it was given the time
                    // up to its turn's end at the prompt, so the tools' sum passed the
                    // turn's length and the model had none)
                    let before = (turn != now).then(|| self.turns.get_mut(&turn)).flatten();
                    ended = Some((kind, if before.is_some() { begun } else { start }));
                    if let Some(old) = before {
                        old.ran(kind, start, old.end_ms);
                        old.refresh();
                        out.push(upsert(Self::NAME, old.turn, &*old));
                    }
                }
            }
            _ => {}
        }
        let Some(cur) = self.turns.values_mut().next_back() else {
            return out;
        };
        cur.end_ms = cur.end_ms.max(t);
        if let Some((kind, from)) = ended {
            cur.ran(kind, from, t);
        }
        cur.refresh();
        out.push(upsert(Self::NAME, cur.turn, &*cur));
        out
    }
}
