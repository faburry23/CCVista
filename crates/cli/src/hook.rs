//! `ccvista hook`: what Claude Code runs on SessionStart, Notification, Stop and SessionEnd
//! (PLAN 7.8). It reads JSON on stdin and always exits 0. On SessionStart it writes a
//! pointer file (which log the new session uses). On Notification and Stop it touches the
//! wake file, and writes a pointer marked `late` when the session has none (it started
//! before the hook); an existing pointer is never rewritten there, as its mtime is read as
//! the session's start. On SessionEnd it writes `sessions/<id>.ended` and touches the wake
//! file. It prints nothing, except, with the opt-in `--carry-over`, the previous session's
//! open to-dos on a fresh start or `/clear`: Claude Code adds that text to Claude's
//! context, and it is the only thing CCVista ever hands to Claude.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use ccvista_core::adapter::claude::last_todos_in_log;
use ccvista_core::follow::locator::encode_project;
use ccvista_core::model::{TodoSource, TodoUpdate};
use ccvista_core::paths::{Dirs, mtime, now_secs};
use ccvista_core::store::archive::write_atomic;
use ccvista_core::store::{archive_dir, db, db_path, notes};
use serde_json::{Value, json};

/// The events that wake the board (and give a session started before the hook a pointer).
pub const WAKE_EVENTS: [&str; 2] = ["Notification", "Stop"];

#[derive(clap::Args)]
#[command(hide = true)] // Claude Code runs it, not a user: not in `ccvista --help`
pub struct Args {
    /// On a fresh start or /clear, give Claude the previous session's open to-dos.
    #[arg(long)]
    carry_over: bool,
}

pub fn run(args: &Args) -> u8 {
    let mut input = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input);
    let Ok(payload) = serde_json::from_slice::<Value>(&input) else {
        return 0;
    };
    if !payload.is_object() {
        return 0;
    }
    // the old app's data is not moved here yet: a folder made now would hide it
    if ccvista_core::legacy::waiting() {
        return 0;
    }
    let dirs = Dirs::from_env();
    let event = payload
        .get("hook_event_name")
        .and_then(Value::as_str)
        .unwrap_or("");
    if WAKE_EVENTS.contains(&event) {
        wake(&dirs);
        record_late(&dirs, &payload);
        return 0;
    }
    if event == "SessionEnd" {
        mark_ended(&dirs, &payload);
        wake(&dirs);
        return 0;
    }
    // any other event is not a start: nothing is written for it (changes.md B18,
    // 2026-12-11: an unknown or missing name was taken as a SessionStart)
    if event != "SessionStart" {
        return 0;
    }
    if record(&dirs, &payload) {
        let text = carry_over(&dirs, &payload, args.carry_over);
        if args.carry_over && !text.is_empty() {
            println!("{text}");
        }
    }
    0
}

fn wake(dirs: &Dirs) {
    let _ = ccvista_core::paths::make_app_dir(&dirs.app);
    let _ = write_atomic(
        &dirs.app.join("wake"),
        format!("{}\n", now_secs()).as_bytes(),
    );
}

/// A payload's text field, when present and not empty.
fn text<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
}

/// The main session a payload names: its id (`session_id`, else the log's name), never a
/// subagent's, and never an id that is a path out of the sessions folder (review SYS-16):
/// the same check as for an archived session's id (issue 39).
fn session_id(payload: &Value) -> Option<String> {
    if text(payload, "agent_id").is_some() {
        return None; // a subagent's event: keep following the main session
    }
    let id = text(payload, "session_id")
        .map(str::to_string)
        .or_else(|| text(payload, "transcript_path").map(|t| stem(Path::new(t))))?;
    ccvista_core::paths::safe_id(&id).then_some(id)
}

/// The pointer a payload gives: its id and the file's JSON; None without a log and a
/// folder, for a subagent or for a bad id.
fn pointer(payload: &Value) -> Option<(String, Value)> {
    let (transcript, cwd) = (text(payload, "transcript_path")?, text(payload, "cwd")?);
    let id = session_id(payload)?;
    let pointer = json!({"transcript_path": transcript, "session_id": id, "cwd": cwd, "source": text(payload, "source"), "time": now_secs()});
    Some((id, pointer))
}

/// Write the pointer file for a starting session, and take away an ended mark for it (a
/// resume); false for a subagent or bad input.
pub fn record(dirs: &Dirs, payload: &Value) -> bool {
    let Some((id, pointer)) = pointer(payload) else {
        return false;
    };
    let dir = dirs.app.join("sessions");
    let _ = std::fs::remove_file(dir.join(format!("{id}.ended")));
    let _ = ccvista_core::paths::make_app_dir(&dirs.app);
    std::fs::create_dir_all(&dir).is_ok()
        && write_atomic(
            &dir.join(format!("{id}.json")),
            pointer.to_string().as_bytes(),
        )
        .is_ok()
}

/// On Notification and Stop: a pointer marked `late` for a session that has none (it
/// started before the hook was installed). An existing pointer is left as it is: its mtime
/// is the session's start, and a rewrite at every turn would make it look new.
fn record_late(dirs: &Dirs, payload: &Value) {
    let Some((id, mut pointer)) = pointer(payload) else {
        return;
    };
    let dir = dirs.app.join("sessions");
    let path = dir.join(format!("{id}.json"));
    if path.exists() {
        return;
    }
    pointer["late"] = json!(true);
    if let Some(p) = pointer.as_object_mut() {
        p.shift_remove("source");
    }
    let _ = ccvista_core::paths::make_app_dir(&dirs.app);
    let _ = std::fs::create_dir_all(&dir);
    let _ = write_atomic(&path, pointer.to_string().as_bytes());
}

/// On SessionEnd: `sessions/<id>.ended`, holding the time and the processes above the
/// hook, one of them the Claude Code process that ended: a session resumed in a second
/// process ends there only (owner's note 29). The pointer is not touched.
fn mark_ended(dirs: &Dirs, payload: &Value) {
    let Some(id) = session_id(payload) else {
        return;
    };
    let dir = dirs.app.join("sessions");
    let _ = ccvista_core::paths::make_app_dir(&dirs.app);
    let _ = std::fs::create_dir_all(&dir);
    let pids = ccvista_core::follow::status::ancestors(ANCESTORS);
    let mark = json!({"time": now_secs(), "pids": pids});
    let _ = write_atomic(
        &dir.join(format!("{id}.ended")),
        mark.to_string().as_bytes(),
    );
}

/// How many processes above the hook its ended mark names: Claude Code, perhaps a shell
/// between, and a margin.
const ANCESTORS: usize = 4;

fn stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The newest other session log of this project (the archived copy when it is longer).
fn previous_session(dirs: &Dirs, cwd: &str, exclude: &str) -> Option<PathBuf> {
    let folder = dirs
        .claude
        .join("projects")
        .join(encode_project(Path::new(cwd)));
    let logs = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path());
    let logs = logs.filter(|p| p.extension().is_some_and(|x| x == "jsonl") && stem(p) != exclude);
    let newest = logs.max_by(|a, b| mtime(a).total_cmp(&mtime(b)))?;
    let archived = archive_dir(&dirs.app).join(newest.file_name()?);
    let len = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    Some(if archived.exists() && len(&archived) >= len(&newest) {
        archived
    } else {
        newest
    })
}

/// On a fresh start or /clear: copy the previous session's notes to the new session and,
/// with `todos` (`--carry-over`), return its open to-dos as text. The log is read only
/// then (review SYS-17).
pub fn carry_over(dirs: &Dirs, payload: &Value, todos: bool) -> String {
    let s = |k: &str| payload.get(k).and_then(Value::as_str);
    if !matches!(s("source"), Some("clear" | "startup")) || s("agent_id").is_some() {
        return String::new();
    }
    let (Some(cwd), Some(new_id)) = (s("cwd"), s("session_id")) else {
        return String::new();
    };
    let Some(prev) = previous_session(dirs, cwd, new_id) else {
        return String::new();
    };
    let prev_id = stem(&prev);
    copy_notes(dirs, &prev_id, new_id);
    if !todos {
        return String::new();
    }
    let Ok(mut log) = std::fs::File::open(&prev) else {
        return String::new();
    };
    // only the lines that can make a to-do list are parsed (review.md B.8)
    let Ok((last, last_time)) = last_todos(&mut log, TODO_BLOCK, TODO_TAIL) else {
        return String::new();
    };
    let open: Vec<_> = last
        .map(|u| u.items)
        .unwrap_or_default()
        .into_iter()
        .filter(|i| i.status != "completed")
        .collect();
    if open.is_empty() {
        return String::new();
    }
    let when: String = last_time.unwrap_or_default().chars().take(10).collect();
    let short: String = prev_id.chars().take(8).collect();
    let mut out = vec![format!(
        "Open to-dos carried over by CCVista from the previous session in this folder ({short}, {when}). Recreate them with TaskCreate (same subjects and priorities, in_progress ones as pending) before other work, and keep TODO.md in sync:"
    )];
    for i in open {
        let priority = i
            .priority
            .map(|p| format!(" (priority {p})"))
            .unwrap_or_default();
        out.push(format!("- [{}] {}{priority}", i.status, i.subject));
    }
    out.join("\n")
}

/// The first block read from the end of the previous log; each next read doubles what
/// is held.
const TODO_BLOCK: u64 = 1024 * 1024;
/// The most of the previous log read, from its end: a list the task tools made further
/// back than this is carried without the items made there, or not at all.
const TODO_TAIL: u64 = 64 * 1024 * 1024;

/// The last to-do list of a log and the log's last time, read from the log's end in
/// blocks (the first of `block` bytes), `most` bytes at the most: the whole log was read
/// at every start, 228 MB of it for a long session (sweep 4, finding 10). The reading
/// stops at a whole list (`TodoWrite`'s, or one carried over): nothing before it changes
/// it. The task tools build theirs from every create and update, so for such a list the
/// reading goes on to the log's start, or to `most`.
fn last_todos<R: Read + Seek>(
    log: &mut R,
    block: u64,
    most: u64,
) -> std::io::Result<(Option<TodoUpdate>, Option<String>)> {
    let len = log.seek(SeekFrom::End(0))?;
    let floor = len.saturating_sub(most);
    let mut start = len;
    let mut tail: Vec<u8> = Vec::new();
    loop {
        let grow = (tail.len() as u64).max(block).max(1);
        let from = start.saturating_sub(grow).max(floor);
        let mut bytes = vec![0; (start - from) as usize];
        log.seek(SeekFrom::Start(from))?;
        log.read_exact(&mut bytes)?;
        bytes.extend_from_slice(&tail);
        (tail, start) = (bytes, from);
        // whole lines only: the first, cut by the block, waits for the next read
        let lines = match tail.iter().position(|b| *b == b'\n') {
            _ if start == 0 => &tail[..],
            Some(newline) => &tail[newline + 1..],
            None => &[],
        };
        let (last, time) = last_todos_in_log(lines);
        let whole = last
            .as_ref()
            .is_some_and(|u| u.carried || u.source == TodoSource::TodoWrite);
        if whole || start == floor {
            return Ok((last, time));
        }
    }
}

/// Notes without the "carried over" line they begin with, when they were themselves
/// carried over: every session added one more (sweep 4, finding 10).
fn without_carried_line(notes: &str) -> &str {
    let notes = notes.trim();
    let (first, rest) = notes.split_once('\n').unwrap_or((notes, ""));
    let first = first.trim_end();
    if first.starts_with("<!-- carried over from session ") && first.ends_with("-->") {
        rest.trim_start()
    } else {
        notes
    }
}

fn copy_notes(dirs: &Dirs, from: &str, to: &str) {
    let path = db_path(&dirs.app);
    if !path.exists() {
        return;
    }
    // the app may be writing: wait a little, never Claude Code's whole hook timeout
    let Ok(conn) = db::open_waiting(&path, std::time::Duration::from_millis(200)) else {
        return;
    };
    let text = notes::notes_get(&conn, from).unwrap_or_default();
    let text = without_carried_line(&text);
    if text.is_empty() || !notes::notes_get(&conn, to).unwrap_or_default().is_empty() {
        return;
    }
    let short: String = from.chars().take(8).collect();
    let _ = notes::notes_set(
        &conn,
        to,
        &format!("<!-- carried over from session {short} -->\n\n{text}\n"),
    );
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read, Seek, SeekFrom};

    use ccvista_core::adapter::claude::last_todos_in_log;

    use super::last_todos;

    /// A log that counts the bytes read from it.
    struct Counted {
        log: Cursor<Vec<u8>>,
        read: u64,
    }

    impl Read for Counted {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.log.read(buf)?;
            self.read += n as u64;
            Ok(n)
        }
    }

    impl Seek for Counted {
        fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
            self.log.seek(to)
        }
    }

    fn counted(data: &[u8]) -> Counted {
        Counted {
            log: Cursor::new(data.to_vec()),
            read: 0,
        }
    }

    fn fixture(name: &str) -> Vec<u8> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
        std::fs::read(dir.join(name)).unwrap()
    }

    /// Log lines with no to-do in them, `bytes` or a little more.
    fn padding(bytes: usize) -> Vec<u8> {
        let line = serde_json::json!({"type": "user", "timestamp": "2026-11-24T09:00:00.000Z",
            "message": {"content": [{"type": "tool_result", "tool_use_id": "other", "content": "x".repeat(10_000)}]}});
        let line = format!("{line}\n");
        line.repeat(bytes / line.len() + 1).into_bytes()
    }

    const KIB: u64 = 1024;

    #[test]
    fn a_whole_list_is_found_from_the_end_of_the_log() {
        // sweep 4, finding 10: the whole previous log was read at every start
        let mut data = padding(4 * 1024 * 1024);
        data.extend(fixture("todowrite.jsonl"));
        data.extend(padding(100_000));
        let mut log = counted(&data);
        let got = last_todos(&mut log, 64 * KIB, u64::MAX).unwrap();
        assert!(got.0.as_ref().is_some_and(|u| !u.items.is_empty()));
        assert_eq!(got, last_todos_in_log(&data), "as the whole log says");
        assert!(
            log.read < data.len() as u64 / 4,
            "{} bytes read of {}",
            log.read,
            data.len()
        );
    }

    #[test]
    fn the_task_tools_list_is_read_back_to_its_first_line() {
        // the task tools build the list from every create and update: stopping at the
        // last of them would lose items
        let mut data = fixture("tasks.jsonl");
        data.extend(padding(1024 * 1024));
        let mut log = counted(&data);
        let got = last_todos(&mut log, 64 * KIB, u64::MAX).unwrap();
        assert!(got.0.as_ref().is_some_and(|u| u.items.len() > 1));
        assert_eq!(got, last_todos_in_log(&data), "as the whole log says");
    }

    #[test]
    fn no_more_than_the_cap_is_read() {
        let mut data = fixture("tasks.jsonl");
        data.extend(padding(1024 * 1024));
        let mut log = counted(&data);
        let (last, time) = last_todos(&mut log, 64 * KIB, 256 * KIB).unwrap();
        assert!(log.read <= 256 * KIB, "{} bytes read", log.read);
        // what the cap costs: a list made further back than the cap is not carried
        assert_eq!(last, None);
        assert!(time.is_some(), "the log's last time is in its last lines");
    }

    #[test]
    fn a_log_shorter_than_a_block_and_an_empty_one() {
        let data = fixture("todowrite.jsonl");
        let got = last_todos(&mut counted(&data), 1024 * KIB, u64::MAX).unwrap();
        assert_eq!(got, last_todos_in_log(&data));
        assert_eq!(
            last_todos(&mut counted(b""), 64 * KIB, u64::MAX).unwrap(),
            (None, None)
        );
    }
}
