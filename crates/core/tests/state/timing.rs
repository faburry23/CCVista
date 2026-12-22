use ccboard_core::state::Slice;

use super::state_of;

#[test]
fn where_the_time_went() {
    let (state, _, _) = state_of("mixed.jsonl");
    let one = state.timing.get(1).unwrap();
    let total: u64 = one.by_kind.values().sum();
    assert_eq!(
        total,
        (one.end_ms - one.start_ms) as u64,
        "tools plus model is the whole turn"
    );
    assert!(one.by_kind["bash"] > 0 && one.by_kind.contains_key("model"));
    assert!(one.waiting_ms > 0, "the gap until turn 2");
    insta::assert_json_snapshot!("timing", state.timing.snapshot());
}

#[test]
fn a_call_running_when_a_queued_prompt_starts_the_next_turn_keeps_its_time() {
    // issue 38: the prompt forgot the running calls, so the command's result found none
    // and its 20 seconds were the model's
    use ccboard_core::model::{AssistantText, Event, EventBody, ToolCall, ToolResult, UserPrompt};
    let at = |turn: u32, seq: u64, second: u32, body: EventBody| Event {
        turn,
        seq,
        ts: Some(format!("2026-12-01T10:00:{second:02}.000Z")),
        sidechain: false,
        uuid: None,
        body,
    };
    let prompt = |queued: bool| {
        EventBody::UserPrompt(UserPrompt {
            text: "go".into(),
            queued,
            ..Default::default()
        })
    };
    let (state, _, _) = super::state_of_events(vec![
        at(1, 1, 0, prompt(false)),
        at(
            1,
            2,
            2,
            EventBody::ToolCall(ToolCall {
                id: "c1".into(),
                name: "Bash".into(),
                ..Default::default()
            }),
        ),
        at(
            1,
            3,
            6,
            EventBody::AssistantText(AssistantText {
                text: "still running".into(),
                ..Default::default()
            }),
        ),
        at(2, 4, 10, prompt(true)),
        at(
            2,
            5,
            30,
            EventBody::ToolResult(ToolResult {
                tool_use_id: "c1".into(),
                ..Default::default()
            }),
        ),
    ]);
    let kinds = |turn: u32| {
        let t = state.timing.get(turn).unwrap();
        (
            t.by_kind.get("bash").copied().unwrap_or(0),
            t.by_kind.get("model").copied().unwrap_or(0),
        )
    };
    // turn 1 lasted 6 s: 2 s until the call, then 4 s of the command
    assert_eq!(kinds(1), (4000, 2000));
    // turn 2 lasted 20 s, all of it the command's
    assert_eq!(kinds(2), (20_000, 0));
}

#[test]
fn a_call_whose_result_never_comes_adds_no_tool_time() {
    // issue 39 (the review of 2026-12-22, 8): at the next prompt a call with no result
    // was given the time up to its turn's end: 48 s of "bash" beside the 8 s of the call
    // that did end, more than the turn's 50 s, and the model had none
    use ccboard_core::model::{AssistantText, Event, EventBody, ToolCall, ToolResult, UserPrompt};
    let at = |turn: u32, seq: u64, second: u32, body: EventBody| Event {
        turn,
        seq,
        ts: Some(format!("2026-12-01T10:00:{second:02}.000Z")),
        sidechain: false,
        uuid: None,
        body,
    };
    let prompt = || EventBody::UserPrompt(UserPrompt::default());
    let call = |id: &str| {
        EventBody::ToolCall(ToolCall {
            id: id.into(),
            name: "Bash".into(),
            ..Default::default()
        })
    };
    let (state, _, _) = super::state_of_events(vec![
        at(1, 1, 0, prompt()),
        at(1, 2, 2, call("ends")),
        at(1, 3, 2, call("never")),
        at(
            1,
            4,
            10,
            EventBody::ToolResult(ToolResult {
                tool_use_id: "ends".into(),
                ..Default::default()
            }),
        ),
        at(1, 5, 50, EventBody::AssistantText(AssistantText::default())),
        at(2, 6, 55, prompt()),
        at(2, 7, 58, EventBody::AssistantText(AssistantText::default())),
    ]);
    let one = state.timing.get(1).unwrap();
    assert_eq!(
        (one.by_kind["bash"], one.by_kind["model"]),
        (8000, 42_000),
        "{one:?}"
    );
    assert_eq!(one.by_kind.values().sum::<u64>(), 50_000, "the whole turn");
    let two = state.timing.get(2).unwrap();
    assert_eq!(two.by_kind.get("bash"), None, "{two:?}");
    assert_eq!(two.by_kind["model"], 3000);
}
