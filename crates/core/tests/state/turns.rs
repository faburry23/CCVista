use ccboard_core::state::Slice;

use super::state_of;

#[test]
fn counts_match_the_reference_on_mixed() {
    let (state, _, _) = state_of("mixed.jsonl");
    let rows: Vec<(u32, u32, u32, u32, u64)> = state
        .turns
        .all()
        .map(|t| {
            (
                t.commands,
                t.edits,
                t.tools,
                t.errors,
                (t.duration_ms.unwrap() as f64 / 100.0).round() as u64,
            )
        })
        .collect();
    // the reference's turns pane: $5 ✎2 •1 ✗2 10.0s / •1 7.1s / $1 3.3s
    assert_eq!(
        rows,
        [(5, 2, 1, 2, 100), (0, 0, 1, 0, 71), (1, 0, 0, 0, 33)]
    );
    let one = state.turns.get(1).unwrap();
    let files: Vec<(&str, [u64; 2])> = one.files.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(
        files,
        [
            ("/Users/dev/demo/hello.py", [1, 1]),
            ("/Users/dev/demo/test_hello.py", [2, 0])
        ]
    );
    assert_eq!(
        (one.tests.as_deref(), one.tests_ok, one.failed),
        (Some("1 passed"), Some(true), 1)
    );
    assert_eq!(one.running, 0);
}

#[test]
fn snapshot() {
    let (state, _, _) = state_of("mixed.jsonl");
    insta::assert_json_snapshot!("turns", state.turns.snapshot());
}

#[test]
fn deltas_name_the_turn() {
    let (_, deltas, _) = state_of("mixed.jsonl");
    let keys: Vec<String> = deltas
        .iter()
        .filter(|d| d.slice == "turns")
        .filter_map(|d| match &d.op {
            ccboard_core::state::Op::Upsert { key, .. } => Some(key.clone()),
            _ => None,
        })
        .collect();
    assert!(keys.contains(&"1".to_string()) && keys.contains(&"3".to_string()));
}

#[test]
fn a_huge_prompt_is_sent_short_with_every_change_of_its_turn() {
    // review STA-6: `prompt` and `preview` were the whole prompt, sent twice with every
    // upsert of the turn (each call, result, answer and usage)
    use ccboard_core::model::{Event, EventBody, ToolCall, UserPrompt};
    use ccboard_core::state::State;
    let pasted = "log line\n".repeat(25_000); // 225 KB
    let mut state = State::default();
    let at = |seq: u64, body: EventBody| Event {
        turn: 1,
        seq,
        ts: None,
        sidechain: false,
        uuid: None,
        body,
    };
    let prompt = at(
        1,
        EventBody::UserPrompt(UserPrompt {
            text: pasted.clone(),
            ..Default::default()
        }),
    );
    state.apply(&prompt);
    let call = at(
        2,
        EventBody::ToolCall(ToolCall {
            id: "c1".into(),
            name: "Bash".into(),
            ..Default::default()
        }),
    );
    let deltas = state.apply(&call);
    let turn = deltas
        .iter()
        .find(|d| d.slice == "turns")
        .map(|d| serde_json::to_value(d).unwrap())
        .unwrap();
    let text = |k: &str| turn["value"][k].as_str().unwrap().chars().count();
    assert!(text("preview") <= 300, "preview: {} chars", text("preview"));
    assert!(
        text("prompt") <= 8 * 1024 + 1,
        "prompt: {} chars",
        text("prompt")
    );
    assert!(
        turn["value"]["prompt"]
            .as_str()
            .unwrap()
            .starts_with("log line")
    );
}

#[test]
fn a_call_without_a_result_stops_running_at_the_next_prompt() {
    // review STA-11: the calls slice marks it stale; the turns slice kept ◐ and the diff
    // "running" for good (a session killed, then resumed)
    use ccboard_core::model::{Event, EventBody, ToolCall, UserPrompt};
    use ccboard_core::state::State;
    let at = |turn: u32, seq: u64, body: EventBody| Event {
        turn,
        seq,
        ts: None,
        sidechain: false,
        uuid: None,
        body,
    };
    let prompt = |turn: u32, seq: u64| {
        at(
            turn,
            seq,
            EventBody::UserPrompt(UserPrompt {
                text: format!("p{turn}"),
                ..Default::default()
            }),
        )
    };
    let mut state = State::default();
    state.apply(&prompt(1, 1));
    state.apply(&at(
        1,
        2,
        EventBody::ToolCall(ToolCall {
            id: "e1".into(),
            name: "Edit".into(),
            input: serde_json::json!({"file_path": "/p/a.py", "old_string": "a", "new_string": "b"}),
            ..Default::default()
        }),
    ));
    assert_eq!(state.turns.get(1).unwrap().running, 1);
    let deltas = state.apply(&prompt(2, 3));
    assert_eq!(state.turns.get(1).unwrap().running, 0, "turn 1 is over");
    assert!(!state.diffs.get("e1").unwrap().running, "the diff is over");
    let sent: Vec<&str> = deltas.iter().map(|d| d.slice).collect();
    assert!(sent.contains(&"diffs"), "the board hears it: {sent:?}");
}

#[test]
fn calls_that_never_get_a_result_are_not_kept_for_good() {
    // review STA-12: five slices each kept every pending call, Write's whole content
    // included, and never let go of those that got no result
    use ccboard_core::model::{Event, EventBody, ToolCall, UserPrompt};
    use ccboard_core::state::State;
    let at = |turn: u32, seq: u64, body: EventBody| Event {
        turn,
        seq,
        ts: None,
        sidechain: false,
        uuid: None,
        body,
    };
    let mut state = State::default();
    let mut seq = 0;
    for turn in 1..=50u32 {
        seq += 1;
        let prompt = EventBody::UserPrompt(UserPrompt {
            text: format!("p{turn}"),
            ..Default::default()
        });
        state.apply(&at(turn, seq, prompt));
        for (name, input) in [
            ("Read", serde_json::json!({"file_path": "/p/a.py"})),
            (
                "Write",
                serde_json::json!({"file_path": "/p/b.py", "content": "x\n"}),
            ),
        ] {
            seq += 1;
            let call = EventBody::ToolCall(ToolCall {
                id: format!("{name}{turn}"),
                name: name.into(),
                input,
                ..Default::default()
            });
            state.apply(&at(turn, seq, call));
        }
    }
    // the newest two turns' calls may still get their result (a queued prompt starts a
    // turn while calls are in flight); older ones never will
    for (slice, n) in state.pending_calls() {
        assert!(n <= 4, "{slice} keeps {n} calls with no result");
    }
    // git and errors need only what can change a file / the call's title
    assert!(
        state.git.pending() <= 2,
        "git keeps Reads: {}",
        state.git.pending()
    );
}

/// The turns' deltas that the saved totals (`cost-state` lines) of a made-up session of
/// `turns` turns caused: how many in all, and how many the last one did.
fn reprice_deltas(turns: u64) -> (usize, usize) {
    use ccboard_core::model::EventBody;
    let mut state = ccboard_core::state::State::default();
    let (mut all, mut last) = (0, 0);
    for e in super::events_of(super::made_up::session(turns)) {
        let n = state
            .apply(&e)
            .iter()
            .filter(|d| d.slice == "turns")
            .count();
        if matches!(e.body, EventBody::CostState(_)) {
            all += n;
            last = n;
        }
    }
    (all, last)
}

#[test]
fn a_saved_total_sends_again_only_the_turns_whose_cost_moved() {
    // every `cost-state` line gives a slightly different price per token (the last
    // digits of a division), and every turn was sent again for it, prompt and all, on
    // every such line. Counted, never timed: twice the turns, twice the deltas
    let (all_50, _) = reprice_deltas(50);
    let (all_100, last_100) = reprice_deltas(100);
    let (all_200, last_200) = reprice_deltas(200);
    assert!(
        last_100 == 0 && last_200 == 0,
        "one saved total sent {last_100} turns of 100 and {last_200} of 200 again"
    );
    assert!(all_50 >= 1, "the first saved total prices the first turn");
    for (n, twice) in [(all_50, all_100), (all_100, all_200)] {
        assert!(
            twice <= n * 2,
            "the deltas of twice the turns are {twice} against {n}: not linear"
        );
    }
}

#[test]
fn the_turns_are_costed_again_when_a_price_moved_by_half_a_percent() {
    use super::made_up::{M, asst, cost_state, prompt, text, usage};
    use ccboard_core::state::Slice;
    use ccboard_core::state::turns::{REPRICE_SHARE, Turns};
    use serde_json::json;
    // a model at $10 for 1,000,000 input tokens; the turn spends 100,000: $1
    let saved = |at: u64, cost: f64| {
        cost_state(
            at,
            cost,
            json!({M: {"inputTokens": 1_000_000, "outputTokens": 0, "costUSD": cost}}),
        )
    };
    let lines = vec![
        prompt(0, "go"),
        asst(1, "m1", 0, M, usage(100_000, 0), text("ok")),
        saved(2, 10.0),
        saved(3, 10.04), // 0.4 % dearer than the price in use: the turns stay
        saved(4, 10.06), // 0.6 %: costed again
        asst(5, "m2", 0, M, usage(100_000, 0), text("more")),
    ];
    let mut turns = Turns::default();
    let mut sent = Vec::new();
    for e in super::events_of(lines) {
        if matches!(
            e.body,
            ccboard_core::model::EventBody::CostState(_) | ccboard_core::model::EventBody::Usage(_)
        ) {
            sent.push((turns.apply(&e).len(), turns.get(1).unwrap().cost_usd));
        } else {
            turns.apply(&e);
        }
    }
    assert_eq!(REPRICE_SHARE, 0.005);
    let close = |cost: Option<f64>, want: f64| (cost.unwrap() - want).abs() < 1e-9;
    let [before, first, second, third, more] = sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!(before, (1, None), "no saved total yet: no cost");
    assert!(first.0 == 1 && close(first.1, 1.0), "{first:?}");
    assert!(
        second.0 == 0 && close(second.1, 1.0),
        "the turn keeps the price it was costed at: {second:?}"
    );
    assert!(third.0 == 1 && close(third.1, 1.006), "{third:?}");
    assert!(
        more.0 == 1 && close(more.1, 2.012),
        "new tokens at the price in use: {more:?}"
    );
}

#[test]
fn turn_end_never_goes_back_in_time() {
    use super::made_up::{M, asst, bash, prompt, result, text, usage};
    // a line written late with an older time (two writers, a clock set back) moved
    // the turn's end back: 5 s where 30 s is right
    let (state, _, _) = super::state_of_events(super::events_of(vec![
        prompt(0, "go"),
        asst(1, "m1", 0, M, usage(10, 5), bash("a", "ls")),
        result(30, "a", ""),
        asst(5, "m2", 0, M, usage(10, 5), text("done")),
    ]));
    let turn = state.turns.get(1).unwrap();
    assert_eq!(turn.end.as_deref(), Some("2026-12-01T10:00:30.000Z"));
    assert_eq!(turn.duration_ms, Some(30_000));
}
