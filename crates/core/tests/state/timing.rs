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
