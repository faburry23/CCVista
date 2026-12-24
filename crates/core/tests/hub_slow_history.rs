//! History's reread of an old turn for one session never delays another session's frames
//! (review PRO-6, the part phase 3a left). The reread opens a log that blocks: the log is
//! swapped for a named pipe, whose open waits until the test opens its other end.

#![cfg(unix)]

mod common;

use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ccvista_core::follow::follower::HISTORY_MAX;
use ccvista_core::follow::locator::encode_project;
use ccvista_core::paths::Dirs;
use ccvista_core::protocol::hub::{Hub, HubConfig};
use ccvista_core::shell::NoopShell;
use common::{TempDir, append, fixtures, wait_until};
use serde_json::{Value, json};

#[cfg(target_os = "macos")]
const O_NONBLOCK: i32 = 0x0004;
#[cfg(not(target_os = "macos"))]
const O_NONBLOCK: i32 = 0o4000;

/// Whether the pipe's writer end opened without waiting, and closes it again. It opens
/// only while something has the pipe open for reading, or waits to (ENXIO otherwise).
fn open_writer(pipe: &Path) -> bool {
    std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(O_NONBLOCK)
        .open(pipe)
        .is_ok()
}

/// Lets a reread that waits to open the pipe go on, and waits until it let go of the
/// pipe: the writer end is opened and closed until that succeeds (the reread's worker
/// has reached its own open) and then until it fails again (the reread read to the end
/// and closed the pipe). Tried once, a release that came before the worker's open was
/// lost: the reread waited for ever, and the test timed out or passed without its reread
/// (tests' review, 3 and 12). One success is not enough either: on macOS a writer that
/// closes before the waiting reader runs leaves it waiting (seen 24 times in 3,000).
struct Release(PathBuf);

impl Drop for Release {
    fn drop(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(10);
        for (reading, what) in [
            (true, "the reread to open the log"),
            (false, "the reread to finish with the log"),
        ] {
            while open_writer(&self.0) != reading {
                if Instant::now() >= deadline {
                    // never a second panic while the test is already failing
                    assert!(std::thread::panicking(), "timed out waiting for {what}");
                    return;
                }
                std::thread::sleep(Duration::from_millis(5)); // the poll interval, not a wait
            }
        }
    }
}

fn log_dir(dirs: &Dirs, project: &Path) -> PathBuf {
    let logs = dirs.claude.join("projects").join(encode_project(project));
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::create_dir_all(project).unwrap();
    logs
}

#[test]
fn a_blocked_reread_of_an_old_turn_does_not_delay_another_sessions_frames() {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    std::fs::create_dir_all(dirs.claude.join("sessions")).unwrap();
    std::fs::create_dir_all(&dirs.app).unwrap();
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    // a: turn 1, then a turn 2 long enough that turn 1 leaves the follower's memory
    let cwd = a.to_string_lossy();
    let line = |v: Value| format!("{v}\n");
    let mut text = line(json!({"type": "user", "cwd": cwd, "message": {"content": "first"}}));
    text += &line(json!({"type": "user", "cwd": cwd, "message": {"content": "second"}}));
    for i in 0..=HISTORY_MAX {
        text += &line(
            json!({"type": "assistant", "message": {"stop_reason": "end_turn",
            "content": [{"type": "text", "text": format!("line {i}")}]}}),
        );
    }
    let log_a = log_dir(&dirs, &a).join("sa.jsonl");
    std::fs::write(&log_a, text).unwrap();
    let mixed = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    let log_b = log_dir(&dirs, &b).join("sb.jsonl");
    std::fs::write(
        &log_b,
        mixed.replace("/Users/dev/demo", &b.to_string_lossy()),
    )
    .unwrap();
    let hub = Hub::new(HubConfig {
        dirs,
        project: a.clone(),
        record: false,
        forced_off: false,
        shell: Arc::new(NoopShell),
    });
    let (ida, rxa) = hub.connect();
    let (idb, rxb) = hub.connect();
    // a reads its whole log, so the follower knows where turn 1 starts; b only what is new
    for (id, project, history) in [(ida, &a, "all"), (idb, &b, "tail")] {
        let sub =
            json!({"type": "subscribe", "sub": "main", "project": project, "history": history});
        hub.receive(id, &sub.to_string());
    }
    for _ in 0..3 {
        hub.tick();
    }
    // a's log becomes a pipe: reading it waits for a writer, and then for data
    std::fs::remove_file(&log_a).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&log_a).status();
    assert!(made.unwrap().success(), "mkfifo");
    // the writer end, opened when the test ends, pass or fail: the reread's open returns
    let _release = Release(log_a.clone());
    let asker = {
        let hub = hub.clone();
        let ask = json!({"type": "history", "sub": "main", "turn": 1}).to_string();
        std::thread::spawn(move || hub.receive(ida, &ask))
    };
    // the request is answered by a worker: it returns while the reread waits on the log
    // (before, it waited holding the hub, and every session's frames waited with it)
    wait_until(
        || asker.is_finished(),
        Duration::from_secs(10),
        "the history request to return while a's log blocks",
    );
    while rxb.try_recv().is_ok() {}
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "b1", "name": "Bash", "input": {"command": "ls"}}]}});
    append(&log_b, format!("{call}\n").as_bytes());
    let stop = Arc::new(AtomicBool::new(false));
    let ticker = {
        let (hub, stop) = (hub.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                hub.tick();
            }
        })
    };
    // 10 s: a stalled machine is not a held hub, which stays held until the test lets go
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut got = None;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(text) = rxb.recv_timeout(left) else {
            break;
        };
        let frame: Value = serde_json::from_str(&text).unwrap();
        if frame["type"] == "events" {
            got = Some(frame);
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    let _ = ticker.join();
    let frame = got.expect("session b's new line while a's history reread waited");
    assert_eq!(frame["events"][0]["kind"], "ToolCall");
    // a writer opens the log: the reread's open returns, it reads nothing, and the next
    // ticks send its answer
    drop(_release);
    let mut answer = None;
    wait_until(
        || {
            hub.tick();
            answer = rxa
                .try_iter()
                .map(|t| serde_json::from_str::<Value>(&t).unwrap())
                .find(|f| f["type"] == "events" && f["history"] == true);
            answer.is_some()
        },
        Duration::from_secs(10),
        "a's history answer",
    );
    assert_eq!(answer.unwrap()["turn"], 1);
}

#[test]
fn a_history_answer_that_comes_after_the_subscription_moved_on_is_dropped() {
    // issue 38: the answer names only the subscription and the turn. Read on a worker,
    // it could arrive after the subscription switched to another session, and the board
    // took it for that session's turn of the same number
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    std::fs::create_dir_all(dirs.claude.join("sessions")).unwrap();
    std::fs::create_dir_all(&dirs.app).unwrap();
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    let cwd = a.to_string_lossy();
    let line = |v: Value| format!("{v}\n");
    let mut text = line(json!({"type": "user", "cwd": cwd, "message": {"content": "first"}}));
    text += &line(json!({"type": "user", "cwd": cwd, "message": {"content": "second"}}));
    for i in 0..=HISTORY_MAX {
        text += &line(
            json!({"type": "assistant", "message": {"stop_reason": "end_turn",
            "content": [{"type": "text", "text": format!("line {i}")}]}}),
        );
    }
    let log_a = log_dir(&dirs, &a).join("sa.jsonl");
    std::fs::write(&log_a, text).unwrap();
    let mixed = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    std::fs::write(
        log_dir(&dirs, &b).join("sb.jsonl"),
        mixed.replace("/Users/dev/demo", &b.to_string_lossy()),
    )
    .unwrap();
    let hub = Hub::new(HubConfig {
        dirs,
        project: a.clone(),
        record: false,
        forced_off: false,
        shell: Arc::new(NoopShell),
    });
    let (id, rx) = hub.connect();
    let subscribe = |project: &Path| {
        let sub = json!({"type": "subscribe", "sub": "main", "project": project, "history": "all"});
        hub.receive(id, &sub.to_string());
    };
    subscribe(&a);
    for _ in 0..3 {
        hub.tick();
    }
    // a's log becomes a pipe: the reread of turn 1 waits on it
    std::fs::remove_file(&log_a).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&log_a).status();
    assert!(made.unwrap().success(), "mkfifo");
    let release = Release(log_a.clone());
    hub.receive(
        id,
        &json!({"type": "history", "sub": "main", "turn": 1}).to_string(),
    );
    // the subscription moves to session b while the reread waits
    while rx.try_recv().is_ok() {}
    subscribe(&b);
    let mut on_b = false;
    wait_until(
        || {
            hub.tick();
            on_b |= rx
                .try_iter()
                .map(|t| serde_json::from_str::<Value>(&t).unwrap())
                .any(|f| f["type"] == "session" && f["session"]["id"] == "sb");
            on_b
        },
        Duration::from_secs(10),
        "the subscription to show session b",
    );
    // the reread's open returns, it reads to the end and lets go of the pipe
    drop(release);
    assert!(!open_writer(&log_a), "the reread finished with a's log");
    // its answer is for session a: nothing is sent for it. (The frame would be there on
    // the first ticks; the window is how long this looks for what must not come.)
    let deadline = Instant::now() + Duration::from_millis(500);
    while Instant::now() < deadline {
        hub.tick();
        let late = rx
            .try_iter()
            .map(|t| serde_json::from_str::<Value>(&t).unwrap())
            .find(|f| f["type"] == "events" && f["history"] == true);
        assert!(
            late.is_none(),
            "an answer for a session no longer shown: {late:?}"
        );
    }
}
