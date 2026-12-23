//! The archive: a byte-for-byte copy of each session log, so it outlives Claude Code's
//! cleanup (port of the reference's `recorder.py` and archive retention).
//!
//! - `<app dir>/archive/<id>.jsonl`: the mirror of the log
//! - `<app dir>/archive/<id>.meta.json`: project, times, version, turns
//! - `<app dir>/archive/<id>/tool-results/`: copies of spilled large outputs
//! - `<app dir>/archive/<id>/tasks/`: copies of background-task output files
//! - `<app dir>/archive/<id>.lock`: held by the one process that records
//!
//! The archive is only appended to, and only while it is still a prefix of the log; if
//! the log shrinks, is replaced or no longer matches, recording stops and the archive
//! stays as it is.

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::json;

use super::index::Indexer;
use crate::adapter::Adapter;
use crate::adapter::claude::ClaudeAdapter;
use crate::model::{Event, EventBody};
use crate::paths::{mtime, now_secs, safe_id};
use crate::watch::Watchers;

/// The most bytes copied per poll, unless one line is longer.
pub const CHUNK: usize = 8 * 1024 * 1024;
/// The longest line copied (pasted images, a huge inlined result); past it recording
/// stops with a reason (review STO-7).
pub const MAX_LINE: usize = 256 * 1024 * 1024;
/// Bytes at the end of the archive compared with the log before appending.
pub const CHECK_BYTES: u64 = 4096;
/// Time between attempts to take over the lock.
pub const RETRY_LOCK: Duration = Duration::from_secs(2);
/// An archive updated more recently than this is never removed.
pub const KEEP_HOURS: f64 = 24.0;

/// The `.jsonl` files in an archive folder.
pub fn archived_logs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut logs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    logs.sort();
    logs
}

/// Copies one session's log into the archive and feeds the indexer.
pub struct Recorder {
    source: PathBuf,
    session_id: String,
    dir: PathBuf,
    archive: PathBuf,
    /// This process holds the lock and records.
    pub owner: bool,
    /// [`Recorder::owner`], for the hub to read while the recorder is out on a worker:
    /// set as soon as the lock is held, before the archive is re-read.
    holds: Arc<AtomicBool>,
    /// Why recording stopped, when it did.
    pub stopped: Option<String>,
    lock: Option<File>,
    next_try: Option<Instant>,
    next_copies: Option<Instant>,
    adapter: ClaudeAdapter,
    watchers: Watchers,
    indexer: Indexer,
    task_files: BTreeSet<PathBuf>,
    /// A line longer than [`CHUNK`] was met and logged (once).
    long_line_seen: bool,
    /// "Another records this session" was logged (once: it is tried every 2 s, and the
    /// owner's log filled with it; owner's note 30).
    busy_said: bool,
    /// How far the archive is noted (fed to the meta and the index): the end of a whole
    /// line. Behind the archive's size after a write cut short, which leaves half a line
    /// (issue 31).
    noted: u64,
    /// The last write of index rows failed: the indexer kept them, and the next poll
    /// writes them, new lines or not (issue 39).
    flush_failed: bool,
}

impl Recorder {
    /// A recorder for the log at `source` into the archive folder `dir`.
    pub fn new(source: &Path, session_id: &str, dir: &Path) -> Self {
        let archive = dir.join(format!("{session_id}.jsonl"));
        let mut indexer = Indexer::new(session_id);
        indexer.set_archive(&archive);
        Self {
            source: source.to_path_buf(),
            session_id: session_id.to_string(),
            dir: dir.to_path_buf(),
            archive,
            owner: false,
            holds: Arc::default(),
            // the id is joined to the archive folder: one that names a file outside it
            // (`../../x`, from a live file or a pointer) is never recorded
            stopped: (!safe_id(session_id)).then(|| "not a session id".into()),
            lock: None,
            busy_said: false,
            next_try: None,
            next_copies: None,
            adapter: ClaudeAdapter::new(),
            watchers: Watchers::default(),
            indexer,
            task_files: BTreeSet::new(),
            long_line_seen: false,
            noted: 0,
            flush_failed: false,
        }
    }

    /// Index rows waiting for a database (texts and findings).
    pub fn pending_rows(&self) -> usize {
        self.indexer.pending_rows()
    }

    /// Whether this recorder holds the lock, readable from another thread while this one
    /// takes the archive over ([`Recorder::take_over`]).
    pub fn holds(&self) -> Arc<AtomicBool> {
        self.holds.clone()
    }

    /// The archive file.
    pub fn archive(&self) -> &Path {
        &self.archive
    }

    /// Copy what is new; returns the bytes appended (0 when another process records).
    pub fn poll(&mut self, conn: Option<&Connection>) -> u64 {
        if self.stopped.is_some() || !self.take_lock(conn) {
            return 0;
        }
        let n = self.copy(conn).unwrap_or_else(|e| {
            tracing::warn!(session = %self.session_id, error = %e, "archive: copying the log failed");
            0
        });
        // the rows a failed write kept: again now, when no new line just tried (issue 39)
        if n == 0
            && self.flush_failed
            && let Some(conn) = conn
        {
            self.flush(conn);
        }
        if self.next_copies.is_none_or(|t| Instant::now() >= t) {
            self.next_copies = Some(Instant::now() + Duration::from_secs(5));
            self.copy_tool_results();
            self.copy_task_outputs();
        }
        if n > 0 {
            self.write_meta();
        }
        n
    }

    /// The lock is not held, recording has not stopped, and it is time to try for it: the
    /// hub then calls [`Recorder::take_over`] on a worker (review STO-6).
    pub fn may_take_over(&self) -> bool {
        !self.owner && self.stopped.is_none() && self.next_try.is_none_or(|t| Instant::now() >= t)
    }

    /// Take the archive's lock when free, and re-read what is archived (slow for a big
    /// archive: never under the hub's lock). True when this recorder holds it.
    pub fn take_over(&mut self, conn: Option<&Connection>) -> bool {
        self.take_lock(conn)
    }

    fn take_lock(&mut self, conn: Option<&Connection>) -> bool {
        if self.owner {
            return true;
        }
        if self.stopped.is_some() {
            return false; // no lock file for an id that is refused
        }
        if self.next_try.is_some_and(|t| Instant::now() < t) {
            return false;
        }
        self.next_try = Some(Instant::now() + RETRY_LOCK);
        match self.open_lock() {
            Some(file) => self.lock_opened(file, conn),
            None => false,
        }
    }

    /// Make the archive folder when it is not there. The data folder it is in may not be
    /// there either (no database was opened): that one is made for its user only.
    fn make_dir(&self) -> std::io::Result<()> {
        if let Some(app) = self.dir.parent() {
            crate::paths::make_app_dir(app)?;
        }
        std::fs::create_dir_all(&self.dir)
    }

    /// Open the session's lock file, made when it is not there.
    fn open_lock(&self) -> Option<File> {
        let _ = self.make_dir();
        let path = self.dir.join(format!("{}.lock", self.session_id));
        let opened = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path);
        if let Err(e) = &opened {
            tracing::warn!(path = %path.display(), error = %e, "archive: cannot open the lock file");
        }
        opened.ok()
    }

    /// Lock the lock file opened; true when this recorder now holds the session.
    fn lock_opened(&mut self, file: File, conn: Option<&Connection>) -> bool {
        if file.try_lock().is_err() {
            if !std::mem::replace(&mut self.busy_said, true) {
                tracing::debug!(session = %self.session_id, "archive: another follower records this session (said once)");
            }
            return false;
        }
        // the file locked must still be the one at the path: `ccboard clean` or the
        // retention may have unlinked it since it was opened, and a lock on it then
        // keeps nobody out (sweep 4, finding 9). Tried again in a while.
        let path = self.dir.join(format!("{}.lock", self.session_id));
        if !is_at(&file, &path) {
            let _ = file.unlock();
            return false;
        }
        self.lock = Some(file);
        self.owner = true;
        self.holds.store(true, Ordering::Relaxed);
        self.resume(conn);
        true
    }

    /// Re-read what is already archived, so the meta and the index start right: a chunk
    /// of whole lines at a time, never the whole archive in memory (review STO-6).
    fn resume(&mut self, conn: Option<&Connection>) {
        self.adapter = ClaudeAdapter::new();
        self.watchers = Watchers::default();
        self.indexer = Indexer::new(&self.session_id);
        self.indexer.set_archive(&self.archive);
        self.noted = 0;
        self.flush_failed = false;
        if let Some(conn) = conn
            && let Err(e) = super::db::remove_session(conn, &self.session_id)
        {
            tracing::warn!(session = %self.session_id, error = %e, "index: clearing the session before re-indexing failed");
        }
        let Ok(file) = File::open(&self.archive) else {
            return;
        };
        let mut reader = std::io::BufReader::new(file);
        let mut chunk = Vec::new();
        loop {
            let n = reader.read_until(b'\n', &mut chunk).unwrap_or(0);
            // a last line without its newline (a write cut short) is not a line yet: it
            // is noted with its rest, when that is copied (issue 31)
            let half = !chunk.ends_with(b"\n");
            if n == 0 || half || chunk.len() >= CHUNK {
                let whole = chunk.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
                if whole > 0 {
                    self.note(&chunk[..whole], conn);
                    self.noted += whole as u64;
                }
                chunk.clear();
                if n == 0 || half {
                    return;
                }
            }
        }
    }

    fn note(&mut self, bytes: &[u8], conn: Option<&Connection>) {
        let mut events: Vec<Event> = Vec::new();
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            let new = self.adapter.feed(line);
            let cwd = self.adapter.meta().cwd.clone();
            let findings = self.watchers.feed(&new, cwd.as_deref());
            events.extend(new);
            events.extend(findings);
        }
        for e in &events {
            let path = match &e.body {
                EventBody::BackgroundStart(s) => s.output_path.clone(),
                EventBody::BackgroundEvent(b) => b.output_path.clone(),
                _ => None,
            };
            // only task output files: a log line can name any path (review STO-D1)
            self.task_files
                .extend(path.filter(|p| p.extension().is_some_and(|x| x == "output")));
        }
        // with no database the rows would wait forever: the next takeover re-indexes
        // the archive anyway (review STO-10)
        let Some(conn) = conn else {
            return;
        };
        let size = std::fs::metadata(&self.archive).map_or(0, |m| m.len());
        self.indexer.feed(&events, self.adapter.meta(), size);
        self.flush(conn);
    }

    fn flush(&mut self, conn: &Connection) {
        let written = self.indexer.flush(conn);
        // said once until a write goes through: it is tried again at every poll
        if let Err(e) = &written
            && !self.flush_failed
        {
            tracing::warn!(session = %self.session_id, error = %e, "index: writing rows failed; trying again at each poll");
        }
        self.flush_failed = written.is_err();
    }

    fn copy(&mut self, conn: Option<&Connection>) -> std::io::Result<u64> {
        let Ok(src_size) = std::fs::metadata(&self.source).map(|m| m.len()) else {
            return Ok(0); // the log is gone (or not created yet): the archive stays
        };
        let have = std::fs::metadata(&self.archive).map_or(0, |m| m.len());
        if src_size < have {
            self.stopped =
                Some("the log is shorter than the archive (replaced or truncated)".into());
            tracing::warn!(session = %self.session_id, "archive: recording stopped, the log is shorter than the archive");
            return Ok(0);
        }
        if src_size == have {
            return Ok(0);
        }
        let mut src = File::open(&self.source)?;
        if have > 0 && !self.still_a_prefix(&mut src, have)? {
            self.stopped = Some("the log no longer matches the archive".into());
            tracing::warn!(session = %self.session_id, "archive: recording stopped, the log no longer matches the archive");
            return Ok(0);
        }
        src.seek(SeekFrom::Start(have))?;
        let mut data = Vec::new();
        (&mut src).take(CHUNK as u64).read_to_end(&mut data)?;
        let mut end = data.iter().rposition(|b| *b == b'\n');
        // a full chunk with no newline is one long line: read on to its end, bounded;
        // before, every poll read the same window and the archive froze (review STO-7)
        if end.is_none() && data.len() == CHUNK {
            if !self.long_line_seen {
                self.long_line_seen = true;
                tracing::warn!(session = %self.session_id, "archive: a log line longer than 8 MiB; reading on to its end");
            }
            while end.is_none() && data.len() < MAX_LINE {
                let before = data.len();
                (&mut src).take(CHUNK as u64).read_to_end(&mut data)?;
                if data.len() == before {
                    break; // the line is still being written
                }
                end = data[before..]
                    .iter()
                    .position(|b| *b == b'\n')
                    .map(|i| before + i);
            }
            if end.is_none() && data.len() >= MAX_LINE {
                self.stopped = Some("a log line is longer than 256 MiB".into());
                tracing::warn!(session = %self.session_id, "archive: recording stopped, a log line is longer than 256 MiB");
                return Ok(0);
            }
        }
        let Some(end) = end else {
            return Ok(0);
        };
        data.truncate(end + 1);
        self.make_dir()?;
        private()
            .append(true)
            .open(&self.archive)?
            .write_all(&data)?;
        // what the archive already held and was not noted, half a line or more (a write
        // cut short), is noted with what follows it: whole lines only (issue 31)
        let mut lines = Vec::new();
        if self.noted < have {
            src.seek(SeekFrom::Start(self.noted))?;
            (&mut src).take(have - self.noted).read_to_end(&mut lines)?;
        }
        lines.extend_from_slice(&data);
        self.note(&lines, conn);
        self.noted = have + data.len() as u64;
        Ok(data.len() as u64)
    }

    fn still_a_prefix(&self, src: &mut File, have: u64) -> std::io::Result<bool> {
        let check = have.min(CHECK_BYTES);
        let mut a = vec![0; check as usize];
        let mut b = vec![0; check as usize];
        src.seek(SeekFrom::Start(have - check))?;
        src.read_exact(&mut a)?;
        let mut arc = File::open(&self.archive)?;
        arc.seek(SeekFrom::Start(have - check))?;
        arc.read_exact(&mut b)?;
        Ok(a == b)
    }

    fn copy_tool_results(&self) {
        let src = self
            .source
            .with_file_name(&self.session_id)
            .join("tool-results");
        copy_newer(&src, &self.dir.join(&self.session_id).join("tool-results"));
    }

    /// Background tasks write to files Claude Code deletes later: keep a copy (again
    /// while they grow).
    fn copy_task_outputs(&self) {
        let dst = self.dir.join(&self.session_id).join("tasks");
        for f in &self.task_files {
            let Some(name) = f.file_name() else { continue };
            copy_if_grown(f, &dst.join(name));
        }
    }

    fn write_meta(&self) {
        let m = self.adapter.meta();
        let meta = json!({
            "session_id": self.session_id, "project": m.cwd, "title": m.title,
            "claude_code_version": m.claude_version, "started": m.started, "last_update": m.last,
            "turns": m.turns, "original": self.source,
            "archived_bytes": std::fs::metadata(&self.archive).map_or(0, |x| x.len()), "recorded_at": now_secs(),
        });
        let path = self.dir.join(format!("{}.meta.json", self.session_id));
        if let Err(e) = write_replacing(&path, meta.to_string().as_bytes(), false, true) {
            tracing::warn!(path = %path.display(), error = %e, "archive: writing the meta file failed");
        }
    }

    /// Release the lock: another process can take over.
    pub fn close(&mut self) {
        if let Some(lock) = self.lock.take() {
            let _ = lock.unlock();
        }
        self.owner = false;
        self.holds.store(false, Ordering::Relaxed);
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.close();
    }
}

/// Write through a temporary file next to `path`, so readers never see half a file.
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    write_replacing(path, data, false, false)
}

/// [`write_atomic`], and the data on the disk before the rename: for a file the user
/// cannot lose, Claude Code's settings.json (review SYS-3). Slower: on macOS a full
/// flush takes a large part of a second, too slow for the hook's pointer files.
pub fn write_atomic_synced(path: &Path, data: &[u8]) -> std::io::Result<()> {
    write_replacing(path, data, true, false)
}

/// The options that create a file holding session content: for its user only (0600 on
/// Unix; elsewhere the folder's rights). The mode is given when the file is made, so one
/// already there keeps the mode it has (issue 39: the archive and the database were made
/// 0644).
pub(crate) fn private() -> OpenOptions {
    let mut open = OpenOptions::new();
    open.create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    open
}

/// `private`: a file not there yet is made as [`private`] makes one.
fn write_replacing(path: &Path, data: &[u8], sync: bool, private: bool) -> std::io::Result<()> {
    // a link is followed: the file it points to is replaced, the link stays (a
    // settings.json kept in a dotfiles folder); the file keeps its mode (review SYS-3)
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mode = std::fs::metadata(&target).ok().map(|m| m.permissions());
    #[cfg(unix)]
    let mode = mode.or_else(|| {
        use std::os::unix::fs::PermissionsExt;
        private.then(|| std::fs::Permissions::from_mode(0o600))
    });
    #[cfg(not(unix))]
    let _ = private;
    let (tmp, mut file) = temp_next_to(&target, mode.as_ref())?;
    let written = (|| {
        file.write_all(data)?;
        if sync {
            file.sync_all()?;
        }
        std::fs::rename(&tmp, &target)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written
}

/// A new, empty temporary file next to `target`, with `target`'s mode before anything is
/// written to it: the data (settings.json may hold a secret) is never on the disk under
/// the umask's wider mode (review SYS-29). Created only if nothing is at its name, a link
/// least of all, which would be followed, then renamed over `target` (review SYS-30): on
/// a name in use, the next one.
fn temp_next_to(
    target: &Path,
    mode: Option<&std::fs::Permissions>,
) -> std::io::Result<(PathBuf, File)> {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let pid = std::process::id();
    let mut tries = 0;
    loop {
        let tmp = target.with_file_name(match tries {
            0 => format!(".{name}.{pid}.tmp"),
            n => format!(".{name}.{pid}.{n}.tmp"),
        });
        let mut open = OpenOptions::new();
        open.write(true).create_new(true);
        #[cfg(unix)]
        if let Some(mode) = mode {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            open.mode(mode.mode() & 0o7777); // the umask may only narrow it
        }
        match open.open(&tmp) {
            Ok(file) => {
                // the exact mode, the umask's narrowing undone, while the file is empty
                if let Some(mode) = mode
                    && let Err(e) = file.set_permissions(mode.clone())
                {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(e);
                }
                return Ok((tmp, file));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && tries < 16 => tries += 1,
            Err(e) => return Err(e),
        }
    }
}

fn copy_if_grown(src: &Path, dst: &Path) {
    let Ok(meta) = std::fs::metadata(src) else {
        return;
    };
    if !meta.is_file() || std::fs::metadata(dst).is_ok_and(|d| d.len() == meta.len()) {
        return;
    }
    if let Some(parent) = dst.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // not `fs::copy`: it gives the copy the mode of Claude Code's file
    let copy = || {
        let mut to = private().write(true).truncate(true).open(dst)?;
        std::io::copy(&mut File::open(src)?, &mut to)
    };
    let _ = copy();
}

fn copy_newer(src: &Path, dst: &Path) {
    let Ok(entries) = std::fs::read_dir(src) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_newer(&path, &target);
        } else {
            copy_if_grown(&path, &target);
        }
    }
}

// ---- retention ------------------------------------------------------------------------

/// One archived session.
#[derive(Debug, Clone, PartialEq)]
pub struct Archived {
    /// The session id.
    pub session_id: String,
    /// Seconds since 1970 of its last update (the meta's, else the log's mtime).
    pub updated: f64,
    /// Bytes: the log plus its folder.
    pub size: u64,
    /// A recorder holds its lock.
    pub held: bool,
    /// The user keeps it: the retention never removes it (owner's note 16).
    pub kept: bool,
    /// Its folder, from its meta.json.
    pub project: Option<String>,
}

/// The marker that keeps a session from the retention (owner's note 16).
fn keep_marker(dir: &Path, session_id: &str) -> PathBuf {
    dir.join(format!("{session_id}.keep"))
}

/// The user keeps a session (`true`: the marker is written) or no longer (removed).
pub fn set_kept(dir: &Path, session_id: &str, keep: bool) -> std::io::Result<()> {
    let marker = keep_marker(dir, session_id);
    if keep {
        std::fs::write(marker, "")
    } else {
        match std::fs::remove_file(marker) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// The sessions list's marks: kept, and in a folder kept (`keep_projects`).
pub fn mark_kept(
    rows: &mut [crate::store::search::SessionRow],
    dir: &Path,
    keep_projects: &[String],
) {
    for r in rows {
        r.kept = keep_marker(dir, &r.id).exists();
        r.project_kept = r
            .project
            .as_ref()
            .is_some_and(|p| keep_projects.contains(p));
    }
}

/// The archive's bytes: every session's log and folder.
pub fn archive_bytes(dir: &Path) -> u64 {
    archived_logs(dir)
        .iter()
        .filter_map(|log| log.file_stem())
        .map(|id| session_size(dir, &id.to_string_lossy()))
        .sum()
}

fn folder_size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let size = |e: std::fs::DirEntry| {
        let p = e.path();
        if p.is_dir() {
            folder_size(&p)
        } else {
            std::fs::metadata(&p).map_or(0, |m| m.len())
        }
    };
    entries.flatten().map(size).sum()
}

/// Bytes a session takes in the archive: the log plus its folder.
pub fn session_size(dir: &Path, session_id: &str) -> u64 {
    let log = std::fs::metadata(dir.join(format!("{session_id}.jsonl"))).map_or(0, |m| m.len());
    log + folder_size(&dir.join(session_id))
}

/// A session's folder, from its meta.json.
fn project_of(dir: &Path, session_id: &str) -> Option<String> {
    let meta = std::fs::read(dir.join(format!("{session_id}.meta.json"))).ok()?;
    let meta: serde_json::Value = serde_json::from_slice(&meta).ok()?;
    meta.get("project")?.as_str().map(str::to_string)
}

fn updated(dir: &Path, session_id: &str) -> f64 {
    let meta = std::fs::read(dir.join(format!("{session_id}.meta.json"))).ok();
    let last = meta
        .and_then(|m| serde_json::from_slice::<serde_json::Value>(&m).ok())
        .and_then(|m| {
            let ts = m.get("last_update")?.as_str()?.to_string();
            crate::adapter::claude::time::parse_ms(&ts)
        });
    last.map_or_else(
        || mtime(&dir.join(format!("{session_id}.jsonl"))),
        |ms| ms as f64 / 1000.0,
    )
}

/// Remove a session's lock file that no recorder holds; true when it was removed. The
/// lock is taken first and the file unlinked while holding it, so a recorder cannot take
/// it between a check and the removal (review STO-14).
pub fn remove_free_lock(dir: &Path, session_id: &str) -> bool {
    let path = dir.join(format!("{session_id}.lock"));
    let Ok(file) = OpenOptions::new().write(true).open(&path) else {
        return false;
    };
    remove_opened_lock(&file, &path)
}

/// [`remove_free_lock`], for the lock file opened at `path`.
fn remove_opened_lock(file: &File, path: &Path) -> bool {
    if file.try_lock().is_err() {
        return false; // a recorder holds it
    }
    // only the file that was locked: one made at the path since (the first unlinked by
    // another `clean`) is a recorder's (sweep 4, finding 9)
    let removed = is_at(file, path) && std::fs::remove_file(path).is_ok();
    let _ = file.unlock();
    removed
}

/// The open `file` is the file at `path` now: not unlinked and not replaced since it was
/// opened. By device and inode on Unix, by volume serial number and file index on
/// Windows; elsewhere it cannot be told and is taken as the same.
#[cfg(unix)]
fn is_at(file: &File, path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (file.metadata(), std::fs::metadata(path)) {
        (Ok(open), Ok(at)) => open.dev() == at.dev() && open.ino() == at.ino(),
        _ => false,
    }
}

#[cfg(windows)]
fn is_at(file: &File, path: &Path) -> bool {
    use winapi_util::file::information;
    let Ok(at) = File::open(path) else {
        return false;
    };
    match (information(file), information(&at)) {
        (Ok(open), Ok(at)) => {
            open.volume_serial_number() == at.volume_serial_number()
                && open.file_index() == at.file_index()
        }
        _ => false,
    }
}

#[cfg(not(any(unix, windows)))]
fn is_at(_file: &File, _path: &Path) -> bool {
    true
}

/// A recorder holds the session's lock.
pub(crate) fn held(dir: &Path, session_id: &str) -> bool {
    let path = dir.join(format!("{session_id}.lock"));
    let Ok(file) = OpenOptions::new().write(true).open(&path) else {
        return false;
    };
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(_) => true,
    }
}

/// A recorder holds some session's lock in this archive.
pub(crate) fn any_held(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().map(|e| e.path()).any(|p| {
        p.extension().is_some_and(|x| x == "lock")
            && p.file_stem()
                .is_some_and(|id| held(dir, &id.to_string_lossy()))
    })
}

/// Every archived session, oldest first. A `.jsonl` file whose name is not a session's
/// id ([`safe_id`]) is no session: `..jsonl` would be the session `.`, whose folder is
/// the archive itself, and the retention emptied it.
pub fn archived(dir: &Path) -> Vec<Archived> {
    let mut out: Vec<Archived> = archived_logs(dir)
        .iter()
        .map(|log| {
            log.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|id| safe_id(id))
        .map(|id| Archived {
            updated: updated(dir, &id),
            size: session_size(dir, &id),
            held: held(dir, &id),
            kept: keep_marker(dir, &id).exists(),
            project: project_of(dir, &id),
            session_id: id,
        })
        .collect();
    out.sort_by(|a, b| a.updated.total_cmp(&b.updated));
    out
}

/// Remove archived sessions older than `days`, then the oldest until the archive, the
/// sessions kept not counted, is under `max_mb` (0 or less, like None, is no limit): never one a recorder holds, never one updated in the last 24 hours,
/// never one the user keeps or whose folder is in `keep_projects` (owner's note 16),
/// never its notes or bookmarks (its board "seen" lists go). Returns what was (or, on a
/// dry run, would be) removed.
pub fn clean_archive(
    dir: &Path,
    conn: Option<&Connection>,
    days: Option<f64>,
    max_mb: Option<f64>,
    keep_projects: &[String],
    dry_run: bool,
    now: f64,
) -> Vec<Archived> {
    let none = std::collections::HashSet::new();
    clean_archive_except(dir, conn, days, max_mb, keep_projects, &none, dry_run, now)
}

/// [`clean_archive`], and never a session in `in_use`: the hub's followed and replayed
/// ones. A replay has no recorder, so nothing else holds its session (issue 39).
#[allow(clippy::too_many_arguments)] // clean_archive's seven and the sessions in use
pub fn clean_archive_except(
    dir: &Path,
    conn: Option<&Connection>,
    days: Option<f64>,
    max_mb: Option<f64>,
    keep_projects: &[String],
    in_use: &std::collections::HashSet<String>,
    dry_run: bool,
    now: f64,
) -> Vec<Archived> {
    // 0 or less is no limit, for every caller (the hub mapped it, `ccboard clean` passed it
    // through and removed every old session: changes.md A2, 2026-12-11)
    let days = days.filter(|d| *d > 0.0);
    let max_mb = max_mb.filter(|m| *m > 0.0);
    let sessions = archived(dir);
    let project_kept = |a: &Archived| {
        a.project
            .as_ref()
            .is_some_and(|p| keep_projects.contains(p))
    };
    // what the user keeps does not count toward the size limit: removing others never
    // makes it smaller, and kept sessions larger than the limit (an import of old ones)
    // had every other session older than 24 hours removed
    let mut total: u64 = sessions
        .iter()
        .filter(|a| !a.kept && !project_kept(a))
        .map(|a| a.size)
        .sum();
    let removable: Vec<&Archived> = sessions
        .iter()
        .filter(|a| !a.held && !a.kept && !project_kept(a))
        .filter(|a| !in_use.contains(&a.session_id))
        .filter(|a| now - a.updated > KEEP_HOURS * 3600.0)
        .collect();
    let mut gone: Vec<Archived> = match days {
        Some(d) => removable
            .iter()
            .filter(|a| now - a.updated > d * 86_400.0)
            .map(|a| (*a).clone())
            .collect(),
        None => Vec::new(),
    };
    if let Some(mb) = max_mb {
        total -= gone.iter().map(|a| a.size).sum::<u64>();
        for a in &removable {
            if total as f64 <= mb * 1024.0 * 1024.0 {
                break;
            }
            if !gone.contains(a) {
                gone.push((*a).clone());
                total -= a.size;
            }
        }
    }
    gone.sort_by(|a, b| a.updated.total_cmp(&b.updated));
    if !dry_run {
        gone.retain(|a| remove_archived(dir, conn, &a.session_id));
    }
    gone
}

/// Remove one session for the retention: its index rows, board marks, files, folder and
/// diffs. Its lock is taken first and held until its files are gone, the lock file last:
/// a recorder that took the lock since the sessions were listed keeps its session, and
/// none takes it meanwhile (sweep 4, finding 9). True when it was removed.
fn remove_archived(dir: &Path, conn: Option<&Connection>, session_id: &str) -> bool {
    // the floor `delete_session` has: nothing outside one session's files
    if !safe_id(session_id) {
        return false;
    }
    let Ok(Some(lock)) = removal_lock(dir, session_id) else {
        return false;
    };
    // the files first: one that stays (held by another program, as Windows allows) keeps
    // its rows, and the session is not reported removed (read-through of 2026-12-23, W31)
    if !remove_files(dir, session_id).is_empty() {
        let _ = lock.unlock();
        return false;
    }
    if let Some(conn) = conn {
        let _ = super::db::remove_session(conn, session_id);
        // the board's cleared entries of that session go with it (review BRD-21)
        let _ = super::settings::drop_acks(conn, session_id);
    }
    // the diffs Ctrl+O wrote for it (owner's note 11)
    if let Some(app) = dir.parent() {
        remove_diffs(&super::diffs_dir(app), session_id);
    }
    let _ = std::fs::remove_file(dir.join(format!("{session_id}.lock")));
    let _ = lock.unlock();
    true
}

/// Remove a session's log, meta, keep marker and folder, in that order (never its lock
/// file: the caller removes that last), stopping at the first that stays: a session that
/// is still listed keeps the rest. Returns the name of the one that stayed, in a list
/// (empty when all are gone); one that was not there is not a failure.
fn remove_files(dir: &Path, session_id: &str) -> Vec<String> {
    let gone = |r: std::io::Result<()>| match r {
        Ok(()) => true,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    };
    for ext in ["jsonl", "meta.json", "keep"] {
        let name = format!("{session_id}.{ext}");
        if !gone(std::fs::remove_file(dir.join(&name))) {
            return vec![name];
        }
    }
    if !gone(std::fs::remove_dir_all(dir.join(session_id))) {
        return vec![session_id.to_string()];
    }
    Vec::new()
}

/// A session's lock, taken to remove the session: made when it is not there, locked, and
/// still the file at its path. None when a recorder holds it (or took its place since it
/// was opened); an error when the lock file cannot be opened.
fn removal_lock(dir: &Path, session_id: &str) -> std::io::Result<Option<File>> {
    let path = dir.join(format!("{session_id}.lock"));
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)?;
    if lock.try_lock().is_err() {
        return Ok(None); // a recorder holds it
    }
    if !is_at(&lock, &path) {
        let _ = lock.unlock();
        return Ok(None);
    }
    Ok(Some(lock))
}

/// Why [`delete_session`] did not delete a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// A recorder holds it: it is being recorded.
    Held,
    /// Its index rows could not be removed (nothing was, unless the failure was at the
    /// very end, when its files were already gone: deleting it again finishes).
    Index(String),
    /// These files of it could not be removed (held by another program, as Windows
    /// allows, or the folder does not permit it): its index rows stay, so it is still
    /// listed and can be deleted again.
    Left(Vec<String>),
    /// Not a session's id: empty, a dot first, or a path separator or colon in it. Such
    /// a name joined to the archive folder is not a session's file (`.` is the folder
    /// itself, which was emptied: issue 39).
    NotAnId,
}

/// Delete one archived session on the user's request (owner's note 16): its index rows
/// and board marks, with `notes` its notes and bookmarks, then its log, meta, lock, keep
/// marker, folder and diffs. Kept or not: keep stops the retention, not the user. Never
/// one a recorder holds: its lock is taken first and held until its files are gone, the
/// lock file last, as the retention does, so no recorder takes it meanwhile.
pub fn delete_session(
    dir: &Path,
    conn: &Connection,
    session_id: &str,
    notes: bool,
) -> Result<(), Refused> {
    // the floor under every caller's own check: nothing outside one session's files
    if session_id.is_empty() || session_id.starts_with('.') || session_id.contains(['/', '\\', ':'])
    {
        return Err(Refused::NotAnId);
    }
    let lock = match removal_lock(dir, session_id) {
        Ok(Some(lock)) => Some(lock),
        Ok(None) => return Err(Refused::Held),
        // no lock file can be made (the archive folder is not there): none is held
        Err(_) => None,
    };
    let unlock = || {
        if let Some(lock) = &lock {
            let _ = lock.unlock();
        }
    };
    // the rows go in a transaction that ends only once the files are gone: a file that
    // stays (held by another program, as Windows allows) takes the rows back, and the
    // answer names it (read-through of 2026-12-23, W31)
    let rows = || -> rusqlite::Result<rusqlite::Transaction<'_>> {
        let tx = conn.unchecked_transaction()?;
        super::db::remove_session(&tx, session_id)?;
        super::settings::drop_acks(&tx, session_id)?;
        if notes {
            super::notes::drop_session(&tx, session_id)?;
        }
        Ok(tx)
    };
    let tx = match rows() {
        Ok(tx) => tx,
        Err(e) => {
            unlock();
            return Err(Refused::Index(e.to_string()));
        }
    };
    let left = remove_files(dir, session_id);
    if !left.is_empty() {
        drop(tx); // rolled back
        unlock();
        return Err(Refused::Left(left));
    }
    if let Err(e) = tx.commit() {
        unlock();
        return Err(Refused::Index(e.to_string()));
    }
    if let Some(app) = dir.parent() {
        remove_diffs(&super::diffs_dir(app), session_id);
    }
    let _ = std::fs::remove_file(dir.join(format!("{session_id}.lock")));
    unlock();
    Ok(())
}

/// Remove the `.diff` files of a session from the diffs folder.
fn remove_diffs(diffs: &Path, session_id: &str) {
    let Ok(entries) = std::fs::read_dir(diffs) else {
        return;
    };
    let prefix = format!("{session_id}-");
    for e in entries.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix) && name.ends_with(".diff") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

// Unix only: the first test is about Unix file modes (on Windows the module was empty
// and its import unused, which `-D warnings` refuses), the others unlink a file that is
// open, which Windows does in its own way
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// An empty folder for one test, holding a short log; (the archive folder, the log).
    fn folders(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("ccboard-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let archive = root.join("archive");
        std::fs::create_dir_all(&archive).unwrap();
        let log = root.join("log.jsonl");
        std::fs::write(&log, "{\"type\": \"user\"}\n").unwrap();
        (archive, log)
    }

    #[test]
    fn the_recorder_makes_the_data_folder_for_its_user_only_and_leaves_one_already_there() {
        // security review, 2026-12-23: the recorder can be the first to write in the data
        // folder (no database could be opened), and it made it as any folder (0755)
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        let (old, log) = folders("recorder-private");
        let root = old.parent().unwrap().to_path_buf();
        let record = |app: &Path| {
            let mut recorder = Recorder::new(&log, "s1", &crate::store::archive_dir(app));
            let copied = recorder.poll(None);
            recorder.close();
            copied
        };
        // a data folder that is not there yet, under a folder that is not there either
        let app = root.join("data/ccboard");
        let copied = record(&app);
        // one the user made is left as it is
        let theirs = root.join("theirs");
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o755)).unwrap();
        record(&theirs);
        let got = [mode(&app), mode(&theirs)];
        let above = mode(&root.join("data"));
        let recorded = app.join("archive/s1.jsonl").is_file();
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            copied > 0 && recorded,
            "the log is recorded: {copied} bytes"
        );
        assert_eq!(got.map(|m| format!("{m:o}")), ["700", "755"]);
        assert_ne!(above, 0o700, "the folders above are made as any folder");
    }

    #[test]
    fn a_lock_file_unlinked_before_it_is_locked_makes_no_owner() {
        // sweep 4, finding 9: a recorder that had opened the lock file and not yet locked
        // it, while `ccboard clean` removed the file, locked a file no longer at the path
        // and recorded; the next recorder made a new lock file and recorded too
        let (archive, log) = folders("unlinked-lock");
        let mut first = Recorder::new(&log, "s", &archive);
        let opened = first.open_lock().unwrap();
        assert!(
            remove_free_lock(&archive, "s"),
            "clean removes the free lock"
        );
        let first_owns = first.lock_opened(opened, None);
        let mut second = Recorder::new(&log, "s", &archive);
        second.poll(None);
        let owners = (first_owns, second.owner);
        drop((first, second));
        let _ = std::fs::remove_dir_all(archive.parent().unwrap());
        assert_eq!(owners, (false, true), "one recorder owns the session");
    }

    #[test]
    fn a_lock_file_made_since_this_one_was_opened_is_not_removed() {
        // the other side: a `clean` that opened the lock file before another removed it
        // unlinked the new one a recorder had made and locked since
        let (archive, log) = folders("stale-lock");
        let path = archive.join("s.lock");
        std::fs::write(&path, "").unwrap();
        let stale = OpenOptions::new().write(true).open(&path).unwrap();
        assert!(remove_free_lock(&archive, "s"));
        let mut recorder = Recorder::new(&log, "s", &archive);
        recorder.poll(None);
        assert!(recorder.owner);
        let removed = remove_opened_lock(&stale, &path);
        let there = path.exists();
        drop(recorder);
        let _ = std::fs::remove_dir_all(archive.parent().unwrap());
        assert!(!removed && there, "the recorder's lock file was unlinked");
    }

    #[test]
    fn the_retention_takes_a_sessions_lock_before_its_files() {
        // a recorder that took the lock after the retention listed the sessions (an old
        // session resumed at that moment) lost its archive and its lock file under it
        let (archive, log) = folders("retention-lock");
        let mut recorder = Recorder::new(&log, "s", &archive);
        recorder.poll(None);
        assert!(recorder.owner);
        let files = || ["jsonl", "lock"].map(|ext| archive.join(format!("s.{ext}")).exists());
        let held = (remove_archived(&archive, None, "s"), files());
        drop(recorder);
        let free = (remove_archived(&archive, None, "s"), files());
        let _ = std::fs::remove_dir_all(archive.parent().unwrap());
        assert_eq!(held, (false, [true, true]), "a held session stays");
        assert_eq!(
            free,
            (true, [false, false]),
            "a free one goes, its lock too"
        );
    }

    #[test]
    fn the_temp_file_has_the_targets_mode_before_any_data() {
        // review SYS-29: the data was written under the umask's mode (0644), and the
        // target's 0600 set only after
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("ccboard-temp-mode-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("settings.json");
        std::fs::write(&target, "{}").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        let mode = std::fs::metadata(&target).unwrap().permissions();
        let (tmp, file) = temp_next_to(&target, Some(&mode)).unwrap();
        let meta = file.metadata().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(meta.len(), 0, "nothing written yet");
        assert_eq!(meta.permissions().mode() & 0o777, 0o600, "{tmp:?}");
    }
}
