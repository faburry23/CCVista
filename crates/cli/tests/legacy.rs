//! The data kept under the app's old name, ccboard, through the real command: its own
//! home folder, never the user's. Unix only: on Windows the data folder comes from the
//! system, not from `HOME`.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use ccvista_core::store::{db, db_path, owner, settings};

struct Home(PathBuf);

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Home {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("ccvista-home-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let home = Self(root);
        // what the old app left: a database with a setting in it
        let old = home.data("ccboard");
        std::fs::create_dir_all(&old).unwrap();
        let conn = db::open(&old.join("ccboard.sqlite")).unwrap();
        settings::put(&conn, &[("theme".into(), "dark".into())].into()).unwrap();
        home
    }

    fn data(&self, name: &str) -> PathBuf {
        let base = if cfg!(target_os = "macos") {
            "Library/Application Support"
        } else {
            ".local/share"
        };
        self.0.join(base).join(name)
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("ccvista"));
        cmd.env("HOME", &self.0)
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env_remove("CCVISTA_DIR")
            .env_remove("CCVISTA_DEBUG")
            .env_remove("XDG_DATA_HOME")
            .stdin(Stdio::null());
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }
}

fn theme(app: &Path) -> Option<serde_json::Value> {
    let conn = db::open(&db_path(app)).unwrap();
    settings::get_all(&conn).unwrap().remove("theme")
}

#[test]
fn the_first_command_moves_the_old_data_and_the_next_says_nothing() {
    let home = Home::new("moves");
    let first = home.run(&["sessions"]);
    let said = String::from_utf8_lossy(&first.stderr).into_owned();
    assert!(
        said.contains("ccboard's data folder is CCVista's now"),
        "{said}"
    );
    assert!(!home.data("ccboard").exists());
    assert_eq!(theme(&home.data("ccvista")), Some("dark".into()));
    let next = home.run(&["sessions"]);
    assert!(!String::from_utf8_lossy(&next.stderr).contains("ccboard"));
}

#[test]
fn while_ccboard_runs_the_command_stops_and_the_hook_makes_no_folder() {
    let home = Home::new("runs");
    let owner::Take::Held(lock) = owner::take(&home.data("ccboard")) else {
        panic!("the lock is free");
    };
    let refused = home.run(&["sessions"]);
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert_eq!(refused.status.code(), Some(1), "{said}");
    assert!(said.contains("is still running"), "{said}");
    // a command that uses no data folder still answers, and opens no log in it
    let shown = home
        .command()
        .args(["init", "--print"])
        .env("CCVISTA_DEBUG", "1")
        .output()
        .unwrap();
    assert!(shown.status.success());
    // the hook, as Claude Code runs it
    let payload = home.0.join("payload.json");
    let start = serde_json::json!({
        "hook_event_name": "SessionStart", "session_id": "made-up",
        "transcript_path": "/made/up/made-up.jsonl", "cwd": "/made/up"
    });
    std::fs::write(&payload, start.to_string()).unwrap();
    let hook = || {
        let mut cmd = home.command();
        cmd.arg("hook")
            .stdin(std::fs::File::open(&payload).unwrap());
        assert!(cmd.status().unwrap().success());
    };
    hook();
    assert!(!home.data("ccvista").exists(), "nothing hides the old data");
    drop(lock);
    // ccboard quit: the data moves, and the hook writes again
    home.run(&["sessions"]);
    assert_eq!(theme(&home.data("ccvista")), Some("dark".into()));
    hook();
    assert!(home.data("ccvista").join("sessions/made-up.json").is_file());
}
