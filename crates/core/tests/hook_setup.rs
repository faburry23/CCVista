//! The hook's registration in settings.json (PLAN 9.6a): pure functions, no files.

use ccvista_core::hook_setup::{
    EVENTS, Hook, command_for, merge, parse, registered, remove, snippet, unmergeable,
};
use serde_json::{Value, json};

const APP: &str = "/Applications/CCVista.app/Contents/MacOS/ccvista";

fn users_own() -> Value {
    json!({
        "model": "opus",
        "hooks": {
            "Stop": [{"hooks": [{"type": "command", "command": "say done"}]}],
            "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "my-guard hook"}]}]
        }
    })
}

#[test]
fn the_command_quotes_a_path_with_a_space() {
    assert_eq!(command_for(APP), format!("{APP} hook"));
    assert_eq!(
        command_for("/Users/me/My Apps/ccvista"),
        "\"/Users/me/My Apps/ccvista\" hook"
    );
}

#[test]
fn parse_knows_ours_and_only_ours() {
    assert_eq!(
        parse(&format!("{APP} hook")),
        Some(Hook {
            command: APP.into(),
            carry_over: false,
            missing: vec![],
        })
    );
    assert_eq!(
        parse("\"/Users/me/My Apps/ccvista\" hook --carry-over"),
        Some(Hook {
            command: "/Users/me/My Apps/ccvista".into(),
            carry_over: true,
            missing: vec![],
        })
    );
    assert_eq!(parse("my-guard hook"), None, "someone else's hook");
    assert_eq!(parse(&format!("{APP} follow")), None);
    assert_eq!(parse("say done"), None);
}

#[test]
fn merge_adds_every_event_and_keeps_the_users_own() {
    let (merged, changed) = merge(users_own(), &snippet(&command_for(APP), false));
    assert!(changed);
    assert_eq!(merged["model"], "opus", "other settings stay");
    for event in EVENTS {
        assert!(
            merged["hooks"][event].to_string().contains(" hook"),
            "{event}"
        );
    }
    let stop = merged["hooks"]["Stop"].as_array().unwrap();
    assert_eq!(stop.len(), 2, "the user's own Stop hook stays");
    assert_eq!(stop[0]["hooks"][0]["command"], "say done");
    assert_eq!(
        merged["hooks"]["PreToolUse"],
        users_own()["hooks"]["PreToolUse"]
    );
    // a second merge changes nothing
    let (again, changed) = merge(merged.clone(), &snippet(&command_for(APP), false));
    assert!(!changed);
    assert_eq!(again, merged);
}

#[test]
fn registered_reads_back_the_path_and_the_carry_over() {
    assert_eq!(registered(&users_own()), None, "someone else's hooks only");
    assert_eq!(registered(&json!({})), None);
    let spaced = "/Users/me/My Apps/ccvista";
    let (merged, _) = merge(json!({}), &snippet(&command_for(spaced), true));
    assert_eq!(
        registered(&merged),
        Some(Hook {
            command: spaced.into(),
            carry_over: true,
            missing: vec![],
        })
    );
    let (plain, _) = merge(users_own(), &snippet(&command_for(APP), false));
    assert_eq!(
        registered(&plain),
        Some(Hook {
            command: APP.into(),
            carry_over: false,
            missing: vec![],
        })
    );
}

#[test]
fn remove_takes_ours_out_and_leaves_the_users_hooks() {
    let (merged, _) = merge(users_own(), &snippet(&command_for(APP), true));
    let (cleaned, changed) = remove(merged);
    assert!(changed);
    assert_eq!(cleaned, users_own(), "exactly what the user had");
    // nothing of ours: no change
    let (same, changed) = remove(users_own());
    assert!(!changed);
    assert_eq!(same, users_own());
    // only ours: the hooks object goes too
    let (alone, _) = merge(json!({"model": "opus"}), &snippet(&command_for(APP), false));
    let (cleaned, changed) = remove(alone);
    assert!(changed);
    assert_eq!(cleaned, json!({"model": "opus"}));
    // an entry that holds ours next to the user's keeps the user's
    let mixed = json!({"hooks": {"Stop": [{"hooks": [
        {"type": "command", "command": format!("{APP} hook")},
        {"type": "command", "command": "say done"}
    ]}]}});
    let (cleaned, changed) = remove(mixed);
    assert!(changed);
    assert_eq!(
        cleaned,
        json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "say done"}]}]}})
    );
}

#[test]
fn a_settings_file_that_is_not_an_object_becomes_one() {
    for bad in [json!(null), json!([1, 2]), json!("text")] {
        let (merged, changed) = merge(bad.clone(), &snippet(&command_for(APP), false));
        assert!(changed);
        assert!(merged.is_object());
        assert!(registered(&merged).is_some());
        let (same, changed) = remove(bad.clone());
        assert!(!changed);
        assert_eq!(same, bad);
    }
    // an event that is not a list (a `hooks` that is not an object: the test below)
    let (merged, changed) = merge(
        json!({"hooks": {"Stop": "oops"}}),
        &snippet(&command_for(APP), false),
    );
    assert!(changed);
    assert_eq!(merged["hooks"]["Stop"].as_array().unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn a_path_with_shell_characters_is_single_quoted_and_read_back() {
    // review FOL-8: only a space was quoted, in double quotes, so `$`, a backtick, `"`
    // or `\` in the path were expanded by the shell that runs hooks
    for path in [
        "/Users/x/Apps $old/CCVista.app/Contents/MacOS/ccvista",
        "/Users/x/it's here/ccvista",
        "/opt/a`b`/ccvista",
        "/opt/say \"hi\"/ccvista",
        "/opt/back\\slash/ccvista",
    ] {
        let command = command_for(path);
        assert!(command.starts_with('\''), "{command}");
        assert_eq!(
            parse(&command).map(|h| h.command),
            Some(path.to_string()),
            "{command}"
        );
        let carried = format!("{command} --carry-over");
        assert_eq!(parse(&carried).map(|h| h.carry_over), Some(true));
    }
    assert_eq!(
        command_for("/Users/x/it's here/ccvista"),
        r"'/Users/x/it'\''s here/ccvista' hook"
    );
}

#[test]
fn remove_keeps_the_order_of_the_settings_and_the_users_own_empty_entry() {
    // review FOL-9: Map::remove is swap_remove with preserve_order, so taking `hooks`
    // or an event out moved the user's last key into its place; and every entry with an
    // empty `hooks` list went, a `{"hooks": []}` of the user's own too
    let ours = snippet(&command_for(APP), false)["hooks"]["Stop"][0].clone();
    let settings = json!({
        "hooks": {"Stop": [ours.clone()]},
        "permissions": {"allow": []},
        "env": {"X": "1"},
    });
    let (cleaned, changed) = remove(settings);
    assert!(changed);
    let keys: Vec<&String> = cleaned.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        ["permissions", "env"],
        "the user's keys keep their order"
    );
    let settings = json!({"hooks": {
        "Stop": [{"hooks": []}, ours.clone()],
        "PreToolUse": [{"hooks": [{"type": "command", "command": "a"}]}],
        "PostToolUse": [{"hooks": [{"type": "command", "command": "b"}]}],
        "Notification": [ours],
    }});
    let (cleaned, _) = remove(settings);
    let events: Vec<&String> = cleaned["hooks"].as_object().unwrap().keys().collect();
    assert_eq!(
        events,
        ["Stop", "PreToolUse", "PostToolUse"],
        "events keep their order"
    );
    assert_eq!(
        cleaned["hooks"]["Stop"],
        json!([{"hooks": []}]),
        "the user's empty entry stays"
    );
}

#[test]
fn hooks_that_is_not_an_object() {
    // review FOL-12: the test above named this case but gave an object `hooks`
    let (merged, changed) = merge(json!({"hooks": 3}), &snippet(&command_for(APP), false));
    assert!(changed);
    assert!(registered(&merged).is_some());
    assert_eq!(registered(&json!({"hooks": 3})), None);
    let (same, changed) = remove(json!({"hooks": 3, "model": "opus"}));
    assert!(!changed);
    assert_eq!(same, json!({"hooks": 3, "model": "opus"}));
}

#[test]
fn an_install_without_session_end_reports_it_and_merge_adds_only_that() {
    // follow plan FLW-1: an install from before SessionEnd was registered is offered
    // Update hook…, and the merge adds SessionEnd alone, the user's own hooks untouched
    let mut old = merge(users_own(), &snippet(&command_for(APP), true)).0;
    old["hooks"]
        .as_object_mut()
        .unwrap()
        .shift_remove("SessionEnd");
    assert_eq!(
        registered(&old),
        Some(Hook {
            command: APP.into(),
            carry_over: true,
            missing: vec!["SessionEnd".into()],
        })
    );
    let (merged, changed) = merge(old.clone(), &snippet(&command_for(APP), true));
    assert!(changed);
    for event in ["SessionStart", "Notification", "Stop", "PreToolUse"] {
        assert_eq!(
            merged["hooks"][event], old["hooks"][event],
            "{event} untouched"
        );
    }
    assert_eq!(merged["model"], "opus");
    assert_eq!(
        merged["hooks"]["SessionEnd"],
        snippet(&command_for(APP), true)["hooks"]["SessionEnd"]
    );
    assert_eq!(registered(&merged).map(|h| h.missing), Some(vec![]));
}

#[test]
fn the_to_do_tools_setting_is_one_line_added_and_taken_out_again() {
    // issue 9 (the owner, 2026-12-15 and 2026-12-22): Claude Code has its to-do tools
    // only with this variable; CCVista offers to write it, and nothing else
    use ccvista_core::hook_setup::{TODO_VAR, TodoTools, set_todo_tools, todo_tools};
    assert_eq!(TODO_VAR, "CLAUDE_CODE_ENABLE_TODO_TOOLS");
    // nothing there: on adds the line, everything else stays
    let mine = json!({"model": "x", "hooks": {"Stop": []}});
    assert_eq!(todo_tools(&mine), TodoTools::Unset);
    let on = set_todo_tools(mine.clone(), true).unwrap();
    assert_eq!(
        on,
        json!({"model": "x", "hooks": {"Stop": []},
               "env": {"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"}})
    );
    assert_eq!(todo_tools(&on), TodoTools::On);
    // on twice changes nothing; off takes the line out, and the `env` it emptied
    assert_eq!(set_todo_tools(on.clone(), true).unwrap(), on);
    assert_eq!(set_todo_tools(on, false).unwrap(), mine);
    // the user's other variables stay, both ways
    let others = json!({"env": {"FOO": "bar"}});
    let on = set_todo_tools(others.clone(), true).unwrap();
    assert_eq!(
        on,
        json!({"env": {"FOO": "bar", "CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"}})
    );
    assert_eq!(set_todo_tools(on, false).unwrap(), others);
    // off with nothing set changes nothing
    assert_eq!(set_todo_tools(others.clone(), false).unwrap(), others);
}

#[test]
fn the_to_do_tools_setting_never_replaces_what_the_user_wrote() {
    use ccvista_core::hook_setup::{TodoTools, set_todo_tools, todo_tools};
    // another value is the user's: read as such, left alone both ways
    for theirs in [json!("0"), json!("true"), json!(1), json!(null)] {
        let s = json!({"env": {"CLAUDE_CODE_ENABLE_TODO_TOOLS": theirs}});
        assert!(matches!(todo_tools(&s), TodoTools::Other(_)), "{theirs}");
        for on in [true, false] {
            let said = set_todo_tools(s.clone(), on).unwrap_err();
            assert!(said.contains("nothing changed"), "{said}");
        }
    }
    // a file or an `env` of another shape is refused, not replaced
    for odd in [
        json!(["mine"]),
        json!({"env": ["mine"]}),
        json!({"env": "mine"}),
    ] {
        assert_eq!(todo_tools(&odd), TodoTools::Unset);
        let said = set_todo_tools(odd.clone(), true).unwrap_err();
        assert!(said.contains("nothing changed"), "{said}");
    }
}

#[test]
fn the_hook_of_the_old_name_is_replaced_not_doubled() {
    // the app was called ccboard until 2026-12-24: its hook is ours to update and remove
    let old = "/Applications/ccboard.app/Contents/MacOS/ccboard";
    let (settings, _) = merge(users_own(), &snippet(&command_for(old), true));
    let found = registered(&settings).unwrap();
    assert!(found.old_name() && found.carry_over, "{found:?}");
    let (without, changed) = remove(settings);
    assert!(changed);
    assert_eq!(without, users_own());
    let (now, _) = merge(without, &snippet(&command_for(APP), true));
    let found = registered(&now).unwrap();
    assert_eq!(found.command, APP);
    assert!(!found.old_name());
    assert!(!now.to_string().contains("ccboard"));
}

#[test]
fn an_event_whose_hooks_are_not_a_list_is_not_merged_over() {
    // issue 39: `merge` replaces such a value with our list, without a word (issue 30,
    // one level down); `unmergeable` says so, and the callers refuse the file
    let snippet = snippet(&command_for(APP), false);
    let odd = json!({"hooks": {"Stop": {"mine": true}}, "model": "opus"});
    let (merged, _) = merge(odd.clone(), &snippet);
    assert!(merged["hooks"]["Stop"].is_array(), "what merge would do");
    assert!(unmergeable(&odd).is_some(), "refused");
    assert!(unmergeable(&json!({"hooks": {"SessionEnd": "mine"}})).is_some());
    // an event that is none of ours is never touched, whatever it holds
    let fine = json!({"hooks": {"PreToolUse": "mine", "Stop": []}});
    assert_eq!(unmergeable(&fine), None);
    assert_eq!(merge(fine, &snippet).0["hooks"]["PreToolUse"], "mine");
    assert_eq!(unmergeable(&users_own()), None);
}
