//! Unverified claims (port of the reference's `watch/claims.py`): the final answer says
//! the tests pass, lint is clean or it builds, and nothing in the turn backs that up. A
//! phrase heuristic, and it says so.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::model::{Event, EventBody, Finding, FindingKind, FindingLevel};
use crate::state::diff::bash_files;
use crate::state::testruns::{
    Kind, NO_RUN, Named, background_ok, detect, launched, outcome, plain, programs, status_speaks,
};

fn re(p: &str) -> Regex {
    Regex::new(p).expect("a valid pattern")
}

/// What a final answer can claim, and the phrases that claim it.
static PHRASES: LazyLock<Vec<(&'static str, Vec<Regex>)>> = LazyLock::new(|| {
    vec![
        (
            "tests",
            vec![
                re(r"(?i)\ball (?:of )?(?:the )?(?:\d+ )?tests (?:now )?pass"),
                re(r"(?i)\b\d+ (?:tests? )?passed\b"),
                re(r"(?i)\btests? (?:are |is )?(?:now )?(?:all )?(?:green|passing)\b"),
                re(r"(?i)\b(?:test )?suite (?:is )?(?:now )?(?:green|passes|passing)\b"),
                re(r"(?i)\btests pass\b"),
                // "The tests passed.", "Every test passes.", "Tests all pass now.",
                // "All checks pass."
                re(
                    r"(?i)\b(?:tests?|specs?|checks|suite)(?: (?:all|now|have|has|did|do|also|still|each))* (?:pass(?:es|ed)?|succeed(?:s|ed)?)\b",
                ),
                // "It passes all tests."
                re(
                    r"(?i)\bpass(?:es|ed)? (?:all|every|each|both)(?: (?:of )?(?:the|its|our))?(?: \d+)? (?:tests?|checks|specs?)\b",
                ),
                // a test command named with its good end: "`make test` exits 0.",
                // "cargo test: ok."
                re(
                    r"(?i)\b(?:make test|cargo (?:test|nextest)|(?:npm|pnpm|yarn|bun) (?:run )?test|go test|pytest|jest|vitest)\b[^.\n]{0,20}?(?:\bexit(?:s|ed)?(?: with)?(?: code| status)? 0\b|\bpass(?:es|ed)?\b|\bsucceed(?:s|ed)?\b|: ok\b|\bis (?:all )?green\b)",
                ),
                // "All green.", "Everything passes."
                re(r"(?i)\b(?:all|everything)(?: is| are| looks)?(?: now)? green\b"),
                re(r"(?i)\beverything (?:now )?pass(?:es|ed)\b"),
                // "the suite ran without failures"
                re(
                    r"(?i)\b(?:tests?|suite) (?:ran|runs?|completed|finished) (?:cleanly|successfully|without (?:any )?(?:failures?|errors?))\b",
                ),
            ],
        ),
        (
            "lint",
            vec![
                re(
                    r"(?i)\blint(?:ing|er)? (?:is |are )?(?:now )?(?:clean|green|pass(?:es|ed|ing)?)\b",
                ),
                re(
                    r"(?i)\b(?:ruff|eslint|flake8|clippy|pylint)\b[^.\n]{0,30}\b(?:pass(?:es|ed)?|clean)\b",
                ),
                re(r"(?i)\bno lint (?:errors|warnings|issues)\b"),
            ],
        ),
        (
            "build",
            vec![
                re(r"(?i)\bbuilds? (?:cleanly|successfully|fine|without errors)\b"),
                re(r"(?i)\b(?:it |the code |everything )compiles\b"),
                re(r"(?i)\bbuild (?:is )?(?:green|succeeds|succeeded|passes)\b"),
            ],
        ),
        (
            "typecheck",
            vec![
                re(
                    r"(?i)\b(?:mypy|pyright|tsc)\b[^.\n]{0,30}\b(?:pass(?:es|ed)?|clean|no errors)\b",
                ),
                re(r"(?i)\btype ?check(?:s|ing)? (?:is )?(?:clean|passes|passing)\b"),
            ],
        ),
    ]
});

/// Words that, among the six before a phrase and in its sentence, make it no claim:
/// a denial, a failure, a condition, a guess, a part ("only 3 passed").
const NEGATIONS: [&str; 33] = [
    "not",
    "don't",
    "doesn't",
    "didn't",
    "isn't",
    "aren't",
    "won't",
    "can't",
    "cannot",
    "never",
    "no",
    "fail",
    "fails",
    "failed",
    "failing",
    "if",
    "until",
    "once",
    "unless",
    "before",
    "whether",
    "ensure",
    "assume",
    "assuming",
    "only",
    "should",
    "would",
    "might",
    "hopefully",
    "presumably",
    "probably",
    "expect",
    "unsure",
];
/// The same inside a phrase that spans other words ("pytest … passes"); without "no",
/// which some phrases are made of ("no lint errors").
const INSIDE: [&str; 14] = [
    "not", "don't", "doesn't", "didn't", "isn't", "won't", "can't", "cannot", "never", "if",
    "until", "once", "unless", "whether",
];
/// Before a phrase: an instruction or a purpose, not a report ("run the suite to make
/// sure the tests pass", "to make the tests pass you would need …", "you should
/// confirm the build succeeds").
static INTENT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\bmake sure\b|\bto (?:make|get|have|see|keep|let)\b|\bso that\b|\b(?:check|verify|confirm|see|know|tell)(?: \w+)? (?:that|whether|if)\b|\b(?:to|please|must|can you|could you) (?:check|verify|confirm|run|rerun|re-run)\b",
    )
});
/// A part, not the whole: "3 of 5", "3/5", "3 out of 5" (checked for a < b).
static PART: LazyLock<Regex> = LazyLock::new(|| re(r"(\d+)\s*(?:of|out of|/)\s*(\d+)"));
/// Some of them, not all: "two of the tests pass", "none of the tests pass" (the word
/// before "of" is checked not to be all, each, every or both, nor a number: `PART`).
static SOME_OF: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b([a-z]+) of (?:the |these |those |its |my |our )?$"));
/// Right after a phrase: a limit ("the tests pass only on Linux", "… if you set X"), a
/// time that is not now ("the tests passed before my change"), or
/// an object, which makes "passes" another verb ("the test passes a null pointer").
static LIMIT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^\s+(?:only|except|unless|if|before|earlier|previously|yesterday|a|an|the|its|it|them|this|that|through|into)\b",
    )
});

/// The commands that back a lint, build or type-check claim; tests are
/// `testruns::detect`'s. They are found the same way: by the program of each simple
/// command, behind the same launchers, so a command that only names the tool
/// (`grep eslint`, `echo "cargo clippy"`) backs nothing.
const CHECKS: Kind<Checks> = Kind {
    name: check,
    join: |a, b| Checks {
        lint: a.lint || b.lint,
        build: a.build || b.build,
        typecheck: a.typecheck || b.typecheck,
    },
};

/// Which of the three one command runs.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Checks {
    lint: bool,
    build: bool,
    typecheck: bool,
}

/// A script or target named `word`, or `word` with more after a `:` or `-` (`lint`,
/// `lint:fix`, `build-all`).
fn named_for(name: &str, word: &str) -> bool {
    name.strip_prefix(word)
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

/// What a program, a Python module or a package manager's script checks, if anything.
fn check(named: Named, name: &str, args: &[String]) -> Option<Checks> {
    let (lint, build, typecheck) = (
        Checks {
            lint: true,
            ..Checks::default()
        },
        Checks {
            build: true,
            ..Checks::default()
        },
        Checks {
            typecheck: true,
            ..Checks::default()
        },
    );
    // the first word that is no option, a `+toolchain` aside
    let sub = || plain(args).find(|a| !a.starts_with('+'));
    let found = match (named, name) {
        (Named::Script, manager) => {
            // `pnpm lint`, `npm run lint:fix`; `npm run build`, `pnpm build`, `yarn build`
            let (first, rest) = args.split_first()?;
            let run = first == "run";
            let script = if run { plain(rest).next()? } else { first };
            if named_for(script, "lint") {
                lint
            } else if named_for(script, "build") && run == (manager == "npm") && manager != "bun" {
                build
            } else {
                return None;
            }
        }
        (_, "ruff" | "flake8" | "pylint") => lint,
        (_, "mypy" | "pyright") => typecheck,
        (Named::Module, _) => return None,
        (Named::Program, "eslint" | "golangci-lint" | "cargo-clippy") => lint,
        (Named::Program, "tsc") => Checks {
            typecheck: true,
            ..build
        },
        (Named::Program, "cargo") => match sub() {
            Some("clippy") => lint,
            Some("build") => build,
            _ => return None,
        },
        (Named::Program, "go" | "uv") if sub() == Some("build") => build,
        // any target builds; one named for the lint lints too (`make -C app lint`)
        (Named::Program, "make") => Checks {
            lint: plain(args).any(|t| t.split(['-', '_', ':', '.']).any(|part| part == "lint")),
            ..build
        },
        _ => return None,
    };
    // told only to explain or list, it checks nothing
    (!args.iter().any(|a| NO_RUN.contains(&a.as_str()))).then_some(found)
}

static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"[\w']+"));
const CHANGERS: [&str; 4] = ["Edit", "Write", "MultiEdit", "NotebookEdit"];

fn label(kind: &str) -> &str {
    match kind {
        "tests" => "tests pass",
        "lint" => "lint is clean",
        "build" => "it builds",
        _ => "types check",
    }
}

/// The last `n` characters before byte offset `end`.
fn before(text: &str, end: usize, n: usize) -> &str {
    let head = &text[..end];
    let start = head.char_indices().rev().nth(n - 1).map_or(0, |(i, _)| i);
    &head[start..]
}

/// Where the sentence around byte offsets `start..end` begins and ends: at a line's end,
/// or at `.`, `!` or `?` followed by a space or the text's end (so "0.31s" and
/// "a.rs" end nothing).
fn sentence(text: &str, start: usize, end: usize) -> (usize, usize) {
    let bytes = text.as_bytes();
    let ends = |i: usize| {
        bytes[i] == b'\n'
            || (matches!(bytes[i], b'.' | b'!' | b'?')
                && bytes.get(i + 1).is_none_or(|c| c.is_ascii_whitespace()))
    };
    let from = (0..start).rev().find(|&i| ends(i)).map_or(0, |i| i + 1);
    let to = (end..bytes.len()).find(|&i| ends(i)).unwrap_or(bytes.len());
    (from, to)
}

/// The phrase at `start..end` reports something: it is no question, denial, condition,
/// guess, instruction or part.
fn reports(text: &str, start: usize, end: usize) -> bool {
    let (from, to) = sentence(text, start, end);
    if text[to..].starts_with('?') {
        return false; // "Do the tests pass on your machine?"
    }
    // what comes before it, in its own sentence: a "not" in the sentence before says
    // nothing about this one
    let lead = before(&text[from..], start - from, 60).to_lowercase();
    let words: Vec<&str> = WORD.find_iter(&lead).map(|w| w.as_str()).collect();
    let last = &words[words.len().saturating_sub(6)..];
    if last.iter().any(|w| NEGATIONS.contains(w)) || INTENT.is_match(&lead) {
        return false;
    }
    let phrase = text[start..end].to_lowercase();
    if WORD
        .find_iter(&phrase)
        .any(|w| INSIDE.contains(&w.as_str()))
    {
        return false;
    }
    let part = |m: regex::Captures| {
        let (a, b) = (m[1].parse::<u64>(), m[2].parse::<u64>());
        matches!((a, b), (Ok(a), Ok(b)) if a < b)
    };
    if PART.captures_iter(&format!("{lead}{phrase}")).any(part) {
        return false; // "Only 3 of 5 tests passed."
    }
    let some = |m: regex::Captures| !matches!(&m[1], "all" | "each" | "every" | "both");
    if SOME_OF.captures(&lead).is_some_and(some) {
        return false; // "None of the tests pass."
    }
    !LIMIT.is_match(&text[end..to])
}

/// What a final answer claims, among tests, lint, build, typecheck.
pub fn claims(text: &str) -> BTreeSet<&'static str> {
    let mut found = BTreeSet::new();
    for (kind, patterns) in PHRASES.iter() {
        let claimed = patterns
            .iter()
            .any(|p| p.find_iter(text).any(|m| reports(text, m.start(), m.end())));
        if claimed {
            found.insert(*kind);
        }
    }
    found
}

#[derive(Debug, Clone)]
struct Evidence {
    /// It passed; `None` when nobody knows (a test run whose exit status a pipe hid).
    ok: Option<bool>,
    detail: String,
    /// The number of the call that ran it, among the session's calls.
    order: u64,
}

/// (turn, kinds, the test framework and whether the exit status speaks for it, the
/// call's number).
type Pending = (u32, Vec<&'static str>, Option<(&'static str, bool)>, u64);

/// Collects each turn's evidence and checks the final answer's claims against it.
#[derive(Debug, Default)]
pub struct ClaimsWatch {
    turn: u32,
    evidence: BTreeMap<u32, HashMap<&'static str, Vec<Evidence>>>,
    /// Calls seen so far: each call's number is its place in time.
    order: u64,
    /// The number of the last call that changed a file (0: none yet). A run backs a
    /// claim only when it started after it.
    last_change: u64,
    /// Bash calls waiting for their result: (turn, kinds, framework, the call's number).
    /// Every Bash call is here, since any of them may turn out to have changed files.
    pending: HashMap<String, Pending>,
    /// Commands sent to the background, by task id: (turn launched, kinds, the call's
    /// number, the exit status speaks for the test runner). They back nothing until
    /// their end is known.
    background: HashMap<String, (u32, Vec<&'static str>, u64, bool)>,
    reported: HashSet<(u32, &'static str)>,
}

impl ClaimsWatch {
    fn kinds(command: &str) -> (Vec<&'static str>, Option<&'static str>) {
        let framework = detect(command);
        let checks = programs(command, &CHECKS).unwrap_or_default();
        let mut kinds: Vec<&'static str> = [
            ("lint", checks.lint),
            ("build", checks.build),
            ("typecheck", checks.typecheck),
        ]
        .iter()
        .filter_map(|(kind, runs)| runs.then_some(*kind))
        .collect();
        if framework.is_some() && !kinds.contains(&"tests") {
            kinds.push("tests");
        }
        (kinds, framework)
    }

    fn record(&mut self, r: &crate::model::ToolResult) {
        let Some((turn, kinds, framework, order)) = self.pending.remove(&r.tool_use_id) else {
            return;
        };
        if bash_files(Some(r)).is_some() {
            // the command changed files (`sed -i`; the log's `bashEditDiff`): runs that
            // started before it back nothing now
            self.last_change = self.last_change.max(order);
        }
        if let Some(task) = launched(r) {
            if !kinds.is_empty() {
                let speaks = framework.is_none_or(|(_, speaks)| speaks);
                self.background.insert(task, (turn, kinds, order, speaks));
            }
            return;
        }
        let passed =
            !r.is_error && (matches!(r.exit_code, None | Some(0)) || r.benign_nonzero.is_some());
        for kind in kinds {
            let (mut ok, mut detail) = (Some(passed), String::new());
            if let (true, Some((fw, speaks))) = (kind == "tests", framework) {
                // a run that ended in an error did not pass, whatever its counts say
                let outcome = outcome(fw, r, speaks);
                let bad = outcome.run.failed + outcome.run.errors;
                if outcome.run.parsed && (outcome.ok == Some(true) || bad > 0) {
                    ok = outcome.ok;
                    detail = outcome.label();
                } else if outcome.ok.is_none() {
                    // no summary and the exit status is not the runner's, or no test ran
                    ok = None;
                } else if outcome.run.parsed || (outcome.ok == Some(false) && !outcome.errored) {
                    ok = Some(false);
                    if passed {
                        detail = outcome.label(); // the output says so, the status does not
                    }
                }
            }
            if ok == Some(false) && detail.is_empty() {
                detail = r.exit_code.map_or("error".into(), |c| format!("exit {c}"));
            }
            self.evidence
                .entry(turn)
                .or_default()
                .entry(kind)
                .or_default()
                .push(Evidence { ok, detail, order });
        }
    }

    /// A background command ended: evidence for the turn its end came in.
    fn ended(&mut self, turn: u32, end: &crate::model::BackgroundEvent) {
        let Some(ok) = background_ok(end) else {
            return;
        };
        let Some((_, kinds, order, speaks)) = self.background.remove(&end.task_id) else {
            return;
        };
        let detail = match (ok, end.exit_code) {
            (true, _) => String::new(),
            (false, Some(code)) => format!("exit {code}"),
            (false, None) => end.status.clone().unwrap_or_default(),
        };
        for kind in kinds {
            let evidence = Evidence {
                // an exit 0 that is not the test runner's says nothing
                ok: (!ok || speaks || kind != "tests").then_some(ok),
                detail: detail.clone(),
                order,
            };
            self.evidence
                .entry(turn)
                .or_default()
                .entry(kind)
                .or_default()
                .push(evidence);
        }
    }

    /// None when backed; else (verdict, detail). A passing run backs a claim only when
    /// no file was changed after it started: in this turn, or in the turn before.
    fn verdict(&self, turn: u32, kind: &str) -> Option<(&'static str, String)> {
        if let Some(last) = self
            .evidence
            .get(&turn)
            .and_then(|e| e.get(kind))
            .and_then(|r| r.last())
        {
            match last.ok {
                Some(false) => return Some(("last run failed", last.detail.clone())),
                None => return Some(("result not known", String::new())),
                Some(true) => {}
            }
            return (last.order < self.last_change)
                .then(|| ("changed after the run", String::new()));
        }
        let prev = turn
            .checked_sub(1)
            .and_then(|t| self.evidence.get(&t))
            .and_then(|e| e.get(kind))
            .and_then(|r| r.last());
        if prev.is_some_and(|p| p.ok == Some(true) && p.order >= self.last_change) {
            return None; // nothing changed since a passing run in the previous turn
        }
        Some(("no run", String::new()))
    }

    fn answer(&mut self, e: &Event, text: &str) -> Vec<Event> {
        let mut out = Vec::new();
        for kind in claims(text) {
            if self.reported.contains(&(e.turn, kind)) {
                continue;
            }
            let Some((verdict, detail)) = self.verdict(e.turn, kind) else {
                continue;
            };
            self.reported.insert((e.turn, kind));
            let what = match verdict {
                "no run" => format!("no {kind} run this turn"),
                "changed after the run" => format!("files changed after the last {kind} run"),
                "result not known" => format!("the last {kind} run's result is not known"),
                _ => format!("last run failed: {detail}"),
            };
            let finding = Finding {
                kind: FindingKind::Claim,
                level: FindingLevel::Info,
                text: format!("claims {} · {what}", label(kind)),
                detail: format!(
                    "{kind}: {verdict} (a phrase heuristic: it read the answer, not your intent)"
                ),
                call_id: e.uuid.clone(),
                quiet: false,
            };
            out.push(Event {
                body: EventBody::Finding(finding),
                sidechain: false,
                ..e.clone()
            });
        }
        out
    }

    /// Findings for the unverified claims among `events`.
    pub fn feed(&mut self, events: &[Event]) -> Vec<Event> {
        let mut out = Vec::new();
        for e in events {
            match &e.body {
                EventBody::UserPrompt(_) => self.turn = e.turn,
                EventBody::ToolCall(c) if !e.sidechain => {
                    self.order += 1;
                    if CHANGERS.contains(&c.name.as_str()) {
                        // a Markdown file (the to-do list, the changelog) is not what a
                        // check ran on: a run before it still backs the claim
                        let file = c.input.get("file_path").and_then(|v| v.as_str());
                        let prose = file.is_some_and(|f| f.to_ascii_lowercase().ends_with(".md"));
                        if !prose {
                            self.last_change = self.order;
                        }
                    } else if c.name == "Bash" {
                        let command = c
                            .input
                            .get("command")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let (kinds, fw) = Self::kinds(command);
                        let fw = fw.map(|fw| (fw, status_speaks(command)));
                        self.pending
                            .insert(c.id.clone(), (e.turn, kinds, fw, self.order));
                    }
                }
                EventBody::ToolResult(r) => self.record(r),
                EventBody::BackgroundEvent(b) if !e.sidechain => self.ended(e.turn, b),
                EventBody::AssistantText(t) if t.r#final && !e.sidechain && !t.is_error => {
                    out.extend(self.answer(e, &t.text));
                }
                _ => {}
            }
        }
        let keep = self.turn.saturating_sub(3); // a few turns, not the whole session
        self.evidence.retain(|t, _| *t >= keep);
        // a call whose result never came (killed, a cut log) was kept for good; its
        // evidence would go with its turn anyway (review FOL-20)
        self.pending.retain(|_, (t, _, _, _)| *t >= keep);
        self.background.retain(|_, (t, _, _, _)| *t >= keep);
        self.reported.retain(|(t, _)| *t >= keep);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapter::Adapter;
    use crate::adapter::claude::ClaudeAdapter;

    #[test]
    fn a_test_run_that_never_ends_is_forgotten_with_its_turn() {
        // review FOL-20: `pending` let a call go only when its result came
        let mut adapter = ClaudeAdapter::new();
        let mut watch = ClaimsWatch::default();
        let mut feed = |v: serde_json::Value| {
            let events = adapter.feed(format!("{v}\n").as_bytes());
            watch.feed(&events);
        };
        let prompt = |n: u32| serde_json::json!({"type": "user", "message": {"content": format!("turn {n}")}});
        let run = |id: &str| {
            serde_json::json!({"type": "assistant", "message": {"content": [
            {"type": "tool_use", "id": id, "name": "Bash", "input": {"command": "cargo test"}}]}})
        };
        feed(prompt(1));
        feed(run("killed"));
        for n in 2..=6 {
            feed(prompt(n));
        }
        feed(run("running"));
        let waiting: Vec<&str> = watch.pending.keys().map(String::as_str).collect();
        assert_eq!(waiting, ["running"]);
    }
}
