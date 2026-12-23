//! A write request that carries a `req` is answered exactly once: its usual answer with
//! the same `req`, or an `error` with it, for every way it can fail. Without a `req` the
//! hub answers as it did (a 0.2.0 board).

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use ccboard_core::follow::locator::encode_project;
use ccboard_core::paths::Dirs;
use ccboard_core::protocol::frames::parse_server;
use ccboard_core::protocol::hub::{Hub, HubConfig};
use ccboard_core::shell::NoopShell;
use common::{TempDir, fixtures};
use serde_json::{Value, json};

struct Setup {
    tmp: TempDir,
    dirs: Dirs,
    project: PathBuf,
}

/// A data folder, a project and its one session `s1`.
fn setup() -> Setup {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    let project = tmp.join("proj");
    let logs = dirs.claude.join("projects").join(encode_project(&project));
    for d in [
        dirs.claude.join("sessions"),
        dirs.app.clone(),
        project.clone(),
        logs.clone(),
    ] {
        std::fs::create_dir_all(d).unwrap();
    }
    // written, not copied: a copy can keep the original's creation time
    std::fs::write(
        logs.join("s1.jsonl"),
        std::fs::read(fixtures().join("mixed.jsonl")).unwrap(),
    )
    .unwrap();
    Setup { tmp, dirs, project }
}

fn hub_on(s: &Setup, app: PathBuf) -> Arc<Hub> {
    Hub::new(HubConfig {
        dirs: Dirs {
            claude: s.dirs.claude.clone(),
            app,
        },
        project: s.project.clone(),
        record: false,
        forced_off: false,
        shell: Arc::new(NoopShell),
    })
}

/// Every frame waiting in a queue, parsed.
fn drain(rx: &Receiver<String>) -> Vec<Value> {
    let mut out = Vec::new();
    while let Ok(text) = rx.try_recv() {
        assert!(
            parse_server(&text).is_some(),
            "a frame the client can read: {text}"
        );
        out.push(serde_json::from_str(&text).unwrap());
    }
    out
}

/// A hub, and a client of it whose subscription `main` follows `s1`.
fn following(s: &Setup) -> (Arc<Hub>, u64, Receiver<String>) {
    let hub = hub_on(s, s.dirs.app.clone());
    let (id, rx) = hub.connect();
    hub.receive(
        id,
        &json!({"type": "subscribe", "sub": "main", "project": null, "history": "all"}).to_string(),
    );
    hub.tick();
    drain(&rx);
    (hub, id, rx)
}

/// Every write to `tables` fails from now on: a trigger, planted through a second
/// connection, aborts each insert and each delete of a row.
fn fail_writes(s: &Setup, tables: &[&str]) {
    let db = ccboard_core::store::db::open(&ccboard_core::store::db_path(&s.dirs.app)).unwrap();
    for t in tables {
        db.execute_batch(&format!(
            "CREATE TRIGGER planted_i_{t} BEFORE INSERT ON {t}
               BEGIN SELECT RAISE(ABORT, 'planted'); END;
             CREATE TRIGGER planted_d_{t} BEFORE DELETE ON {t}
               BEGIN SELECT RAISE(ABORT, 'planted'); END;"
        ))
        .unwrap();
    }
}

/// The write requests that take a `req`, each as it succeeds, with the type of its answer.
fn writes() -> Vec<(Value, &'static str)> {
    vec![
        (
            json!({"type": "notes_set", "sub": "main", "session": "s1", "text": "kept"}),
            "notes",
        ),
        (
            json!({"type": "marks_set", "sub": "main", "session": "s1", "turns": [1, 3]}),
            "marks",
        ),
        (
            json!({"type": "marks_set", "sub": "main", "session": "s1",
                "marks": [{"turn": 2, "line": 4, "label": "here"}]}),
            "marks",
        ),
        (
            json!({"type": "layout_put", "name": "mine", "tree": {"k": 1}}),
            "layout",
        ),
        (json!({"type": "layout_delete", "name": "mine"}), "layouts"),
        (
            json!({"type": "settings_put", "values": {"theme": "dark"}}),
            "settings",
        ),
        (
            json!({"type": "sessions_keep_project", "project": "/p", "keep": true}),
            "sessions",
        ),
    ]
}

fn with_req(mut frame: Value, req: &str) -> Value {
    frame["req"] = json!(req);
    frame
}

#[test]
fn a_write_with_a_req_gets_its_answer_with_that_req_once() {
    let s = setup();
    let (hub, id, rx) = following(&s);
    for (n, (frame, answer)) in writes().into_iter().enumerate() {
        let req = format!("w{n}");
        hub.receive(id, &with_req(frame.clone(), &req).to_string());
        let got = drain(&rx);
        assert_eq!(got.len(), 1, "{frame}: {got:?}");
        assert_eq!(
            (got[0]["type"].as_str(), got[0]["req"].as_str()),
            (Some(answer), Some(req.as_str())),
            "{frame}: {got:?}"
        );
    }
}

#[test]
fn a_write_without_a_req_is_answered_as_before() {
    // a 0.2.0 board: the same answers, none of them with a `req`
    let s = setup();
    let (hub, id, rx) = following(&s);
    for (frame, answer) in writes() {
        hub.receive(id, &frame.to_string());
        let got = drain(&rx);
        assert_eq!(got.len(), 1, "{frame}: {got:?}");
        assert_eq!(got[0]["type"], answer, "{frame}: {got:?}");
        assert!(got[0].get("req").is_none(), "{frame}: {got:?}");
    }
}

#[test]
fn a_failed_write_with_a_req_gets_one_error_with_that_req() {
    let s = setup();
    let (hub, id, rx) = following(&s);
    // a layout to delete, saved while writes still work
    hub.receive(
        id,
        r#"{"type": "layout_put", "name": "mine", "tree": {"k": 1}}"#,
    );
    drain(&rx);
    fail_writes(&s, &["notes", "bookmarks", "layouts", "settings"]);
    for (n, (frame, _)) in writes().into_iter().enumerate() {
        let req = format!("f{n}");
        hub.receive(id, &with_req(frame.clone(), &req).to_string());
        let got = drain(&rx);
        assert_eq!(got.len(), 1, "{frame}: {got:?}");
        assert_eq!(
            (
                got[0]["type"].as_str(),
                got[0]["code"].as_str(),
                got[0]["req"].as_str()
            ),
            (Some("error"), Some("write_failed"), Some(req.as_str())),
            "{frame}: {got:?}"
        );
        // the error names the subscription when the request did
        assert_eq!(got[0].get("sub"), frame.get("sub"), "{frame}: {got:?}");
        // and says nothing of the database's own words
        assert!(
            !got[0]["message"].as_str().unwrap().contains("planted"),
            "{got:?}"
        );
    }
    // nothing was saved
    hub.receive(id, r#"{"type": "notes_get", "sub": "main"}"#);
    assert_eq!(drain(&rx)[0]["text"], "");
    hub.receive(id, r#"{"type": "layouts_list"}"#);
    assert_eq!(drain(&rx)[0]["names"], json!(["mine"]));
}

#[test]
fn a_failed_write_without_a_req_gets_no_answer_as_before() {
    let s = setup();
    let (hub, id, rx) = following(&s);
    hub.receive(
        id,
        r#"{"type": "layout_put", "name": "mine", "tree": {"k": 1}}"#,
    );
    drain(&rx);
    fail_writes(&s, &["notes", "bookmarks", "layouts", "settings"]);
    for (frame, _) in writes() {
        hub.receive(id, &frame.to_string());
        assert_eq!(drain(&rx), Vec::<Value>::new(), "{frame}");
    }
}

#[test]
fn a_write_for_a_subscription_that_follows_nothing_says_so_when_it_has_a_req() {
    let s = setup();
    let hub = hub_on(&s, s.dirs.app.clone());
    let (id, rx) = hub.connect();
    drain(&rx);
    for (kind, frame) in [
        (
            "notes",
            json!({"type": "notes_set", "sub": "main", "session": "s1", "text": "x"}),
        ),
        (
            "marks",
            json!({"type": "marks_set", "sub": "main", "session": "s1", "turns": [1]}),
        ),
    ] {
        // without a `req`: no answer, as before
        hub.receive(id, &frame.to_string());
        assert_eq!(drain(&rx), Vec::<Value>::new(), "{kind}");
        hub.receive(id, &with_req(frame, "n1").to_string());
        let got = drain(&rx);
        assert_eq!(got.len(), 1, "{kind}: {got:?}");
        assert_eq!(
            (
                got[0]["type"].as_str(),
                got[0]["code"].as_str(),
                got[0]["sub"].as_str(),
                got[0]["req"].as_str()
            ),
            (Some("error"), Some("no_session"), Some("main"), Some("n1")),
            "{kind}: {got:?}"
        );
    }
}

#[test]
fn a_refused_write_carries_the_req() {
    let s = setup();
    let (hub, id, rx) = following(&s);
    let (other, other_rx) = hub.connect();
    drain(&other_rx);
    let ask = |frame: Value| {
        hub.receive(id, &frame.to_string());
        drain(&rx)
    };
    for (frame, code) in [
        (
            json!({"type": "notes_set", "sub": "main", "session": "other", "text": "x", "req": "a"}),
            "wrong_session",
        ),
        (
            json!({"type": "marks_set", "sub": "main", "session": "other", "turns": [1], "req": "a"}),
            "wrong_session",
        ),
        (
            json!({"type": "settings_put", "values": {"rules.no_such_rule.level": "off"}, "req": "a"}),
            "unknown_rule",
        ),
    ] {
        let got = ask(frame.clone());
        assert_eq!(got.len(), 1, "{frame}: {got:?}");
        assert_eq!(
            (got[0]["code"].as_str(), got[0]["req"].as_str()),
            (Some(code), Some("a")),
            "{frame}: {got:?}"
        );
    }
    // the settings saved reach the other window without the asker's `req`
    let got = ask(json!({"type": "settings_put", "values": {"theme": "dark"}, "req": "s9"}));
    assert_eq!(got[0]["req"], "s9");
    let _ = other;
    let told = drain(&other_rx);
    let settings: Vec<&Value> = told.iter().filter(|f| f["type"] == "settings").collect();
    assert_eq!(settings.len(), 1, "{told:?}");
    assert!(settings[0].get("req").is_none(), "{told:?}");
}

#[test]
fn without_a_database_a_write_with_a_req_gets_no_store_with_it() {
    let s = setup();
    let not_a_folder = s.tmp.join("app-file");
    std::fs::write(&not_a_folder, "").unwrap();
    let hub = hub_on(&s, not_a_folder);
    let (id, rx) = hub.connect();
    drain(&rx);
    for (n, (frame, _)) in writes().into_iter().enumerate() {
        let req = format!("d{n}");
        hub.receive(id, &with_req(frame.clone(), &req).to_string());
        let got = drain(&rx);
        assert_eq!(got.len(), 1, "{frame}: {got:?}");
        assert_eq!(
            (got[0]["code"].as_str(), got[0]["req"].as_str()),
            (Some("no_store"), Some(req.as_str())),
            "{frame}: {got:?}"
        );
    }
}
