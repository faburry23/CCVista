//! Read-only SQL and the generated schema document (PLAN 1.11).

mod common;

use std::path::PathBuf;
use std::time::Instant;

use ccboard_core::store::query::{QueryError, open_readonly, query_readonly};
use ccboard_core::store::{db, index};
use common::{TempDir, fixtures};

const MIXED: &str = "11111111-2222-4333-8444-555555555555";

fn database() -> (TempDir, PathBuf) {
    let tmp = TempDir::new();
    let archive = tmp.join("archive");
    std::fs::create_dir_all(&archive).unwrap();
    std::fs::copy(
        fixtures().join("mixed.jsonl"),
        archive.join(format!("{MIXED}.jsonl")),
    )
    .unwrap();
    std::fs::copy(fixtures().join("tasks.jsonl"), archive.join("tasks.jsonl")).unwrap();
    let path = tmp.join("ccboard.sqlite");
    let conn = db::open(&path).unwrap();
    index::ensure(&conn, &archive).unwrap();
    (tmp, path)
}

#[test]
fn a_select_works_and_is_limited() {
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let sql = "SELECT turn, LENGTH(text) - LENGTH(REPLACE(text,'a','')) AS a_count FROM answers WHERE session_id = ? ORDER BY turn";
    let rows = query_readonly(&mut conn, sql, &[MIXED.to_string()], None).unwrap();
    assert_eq!(rows.columns, ["turn", "a_count"]);
    assert_eq!(
        rows.rows,
        [[serde_json::json!(1), serde_json::json!(1)]],
        "the answer \"Done: greeting fixed, tests pass.\" has one a"
    );
    let many = query_readonly(&mut conn, "SELECT * FROM calls", &[], Some(2)).unwrap();
    assert_eq!(many.rows.len(), 2);
    let capped = query_readonly(&mut conn, "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 5000) SELECT x FROM c;", &[], Some(1_000_000)).unwrap();
    assert_eq!(capped.rows.len(), 1000, "1000 rows at most");
}

#[test]
fn writes_are_refused() {
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    for sql in [
        "UPDATE sessions SET title = 'x'",
        "DELETE FROM calls",
        "DROP TABLE calls",
        "INSERT INTO settings VALUES ('a', '1')",
    ] {
        assert!(
            matches!(
                query_readonly(&mut conn, sql, &[], None),
                Err(QueryError::NotReadOnly)
            ),
            "{sql}"
        );
    }
    assert!(
        query_readonly(&mut conn, "SELECT 1; DELETE FROM calls", &[], None).is_err(),
        "one statement only"
    );
    // review STO-17: statements that pass readonly() on their own
    for sql in [
        "ATTACH 'other.sqlite' AS other",
        "PRAGMA table_info(calls)",
        "PRAGMA journal_mode = DELETE",
    ] {
        assert!(query_readonly(&mut conn, sql, &[], None).is_err(), "{sql}");
    }
    // ...and read-only forms that must still work
    for sql in ["VALUES (1), (2)", "WITH t(x) AS (SELECT 1) SELECT x FROM t"] {
        assert!(query_readonly(&mut conn, sql, &[], None).is_ok(), "{sql}");
    }
    let mut rw = db::open(&path).unwrap();
    assert!(matches!(
        query_readonly(&mut rw, "UPDATE sessions SET title = 'x'", &[], None),
        Err(QueryError::NotReadOnly)
    ));
}

#[test]
fn a_query_that_never_ends_is_stopped_after_five_seconds() {
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let sql =
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) SELECT count(*) FROM c";
    let start = Instant::now();
    let result = query_readonly(&mut conn, sql, &[], None);
    let took = start.elapsed();
    assert!(matches!(result, Err(QueryError::TooSlow)), "{result:?}");
    // not before the limit; how soon after it is the machine's business, not `make test`'s
    assert!(took >= ccboard_core::store::query::TIME_LIMIT, "{took:?}");
    assert!(
        query_readonly(&mut conn, "SELECT 1", &[], None).is_ok(),
        "the connection still works"
    );
}

#[test]
fn the_schema_document_is_current_and_every_column_is_explained() {
    let conn = db::open_in_memory().unwrap();
    let doc = db::schema_markdown(&conn).unwrap();
    let missing: Vec<&str> = doc
        .lines()
        .filter(|l| l.starts_with("| `") && l.ends_with("|  |"))
        .collect();
    assert!(
        missing.is_empty(),
        "columns without a comment in db::COMMENTS: {missing:?}"
    );
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/SCHEMA.md");
    if std::env::var_os("CCBOARD_UPDATE_EXPECTED").is_some() {
        std::fs::write(&path, &doc).unwrap();
    }
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        current, doc,
        "docs/SCHEMA.md is stale: run CCBOARD_UPDATE_EXPECTED=1 cargo test -p ccboard-core --test query"
    );
}

/// `n` rows of `hex(zeroblob(bytes))`: 2 * `bytes` of text each.
fn zeros(rows: usize, bytes: usize) -> String {
    format!(
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c LIMIT {rows}) \
         SELECT hex(zeroblob({bytes})) AS z FROM c"
    )
}

#[test]
fn an_answer_has_a_size_limit_and_a_long_value_is_cut() {
    // issue 39 (the fourth sweep, 2): a row limit and a time limit but none on the size;
    // one statement could ask for gigabytes of text
    use ccboard_core::store::query::{MAX_BYTES, MAX_VALUE_BYTES};
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    // one value of 2 MiB comes cut to 1 MiB
    let one = query_readonly(&mut conn, &zeros(1, MAX_VALUE_BYTES), &[], None).unwrap();
    let text = one.rows[0][0].as_str().unwrap();
    assert_eq!(text.len(), MAX_VALUE_BYTES, "cut at the limit");
    // 20 rows of 1 MiB each are past 8 MiB: refused, in plain words
    let big = query_readonly(&mut conn, &zeros(20, MAX_VALUE_BYTES / 2), &[], None);
    assert!(
        matches!(big, Err(QueryError::TooLarge)),
        "{:?}",
        big.map(|r| r.rows.len())
    );
    assert_eq!(
        QueryError::TooLarge.to_string(),
        "the answer is larger than 8 MB: ask for fewer rows or shorter values"
    );
    // under the limit nothing changes: 7 rows of 1 MiB, each whole
    let under = query_readonly(&mut conn, &zeros(7, MAX_VALUE_BYTES / 2), &[], None).unwrap();
    assert_eq!(under.rows.len(), 7);
    let bytes: usize = under
        .rows
        .iter()
        .map(|r| r[0].as_str().unwrap().len())
        .sum();
    assert_eq!(bytes, 7 * MAX_VALUE_BYTES);
    assert!(bytes < MAX_BYTES);
    // a cut never splits a character: "é" is two bytes, and the limit falls inside one
    let sql = format!(
        "SELECT 'a' || replace(hex(zeroblob({})), '00', 'é')",
        MAX_VALUE_BYTES / 2
    );
    let cut = query_readonly(&mut conn, &sql, &[], None).unwrap();
    let text = cut.rows[0][0].as_str().unwrap();
    assert_eq!(text.len(), MAX_VALUE_BYTES - 1);
    assert!(text.ends_with('é') && !text.contains('\u{fffd}'));
}
