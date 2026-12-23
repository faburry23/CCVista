//! `ccboard import-ccview`: copy what the previous tool kept under
//! `<claude dir>/ccview/` (archived sessions, notes, bookmarks, saved layouts, key
//! changes) into ccboard, after asking. The originals are left as they are.

use std::io::{BufRead, Write};
use std::path::Path;

use ccboard_core::paths::{Dirs, claude_dir, now_secs, safe_id};
use ccboard_core::protocol::hub::{ARCHIVE_DAYS, ARCHIVE_MAX_MB};
use ccboard_core::store::archive::{archived, archived_logs, session_size, set_kept};
use ccboard_core::store::db::Connection;
use ccboard_core::store::{archive_dir, db, db_path, index, layouts, notes, settings};
use serde_json::Value;

#[derive(clap::Args)]
pub struct Args {
    /// Do not ask.
    #[arg(long)]
    yes: bool,
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)?.flatten() {
        let (from, to) = (entry.path(), dst.join(entry.file_name()));
        // a link is never followed: it may name any folder, or one above this one, which
        // would be copied into itself (issue 39). `file_type` does not follow it
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(&from, &to)?;
        } else if !to.exists() {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn ask(question: &str) -> anyhow::Result<bool> {
    print!("{question} [y/N] ");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    Ok(answer.trim().eq_ignore_ascii_case("y"))
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let old = claude_dir().join("ccview");
    let old_archive = old.join("archive");
    // a log whose name is not a session's id is no session: `..jsonl` would be the
    // session `.`, whose folder is the old archive itself, copied whole
    let (logs, skipped): (Vec<_>, Vec<_>) = archived_logs(&old_archive)
        .into_iter()
        .partition(|l| safe_id(&stem(l)));
    let size: u64 = logs
        .iter()
        .map(|l| session_size(&old_archive, &stem(l)))
        .sum();
    if logs.is_empty() && !old.join("layouts").is_dir() && !old.join("keys.json").exists() {
        println!("Nothing to import under {}.", old.display());
        return Ok(1);
    }
    let question = format!(
        "Copy {} archived sessions ({:.1} MB), notes, bookmarks, layouts and keys from {}?",
        logs.len(),
        size as f64 / 1e6,
        old.display()
    );
    let dirs = Dirs::from_env();
    let archive = archive_dir(&dirs.app);
    // the sessions it brings in (ccboard's archive has no log of theirs yet) that the
    // retention would remove at its next sweep for their age: said, and marked to keep
    // (the fourth sweep, 4; the owner's choice of 2026-12-22)
    let new: Vec<String> = logs
        .iter()
        .map(|l| stem(l))
        .filter(|id| !archive.join(format!("{id}.jsonl")).exists())
        .collect();
    if !skipped.is_empty() {
        let (logs, are, name) = match skipped.len() {
            1 => ("log", "is", "its name is"),
            _ => ("logs", "are", "their names are"),
        };
        println!(
            "{} {logs} {are} skipped: {name} not a session's id.",
            skipped.len()
        );
    }
    let days = retention_days(&dirs.app);
    let old_ones = older_than(&old_archive, &new, days, now_secs());
    if let Some(days) = days.filter(|_| !old_ones.is_empty()) {
        let (are, they, them) = match old_ones.len() {
            1 => ("is", "it is", "it"),
            _ => ("are", "they are", "them"),
        };
        println!(
            "{} of them {are} older than {days} days: {they} marked to keep, so the retention leaves {them}.",
            old_ones.len()
        );
    }
    // what it brings in against the size limit, in the retention's unit
    let brought: u64 = new.iter().map(|id| session_size(&old_archive, id)).sum();
    if let Some(mb) = limit(&dirs.app, "archive_max_mb", ARCHIVE_MAX_MB)
        .filter(|mb| brought as f64 > mb * 1024.0 * 1024.0)
    {
        println!(
            "The sessions it brings in are larger than the archive's size limit of {mb} MB: those marked to keep do not count toward it; of the others, the retention removes the oldest until the archive is under it."
        );
    }
    if !args.yes && !ask(&question)? {
        println!("Nothing changed.");
        return Ok(0);
    }
    let conn = db::open(&db_path(&dirs.app))?;
    for log in &logs {
        let id = stem(log);
        for name in [format!("{id}.jsonl"), format!("{id}.meta.json")] {
            let (from, to) = (old_archive.join(&name), archive.join(&name));
            if from.exists() && !to.exists() {
                std::fs::create_dir_all(&archive)?;
                std::fs::copy(&from, &to)?;
            }
        }
        // the session's folder itself, when it is a folder and not a link to one
        let real_dir = std::fs::symlink_metadata(old_archive.join(&id)).is_ok_and(|m| m.is_dir());
        if real_dir {
            copy_tree(&old_archive.join(&id), &archive.join(&id))?;
        }
        // marked with its files, not after them all: a copy that fails further on
        // leaves it in the archive, and the next run no longer brings it in
        if old_ones.contains(&id) {
            set_kept(&archive, &id, true)?;
        }
        import_notes(&conn, &old_archive, &id)?;
    }
    import_layouts(&conn, &old.join("layouts"))?;
    import_keys(&conn, &old.join("keys.json"))?;
    let indexed = index::ensure(&conn, &archive)?;
    println!(
        "Imported {} sessions ({indexed} indexed), notes, bookmarks, layouts and keys.",
        logs.len()
    );
    Ok(0)
}

/// The retention's days: the stored `archive_days`, the default when it is not set, None
/// for no limit (0 or less), as the hub reads it for its sweep.
fn retention_days(app: &Path) -> Option<f64> {
    limit(app, "archive_days", ARCHIVE_DAYS)
}

/// A retention limit as the hub reads it for its sweep: the stored value, `default` when
/// it is not set, None for no limit (0 or less). A database that is not there is not
/// made: a refused import changes nothing.
fn limit(app: &Path, key: &str, default: f64) -> Option<f64> {
    let path = db_path(app);
    let stored = path
        .exists()
        .then(|| db::open(&path).ok())
        .flatten()
        .and_then(|conn| settings::get_all(&conn).ok())
        .and_then(|values| values.get(key).and_then(Value::as_f64));
    let limit = stored.unwrap_or(default);
    (limit > 0.0).then_some(limit)
}

/// Of the sessions `ids` in `dir`, those the retention would remove for their age at
/// `now`: last updated (the meta's `last_update`, else the log's time, as the retention
/// judges it) more than `days` ago. None when there is no limit.
fn older_than(dir: &Path, ids: &[String], days: Option<f64>, now: f64) -> Vec<String> {
    let Some(days) = days else {
        return Vec::new();
    };
    archived(dir)
        .into_iter()
        .filter(|a| ids.contains(&a.session_id) && now - a.updated > days * 86_400.0)
        .map(|a| a.session_id)
        .collect()
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn import_notes(conn: &Connection, dir: &Path, id: &str) -> anyhow::Result<()> {
    if let Ok(text) = std::fs::read_to_string(dir.join(format!("{id}.notes.md")))
        && notes::notes_get(conn, id)?.is_empty()
    {
        notes::notes_set(conn, id, text.trim())?;
    }
    let Ok(bytes) = std::fs::read(dir.join(format!("{id}.marks.json"))) else {
        return Ok(());
    };
    let marks: Vec<Value> = serde_json::from_slice(&bytes).unwrap_or_default();
    let known: Vec<(i64, Option<i64>)> = notes::marks(conn, id)?
        .iter()
        .map(|m| (m.turn, m.line))
        .collect();
    for m in marks {
        let Some(turn) = m.get("turn").and_then(Value::as_i64) else {
            continue;
        };
        let line = m.get("line").and_then(Value::as_i64);
        if !known.contains(&(turn, line)) {
            notes::toggle_mark(
                conn,
                id,
                turn,
                line,
                m.get("label").and_then(Value::as_str).unwrap_or(""),
            )?;
        }
    }
    Ok(())
}

fn import_layouts(conn: &Connection, dir: &Path) -> anyhow::Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for path in entries.flatten().map(|e| e.path()) {
        let name = stem(&path);
        // saved layouts are <name>.json; <time>-<pid>.json files were run state
        let run_state = name.split('-').count() == 2
            && name
                .split('-')
                .all(|p| p.chars().all(|c| c.is_ascii_digit()));
        if path.extension().is_none_or(|e| e != "json")
            || run_state
            || layouts::get(conn, &name)?.is_some()
        {
            continue;
        }
        if let Ok(tree) = serde_json::from_slice::<Value>(&std::fs::read(&path)?) {
            layouts::put(conn, &name, &tree)?;
        }
    }
    Ok(())
}

fn import_keys(conn: &Connection, path: &Path) -> anyhow::Result<()> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(());
    };
    let Ok(keys @ Value::Object(_)) = serde_json::from_slice::<Value>(&bytes) else {
        return Ok(());
    };
    if settings::get_all(conn)?.contains_key("keys") {
        return Ok(());
    }
    settings::put(conn, &[("keys".to_string(), keys)].into())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::older_than;

    #[test]
    fn a_session_is_old_when_its_last_update_is_more_than_the_days_ago() {
        let dir = std::env::temp_dir().join(format!("ccboard-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // 2026-01-01 00:00 UTC, and the sessions' last lines 91, 89 and 91 days before
        let now = 1_767_225_600.0;
        for (id, last) in [
            ("a", "2025-10-02T00:00:00.000Z"),
            ("b", "2025-10-04T00:00:00.000Z"),
            ("c", "2025-10-02T00:00:00.000Z"),
        ] {
            std::fs::write(dir.join(format!("{id}.jsonl")), "").unwrap();
            let meta = format!(r#"{{"last_update": "{last}"}}"#);
            std::fs::write(dir.join(format!("{id}.meta.json")), meta).unwrap();
        }
        let ids = ["a".to_string(), "b".to_string()];
        assert_eq!(older_than(&dir, &ids, Some(90.0), now), ["a"]);
        assert_eq!(older_than(&dir, &ids, Some(88.0), now), ["a", "b"]);
        assert_eq!(older_than(&dir, &ids, Some(92.0), now), [""; 0]);
        assert_eq!(older_than(&dir, &ids, None, now), [""; 0], "no limit");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
