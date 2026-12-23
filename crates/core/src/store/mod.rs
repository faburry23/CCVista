//! The store: the archive of session logs and the SQLite database built from it
//! (PLAN 7.5). One writer per session (the recorder); the archive is the source of
//! truth and `reindex` rebuilds the database from it.

pub mod archive;
pub mod change;
pub mod config;
pub mod db;
pub mod index;
pub mod layouts;
pub mod notes;
pub mod owner;
pub mod query;
pub mod search;
pub mod settings;

use std::path::{Path, PathBuf};

/// The database file in an app folder.
pub fn db_path(app_dir: &Path) -> PathBuf {
    app_dir.join("ccboard.sqlite")
}

/// The archive folder in an app folder.
pub fn archive_dir(app_dir: &Path) -> PathBuf {
    app_dir.join("archive")
}

/// The folder of the diffs Ctrl+O opens in the editor (owner's note 11), next to the
/// archive: `<session>-<path with / as _>.diff`.
pub fn diffs_dir(app_dir: &Path) -> PathBuf {
    app_dir.join("diffs")
}
