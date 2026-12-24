//! Derived state: one module per slice, driven by fixtures; snapshots with insta.

mod common;

#[path = "state/background.rs"]
mod background;
#[path = "state/calls.rs"]
mod calls;
#[path = "state/context.rs"]
mod context;
#[path = "state/cost.rs"]
mod cost;
#[path = "state/diffs.rs"]
mod diffs;
#[path = "state/errors.rs"]
mod errors;
#[path = "state/files.rs"]
mod files;
#[path = "state/findings.rs"]
mod findings;
#[path = "state/git.rs"]
mod git;
#[path = "state/questions.rs"]
mod questions;
#[path = "state/tests.rs"]
mod tests;
#[path = "state/timing.rs"]
mod timing;
#[path = "state/todos.rs"]
mod todos;
#[path = "state/turns.rs"]
mod turns;
#[path = "state/web.rs"]
mod web;

use ccvista_core::model::Event;
use ccvista_core::state::{Delta, State};

/// The state after every event of a fixture, and the deltas it produced.
pub fn state_of(fixture: &str) -> (State, Vec<Delta>, Vec<Event>) {
    let (_, events) = common::parse(fixture);
    state_of_events(events)
}

/// The state after these events.
pub fn state_of_events(events: Vec<Event>) -> (State, Vec<Delta>, Vec<Event>) {
    let mut state = State::default();
    let deltas = state.apply_all(&events);
    (state, deltas, events)
}

/// The events of log lines given as JSON values.
pub fn events_of(lines: Vec<serde_json::Value>) -> Vec<Event> {
    let mut adapter = ccvista_core::adapter::claude::ClaudeAdapter::new();
    lines
        .into_iter()
        .flat_map(|l| common::feed_json(&mut adapter, l))
        .collect()
}

/// Made-up log lines for tests that need exact times and token counts.
pub mod made_up {
    use serde_json::{Value, json};

    /// The model of the made-up answers.
    pub const M: &str = "claude-opus-5-5";

    /// A log time: `secs` seconds after 10:00:00.
    pub fn ts(secs: u64) -> String {
        format!(
            "2026-12-01T{:02}:{:02}:{:02}.000Z",
            10 + secs / 3600,
            (secs / 60) % 60,
            secs % 60
        )
    }

    pub fn prompt(at: u64, text: &str) -> Value {
        json!({"type": "user", "timestamp": ts(at), "uuid": format!("u{at}"),
               "message": {"role": "user", "content": text}})
    }

    pub fn usage(input: u64, output: u64) -> Value {
        json!({"input_tokens": input, "output_tokens": output,
               "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0})
    }

    /// One assistant line: block `index` of message `msg`.
    pub fn asst(at: u64, msg: &str, index: u64, model: &str, u: Value, block: Value) -> Value {
        let stop = if block["type"] == "tool_use" {
            "tool_use"
        } else {
            "end_turn"
        };
        json!({"type": "assistant", "timestamp": ts(at), "uuid": format!("a{at}-{msg}-{index}"),
               "apiBlockIndex": index,
               "message": {"id": msg, "model": model, "role": "assistant", "stop_reason": stop,
                           "usage": u, "content": [block]}})
    }

    pub fn bash(id: &str, command: &str) -> Value {
        json!({"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command}})
    }

    pub fn text(t: &str) -> Value {
        json!({"type": "text", "text": t})
    }

    pub fn result(at: u64, id: &str, content: &str) -> Value {
        json!({"type": "user", "timestamp": ts(at), "uuid": format!("r{at}-{id}"),
               "message": {"role": "user", "content": [
                   {"type": "tool_result", "tool_use_id": id, "content": content, "is_error": false}]},
               "toolUseResult": {"stdout": content, "stderr": "", "interrupted": false}})
    }

    /// Claude Code's saved totals: `total` dollars, and per model its tokens and cost.
    pub fn cost_state(at: u64, total: f64, models: Value) -> Value {
        json!({"type": "cost-state", "timestamp": ts(at), "totalCostUSD": total, "modelUsage": models})
    }

    /// A session of `turns` turns: a prompt, two API messages and a saved total each.
    pub fn session(turns: u64) -> Vec<Value> {
        let mut lines = Vec::new();
        for n in 0..turns {
            let at = n * 10;
            lines.push(prompt(at, "p"));
            lines.push(asst(
                at + 1,
                &format!("m{n}a"),
                0,
                M,
                usage(10, 5),
                text("thinking aloud"),
            ));
            lines.push(asst(
                at + 2,
                &format!("m{n}b"),
                0,
                M,
                usage(10, 5),
                text("ok"),
            ));
            let tokens = (n + 1) * 2;
            lines.push(cost_state(
                at + 3,
                tokens as f64 * 0.01,
                json!({M: {"inputTokens": tokens * 10, "outputTokens": tokens * 5,
                           "cacheReadInputTokens": 0, "cacheCreationInputTokens": 0,
                           "costUSD": tokens as f64 * 0.01}}),
            ));
        }
        lines
    }
}

#[test]
fn applying_without_deltas_builds_the_same_state() {
    // the follower catching up on a log drops the deltas, so it asks for none
    // (`absorb_all`): every slice must end as it does with them
    let lines = made_up::session(6);
    for events in [events_of(lines), common::parse("mixed.jsonl").1] {
        let (loud, deltas, _) = state_of_events(events.clone());
        assert!(!deltas.is_empty());
        let mut quiet = State::default();
        quiet.absorb_all(&events);
        for name in ccvista_core::state::SLICES {
            assert_eq!(quiet.snapshot(name), loud.snapshot(name), "{name}");
        }
    }
}

#[test]
fn every_slice_has_a_snapshot_and_unknown_ones_none() {
    let (state, deltas, _) = state_of("mixed.jsonl");
    for name in ccvista_core::state::SLICES {
        assert!(state.snapshot(name).is_some(), "{name}");
    }
    assert!(state.snapshot("nope").is_none());
    assert!(
        deltas
            .iter()
            .all(|d| ccvista_core::state::SLICES.contains(&d.slice))
    );
}
