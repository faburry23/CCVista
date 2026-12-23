//! Test runs found in Bash commands: framework, counts, failing names; the list of runs
//! is the trend.

use std::collections::HashMap;

use serde::Serialize;

use super::testruns::{TestRun, background_ok, detect, launched, outcome, status_speaks};
use super::{Delta, Slice, upsert};
use crate::adapter::claude::time::duration_ms;
use crate::model::{Event, EventBody};

/// One test run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunEntry {
    /// The Bash call that ran it.
    pub call_id: String,
    /// The turn.
    pub turn: u32,
    /// The result's log line.
    pub seq: u64,
    /// The command's first line.
    pub command: String,
    /// The summary read from the output.
    #[serde(flatten)]
    pub run: TestRun,
    /// It passed: the command did not end in an error and its summary, when one was
    /// found (`parsed`), shows nothing failed. Without a summary there are no counts and
    /// the exit status alone says it; when a pipe or a `|| true` hides the runner's
    /// status too, nobody knows: `None` (`null`).
    pub ok: Option<bool>,
    /// The command failed (when no summary was found, this is all there is).
    pub is_error: bool,
    /// The command's exit status, when the log gives one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// Milliseconds the command took.
    pub duration_ms: Option<u64>,
}

/// The tests slice.
#[derive(Debug, Default, Serialize)]
pub struct Tests {
    runs: Vec<RunEntry>,
    /// Test calls waiting for their result: (the command's first line, framework, the
    /// exit status speaks for the runner).
    #[serde(skip)]
    pending: HashMap<String, (String, &'static str, bool)>,
    /// Runs sent to the background, by task id: listed when their end is known.
    #[serde(skip)]
    background: HashMap<String, Waiting>,
}

/// A test command running in the background.
#[derive(Debug)]
struct Waiting {
    call_id: String,
    command: String,
    framework: &'static str,
    /// The exit status speaks for the runner.
    speaks: bool,
    started: Option<String>,
}

impl Tests {
    /// Every run, oldest first.
    pub fn all(&self) -> &[RunEntry] {
        &self.runs
    }
}

impl Slice for Tests {
    const NAME: &'static str = "tests";

    fn apply(&mut self, event: &Event) -> Vec<Delta> {
        match &event.body {
            EventBody::ToolCall(c) if c.name == "Bash" => {
                let command = c
                    .input
                    .get("command")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if let Some(framework) = detect(command) {
                    let waiting = (
                        super::first_line(command),
                        framework,
                        status_speaks(command),
                    );
                    self.pending.insert(c.id.clone(), waiting);
                }
                Vec::new()
            }
            EventBody::ToolResult(r) => {
                let Some((command, framework, speaks)) = self.pending.remove(&r.tool_use_id) else {
                    return Vec::new();
                };
                if let Some(task) = launched(r) {
                    // nothing has run to its end: the run is listed when it has
                    let waiting = Waiting {
                        call_id: r.tool_use_id.clone(),
                        command,
                        framework,
                        speaks,
                        started: event.ts.clone(),
                    };
                    self.background.insert(task, waiting);
                    return Vec::new();
                }
                let outcome = outcome(framework, r, speaks);
                let run = outcome.run;
                let entry = RunEntry {
                    call_id: r.tool_use_id.clone(),
                    turn: event.turn,
                    seq: event.seq,
                    command,
                    ok: outcome.ok,
                    run,
                    is_error: r.is_error,
                    exit_code: r.exit_code,
                    duration_ms: r.duration_ms,
                };
                self.runs.push(entry.clone());
                vec![upsert(Self::NAME, &entry.call_id, &entry)]
            }
            EventBody::BackgroundEvent(b) => {
                let Some(ok) = background_ok(b) else {
                    return Vec::new();
                };
                let Some(w) = self.background.remove(&b.task_id) else {
                    return Vec::new();
                };
                // the notification carries no output: the exit status is all there is
                let entry = RunEntry {
                    call_id: w.call_id,
                    turn: event.turn,
                    seq: event.seq,
                    command: w.command,
                    run: TestRun {
                        framework: w.framework.to_string(),
                        ..TestRun::default()
                    },
                    // an exit 0 that is not the runner's says nothing
                    ok: (!ok || w.speaks).then_some(ok),
                    is_error: !ok,
                    exit_code: b.exit_code,
                    duration_ms: duration_ms(w.started.as_deref(), event.ts.as_deref()),
                };
                self.runs.push(entry.clone());
                vec![upsert(Self::NAME, &entry.call_id, &entry)]
            }
            _ => Vec::new(),
        }
    }
}
