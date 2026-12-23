//! The hub: one follower per followed session, shared by the subscriptions that want
//! it, and a bounded outbound queue per client (PLAN 7.2, 8; port of the reference's
//! `monitor/hub.py`, without a network: the server feeds it text and drains the queues).
//!
//! Deciding what to send happens under the hub's lock; sending is the server's job, one
//! queue per client, so a slow client never stalls the others. A client 1,000 frames
//! behind is dropped (its queue closes) and reconnects on its own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TrySendError, channel, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::frames::{
    ClientFrame, HistorySpec, ReplayPlace, ReplayTo, ServerFrame, ServerInfo, SessionInfo, VERSION,
    WireDelta, parse_client,
};
use super::notify::{Notice, Notifier};
use crate::adapter::Adapter;
use crate::follow::follower::json_size;
use crate::follow::locator::recent_projects;
use crate::follow::tailer::Tailer;
use crate::follow::watch::watch_into;
use crate::follow::{Follower, Locator, Options, RereadPlan, SeekTo, Target};
use crate::model::{Event, EventBody};
use crate::paths::{Dirs, now_secs};
use crate::shell::Shell;
use crate::state::git::GitRead;
use crate::state::{Delta, SLICES};
use crate::store::archive::Recorder;
use crate::store::db::Connection;
use crate::store::search::iso;

/// Frames waiting for one client before it counts as dead.
pub const QUEUE_MAX: usize = 1000;
/// A snapshot or events frame stays under this many bytes of events.
pub const CHUNK_BYTES: usize = 1 << 20;
/// The events a new subscription gets (9.7b): the newest this many, not the whole ring;
/// older turns come back through `history`.
pub const FIRST_PAGE: usize = 2_000;
/// A follower nobody subscribes to is closed after this long.
pub const IDLE_CLOSE: Duration = Duration::from_secs(30);
/// The status is sent on change and at least this often.
pub const STATUS_EVERY: Duration = Duration::from_secs(5);
/// A client silent for this long is dropped.
pub const SILENCE_MAX: Duration = Duration::from_secs(60);
/// The settings that change what the app does by itself, for the debug log's header
/// (owner's note 20): the two follow choices, whether a lock or a last session is saved,
/// quiet hours, recording. Yes/no and choices only.
fn log_settings(db: Option<&rusqlite::Connection>) {
    let Some(values) = db.and_then(|c| crate::store::settings::get_all(c).ok()) else {
        return;
    };
    let text = |k: &str| {
        values
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let set = |k: &str| values.get(k).is_some_and(|v| !v.is_null() && v != "");
    let recording = values
        .get("recording")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    tracing::info!(
        on_new_session = text(crate::follow::ON_NEW_SESSION),
        on_session_end = text(crate::follow::ON_SESSION_END),
        lock_saved = set("follow.lock"),
        last_saved = set("follow.last"),
        quiet_hours = set(super::notify::QUIET_FROM),
        recording,
        "settings at start"
    );
}

/// How often the debug log's heartbeat is written.
pub const HEARTBEAT_EVERY: Duration = Duration::from_secs(60);

/// What a heartbeat says (owner's note 20): ids, counts and sizes only.
#[derive(Debug, Clone, PartialEq)]
pub struct Beat {
    /// Clients connected (windows, browser tabs).
    pub clients: usize,
    /// Sessions followed.
    pub followers: usize,
    /// This process's memory, in MB.
    pub rss_mb: u64,
    /// Each followed session.
    pub sessions: Vec<BeatSession>,
}

/// One followed session in a heartbeat.
#[derive(Debug, Clone, PartialEq)]
pub struct BeatSession {
    /// Its id.
    pub id: String,
    /// Its log's size, in MB.
    pub log_mb: f64,
    /// How much of its log is not read yet, in KB.
    pub behind_kb: u64,
    /// The events held for it.
    pub events: usize,
}

/// This process's resident memory, in MB (0 when it cannot be read).
fn own_rss_mb() -> u64 {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
    let pid = Pid::from_u32(std::process::id());
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    system.process(pid).map_or(0, |p| p.memory() / 1_000_000)
}

/// The debug line for a board's `log` frame: `what` and its facts, kept short and plain
/// so nothing of a session can ride along: strings, numbers, bools and lists of them, a
/// string cut at [`BOARD_TEXT_MAX`] characters, at most [`BOARD_KEYS_MAX`] facts and 8
/// items a list; an object is dropped.
pub fn board_line(what: &str, data: &serde_json::Map<String, Value>) -> String {
    fn short(text: &str) -> String {
        text.chars().take(BOARD_TEXT_MAX).collect()
    }
    fn plain(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(format!("{:?}", short(s))),
            Value::Number(_) | Value::Bool(_) | Value::Null => Some(v.to_string()),
            _ => None,
        }
    }
    let facts: Vec<String> = data
        .iter()
        .take(BOARD_KEYS_MAX)
        .filter_map(|(k, v)| {
            let shown = match v {
                Value::Array(items) => {
                    let kept: Vec<String> = items.iter().take(8).filter_map(plain).collect();
                    Some(format!("[{}]", kept.join(",")))
                }
                v => plain(v),
            }?;
            Some(format!("{}={shown}", short(k)))
        })
        .collect();
    format!("board: {} {}", short(what), facts.join(" "))
        .trim_end()
        .to_string()
}

/// A board log line's longest string.
pub const BOARD_TEXT_MAX: usize = 64;
/// A board log line's most facts.
pub const BOARD_KEYS_MAX: usize = 16;

/// How often the locator looks for a newer session.
pub const LOCATE_EVERY: Duration = Duration::from_secs(1);

/// What the hub needs to know.
pub struct HubConfig {
    /// Claude Code's folder and this app's folder.
    pub dirs: Dirs,
    /// The folder a `project: null` subscription means.
    pub project: PathBuf,
    /// Archive and index the followed sessions.
    pub record: bool,
    /// Recording stays off whatever the settings say (`ccboard serve --no-record`).
    pub forced_off: bool,
    /// Native actions.
    pub shell: Arc<dyn Shell>,
}

/// One connected client.
struct Client {
    tx: SyncSender<String>,
    subs: BTreeMap<String, String>,
    system: bool,
    last_seen: Instant,
}

/// One followed target (a project, a session, or "any") and its follower.
struct Entry {
    locator: Locator,
    follower: Option<Follower>,
    recorder: Option<Recorder>,
    _watcher: Option<notify::RecommendedWatcher>,
    last_status: Option<ServerFrame>,
    status_sent: Option<Instant>,
    next_locate: Option<Instant>,
    empty_since: Option<Instant>,
    skipped_sent: u64,
    owner: bool,
    /// The board was last told the session is left to the data folder's owner
    /// ([`LEFT_TO_OWNER`]).
    left_said: bool,
    project: Option<String>,
    /// The git slice needs reading (a new session, or a tool result since).
    git_due: bool,
    /// A replay of an archived log at this speed (PLAN 3.6); never recorded again.
    pace: Option<f64>,
    /// The replay starts paused at its first turn's prompt (issue 2).
    start_paused: bool,
    /// The replay state last sent: (paused, done).
    replay_sent: Option<(bool, bool, u32)>,
    /// A replay's turns, from the archive's meta.json (owner's note 15).
    turns_total: Option<u32>,
    git_at: Option<Instant>,
    /// A follower is being built for it on a worker (review PRO-6).
    building: bool,
    /// The recorder, out on a worker taking the archive's lock over, for this log; and
    /// whether it holds the lock by now ([`Recorder::holds`]).
    recorder_job: Option<(PathBuf, Receiver<Recorder>, Arc<AtomicBool>)>,
    /// Git being read on a worker for this log, off the hub's lock (review PRO-6 = STA-2).
    git_job: Option<(PathBuf, Receiver<GitRead>)>,
    /// The call a permission prompt asked about, until its result (phase 9.3b).
    asked: Option<String>,
}

/// Git is read at most this often, and only after something happened (a tool result).
pub const GIT_EVERY: Duration = Duration::from_secs(2);
/// The archive is swept with the retention settings this often (PLAN 12; review B.4)...
pub const CLEAN_EVERY: Duration = Duration::from_secs(3600);
/// ...the first time this long after the hub's first tick, so starting stays fast.
pub const CLEAN_FIRST: Duration = Duration::from_secs(120);
/// While a session no entry follows holds notices, the settings are read this often
/// (the quiet hours are judged by the minute).
const HELD_SETTINGS_EVERY: Duration = Duration::from_secs(60);

/// How often the day's and the week's spend are checked against the budget (9.10b).
pub const BUDGET_EVERY: Duration = Duration::from_secs(60);
/// PLAN 12's defaults for `archive_days` and `archive_max_mb`.
pub const ARCHIVE_DAYS: f64 = 90.0;
/// See [`ARCHIVE_DAYS`].
pub const ARCHIVE_MAX_MB: f64 = 2000.0;

/// Why a guest records nothing with Recording on, in the `recorder` frame's `stopped`
/// (the settings screen shows it).
pub const LEFT_TO_OWNER: &str = "another ccboard owns this data folder: this one only shows the session and records nothing of it";
/// A guest's answer to `sessions_delete` while an owner runs.
pub const NOT_OWNER: &str = "another ccboard owns this data folder: delete it there";

/// The hub. Share it with `Arc`; every method takes `&self`.
pub struct Hub {
    inner: Mutex<Inner>,
    wake_tx: Sender<()>,
    wake_rx: Mutex<Receiver<()>>,
}

pub(super) struct Inner {
    pub(super) cfg: HubConfig,
    clients: BTreeMap<u64, Client>,
    next_id: u64,
    entries: BTreeMap<String, Entry>,
    pub(super) db: Option<Connection>,
    /// The folder `ccboard pane dev` serves a pane from (step 8.2).
    pub(super) dev_pane: Option<std::path::PathBuf>,
    started: String,
    system: Option<sysinfo::System>,
    /// When the system is sampled next: once a second, however often the hub ticks
    /// (PLAN 2.2; review PRO-5).
    next_system: Option<Instant>,
    wake_tx: Sender<()>,
    /// When the archive is swept next (set on the first tick).
    next_clean: Option<Instant>,
    /// Why there is no database, when a newer ccboard wrote it (`db::TooNew`'s sentence):
    /// the `no_store` answers say it.
    pub(super) too_new: Option<String>,
    /// This hub owns the data folder: of the processes on it, the one that records,
    /// sweeps the retention, deletes and posts to the webhook (`store::owner`). The
    /// others are guests.
    pub(super) folder_owner: bool,
    /// The data folder's lock, for as long as this hub owns it. None in a guest, and in
    /// an owner whose lock file could not be opened.
    _folder_lock: Option<crate::store::owner::OwnerLock>,
    /// When a guest tries for the data folder next (on its first tick, then every
    /// [`crate::store::archive::RETRY_LOCK`]).
    next_own: Option<Instant>,
    /// The settings `release_held` read, and the tick's time when it did: read again a
    /// minute later, not on every tick (issue 39). None while no left session holds.
    held_settings: Option<(Instant, BTreeMap<String, Value>)>,
    /// Each session's notifier, by session id: one however many entries follow it, so an
    /// event is posted once (review PRO-10).
    notifiers: BTreeMap<String, Notifier>,
    /// The budget alerts' notifier: one for the hub, not per session (phase 9.10b).
    budget: Notifier,
    /// The local minute of the day a test gave (`Hub::set_minute_for_test`); None in the
    /// product, which reads the machine's clock (`local_minute`).
    minute: Option<u32>,
    /// When the budget is next checked.
    next_budget: Option<Instant>,
    /// The Claude Code sessions running, as last sent (3.2).
    live: Vec<crate::follow::LiveSession>,
    /// When they are looked at next.
    next_live: Option<Instant>,
    /// When the debug log's heartbeat is written next (owner's note 20).
    next_heartbeat: Option<Instant>,
    /// Followers built on workers for a tick's switch, to install (review PRO-6).
    built_tx: Sender<Built>,
    built_rx: Receiver<Built>,
    /// History answers read again from a log on workers, to send (review PRO-6).
    history_tx: Sender<Answer>,
    history_rx: Receiver<Answer>,
    /// Answers to user panes' queries run on workers, to send: the client and the frame
    /// (issue 39).
    query_tx: Sender<(u64, ServerFrame)>,
    query_rx: Receiver<(u64, ServerFrame)>,
    /// How many of those workers run now for each pane id: at most [`MAX_PANE_QUERIES`]
    /// in all and [`MAX_QUERIES_PER_PANE`] for one. A pane with none has no entry.
    query_running: Arc<Mutex<BTreeMap<String, usize>>>,
    /// How many of the next followers' polls panic (`Hub::panic_polls_for_test`); 0 in
    /// the product.
    panic_polls: u32,
    /// How many of the next followers' turns panic after their read
    /// (`Hub::panic_reads_for_test`); 0 in the product.
    panic_reads: u32,
    /// How many ticks in a row ended in a panic; 0 after one that did not.
    tick_failures: u32,
}

/// One running pane query's place among the [`MAX_PANE_QUERIES`], and among its pane's
/// [`MAX_QUERIES_PER_PANE`]: given back when dropped, so also when the worker never
/// started or its query panicked.
struct QuerySlot {
    running: Arc<Mutex<BTreeMap<String, usize>>>,
    pane: String,
}

impl QuerySlot {
    /// A place for a query of `pane`, when one is free in all and for that pane.
    fn take(running: &Arc<Mutex<BTreeMap<String, usize>>>, pane: &str) -> Option<Self> {
        let mut now = running.lock().unwrap_or_else(|e| e.into_inner());
        let all: usize = now.values().sum();
        let own = now.get(pane).copied().unwrap_or(0);
        if all >= MAX_PANE_QUERIES || own >= MAX_QUERIES_PER_PANE {
            return None;
        }
        now.insert(pane.to_string(), own + 1);
        Some(Self {
            running: running.clone(),
            pane: pane.to_string(),
        })
    }
}

impl Drop for QuerySlot {
    fn drop(&mut self) {
        let mut now = self.running.lock().unwrap_or_else(|e| e.into_inner());
        match now.get_mut(&self.pane) {
            Some(n) if *n > 1 => *n -= 1,
            _ => {
                now.remove(&self.pane);
            }
        }
    }
}

/// After this many ticks in a row that ended in a panic the hub's state is stale and
/// nothing says when it will not be: every client is told and dropped, and none is let
/// in until a tick runs to its end. Five: a fault that passes in a few ticks (they come
/// once a second, or sooner when a log changes) costs no connection.
pub const TICK_FAILURES_MAX: u32 = 5;

/// The most user panes' queries that run at once, over every pane and client: each may
/// take 5 s and hold what SQLite builds for it (a row of 64 MiB at most). One more is answered
/// "busy" (security review, 2026-12-23: a pane started a worker for every frame it sent).
/// Eight: the board lets one pane's frame have four open, so two panes' worth.
pub const MAX_PANE_QUERIES: usize = 8;

/// The most of those that are one pane's (by the pane id of the request), in every
/// window and client: one more is answered "busy" too. Four, what the board lets one
/// frame have open: a pane that fills its own places leaves four to the others (second
/// security review, 5b: eight slow queries of one pane refused every other pane).
pub const MAX_QUERIES_PER_PANE: usize = 4;

/// A turn read again on a worker: the client, its subscription, the session it was read
/// for, the turn, the events.
type Answer = (u64, String, String, u32, Vec<Event>);

/// Try for the data folder's lock: whether this hub owns the folder, and the lock when
/// it holds it. A hub that never records (`ccboard serve --no-record`, a folder a newer
/// ccboard wrote) does not try: it would keep one that records from owning. A lock file
/// that cannot be opened says nothing of an owner: the hub acts alone, as every hub did.
fn own_folder(cfg: &HubConfig) -> (bool, Option<crate::store::owner::OwnerLock>) {
    use crate::store::owner::{Take, take};
    if cfg.forced_off {
        return (false, None);
    }
    match take(&cfg.dirs.app) {
        Take::Held(lock) => (true, Some(lock)),
        Take::Taken => {
            tracing::info!(
                "another ccboard owns this data folder: this one follows and shows, and does not record"
            );
            (false, None)
        }
        Take::Unknown(e) => {
            tracing::warn!(error = %e, "cannot open the data folder's lock (owner.lock): acting as its only ccboard");
            (true, None)
        }
    }
}

/// A hub kept busy by a test (`Hub::hold_for_test`); free again when dropped.
#[doc(hidden)]
pub struct HeldHub<'a>(#[allow(dead_code)] MutexGuard<'a, Inner>);

impl Hub {
    /// A hub with no clients yet.
    pub fn new(cfg: HubConfig) -> Arc<Self> {
        let (wake_tx, wake_rx) = channel();
        let (built_tx, built_rx) = channel();
        let (history_tx, history_rx) = channel();
        let (query_tx, query_rx) = channel();
        // always open: settings, layouts, notes and bookmarks live there whether or not
        // sessions are recorded; `record` gates the archive and the index only (review B.2)
        let opened = crate::store::db::open(&crate::store::db_path(&cfg.dirs.app));
        // a newer ccboard's folder: nothing is recorded into it, whatever the tray says,
        // and every store request is answered with what to do
        let too_new = opened
            .as_ref()
            .err()
            .filter(|e| crate::store::db::too_new(e))
            .map(ToString::to_string);
        let mut cfg = cfg;
        if too_new.is_some() {
            (cfg.record, cfg.forced_off) = (false, true);
        }
        let db = opened
            .map_err(|e| tracing::warn!(error = %e, "cannot open the database"))
            .ok();
        let (folder_owner, folder_lock) = own_folder(&cfg);
        log_settings(db.as_ref());
        let inner = Inner {
            cfg,
            too_new,
            folder_owner,
            _folder_lock: folder_lock,
            next_own: None,
            clients: BTreeMap::new(),
            next_id: 1,
            entries: BTreeMap::new(),
            db,
            dev_pane: None,
            started: iso(now_secs()),
            system: None,
            next_system: None,
            wake_tx: wake_tx.clone(),
            next_clean: None,
            held_settings: None,
            notifiers: BTreeMap::new(),
            budget: Notifier::default(),
            minute: None,
            next_budget: None,
            live: Vec::new(),
            next_live: None,
            next_heartbeat: None,
            built_tx,
            built_rx,
            history_tx,
            history_rx,
            query_tx,
            query_rx,
            query_running: Arc::default(),
            panic_polls: 0,
            panic_reads: 0,
            tick_failures: 0,
        };
        Arc::new(Self {
            inner: Mutex::new(inner),
            wake_tx,
            wake_rx: Mutex::new(wake_rx),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// For tests only: keeps the hub busy until the returned value is dropped, as a slow
    /// tick does (a large archive listed, a long log caught up). Nothing in the product
    /// calls it (issue 32: the server's test needed a hub that is really held).
    #[doc(hidden)]
    pub fn hold_for_test(&self) -> HeldHub<'_> {
        HeldHub(self.lock())
    }

    /// For tests only: the next `polls` polls of a follower panic, as a fault in the
    /// tick would. Nothing in the product calls it (architecture review 2026-12-23,
    /// change 7: a tick that panicked was never run again).
    #[doc(hidden)]
    pub fn panic_polls_for_test(&self, polls: u32) {
        self.lock().panic_polls = polls;
    }

    /// For tests only: the next `reads` turns of a follower in a tick panic after the
    /// follower has read its log, as a fault in what is done with the events would
    /// (the second review of 2026-12-23, 12). Nothing in the product calls it.
    #[doc(hidden)]
    pub fn panic_reads_for_test(&self, reads: u32) {
        self.lock().panic_reads = reads;
    }

    /// For tests only: the local minute of the day (0..1440) the quiet hours are judged
    /// by from now on, in place of the machine's clock (a test never depends on the
    /// clock). Nothing in the product calls it (issue 27).
    #[doc(hidden)]
    pub fn set_minute_for_test(&self, minute: u32) {
        self.lock().minute = Some(minute);
    }

    /// A new client: its id and the queue of frames (JSON text) to send it. `welcome`
    /// and `live` are already queued. While the ticks keep failing
    /// ([`TICK_FAILURES_MAX`]) the queue is closed and empty: the socket closes, and with
    /// no frame the board waits longer before each new try.
    pub fn connect(&self) -> (u64, Receiver<String>) {
        let (tx, rx) = sync_channel(QUEUE_MAX);
        let mut inner = self.lock();
        if inner.tick_failures >= TICK_FAILURES_MAX {
            let id = inner.next_id;
            inner.next_id += 1;
            return (id, rx);
        }
        // the board reads this first list as "none run" when it is empty (note 30): a hub
        // that has not looked yet (its first tick is up to a second away) looks now.
        // Before the client is added, so the change goes only to the others.
        if inner.next_live.is_none() {
            inner.live_sessions(Instant::now());
        }
        let id = inner.next_id;
        inner.next_id += 1;
        let client = Client {
            tx,
            subs: BTreeMap::new(),
            system: false,
            last_seen: Instant::now(),
        };
        inner.clients.insert(id, client);
        let server = ServerInfo {
            version: crate::VERSION.to_string(),
            pid: std::process::id(),
            started: inner.started.clone(),
        };
        inner.send(id, &ServerFrame::Welcome { v: VERSION, server });
        let frame = ServerFrame::Live {
            sessions: inner.live.clone(),
        };
        inner.send(id, &frame);
        (id, rx)
    }

    /// A client went away.
    pub fn disconnect(&self, id: u64) {
        self.lock().drop_client(id);
    }

    /// One frame from a client, as text. Unknown or bad frames are ignored.
    pub fn receive(&self, id: u64, text: &str) {
        let Some(frame) = parse_client(text) else {
            // the frame's type only: a frame may carry notes or a pane's settings
            let kind = serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| v.get("type")?.as_str().map(str::to_string));
            tracing::debug!(client = id, kind = ?kind, "ignored a frame the hub cannot read");
            return;
        };
        let mut inner = self.lock();
        // a client the hub dropped (silent, too far behind) may still have frames on
        // their way: nothing is made for them, an entry nobody would release least of all
        // (review PRO-11)
        let Some(c) = inner.clients.get_mut(&id) else {
            return;
        };
        c.last_seen = Instant::now();
        // a user pane's SQL may run for seconds: only its permission is checked under the
        // lock (review PRO-6 = STO-6), and it runs on a worker, as a turn read again
        // below: this client's next frames do not wait behind it (issue 39)
        if let ClientFrame::Query {
            pane,
            req,
            sql,
            params,
            limit,
        } = &frame
            && inner.pane_may_query(pane)
        {
            // answered at once when no worker may start, or none can
            let busy = ServerFrame::Query {
                pane: pane.clone(),
                req: *req,
                result: serde_json::Value::Null,
                error: Some("busy: too many queries are running, ask again in a moment".into()),
            };
            let Some(slot) = QuerySlot::take(&inner.query_running, pane) else {
                inner.send(id, &busy);
                return;
            };
            let path = crate::store::db_path(&inner.cfg.dirs.app);
            let (done, wake) = (inner.query_tx.clone(), inner.wake_tx.clone());
            drop(inner);
            let (pane, req, limit) = (pane.clone(), *req, *limit);
            let (sql, params) = (sql.clone(), params.clone());
            // the answer is sent by the next tick, which the worker wakes
            let run = move || {
                let answer = super::requests::pane_answer(&path, pane, req, &sql, &params, limit);
                // before the answer goes: who has it may ask again at once
                drop(slot);
                let _ = done.send((id, answer));
                let _ = wake.send(());
            };
            // a worker that cannot start drops `run`, and the slot with it
            if let Err(e) = std::thread::Builder::new()
                .name("ccboard-query".into())
                .spawn(run)
            {
                tracing::warn!(error = %e, "cannot start a worker for a pane's query");
                self.lock().send(id, &busy);
            }
            return;
        }
        // the project's file list runs `git ls-files` or walks the folder, which can take
        // long on a big tree: only the root is found under the lock (review PRO-6)
        if let ClientFrame::ProjectFiles { sub } = &frame {
            let Some(root) = inner.project_root(id, sub) else {
                return;
            };
            drop(inner);
            let (paths, truncated) = crate::project::files(&root);
            let frame = ServerFrame::ProjectFiles {
                sub: sub.clone(),
                root: root.to_string_lossy().into_owned(),
                paths,
                truncated,
            };
            self.lock().send(id, &frame);
            return;
        }
        // a turn no longer in memory is read again from the log on a worker, which sends
        // the answer itself: a big turn, or a log that is slow to open, never holds the
        // hub (review PRO-6)
        if let ClientFrame::History { sub, turn } = &frame
            && let Some(plan) = inner.history_plan(id, sub, *turn)
        {
            let (done, wake) = (inner.history_tx.clone(), inner.wake_tx.clone());
            let session = inner
                .follower_for(id, sub)
                .map(|f| f.session().session_id.clone())
                .unwrap_or_default();
            drop(inner);
            let (sub, turn) = (sub.clone(), *turn);
            // the answer is sent by the next tick, which the worker wakes
            let read = move || {
                let events = plan.run().events;
                let _ = done.send((id, sub, session, turn, events));
                let _ = wake.send(());
            };
            if let Err(e) = std::thread::Builder::new()
                .name("ccboard-history".into())
                .spawn(read)
            {
                tracing::warn!(error = %e, "cannot start a worker to read a turn again");
            }
            return;
        }
        // a search can scan the whole index and an export reads a whole archived log: only
        // the app folder is taken under the lock (review PRO-21). Without a database they
        // go on to `request`, which answers `no_store`
        if matches!(
            frame,
            ClientFrame::Search { .. } | ClientFrame::Export { .. }
        ) && inner.db.is_some()
        {
            let app = inner.cfg.dirs.app.clone();
            drop(inner);
            // an export's answer, or its error, carries the request's id (issue 39)
            let req = frame.req().map(str::to_string);
            if let Some(answer) = super::requests::off_lock(&app, frame) {
                self.lock().send(id, &answer.with_req(req.as_deref()));
            }
            return;
        }
        // a history row's change reads a whole archived log: not under the lock
        // (changes.md B18, 2026-12-11; note 11 named it)
        if let ClientFrame::FileChange { .. } = &frame {
            let app = inner.cfg.dirs.app.clone();
            drop(inner);
            self.lock()
                .send(id, &super::requests::file_change(&app, frame));
            return;
        }
        // a file's diff reads the session's log again: only its path is taken under the
        // lock (owner's note 11); a subscription with no session is not answered
        if let ClientFrame::FileDiff { sub, .. } = &frame {
            let Some((log, session)) = inner
                .follower_for(id, sub)
                .map(|f| (f.session().path.clone(), f.session().session_id.clone()))
            else {
                return;
            };
            let app = inner.cfg.dirs.app.clone();
            drop(inner);
            let req = frame.req().map(str::to_string);
            if let Some(answer) = super::requests::file_diff(&app, &log, &session, frame) {
                self.lock().send(id, &answer.with_req(req.as_deref()));
            }
            return;
        }
        // a new subscription's session is read to its end off the lock: the other clients
        // and the ticks go on meanwhile (review PRO-6)
        if let Some(build) = inner.prepare(id, &frame) {
            let wake = inner.wake_tx.clone();
            drop(inner);
            let built = build.run(wake);
            let key = built.key.clone();
            inner = self.lock();
            // the subscribers that had `none` meanwhile learn of the session now, not on
            // the next tick (changes.md A6, 2026-12-11); with nobody on the entry yet the
            // greeting below says it all (`switched` would mark the skipped counts sent)
            // A replay asked for again (the replay bar's "start again") has its asker on
            // the entry already: `replay` greets it, once, as for a switch (issue 38: it
            // was greeted here and there, the first page and every slice twice)
            let replay = matches!(frame, ClientFrame::Replay { .. });
            if inner.install(built) && !replay && !inner.subscribers(&key).is_empty() {
                inner.switched(&key);
            }
        }
        inner.handle(id, frame);
    }

    /// Follow what changed: poll every follower and send what is new.
    pub fn tick(&self) {
        self.tick_at(Instant::now());
    }

    /// [`Hub::tick`] with a given "now" (tests).
    ///
    /// A panic inside a tick ends that tick only: the lock was taken first, so it is not
    /// poisoned, and the next tick runs. The thread that ticks was never started again
    /// (architecture review 2026-12-23, change 7).
    pub fn tick_at(&self, now: Instant) {
        let mut inner = self.lock();
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| inner.tick(now)));
        inner.ticked(ran.err());
    }

    /// Run until `stop` is dropped or sends: tick when a watched folder changes, and
    /// at least once a second (status heartbeat, new sessions, silent clients).
    pub fn run(&self, stop: &Receiver<()>) {
        loop {
            let woke = self
                .wake_rx
                .lock()
                .map(|rx| rx.recv_timeout(Duration::from_secs(1)));
            if let Ok(Ok(())) = &woke {
                while self.wake_rx.lock().is_ok_and(|rx| rx.try_recv().is_ok()) {}
            }
            self.tick();
            match stop.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                _ => return,
            }
        }
    }

    /// Turn recording (the archive and the index) on or off for every session followed now
    /// and later (the tray's "Recording" item). Replays are never recorded. The database
    /// stays open either way: it also holds the settings.
    pub fn set_recording(&self, on: bool) {
        self.lock().set_record(on);
    }

    /// Serve a pane from this folder as it is, with what it asks for allowed
    /// (`ccboard pane dev`, step 8.2).
    pub fn set_dev_pane(&self, folder: Option<std::path::PathBuf>) {
        self.lock().dev_pane = folder;
    }

    /// The folder of the pane being developed.
    pub fn dev_pane(&self) -> Option<std::path::PathBuf> {
        self.lock().dev_pane.clone()
    }

    /// A file of the pane being developed changed: every board reloads it.
    pub fn pane_changed(&self, id: &str) {
        let mut inner = self.lock();
        let ids: Vec<u64> = inner.clients.keys().copied().collect();
        let frame = ServerFrame::PaneReload { id: id.to_string() };
        for c in ids {
            inner.send(c, &frame);
        }
    }

    /// Keep settings changed outside the board (the tray's Recording and Launch at login)
    /// and send every board the settings as they are now, so an open Settings screen shows
    /// the change (owner's check, 2026-12-03). The values only: what they do (recording,
    /// the login item) the caller has done already.
    pub fn put_settings(&self, values: &BTreeMap<String, Value>) {
        let mut inner = self.lock();
        let Some(db) = inner.db.as_ref() else {
            return;
        };
        let now = crate::store::settings::put(db, values)
            .and_then(|()| crate::store::settings::get_all(db));
        let values = match now {
            Ok(values) => values,
            Err(e) => {
                tracing::warn!(error = %e, "cannot keep a setting from the tray");
                return;
            }
        };
        let frame = ServerFrame::Settings { values, req: None };
        let ids: Vec<u64> = inner.clients.keys().copied().collect();
        for c in ids {
            inner.send(c, &frame);
        }
    }

    /// Sweep the archive now with the retention settings (`archive_days`,
    /// `archive_max_mb`); the hub also does it once an hour. Returns the sessions removed.
    pub fn clean_now(&self) -> usize {
        self.clean_at(now_secs())
    }

    /// [`Hub::clean_now`] with a given "now", in seconds since 1970 (tests).
    pub fn clean_at(&self, now: f64) -> usize {
        self.lock().clean(now)
    }

    /// Whether this hub owns the data folder (`store::owner`): true for the first
    /// long-running ccboard on it, false for one started beside it (a guest).
    pub fn owner(&self) -> bool {
        self.lock().folder_owner
    }

    /// Whether the hub records.
    pub fn recording(&self) -> bool {
        self.lock().cfg.record
    }

    /// Wake the run loop (a frame arrived that needs a poll).
    pub fn wake(&self) {
        let _ = self.wake_tx.send(());
    }

    /// The number of followers alive (tests).
    pub fn followers(&self) -> usize {
        self.lock()
            .entries
            .values()
            .filter(|e| e.follower.is_some())
            .count()
    }

    /// The number of entries, followed or not (tests).
    pub fn entries(&self) -> usize {
        self.lock().entries.len()
    }

    /// The number of sessions with a notifier (tests).
    pub fn notifiers(&self) -> usize {
        self.lock().notifiers.len()
    }

    /// Git is being read for some session; its frame comes on a later tick (review PRO-6).
    pub fn git_pending(&self) -> bool {
        self.lock().entries.values().any(|e| e.git_job.is_some())
    }

    /// The number of connected clients (tests).
    pub fn clients(&self) -> usize {
        self.lock().clients.len()
    }

    /// The heartbeat's facts now (what the debug log's heartbeat line says).
    pub fn beat(&self) -> Beat {
        self.lock().beat()
    }
}

/// The context warning's threshold (`notify.compaction_share`, phase 9.11): a share of the
/// window, 0.85 when unset, 0 for off.
fn compaction_share(db: Option<&rusqlite::Connection>) -> f64 {
    db.and_then(|c| crate::store::settings::get_all(c).ok())
        .and_then(|s| s.get(COMPACTION_SHARE).and_then(Value::as_f64))
        .unwrap_or(COMPACTION_DEFAULT)
        .max(0.0)
}

/// The setting of the context warning's threshold.
pub const COMPACTION_SHARE: &str = "notify.compaction_share";
/// Its default.
pub const COMPACTION_DEFAULT: f64 = 0.85;

/// An archived log's turns, from its meta.json next to it (owner's note 15).
fn archived_turns(log: &Path) -> Option<u32> {
    let meta = log.with_extension("meta.json");
    let value: Value = serde_json::from_slice(&std::fs::read(meta).ok()?).ok()?;
    u32::try_from(value.get("turns")?.as_u64()?).ok()
}

/// The settings' changes to the watchers (owner's note 7); none without a database.
fn watch_config(db: Option<&rusqlite::Connection>) -> crate::watch::WatchConfig {
    db.and_then(|c| crate::store::settings::get_all(c).ok())
        .map(|values| crate::watch::WatchConfig::from_settings(&values))
        .unwrap_or_default()
}

/// The entry key for a subscription target.
fn key_of(target: &Target) -> String {
    match target {
        Target::Project(p) => format!("project:{}", p.display()),
        Target::Any => "any".into(),
        Target::Explicit(s) => format!("session:{s}"),
    }
}

/// The key of a replay's entry: one per client and subscription, so a pane's own replay
/// of the session the strip replays has its own pace, pause and place (issue 23: without
/// the subscription the second started the first over, and a control moved both).
fn replay_key(client: u64, sub: &str, session: &str) -> String {
    format!("replay:{client}:{sub}:{session}")
}

/// An archived session's id that names a file inside the archive folder: the hook checks
/// its ids the same way, so the function is the core's (issue 39).
pub(super) use crate::paths::safe_id;

/// Events in groups whose JSON stays under [`CHUNK_BYTES`].
pub fn chunks(events: &[Event]) -> Vec<Vec<Event>> {
    let mut out: Vec<Vec<Event>> = vec![Vec::new()];
    let mut size = 0;
    for e in events {
        let n = json_size(e);
        if size + n > CHUNK_BYTES && !out.last().is_some_and(Vec::is_empty) {
            out.push(Vec::new());
            size = 0;
        }
        size += n;
        out.last_mut().expect("never empty").push(e.clone());
    }
    out
}

/// A session to follow, read to its end off the hub's lock (review PRO-6).
struct Build {
    key: String,
    session: crate::follow::Session,
    dirs: Dirs,
    pace: Option<f64>,
    /// A replay that starts paused at its first turn's prompt (issue 2).
    start_paused: bool,
    record: bool,
    /// The settings' changes to the watchers, set before the log is read (owner's note
    /// 7): the catch-up runs the watchers.
    config: crate::watch::WatchConfig,
}

/// A follower caught up with its log, its watcher, and its recorder holding the archive.
struct Built {
    key: String,
    follower: Follower,
    recorder: Option<Recorder>,
    watcher: Option<notify::RecommendedWatcher>,
}

impl Build {
    /// Watch the folders, take the archive over and catch up with the log (slow for a big
    /// log or archive: never under the hub's lock).
    fn run(self, wake: Sender<()>) -> Built {
        let Self {
            key,
            session,
            dirs,
            pace,
            start_paused,
            record,
            config,
        } = self;
        let log_dir = session.path.parent().map(PathBuf::from).unwrap_or_default();
        let sessions_dir = dirs.claude.join("sessions");
        let (watcher, all) = watch_into(
            &[
                log_dir.as_path(),
                sessions_dir.as_path(),
                dirs.app.as_path(),
            ],
            wake,
        );
        if !all {
            // a folder that does not exist yet (Claude's sessions folder) is normal
            tracing::debug!(dir = %log_dir.display(), watcher = watcher.is_some(), "not every folder is watched; the run loop still ticks every second");
        }
        let recorder = record.then(|| {
            let archive = crate::store::archive_dir(&dirs.app);
            let mut r = Recorder::new(&session.path, &session.session_id, &archive);
            // its own connection: the hub's stays behind the lock
            let conn = crate::store::db::open(&crate::store::db_path(&dirs.app)).ok();
            r.take_over(conn.as_ref());
            r
        });
        let mut follower = match pace {
            Some(speed) => Follower::with_tailer(session, &dirs, Options::default(), |p, _| {
                Tailer::paced(p, speed)
            }),
            None => Follower::new(session, &dirs, Options::default()),
        };
        follower.watchers_mut().configure(&config);
        if start_paused {
            // the catch-up below reads to the first prompt and stops there (issue 2)
            follower.set_paused(true);
            follower.seek(SeekTo::Turn(1));
        }
        follower.catch_up(); // before anyone is greeted, keeping no batch (9.7)
        Built {
            key,
            follower,
            recorder,
            watcher,
        }
    }
}

impl Inner {
    /// The settings' changes to the watchers, on every followed log's watchers now (owner's
    /// note 7): a `settings_put` touched a watcher's key.
    pub(super) fn set_watch_config(&mut self) {
        let config = watch_config(self.db.as_ref());
        for entry in self.entries.values_mut() {
            if let Some(f) = entry.follower.as_mut() {
                f.watchers_mut().configure(&config);
            }
        }
    }

    /// The settings as they are now to every client but `except`: a `settings_put` from one
    /// window reaches the other windows' Settings screens (changes.md B12, 2026-12-11).
    pub(super) fn settings_to_others(&mut self, except: u64, values: &BTreeMap<String, Value>) {
        let ids: Vec<u64> = self
            .clients
            .keys()
            .copied()
            .filter(|c| *c != except)
            .collect();
        for c in ids {
            self.send(
                c,
                &ServerFrame::Settings {
                    values: values.clone(),
                    req: None,
                },
            );
        }
    }

    /// Recording on or off for every session followed now and later (the tray, and the
    /// board's settings since 3.6). Replays are never recorded.
    pub(super) fn set_record(&mut self, on: bool) {
        // `--no-record` holds whatever the settings or the tray say (review PRO-17)
        let on = on && !self.cfg.forced_off;
        self.cfg.record = on;
        // a guest keeps what is asked and records nothing: the owner does
        let on = on && self.folder_owner;
        let archive = crate::store::archive_dir(&self.cfg.dirs.app);
        for entry in self.entries.values_mut() {
            if !on {
                entry.recorder = None;
                entry.recorder_job = None;
                continue;
            }
            if entry.recorder.is_some() || entry.recorder_job.is_some() || entry.pace.is_some() {
                continue;
            }
            if let Some(f) = entry.follower.as_ref() {
                let s = f.session();
                entry.recorder = Some(Recorder::new(&s.path, &s.session_id, &archive));
            }
        }
    }

    /// Queue a frame for a client; a full queue drops the client.
    pub(super) fn send(&mut self, id: u64, frame: &ServerFrame) {
        let Ok(text) = serde_json::to_string(frame) else {
            return;
        };
        self.send_text(id, text);
    }

    /// A frame already serialized (the greeting makes its frames one at a time and keeps
    /// only their text, 9.7).
    fn send_text(&mut self, id: u64, text: String) {
        let full = match self.clients.get(&id) {
            Some(c) => matches!(
                c.tx.try_send(text),
                Err(TrySendError::Full(_) | TrySendError::Disconnected(_))
            ),
            None => false,
        };
        if full {
            self.drop_client(id);
        }
    }

    /// Every (client, sub name) subscribed to an entry.
    fn subscribers(&self, key: &str) -> Vec<(u64, String)> {
        let mut out = Vec::new();
        for (id, c) in &self.clients {
            for (sub, k) in &c.subs {
                if k == key {
                    out.push((*id, sub.clone()));
                }
            }
        }
        out
    }

    /// Send a frame built for each subscriber of an entry (frames carry the sub name).
    fn broadcast(&mut self, key: &str, skip: Option<u64>, make: impl Fn(&str) -> ServerFrame) {
        for (id, sub) in self.subscribers(key) {
            if Some(id) != skip {
                let frame = make(&sub);
                self.send(id, &frame);
            }
        }
    }

    fn drop_client(&mut self, id: u64) {
        let Some(client) = self.clients.remove(&id) else {
            return;
        };
        tracing::debug!(
            client = id,
            "client gone (closed, silent, or too far behind)"
        );
        for key in client.subs.values() {
            self.release(key);
        }
    }

    /// A subscription to an entry ended.
    fn release(&mut self, key: &str) {
        let left = self.subscribers(key).len();
        if let (0, Some(entry)) = (left, self.entries.get_mut(key)) {
            entry.empty_since = Some(Instant::now());
        }
    }

    /// Post a test message to a webhook address (owner's note 31) on a thread of its own,
    /// so the hub never waits for the network, and answer that client with how it went.
    fn webhook_test(&mut self, id: u64, url: String) {
        let Some(tx) = self.clients.get(&id).map(|c| c.tx.clone()) else {
            return;
        };
        let shell = self.cfg.shell.clone();
        std::thread::spawn(move || {
            let frame = match shell.webhook_test(url.trim()) {
                Ok(status) => ServerFrame::WebhookTest {
                    ok: (200..300).contains(&status),
                    message: format!("sent ({status})"),
                },
                Err(message) => ServerFrame::WebhookTest { ok: false, message },
            };
            if let Ok(text) = serde_json::to_string(&frame) {
                // a closed window or a full queue loses the answer, nothing else
                let _ = tx.try_send(text);
            }
        });
    }

    fn handle(&mut self, id: u64, frame: ClientFrame) {
        match frame {
            ClientFrame::Ping => self.send(id, &ServerFrame::Pong),
            ClientFrame::WebhookTest { url } => self.webhook_test(id, url),
            ClientFrame::Log { what, data } => {
                tracing::debug!(target: "board", client = id, "{}", board_line(&what, &data));
            }
            ClientFrame::Subscribe {
                sub,
                project,
                session,
                any,
                history,
            } => self.subscribe(id, sub, project, session, any, history),
            ClientFrame::Unsubscribe { sub } => {
                let key = self.clients.get_mut(&id).and_then(|c| c.subs.remove(&sub));
                if let Some(key) = key {
                    self.release(&key);
                }
            }
            ClientFrame::Select {
                sub,
                turn,
                call,
                file,
                seq,
                src,
            } => {
                let Some(key) = self.key_for(id, &sub) else {
                    return;
                };
                let origin = format!("c{id}");
                // every entry on the same log: the app's `any`, a tab's project and a
                // pinned session id are one session (review PRO-10)
                let path = self
                    .follower_for(id, &sub)
                    .map(|f| f.session().path.clone());
                let keys: Vec<String> = match path {
                    Some(path) => self.entries_on(&path),
                    None => vec![key],
                };
                for key in keys {
                    self.broadcast(&key, Some(id), |s| ServerFrame::Select {
                        sub: s.to_string(),
                        turn,
                        call: call.clone(),
                        file: file.clone(),
                        seq,
                        src: src.clone(),
                        origin: origin.clone(),
                    });
                }
            }
            ClientFrame::Replay {
                sub,
                session,
                speed,
                paused,
                req,
            } => self.replay(id, sub, &session, (speed, paused), req.as_deref()),
            // answered in `Hub::receive`, off the lock (changes.md B18)
            ClientFrame::FileChange { .. } => {}
            ClientFrame::TaskOutput { sub, task_id } => {
                // only a task of this session, from the path its log line named
                let Some(f) = self.follower_for(id, &sub) else {
                    return;
                };
                let Some(task) = f
                    .state()
                    .background
                    .all()
                    .iter()
                    .find(|t| t.task_id == task_id)
                else {
                    return;
                };
                // only a task output file, as the recorder copies only those: a log
                // line can name any path (review STO-D1; issue 24)
                let named = task
                    .output_path
                    .as_ref()
                    .map(PathBuf::from)
                    .filter(|p| p.extension().is_some_and(|x| x == "output"));
                let archived = named.as_ref().and_then(|p| p.file_name()).map(|name| {
                    crate::store::archive_dir(&self.cfg.dirs.app)
                        .join(&f.session().session_id)
                        .join("tasks")
                        .join(name)
                });
                let (lines, note) = crate::taskout::output(named.as_deref(), archived);
                let frame = ServerFrame::TaskOutput {
                    sub,
                    task_id,
                    lines,
                    note,
                };
                self.send(id, &frame);
            }
            ClientFrame::ReplayPause { sub, paused } => {
                let Some(key) = self.key_for(id, &sub) else {
                    return;
                };
                if let Some(f) = self.entries.get_mut(&key).and_then(|e| e.follower.as_mut()) {
                    f.set_paused(paused);
                }
                self.send_replay_state(&key);
            }
            ClientFrame::ReplaySpeed { sub, speed } => {
                let speed = speed.max(0.0);
                self.replay_control(id, &sub, |entry| {
                    entry.pace = Some(speed);
                    if let Some(f) = entry.follower.as_mut() {
                        f.set_speed(speed);
                    }
                });
            }
            ClientFrame::ReplaySeek { sub, to } => {
                let to = match to {
                    ReplayTo::Turn { turn } => SeekTo::Turn(turn),
                    ReplayTo::Place(ReplayPlace::End) => SeekTo::End,
                };
                self.replay_control(id, &sub, |entry| {
                    if let Some(f) = entry.follower.as_mut() {
                        f.seek(to);
                    }
                });
            }
            ClientFrame::ReplayStep { sub } => {
                self.replay_control(id, &sub, |entry| {
                    if let Some(f) = entry.follower.as_mut() {
                        f.seek(SeekTo::Turn(f.replay_turn() + 1));
                    }
                });
            }
            ClientFrame::History { sub, turn } => self.history(id, &sub, turn),
            ClientFrame::StateGet { sub, slice } => self.state_get(id, &sub, &slice),
            // answered in `Hub::receive`, off the lock
            ClientFrame::ProjectFiles { .. } => {}
            ClientFrame::FileRead { sub, path } => {
                let Some(root) = self.project_root(id, &sub) else {
                    return;
                };
                let home = crate::paths::home_dir();
                let dirs = &self.cfg.dirs;
                let never =
                    crate::project::never_previewed(&dirs.claude, &dirs.app, home.as_deref());
                let p = crate::project::preview(&root, Path::new(&path), &never, home.as_deref());
                let frame = ServerFrame::File {
                    sub,
                    path,
                    content: p.content,
                    note: p.note,
                };
                self.send(id, &frame);
            }
            ClientFrame::SystemOn { .. } | ClientFrame::SystemOff { .. } => {
                let on = matches!(frame, ClientFrame::SystemOn { .. });
                if let Some(c) = self.clients.get_mut(&id) {
                    c.system = on;
                }
            }
            ClientFrame::Panes => {
                let mut panes = crate::panes::list(&self.cfg.dirs.app);
                if let Some(dev) = self
                    .dev_pane
                    .as_deref()
                    .and_then(|f| crate::panes::dev(f).ok())
                {
                    panes.retain(|p| p.manifest.id != dev.manifest.id);
                    panes.push(dev);
                }
                let frame = ServerFrame::Panes {
                    panes: value(&panes),
                };
                self.send(id, &frame);
            }
            ClientFrame::Query {
                pane,
                req,
                sql,
                params,
                limit,
            } => {
                let frame = self.pane_query(pane, req, &sql, &params, limit);
                self.send(id, &frame);
            }
            // `hello` is the socket's own (checked before the hub sees the client), and
            // unknown types are ignored, with or without a database (review PRO-16)
            ClientFrame::Hello { .. } | ClientFrame::Unknown => {}
            other => self.request(id, other),
        }
    }

    /// The entries following the log at `path`, live or replayed.
    fn entries_on(&self, path: &Path) -> Vec<String> {
        self.entries
            .iter()
            .filter(|(_, e)| {
                e.follower
                    .as_ref()
                    .is_some_and(|f| f.session().path == path)
            })
            .map(|(k, _)| k.clone())
            .collect()
    }

    pub(super) fn key_for(&self, id: u64, sub: &str) -> Option<String> {
        self.clients.get(&id)?.subs.get(sub).cloned()
    }

    /// The follower of a client's subscription.
    pub(super) fn follower_for(&self, id: u64, sub: &str) -> Option<&Follower> {
        let key = self.key_for(id, sub)?;
        self.entries.get(&key)?.follower.as_ref()
    }

    fn subscribe(
        &mut self,
        id: u64,
        sub: String,
        project: Option<String>,
        session: Option<String>,
        any: Option<bool>,
        history: HistorySpec,
    ) {
        let target = self.target(project, session, any);
        let key = key_of(&target);
        if !self.entries.contains_key(&key) {
            let entry = self.new_entry(target);
            self.entries.insert(key.clone(), entry);
        }
        let Some(client) = self.clients.get_mut(&id) else {
            // gone while its session was read off the lock: the entry made for it must not
            // stay open with no subscriber (changes.md A6, 2026-12-11)
            self.release(&key);
            return;
        };
        if let Some(old) = client.subs.insert(sub.clone(), key.clone())
            && old != key
        {
            self.release(&old);
        }
        let entry = self.entries.get_mut(&key).expect("just inserted");
        entry.empty_since = None;
        if entry.follower.is_none() {
            self.locate(&key, Instant::now());
        }
        self.greet(id, &sub, &key, &history, false);
    }

    /// Point a client's subscription at an archived session played back at `speed`
    /// (0 = at once), `paused` at its first turn when asked so. Its own entry: another
    /// client's replay keeps its own pace.
    fn replay(
        &mut self,
        id: u64,
        sub: String,
        session: &str,
        (speed, paused): (f64, bool),
        req: Option<&str>,
    ) {
        let path = crate::store::archive_dir(&self.cfg.dirs.app).join(format!("{session}.jsonl"));
        if !safe_id(session) || !path.is_file() {
            let e =
                error("no_archive", "no archived session with that id", Some(&sub)).with_req(req);
            self.send(id, &e);
            return;
        }
        let key = replay_key(id, &sub, session);
        // `prepare` made it fresh and read it (off the lock); this is the fallback
        if !self.entries.contains_key(&key) {
            let entry = self.replay_entry(&path, speed, paused);
            self.entries.insert(key.clone(), entry);
        }
        let Some(client) = self.clients.get_mut(&id) else {
            // gone while its session was read off the lock: the entry made for it must not
            // stay open with no subscriber (changes.md A6, 2026-12-11)
            self.release(&key);
            return;
        };
        let old = client.subs.insert(sub.clone(), key.clone());
        // the replay the subscription is on, asked for again: it starts over, and the
        // board starts afresh as for a switch (its selection is of a turn yet to come)
        let again = old.as_deref() == Some(key.as_str());
        if let Some(old) = old
            && old != key
        {
            self.release(&old);
        }
        if self.entries.get(&key).is_some_and(|e| e.follower.is_none()) {
            self.locate(&key, Instant::now());
        }
        self.greet(id, &sub, &key, &HistorySpec::default(), again);
        self.send_replay_state(&key);
    }

    fn replay_entry(&self, path: &Path, speed: f64, paused: bool) -> Entry {
        let mut entry = self.new_entry(Target::Explicit(path.to_string_lossy().into_owned()));
        entry.pace = Some(speed.max(0.0));
        entry.start_paused = paused;
        entry.turns_total = archived_turns(path);
        entry
    }

    /// What a subscription names: a session, any, a project, or the hub's project.
    fn target(
        &self,
        project: Option<String>,
        session: Option<String>,
        any: Option<bool>,
    ) -> Target {
        match (session, any, project) {
            (Some(s), _, _) => Target::Explicit(s),
            (None, Some(true), _) => Target::Any,
            (None, _, Some(p)) => Target::Project(PathBuf::from(p)),
            (None, _, None) => Target::Project(self.cfg.project.clone()),
        }
    }

    /// Before a `subscribe` or `replay` is handled: the entry it needs, and, when that
    /// entry has no follower yet, the session to read for it, off the lock.
    fn prepare(&mut self, id: u64, frame: &ClientFrame) -> Option<Build> {
        let key = match frame {
            ClientFrame::Subscribe {
                project,
                session,
                any,
                ..
            } => {
                let target = self.target(project.clone(), session.clone(), *any);
                let key = key_of(&target);
                if !self.entries.contains_key(&key) {
                    let entry = self.new_entry(target);
                    self.entries.insert(key.clone(), entry);
                }
                key
            }
            ClientFrame::Replay {
                sub,
                session,
                speed,
                paused,
                ..
            } => {
                let path =
                    crate::store::archive_dir(&self.cfg.dirs.app).join(format!("{session}.jsonl"));
                if !safe_id(session) || !path.is_file() {
                    return None; // `replay` answers with the error
                }
                // a replay starts over each time it is asked for
                let key = replay_key(id, sub, session);
                let entry = self.replay_entry(&path, *speed, *paused);
                self.entries.insert(key.clone(), entry);
                key
            }
            _ => return None,
        };
        let entry = self.entries.get(&key)?;
        if entry.follower.is_some() || entry.building {
            return None;
        }
        let build = self.find(&key, Instant::now())?;
        // an entry nobody subscribed to, taken up again: it is in use from here on, not
        // only once `subscribe` runs after the read. The idle close removed it during a
        // read longer than its wait, and the log was read a second time under the lock
        // (issue 39). A client gone meanwhile releases it again in `subscribe`
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.empty_since = None;
        }
        Some(build)
    }

    /// The project folder of a client's subscription (the session's working folder).
    fn project_root(&self, id: u64, sub: &str) -> Option<PathBuf> {
        let f = self.follower_for(id, sub)?;
        f.adapter().meta().cwd.as_ref().map(PathBuf::from)
    }

    fn new_entry(&self, target: Target) -> Entry {
        let project = match &target {
            Target::Project(p) => Some(p.to_string_lossy().into_owned()),
            _ => None,
        };
        Entry {
            locator: Locator::new(self.cfg.dirs.clone(), target),
            follower: None,
            recorder: None,
            _watcher: None,
            last_status: None,
            status_sent: None,
            next_locate: None,
            empty_since: None,
            skipped_sent: 0,
            owner: false,
            left_said: false,
            project,
            git_due: true,
            git_at: None,
            git_job: None,
            building: false,
            recorder_job: None,
            pace: None,
            start_paused: false,
            replay_sent: None,
            turns_total: None,
            asked: None,
        }
    }

    /// Look for the entry's session and, when it changed, read the new one to its end and
    /// follow it, all under the lock. True on a switch. Only a fallback: subscriptions and
    /// ticks read a new session off the lock (`prepare`, `spawn_build`).
    fn locate(&mut self, key: &str, now: Instant) -> bool {
        let Some(build) = self.find(key, now) else {
            return false;
        };
        let had = self.entries.get(key).is_some_and(|e| e.follower.is_some());
        let built = build.run(self.wake_tx.clone());
        self.install(built) && had
    }

    /// Ask the entry's locator for its session: what to build when it is a new one. The
    /// entry counts as building until [`Inner::install`].
    fn find(&mut self, key: &str, now: Instant) -> Option<Build> {
        let (dirs, record) = (self.cfg.dirs.clone(), self.records_here());
        let config = watch_config(self.db.as_ref());
        let entry = self.entries.get_mut(key)?;
        entry.next_locate = Some(now + LOCATE_EVERY);
        if entry.building {
            return None;
        }
        let session = entry.locator.poll()?;
        if entry
            .follower
            .as_ref()
            .is_some_and(|f| f.session().path == session.path)
        {
            return None;
        }
        entry.building = true;
        Some(Build {
            key: key.to_string(),
            session,
            dirs,
            pace: entry.pace,
            start_paused: entry.start_paused,
            record: record && entry.pace.is_none(),
            config,
        })
    }

    /// A tick found a new session: read it on a worker, installed on a later tick.
    fn spawn_build(&mut self, build: Build) {
        let (tx, wake) = (self.built_tx.clone(), self.wake_tx.clone());
        let key = build.key.clone();
        let spawned = std::thread::Builder::new()
            .name("ccboard-follow".into())
            .spawn(move || {
                let _ = tx.send(build.run(wake.clone()));
                let _ = wake.send(());
            });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "cannot start a worker to read a session");
            // nothing will be installed: the entry is no longer building, so the next
            // look for its session tries again (it stayed "building" for ever; issue 38)
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.building = false;
            }
        }
    }

    /// Follow what a worker read. False when the entry is gone or already follows it.
    fn install(&mut self, built: Built) -> bool {
        let record = self.records_here();
        let Some(entry) = self.entries.get_mut(&built.key) else {
            return false;
        };
        entry.building = false;
        let path = &built.follower.session().path;
        if entry
            .follower
            .as_ref()
            .is_some_and(|f| f.session().path == *path)
        {
            return false;
        }
        tracing::info!(
            session = %built.follower.session().session_id,
            switched = entry.follower.is_some(),
            "following a session"
        );
        entry._watcher = built.watcher;
        // the settings' changes to the watchers (owner's note 7), as they are now: they may
        // have changed while the worker read
        let mut follower = built.follower;
        follower
            .watchers_mut()
            .configure(&watch_config(self.db.as_ref()));
        // recording may have been turned off while the worker read
        entry.recorder = built.recorder.filter(|_| record);
        // or turned on, or the folder come to own, since the worker started: it brought
        // no recorder then, and nothing else makes one for a session already followed
        if record && entry.recorder.is_none() && entry.pace.is_none() {
            let s = follower.session();
            let archive = crate::store::archive_dir(&self.cfg.dirs.app);
            entry.recorder = Some(Recorder::new(&s.path, &s.session_id, &archive));
        }
        entry.recorder_job = None;
        entry.follower = Some(follower);
        entry.git_job = None;
        entry.last_status = None;
        entry.skipped_sent = 0;
        entry.owner = false;
        entry.left_said = false;
        true
    }

    /// Everything a new subscription needs, in order: the session, its history in
    /// chunks, every slice, the status.
    fn greet(&mut self, id: u64, sub: &str, key: &str, history: &HistorySpec, switched: bool) {
        let left = self.cfg.record && !self.folder_owner;
        let Some(entry) = self.entries.get(key) else {
            return;
        };
        let Some(f) = entry.follower.as_ref() else {
            let frame = ServerFrame::NoSession {
                sub: sub.into(),
                project: entry.project.clone(),
                recent: recent_projects(&self.cfg.dirs.claude, 3),
            };
            self.send(id, &frame);
            return;
        };
        // each frame is serialized as it is made, so the page's events live only until
        // their chunk's text exists (9.7: the whole page and every frame were held at once)
        let mut texts: Vec<String> = Vec::new();
        let mut push = |frame: ServerFrame| {
            if let Ok(text) = serde_json::to_string(&frame) {
                texts.push(text);
            }
        };
        greeting(f, sub, history, switched, &mut push);
        for frame in extras(entry, sub, left) {
            push(frame);
        }
        if let Some(status) = entry.last_status.clone() {
            push(with_sub(status, sub));
        }
        for text in texts {
            self.send_text(id, text);
        }
    }

    /// A history request for a turn no longer in memory: where to read it again (`Hub::
    /// receive` runs it off the lock). None when it is kept, or was never seen.
    fn history_plan(&self, id: u64, sub: &str, turn: u32) -> Option<RereadPlan> {
        let f = self.follower_for(id, sub)?;
        if f.events_of_turn(turn, None).is_some() {
            return None;
        }
        f.reread_plan(turn)
    }

    fn history(&mut self, id: u64, sub: &str, turn: u32) {
        let Some(f) = self.follower_for(id, sub) else {
            return;
        };
        // a turn to read again is answered in `Hub::receive`, off the lock; here what is
        // kept, or nothing for a turn never seen
        let events = f.events_of_turn(turn, None).unwrap_or_default();
        self.send_history(id, sub, turn, &events);
    }

    /// A history answer, in chunks (the board gathers them until one says no more).
    fn send_history(&mut self, id: u64, sub: &str, turn: u32, events: &[Event]) {
        let parts = chunks(events);
        let n = parts.len();
        // the board gathers the chunks until one says no more follow
        let frames: Vec<ServerFrame> = parts
            .into_iter()
            .enumerate()
            .map(|(i, events)| ServerFrame::Events {
                sub: sub.into(),
                events,
                replay: false,
                history: true,
                more: i + 1 < n,
                turn: Some(turn),
            })
            .collect();
        for frame in &frames {
            self.send(id, frame);
        }
    }

    fn state_get(&mut self, id: u64, sub: &str, slice: &str) {
        let Some(f) = self.follower_for(id, sub) else {
            return;
        };
        let snapshot = f.state().snapshot(slice);
        let frame = match snapshot {
            Some(snapshot) => ServerFrame::State {
                sub: sub.into(),
                slice: slice.into(),
                snapshot: Some(snapshot),
                delta: None,
                deltas: None,
            },
            None => error("no_slice", &format!("no slice named {slice:?}"), Some(sub)),
        };
        self.send(id, &frame);
    }

    /// A tick ended: well, or with a panic's payload. The panic is logged once for each
    /// run of failed ticks, with its message, not once a second.
    fn ticked(&mut self, panic: Option<Box<dyn std::any::Any + Send>>) {
        let Some(panic) = panic else {
            if self.tick_failures > 0 {
                tracing::warn!(failed = self.tick_failures, "the hub's tick runs again");
            }
            self.tick_failures = 0;
            return;
        };
        self.tick_failures = self.tick_failures.saturating_add(1);
        if self.tick_failures == 1 {
            let message = panic
                .downcast_ref::<&str>()
                .map(|m| (*m).to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "no message".to_string());
            tracing::error!(%message, "the hub's tick panicked; the next one runs");
        }
        if self.tick_failures < TICK_FAILURES_MAX {
            return;
        }
        // what the clients show is stale and a pong would say it is not: the reason goes
        // first, the socket then closes, as for a silent client, and the board says
        // "disconnected"
        let ids: Vec<u64> = self.clients.keys().copied().collect();
        if !ids.is_empty() {
            tracing::error!(
                failed = self.tick_failures,
                clients = ids.len(),
                "the hub's ticks keep panicking: its clients are dropped"
            );
        }
        let why = error(
            "tick_failing",
            "the server cannot follow its sessions (see the debug log); it lets clients in again when it can",
            None,
        );
        for id in ids {
            self.send(id, &why);
            self.drop_client(id);
        }
    }

    /// A guest tries for the data folder, as often as a recorder tries for its session:
    /// the owner may have quit. When it gets it, it is the owner from here on: it
    /// records what it follows (with Recording on), and its first sweep is as far away
    /// as a hub's that just started. A hub that never records never tries.
    fn try_own(&mut self, now: Instant) {
        use crate::store::owner::{Take, take};
        if self.folder_owner || self.cfg.forced_off || self.next_own.is_some_and(|t| now < t) {
            return;
        }
        self.next_own = Some(now + crate::store::archive::RETRY_LOCK);
        let Take::Held(lock) = take(&self.cfg.dirs.app) else {
            return;
        };
        tracing::info!("the ccboard that owned this data folder is gone: this one owns it now");
        (self.folder_owner, self._folder_lock) = (true, Some(lock));
        self.set_record(self.cfg.record);
        self.next_clean = None;
    }

    fn tick(&mut self, now: Instant) {
        self.try_own(now);
        // turns read again on workers since the last tick (review PRO-6)
        while let Ok((id, sub, session, turn, events)) = self.history_rx.try_recv() {
            // the answer names only the subscription and the turn: one read for a
            // session the subscription has left would be taken for the same turn of the
            // session it shows now (issue 38). It is dropped; the board's request for
            // the old session ends by itself
            let same = self
                .follower_for(id, &sub)
                .is_some_and(|f| f.session().session_id == session);
            if same {
                self.send_history(id, &sub, turn, &events);
            }
        }
        // panes' queries answered on workers since the last tick (issue 39); a client
        // that went away meanwhile gets nothing
        while let Ok((id, answer)) = self.query_rx.try_recv() {
            self.send(id, &answer);
        }
        let silent: Vec<u64> = self
            .clients
            .iter()
            .filter(|(_, c)| now.duration_since(c.last_seen) > SILENCE_MAX)
            .map(|(id, _)| *id)
            .collect();
        for id in silent {
            // the reason goes first; the socket then closes as for any dropped client
            // (review PRO-15)
            let why = error(
                "silent",
                "nothing heard from this client for a minute",
                None,
            );
            self.send(id, &why);
            self.drop_client(id);
        }
        let idle: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, e)| {
                e.empty_since
                    .is_some_and(|t| now.duration_since(t) > IDLE_CLOSE)
            })
            .map(|(k, _)| k.clone())
            .collect();
        for key in idle {
            let Some(gone) = self.entries.remove(&key) else {
                continue;
            };
            // the session's notifier goes with its last entry, unless it holds notices for
            // the quiet hours' summary (changes.md B12, 2026-12-11: they were kept for ever)
            let Some(session) = gone
                .follower
                .as_ref()
                .map(|f| f.session().session_id.clone())
            else {
                continue;
            };
            let followed = self.entries.values().any(|e| {
                e.follower
                    .as_ref()
                    .is_some_and(|f| f.session().session_id == session)
            });
            // nor while the session still runs: what it has posted must be remembered,
            // or coming back to an open prompt posts it again (issue 27); it goes when
            // the session leaves the running list (`live_sessions`)
            let runs = self.live.iter().any(|s| s.id == session);
            if followed {
                continue;
            }
            if !runs && self.notifiers.get(&session).is_some_and(|n| !n.holding()) {
                self.notifiers.remove(&session);
            } else if let Some(n) = self.notifiers.get_mut(&session) {
                n.unfollowed();
            }
        }
        let built: Vec<Built> = self.built_rx.try_iter().collect();
        for b in built {
            let key = b.key.clone();
            if self.install(b) {
                self.switched(&key);
            }
        }
        let keys: Vec<String> = self.entries.keys().cloned().collect();
        // a panic in one follower's turn ends that turn only: the followers after it and
        // the rest of the tick still run, and the tick then ends as failed with the first
        // panic (the second review of 2026-12-23, 12)
        let mut panicked = None;
        for key in keys {
            let turn = std::panic::AssertUnwindSafe(|| self.tick_entry(&key, now));
            if let Err(panic) = std::panic::catch_unwind(turn) {
                panicked.get_or_insert(panic);
            }
        }
        self.release_held(now);
        self.system_sample(now);
        self.live_sessions(now);
        self.heartbeat(now);
        self.check_budget(now);
        match self.next_clean {
            None => self.next_clean = Some(now + CLEAN_FIRST),
            Some(t) if now >= t => {
                self.next_clean = Some(now + CLEAN_EVERY);
                self.clean(now_secs());
            }
            Some(_) => {}
        }
        if let Some(panic) = panicked {
            std::panic::resume_unwind(panic);
        }
    }

    /// The debug log's heartbeat, once a minute and only while the log is on (owner's note
    /// 20): the hub's side of what the board shows, so an empty board can be told from a
    /// hub with nothing to give or one still reading a long log. It only reads.
    fn heartbeat(&mut self, now: Instant) {
        if !tracing::enabled!(tracing::Level::DEBUG) || self.next_heartbeat.is_some_and(|t| now < t)
        {
            return;
        }
        self.next_heartbeat = Some(now + HEARTBEAT_EVERY);
        let beat = self.beat();
        tracing::debug!(
            clients = beat.clients,
            followers = beat.followers,
            rss_mb = beat.rss_mb,
            sessions = %beat
                .sessions
                .iter()
                .map(|s| format!("{}:log_mb={:.1}:behind_kb={}:events={}", s.id, s.log_mb, s.behind_kb, s.events))
                .collect::<Vec<_>>()
                .join(","),
            "heartbeat"
        );
    }

    /// The heartbeat's facts, read now.
    fn beat(&self) -> Beat {
        let sessions = self
            .entries
            .values()
            .filter_map(|e| {
                let f = e.follower.as_ref()?;
                let size = std::fs::metadata(&f.session().path).map_or(0, |m| m.len());
                Some(BeatSession {
                    id: f.session().session_id.clone(),
                    log_mb: size as f64 / 1e6,
                    behind_kb: size.saturating_sub(f.read_bytes()) / 1000,
                    events: f.history().count(),
                })
            })
            .collect::<Vec<_>>();
        Beat {
            clients: self.clients.len(),
            followers: sessions.len(),
            rss_mb: own_rss_mb(),
            sessions,
        }
    }

    /// Every Claude Code session running, once a second: sent to every client when the
    /// list changed (3.2). Never sent while there was none and still is none.
    fn live_sessions(&mut self, now: Instant) {
        if self.next_live.is_some_and(|t| now < t) {
            return;
        }
        self.next_live = Some(now + LOCATE_EVERY);
        let mut live = crate::follow::live_sessions(&self.cfg.dirs);
        for s in &mut live {
            self.fill_followed(s);
        }
        if live == self.live {
            return;
        }
        self.live = live;
        // the notifiers kept for running sessions nobody follows (issue 27) go with them
        let followed: std::collections::BTreeSet<String> = self
            .entries
            .values()
            .filter_map(|e| e.follower.as_ref())
            .map(|f| f.session().session_id.clone())
            .collect();
        let live = &self.live;
        self.notifiers.retain(|id, n| {
            n.holding() || followed.contains(id) || live.iter().any(|s| &s.id == id)
        });
        // the hub's side of the board's following decisions (note 20): ids and states
        tracing::debug!(
            sessions = %self.live.iter().map(|s| format!("{}:{:?}", s.id, s.state)).collect::<Vec<_>>().join(","),
            "running sessions changed"
        );
        let frame = ServerFrame::Live {
            sessions: self.live.clone(),
        };
        let ids: Vec<u64> = self.clients.keys().copied().collect();
        for id in ids {
            self.send(id, &frame);
        }
    }

    /// The turn, cost and title of a running session this hub follows live, not replayed
    /// (Home's cards, note 35), and its state where only the log says it; a session
    /// nobody follows keeps none of them.
    fn fill_followed(&self, s: &mut crate::follow::LiveSession) {
        let Some(f) = self
            .entries
            .values()
            .filter(|e| e.pace.is_none())
            .filter_map(|e| e.follower.as_ref())
            .find(|f| f.session().session_id == s.id)
        else {
            return;
        };
        let meta = f.adapter().meta();
        s.turns = Some(meta.turns);
        // a cost only once Claude Code saved one: before the first `cost-state` line the
        // total is unknown, and 0 would read as "$0.00" on Home's card (issue 4)
        let cost = &f.state().cost;
        s.cost_usd = cost.saved.as_ref().map(|_| cost.total_usd);
        s.title = meta.title.clone();
        // a status word this build does not know: the follower read the state from its
        // log, and the row says the same (issue 26: it said "your turn" beside a tab
        // that said "working"). A session nobody follows has no log read to go by.
        if let Some(live) = f.live().filter(|l| l.inferred && l.pid == s.pid) {
            s.state = live.state;
            s.since = live.since;
        }
    }

    /// Remove archived sessions past the retention settings. Only the data folder's
    /// owner, and only while recording (with
    /// recording off the archive is left as the user left it); `clean_archive` never
    /// takes a session a recorder holds or one updated in the last 24 hours, and keeps
    /// notes and bookmarks. A session this hub follows or replays stays too.
    fn clean(&mut self, now: f64) -> usize {
        let Some(db) = self.db.as_ref().filter(|_| self.records_here()) else {
            return 0;
        };
        let settings = crate::store::settings::get_all(db).unwrap_or_default();
        // a missing setting is PLAN 12's default; 0 or less means no limit
        let limit = |key: &str, default: f64| {
            let v = settings.get(key).and_then(Value::as_f64).unwrap_or(default);
            (v > 0.0).then_some(v)
        };
        let (days, max_mb) = (
            limit("archive_days", ARCHIVE_DAYS),
            limit("archive_max_mb", ARCHIVE_MAX_MB),
        );
        let dir = crate::store::archive_dir(&self.cfg.dirs.app);
        // the folders the user keeps (owner's note 16)
        let keep = crate::store::settings::keep_projects(&settings);
        // never one this hub follows or replays: a replay has no recorder to hold its
        // session, and its log went under it (issue 39); the user's own delete refuses
        // the same ones
        let in_use = self.running_ids();
        let gone = crate::store::archive::clean_archive_except(
            &dir,
            Some(db),
            days,
            max_mb,
            &keep,
            &in_use,
            false,
            now,
        );
        if !gone.is_empty() {
            let bytes: u64 = gone.iter().map(|a| a.size).sum();
            tracing::info!(
                sessions = gone.len(),
                bytes,
                ?days,
                ?max_mb,
                "retention: archived sessions removed"
            );
        }
        gone.len()
    }

    fn tick_entry(&mut self, key: &str, now: Instant) {
        let due = self
            .entries
            .get(key)
            .is_some_and(|e| e.next_locate.is_none_or(|t| now >= t));
        // a new session is read on a worker; this one is followed until it is ready
        if due && let Some(build) = self.find(key, now) {
            self.spawn_build(build);
        }
        self.recorder_takeover(key);
        let first = self.first_on_session(key);
        let entry = self.entries.get_mut(key).expect("key from the map");
        let Some(f) = entry.follower.as_mut() else {
            return;
        };
        if self.panic_polls > 0 {
            self.panic_polls -= 1;
            panic!("a follower's poll, made to panic by a test");
        }
        let batch = f.poll();
        if self.panic_reads > 0 {
            self.panic_reads -= 1;
            panic!("a follower's turn after its read, made to panic by a test");
        }
        // the database stays in the hub while the recorder writes (another field than the
        // entries): it was taken out and put back, and a panic in between left the hub
        // without it, every store request answered `no_store`
        if let Some(r) = entry.recorder.as_mut().filter(|r| r.owner) {
            r.poll(self.db.as_ref());
        }
        if batch.reset {
            self.switched(key);
            return;
        }
        if batch
            .events
            .iter()
            .any(|e| matches!(e.body, EventBody::ToolResult(_)))
        {
            entry.git_due = true;
        }
        // one entry per session counts approvals and notifies (review PRO-10)
        let approved = Self::approved(entry, &batch.events).filter(|_| first);
        let cost = batch
            .deltas
            .iter()
            .any(|d| d.slice == "cost")
            .then_some(entry.follower.as_ref())
            .flatten()
            .map(|f| {
                let c = &f.state().cost;
                (
                    c.context_share,
                    c.turns_to_compact,
                    f.adapter().meta().turns,
                )
            });
        let mut notices = notifier(&mut self.notifiers, entry, first)
            .map_or_else(Vec::new, |n| n.events(&batch.events));
        // the context warning when the cost slice moved (phase 9.11)
        if let Some((share, left, turn)) = cost
            && let Some(n) = notifier(&mut self.notifiers, entry, first)
        {
            let threshold = compaction_share(self.db.as_ref());
            notices.extend(n.context(share, left, threshold, turn));
        }
        self.send_batch(key, batch.events, batch.replay, batch.deltas);
        self.notify(key, notices);
        // of two processes on one data folder, the one that records it counts it (issue 39)
        let approved = approved.filter(|_| self.records_here() && self.speaks_for(key));
        if let (Some((project, command)), Some(db)) = (approved, self.db.as_ref()) {
            let at = crate::paths::now_secs();
            if let Err(e) =
                crate::store::settings::record_approval(db, project.as_deref(), &command, at)
            {
                tracing::warn!(error = %e, "an approval was not recorded");
            }
        }
        self.send_replay_state(key);
        self.refresh_git(key, now);
        self.send_status(key, now);
        self.send_extras(key);
    }

    /// A recorder without the archive's lock tries for it on a worker: taking it re-reads
    /// and re-indexes the whole archive (review STO-6). Back on a later tick.
    fn recorder_takeover(&mut self, key: &str) {
        let (app, record) = (self.cfg.dirs.app.clone(), self.records_here());
        let wake = self.wake_tx.clone();
        let Some(entry) = self.entries.get_mut(key) else {
            return;
        };
        let Some(path) = entry.follower.as_ref().map(|f| f.session().path.clone()) else {
            return;
        };
        if let Some((for_path, job, _)) = &entry.recorder_job {
            match job.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => entry.recorder_job = None,
                Ok(r) => {
                    let current = *for_path == path;
                    entry.recorder_job = None;
                    if current && record && entry.recorder.is_none() {
                        entry.recorder = Some(r);
                    }
                }
            }
            return;
        }
        if !entry.recorder.as_ref().is_some_and(Recorder::may_take_over) {
            return;
        }
        let Some(mut r) = entry.recorder.take() else {
            return;
        };
        let (tx, rx) = sync_channel(1);
        entry.recorder_job = Some((path, rx, r.holds()));
        let spawned = std::thread::Builder::new()
            .name("ccboard-record".into())
            .spawn(move || {
                let conn = crate::store::db::open(&crate::store::db_path(&app)).ok();
                r.take_over(conn.as_ref());
                let _ = tx.send(r);
                let _ = wake.send(());
            });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "cannot start a worker to take the archive over");
        }
    }

    /// The sessions a hub entry follows (live or replayed) or the live list names: never
    /// deleted (owner's note 16).
    pub(super) fn running_ids(&self) -> std::collections::HashSet<String> {
        let followed = self
            .entries
            .values()
            .filter_map(|e| e.follower.as_ref())
            .map(|f| f.session().session_id.clone());
        followed
            .chain(self.live.iter().map(|s| s.id.clone()))
            .collect()
    }

    /// A replay control (owner's note 15) on a client's replay: `change` the entry, send its
    /// state again whatever changed, and wake the run loop to read what a seek gives out.
    fn replay_control(&mut self, id: u64, sub: &str, change: impl FnOnce(&mut Entry)) {
        let Some(key) = self.key_for(id, sub) else {
            return;
        };
        let Some(entry) = self.entries.get_mut(&key).filter(|e| e.pace.is_some()) else {
            return;
        };
        change(entry);
        entry.replay_sent = None;
        self.send_replay_state(&key);
        let _ = self.wake_tx.send(());
    }

    /// A replay's state to its subscribers, when it changed (never for a live entry).
    fn send_replay_state(&mut self, key: &str) {
        let Some(entry) = self.entries.get_mut(key) else {
            return;
        };
        let (Some(speed), Some(state)) = (
            entry.pace,
            entry.follower.as_ref().and_then(|f| f.replay_state()),
        ) else {
            return;
        };
        let (paused, done) = state;
        let turn = entry.follower.as_ref().map_or(0, |f| f.replay_turn());
        if entry.replay_sent == Some((paused, done, turn)) {
            return;
        }
        entry.replay_sent = Some((paused, done, turn));
        let turns_total = entry.turns_total;
        self.broadcast(key, None, |sub| ServerFrame::ReplayState {
            sub: sub.into(),
            speed,
            paused,
            done,
            turn,
            turns_total,
        });
    }

    /// Read git for the session's folder when something may have changed it, at most
    /// every [`GIT_EVERY`]; never while nothing happens (idle stays at 0 % CPU). Git runs
    /// on a worker (it can take seconds, or hang until its timeout): only applying what it
    /// read happens here, under the hub's lock (review PRO-6 = STA-2).
    fn refresh_git(&mut self, key: &str, now: Instant) {
        let wake = self.wake_tx.clone();
        let Some(entry) = self.entries.get_mut(key) else {
            return;
        };
        let Some(f) = entry.follower.as_mut() else {
            return;
        };
        if let Some((path, job)) = &entry.git_job {
            let read = match job.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
                // a read for a log the entry no longer follows is dropped
                Ok(read) => (*path == f.session().path).then_some(read),
            };
            entry.git_job = None;
            if let Some(read) = read {
                let deltas = f.state_mut().git.apply_read(read);
                self.send_batch(key, Vec::new(), false, deltas);
            }
            return;
        }
        let recent = entry.git_at.is_some_and(|t| now < t + GIT_EVERY);
        if !entry.git_due || recent || f.replaying() {
            return;
        }
        let Some(root) = f.adapter().meta().cwd.clone() else {
            return;
        };
        entry.git_due = false;
        entry.git_at = Some(now);
        let since = f.state().git.since.clone();
        let (tx, rx) = sync_channel(1);
        entry.git_job = Some((f.session().path.clone(), rx));
        let spawned = std::thread::Builder::new()
            .name("ccboard-git".into())
            .spawn(move || {
                let _ = tx.send(GitRead::read(Path::new(&root), since.as_deref()));
                let _ = wake.send(());
            });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "git: cannot start a worker");
        }
    }

    /// The entry's session changed (or its log was replaced): greet every subscriber again.
    fn switched(&mut self, key: &str) {
        let left = self.cfg.record && !self.folder_owner;
        let Some(entry) = self.entries.get(key) else {
            return;
        };
        let Some(f) = entry.follower.as_ref() else {
            return;
        };
        let subs = self.subscribers(key);
        let frames: Vec<(u64, Vec<String>)> = subs
            .iter()
            .map(|(id, sub)| {
                let mut texts: Vec<String> = Vec::new();
                let mut push = |frame: ServerFrame| {
                    if let Ok(text) = serde_json::to_string(&frame) {
                        texts.push(text);
                    }
                };
                greeting(f, sub, &HistorySpec::default(), true, &mut push);
                for frame in extras(entry, sub, left) {
                    push(frame);
                }
                (*id, texts)
            })
            .collect();
        // what they were told; `send_extras` sends only what changes after this
        if let Some(entry) = self.entries.get_mut(key) {
            entry.skipped_sent = entry
                .follower
                .as_ref()
                .map_or(0, |f| f.adapter().skipped().total());
            entry.owner = entry.recorder.as_ref().is_some_and(|r| r.owner);
        }
        for (id, texts) in frames {
            for text in texts {
                self.send_text(id, text);
            }
        }
    }

    fn send_batch(&mut self, key: &str, events: Vec<Event>, replay: bool, deltas: Vec<Delta>) {
        if !events.is_empty() {
            for chunk in chunks(&events) {
                self.broadcast(key, None, |sub| ServerFrame::Events {
                    sub: sub.into(),
                    events: chunk.clone(),
                    replay,
                    history: false,
                    more: false,
                    turn: None,
                });
            }
        }
        // a slice's changes of this tick in one frame, slices in the order they changed
        let mut slices: Vec<(&'static str, Vec<WireDelta>)> = Vec::new();
        for d in coalesce(deltas) {
            let op = WireDelta { op: d.op };
            match slices.iter_mut().find(|(s, _)| *s == d.slice) {
                Some((_, ops)) => ops.push(op),
                None => slices.push((d.slice, vec![op])),
            }
        }
        for (slice, mut ops) in slices {
            let (delta, deltas) = match ops.len() {
                1 => (ops.pop(), None),
                _ => (None, Some(ops)),
            };
            self.broadcast(key, None, |sub| ServerFrame::State {
                sub: sub.into(),
                slice: slice.to_string(),
                snapshot: None,
                delta: delta.clone(),
                deltas: deltas.clone(),
            });
        }
    }

    fn send_status(&mut self, key: &str, now: Instant) {
        let shell = self.cfg.shell.clone();
        let tray = self.tray_owner();
        // the idle reminder's setting, read on the 5 s heartbeat only (phase 9.2a)
        let heartbeat = self.entries.get(key).is_some_and(|e| {
            e.status_sent
                .is_none_or(|t| now.duration_since(t) >= STATUS_EVERY)
        });
        let idle_minutes = if heartbeat {
            self.setting_u64(super::notify::IDLE_MINUTES)
        } else {
            0
        };
        let first = self.first_on_session(key);
        let Some(entry) = self.entries.get_mut(key) else {
            return;
        };
        let Some(f) = entry.follower.as_ref() else {
            return;
        };
        let live = f.live().cloned().unwrap_or_default();
        let frame = ServerFrame::Status {
            sub: String::new(),
            state: live.state,
            detail: live.detail.clone(),
            since: live.since,
            doing: f.doing(),
        };
        let call = f.waiting_on();
        let turn = f.adapter().meta().turns;
        let changed = entry.last_status.as_ref() != Some(&frame);
        let due = entry
            .status_sent
            .is_none_or(|t| now.duration_since(t) >= STATUS_EVERY);
        if !changed && !due {
            return;
        }
        let mut notices = Vec::new();
        // the tray shows the newest live session, never a replay (review B.11), on each
        // status frame so its elapsed time moves (phase 9.2c)
        if tray.as_deref() == Some(key) {
            shell.set_tray(&tray_info(f, &live));
        }
        // a permission prompt for a call: if its result comes and was not denied, the user
        // approved it by hand (phase 9.3b)
        if live.state == crate::follow::LiveState::NeedsApproval && call.is_some() {
            entry.asked = call.clone();
        }
        // also unchanged: a new prompt's call id is not in the frame (review PRO-13)
        if let Some(n) = notifier(&mut self.notifiers, entry, first) {
            notices.extend(n.status(live.state, call.as_deref(), live.since, turn));
        }
        if idle_minutes > 0 {
            let now_ms = (crate::paths::now_secs() * 1000.0) as i64;
            if let Some(n) = notifier(&mut self.notifiers, entry, first) {
                notices.extend(n.idle(live.state, live.since, now_ms, idle_minutes, turn));
            }
        }
        entry.last_status = Some(frame.clone());
        entry.status_sent = Some(now);
        self.broadcast(key, None, |sub| with_sub(frame.clone(), sub));
        self.notify(key, notices);
    }

    /// A whole-number setting, 0 when unset or not a number.
    fn setting_u64(&self, key: &str) -> u64 {
        self.db
            .as_ref()
            .and_then(|c| crate::store::settings::get_all(c).ok())
            .and_then(|s| s.get(key).and_then(Value::as_f64))
            .map_or(0, |v| v.max(0.0) as u64)
    }

    /// A Bash command the user approved by hand: the prompt asked about it, and its
    /// result came without a denial. (project, command); never for a replay.
    fn approved(entry: &mut Entry, events: &[Event]) -> Option<(Option<String>, String)> {
        let id = entry.asked.clone()?;
        let result = events.iter().find_map(|e| match &e.body {
            EventBody::ToolResult(r) if r.tool_use_id == id => Some(r),
            _ => None,
        })?;
        entry.asked = None;
        let f = entry.follower.as_ref()?;
        if entry.pace.is_some()
            || f.replaying()
            || result.error_kind == crate::model::ErrorKind::Denied
        {
            return None;
        }
        let command = f.state().calls.get(&id)?.command.clone()?;
        Some((f.adapter().meta().cwd.clone(), command))
    }

    /// The live entry whose log changed last: the only one that moves the tray, so two
    /// boards on two sessions do not fight over it (review.md B.11). Replays never do.
    fn tray_owner(&self) -> Option<String> {
        self.entries
            .iter()
            .filter(|(_, e)| e.pace.is_none())
            .filter_map(|(k, e)| {
                Some((k, crate::paths::mtime(&e.follower.as_ref()?.session().path)))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k.clone())
    }

    /// The entry is the first live one following its log: the one that notifies and
    /// counts approvals for that session (review PRO-10).
    fn first_on_session(&self, key: &str) -> bool {
        let Some(path) = self
            .entries
            .get(key)
            .and_then(|e| e.follower.as_ref())
            .map(|f| &f.session().path)
        else {
            return false;
        };
        self.entries
            .iter()
            .filter(|(_, e)| e.pace.is_none())
            .find(|(_, e)| {
                e.follower
                    .as_ref()
                    .is_some_and(|f| f.session().path == *path)
            })
            .is_some_and(|(k, _)| k == key)
    }

    /// Whether this process is the one that counts the session's hand approvals and
    /// posts its notices to the webhook (issue 39; sweep 4, finding 1). The desktop app
    /// and `ccboard serve` on one data folder each have a hub, and each did both. The
    /// one whose recorder holds the session's archive lock does; so does any process
    /// while nobody holds it (recording off everywhere, or no recorder got the lock),
    /// which is how it was. A process with Recording off beside one that records the
    /// session leaves it to that one. Asked only when there is something to count or
    /// post: the lock is tried (and let go at once) when no recorder here holds it.
    ///
    /// Ownership of the data folder comes first: a guest counts and posts nothing while
    /// an owner runs, and the rule above is the owner's (and that of a hub alone on the
    /// folder that never owns it: `ccboard serve --no-record`).
    fn speaks_for(&self, key: &str) -> bool {
        if self.owner_elsewhere() {
            return false;
        }
        let Some(f) = self.entries.get(key).and_then(|e| e.follower.as_ref()) else {
            return true;
        };
        let session = f.session();
        if self.records(Some(&session.path)) {
            return true;
        }
        let archive = crate::store::archive_dir(&self.cfg.dirs.app);
        !crate::store::archive::held(&archive, &session.session_id)
    }

    /// [`Inner::speaks_for`] for what is no session's (the budget alert): this process
    /// holds a session's archive lock, or nobody holds any.
    fn speaks_for_all(&self) -> bool {
        if self.owner_elsewhere() {
            return false;
        }
        if self.records(None) {
            return true;
        }
        !crate::store::archive::any_held(&crate::store::archive_dir(&self.cfg.dirs.app))
    }

    /// This hub records now: Recording is on and it owns the data folder.
    fn records_here(&self) -> bool {
        self.cfg.record && self.folder_owner
    }

    /// Another ccboard owns the data folder now: this hub does not, and one that does is
    /// alive (the lock is tried and let go at once, so asked only when something hangs
    /// on it).
    fn owner_elsewhere(&self) -> bool {
        !self.folder_owner && crate::store::owner::alive(&self.cfg.dirs.app)
    }

    /// The data folder, owned for as long as the value returned is kept: what only an
    /// owner does (deleting a session) is done under it. An owner has it already (None).
    /// A guest gets it only while no owner runs (`ccboard serve --no-record` alone on
    /// the folder, or the moment after the owner quit); `Err` while one does.
    pub(super) fn own_for_now(&self) -> Result<Option<crate::store::owner::OwnerLock>, ()> {
        use crate::store::owner::{Take, take};
        if self.folder_owner {
            return Ok(None);
        }
        match take(&self.cfg.dirs.app) {
            Take::Held(lock) => Ok(Some(lock)),
            Take::Taken => Err(()),
            // nothing says there is an owner: as before there were owners
            Take::Unknown(_) => Ok(None),
        }
    }

    /// A recorder of this hub holds the archive lock: of the session whose log is at
    /// `path`, or of any session. One out on a worker counts once the worker holds the
    /// lock (it then re-reads the archive, for seconds), and not while it only tries: the
    /// lock may be another process's, which is the one that speaks.
    fn records(&self, path: Option<&Path>) -> bool {
        self.entries.values().any(|e| {
            let job = e.recorder_job.as_ref();
            (e.recorder.as_ref().is_some_and(|r| r.owner)
                || job.is_some_and(|(_, _, holds)| holds.load(Ordering::Relaxed)))
                && path.is_none_or(|p| e.follower.as_ref().is_some_and(|f| f.session().path == p))
        })
    }

    /// System notifications through the shell, unless their setting is off (PLAN 12),
    /// held during quiet hours (phase 9.2d). Called with none on the status heartbeat, so
    /// what was held goes out once the quiet hours end.
    fn notify(&mut self, key: &str, notices: Vec<Notice>) {
        let Some(entry) = self.entries.get(key) else {
            return;
        };
        let Some(session) = entry
            .follower
            .as_ref()
            .map(|f| f.session().session_id.clone())
        else {
            return;
        };
        let holding = self.notifiers.get(&session).is_some_and(Notifier::holding);
        if notices.is_empty() && !holding {
            return;
        }
        let state = entry
            .follower
            .as_ref()
            .and_then(|f| f.live())
            .map(|l| serde_json::to_value(l.state).ok())
            .and_then(|v| v.and_then(|v| v.as_str().map(str::to_string)));
        // the title names the project folder when the log has said it (step 6.3)
        let project = entry
            .follower
            .as_ref()
            .map(project_name)
            .unwrap_or_default();
        let settings = self.all_settings();
        let sound = super::notify::sound(settings.get(super::notify::SOUND));
        let post = !notices.is_empty() && self.speaks_for(key);
        let (shown, quiet) = self.deliver(&settings, &session, state, notices, post);
        let minute = self.minute();
        let Some(n) = self.notifiers.get_mut(&session) else {
            return;
        };
        for n in n.quiet(shown, quiet, minute) {
            let n = n.named(&project);
            self.cfg
                .shell
                .notify(&n.title, &n.body, &session, n.turn, sound);
        }
    }

    /// What was held during quiet hours for sessions no entry follows any more (issue 27):
    /// `notify` asks only the notifier of the session an entry follows now, so one whose
    /// entry switched to a newer session, or was closed, was never asked again. On every
    /// tick; nothing is read while no such notifier holds anything, and while one does
    /// the settings are read once a minute of the ticks' own time (issue 39: every tick
    /// read them all, all night; the quiet hours are judged by the minute), so a changed
    /// setting reaches these notifiers up to a minute late. The summary goes out
    /// under the old session's id once the quiet hours end, and the notifier then goes
    /// unless its session still runs (as when its last entry closes).
    fn release_held(&mut self, now: Instant) {
        let orphans: Vec<String> = self
            .notifiers
            .iter()
            .filter(|(id, n)| {
                n.holding()
                    && !self.entries.values().any(|e| {
                        e.follower
                            .as_ref()
                            .is_some_and(|f| f.session().session_id == **id)
                    })
            })
            .map(|(id, _)| id.clone())
            .collect();
        if orphans.is_empty() {
            self.held_settings = None;
            return;
        }
        let fresh = |(read, _): &(Instant, _)| {
            now.checked_duration_since(*read)
                .is_some_and(|d| d < HELD_SETTINGS_EVERY)
        };
        if !self.held_settings.as_ref().is_some_and(fresh) {
            self.held_settings = Some((now, self.all_settings()));
        }
        let settings = self.held_settings.clone().map(|h| h.1).unwrap_or_default();
        // no notices: nothing for the webhook, which got each one when it happened
        let (_, quiet) = self.deliver(&settings, "", None, Vec::new(), false);
        let sound = super::notify::sound(settings.get(super::notify::SOUND));
        let minute = self.minute();
        for session in orphans {
            let Some(n) = self.notifiers.get_mut(&session) else {
                continue;
            };
            let shown = n.quiet(Vec::new(), quiet, minute);
            let done = !n.holding();
            for n in shown {
                self.cfg
                    .shell
                    .notify(&n.title, &n.body, &session, n.turn, sound);
            }
            if done && !self.live.iter().any(|s| s.id == session) {
                self.notifiers.remove(&session);
            }
        }
    }

    /// The local minute of the day the quiet hours are judged by: the machine's, unless a
    /// test set one (`Hub::set_minute_for_test`).
    fn minute(&self) -> u32 {
        self.minute.unwrap_or_else(local_minute)
    }

    /// Every setting, none without a database.
    fn all_settings(&self) -> BTreeMap<String, Value> {
        self.db
            .as_ref()
            .and_then(|c| crate::store::settings::get_all(c).ok())
            .unwrap_or_default()
    }

    /// Each notice to the webhook, which gets every event (step 6.2), when this process
    /// is the one that posts them (`post`: [`Inner::speaks_for`], issue 39); then the ones
    /// whose `notify.*` setting is on, and the quiet hours, for the system notifications.
    fn deliver(
        &self,
        settings: &BTreeMap<String, Value>,
        session: &str,
        state: Option<String>,
        notices: Vec<Notice>,
        post: bool,
    ) -> (Vec<Notice>, Option<super::notify::Quiet>) {
        let webhook = settings
            .get("webhook_url")
            .and_then(|v| v.as_str())
            .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
            .filter(|_| post);
        for n in &notices {
            if let Some(url) = webhook {
                self.cfg.shell.alert(&crate::shell::Alert {
                    event: n.kind.event(),
                    session: session.to_string(),
                    turn: n.turn,
                    state: match n.kind {
                        super::notify::Kind::Approval => "needs_approval".into(),
                        super::notify::Kind::Question => "needs_input".into(),
                        super::notify::Kind::Finished => "your_turn".into(),
                        // no session's: the day's or the week's spend
                        super::notify::Kind::Budget => "budget".into(),
                        super::notify::Kind::Finding
                        | super::notify::Kind::Compaction
                        | super::notify::Kind::Idle
                        | super::notify::Kind::Task
                        | super::notify::Kind::Away => {
                            state.clone().unwrap_or_else(|| "working".into())
                        }
                    },
                    kind: n.finding,
                    url: url.to_string(),
                });
            }
        }
        let shown: Vec<Notice> = notices
            .into_iter()
            .filter(|n| settings.get(n.setting()) != Some(&Value::Bool(false)))
            .collect();
        let text = |k: &str| settings.get(k).and_then(Value::as_str).unwrap_or("");
        let quiet = super::notify::Quiet::parse(
            text(super::notify::QUIET_FROM),
            text(super::notify::QUIET_TO),
        );
        (shown, quiet)
    }

    /// The budget alerts (phase 9.10b): at most every [`BUDGET_EVERY`], the local day's
    /// and week's spend from the index against `budget.day_usd` and `budget.week_usd`.
    /// Nothing while recording is off (no spend is indexed then) or no limit is set.
    fn check_budget(&mut self, now: Instant) {
        if self.next_budget.is_some_and(|t| now < t) {
            return;
        }
        self.next_budget = Some(now + BUDGET_EVERY);
        let Some(db) = self.db.as_ref().filter(|_| self.cfg.record) else {
            return;
        };
        let settings = self.all_settings();
        let limit = |key: &str| {
            settings
                .get(key)
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                .max(0.0)
        };
        let limits = (limit("budget.day_usd"), limit("budget.week_usd"));
        let notices = if limits == (0.0, 0.0) {
            Vec::new()
        } else {
            use crate::store::search::{local_day_start, local_week_start, spend};
            use chrono::Offset;
            let offset = chrono::Local::now().offset().fix();
            let at = now_secs();
            let (day, week) = (local_day_start(at, offset), local_week_start(at, offset));
            // the whole local day and week, so a turn written a moment ago counts
            let day_spend = spend(db, day, day + 86_400.0).unwrap_or(0.0);
            let week_spend = spend(db, week, week + 7.0 * 86_400.0).unwrap_or(0.0);
            let key = |secs: f64| crate::store::search::iso(secs)[..10].to_string();
            self.budget
                .budget(day_spend, week_spend, limits, &key(day), &key(week))
        };
        if notices.is_empty() && !self.budget.holding() {
            return;
        }
        let post = !notices.is_empty() && self.speaks_for_all();
        let (shown, quiet) = self.deliver(&settings, "", None, notices, post);
        let sound = super::notify::sound(settings.get(super::notify::SOUND));
        let minute = self.minute();
        let notices = self.budget.quiet(shown, quiet, minute);
        for n in notices {
            self.cfg.shell.notify(&n.title, &n.body, "", n.turn, sound);
        }
    }

    /// The recorder's state and the drift counters, when they changed.
    fn send_extras(&mut self, key: &str) {
        let left = self.cfg.record && !self.folder_owner;
        let Some(entry) = self.entries.get_mut(key) else {
            return;
        };
        let Some(f) = entry.follower.as_ref() else {
            return;
        };
        let skipped = f.adapter().skipped();
        let shapes = skipped.shapes();
        let (total, counts) = (
            skipped.total(),
            skipped
                .most_common()
                .into_iter()
                .collect::<BTreeMap<_, _>>(),
        );
        // no recorder (recording turned off) is "off" (review PRO-1)
        let (on, stopped, left) = recorder_state(entry, left).unwrap_or((false, None, false));
        let recorder = (on, stopped);
        let owner_changed = recorder.0 != entry.owner || left != entry.left_said;
        let skipped_changed = total != entry.skipped_sent;
        entry.skipped_sent = total;
        entry.owner = recorder.0;
        entry.left_said = left;
        if skipped_changed {
            self.broadcast(key, None, |sub| ServerFrame::Skipped {
                sub: sub.into(),
                counts: counts.clone(),
                shapes: shapes.clone(),
            });
        }
        if owner_changed {
            let (on, stopped) = recorder;
            self.broadcast(key, None, |sub| ServerFrame::Recorder {
                sub: sub.into(),
                on,
                stopped: stopped.clone(),
            });
        }
    }

    fn system_sample(&mut self, now: Instant) {
        let wanted: Vec<(u64, Vec<String>)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.system)
            .map(|(id, c)| (*id, c.subs.keys().cloned().collect()))
            .collect();
        if wanted.is_empty() {
            self.system = None;
            self.next_system = None;
            return;
        }
        if self.next_system.is_some_and(|t| now < t) {
            return;
        }
        self.next_system = Some(now + Duration::from_secs(1));
        let sample = super::system::sample(
            self.system.get_or_insert_with(sysinfo::System::new),
            &self.cfg.dirs.claude,
        );
        for (id, subs) in wanted {
            for sub in subs {
                self.send(
                    id,
                    &ServerFrame::System {
                        sub,
                        sample: sample.clone(),
                    },
                );
            }
        }
    }
}

/// The frames that greet a subscription: session, history chunks, slices.
/// The greeting's frames, handed to `emit` one at a time: the session, the first page in
/// chunks, every slice. The page is cloned from the ring one chunk at a time, never whole
/// (9.7: two copies of the page and every frame were held until all were sent).
fn greeting(
    f: &Follower,
    sub: &str,
    history: &HistorySpec,
    switched: bool,
    emit: &mut dyn FnMut(ServerFrame),
) {
    let s = f.session();
    let meta = f.adapter().meta().clone();
    let info = SessionInfo {
        id: s.session_id.clone(),
        path: s.path.to_string_lossy().into_owned(),
        cwd: meta.cwd.clone(),
        project: meta.cwd.clone(),
        title: meta.title.clone(),
        started: meta.started.clone(),
    };
    emit(ServerFrame::Session {
        sub: sub.into(),
        session: info,
        meta,
        switched,
    });
    let kept = f.kept();
    // (events, whether the page may grow to its oldest turn's start)
    let (wanted, whole_turn) = match history {
        HistorySpec::Named(n) if n == "tail" => (0, false),
        HistorySpec::Count(n) => (usize::try_from(*n).unwrap_or(usize::MAX), false),
        _ => (FIRST_PAGE, true),
    };
    let mut skip = kept.saturating_sub(wanted);
    // the first page starts on its oldest turn's first event, so that turn is whole on the
    // board (review PRO-4): at most one turn more; an exact count stays exact
    if whole_turn
        && skip > 0
        && let Some(turn) = f.history().nth(skip).map(|e| e.turn)
        && let Some(start) = f.history().position(|e| e.turn >= turn)
    {
        skip = skip.min(start);
    }
    let tail_seq = f.history().last().map_or(0, |e| e.seq);
    // what was left out: the ring's older events and those it already dropped
    let before = skip as u64 + f.dropped();
    // the page in chunks whose JSON stays under CHUNK_BYTES (as `chunks` cuts them): each
    // chunk is cloned from the ring, emitted, and gone before the next is made
    let mut chunk: Vec<Event> = Vec::new();
    let mut size = 0;
    for e in f.history().skip(skip) {
        let n = json_size(e);
        if size + n > CHUNK_BYTES && !chunk.is_empty() {
            emit(ServerFrame::Snapshot {
                sub: sub.into(),
                events: std::mem::take(&mut chunk),
                more: true,
                tail_seq,
                before: None,
            });
            size = 0;
        }
        size += n;
        chunk.push(e.clone());
    }
    emit(ServerFrame::Snapshot {
        sub: sub.into(),
        events: chunk,
        more: false,
        tail_seq,
        before: Some(before),
    });
    for slice in SLICES {
        let snapshot = f.state().snapshot(slice);
        emit(ServerFrame::State {
            sub: sub.into(),
            slice: slice.into(),
            snapshot,
            delta: None,
            deltas: None,
        });
    }
}

/// The notifier of a live entry's session, when the entry is the first on it and has
/// caught up with its log; none for a replay or while the log's earlier lines are read
/// (no notifications for the past).
fn notifier<'a>(
    notifiers: &'a mut BTreeMap<String, Notifier>,
    entry: &Entry,
    first: bool,
) -> Option<&'a mut Notifier> {
    let f = entry.follower.as_ref()?;
    if !first || entry.pace.is_some() || f.replaying() {
        return None;
    }
    Some(notifiers.entry(f.session().session_id.clone()).or_default())
}

/// The drift counters and the recorder's state as they are now, for a board greeted on an
/// entry (review PRO-1): otherwise they go out only when they change.
fn extras(entry: &Entry, sub: &str, left: bool) -> Vec<ServerFrame> {
    let Some(f) = entry.follower.as_ref() else {
        return Vec::new();
    };
    let skipped = f.adapter().skipped();
    let mut out = vec![ServerFrame::Skipped {
        sub: sub.into(),
        counts: skipped.most_common().into_iter().collect(),
        shapes: skipped.shapes(),
    }];
    if let Some((on, stopped, _)) = recorder_state(entry, left) {
        out.push(ServerFrame::Recorder {
            sub: sub.into(),
            on,
            stopped,
        });
    }
    out
}

/// What a board is told of an entry's recorder: whether it holds the session, why it
/// stopped, and whether that is "left to the data folder's owner" (`left`: this hub is a
/// guest with Recording on; never said of a replay, which nobody records). None with no
/// recorder and nothing to say.
fn recorder_state(entry: &Entry, left: bool) -> Option<(bool, Option<String>, bool)> {
    match entry.recorder.as_ref() {
        Some(r) => Some((r.owner, r.stopped.clone(), false)),
        None if left && entry.pace.is_none() && entry.recorder_job.is_none() => {
            Some((false, Some(LEFT_TO_OWNER.to_string()), true))
        }
        None => None,
    }
}

/// The local minute of the day (quiet hours, phase 9.2d): the machine's own offset, read
/// here and nowhere else; the notifier takes it as a parameter.
fn local_minute() -> u32 {
    use chrono::Timelike;
    let now = chrono::Local::now();
    now.hour() * 60 + now.minute()
}

/// The name of the folder a session works in, "" when its log has not said it: what the
/// tray and a notification's title call the project.
fn project_name(f: &Follower) -> String {
    f.adapter()
        .meta()
        .cwd
        .as_deref()
        .and_then(|c| std::path::Path::new(c).file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The tray's glance at a session (phase 9.2c): no command, no question text.
fn tray_info(f: &Follower, live: &crate::follow::LiveStatus) -> crate::shell::TrayInfo {
    use crate::shell::Waiting;
    let waiting = match live.state {
        crate::follow::LiveState::NeedsApproval => Some(Waiting::Approval),
        crate::follow::LiveState::NeedsInput => {
            let open = f.state().questions.open.last();
            let options = open
                .and_then(|q| q.questions.first())
                .and_then(|q| q.get("options"))
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            Some(Waiting::Question { options })
        }
        _ => None,
    };
    crate::shell::TrayInfo {
        state: live.state,
        since: live.since,
        project: project_name(f),
        turn: f.adapter().meta().turns,
        waiting,
    }
}

/// Keep only the last change per (slice, key): during a burst the board needs the
/// newest value, not every step. A key keeps the place of its first change, so new list
/// entries reach the board in the order they came (review PRO-2); a `Set` replaces every
/// earlier change of its slice. Linear in the number of deltas.
fn coalesce(deltas: Vec<Delta>) -> Vec<Delta> {
    let mut out: Vec<Option<Delta>> = Vec::with_capacity(deltas.len());
    let mut at: std::collections::HashMap<(&'static str, String), usize> =
        std::collections::HashMap::new();
    // each slice's places in `out` and their keys: a `Set` clears them, each at most once
    let mut of_slice: std::collections::HashMap<&'static str, Vec<(usize, Option<String>)>> =
        std::collections::HashMap::new();
    for d in deltas {
        let slice = d.slice;
        match op_key(&d.op) {
            Some(key) => match at.get(&(slice, key.clone())) {
                Some(&i) => out[i] = Some(d),
                None => {
                    at.insert((slice, key.clone()), out.len());
                    of_slice
                        .entry(slice)
                        .or_default()
                        .push((out.len(), Some(key)));
                    out.push(Some(d));
                }
            },
            None => {
                for (i, key) in of_slice.remove(slice).unwrap_or_default() {
                    out[i] = None;
                    if let Some(key) = key {
                        at.remove(&(slice, key));
                    }
                }
                of_slice.entry(slice).or_default().push((out.len(), None));
                out.push(Some(d));
            }
        }
    }
    out.into_iter().flatten().collect()
}

fn op_key(op: &crate::state::Op) -> Option<String> {
    match op {
        crate::state::Op::Upsert { key, .. } | crate::state::Op::Remove { key, .. } => {
            Some(key.clone())
        }
        crate::state::Op::Set { .. } => None,
    }
}

fn with_sub(frame: ServerFrame, sub: &str) -> ServerFrame {
    match frame {
        ServerFrame::Status {
            state,
            detail,
            since,
            doing,
            ..
        } => ServerFrame::Status {
            sub: sub.into(),
            state,
            detail,
            since,
            doing,
        },
        other => other,
    }
}

/// An `error` frame.
pub fn error(code: &str, message: &str, sub: Option<&str>) -> ServerFrame {
    ServerFrame::Error {
        code: code.into(),
        message: message.into(),
        sub: sub.map(str::to_string),
        req: None,
    }
}

/// A JSON value for any serializable reply.
pub(super) fn value(v: &impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::safe_id;

    #[test]
    fn an_id_that_could_leave_the_archive_folder_is_refused() {
        // issue 37: on Windows `archive.join("C:x.jsonl")` is a file on drive C, outside
        // the archive; a session's id never holds a colon on any system
        for bad in ["", "a/b", r"a\b", "..", "x..y", "C:x", "C:", "a:b"] {
            assert!(!safe_id(bad), "{bad:?}");
        }
        // issue 39: `archive.join(".")` is the archive folder itself, and deleting the
        // session "." emptied it; no id starts with a dot
        for bad in [".", ".keep", ".x"] {
            assert!(!safe_id(bad), "{bad:?}");
        }
        // the second review of 2026-12-23: Windows drops the blanks and dots a name ends
        // in, so `archive\abc ` is `archive\abc`, another session's file
        for bad in ["abc ", "abc.", "abc. .", "abc\t", " ", "abc\n"] {
            assert!(!safe_id(bad), "{bad:?}");
        }
        for good in [
            "s1",
            "0f8fad5b-d9cb-469f-a165-70867728950e",
            "agent-a1b2",
            "a b",
            "a.b",
            " a",
        ] {
            assert!(safe_id(good), "{good:?}");
        }
    }

    #[test]
    fn an_empty_entry_subscribed_again_is_not_closed_while_its_session_is_read() {
        // issue 39 (the fourth sweep, 8): `prepare` reused an entry nobody subscribed to
        // and left its `empty_since`, so the idle close removed it while its session was
        // read off the lock; the log was then read a second time under the lock
        use super::super::frames::parse_client;
        use super::{Hub, HubConfig, IDLE_CLOSE};
        use crate::follow::locator::encode_project;
        use crate::paths::Dirs;
        use std::time::{Duration, Instant};
        let tmp = std::env::temp_dir().join(format!("ccboard-hub-reuse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("proj")).unwrap();
        let tmp = crate::paths::canonical(&tmp).unwrap();
        let (dirs, project) = (
            Dirs {
                claude: tmp.join("claude"),
                app: tmp.join("app"),
            },
            tmp.join("proj"),
        );
        let logs = dirs.claude.join("projects").join(encode_project(&project));
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::create_dir_all(&dirs.app).unwrap();
        let hub = Hub::new(HubConfig {
            dirs,
            project,
            record: false,
            forced_off: false,
            shell: std::sync::Arc::new(crate::shell::NoopShell),
        });
        let subscribe = r#"{"type": "subscribe", "sub": "main", "project": null}"#;
        // a folder with no session yet, and its only subscriber leaves: an empty entry
        let (id, _rx) = hub.connect();
        hub.receive(id, subscribe);
        hub.receive(id, r#"{"type": "unsubscribe", "sub": "main"}"#);
        // a session comes, and the folder is subscribed to again: read off the lock
        let fixture = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/mixed.jsonl"
        );
        std::fs::write(logs.join("s1.jsonl"), std::fs::read(fixture).unwrap()).unwrap();
        let mut inner = hub.lock();
        assert_eq!(inner.entries.len(), 1);
        assert!(inner.entries.values().all(|e| e.follower.is_none()));
        let build = inner.prepare(id, &parse_client(subscribe).unwrap());
        assert!(build.is_some(), "the session is there to read");
        // the read takes longer than the idle close waits
        inner.tick(Instant::now() + IDLE_CLOSE + Duration::from_secs(1));
        assert_eq!(inner.entries.len(), 1, "closed while its session was read");
        drop(inner);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
