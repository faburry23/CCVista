//! Test runs found in Bash commands: framework, counts, failing names; the list of runs
//! is the trend.

use std::collections::HashMap;

use serde::Serialize;

use super::testruns::{TestRun, background_ok, detect, launched, outcome};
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
    /// the exit status alone says it.
    pub ok: bool,
    /// The command failed (when no summary was found, this is all there is).
    pub is_error: bool,
    /// Milliseconds the command took.
    pub duration_ms: Option<u64>,
}

/// The tests slice.
#[derive(Debug, Default, Serialize)]
pub struct Tests {
    runs: Vec<RunEntry>,
    #[serde(skip)]
    pending: HashMap<String, (String, &'static str)>,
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
                    self.pending
                        .insert(c.id.clone(), (super::first_line(command), framework));
                }
                Vec::new()
            }
            EventBody::ToolResult(r) => {
                let Some((command, framework)) = self.pending.remove(&r.tool_use_id) else {
                    return Vec::new();
                };
                if let Some(task) = launched(r) {
                    // nothing has run to its end: the run is listed when it has
                    let waiting = Waiting {
                        call_id: r.tool_use_id.clone(),
                        command,
                        framework,
                        started: event.ts.clone(),
                    };
                    self.background.insert(task, waiting);
                    return Vec::new();
                }
                let outcome = outcome(framework, r);
                let run = outcome.run;
                let entry = RunEntry {
                    call_id: r.tool_use_id.clone(),
                    turn: event.turn,
                    seq: event.seq,
                    command,
                    ok: outcome.ok,
                    run,
                    is_error: r.is_error,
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
                    ok,
                    is_error: !ok,
                    duration_ms: duration_ms(w.started.as_deref(), event.ts.as_deref()),
                };
                self.runs.push(entry.clone());
                vec![upsert(Self::NAME, &entry.call_id, &entry)]
            }
            _ => Vec::new(),
        }
    }
}
