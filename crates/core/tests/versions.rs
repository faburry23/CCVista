//! What is persisted says which version wrote it, and the code acts on it (the
//! architecture review of 2026-12-23, change 1): a database written by a newer ccboard is
//! refused by every opener, and an index row says which indexer wrote it.

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ccboard_core::paths::Dirs;
use ccboard_core::protocol::hub::{Hub, HubConfig};
use ccboard_core::shell::NoopShell;
use ccboard_core::store::archive::Recorder;
use ccboard_core::store::{db, index, query, settings};
use common::{TempDir, fixtures};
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

// ---- the index: which indexer wrote a row ------------------------------------------------

const MIXED: &str = "11111111-2222-4333-8444-555555555555";

/// A database and an archive folder with one archived session, not indexed yet.
fn archive_of_one(tmp: &TempDir) -> (rusqlite::Connection, PathBuf) {
    let archive = tmp.join("archive");
    std::fs::create_dir_all(&archive).unwrap();
    let log = std::fs::read(fixtures().join("mixed.jsonl")).unwrap();
    std::fs::write(archive.join(format!("{MIXED}.jsonl")), log).unwrap();
    (db::open(&tmp.join("ccboard.sqlite")).unwrap(), archive)
}

fn indexer_of(conn: &rusqlite::Connection, id: &str) -> i64 {
    conn.query_row("SELECT indexer FROM sessions WHERE id = ?1", [id], |r| {
        r.get(0)
    })
    .unwrap()
}

fn count(conn: &rusqlite::Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn a_database_of_schema_1_gets_the_indexer_column_and_its_rows_count_as_old() {
    // schema 1 as 0.2.0 made it: the first migration alone, and a row written with the
    // column list of then
    let tmp = TempDir::new();
    let path = tmp.join("ccboard.sqlite");
    {
        let old = rusqlite::Connection::open(&path).unwrap();
        old.execute_batch(db::MIGRATIONS[0]).unwrap();
        old.execute_batch(
            "CREATE TABLE schema_version(version INTEGER NOT NULL);
             INSERT INTO schema_version(version) VALUES (1);
             INSERT INTO sessions(id, project, size, turns) VALUES ('old', '/p', 10, 3);
             INSERT INTO notes(session_id, text) VALUES ('old', 'mine');",
        )
        .unwrap();
    }
    let conn = db::open(&path).unwrap();
    assert_eq!(db::version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert_eq!(db::SCHEMA_VERSION, db::MIGRATIONS.len() as i64);
    assert_eq!(
        count(
            &conn,
            "SELECT size * 100 + turns FROM sessions WHERE id = 'old'"
        ),
        1003,
        "the row is kept as it was"
    );
    assert_eq!(count(&conn, "SELECT count(*) FROM notes"), 1);
    assert_eq!(indexer_of(&conn, "old"), 0, "written before rows said who");
    // so every such row is older than this indexer
    const { assert!(index::INDEXER > 0) };
}

#[test]
fn a_row_an_older_indexer_wrote_is_indexed_again_and_a_current_one_is_not() {
    let tmp = TempDir::new();
    let (conn, archive) = archive_of_one(&tmp);
    assert_eq!(index::ensure(&conn, &archive).unwrap(), 1);
    assert_eq!(indexer_of(&conn, MIXED), index::INDEXER);
    assert_eq!(index::ensure(&conn, &archive).unwrap(), 0, "current");
    let tests = count(&conn, "SELECT count(*) FROM tests");
    assert!(tests > 0, "the fixture runs tests");
    // as an older indexer left it: the same archive, the same size, other rows
    conn.execute_batch(&format!(
        "UPDATE sessions SET indexer = {}; DELETE FROM tests; UPDATE turns SET tests_ok = NULL;",
        index::INDEXER - 1
    ))
    .unwrap();
    assert_eq!(
        index::ensure(&conn, &archive).unwrap(),
        1,
        "the size is the file's, the indexer is not this one"
    );
    assert_eq!(indexer_of(&conn, MIXED), index::INDEXER);
    assert_eq!(count(&conn, "SELECT count(*) FROM tests"), tests);
    assert!(
        count(
            &conn,
            "SELECT count(*) FROM turns WHERE tests_ok IS NOT NULL"
        ) > 0
    );
    assert_eq!(index::ensure(&conn, &archive).unwrap(), 0, "once");
}

#[test]
fn a_row_a_newer_indexer_wrote_is_left_alone() {
    // two builds of one schema on one folder: the older one does not undo the newer
    // one's rows at every start
    let tmp = TempDir::new();
    let (conn, archive) = archive_of_one(&tmp);
    index::ensure(&conn, &archive).unwrap();
    conn.execute("UPDATE sessions SET indexer = ?1", [index::INDEXER + 1])
        .unwrap();
    assert_eq!(index::ensure(&conn, &archive).unwrap(), 0);
    assert_eq!(indexer_of(&conn, MIXED), index::INDEXER + 1);
}

#[test]
fn the_recorder_writes_its_rows_as_this_indexer() {
    let tmp = TempDir::new();
    let (conn, archive) = archive_of_one(&tmp);
    let log = tmp.join("live.jsonl");
    std::fs::write(&log, std::fs::read(fixtures().join("mixed.jsonl")).unwrap()).unwrap();
    let mut r = Recorder::new(&log, "live-session", &archive);
    assert!(r.poll(Some(&conn)) > 0);
    assert_eq!(indexer_of(&conn, "live-session"), index::INDEXER);
}
