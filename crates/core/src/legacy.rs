//! The app's old name. It was called `ccboard` until 2026-12-24; what it kept in its own
//! data folder is moved to CCVista's, once, by the first start that finds it.
//!
//! The move is a rename of the folder, so nothing is copied and nothing is half there.
//! Before it, the files inside that carry the old name are renamed; a step that fails is
//! undone. Until the old data is moved nothing may be written in the new folder: a start
//! that made it would hide the old data for good. So the callers stop on
//! [`Adopt::Running`] and [`Adopt::Failed`], and the hook does nothing ([`waiting`]).

use std::path::{Path, PathBuf};

/// The old name: of the command, the data folder and the settings file's key.
pub const NAME: &str = "ccboard";

/// The database under the old name: what tells the old app's data folder from a folder
/// another program of that name made.
const OLD_DB: &str = "ccboard.sqlite";
const NEW_DB: &str = "ccvista.sqlite";
/// SQLite's own files beside a database, after its name.
const DB_PARTS: [&str; 4] = ["-wal", "-shm", "-journal", ""];
/// An installed pane's record, under the old name.
const OLD_INSTALL: &str = "ccboard-install.json";
/// In the new folder: that old data was left where it is has been said.
const TOLD: &str = "old-data-told";

/// What a start found of the old app's data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adopt {
    /// No old data (or the data folder was named by `CCVISTA_DIR`).
    Nothing,
    /// The old folder is this app's now.
    Moved,
    /// The old app still runs on its folder: nothing was touched.
    Running,
    /// Both folders hold data: nothing was touched, this app uses its own. The old one.
    Both(PathBuf),
    /// The move failed and was undone; why.
    Failed(String),
}

impl Adopt {
    /// Why this app must not start now, in words for the user.
    pub fn blocked(&self) -> Option<String> {
        match self {
            Self::Running => Some(
                "ccboard, this app's old name, is still running. Quit it (its menu bar icon → Quit), then open CCVista again: your recordings, notes and settings move over then. Nothing was changed."
                    .into(),
            ),
            Self::Failed(why) => Some(format!(
                "The data of ccboard, this app's old name, could not be moved to CCVista's folder: {why}. Nothing was changed."
            )),
            _ => None,
        }
    }
}

/// The old and the new data folder. None when the folder is named by `CCVISTA_DIR`, or
/// the system knows no data folder.
fn folders() -> Option<(PathBuf, PathBuf)> {
    if std::env::var_os("CCVISTA_DIR").is_some_and(|d| !d.is_empty()) {
        return None;
    }
    let dir =
        |name| directories::ProjectDirs::from("", "", name).map(|d| d.data_dir().to_path_buf());
    Some((dir(NAME)?, dir("ccvista")?))
}

/// Move the old app's data folder to this app's place, when there is one to move.
pub fn adopt() -> Adopt {
    folders().map_or(Adopt::Nothing, |(old, new)| adopt_from(&old, &new))
}

/// Old data waits to be moved: nothing may make the new folder yet. A few `stat`s, for
/// the hook, which must be fast.
pub fn waiting() -> bool {
    folders().is_some_and(|(old, new)| holds_data(&old) && !in_use(&new))
}

/// The folder is the old app's, with something to keep. The new database's name counts:
/// a move that was cut short may have renamed it already.
fn holds_data(old: &Path) -> bool {
    old.join(OLD_DB).is_file() || old.join(NEW_DB).is_file()
}

/// The folder is there and holds anything (or cannot be read: then it is not ours to
/// replace).
fn in_use(new: &Path) -> bool {
    match std::fs::read_dir(new) {
        Ok(mut entries) => entries.next().is_some(),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// The old app runs on its folder: it holds the folder's lock, or (0.2.0-rc.1 and
/// before, which had none) its `server.json` names a process of that name.
fn running(old: &Path) -> bool {
    crate::store::owner::alive(old)
        || std::fs::read(old.join("server.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| v.get("pid")?.as_u64())
            .is_some_and(|pid| process_named(pid as u32, NAME))
}

/// The process `pid` runs and its name starts with `name`.
fn process_named(pid: u32, name: &str) -> bool {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
    let pid = Pid::from_u32(pid);
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    system
        .process(pid)
        .is_some_and(|p| p.name().to_string_lossy().starts_with(name))
}

/// [`adopt`], for these two folders.
pub fn adopt_from(old: &Path, new: &Path) -> Adopt {
    if !holds_data(old) {
        return Adopt::Nothing;
    }
    if in_use(new) {
        return Adopt::Both(old.to_path_buf());
    }
    if running(old) {
        return Adopt::Running;
    }
    let mut done: Vec<(PathBuf, PathBuf)> = Vec::new();
    match move_all(old, new, &mut done) {
        Ok(()) => Adopt::Moved,
        Err(e) => {
            for (from, to) in done.iter().rev() {
                let _ = std::fs::rename(to, from);
            }
            Adopt::Failed(e.to_string())
        }
    }
}

/// Rename the files that carry the old name, then the folder; each rename made is added
/// to `done`. One made by an earlier try that was cut short is passed over.
fn move_all(old: &Path, new: &Path, done: &mut Vec<(PathBuf, PathBuf)>) -> std::io::Result<()> {
    let mut rename = |from: PathBuf, to: PathBuf| -> std::io::Result<()> {
        if from.exists() && !to.exists() {
            std::fs::rename(&from, &to)?;
            done.push((from, to));
        }
        Ok(())
    };
    if let Ok(panes) = std::fs::read_dir(old.join("panes")) {
        for pane in panes.flatten() {
            let pane = pane.path();
            rename(pane.join(OLD_INSTALL), pane.join(crate::panes::INSTALL))?;
        }
    }
    for part in DB_PARTS {
        rename(
            old.join(format!("{OLD_DB}{part}")),
            old.join(format!("{NEW_DB}{part}")),
        )?;
    }
    // an empty folder in the way goes; `remove_dir` takes no other
    match std::fs::remove_dir(new) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    if let Some(above) = new.parent() {
        std::fs::create_dir_all(above)?;
    }
    std::fs::rename(old, new)
}

/// Whether to say that old data was left in its folder: true the first time only.
pub fn tell_once(app: &Path) -> bool {
    let mark = app.join(TOLD);
    !mark.exists() && std::fs::write(mark, b"").is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A folder of its own for a test, with the old app's data in `ccboard`.
    fn old_data(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("ccvista-legacy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (old, new) = (root.join("ccboard"), root.join("ccvista"));
        fs::create_dir_all(old.join("archive")).unwrap();
        fs::create_dir_all(old.join("panes/letters")).unwrap();
        fs::write(old.join(OLD_DB), "db").unwrap();
        fs::write(old.join("ccboard.sqlite-wal"), "wal").unwrap();
        fs::write(old.join("archive/s1.jsonl"), "log").unwrap();
        fs::write(old.join("panes/letters").join(OLD_INSTALL), "{}").unwrap();
        (root, old, new)
    }

    fn read(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    #[test]
    fn the_old_folder_moves_once_with_its_names() {
        let (root, old, new) = old_data("moves");
        fs::create_dir_all(&new).unwrap(); // an empty one is no data
        assert_eq!(adopt_from(&old, &new), Adopt::Moved);
        assert!(!old.exists());
        assert_eq!(read(new.join(NEW_DB)), "db");
        assert_eq!(read(new.join("ccvista.sqlite-wal")), "wal");
        assert_eq!(read(new.join("archive/s1.jsonl")), "log");
        assert_eq!(
            read(new.join("panes/letters").join(crate::panes::INSTALL)),
            "{}"
        );
        assert_eq!(adopt_from(&old, &new), Adopt::Nothing, "the next start");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_real_database_keeps_its_rows() {
        let (root, old, new) = old_data("rows");
        fs::remove_file(old.join(OLD_DB)).unwrap();
        fs::remove_file(old.join("ccboard.sqlite-wal")).unwrap();
        let put = [("theme".to_string(), serde_json::json!("dark"))].into();
        let conn = crate::store::db::open(&old.join(OLD_DB)).unwrap();
        crate::store::settings::put(&conn, &put).unwrap();
        drop(conn);
        assert_eq!(adopt_from(&old, &new), Adopt::Moved);
        let conn = crate::store::db::open(&crate::store::db_path(&new)).unwrap();
        assert_eq!(crate::store::settings::get_all(&conn).unwrap(), put);
        drop(conn);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn data_in_both_folders_is_left_and_told_once() {
        let (root, old, new) = old_data("both");
        fs::create_dir_all(&new).unwrap();
        fs::write(new.join(NEW_DB), "mine").unwrap();
        assert_eq!(adopt_from(&old, &new), Adopt::Both(old.clone()));
        assert_eq!(read(old.join(OLD_DB)), "db");
        assert_eq!(read(new.join(NEW_DB)), "mine");
        assert!(tell_once(&new));
        assert!(!tell_once(&new));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_moves_while_the_old_app_runs() {
        let (root, old, new) = old_data("runs");
        let crate::store::owner::Take::Held(lock) = crate::store::owner::take(&old) else {
            panic!("the lock is free");
        };
        let got = adopt_from(&old, &new);
        assert_eq!(got, Adopt::Running);
        assert!(got.blocked().is_some());
        assert_eq!(read(old.join(OLD_DB)), "db");
        assert!(!new.exists());
        drop(lock);
        // a stale server.json whose process id is another program's by now blocks nothing
        let pid = std::process::id();
        fs::write(
            old.join("server.json"),
            format!("{{\"port\":1,\"pid\":{pid}}}"),
        )
        .unwrap();
        assert_eq!(adopt_from(&old, &new), Adopt::Moved);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn another_programs_folder_of_that_name_is_left() {
        let (root, old, new) = old_data("others");
        fs::remove_file(old.join(OLD_DB)).unwrap();
        assert_eq!(adopt_from(&old, &new), Adopt::Nothing);
        assert!(old.join("archive/s1.jsonl").exists());
        assert!(!new.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_move_cut_short_is_finished_and_one_that_fails_is_undone() {
        use std::os::unix::fs::PermissionsExt;
        let (root, old, new) = old_data("short");
        // cut short after the first renames
        fs::rename(
            old.join("ccboard.sqlite-wal"),
            old.join("ccvista.sqlite-wal"),
        )
        .unwrap();
        // nothing can be made in the new folder's parent: the last step fails
        let locked = root.join("locked");
        fs::create_dir_all(&locked).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
        let got = adopt_from(&old, &locked.join("ccvista"));
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(got, Adopt::Failed(_)), "{got:?}");
        assert!(got.blocked().is_some());
        assert!(
            old.join("panes/letters").join(OLD_INSTALL).exists(),
            "undone"
        );
        assert_eq!(read(old.join(OLD_DB)), "db", "undone");
        assert_eq!(adopt_from(&old, &new), Adopt::Moved);
        assert_eq!(read(new.join("ccvista.sqlite-wal")), "wal");
        let _ = fs::remove_dir_all(&root);
    }
}
