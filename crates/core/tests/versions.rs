//! What is persisted says which version wrote it, and the code acts on it (the
//! architecture review of 2026-12-23, change 1): a database written by a newer ccboard is
//! refused by every opener.

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ccboard_core::paths::Dirs;
use ccboard_core::protocol::hub::{Hub, HubConfig};
use ccboard_core::shell::NoopShell;
use ccboard_core::store::{db, query, settings};
use common::TempDir;
use serde_json::Value;

/// An app folder whose database a ccboard one schema ahead of this one wrote: the
/// database's path.
fn written_by_a_newer_ccboard(app: &Path) -> PathBuf {
    std::fs::create_dir_all(app).unwrap();
    let path = app.join("ccboard.sqlite");
    let conn = db::open(&path).unwrap();
    settings::put(
        &conn,
        &[("recording".to_string(), Value::Bool(true))].into(),
    )
    .unwrap();
    conn.execute(
        "INSERT INTO schema_version(version) VALUES (?1)",
        [db::SCHEMA_VERSION + 1],
    )
    .unwrap();
    path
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
fn a_database_of_a_newer_schema_is_refused_with_what_to_do() {
    let tmp = TempDir::new();
    let path = written_by_a_newer_ccboard(&tmp.join("app"));
    let err = db::open(&path).expect_err("an older ccboard ran on a newer database");
    assert_eq!(err.to_string(), sentence());
    assert!(db::too_new(&err));
    // the hook's opener, which waits less
    let err = db::open_waiting(&path, std::time::Duration::from_millis(200)).unwrap_err();
    assert!(db::too_new(&err), "{err}");
    // refused, not changed: the next open is refused as well
    assert!(db::open(&path).is_err());
}

#[test]
fn a_database_of_a_newer_schema_is_refused_read_only_too() {
    let tmp = TempDir::new();
    let path = written_by_a_newer_ccboard(&tmp.join("app"));
    let err = query::open_readonly(&path).expect_err("`ccboard query` and the panes' SQL");
    assert_eq!(err.to_string(), sentence());
    assert!(db::too_new(&err));
}

#[test]
fn a_database_of_this_schema_or_none_yet_opens_read_only() {
    let tmp = TempDir::new();
    let path = tmp.join("ccboard.sqlite");
    drop(db::open(&path).unwrap());
    assert!(query::open_readonly(&path).is_ok());
    // a file with no `schema_version` table (nothing migrated it yet) is version 0
    let bare = tmp.join("bare.sqlite");
    drop(rusqlite::Connection::open(&bare).unwrap());
    assert!(query::open_readonly(&bare).is_ok());
}

#[test]
fn nothing_is_recorded_into_a_folder_of_a_newer_schema() {
    let tmp = TempDir::new();
    let app = tmp.join("app");
    written_by_a_newer_ccboard(&app);
    assert!(
        !settings::recording(&app),
        "the saved setting cannot be read, and the archive is the newer ccboard's"
    );
    // a database that cannot be opened for any other reason records, as before
    let not_a_folder = tmp.join("file");
    std::fs::write(&not_a_folder, "").unwrap();
    assert!(settings::recording(&not_a_folder));
}

#[test]
fn the_hub_on_a_newer_schema_answers_no_store_with_what_to_do() {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    std::fs::create_dir_all(dirs.claude.join("sessions")).unwrap();
    written_by_a_newer_ccboard(&dirs.app);
    let hub = Hub::new(HubConfig {
        dirs,
        project: tmp.join("proj"),
        record: false,
        forced_off: false,
        shell: Arc::new(NoopShell),
    });
    let (id, rx) = hub.connect();
    while rx.try_recv().is_ok() {}
    for request in [
        r#"{"type": "settings_get"}"#,
        r#"{"type": "search", "query": "x"}"#,
    ] {
        hub.receive(id, request);
        let frame: Value = serde_json::from_str(&rx.try_recv().expect(request)).unwrap();
        assert_eq!(frame["code"], "no_store", "{request}");
        assert_eq!(frame["message"], sentence(), "{request}");
    }
}
