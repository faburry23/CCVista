//! One owner per data folder (architecture review 2026-12-23, change 4): of the
//! long-running ccboards on one folder, the one that holds `owner.lock` records, sweeps
//! the retention, deletes and posts; the others are guests. Two hubs in one test process
//! stand for two processes: the lock is per open file, so they contend.

mod common;

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ccboard_core::follow::locator::encode_project;
use ccboard_core::paths::Dirs;
use ccboard_core::protocol::hub::{Hub, HubConfig, LEFT_TO_OWNER, NOT_OWNER};
use ccboard_core::shell::{Alert, NoopShell, Shell, TrayInfo};
use ccboard_core::store::owner::{self, Take};
use ccboard_core::store::{db, db_path, settings};
use common::{TempDir, fixtures, set_mtime, wait_until};
use serde_json::{Value, json};

/// The retention's "now" in these tests.
const NOW: f64 = 1_800_000_000.0;

struct Setup {
    _tmp: TempDir,
    dirs: Dirs,
    project: PathBuf,
}

fn setup() -> Setup {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    let project = tmp.join("proj");
    for d in [dirs.claude.join("sessions"), project.clone()] {
        std::fs::create_dir_all(d).unwrap();
    }
    Setup {
        _tmp: tmp,
        dirs,
        project,
    }
}

impl Setup {
    fn config(&self, record: bool, forced_off: bool) -> HubConfig {
        HubConfig {
            dirs: self.dirs.clone(),
            project: self.project.clone(),
            record,
            forced_off,
            shell: Arc::new(NoopShell),
        }
    }

    fn hub(&self, record: bool) -> Arc<Hub> {
        Hub::new(self.config(record, false))
    }

    /// A hub with a shell that keeps what it is given.
    fn noting(&self, record: bool, forced_off: bool) -> (Arc<Hub>, Arc<Notes>) {
        let notes = Arc::new(Notes::default());
        let mut cfg = self.config(record, forced_off);
        cfg.shell = notes.clone();
        (Hub::new(cfg), notes)
    }

    fn archive(&self) -> PathBuf {
        let dir = self.dirs.app.join("archive");
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An archived session last written 100 days before [`NOW`]: past the default
    /// retention of 90 days.
    fn old_session(&self, id: &str) -> PathBuf {
        let path = self.archive().join(format!("{id}.jsonl"));
        std::fs::write(
            &path,
            std::fs::read(fixtures().join("mixed.jsonl")).unwrap(),
        )
        .unwrap();
        set_mtime(&path, NOW - 100.0 * 86_400.0);
        path
    }

    /// The project's session `s1`: a prompt and a call of Bash, no result yet.
    fn session_with_a_call(&self) -> PathBuf {
        let logs = self
            .dirs
            .claude
            .join("projects")
            .join(encode_project(&self.project));
        std::fs::create_dir_all(&logs).unwrap();
        let log = logs.join("s1.jsonl");
        let prompt = json!({"type": "user", "cwd": "/Users/dev/demo", "message": {"role": "user", "content": "test it"}});
        let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "a1", "name": "Bash", "input": {"command": "npm test -- --watch=false"}}]}});
        std::fs::write(&log, format!("{prompt}\n{call}\n")).unwrap();
        log
    }

    /// A webhook address in the settings: every notice is then posted by the hub that
    /// speaks for its session.
    fn webhook(&self) {
        let conn = db::open(&db_path(&self.dirs.app)).unwrap();
        let url = json!("https://hooks.example.com/x");
        settings::put(&conn, &[("webhook_url".to_string(), url)].into()).unwrap();
    }

    /// Claude Code's own file for `s1`: its state, and a permission prompt or none. The
    /// hubs are woken through the wake file, whose time is set (`touch`: one more each
    /// call).
    fn live(&self, touch: f64, status: &str, prompt: bool, since: i64) {
        let mut v = json!({"pid": std::process::id(), "sessionId": "s1", "status": status,
                           "statusUpdatedAt": since});
        if prompt {
            v["waitingFor"] = json!("permission prompt");
        }
        std::fs::write(self.dirs.claude.join("sessions/1.json"), v.to_string()).unwrap();
        let wake = self.dirs.app.join("wake");
        std::fs::write(&wake, b"").unwrap();
        set_mtime(&wake, NOW + touch);
    }
}

/// A shell that keeps the notifications shown and the alerts for the webhook.
#[derive(Default)]
struct Notes {
    shown: Mutex<Vec<String>>,
    posted: Mutex<Vec<&'static str>>,
}

impl Shell for Notes {
    fn notify(&self, _title: &str, body: &str, _session: &str, _turn: u32, _sound: bool) {
        self.shown.lock().unwrap().push(body.into());
    }
    fn open_url(&self, _url: &str) {}
    fn set_tray(&self, _info: &TrayInfo) {}
    fn save_file(&self, _name: &str, _content: &[u8]) -> std::io::Result<Option<PathBuf>> {
        Ok(None)
    }
    fn alert(&self, alert: &Alert) {
        self.posted.lock().unwrap().push(alert.event);
    }
}

impl Notes {
    fn shown(&self) -> usize {
        self.shown.lock().unwrap().len()
    }
    fn posted(&self) -> Vec<&'static str> {
        self.posted.lock().unwrap().clone()
    }
}

fn drain(rx: &Receiver<String>) -> Vec<Value> {
    let mut out = Vec::new();
    while let Ok(text) = rx.try_recv() {
        out.push(serde_json::from_str(&text).unwrap());
    }
    out
}

/// A client of `hub` on the project's session.
fn follow(hub: &Hub) -> (u64, Receiver<String>) {
    let (id, rx) = hub.connect();
    hub.receive(
        id,
        &json!({"type": "subscribe", "sub": "main", "project": null, "history": "all"}).to_string(),
    );
    (id, rx)
}

/// Tick `hub` until its client is told the recorder's state: `on` and `stopped`.
fn recorder_said(hub: &Hub, rx: &Receiver<String>) -> (bool, Option<String>) {
    let mut said = None;
    wait_until(
        || {
            hub.tick();
            for f in drain(rx) {
                if f["type"] == "recorder" {
                    said = Some((
                        f["on"].as_bool().unwrap(),
                        f["stopped"].as_str().map(String::from),
                    ));
                }
            }
            said.is_some()
        },
        Duration::from_secs(10),
        "the recorder's state",
    );
    said.unwrap()
}

/// Ask `hub` as client `id` and return every frame it answers with.
fn ask(hub: &Hub, id: u64, rx: &Receiver<String>, frame: Value) -> Vec<Value> {
    drain(rx);
    hub.receive(id, &frame.to_string());
    drain(rx)
}

fn codes(frames: &[Value]) -> Vec<String> {
    frames
        .iter()
        .filter(|f| f["type"] == "error")
        .map(|f| f["code"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_lock_is_held_by_one_holder_and_free_again_when_it_is_dropped() {
    let s = setup();
    assert!(!owner::alive(&s.dirs.app), "no lock file yet: no owner");
    let Take::Held(first) = owner::take(&s.dirs.app) else {
        panic!("a free lock was not taken");
    };
    assert!(owner::lock_path(&s.dirs.app).is_file());
    assert!(matches!(owner::take(&s.dirs.app), Take::Taken));
    assert!(owner::alive(&s.dirs.app));
    drop(first);
    assert!(!owner::alive(&s.dirs.app), "asking does not hold it");
    assert!(matches!(owner::take(&s.dirs.app), Take::Held(_)));
    // the file stays: it is never unlinked
    assert!(owner::lock_path(&s.dirs.app).is_file());
}

#[cfg(unix)]
#[test]
fn the_lock_file_is_for_its_user_only() {
    use std::os::unix::fs::PermissionsExt;
    let s = setup();
    let _held = owner::take(&s.dirs.app);
    let mode = std::fs::metadata(owner::lock_path(&s.dirs.app))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn the_first_hub_on_a_data_folder_owns_it_and_the_second_is_a_guest() {
    let s = setup();
    let first = s.hub(true);
    let second = s.hub(true);
    assert!(first.owner(), "the first hub on a fresh folder");
    assert!(!second.owner(), "a second hub beside it");
    // Recording off is still an owner: it is the one that may delete
    drop((first, second));
    let off = s.hub(false);
    assert!(off.owner());
}

#[test]
fn a_hub_that_never_records_does_not_own_and_the_next_one_does() {
    // `ccboard serve --no-record` started before the app: were it the owner, the app
    // would be a guest and nobody would record
    let s = setup();
    let never = Hub::new(s.config(false, true));
    assert!(!never.owner());
    let app = s.hub(true);
    assert!(app.owner());
}

#[test]
fn a_guest_shows_a_session_and_records_nothing_of_it() {
    // the guest follows a session the owner does not: before, nobody held the session's
    // lock, so the guest took it and recorded
    let s = setup();
    s.session_with_a_call();
    let owner = s.hub(true);
    let guest = s.hub(true);
    assert!(owner.owner() && !guest.owner());
    let (_id, rx) = follow(&guest);
    assert_eq!(
        recorder_said(&guest, &rx),
        (false, Some(LEFT_TO_OWNER.to_string())),
        "the board is told why nothing is recorded here"
    );
    // the session is shown all the same
    guest.tick();
    assert_eq!(guest.followers(), 1);
    let archive = s.archive();
    for name in ["s1.jsonl", "s1.lock", "s1.meta.json"] {
        assert!(!archive.join(name).exists(), "a guest wrote {name}");
    }
    // turning Recording off and on in the guest (its tray) starts no recorder either,
    // and what is asked for is kept
    guest.set_recording(false);
    guest.set_recording(true);
    guest.tick();
    assert!(guest.recording(), "the wish");
    assert!(!archive.join("s1.lock").exists());
}

#[test]
fn only_the_owner_sweeps_the_retention() {
    let s = setup();
    let old = s.old_session("old");
    let owner = s.hub(true);
    let guest = s.hub(true);
    assert_eq!(guest.clean_at(NOW), 0, "a guest's sweep");
    assert!(old.exists(), "a guest's sweep removed a session");
    assert_eq!(owner.clean_at(NOW), 1);
    assert!(!old.exists());
}

#[test]
fn a_guest_deletes_nothing_while_an_owner_runs() {
    let s = setup();
    let old = s.old_session("old");
    let owner = s.hub(true);
    let guest = s.hub(true);
    let (id, rx) = guest.connect();
    let delete = json!({"type": "sessions_delete", "ids": ["old"], "notes": false, "req": "r1"});
    let got = ask(&guest, id, &rx, delete.clone());
    assert_eq!(codes(&got), ["not_owner"], "{got:?}");
    let refused = got.iter().find(|f| f["type"] == "error").unwrap();
    assert_eq!(refused["message"], NOT_OWNER);
    assert_eq!(refused["req"], "r1", "the board pairs it with its request");
    assert_eq!(
        got.last().unwrap()["type"],
        "sessions",
        "the table as it is"
    );
    assert!(old.exists());
    // asking did not make the guest the owner, nor keep the lock from the owner
    assert!(!guest.owner() && owner::alive(&s.dirs.app));
    // the owner's board deletes it
    let (id, rx) = owner.connect();
    let got = ask(&owner, id, &rx, delete);
    assert_eq!(codes(&got), [] as [&str; 0], "{got:?}");
    assert!(!old.exists());
}

#[test]
fn a_guest_posts_nothing_to_the_webhook_while_an_owner_runs() {
    // the guest follows a session the owner does not: before, the guest recorded it
    // and so spoke for it. Its own system notification is still shown
    let s = setup();
    s.session_with_a_call();
    s.webhook();
    s.live(1.0, "busy", false, 1_764_000_000_000);
    let (_owner, owner_notes) = s.noting(true, false);
    let (guest, guest_notes) = s.noting(true, false);
    let (_id, rx) = follow(&guest);
    recorder_said(&guest, &rx);
    s.live(2.0, "waiting", true, 1_764_000_010_000);
    wait_until(
        || {
            guest.tick();
            drain(&rx);
            guest_notes.shown() > 0
        },
        Duration::from_secs(10),
        "the prompt's notification in the guest",
    );
    assert_eq!(guest_notes.posted(), [] as [&str; 0], "a guest posted");
    assert_eq!(
        owner_notes.posted(),
        [] as [&str; 0],
        "the owner follows nothing"
    );
}

#[test]
fn a_hub_that_never_records_deletes_and_posts_when_it_is_alone() {
    // `ccboard serve --no-record` alone on the folder: it never owns it, and nothing
    // else does, so it deletes and posts as it always did
    let s = setup();
    s.session_with_a_call();
    s.webhook();
    let old = s.old_session("old");
    s.live(1.0, "busy", false, 1_764_000_000_000);
    let (alone, notes) = s.noting(false, true);
    assert!(!alone.owner());
    let (id, rx) = follow(&alone);
    alone.tick();
    s.live(2.0, "waiting", true, 1_764_000_010_000);
    wait_until(
        || {
            alone.tick();
            drain(&rx);
            notes.shown() > 0
        },
        Duration::from_secs(10),
        "the prompt's notification",
    );
    assert_eq!(notes.posted(), ["approval"]);
    let delete = json!({"type": "sessions_delete", "ids": ["old"], "notes": false});
    let got = ask(&alone, id, &rx, delete);
    assert_eq!(codes(&got), [] as [&str; 0], "{got:?}");
    assert!(!old.exists());
    // it owned the folder only while it deleted: the next hub is the owner
    assert!(!alone.owner() && !owner::alive(&s.dirs.app));
    assert!(s.hub(true).owner());
}

#[test]
fn a_hub_that_never_records_leaves_both_to_an_owner_beside_it() {
    let s = setup();
    s.session_with_a_call();
    s.webhook();
    let old = s.old_session("old");
    s.live(1.0, "busy", false, 1_764_000_000_000);
    let (never, notes) = s.noting(false, true);
    let _owner = s.hub(true);
    let (id, rx) = follow(&never);
    never.tick();
    s.live(2.0, "waiting", true, 1_764_000_010_000);
    wait_until(
        || {
            never.tick();
            drain(&rx);
            notes.shown() > 0
        },
        Duration::from_secs(10),
        "the prompt's notification",
    );
    assert_eq!(notes.posted(), [] as [&str; 0]);
    let delete = json!({"type": "sessions_delete", "ids": ["old"], "notes": false});
    assert_eq!(codes(&ask(&never, id, &rx, delete)), ["not_owner"]);
    assert!(old.exists());
}

#[test]
fn a_guest_tries_for_the_folder_every_two_seconds_and_owns_it_once_the_owner_is_gone() {
    // the clock is the ticks' own: nothing here waits
    use ccboard_core::store::archive::RETRY_LOCK;
    let s = setup();
    let owner = s.hub(true);
    let guest = s.hub(true);
    let never = Hub::new(s.config(false, true));
    let t0 = Instant::now();
    guest.tick_at(t0);
    never.tick_at(t0);
    assert!(!guest.owner(), "the owner runs");
    drop(owner);
    guest.tick_at(t0 + Duration::from_secs(1));
    assert!(!guest.owner(), "not tried on every tick");
    never.tick_at(t0 + RETRY_LOCK);
    assert!(!never.owner(), "a hub that never records never owns");
    guest.tick_at(t0 + RETRY_LOCK);
    assert!(guest.owner(), "the owner is gone");
    assert!(owner::alive(&s.dirs.app), "it holds the lock");
    // and it is the one that sweeps now
    let old = s.old_session("old");
    assert_eq!(guest.clean_at(NOW), 1);
    assert!(!old.exists());
}

#[test]
fn a_guest_that_becomes_the_owner_records_what_it_follows() {
    use ccboard_core::store::archive::RETRY_LOCK;
    let s = setup();
    let log = s.session_with_a_call();
    let owner = s.hub(true);
    let guest = s.hub(true);
    let (_a, rxa) = follow(&owner);
    let (_b, rxb) = follow(&guest);
    wait_until(
        || recorder_said(&owner, &rxa).0,
        Duration::from_secs(10),
        "the owner records the session",
    );
    assert_eq!(
        recorder_said(&guest, &rxb),
        (false, Some(LEFT_TO_OWNER.to_string()))
    );
    let archived = s.archive().join("s1.jsonl");
    let len = |p: &std::path::Path| std::fs::metadata(p).map_or(0, |m| m.len());
    assert_eq!(len(&archived), len(&log), "the owner archived it");
    // the owner quits: its locks go with it
    drop(rxa);
    drop(owner);
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "a1", "content": "4 passed"}]}});
    common::append(&log, format!("{result}\n").as_bytes());
    // a time past any the guest's ticks above set for its next try
    let later = Instant::now() + RETRY_LOCK;
    let mut said = Vec::new();
    wait_until(
        || {
            guest.tick_at(later);
            said.extend(
                drain(&rxb)
                    .into_iter()
                    .filter(|f| f["type"] == "recorder")
                    .map(|f| (f["on"].as_bool().unwrap(), f["stopped"].is_null())),
            );
            said.last() == Some(&(true, true)) && len(&archived) == len(&log)
        },
        Duration::from_secs(10),
        "the guest to record the session as its owner",
    );
    assert!(guest.owner());
    assert!(
        said.iter().all(|(_, no_reason)| *no_reason),
        "the board no longer says the session is left to another: {said:?}"
    );
}

#[test]
fn a_session_found_while_a_guest_is_recorded_once_the_hub_owns_the_folder() {
    // the worker that reads a new session is told whether to record it when it starts.
    // Started in a guest and installed after the hub came to own the folder, it brought
    // no recorder, and nothing made one later: the session was never recorded
    use ccboard_core::store::archive::RETRY_LOCK;
    let s = setup();
    let first = s.session_with_a_call();
    let owner = s.hub(true);
    let guest = s.hub(true);
    let (_id, rx) = follow(&guest);
    recorder_said(&guest, &rx);
    // a newer session of the project: its log, and the hook's pointer to it, at a time
    // that is set and later than any clock's
    let log = first.with_file_name("s2.jsonl");
    std::fs::write(&log, std::fs::read(&first).unwrap()).unwrap();
    let pointers = s.dirs.app.join("sessions");
    std::fs::create_dir_all(&pointers).unwrap();
    let pointer = pointers.join("s2.json");
    std::fs::write(
        &pointer,
        json!({"session_id": "s2", "cwd": s.project, "transcript_path": log}).to_string(),
    )
    .unwrap();
    set_mtime(&pointer, 4_000_000_000.0);
    // one tick, past the time the hub looks for a newer session: the worker starts, in
    // a guest. What it read is installed by a later tick only
    let looked = Instant::now() + Duration::from_secs(5);
    guest.tick_at(looked);
    assert!(!guest.owner());
    drop(owner);
    let later = looked + RETRY_LOCK;
    let archived = s.archive().join("s2.jsonl");
    let mut on = false;
    wait_until(
        || {
            guest.tick_at(later);
            for f in drain(&rx) {
                if f["type"] == "recorder" {
                    on = f["on"] == true;
                }
            }
            on && archived.exists()
        },
        Duration::from_secs(10),
        "the newer session to be recorded by the new owner",
    );
    assert!(guest.owner());
}
