//! A data folder written by a newer ccboard: every command that opens its database says
//! so and what to do, and the hook stays silent (the architecture review of 2026-12-23,
//! change 1).

use std::path::{Path, PathBuf};
use std::time::Duration;

use assert_cmd::Command;
use ccboard_core::store::db;

/// Claude Code's and ccboard's folders under a fresh temporary folder (as `cli.rs`).
struct Env {
    root: PathBuf,
}

impl Env {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("ccboard-ver-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["claude/projects", "claude/sessions", "app/archive", "work"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let root = ccboard_core::paths::canonical(&root).unwrap();
        Self { root }
    }

    fn db(&self) -> PathBuf {
        self.root.join("app").join("ccboard.sqlite")
    }

    fn cmd(&self) -> Command {
        let mut cmd = Command::cargo_bin("ccboard").unwrap();
        cmd.env("CLAUDE_CONFIG_DIR", self.root.join("claude"))
            .env("CCBOARD_DIR", self.root.join("app"))
            .env("HOME", &self.root)
            .env_remove("CCBOARD_DEBUG")
            .current_dir(self.root.join("work"))
            .timeout(Duration::from_secs(20));
        cmd
    }

    /// The database, as a ccboard one schema ahead of this one left it.
    fn written_by_a_newer_ccboard(&self) {
        let conn = db::open(&self.db()).unwrap();
        ccboard_core::store::notes::notes_set(&conn, "previous", "keep these").unwrap();
        conn.execute(
            "INSERT INTO schema_version(version) VALUES (?1)",
            [db::SCHEMA_VERSION + 1],
        )
        .unwrap();
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn encode(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

fn sentence() -> String {
    format!(
        "this data folder was written by a newer ccboard (schema {}; this one knows {}): \
         update ccboard, or point CCBOARD_DIR at another folder",
        db::SCHEMA_VERSION + 1,
        db::SCHEMA_VERSION
    )
}

#[test]
fn every_command_that_opens_a_newer_database_says_so_and_fails() {
    let env = Env::new();
    env.written_by_a_newer_ccboard();
    let commands: [&[&str]; 9] = [
        &["sessions"],
        &["grep", "x"],
        &["stats"],
        &["history", "src/a.rs"],
        &["reindex"],
        &["clean", "--archive-days", "30"],
        &["query", "SELECT 1"],
        &["config", "export", "out.json"],
        // it ran on, with no settings, no notes and no index, and said nothing
        &["serve", "--port", "0"],
    ];
    for args in commands {
        let out = env.cmd().args(args).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {err}");
        assert!(err.contains(&sentence()), "{args:?}: {err}");
    }
}

#[test]
fn the_hook_on_a_newer_database_is_silent_exits_0_and_writes_nothing() {
    let env = Env::new();
    env.written_by_a_newer_ccboard();
    let logs = env
        .root
        .join("claude/projects")
        .join(encode(&env.root.join("work")));
    std::fs::create_dir_all(&logs).unwrap();
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/mixed.jsonl");
    std::fs::write(logs.join("previous.jsonl"), std::fs::read(fixture).unwrap()).unwrap();
    let payload = serde_json::json!({
        "session_id": "next", "transcript_path": logs.join("next.jsonl"),
        "cwd": env.root.join("work"), "hook_event_name": "SessionStart", "source": "clear",
    });
    let out = env
        .cmd()
        .arg("hook")
        .write_stdin(payload.to_string())
        .output()
        .unwrap();
    assert_eq!(
        (out.status.code(), out.stdout.len(), out.stderr.len()),
        (Some(0), 0, 0),
        "the hook exits 0 and prints nothing"
    );
    // read as the file is, past the refusal: the notes were not carried into it
    let conn = db::Connection::open(env.db()).unwrap();
    let carried: i64 = conn
        .query_row(
            "SELECT count(*) FROM notes WHERE session_id = 'next'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(carried, 0, "the hook wrote to a database it does not know");
}
