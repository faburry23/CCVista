//! The indexer: turns one session's events into rows (PLAN 7.5). It keeps its own
//! derived state and writes only what changed since the last flush. Two feeders, one
//! code path: the recorder as it archives a live session, and [`index_file`] for an
//! archive (`reindex`, or a session whose archive grew while nothing recorded it).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, params};

use super::db::remove_session;
use crate::adapter::Adapter;
use crate::adapter::claude::ClaudeAdapter;
use crate::model::{Event, EventBody, SessionMeta};
use crate::state::calls::CallEntry;
use crate::state::diff::{diffs_for, is_file_change};
use crate::state::turns::normalize;
use crate::state::{Op, State};
use crate::watch::Watchers;

/// The version of what this indexer derives, stored with every session's row
/// (`sessions.indexer`). **Raise it by one in a commit that changes what a row holds for
/// the same log** (what counts as a test run, what `tests_ok` means, a new column filled
/// from the log): rows an older indexer wrote are then indexed again from their archive
/// by [`ensure`], once. 1: the test-run fixes of 2026-12-22 and 23; rows from before have
/// 0 (the column's default).
pub const INDEXER: i64 = 1;

/// Characters of a prompt kept in the turns table (the prompts table has it all).
const PROMPT_CHARS: usize = 500;

/// Rows waiting for the next flush.
#[derive(Debug, Default)]
struct Pending {
    texts: Vec<(&'static str, u32, u64, String)>,
    findings: Vec<(u32, u64, crate::model::Finding)>,
    turns: BTreeSet<u32>,
    /// The entries themselves, as they were when fed: the state keeps only the newest
    /// `MAX_ENTRIES`, too few to read them back at the flush (issue 31).
    calls: BTreeMap<String, CallEntry>,
    files: BTreeSet<String>,
    tests: BTreeSet<String>,
}

/// Indexes one session as its events arrive.
pub struct Indexer {
    session_id: String,
    state: State,
    calls: std::collections::HashMap<String, crate::model::ToolCall>,
    pending: Pending,
    meta: SessionMeta,
    size: u64,
    archive: Option<String>,
}

impl Indexer {
    /// An indexer for one session.
    pub fn new(session_id: &str) -> Self {
        Self {
            session_id: session_id.to_string(),
            state: State::default(),
            calls: std::collections::HashMap::new(),
            pending: Pending::default(),
            meta: SessionMeta::default(),
            size: 0,
            archive: None,
        }
    }

    /// Texts and findings waiting for the next flush.
    pub fn pending_rows(&self) -> usize {
        self.pending.texts.len() + self.pending.findings.len()
    }

    /// Where the session's archive is (for the sessions table).
    pub fn set_archive(&mut self, path: &Path) {
        self.archive = Some(path.to_string_lossy().into_owned());
    }

    /// Take in new events (findings included), the session's facts and the archive's size.
    pub fn feed(&mut self, events: &[Event], meta: &SessionMeta, size: u64) {
        self.meta = meta.clone();
        self.size = size;
        for e in events {
            self.texts(e);
            for delta in self.state.apply(e) {
                let Op::Upsert { key, .. } = &delta.op else {
                    continue;
                };
                let set = match delta.slice {
                    "turns" => {
                        self.pending.turns.insert(key.parse().unwrap_or(0));
                        continue;
                    }
                    "calls" => {
                        if let Some(c) = self.state.calls.get(key) {
                            self.pending.calls.insert(key.clone(), c.clone());
                        }
                        continue;
                    }
                    "files" => &mut self.pending.files,
                    "tests" => &mut self.pending.tests,
                    _ => continue,
                };
                set.insert(key.clone());
            }
        }
    }

    fn texts(&mut self, e: &Event) {
        let p = &mut self.pending;
        match &e.body {
            EventBody::UserPrompt(u) if !u.text.trim().is_empty() => {
                p.texts.push(("prompts", e.turn, e.seq, u.text.clone()))
            }
            EventBody::AssistantText(a)
                if a.r#final && !a.is_error && !a.text.trim().is_empty() =>
            {
                p.texts.push(("answers", e.turn, e.seq, a.text.clone()))
            }
            EventBody::ToolCall(c) => {
                self.calls.insert(c.id.clone(), c.clone());
                let command = c
                    .input
                    .get("command")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if c.name == "Bash" && !command.is_empty() {
                    p.texts
                        .push(("commands", e.turn, e.seq, command.to_string()));
                }
            }
            EventBody::ToolResult(r) => {
                let Some(call) = self.calls.remove(&r.tool_use_id) else {
                    return;
                };
                if !r.is_error && is_file_change(&call, Some(r)) {
                    for d in diffs_for(&call, Some(r)) {
                        p.texts.push(("paths", e.turn, e.seq, normalize(&d.path)));
                    }
                }
            }
            EventBody::Finding(f) => p.findings.push((e.turn, e.seq, f.clone())),
            _ => {}
        }
    }

    /// Write what changed, in one transaction. A write that fails (the database busy
    /// during a VACUUM or a reindex) changes nothing and keeps the rows for the next
    /// flush: they used to be dropped, and with them that chunk of the session from
    /// search (issue 31).
    pub fn flush(&mut self, conn: &Connection) -> rusqlite::Result<()> {
        let pending = std::mem::take(&mut self.pending);
        let written = self.write(conn, &pending);
        if written.is_err() {
            // nothing was fed meanwhile (`&mut self`): what was pending is all there is
            self.pending = pending;
        }
        written
    }

    fn write(&self, conn: &Connection, pending: &Pending) -> rusqlite::Result<()> {
        let tx = conn.unchecked_transaction()?;
        let sid = self.session_id.as_str();
        for (kind, turn, seq, text) in &pending.texts {
            if *kind == "prompts" || *kind == "answers" {
                tx.execute(&format!("INSERT OR REPLACE INTO {kind}(session_id, turn, seq, text) VALUES (?1, ?2, ?3, ?4)"), params![sid, turn, seq, text])?;
            }
            tx.execute(
                &format!(
                    "INSERT INTO fts_{kind}(text, session_id, turn, seq) VALUES (?1, ?2, ?3, ?4)"
                ),
                params![text, sid, turn, seq],
            )?;
        }
        for (turn, seq, f) in &pending.findings {
            tx.execute(
                "INSERT INTO findings(session_id, turn, seq, kind, level, text, detail, call_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![sid, turn, seq, word(&f.kind), word(&f.level), f.text, f.detail, f.call_id],
            )?;
        }
        self.write_turns(&tx, &pending.turns)?;
        self.write_calls(&tx, &pending.calls)?;
        self.write_files(&tx, &pending.files)?;
        self.write_tests(&tx, &pending.tests)?;
        self.write_session(&tx)?;
        tx.commit()
    }

    fn write_turns(&self, tx: &Connection, turns: &BTreeSet<u32>) -> rusqlite::Result<()> {
        for t in turns.iter().filter_map(|n| self.state.turns.get(*n)) {
            let failed = match t.tests_ok {
                Some(false) => t.tests.as_deref().and_then(first_int),
                _ => None,
            };
            let prompt: String = t.prompt.chars().take(PROMPT_CHARS).collect();
            tx.execute(
                "INSERT OR REPLACE INTO turns(session_id, turn, prompt, started, duration_ms, commands, failed, edits, tools,
                 errors, tests_ok, tests_failed, output_tokens, cost) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![self.session_id, t.turn, prompt, t.start, t.duration_ms, t.commands, t.failed, t.edits, t.tools,
                        t.errors, t.tests_ok, failed, t.output_tokens, t.cost_usd],
            )?;
        }
        Ok(())
    }

    fn write_calls(
        &self,
        tx: &Connection,
        calls: &BTreeMap<String, CallEntry>,
    ) -> rusqlite::Result<()> {
        for c in calls.values() {
            tx.execute(
                "INSERT OR REPLACE INTO calls(session_id, id, turn, seq, tool, summary, command, status, duration_ms,
                 exit_code, output_head, output_tail) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![self.session_id, c.id, c.turn, c.seq, c.name, c.summary, c.command, word(&c.status),
                        c.duration_ms, c.exit_code, c.output_head.join("\n"), c.output_tail.join("\n")],
            )?;
        }
        Ok(())
    }

    fn write_files(&self, tx: &Connection, paths: &BTreeSet<String>) -> rusqlite::Result<()> {
        for t in paths.iter().filter_map(|p| self.state.files.get(p)) {
            tx.execute(
                "INSERT OR REPLACE INTO files(session_id, path, reads, edits, by_command, created, last_turn)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![self.session_id, t.path, t.reads, t.edits, t.by_command, t.created, t.last_turn],
            )?;
            for v in &t.versions {
                tx.execute(
                    "INSERT OR REPLACE INTO file_versions(session_id, path, turn, seq, call_id, kind, added, removed, user_modified)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![self.session_id, t.path, v.turn, v.seq, v.call_id, word(&v.kind), v.added, v.removed, v.user_modified],
                )?;
            }
        }
        Ok(())
    }

    fn write_tests(&self, tx: &Connection, ids: &BTreeSet<String>) -> rusqlite::Result<()> {
        for r in self
            .state
            .tests
            .all()
            .iter()
            .filter(|r| ids.contains(&r.call_id))
        {
            tx.execute(
                "INSERT OR REPLACE INTO tests(session_id, call_id, turn, seq, framework, command, passed, failed, skipped,
                 errors, ok, failing) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![self.session_id, r.call_id, r.turn, r.seq, r.run.framework, r.command, r.run.passed, r.run.failed,
                        r.run.skipped, r.run.errors, r.ok, r.run.failing.join("\n")],
            )?;
        }
        Ok(())
    }

    fn write_session(&self, tx: &Connection) -> rusqlite::Result<()> {
        let m = &self.meta;
        let cost = self.state.cost.saved.as_ref().map(|s| s.total_usd);
        tx.execute(
            "INSERT OR REPLACE INTO sessions(id, project, title, claude_version, git_branch, started, last_update, size, turns,
             cost, archive, indexer) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![self.session_id, m.cwd, m.title, m.claude_version, m.git_branch, m.started, m.last, self.size as i64,
                    m.turns, cost, self.archive, INDEXER],
        )?;
        Ok(())
    }
}

/// A value's serde name ("danger", "ok", ...).
fn word<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s.to_lowercase(),
        _ => String::new(),
    }
}

fn first_int(text: &str) -> Option<i64> {
    let digits: String = text
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// Every event of a log, the watchers' findings included (as the follower makes them),
/// and the session's facts.
pub fn parse_with_watchers(path: &Path) -> std::io::Result<(Vec<Event>, SessionMeta)> {
    let bytes = std::fs::read(path)?;
    let mut adapter = ClaudeAdapter::new();
    let mut watchers = Watchers::default();
    let mut events = Vec::new();
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let new = adapter.feed(line);
        let cwd = adapter.meta().cwd.clone();
        let findings = watchers.feed(&new, cwd.as_deref());
        events.extend(new);
        events.extend(findings);
    }
    Ok((events, adapter.meta().clone()))
}

/// Index one archive (or log) from scratch, unless its rows are current (same size, and
/// written by this indexer or a newer one: [`INDEXER`]).
/// True when it (re)indexed. A session whose lock a recorder holds is left to that
/// recorder: its size differs from its row's between an append and the flush, and its
/// rows would go in twice (sweep 4, finding 6). The file is fed a chunk of whole lines at
/// a time, as the recorder re-reads its archive, never whole in memory.
pub fn index_file(conn: &Connection, path: &Path, session_id: &str) -> rusqlite::Result<bool> {
    use std::io::BufRead;
    let Ok(size) = std::fs::metadata(path).map(|m| m.len()) else {
        return Ok(false);
    };
    let known: Option<(i64, i64)> = conn
        .query_row(
            "SELECT size, indexer FROM sessions WHERE id = ?1",
            [session_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();
    // current: the whole file, by this indexer or a newer one (another build of the same
    // schema on this folder: its rows are not undone at every start of this one)
    if known.is_some_and(|(known, by)| known == size as i64 && by >= INDEXER) {
        return Ok(false);
    }
    if recorded(path, session_id) {
        return Ok(false);
    }
    let Ok(file) = std::fs::File::open(path) else {
        return Ok(false);
    };
    remove_session(conn, session_id)?;
    let mut adapter = ClaudeAdapter::new();
    let mut watchers = Watchers::default();
    let mut indexer = Indexer::new(session_id);
    indexer.set_archive(path);
    let mut reader = std::io::BufReader::new(file);
    let mut chunk = Vec::new();
    let mut fed: u64 = 0;
    loop {
        // a read that fails leaves the rows so far under a size that is not the file's:
        // the next run starts again
        let Ok(n) = reader.read_until(b'\n', &mut chunk) else {
            return Ok(false);
        };
        let end = n == 0;
        if !end && chunk.len() < super::archive::CHUNK {
            continue;
        }
        let mut events = Vec::new();
        for line in chunk.split_inclusive(|b| *b == b'\n') {
            let new = adapter.feed(line);
            let cwd = adapter.meta().cwd.clone();
            let findings = watchers.feed(&new, cwd.as_deref());
            events.extend(new);
            events.extend(findings);
        }
        fed += chunk.len() as u64;
        chunk.clear();
        // the file's size only with its last rows: a run cut short is not "current"
        let upto = if end {
            size
        } else {
            fed.min(size.saturating_sub(1))
        };
        indexer.feed(&events, adapter.meta(), upto);
        indexer.flush(conn)?;
        if end {
            return Ok(true);
        }
    }
}

/// A recorder holds the lock of the session archived at `path`.
fn recorded(path: &Path, session_id: &str) -> bool {
    path.parent()
        .is_some_and(|dir| super::archive::held(dir, session_id))
}

/// Index every archived session whose rows are missing or stale (the archive grew, or an
/// older indexer wrote them). Returns how many.
pub fn ensure(conn: &Connection, archive_dir: &Path) -> rusqlite::Result<usize> {
    let mut n = 0;
    for path in super::archive::archived_logs(archive_dir) {
        let id = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        n += usize::from(index_file(conn, &path, &id)?);
    }
    Ok(n)
}

/// Rebuild every archived session's rows from its archive (notes, bookmarks, layouts,
/// settings and approvals stay), but for a session being recorded. Returns how many
/// sessions were indexed.
pub fn reindex(conn: &Connection, archive_dir: &Path) -> rusqlite::Result<usize> {
    let ids: Vec<String> = {
        let mut stmt = conn.prepare("SELECT id FROM sessions")?;
        stmt.query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?
    };
    for id in ids {
        // a session being recorded keeps its rows: `ensure` leaves it to its recorder
        if !super::archive::held(archive_dir, &id) {
            remove_session(conn, &id)?;
        }
    }
    ensure(conn, archive_dir)
}
