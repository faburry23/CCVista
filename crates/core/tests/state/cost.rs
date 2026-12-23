use ccboard_core::state::Slice;
use serde_json::json;

use super::{events_of, state_of_events};

fn lines() -> Vec<serde_json::Value> {
    let msg = |turn_text: &str, cache_read: u64| {
        vec![
            json!({"type": "user", "timestamp": "2026-11-24T10:00:00.000Z", "message": {"content": turn_text}}),
            json!({"type": "assistant", "timestamp": "2026-11-24T10:00:01.000Z", "apiBlockIndex": 0,
                   "message": {"model": "claude-opus-5-5", "stop_reason": "end_turn",
                               "usage": {"input_tokens": 10, "output_tokens": 200, "cache_read_input_tokens": cache_read,
                                         "cache_creation_input_tokens": 1000},
                               "content": [{"type": "text", "text": "hi"}]}}),
        ]
    };
    let mut out = msg("one", 50_000);
    out.push(json!({"type": "cost-state", "totalCostUSD": 1.2345, "totalAPIDuration": 65000, "totalDuration": 125000,
        "totalLinesAdded": 40, "totalLinesRemoved": 3,
        "modelUsage": {"claude-opus-5-5": {"inputTokens": 10, "outputTokens": 200, "cacheReadInputTokens": 50000,
                                           "cacheCreationInputTokens": 1000, "costUSD": 1.2345}}}));
    out.extend(msg("two", 60_000));
    out.extend(msg("three", 70_000));
    out
}

#[test]
fn totals_estimate_context_and_forecast() {
    let (state, _, _) = state_of_events(events_of(lines()));
    let c = &state.cost;
    assert_eq!(c.saved.as_ref().unwrap().total_usd, 1.2345);
    // the saved $1.2345 bought 10 + 5×200 + 0.1×50,000 + 1.25×1,000 = 7,260 weighted
    // tokens; turns two and three spent 8,260 and 9,260 since
    let since = 1.2345 * (8_260.0 + 9_260.0) / 7_260.0;
    assert!((c.since_saved - since).abs() < 1e-9, "{}", c.since_saved);
    assert!(
        (c.total_usd - 1.2345 - since).abs() < 1e-9,
        "{}",
        c.total_usd
    );
    assert_eq!((c.context, c.window), (71_010, 200_000));
    assert_eq!(c.per_turn.len(), 3);
    assert_eq!(c.turns_to_compact, Some(11)); // (184,000 - 71,010) / 10,000
    for (turn, weighted) in [(1, 7_260.0), (2, 8_260.0), (3, 9_260.0)] {
        let cost = state.turns.get(turn).unwrap().cost_usd.unwrap();
        let want = 1.2345 * weighted / 7_260.0;
        assert!(
            (cost - want).abs() < 1e-9,
            "turn {turn}: {cost}, not {want}"
        );
    }
}

#[test]
fn compaction_resets_the_gauge() {
    let mut lines = lines();
    lines.push(json!({"type": "system", "subtype": "compact_boundary", "compactMetadata": {"trigger": "auto", "preTokens": 70000, "postTokens": 9000}}));
    let (state, _, _) = state_of_events(events_of(lines));
    assert_eq!((state.cost.context, state.cost.turns_to_compact), (0, None));
}

#[test]
fn snapshot() {
    let (state, _, _) = state_of_events(events_of(lines()));
    insta::assert_json_snapshot!("cost", state.cost.snapshot());
}

#[test]
fn a_context_past_the_largest_window_is_measured_against_it() {
    // review STA-17: past 1M tokens the window stays the largest one, the share goes
    // above 1, and the forecast says compaction is due now
    use ccboard_core::model::{Event, EventBody, Usage, UserPrompt};
    use ccboard_core::state::Slice;
    use ccboard_core::state::cost::{CONTEXT_WINDOWS, Cost};
    let mut cost = Cost::default();
    for (turn, context) in [(1u32, 900_000u64), (2, 1_050_000)] {
        let at = |seq: u64, body: EventBody| Event {
            turn,
            seq,
            ts: None,
            sidechain: false,
            uuid: None,
            body,
        };
        cost.apply(&at(
            u64::from(turn) * 2,
            EventBody::UserPrompt(UserPrompt::default()),
        ));
        cost.apply(&at(
            u64::from(turn) * 2 + 1,
            EventBody::Usage(Usage {
                input: context,
                model: "m".into(),
                ..Default::default()
            }),
        ));
    }
    assert_eq!(cost.window, CONTEXT_WINDOWS[1]);
    assert!(cost.context_share > 1.0, "{}", cost.context_share);
    assert_eq!(cost.turns_to_compact, Some(0));
}

/// A made-up `model` attachment (the shape of LOG_FORMAT's `attachment` `model` row).
fn model(id: &str) -> serde_json::Value {
    json!({"type": "attachment", "timestamp": "2026-11-24T10:00:00.500Z",
           "attachment": {"type": "model", "identity": {"modelId": id, "marketingName": "A model"}}})
}

/// A prompt and an answer whose context is `context` tokens.
fn turn(context: u64) -> Vec<serde_json::Value> {
    vec![
        json!({"type": "user", "timestamp": "2026-11-24T10:00:00.000Z", "message": {"content": "go"}}),
        json!({"type": "assistant", "timestamp": "2026-11-24T10:00:01.000Z", "apiBlockIndex": 0,
               "message": {"model": "claude-opus-5-5", "stop_reason": "end_turn",
                           "usage": {"input_tokens": 0, "output_tokens": 20,
                                     "cache_read_input_tokens": context, "cache_creation_input_tokens": 0},
                           "content": [{"type": "text", "text": "ok"}]}}),
    ]
}

fn cost_of(lines: Vec<serde_json::Value>) -> (u64, Option<u64>, f64) {
    let (state, _, _) = state_of_events(events_of(lines));
    let c = &state.cost;
    (c.window, c.known_window, c.context_share)
}

#[test]
fn the_model_attachment_says_the_window() {
    // issue 3: 176k on a `[1m]` model is 17.6 % of 1M, not 88 % of a guessed 200k
    let mut lines = vec![model("claude-opus-5-5[1m]")];
    lines.extend(turn(176_000));
    let (window, known, share) = cost_of(lines);
    assert_eq!((window, known), (1_000_000, Some(1_000_000)));
    assert!((share - 0.176).abs() < 1e-9, "{share}");
    // the same context on a model without the suffix: 200k, and known
    let mut lines = vec![model("claude-opus-5-5")];
    lines.extend(turn(176_000));
    let (window, known, share) = cost_of(lines);
    assert_eq!((window, known), (200_000, Some(200_000)));
    assert!((share - 0.88).abs() < 1e-9, "{share}");
    // no attachment (an older Claude Code): the guess from the context's size, as before
    let (window, known, share) = cost_of(turn(176_000));
    assert_eq!((window, known), (200_000, None));
    assert!((share - 0.88).abs() < 1e-9, "{share}");
}

#[test]
fn a_model_attachment_after_the_usage_recomputes_and_a_second_one_replaces_it() {
    let mut lines = turn(176_000);
    lines.push(model("claude-opus-5-5[1m]"));
    let (window, _, share) = cost_of(lines.clone());
    assert_eq!(window, 1_000_000);
    assert!((share - 0.176).abs() < 1e-9, "{share}");
    // `/model` to a 200k model in the middle of the session: its window from then on
    lines.push(model("claude-sonnet-5-6"));
    let (window, known, share) = cost_of(lines);
    assert_eq!((window, known), (200_000, Some(200_000)));
    assert!((share - 0.88).abs() < 1e-9, "{share}");
}

#[test]
fn the_forecast_uses_the_known_window_and_a_delta_follows_the_attachment() {
    use ccboard_core::state::cost::Cost;
    let mut lines = turn(150_000);
    lines.extend(turn(176_000));
    let events = events_of(lines.clone());
    let (state, _, _) = state_of_events(events);
    assert_eq!(
        state.cost.turns_to_compact,
        Some(0),
        "184,000 - 176,000 < 26,000"
    );
    lines.push(model("claude-opus-5-5[1m]"));
    let events = events_of(lines);
    let mut cost = Cost::default();
    let mut last = Vec::new();
    for e in &events {
        last = cost.apply(e);
    }
    assert_eq!(last.len(), 1, "the attachment changes the slice: one delta");
    assert_eq!(
        cost.turns_to_compact,
        Some(28),
        "(920,000 - 176,000) / 26,000"
    );
}

#[test]
fn a_context_larger_than_the_window_the_model_id_suggests_is_read_as_the_larger_one() {
    // an id without `[1m]` whose context passes 200k cannot be on a 200k window: the
    // size wins over the name (DECISIONS, issue 3), or the gauge would say 150 %
    let mut lines = vec![model("claude-opus-5-5")];
    lines.extend(turn(300_000));
    let (window, known, share) = cost_of(lines);
    assert_eq!((window, known), (1_000_000, Some(200_000)));
    assert!((share - 0.3).abs() < 1e-9, "{share}");
}

/// A made-up answer whose four token counts are all `n`.
fn answer_with(n: u64) -> serde_json::Value {
    json!({"type": "assistant", "timestamp": "2026-11-24T10:00:01.000Z", "apiBlockIndex": 0,
           "message": {"model": "claude-opus-5-5", "stop_reason": "end_turn",
                       "usage": {"input_tokens": n, "output_tokens": n,
                                 "cache_read_input_tokens": n, "cache_creation_input_tokens": n},
                       "content": [{"type": "text", "text": "ok"}]}})
}

#[test]
fn token_counts_near_the_largest_number_stop_there() {
    // the log-parsing sweep (issue 39): a line with absurd counts added past u64::MAX,
    // which panics in a debug build and wraps in a release one
    let prompt = |text: &str| json!({"type": "user", "timestamp": "2026-11-24T10:00:00.000Z", "message": {"content": text}});
    let lines = vec![
        prompt("one"),
        answer_with(u64::MAX - 5),
        answer_with(u64::MAX - 5),
        prompt("two"),
        answer_with(u64::MAX),
    ];
    let (state, _, _) = state_of_events(events_of(lines));
    let c = &state.cost;
    assert_eq!(c.context, u64::MAX);
    let first = &c.per_turn[&1];
    assert_eq!(
        (
            first.input,
            first.output,
            first.cache_read,
            first.cache_create,
            first.calls
        ),
        (u64::MAX, u64::MAX, u64::MAX, u64::MAX, 2)
    );
    assert_eq!(state.turns.get(1).unwrap().output_tokens, u64::MAX);
    // the forecast adds the growth of the last turns: up, down and up again
    let mut lines = Vec::new();
    for context in [3, u64::MAX, 3, u64::MAX] {
        lines.extend(turn(context));
    }
    let (state, _, _) = state_of_events(events_of(lines));
    assert_eq!(state.cost.turns_to_compact, Some(0));
}

#[test]
fn an_answer_with_no_usage_numbers_leaves_the_context_gauge() {
    // the log-parsing sweep (issue 39): a line whose usage is all zeros (a made-up
    // answer, not an API message) emptied the gauge; the share fell to 0, which
    // re-arms "Context nearly full" for the next real answer
    let mut lines = vec![model("claude-opus-5-5")];
    lines.extend(turn(150_000));
    lines.extend(turn(176_000));
    let (before, _, _) = state_of_events(events_of(lines.clone()));
    lines.push(
        json!({"type": "assistant", "timestamp": "2026-11-24T10:00:02.000Z",
        "message": {"model": "<synthetic>", "stop_reason": "stop_sequence",
                    "usage": {"input_tokens": 0, "output_tokens": 0,
                              "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0},
                    "content": [{"type": "text", "text": "No response requested."}]}}),
    );
    let (state, _, _) = state_of_events(events_of(lines));
    let c = &state.cost;
    assert_eq!(c.context, 176_000);
    assert!((c.context_share - 0.88).abs() < 1e-9, "{}", c.context_share);
    assert_eq!(c.turns_to_compact, before.cost.turns_to_compact);
    assert!(c.turns_to_compact.is_some());
}

/// The cost slice's deltas of a made-up session of `turns` turns: the bytes of them all
/// as sent, and of those of the last API message.
fn cost_delta_bytes(turns: u64) -> (usize, usize) {
    use ccboard_core::model::EventBody;
    let mut state = ccboard_core::state::State::default();
    let (mut all, mut last) = (0, 0);
    for e in events_of(super::made_up::session(turns)) {
        let bytes: usize = state
            .apply(&e)
            .iter()
            .filter(|d| d.slice == "cost")
            .map(|d| serde_json::to_string(d).unwrap().len())
            .sum();
        all += bytes;
        if matches!(e.body, EventBody::Usage(_)) {
            last = bytes;
        }
    }
    (all, last)
}

#[test]
fn an_api_message_sends_its_turn_and_the_totals_not_every_turn() {
    // the slice was sent whole, `per_turn` of every turn included, on every API message:
    // 145 KB each after 2,000 turns, and building it made a long log quadratic to read.
    // Counted in bytes, never timed: twice the turns is twice the bytes, not four times
    let (all_100, last_100) = cost_delta_bytes(100);
    let (all_200, last_200) = cost_delta_bytes(200);
    let (all_400, last_400) = cost_delta_bytes(400);
    assert!(last_400 < 1024, "{last_400} bytes for one API message");
    assert!(
        last_400 <= last_100 + 16,
        "one message's deltas grow with the session: {last_100}, {last_200}, {last_400}"
    );
    for (n, twice) in [(all_100, all_200), (all_200, all_400)] {
        assert!(
            twice * 10 <= n * 21,
            "the deltas of twice the turns are {twice} bytes against {n}: not linear"
        );
    }
}

#[test]
fn the_deltas_rebuild_the_snapshot() {
    // what the board does with them: `totals` replaces every field but `per_turn`, a turn
    // number replaces that turn's entry
    use ccboard_core::state::Op;
    use ccboard_core::state::cost::TOTALS_KEY;
    let mut lines = lines();
    lines.insert(0, model("claude-opus-5-5[1m]"));
    lines.push(json!({"type": "system", "subtype": "compact_boundary",
        "compactMetadata": {"trigger": "auto", "preTokens": 70000, "postTokens": 9000}}));
    lines.extend(turn(12_000));
    let (state, deltas, _) = state_of_events(events_of(lines));
    let mut built = json!({"per_turn": {}});
    let mut keys = Vec::new();
    for d in deltas.iter().filter(|d| d.slice == "cost") {
        let Op::Upsert { key, value } = &d.op else {
            panic!("the cost slice sends upserts only: {d:?}");
        };
        keys.push(key.clone());
        if key == TOTALS_KEY {
            let per_turn = built["per_turn"].take();
            built = value.clone();
            assert!(built.get("per_turn").is_none(), "the totals carry no turn");
            built["per_turn"] = per_turn;
        } else {
            built["per_turn"][key] = value.clone();
        }
    }
    assert_eq!(built, state.cost.snapshot());
    // an API message: its turn, then the totals; anything else: the totals alone
    assert_eq!(keys[..3], ["totals", "1", "totals"], "{keys:?}");
    assert_eq!(keys.iter().filter(|k| *k != "totals").count(), 4);
}

/// An answer of `model` with these token counts: input, output, cache read, cache write.
fn answer(at: u64, msg: &str, model: &str, tokens: [u64; 4]) -> serde_json::Value {
    use super::made_up::{asst, text};
    let usage = json!({"input_tokens": tokens[0], "output_tokens": tokens[1],
        "cache_read_input_tokens": tokens[2], "cache_creation_input_tokens": tokens[3]});
    asst(at, msg, 0, model, usage, text("ok"))
}

#[test]
fn a_turns_cost_is_its_tokens_at_the_saved_price() {
    use super::made_up::{M, cost_state, prompt};
    // the saved total: $10 for 1,000,000 input tokens, so $0.00001 per weighted token
    let saved = cost_state(
        5,
        10.0,
        json!({M: {"inputTokens": 1_000_000, "outputTokens": 0, "costUSD": 10.0}}),
    );
    let lines = vec![
        prompt(0, "one"),
        answer(1, "m1", M, [10, 5, 0, 0]),
        saved,
        prompt(10, "two"),
        // 1,000 + 5×200 + 0.1×10,000 + 1.25×400 = 3,500 weighted tokens: $0.035
        answer(11, "m2", M, [1_000, 200, 10_000, 400]),
        // and 2,000 more in a second message: $0.055 for the turn
        answer(12, "m3", M, [2_000, 0, 0, 0]),
    ];
    let events = events_of(lines);
    let saved_at = events
        .iter()
        .position(|e| matches!(e.body, ccboard_core::model::EventBody::CostState(_)))
        .unwrap();
    let (early, _, _) = state_of_events(events[..saved_at].to_vec());
    assert_eq!(
        early.turns.get(1).unwrap().cost_usd,
        None,
        "no saved total yet: no price"
    );
    let (state, _, _) = state_of_events(events);
    let cost = |turn: u32| state.turns.get(turn).unwrap().cost_usd.unwrap();
    // turn one ended before the saved total came: 10 + 5×5 = 35 weighted tokens
    assert!((cost(1) - 0.00035).abs() < 1e-12, "{}", cost(1));
    assert!((cost(2) - 0.055).abs() < 1e-12, "{}", cost(2));
    let c = &state.cost;
    assert!((c.since_saved - 0.055).abs() < 1e-12, "{}", c.since_saved);
    assert!((c.total_usd - 10.055).abs() < 1e-12, "{}", c.total_usd);
    let two = &c.per_turn[&2];
    assert_eq!(
        (
            two.input,
            two.output,
            two.cache_read,
            two.cache_create,
            two.calls
        ),
        (3_000, 200, 10_000, 400, 2)
    );
}

#[test]
fn a_subagents_usage_counts_as_tokens_but_leaves_the_context_gauge() {
    use super::made_up::{M, prompt};
    // the gauge is the main conversation's context; a sub-agent has its own
    let mut sub = answer(3, "s1", M, [100, 40, 5_000, 0]);
    sub["isSidechain"] = json!(true);
    let lines = vec![
        prompt(0, "go"),
        answer(1, "m1", M, [1_000, 20, 48_000, 1_000]),
        sub,
    ];
    let (state, _, _) = state_of_events(events_of(lines));
    let c = &state.cost;
    assert_eq!(c.context, 50_000, "the main conversation's, not 5,100");
    assert!(
        (c.context_share - 0.25).abs() < 1e-12,
        "{}",
        c.context_share
    );
    let one = &c.per_turn[&1];
    assert_eq!(
        (one.input, one.output, one.cache_read, one.calls),
        (1_100, 60, 53_000, 2),
        "its tokens are the turn's all the same"
    );
    assert_eq!(state.turns.get(1).unwrap().output_tokens, 60);
}

#[test]
fn cost_of_a_model_the_saved_total_does_not_know_is_not_zero() {
    use super::made_up::{M, cost_state, prompt};
    // the saved total knows opus only ($10 for 200,000 output tokens); the user
    // switches to sonnet and spends 2,000,000 tokens. There is no price to estimate
    // from, so the honest answer is "not known", never $0.00
    let opus = |cost: f64| json!({"inputTokens": 0, "outputTokens": 200_000, "costUSD": cost});
    let mut lines = vec![
        prompt(0, "one"),
        answer(1, "m1", M, [10, 5, 0, 0]),
        cost_state(5, 10.0, json!({M: opus(10.0)})),
        prompt(10, "two"),
        answer(11, "m2", "claude-sonnet-5-6", [1_000_000, 1_000_000, 0, 0]),
        // an opus message in the same turn: priced, but the turn's cost is still not
        // known, only a part of it
        answer(12, "m3", M, [0, 20_000, 0, 0]),
    ];
    let (state, deltas, _) = state_of_events(events_of(lines.clone()));
    assert_eq!(
        state.turns.get(2).unwrap().cost_usd,
        None,
        "a turn of two million unpriced tokens has no cost, not $0.00 or a part"
    );
    let c = &state.cost;
    assert_eq!(c.unpriced_tokens, 2_000_000);
    assert!(
        (c.since_saved - 1.0).abs() < 1e-12,
        "the opus message: {}",
        c.since_saved
    );
    assert!((c.total_usd - 11.0).abs() < 1e-12, "{}", c.total_usd);
    assert_eq!(state.cost.snapshot()["unpriced_tokens"], 2_000_000);
    let last = deltas.iter().rfind(|d| d.slice == "cost").unwrap();
    let ccboard_core::state::Op::Upsert { key, value } = &last.op else {
        panic!("{last:?}");
    };
    assert_eq!(
        (key.as_str(), &value["unpriced_tokens"]),
        ("totals", &json!(2_000_000))
    );
    // the turn before, all on a known model, keeps its cost
    assert!(state.turns.get(1).unwrap().cost_usd.is_some());
    // Claude Code saves again, sonnet now in it ($6 for its 6,000,000 weighted tokens):
    // nothing is unpriced, and the turn has its cost: $6 of sonnet and $1 of opus
    lines.push(cost_state(
        20,
        17.0,
        json!({M: opus(10.0),
               "claude-sonnet-5-6": {"inputTokens": 1_000_000, "outputTokens": 1_000_000, "costUSD": 6.0}}),
    ));
    let (state, _, _) = state_of_events(events_of(lines));
    let cost = state.turns.get(2).unwrap().cost_usd.unwrap();
    assert!((cost - 7.0).abs() < 1e-9, "{cost}");
    assert_eq!(state.cost.unpriced_tokens, 0);
    assert!(state.cost.snapshot().get("unpriced_tokens").is_none());
}
