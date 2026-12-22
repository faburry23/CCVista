use std::collections::HashMap;

use ccboard_core::state::Slice;
use ccboard_core::state::diff::DiffKind;
use ccboard_core::state::versions::{first_originals_from_log, originals_from_log, versions};
use serde_json::{Value, json};

use super::{events_of, state_of, state_of_events};

/// The reference's touch-map session: a read, an edit, a create, a sed.
fn session(root: &str) -> Vec<Value> {
    let mut lines = vec![
        json!({"type": "user", "timestamp": "2026-11-24T10:00:00.000Z", "cwd": root, "message": {"content": "go"}}),
    ];
    let mut tool = |n: usize, name: &str, input: Value, data: Value| {
        let id = format!("t{n}");
        lines.push(json!({"type": "assistant", "timestamp": "2026-11-24T10:00:01.000Z",
            "message": {"content": [{"type": "tool_use", "id": id, "name": name, "input": input}]}}));
        lines.push(json!({"type": "user", "timestamp": "2026-11-24T10:00:02.000Z",
            "message": {"content": [{"type": "tool_result", "tool_use_id": id, "content": "ok", "is_error": false}]},
            "toolUseResult": data}));
    };
    let p = |f: &str| format!("{root}/{f}");
    tool(
        1,
        "Read",
        json!({"file_path": p("notes.txt")}),
        json!({"type": "text"}),
    );
    tool(
        2,
        "Edit",
        json!({"file_path": p("src/app.py"), "old_string": "print('hi')", "new_string": "print('hello')"}),
        json!({"filePath": p("src/app.py"), "structuredPatch": [{"oldStart": 1, "oldLines": 1, "newStart": 1, "newLines": 1,
               "lines": ["-print('hi')", "+print('hello')"]}]}),
    );
    tool(
        3,
        "Write",
        json!({"file_path": p("new.py"), "content": "x = 1\n"}),
        json!({"type": "create", "filePath": p("new.py"), "content": "x = 1\n", "structuredPatch": []}),
    );
    tool(
        4,
        "Bash",
        json!({"command": "sed -i '' s/demo/Demo/ README.md"}),
        json!({"stdout": "", "bashEditDiff": {"files": [{"filePath": p("README.md"),
               "hunks": [{"oldStart": 1, "oldLines": 1, "newStart": 1, "newLines": 1, "lines": ["-# demo", "+# Demo"]}]}]}}),
    );
    tool(
        5,
        "Read",
        json!({"file_path": "/etc/hosts"}),
        json!({"type": "text"}),
    );
    lines
}

#[test]
fn touch_map() {
    let (state, _, _) = state_of_events(events_of(session("/p")));
    let f = |p: &str| state.files.get(p).unwrap();
    assert_eq!(f("/p/notes.txt").reads, 1);
    assert!(!f("/p/notes.txt").changed());
    assert_eq!(f("/p/src/app.py").edits, 1);
    assert!(f("/p/new.py").created);
    assert_eq!(f("/p/README.md").by_command, 1);
    assert!(state.files.get("/etc/hosts").is_some());
    let v = &f("/p/src/app.py").versions;
    assert_eq!(
        (v.len(), v[0].kind, v[0].added, v[0].removed),
        (1, DiffKind::Edit, 1, 1)
    );
}

#[test]
fn snapshot() {
    let (state, _, _) = state_of("mixed.jsonl");
    insta::assert_json_snapshot!("files", state.files.snapshot());
}

#[test]
fn versions_rebuild_each_step() {
    let p = "/x/app.py";
    let edit = |i: usize, old: &str, new: &str, patch: Option<Value>| {
        let mut data = json!({"filePath": p});
        if let Some(patch) = patch {
            data["structuredPatch"] = patch;
        }
        vec![
            json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": format!("e{i}"), "name": "Edit",
                   "input": {"file_path": p, "old_string": old, "new_string": new}}]}}),
            json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": format!("e{i}"), "content": "ok"}]},
                   "toolUseResult": data}),
        ]
    };
    let patch = json!([{"oldStart": 1, "oldLines": 2, "newStart": 1, "newLines": 2, "lines": [" a", "-b", "+B"]}]);
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend(edit(1, "b", "B", Some(patch)));
    lines.push(json!({"type": "user", "message": {"content": "two"}}));
    lines.extend(edit(3, "c", "C", None));
    lines.push(json!({"type": "user", "message": {"content": "three"}}));
    lines.push(json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "w", "name": "Write", "input": {"file_path": p, "content": "fresh\n"}}]}}));
    lines.push(json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "w", "content": "ok"}]}, "toolUseResult": {"filePath": p, "type": "update"}}));
    let events = events_of(lines);
    let originals = HashMap::from([("e1".to_string(), Some("a\nb\nc\n".to_string()))]);
    let vs = versions(&events, p, &originals);
    let kinds: Vec<(u32, &str)> = vs.iter().map(|v| (v.turn, v.kind)).collect();
    assert_eq!(kinds, [(1, "edit"), (2, "edit"), (3, "write")]);
    let after: Vec<Option<&str>> = vs.iter().map(|v| v.after.as_deref()).collect();
    assert_eq!(
        after,
        [Some("a\nB\nc\n"), Some("a\nB\nC\n"), Some("fresh\n")]
    );
    assert_eq!(
        (vs[0].before.as_deref(), vs[0].added, vs[0].removed),
        (Some("a\nb\nc\n"), 1, 1)
    );
    assert_eq!(
        versions(&events, p, &HashMap::new())[0].after,
        None,
        "unknown start: nothing to apply to"
    );
}

#[test]
fn originals_come_from_the_raw_log() {
    let log = super::common::fixtures().join("mixed.jsonl");
    let got = originals_from_log(&log, "/Users/dev/demo/hello.py");
    assert_eq!(
        got,
        HashMap::from([(
            "toolu_edit1".to_string(),
            Some("import sys\nprint('helo')\n".to_string())
        )])
    );
}

#[test]
fn a_notebook_edit_marks_the_notebook_changed() {
    // review STA-9: NotebookEdit was queued, then dropped at its result (not a file
    // change, and its path is `notebook_path`)
    use ccboard_core::model::{Event, EventBody, ToolCall, ToolResult};
    use ccboard_core::state::State;
    let at = |seq: u64, body: EventBody| Event {
        turn: 2,
        seq,
        ts: None,
        sidechain: false,
        uuid: None,
        body,
    };
    let mut state = State::default();
    state.apply(&at(
        7,
        EventBody::ToolCall(ToolCall {
            id: "nb1".into(),
            name: "NotebookEdit".into(),
            input: serde_json::json!({"notebook_path": "/p/a.ipynb", "new_source": "x = 1", "cell_id": "c3"}),
            ..Default::default()
        }),
    ));
    state.apply(&at(
        8,
        EventBody::ToolResult(ToolResult {
            tool_use_id: "nb1".into(),
            content: "Updated cell c3".into(),
            ..Default::default()
        }),
    ));
    let nb = state
        .files
        .get("/p/a.ipynb")
        .expect("the notebook is listed");
    assert_eq!((nb.edits, nb.changed()), (1, true));
    assert_eq!(nb.versions.len(), 1);
    assert_eq!(nb.versions[0].call_id, "nb1");
}

#[test]
fn a_version_is_at_its_calls_line() {
    // review STA-10: `Version.seq` and `last_seq` were the result's line, so a selection
    // made on the call's line found no file (the reference and versions.rs use the call's)
    use ccboard_core::model::{Event, EventBody, ToolCall, ToolResult};
    use ccboard_core::state::State;
    let at = |seq: u64, body: EventBody| Event {
        turn: 3,
        seq,
        ts: None,
        sidechain: false,
        uuid: None,
        body,
    };
    let mut state = State::default();
    state.apply(&at(
        5,
        EventBody::ToolCall(ToolCall {
            id: "e1".into(),
            name: "Edit".into(),
            input: serde_json::json!({"file_path": "/p/a.py", "old_string": "x = 1", "new_string": "x = 2"}),
            ..Default::default()
        }),
    ));
    state.apply(&at(
        9,
        EventBody::ToolResult(ToolResult {
            tool_use_id: "e1".into(),
            content: "ok".into(),
            ..Default::default()
        }),
    ));
    let f = state.files.get("/p/a.py").unwrap();
    assert_eq!((f.versions[0].seq, f.last_seq), (5, 5));
}

#[test]
fn one_pass_finds_each_files_first_original() {
    // review STA-16: the review export read the whole log once per changed file; one
    // pass now finds what `versions` uses (each file's first change's original)
    let log = super::common::fixtures().join("mixed.jsonl");
    let all = first_originals_from_log(&log);
    let one = originals_from_log(&log, "/Users/dev/demo/hello.py");
    assert_eq!(all.get("toolu_edit1"), one.get("toolu_edit1"));
    assert!(all.contains_key("toolu_edit1"));
}

#[test]
fn a_diff_of_two_unrelated_long_texts_keeps_its_counts() {
    // review STA-16: the diff now has a deadline; past it the diff may be larger, never
    // wrong: every old line removed and every new line added
    use ccboard_core::state::diff::line_counts;
    let old: String = (0..10_000).map(|i| format!("old {i}\n")).collect();
    let new: String = (0..10_000).map(|i| format!("new {i}\n")).collect();
    assert_eq!(line_counts(&old, &new), (10_000, 10_000));
}

#[test]
fn a_files_diff_over_a_turn_or_the_session() {
    // owner's note 11: the diff Ctrl+O opens in the editor
    use ccboard_core::export::review::{DiffScope, NoDiff, file_diff};
    let p = "/x/app.py";
    let edit = |i: usize, old: &str, new: &str| {
        vec![
            json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": format!("e{i}"), "name": "Edit",
                   "input": {"file_path": p, "old_string": old, "new_string": new}}]}}),
            json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": format!("e{i}"), "content": "ok"}]},
                   "toolUseResult": {"filePath": p}}),
        ]
    };
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend(edit(1, "b", "B"));
    lines.push(json!({"type": "user", "message": {"content": "two"}}));
    lines.extend(edit(3, "c", "C"));
    let events = events_of(lines);
    let originals = HashMap::from([("e1".to_string(), Some("a\nb\nc\n".to_string()))]);
    let diff = |scope| file_diff(&events, p, scope, &originals, "app.py");
    assert_eq!(
        diff(DiffScope::Turn(2)).unwrap(),
        [
            "--- a/app.py",
            "+++ b/app.py",
            "@@ -1,3 +1,3 @@",
            " a",
            " B",
            "-c",
            "+C"
        ]
    );
    assert_eq!(
        diff(DiffScope::Session).unwrap(),
        [
            "--- a/app.py",
            "+++ b/app.py",
            "@@ -1,3 +1,3 @@",
            " a",
            "-b",
            "-c",
            "+B",
            "+C"
        ]
    );
    // a turn that did not change it, a file never changed
    assert_eq!(diff(DiffScope::Turn(3)), Err(NoDiff::NoSuchFile));
    assert_eq!(
        file_diff(
            &events,
            "/x/other.py",
            DiffScope::Session,
            &originals,
            "other.py"
        ),
        Err(NoDiff::NoSuchFile)
    );
    // without the content before the first change it cannot be rebuilt
    assert_eq!(
        file_diff(&events, p, DiffScope::Session, &HashMap::new(), "app.py"),
        Err(NoDiff::CannotRebuild)
    );
    // a turn that changed it and changed it back
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend(edit(1, "b", "B"));
    lines.extend(edit(2, "B", "b"));
    let events = events_of(lines);
    assert_eq!(
        file_diff(&events, p, DiffScope::Turn(1), &originals, "app.py"),
        Err(NoDiff::NoDifference)
    );
}

/// Log lines of one Bash call whose result says it edited `path` with one hunk.
fn bash_edit(id: &str, path: &str, old_start: u64, lines: &[&str]) -> Vec<serde_json::Value> {
    vec![
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": id, "name": "Bash",
               "input": {"command": "python3 fix.py"}}]}}),
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": id, "content": ""}]},
               "toolUseResult": {"stdout": "", "bashEditDiff": {"files": [{"filePath": path,
                   "hunks": [{"oldStart": old_start, "newStart": old_start, "lines": lines}]}]}}}),
    ]
}

#[test]
fn a_later_edit_s_original_anchors_the_versions_again() {
    // issue 12: the text was seeded only at a file's first change, so one change the log
    // has no fitting patch for left every later version unknown
    let p = "/x/app.py";
    let edit = |id: &str, old: &str, new: &str| {
        vec![
            json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": id, "name": "Edit",
                   "input": {"file_path": p, "old_string": old, "new_string": new}}]}}),
            json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": id, "content": "ok"}]},
                   "toolUseResult": {"filePath": p}}),
        ]
    };
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend(edit("e1", "b", "B"));
    // something outside the log rewrote the file: this hunk does not fit "a\nB\nc\n"
    lines.extend(bash_edit("b2", p, 1, &["-zzz", "+yyy"]));
    lines.extend(edit("e3", "two", "TWO"));
    // an edit whose result has a null original is no anchor: still unknown after a misfit
    lines.extend(bash_edit("b4", p, 1, &["-nope", "+never"]));
    lines.extend(edit("e5", "x", "y"));
    let events = events_of(lines);
    let originals = HashMap::from([
        ("e1".to_string(), Some("a\nb\nc\n".to_string())),
        ("e3".to_string(), Some("one\ntwo\n".to_string())),
        ("e5".to_string(), None),
    ]);
    let got: Vec<(Option<String>, Option<String>)> = versions(&events, p, &originals)
        .into_iter()
        .map(|v| (v.before, v.after))
        .collect();
    let s = |t: &str| Some(t.to_string());
    assert_eq!(
        got,
        [
            (s("a\nb\nc\n"), s("a\nB\nc\n")),
            (s("a\nB\nc\n"), None), // the misfit: unknown, never wrong
            (s("one\ntwo\n"), s("one\nTWO\n")), // anchored again by e3's original
            (s("one\nTWO\n"), None),
            (None, None), // a null original says nothing here
        ]
    );
}

#[test]
fn a_diff_that_cannot_be_rebuilt_shows_the_changes_as_the_log_has_them() {
    // issue 12: Ctrl+O 2 and 3 refused ("the file could not be rebuilt from the log") on
    // a file changed through Bash, though the log has each change's own hunks
    use ccboard_core::export::review::{DiffScope, NoDiff, file_diff};
    let p = "/x/TODO.md";
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend(bash_edit("b1", p, 4, &[" keep", "-old", "+new"]));
    lines.push(json!({"type": "user", "message": {"content": "two"}}));
    lines.extend(bash_edit("b2", p, 9, &["+added"]));
    let events = events_of(lines);
    let none = HashMap::new();
    let diff = |scope| file_diff(&events, p, scope, &none, "TODO.md");
    let turn = diff(DiffScope::Turn(2)).unwrap();
    assert!(turn[0].starts_with("# TODO.md: not rebuilt"), "{turn:?}");
    assert_eq!(
        turn[1..],
        [
            "# turn 2 · bash",
            "--- a/TODO.md",
            "+++ b/TODO.md",
            "@@ -9,0 +9,1 @@",
            "+added"
        ]
    );
    // the session: each change under its own header, in the log's order, never stacked
    let session = diff(DiffScope::Session).unwrap();
    assert_eq!(
        session[1..],
        [
            "# turn 1 · bash",
            "--- a/TODO.md",
            "+++ b/TODO.md",
            "@@ -4,2 +4,2 @@",
            " keep",
            "-old",
            "+new",
            "# turn 2 · bash",
            "--- a/TODO.md",
            "+++ b/TODO.md",
            "@@ -9,0 +9,1 @@",
            "+added"
        ]
    );
    // a turn with no change to it is still that, not a fallback
    assert_eq!(diff(DiffScope::Turn(3)), Err(NoDiff::NoSuchFile));
    // a change the log has no hunks for is said, not left out; a created file's content
    // is the call's own, all of it added
    let q = "/x/new.md";
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend([
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "w1", "name": "Write",
               "input": {"file_path": q, "content": "a\nb\n"}}]}}),
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "w1", "content": "ok"}]},
               "toolUseResult": {"type": "create", "filePath": q, "structuredPatch": []}}),
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "e2", "name": "Edit",
               "input": {"file_path": q, "old_string": "nowhere", "new_string": "x"}}]}}),
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "e2", "content": "ok"}]},
               "toolUseResult": {"filePath": q}}),
    ]);
    let events = events_of(lines);
    let got = file_diff(&events, q, DiffScope::Session, &none, "new.md").unwrap();
    assert_eq!(
        got[1..],
        [
            "# turn 1 · create",
            "--- a/new.md",
            "+++ b/new.md",
            "@@ -0,0 +1,2 @@",
            "+a",
            "+b",
            "# turn 1 · edit: the log has no hunks for this change"
        ]
    );
}

#[test]
fn the_review_export_s_one_original_per_file_can_anchor_a_later_edit() {
    // issue 12, the export's map (`first_originals_from_log`): the first line that has
    // an `originalFile` for a file, which is a later Edit when the first change was
    // through Bash. The first `before` stays unknown, so the export's "could not be
    // rebuilt" section is as before; the versions from that Edit on are known
    let p = "/x/app.py";
    let mut lines = vec![json!({"type": "user", "message": {"content": "one"}})];
    lines.extend(bash_edit("b1", p, 1, &["-a", "+A"]));
    lines.extend([
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "e2", "name": "Edit",
               "input": {"file_path": p, "old_string": "b", "new_string": "B"}}]}}),
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "e2", "content": "ok"}]},
               "toolUseResult": {"filePath": p}}),
    ]);
    let events = events_of(lines);
    let originals = HashMap::from([("e2".to_string(), Some("A\nb\n".to_string()))]);
    let got: Vec<(Option<String>, Option<String>)> = versions(&events, p, &originals)
        .into_iter()
        .map(|v| (v.before, v.after))
        .collect();
    let s = |t: &str| Some(t.to_string());
    assert_eq!(got, [(None, None), (s("A\nb\n"), s("A\nB\n"))]);
}
