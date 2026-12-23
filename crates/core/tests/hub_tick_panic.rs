//! A tick that panics (architecture review 2026-12-23, change 7): the hub ticks again,
//! its database is still there, and the board is told when ticks keep failing.

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use ccboard_core::follow::locator::encode_project;
use ccboard_core::paths::Dirs;
use ccboard_core::protocol::frames::parse_server;
use ccboard_core::protocol::hub::{Hub, HubConfig, TICK_FAILURES_MAX};
use ccboard_core::shell::NoopShell;
use common::{TempDir, append, fixtures};
use serde_json::{Value, json};

struct Setup {
    _tmp: TempDir,
    hub: Arc<Hub>,
    log: PathBuf,
}

/// A hub over a made-up folder with one session's log, `s1`.
fn setup() -> Setup {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    let project = tmp.join("proj");
    let logs = dirs.claude.join("projects").join(encode_project(&project));
    for d in [&dirs.claude.join("sessions"), &dirs.app, &project, &logs] {
        std::fs::create_dir_all(d).unwrap();
    }
    let log = logs.join("s1.jsonl");
    // written, not copied: a copy can keep the original's creation time
    std::fs::write(&log, std::fs::read(fixtures().join("mixed.jsonl")).unwrap()).unwrap();
    let hub = Hub::new(HubConfig {
        dirs,
        project,
        record: true,
        forced_off: false,
        shell: Arc::new(NoopShell),
    });
    Setup {
        _tmp: tmp,
        hub,
        log,
    }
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

/// A client that follows `s1` and has read everything sent so far.
fn following(hub: &Hub) -> (u64, Receiver<String>) {
    let (id, rx) = hub.connect();
    hub.receive(
        id,
        &json!({"type": "subscribe", "sub": "main", "project": null, "history": "all"}).to_string(),
    );
    hub.tick();
    assert_eq!(hub.followers(), 1);
    drain(&rx);
    (id, rx)
}

/// One more tool call at the end of the log.
fn one_more_line(log: &std::path::Path, call: &str) {
    let line = json!({"type": "assistant", "message": {"content": [
        {"type": "tool_use", "id": call, "name": "Bash", "input": {"command": "ls"}}
    ]}});
    append(log, format!("{line}\n").as_bytes());
}

#[test]
fn the_tick_after_one_that_panicked_delivers_events() {
    let s = setup();
    let (_id, rx) = following(&s.hub);
    s.hub.panic_polls_for_test(1);
    s.hub.tick();
    assert_eq!(drain(&rx), Vec::<Value>::new(), "the tick that panicked");
    one_more_line(&s.log, "after-the-panic");
    s.hub.tick();
    let frames = drain(&rx);
    let events = frames
        .iter()
        .find(|f| f["type"] == "events")
        .unwrap_or_else(|| panic!("no events after the panic: {frames:?}"));
    assert_eq!(events["events"][0]["id"], "after-the-panic", "{events}");
    // the lock is as usable as before
    assert_eq!((s.hub.clients(), s.hub.followers()), (1, 1));
}

/// The ids of the events in the frames.
fn event_ids(frames: &[Value]) -> Vec<String> {
    let events = frames.iter().filter(|f| f["type"] == "events");
    events
        .flat_map(|f| f["events"].as_array().cloned().unwrap_or_default())
        .filter_map(|e| e["id"].as_str().map(String::from))
        .collect()
}

#[test]
fn a_panic_in_one_followers_turn_leaves_the_others_their_tick() {
    // the second review of 2026-12-23, 12: a panic left the tick at that follower, and
    // the ones after it got nothing in that tick (for ever, with a line that panics
    // each time). Here the turn of the first of two followers panics after its read
    let s = setup();
    let other = s.log.with_file_name("s2.jsonl");
    std::fs::write(
        &other,
        std::fs::read(fixtures().join("mixed.jsonl")).unwrap(),
    )
    .unwrap();
    // each client names its session: with none named a client follows the newest
    let (one, one_rx) = s.hub.connect();
    let (two, two_rx) = s.hub.connect();
    for (id, log) in [(one, &s.log), (two, &other)] {
        let subscribe =
            json!({"type": "subscribe", "sub": "main", "session": log, "history": "all"});
        s.hub.receive(id, &subscribe.to_string());
    }
    s.hub.tick();
    assert_eq!(s.hub.followers(), 2);
    drain(&one_rx);
    drain(&two_rx);
    one_more_line(&s.log, "one-during");
    one_more_line(&other, "two-during");
    s.hub.panic_reads_for_test(1);
    s.hub.tick();
    // whichever came first lost what it had read (its follower's state has it, no frame
    // carried it); the other one got its events in the same tick
    let mut got = event_ids(&drain(&one_rx));
    got.extend(event_ids(&drain(&two_rx)));
    assert_eq!(got.len(), 1, "{got:?}");
    one_more_line(&s.log, "one-after");
    one_more_line(&other, "two-after");
    s.hub.tick();
    assert_eq!(event_ids(&drain(&one_rx)), ["one-after"]);
    assert_eq!(event_ids(&drain(&two_rx)), ["two-after"]);
    // the tick still counts as failed: ticks that keep failing drop every client
    s.hub.panic_reads_for_test(2 * TICK_FAILURES_MAX); // both followers, each tick
    for _ in 0..TICK_FAILURES_MAX {
        s.hub.tick();
    }
    assert_eq!(s.hub.clients(), 0);
}

#[test]
fn a_store_request_is_answered_after_a_tick_panicked() {
    // the database was taken out of the hub around the poll: a panic there left the hub
    // without it, and every store request answered `no_store`
    let s = setup();
    let (id, rx) = following(&s.hub);
    s.hub.panic_polls_for_test(1);
    s.hub.tick();
    drain(&rx);
    s.hub.receive(id, r#"{"type": "settings_get"}"#);
    let got = drain(&rx);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0]["type"], "settings", "{got:?}");
    // and what is written is kept
    s.hub.receive(
        id,
        &json!({"type": "notes_set", "sub": "main", "session": "s1", "text": "kept"}).to_string(),
    );
    s.hub.receive(id, r#"{"type": "notes_get", "sub": "main"}"#);
    let got = drain(&rx);
    assert_eq!(
        got.last().map(|f| f["text"].clone()),
        Some(json!("kept")),
        "{got:?}"
    );
}

#[test]
fn ticks_that_keep_failing_drop_every_client_and_let_none_in_until_one_runs() {
    // a board shows only a closed socket ("disconnected · last update … ago"): a hub
    // whose ticks fail answered every ping, and each pong counted as an update
    let s = setup();
    let (id, rx) = following(&s.hub);
    let ping = || s.hub.receive(id, r#"{"type": "ping"}"#);
    s.hub.panic_polls_for_test(TICK_FAILURES_MAX);
    for _ in 1..TICK_FAILURES_MAX {
        s.hub.tick();
    }
    // a few failed ticks cost nothing
    ping();
    let got = drain(&rx);
    assert_eq!(
        (got.len(), got[0]["type"].clone()),
        (1, json!("pong")),
        "{got:?}"
    );
    s.hub.tick();
    // told why first, then dropped, as a silent client is
    let told = drain(&rx);
    assert_eq!(
        (told.len(), told.first().map(|f| f["code"].clone())),
        (1, Some(json!("tick_failing"))),
        "{told:?}"
    );
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    assert_eq!(s.hub.clients(), 0);
    // no pong hides it
    ping();
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    // nor a welcome: a frame would start the board's wait between tries over
    let (_, refused) = s.hub.connect();
    assert_eq!(refused.try_recv(), Err(TryRecvError::Disconnected));
    assert_eq!(s.hub.clients(), 0);
    // a tick that runs to its end: the hub takes clients again
    s.hub.tick();
    let (_, again) = s.hub.connect();
    assert_eq!(drain(&again)[0]["type"], "welcome");
    assert_eq!(s.hub.clients(), 1);
}

#[test]
fn failed_ticks_are_counted_in_a_row_only() {
    let s = setup();
    let (id, rx) = following(&s.hub);
    for _ in 0..2 * TICK_FAILURES_MAX {
        s.hub.panic_polls_for_test(1);
        s.hub.tick();
        s.hub.tick();
    }
    drain(&rx);
    s.hub.receive(id, r#"{"type": "ping"}"#);
    let got = drain(&rx);
    assert_eq!(
        (got.len(), got[0]["type"].clone()),
        (1, json!("pong")),
        "{got:?}"
    );
}
