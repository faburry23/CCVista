//! The Claude Code adapter, ported from the reference's parser tests.

mod common;

use ccboard_core::adapter::Adapter;
use ccboard_core::adapter::claude::ClaudeAdapter;
use std::collections::HashMap;

use ccboard_core::adapter::claude::RAW_DATA_KEY;
use ccboard_core::model::{ErrorKind, Event, EventBody, ToolResult};
use common::{feed_json, parse};
use serde_json::{Value, json};

// ---- real fixtures: an SDK session ------------------------------------------------

#[test]
fn sdk_prompt_without_origin_is_a_prompt() {
    let (adapter, events) = parse("tasks.jsonl");
    let prompts = of!(events, UserPrompt);
    assert_eq!(prompts.len(), 1);
    assert!(prompts[0].text.starts_with("Use your task tool"));
    assert_eq!(adapter.meta().turns, 1);
    assert_eq!(adapter.meta().claude_version.as_deref(), Some("2.1.281"));
}

#[test]
fn progress_notes_vs_final_answer_in_real_session() {
    let (_, events) = parse("tasks.jsonl");
    let texts = of!(events, AssistantText);
    assert_eq!(
        texts.iter().map(|t| t.r#final).collect::<Vec<_>>(),
        [false, true]
    );
    assert!(texts[0].text.starts_with("I've finished 1 of 3"));
}

// ---- mixed fixture ----------------------------------------------------------------

#[test]
fn meta() {
    let (adapter, _) = parse("mixed.jsonl");
    let m = adapter.meta();
    assert_eq!(
        m.session_id.as_deref(),
        Some("11111111-2222-4333-8444-555555555555")
    );
    assert_eq!(m.cwd.as_deref(), Some("/Users/dev/demo"));
    assert_eq!(m.project.as_deref(), Some("demo"));
    assert_eq!(m.title.as_deref(), Some("Fix greeting"));
    assert_eq!(m.started.as_deref(), Some("2026-11-24T10:00:01.000Z"));
    assert_eq!(m.git_branch.as_deref(), Some("main"));
}

#[test]
fn prompts_exclude_meta_and_commands() {
    let (_, events) = parse("mixed.jsonl");
    let prompts = of!(events, UserPrompt);
    let texts: Vec<&str> = prompts.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Fix the greeting and run the tests",
            "What does this screenshot show?",
            "also update the README",
        ]
    );
    assert_eq!(prompts[1].images, 1);
    assert_eq!(
        prompts.iter().map(|p| p.queued).collect::<Vec<_>>(),
        [false, false, true]
    );
}

#[test]
fn turns_are_numbered_from_one_at_each_prompt() {
    let (_, events) = parse("mixed.jsonl");
    let turns: Vec<u32> = events_of!(events, UserPrompt)
        .iter()
        .map(|e| e.turn)
        .collect();
    assert_eq!(turns, [1, 2, 3]);
    assert!(events.iter().all(|e| e.turn <= 3));
    let seqs: Vec<u64> = events.iter().map(|e| e.seq).collect();
    assert!(seqs.windows(2).all(|w| w[0] <= w[1]), "seq follows the log");
}

fn notices(events: &[Event]) -> Vec<(String, String)> {
    of!(events, Notice)
        .iter()
        .map(|n| (n.kind.clone(), n.text.clone()))
        .collect()
}

#[test]
fn queued_task_notification_attachment() {
    let (_, events) = parse("mixed.jsonl");
    let expected = (
        "task_notification".to_string(),
        "Background command \"make\" completed (exit code 0)".to_string(),
    );
    assert!(notices(&events).contains(&expected));
}

#[test]
fn assistant_blocks_split_across_lines() {
    let (_, events) = parse("mixed.jsonl");
    let thinking: Vec<&str> = of!(events, Thinking)
        .iter()
        .map(|t| t.text.as_str())
        .collect();
    assert_eq!(
        thinking,
        ["Need to look at hello.py first."],
        "empty one dropped"
    );
    let texts = of!(events, AssistantText);
    assert_eq!(texts[0].text, "Let me fix the greeting.");
    assert!(!texts[0].r#final);
    assert_eq!(texts[1].text, "Done: greeting fixed, tests pass.");
    assert!(texts[1].r#final);
    let last = texts.last().unwrap();
    assert!(last.is_error && last.text.contains("Login expired"));
}

#[test]
fn tool_calls() {
    let (_, events) = parse("mixed.jsonl");
    let calls = of!(events, ToolCall);
    let call = |id: &str| *calls.iter().find(|c| c.id == id).unwrap();
    assert_eq!(call("toolu_edit1").name, "Edit");
    assert_eq!(call("toolu_edit1").input["new_string"], "print('hello')\n");
    assert!(
        call("toolu_write1").input["file_path"]
            .as_str()
            .unwrap()
            .ends_with("test_hello.py")
    );
    assert_eq!(
        call("toolu_bash_ok").input["command"],
        "python -m pytest -q"
    );
    assert_eq!(call("toolu_bash_ok").summary, "$ python -m pytest -q");
    assert_eq!(call("toolu_bash_ok").caller.as_deref(), Some("direct"));
}

#[test]
fn server_tools_are_known_by_name_never_by_input_or_result() {
    // owner's note 5: the advisor runs on the API's side; its call is `server_tool_use`
    // and its result an `advisor_tool_result` block with encrypted content
    let (adapter, events) = parse("server_tools.jsonl");
    assert!(adapter.skipped().is_empty(), "{:?}", adapter.skipped());
    assert_eq!(
        notices(&events),
        [("server_tool".to_string(), "advisor".to_string())]
    );
    let all = serde_json::to_string(&events).unwrap();
    assert!(
        !all.contains("encrypted") && !all.contains("ZW5jcnlwdGVk"),
        "{all}"
    );
    // a call the API runs is not one Claude Code waits on
    assert!(of!(events, ToolCall).is_empty());
}

#[test]
fn notices_are_kept() {
    let (_, events) = parse("mixed.jsonl");
    let all = notices(&events);
    let has = |k: &str, t: &str| all.contains(&(k.to_string(), t.to_string()));
    assert!(has("command", "/model opus"));
    assert!(has("command_output", "Set model to Opus"));
    assert!(has(
        "task_notification",
        "Background command \"sleep 1\" completed (exit code 0)"
    ));
    assert!(has("interrupt", "Request interrupted by user"));
    assert!(all.iter().any(|(k, _)| k == "compact_summary"));
    assert!(
        !all.iter()
            .any(|(_, t)| t.contains("Caveat") || t.contains("Skill body"))
    );
}

#[test]
fn turn_duration_is_a_notice() {
    let (_, events) = parse("mixed.jsonl");
    assert!(notices(&events).contains(&("turn_duration".into(), "10500".into())));
}

#[test]
fn compaction() {
    let (_, events) = parse("mixed.jsonl");
    let compactions = of!(events, Compaction);
    assert_eq!(compactions.len(), 1);
    let c = compactions[0];
    assert_eq!(c.trigger.as_deref(), Some("auto"));
    assert_eq!((c.pre_tokens, c.post_tokens), (Some(967_897), Some(20_822)));
}

#[test]
fn sidechain_call_is_labelled_not_dropped() {
    let (_, events) = parse("mixed.jsonl");
    let side = events
        .iter()
        .find(|e| matches!(&e.body, EventBody::ToolCall(c) if c.id == "toolu_side"))
        .unwrap();
    assert!(side.sidechain);
}

#[test]
fn garbage_and_unknown_lines_are_ignored() {
    let mut adapter = ClaudeAdapter::new();
    for line in [
        &b""[..],
        b"\n",
        b"{broken",
        b"[1,2]",
        b"\"str\"",
        br#"{"type":"from-the-future","x":{}}"#,
        br#"{"type":"assistant"}"#,
        br#"{"type":"user","message":{"content":[{"type":"weird"}]}}"#,
        br#"{"type":"assistant","message":{"content":[1, null, {"type":"tool_use"}]}}"#,
        br#"{"type":"user","message":["x"]}"#,
    ] {
        assert!(
            adapter.feed(line).is_empty(),
            "{}",
            String::from_utf8_lossy(line)
        );
    }
}

#[test]
fn slash_command_logged_as_system_local_command() {
    let mut adapter = ClaudeAdapter::new();
    let events = feed_json(
        &mut adapter,
        json!({"type": "system", "subtype": "local_command",
               "content": "<local-command-stdout>Login successful</local-command-stdout>"}),
    );
    assert_eq!(
        notices(&events),
        [("command_output".into(), "Login successful".into())]
    );
}

#[test]
fn a_local_command_line_without_a_known_tag_starts_no_turn() {
    // issue 39: a `system` / `local_command` line whose content has none of the tags of
    // LOG_FORMAT §4 fell through to the prompt and started a turn
    let mut adapter = ClaudeAdapter::new();
    let events = feed_json(
        &mut adapter,
        json!({"type": "system", "subtype": "local_command", "content": "Compacted the conversation"}),
    );
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(adapter.meta().turns, 0);
    // a reminder before it is still a notice, and the rest still no prompt
    let events = feed_json(
        &mut adapter,
        json!({"type": "system", "subtype": "local_command",
               "content": "<system-reminder>be brief</system-reminder>plain text"}),
    );
    assert_eq!(
        notices(&events),
        [("system_reminder".into(), "be brief".into())]
    );
    assert_eq!(events.len(), 1);
    // the real prompt after them is the first turn
    let events = feed_json(
        &mut adapter,
        json!({"type": "user", "message": {"content": "hello"}}),
    );
    assert!(matches!(
        events[..],
        [Event {
            turn: 1,
            body: EventBody::UserPrompt(_),
            ..
        }]
    ));
    assert_eq!(adapter.meta().turns, 1);
}

#[test]
fn cost_state_line() {
    let mut adapter = ClaudeAdapter::new();
    let events = feed_json(
        &mut adapter,
        json!({"type": "cost-state", "totalCostUSD": 4.21, "totalAPIDuration": 1000,
               "totalDuration": 5000, "totalLinesAdded": 12, "totalLinesRemoved": 3,
               "modelUsage": {"claude-opus-5-5": {"inputTokens": 10}}}),
    );
    let cost = of!(events, CostState);
    assert_eq!(cost.len(), 1);
    assert_eq!(cost[0].total_usd, 4.21);
    assert_eq!((cost[0].api_ms, cost[0].wall_ms), (1000, 5000));
    assert_eq!((cost[0].lines_added, cost[0].lines_removed), (12, 3));
    assert!(cost[0].model_usage.contains_key("claude-opus-5-5"));
}

#[test]
fn custom_title_wins_over_ai_title() {
    let mut adapter = ClaudeAdapter::new();
    feed_json(
        &mut adapter,
        json!({"type": "ai-title", "aiTitle": "first"}),
    );
    assert_eq!(adapter.meta().title.as_deref(), Some("first"));
    feed_json(
        &mut adapter,
        json!({"type": "custom-title", "customTitle": "mine"}),
    );
    feed_json(
        &mut adapter,
        json!({"type": "ai-title", "aiTitle": "later"}),
    );
    assert_eq!(adapter.meta().title.as_deref(), Some("mine"));
}

// ---- drift detection ----------------------------------------------------------------

#[test]
fn unknown_shapes_are_counted_by_kind() {
    let mut adapter = ClaudeAdapter::new();
    feed_json(
        &mut adapter,
        json!({"type": "assistant", "message": {"content": [{"type": "hologram"}, {"type": "text", "text": "hi"}]}}),
    );
    feed_json(
        &mut adapter,
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "never", "content": "x"}]}}),
    );
    feed_json(
        &mut adapter,
        json!({"type": "telepathy", "message": {"content": "?"}}),
    );
    feed_json(
        &mut adapter,
        json!({"type": "queue-operation", "operation": "enqueue"}),
    );
    adapter.feed(b"{not json");
    adapter.feed(b"\n");
    let s = adapter.skipped();
    assert_eq!(s.get("block:hologram"), 1);
    assert_eq!(s.get("line:telepathy"), 1);
    assert_eq!(s.get("bad-json"), 1);
    assert_eq!(s.get("orphan-result"), 1);
    assert_eq!(s.total(), 4, "known noise and blank lines are not drift");
    assert!(s.summary(4).starts_with("4 unknown shapes in this log ("));
    assert_eq!(ClaudeAdapter::new().skipped().summary(4), "");
}

#[test]
fn the_kinds_of_unknown_shapes_are_bounded() {
    // issue 39: a log with many distinct `type` values (line or block) made one counter
    // and up to three shapes each, without end
    use ccboard_core::adapter::{KINDS_MAX, OTHER_KIND};
    let mut adapter = ClaudeAdapter::new();
    for i in 0..1000 {
        feed_json(
            &mut adapter,
            json!({"type": format!("future-{i}"), "message": {"content": "?"}}),
        );
    }
    // a kind seen before the bound still counts under its own name
    feed_json(
        &mut adapter,
        json!({"type": "future-0", "message": {"content": "?"}}),
    );
    let s = adapter.skipped();
    assert_eq!(s.total(), 1001, "nothing is lost from the total");
    assert_eq!(s.most_common().len(), KINDS_MAX + 1);
    assert_eq!(s.shapes().len(), KINDS_MAX + 1);
    assert_eq!(s.get("line:future-0"), 2);
    assert_eq!(s.get(&format!("line:future-{}", KINDS_MAX - 1)), 1);
    assert_eq!(s.get(&format!("line:future-{KINDS_MAX}")), 0);
    assert_eq!(s.get(OTHER_KIND), 1000 - KINDS_MAX as u64);
}

#[test]
fn fixtures_have_no_unknown_shapes() {
    // review ADP-9: every fixture, not a list that misses the ones added later; drift
    // has unknown shapes on purpose (its own tests) and mixed is checked below
    let mut names: Vec<String> = std::fs::read_dir(common::fixtures())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".jsonl") && n != "drift.jsonl" && n != "mixed.jsonl")
        .collect();
    names.sort();
    assert!(names.len() >= 11, "{names:?}");
    for name in &names {
        let (adapter, _) = parse(name);
        assert!(
            adapter.skipped().is_empty(),
            "{name}: {:?}",
            adapter.skipped()
        );
    }
    // malformed lines and a result without its call, on purpose
    let (adapter, _) = parse("mixed.jsonl");
    assert_eq!(adapter.skipped().get("bad-json"), 2);
    assert_eq!(adapter.skipped().get("orphan-result"), 1);
    assert_eq!(adapter.skipped().total(), 3);
}

// ---- tool results -------------------------------------------------------------------

fn results(events: &[Event]) -> HashMap<String, ToolResult> {
    of!(events, ToolResult)
        .into_iter()
        .map(|r| (r.tool_use_id.clone(), r.clone()))
        .collect()
}

#[test]
fn real_session_pairs_out_of_order_results() {
    // In tasks.jsonl a TaskUpdate result lands before the Bash result it followed.
    let (adapter, events) = parse("tasks.jsonl");
    let bash: Vec<&ToolResult> = of!(events, ToolResult)
        .into_iter()
        .filter(|r| r.tool.as_deref() == Some("Bash"))
        .collect();
    let outputs: Vec<&str> = bash.iter().map(|r| r.content.as_str()).collect();
    assert_eq!(outputs, ["one", "two", "three"]);
    assert!(bash.iter().all(|r| r.exit_code == Some(0) && !r.is_error));
    assert!(bash.iter().all(|r| r.duration_ms.is_some()));
    assert!(
        adapter.pending_ids().is_empty(),
        "every call got its result"
    );
}

#[test]
fn bash_results() {
    let (_, events) = parse("mixed.jsonl");
    let r = results(&events);
    let ok = &r["toolu_bash_ok"];
    assert_eq!(ok.content, "1 passed in 0.01s");
    assert_eq!(
        (ok.exit_code, ok.is_error, ok.duration_ms),
        (Some(0), false, Some(1500))
    );
    assert_eq!(ok.error_kind, ErrorKind::None);

    let fail = &r["toolu_bash_fail"];
    assert!(fail.is_error);
    assert_eq!(fail.exit_code, Some(2));
    assert_eq!(fail.error_kind, ErrorKind::ExitCode);
    assert!(
        fail.content.starts_with("python: can't open file"),
        "Exit code prefix stripped"
    );

    let grep = &r["toolu_grep"];
    assert!(!grep.is_error);
    assert_eq!(grep.benign_nonzero.as_deref(), Some("No matches found"));
    assert_eq!(grep.exit_code, None);

    let denied = &r["toolu_denied"];
    assert!(denied.is_error && denied.exit_code.is_none());
    assert_eq!(denied.error_kind, ErrorKind::Denied);
    assert_eq!(
        denied.data[RAW_DATA_KEY], "User rejected tool use",
        "a string toolUseResult is kept"
    );

    let big = &r["toolu_big"];
    let spilled = big
        .spilled_path
        .as_ref()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(spilled.ends_with("/tool-results/b1.txt"));
    assert_eq!(big.content, "line 1", "wrapper stripped, preview kept");
}

#[test]
fn edit_and_write_results_keep_structured_data() {
    let (_, events) = parse("mixed.jsonl");
    let r = results(&events);
    let edit = &r["toolu_edit1"];
    assert_eq!(edit.tool.as_deref(), Some("Edit"));
    assert!(!edit.is_error, "is_error absent in the log means false");
    let lines = &edit.data["structuredPatch"][0]["lines"];
    assert_eq!(lines.as_array().unwrap().last().unwrap(), "+print('hello')");
    assert_eq!(r["toolu_write1"].data["type"], "create");
}

#[test]
fn tool_result_data_is_trimmed_to_what_the_board_uses() {
    let (_, events) = parse("mixed.jsonl");
    let r = results(&events);
    let write = &r["toolu_write1"].data;
    assert!(!write.contains_key("content") && !write.contains_key("originalFile"));
    assert_eq!(write["type"], "create");
    let edit = &r["toolu_edit1"].data;
    assert!(!edit.contains_key("oldString") && !edit.contains_key("originalFile"));
    assert!(edit.contains_key("structuredPatch"));
    let bash = &r["toolu_bash_ok"].data;
    assert_eq!(bash["stdout"], "1 passed in 0.01s");
    assert!(!bash.contains_key("noOutputExpected"));
}

#[test]
fn list_content_result_with_image() {
    let (_, events) = parse("mixed.jsonl");
    let shot = &results(&events)["toolu_shot"];
    assert_eq!(
        (shot.content.as_str(), shot.images),
        ("Screenshot taken", 1)
    );
}

#[test]
fn sidechain_result_is_labelled() {
    let (_, events) = parse("mixed.jsonl");
    let side = events
        .iter()
        .find(|e| matches!(&e.body, EventBody::ToolResult(r) if r.tool_use_id == "toolu_side"))
        .unwrap();
    assert!(side.sidechain);
    assert_eq!(results(&events)["toolu_side"].tool.as_deref(), Some("Read"));
}

#[test]
fn a_successful_command_that_prints_exit_code_keeps_its_first_line() {
    // issue 39 (sweep 3, finding 2): `echo "Exit code 3"` ended well, yet its result had
    // exit code 3 and no first line. LOG_FORMAT 5: the prefix is written on errors only
    let mut adapter = ClaudeAdapter::new();
    let result = |id: &str, is_error: bool| {
        json!({"type": "user", "message": {"content": [{
            "type": "tool_result", "tool_use_id": id, "is_error": is_error,
            "content": "Exit code 3\nthe rest",
        }]}, "toolUseResult": {"stdout": "Exit code 3\nthe rest", "stderr": ""}})
    };
    let mut events = feed_json(&mut adapter, result("printed", false));
    events.extend(feed_json(&mut adapter, result("failed", true)));
    let r = results(&events);
    let printed = &r["printed"];
    assert_eq!(printed.content, "Exit code 3\nthe rest");
    assert_eq!(printed.exit_code, Some(0));
    // a failed command's prefix is its exit code, as before
    let failed = &r["failed"];
    assert_eq!(
        (failed.exit_code, failed.content.as_str()),
        (Some(3), "the rest")
    );
}

#[test]
fn result_without_seen_call() {
    // The follower started late: the call was never seen.
    let (_, events) = parse("mixed.jsonl");
    let r = &results(&events)["toolu_unseen"];
    assert_eq!((r.tool.as_deref(), r.duration_ms), (None, None));
}

#[test]
fn ask_user_question_answers_are_kept() {
    let (_, events) = parse("questions.jsonl");
    let r = &results(&events)["toolu_ask1"];
    let answers = r.data["answers"].as_object().unwrap();
    assert_eq!(answers["Which test runner should the demo use?"], "pytest");
}

#[test]
fn second_result_for_one_call_is_a_notice() {
    let (_, events) = parse("interrupted.jsonl");
    assert_eq!(of!(events, ToolCall).len(), 1);
    let rs = of!(events, ToolResult);
    assert_eq!(rs.len(), 1);
    assert_eq!(rs[0].content, "done");
    assert!(!rs[0].is_error);
    let interrupted: Vec<&Event> = events
        .iter()
        .filter(|e| matches!(&e.body, EventBody::Notice(n) if n.kind == "interrupted"))
        .collect();
    assert_eq!(interrupted.len(), 1);
    let EventBody::Notice(n) = &interrupted[0].body else {
        unreachable!()
    };
    assert_eq!(n.text, "Request interrupted by user for tool use");
    assert_eq!(interrupted[0].turn, 1);
    assert_eq!(
        interrupted[0].ts.as_deref(),
        Some("2026-11-25T10:00:11.000Z")
    );
}

#[test]
fn second_plain_result_is_counted() {
    let mut adapter = ClaudeAdapter::new();
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t1", "name": "Bash"}]}});
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t1", "content": "ok"}]}});
    feed_json(&mut adapter, call);
    assert_eq!(feed_json(&mut adapter, result.clone()).len(), 1);
    assert!(feed_json(&mut adapter, result).is_empty());
    assert_eq!(adapter.skipped().get("second-result"), 1);
}

#[test]
fn answered_and_pending_ids_are_bounded() {
    let mut adapter = ClaudeAdapter::with_max_ids(3);
    for i in 0..5 {
        feed_json(
            &mut adapter,
            json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": format!("t{i}"), "name": "Bash"}]}}),
        );
    }
    assert_eq!(adapter.pending_ids(), ["t2", "t3", "t4"]);
    for id in ["t2", "t3", "t4", "t9"] {
        feed_json(
            &mut adapter,
            json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": id, "content": "ok"}]}}),
        );
    }
    assert_eq!(adapter.answered_ids(), ["t3", "t4", "t9"]);
}

#[test]
fn the_last_todo_list_without_parsing_every_line() {
    // review.md B.8: the hook reads only the lines that can make a to-do list; it must
    // find the same list as a full reading, task tools (built from every create and
    // update) included, with unrelated lines in between; bashmode.jsonl ends with a
    // file-history-snapshot line whose only time is snapshot.timestamp (review ADP-3)
    use ccboard_core::adapter::claude::last_todos_in_log;
    let full = |bytes: &[u8]| {
        let mut a = ClaudeAdapter::new();
        let mut last = None;
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            for e in a.feed(line) {
                if let EventBody::TodoUpdate(u) = e.body {
                    last = Some(u);
                }
            }
        }
        (last, a.meta().last.clone())
    };
    let dir = common::fixtures();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "jsonl") {
            let bytes = std::fs::read(&path).unwrap();
            assert_eq!(last_todos_in_log(&bytes), full(&bytes), "{path:?}");
        }
    }
    let tasks = std::fs::read(dir.join("tasks.jsonl")).unwrap();
    let pad = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "other", "content": "x".repeat(100_000)}]}});
    let mut padded = Vec::new();
    for line in tasks.split_inclusive(|b| *b == b'\n') {
        padded.extend_from_slice(line);
        padded.extend_from_slice(format!("{pad}\n").as_bytes());
    }
    let (got, _) = last_todos_in_log(&padded);
    assert!(got.as_ref().is_some_and(|u| u.items.len() > 1), "{got:?}");
    assert_eq!(last_todos_in_log(&padded), full(&padded));
}

#[test]
fn drift_keeps_shapes_never_values() {
    // phase 9.5a: what the adapter did not understand, as keys and JSON types, so it can
    // be written into docs/LOG_FORMAT.md without anything from the log
    let (adapter, _) = parse("drift.jsonl");
    let shapes = adapter.skipped().shapes();
    assert_eq!(
        shapes.get("block:hologram").map(Vec::as_slice),
        Some([r#"{"type": string, "data": string}"#.to_string()].as_slice())
    );
    let text = format!("{shapes:?}");
    let log = std::fs::read_to_string(common::fixtures().join("drift.jsonl")).unwrap();
    for value in ["\"x\"", "slow", "Run the", "msg_1", "toolu_01"] {
        assert!(log.contains(value.trim_matches('"')));
        assert!(
            !text.contains(value.trim_matches('"').trim_matches('\\')),
            "{value} in {text}"
        );
    }
}

#[test]
fn a_shape_is_keys_and_types_to_a_few_levels() {
    use ccboard_core::adapter::shape;
    let v = json!({"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": "secret words"}]},
        "n": 3, "ok": true, "none": null, "empty": [], "deep": {"a": {"b": {"c": {"d": 1}}}},
        "Which test runner?": "pytest"});
    let s = shape(&v);
    assert_eq!(
        s,
        r#"{"type": string, "message": object{"role": string, "content": array[object{"type": string, "text": string}]}, "n": number, "ok": bool, "none": null, "empty": array[], "deep": object{"a": object{"b": object}}, …: string}"#
    );
    assert!(!s.contains("secret") && !s.contains("pytest") && !s.contains("Which"));
}

#[test]
fn release_builds_unwind_so_an_adapter_panic_costs_one_line() {
    // review ADP-1: `feed` catches a panic per line (Decisions 1.2), which does nothing
    // when the release profile aborts on panic; the counting itself is tested in
    // adapter/claude/mod.rs (tests always unwind, whatever the profile says)
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml")).unwrap();
    let release = manifest
        .split("[profile.release]")
        .nth(1)
        .expect("a [profile.release] section");
    let release = release.split("\n[").next().unwrap();
    assert!(
        !release
            .lines()
            .any(|l| l.replace(' ', "") == "panic=\"abort\""),
        "[profile.release] aborts on panic:{release}"
    );
}

#[test]
fn bash_mode_failed_commands_and_reminders_start_no_turn() {
    // review ADP-2: `! cmd` (bash mode) is logged as user text <bash-input>, then
    // <bash-stdout>/<bash-stderr>; a failed slash command's output is
    // <local-command-stderr>; <system-reminder> text is injected, not typed. Each was a
    // UserPrompt and a new turn. The owner's logs have <bash-input>, <bash-stdout> and
    // <system-reminder> (survey of 2026-12-03); the two stderr tags are from the finding.
    let (adapter, events) = parse("bashmode.jsonl");
    let prompts: Vec<String> = of!(events, UserPrompt)
        .iter()
        .map(|p| p.text.clone())
        .collect();
    assert_eq!(prompts, ["List the files", "Now run the tests"]);
    assert_eq!(adapter.meta().turns, 2);
    let shown: Vec<(String, String)> = notices(&events)
        .into_iter()
        .filter(|(k, _)| k != "system_reminder")
        .collect();
    assert_eq!(
        shown,
        [
            ("command".into(), "! ls -a".into()),
            ("command_output".into(), ".\n..\nMakefile\nsrc".into()),
            ("command".into(), "! cat missing.txt".into()),
            (
                "command_output".into(),
                "cat: missing.txt: No such file or directory".into()
            ),
            ("command".into(), "/nosuch".into()),
            ("command_output".into(), "Unknown command: /nosuch".into()),
        ]
    );
    let reminders = notices(&events)
        .into_iter()
        .filter(|(k, _)| k == "system_reminder")
        .count();
    assert_eq!(reminders, 2);
    // the reminders and the bash lines are all in turn 1; the last prompt opens turn 2
    assert!(events.iter().filter(|e| e.seq < 9).all(|e| e.turn == 1));
}

#[test]
fn a_subagents_prompt_is_no_turn_of_the_session() {
    // review ADP-6: a sidechain user line (the prompt a subagent was given, when its lines
    // are inline) was a UserPrompt and turn + 1, so every later event had the wrong turn
    let (adapter, events) = parse("agents.jsonl");
    let prompts: Vec<String> = of!(events, UserPrompt)
        .iter()
        .map(|p| p.text.clone())
        .collect();
    assert_eq!(prompts, ["Review the parser and the tests in parallel"]);
    assert_eq!(adapter.meta().turns, 1);
    assert!(notices(&events).contains(&(
        "subagent_prompt".into(),
        "Time a clean build three times.".into()
    )));
}

#[test]
fn a_shape_keeps_no_key_of_a_map_keyed_by_data() {
    // review ADP-7: a map keyed by data kept every key that looked like a name: a
    // one-word answer, a model name, a file name (the owner's survey of 2026-12-03
    // printed "Makefile" from a snapshot's trackedFileBackups)
    use ccboard_core::adapter::shape;
    let v = json!({"type": "x",
        "answers": {"Proceed": "yes"},
        "modelUsage": {"claude-opus-5-5": {"inputTokens": 1}},
        "snapshot": {"trackedFileBackups": {"Makefile": {"version": 1}}},
        "env": {"AWS_PROFILE": "prod", "HOME": "/Users/dev"}});
    let s = shape(&v);
    for value in ["Proceed", "claude-opus", "Makefile", "AWS_PROFILE", "HOME"] {
        assert!(!s.contains(value), "{value} in {s}");
    }
    assert_eq!(
        s,
        r#"{"type": string, "answers": object{…: string}, "modelUsage": object{…: object{"inputTokens": number}}, "snapshot": object{"trackedFileBackups": object{…: object}}, "env": object{…: string}}"#
    );
}

#[test]
fn assistant_content_as_text_or_blocks_and_the_pending_call_keep_their_input() {
    // review ADP-8 (performance: the line is read by reference now, not copied); the
    // behaviour it must keep: string content is one text, block content gives its
    // blocks, and a pending call keeps its whole input
    let mut a = ClaudeAdapter::new();
    let text = feed_json(
        &mut a,
        json!({"type": "assistant", "message": {"content": "plain answer", "stop_reason": "end_turn"}}),
    );
    assert_eq!(of!(text, AssistantText)[0].text, "plain answer");
    let big = "x".repeat(100_000);
    let blocks = feed_json(
        &mut a,
        json!({"type": "assistant", "message": {"stop_reason": "tool_use", "content": [
            {"type": "text", "text": "writing"},
            {"type": "tool_use", "id": "w1", "name": "Write", "input": {"file_path": "/p/a", "content": big}}]}}),
    );
    assert_eq!(of!(blocks, AssistantText)[0].text, "writing");
    assert_eq!(of!(blocks, ToolCall)[0].input["content"], big.as_str());
    assert_eq!(a.pending_calls()[0].input["content"], big.as_str());
}

#[test]
fn a_queued_prompt_as_blocks_is_a_prompt_and_any_other_shape_is_counted() {
    // review ADP-10: a queued_command whose prompt is not a string (a pasted image makes
    // it a list of blocks) gave no event and no drift count
    let mut a = ClaudeAdapter::new();
    let queued = |prompt: serde_json::Value| {
        json!({"type": "attachment", "timestamp": "2026-11-24T10:00:05.000Z",
               "attachment": {"type": "queued_command", "commandMode": "prompt", "prompt": prompt}})
    };
    let events = feed_json(
        &mut a,
        queued(json!([{"type": "text", "text": "and this screenshot"},
                      {"type": "image", "source": {"type": "base64", "data": "AAAA"}}])),
    );
    let prompts = of!(events, UserPrompt);
    assert_eq!(prompts.len(), 1, "{events:?}");
    assert_eq!(
        (
            prompts[0].text.as_str(),
            prompts[0].queued,
            prompts[0].images
        ),
        ("and this screenshot", true, 1)
    );
    assert!(feed_json(&mut a, queued(json!(42))).is_empty());
    assert_eq!(a.skipped().get("attachment:queued_command"), 1);
}

#[test]
fn an_answer_forgets_the_calls_that_never_got_a_result() {
    // issue 26: Claude Code killed during a command, then resumed in the same file: the
    // call has no result for good, and the session read "working" (and was read again
    // from that turn) for ever
    let mut adapter = ClaudeAdapter::new();
    let call = |id: &str, side: bool| {
        json!({"type": "assistant", "isSidechain": side,
        "message": {"stop_reason": "tool_use",
                    "content": [{"type": "tool_use", "id": id, "name": "Bash"}]}})
    };
    let text = |stop: Value, side: bool| {
        json!({"type": "assistant", "isSidechain": side,
        "message": {"stop_reason": stop, "content": [{"type": "text", "text": "Done."}]}})
    };
    feed_json(&mut adapter, call("killed", false));
    feed_json(&mut adapter, call("agents", true));
    // text before more calls, a line with no stop reason yet, a subagent's answer: no end
    feed_json(&mut adapter, text(json!("tool_use"), false));
    feed_json(&mut adapter, text(Value::Null, false));
    feed_json(&mut adapter, text(json!("end_turn"), true));
    assert_eq!(adapter.pending_ids(), ["killed", "agents"]);
    // the main thread's answer: nothing of its own is still running; a subagent may be
    feed_json(&mut adapter, text(json!("end_turn"), false));
    assert_eq!(adapter.pending_ids(), ["agents"]);
}

// ---- a lone surrogate escape (serde_json refuses the whole line) ------------------

/// The prompt texts of one user line whose JSON string content is `content` (given as
/// it is written in the log, escapes and all), and how many lines were counted as bad.
fn prompt_with(content: &str) -> (Vec<String>, u64) {
    let mut adapter = ClaudeAdapter::new();
    let line = format!(r#"{{"type":"user","message":{{"role":"user","content":"{content}"}}}}"#);
    let events = adapter.feed(line.as_bytes());
    let texts = of!(events, UserPrompt)
        .iter()
        .map(|p| p.text.clone())
        .collect();
    (texts, adapter.skipped().get("bad-json"))
}

#[test]
fn a_lone_high_surrogate_escape_costs_one_character_not_the_line() {
    let (texts, bad) = prompt_with(r"cut here \ud83d and on");
    assert_eq!(texts, ["cut here \u{fffd} and on"]);
    assert_eq!(bad, 0);
    // at the string's end, in capitals, and before an escape that is no surrogate
    let (texts, _) = prompt_with(r"end \uD83D");
    assert_eq!(texts, ["end \u{fffd}"]);
    let (texts, _) = prompt_with(r"\ud83d\u00e9\n");
    assert_eq!(texts, ["\u{fffd}é\n"]);
}

#[test]
fn a_lone_low_surrogate_escape_costs_one_character_not_the_line() {
    let (texts, bad) = prompt_with(r"cut here \ude00 and on");
    assert_eq!(texts, ["cut here \u{fffd} and on"]);
    assert_eq!(bad, 0);
    // a pair the wrong way round is two lone ones
    let (texts, _) = prompt_with(r"\ude00\ud83d");
    assert_eq!(texts, ["\u{fffd}\u{fffd}"]);
}

#[test]
fn a_valid_surrogate_pair_is_left_when_a_lone_one_is_replaced() {
    // alone, the pair parses as before
    let (texts, bad) = prompt_with(r"\ud83d\ude00");
    assert_eq!((texts, bad), (vec!["😀".to_string()], 0));
    // next to a lone one: only the lone one goes, also a high right before the pair
    let (texts, bad) = prompt_with(r"\ud83d\ude00 \ud83d \ud83d\ud83d\ude00");
    assert_eq!(texts, ["😀 \u{fffd} \u{fffd}😀"]);
    assert_eq!(bad, 0);
}

#[test]
fn an_escaped_backslash_before_ud83d_is_text_not_an_escape() {
    // alone, the six characters `\ud83d` are read as before
    let (texts, bad) = prompt_with(r"\\ud83d");
    assert_eq!((texts, bad), (vec![r"\ud83d".to_string()], 0));
    // next to a lone surrogate they stay, after one backslash pair or two
    let (texts, bad) = prompt_with(r"\\ud83d \\\\ude00 \ud83d");
    assert_eq!(texts, [r"\ud83d \\ude00 ".to_string() + "\u{fffd}"]);
    assert_eq!(bad, 0);
}

#[test]
fn a_line_bad_for_another_reason_is_still_counted_once() {
    let mut adapter = ClaudeAdapter::new();
    let events = adapter.feed(br#"{"type":"user","message":{"content":"\ud83d cut"#);
    assert!(events.is_empty());
    assert_eq!(adapter.skipped().get("bad-json"), 1);
    assert_eq!(adapter.lines_seen(), 1);
}
