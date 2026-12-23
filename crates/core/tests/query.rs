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
#[test]
fn a_query_of_few_long_steps_is_stopped_at_the_time_limit() {
    // second security review, 5a: the time was asked every 10,000 steps of SQLite's
    // program, and 300 loops are fewer; each has one `instr` over 300,000 bytes that
    // compares about 10,000 million, so all of them take far longer than the limit
    // (minutes). Asked at every loop, the query is stopped; asked every 10,000 steps it
    // ran to its end and answered a number
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let sql = "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 300) \
               SELECT sum(instr(hex(zeroblob(100000)), hex(zeroblob(50000)) || x)) FROM c";
    let result = query_readonly(&mut conn, sql, &[], None);
    assert!(
        matches!(result, Err(QueryError::TooSlow)),
        "{:?}",
        result.map(|r| r.rows)
    );
}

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

// ---- security review, 2026-12-23 ---------------------------------------------------------

#[test]
fn a_statement_that_builds_a_400_mb_value_is_refused() {
    // d25f5c2 ("a query's answer has a size limit (8 MiB), and one text value is cut at
    // 1 MiB"; "one statement could take all the memory"): the limits are applied to the
    // values SQLite hands back. What SQLite builds on the way is limited only by its own
    // 1,000,000,000 bytes: this statement makes a 400 MB text inside SQLite and answers
    // with one number, well inside the 5 seconds. Four at once (the bridge's cap per
    // frame) are 1.6 GB; with 499999999 for 200000000, 4 GB.
    use ccboard_core::store::query::{open_readonly, query_readonly};
    let tmp = common::TempDir::new();
    let path = tmp.join("ccboard.db");
    drop(ccboard_core::store::db::open(&path).unwrap());
    let mut conn = open_readonly(&path).unwrap();
    let got = query_readonly(
        &mut conn,
        "SELECT length(hex(zeroblob(200000000))) AS n",
        &[],
        None,
    );
    assert!(
        got.is_err(),
        "SQLite built the 400 MB text and the query answered: {:?}",
        got.map(|r| r.rows)
    );
    // the limit is the query's, not the connection's: what else reads through this
    // connection (the search, an export) still reads a stored value of any size
    let after: i64 = conn
        .query_row("SELECT length(zeroblob(20000000))", [], |r| r.get(0))
        .unwrap();
    assert_eq!(after, 20_000_000);
    // and a value under the limit is still built
    let under = query_readonly(
        &mut conn,
        "SELECT length(hex(zeroblob(4000000))) AS n",
        &[],
        None,
    );
    assert_eq!(under.unwrap().rows, [[serde_json::json!(8_000_000)]]);
}

#[test]
fn an_answer_inside_the_size_limit_is_not_a_frame_six_times_the_limit() {
    // d25f5c2: the 8 MiB were counted in the values' bytes; the frame is their JSON. A
    // control character is one byte in the value and six in JSON (`\u0001`): eight
    // values of 1 MiB passed the limit and made a frame of 48 MiB for the board to parse
    use ccboard_core::store::query::{MAX_BYTES, open_readonly, query_readonly};
    let tmp = common::TempDir::new();
    let path = tmp.join("ccboard.db");
    drop(ccboard_core::store::db::open(&path).unwrap());
    let mut conn = open_readonly(&path).unwrap();
    let values = |n: usize| {
        format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {n}) \
             SELECT replace(hex(zeroblob(524288)), '0', char(1)) AS v FROM n"
        )
    };
    let mut frame = |n: usize| {
        query_readonly(&mut conn, &values(n), &[], None)
            .map(|rows| serde_json::to_string(&rows).unwrap().len())
    };
    // one such value is 6 MiB of JSON: inside the limit, and counted as what it is
    let one = frame(1).unwrap();
    assert!(one > 6 * 1024 * 1024 && one <= MAX_BYTES + 64, "{one}");
    // two are past it; eight were answered before
    for n in [2, 8] {
        let got = frame(n);
        assert!(
            matches!(got, Err(QueryError::TooLarge)),
            "{n} values passed the 8 MiB limit: a frame of {:?} bytes",
            got.ok()
        );
    }
    // numbers count as their digits, and the brackets and commas count too
    let wide = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1000) \
                SELECT i, -9223372036854775807 AS a, 1.5 AS b, NULL AS c FROM n";
    let rows = query_readonly(&mut conn, wide, &[], Some(1000)).unwrap();
    assert_eq!(rows.rows.len(), 1000);
}

// ---- second security review, 5: a pane's statement -------------------------------------

/// What a pane's statement is answered: its rows, or its error's words.
fn pane(conn: &mut rusqlite::Connection, sql: &str) -> Result<Vec<Vec<serde_json::Value>>, String> {
    ccboard_core::store::query::query_pane(conn, sql, &[], None)
        .map(|r| r.rows)
        .map_err(|e| e.to_string())
}

const TOO_BIG: &str = "string or blob too big";

#[test]
fn a_panes_statement_builds_no_value_over_one_mebibyte_and_ccboard_query_keeps_its_own() {
    use ccboard_core::store::query::PANE_MAX_BUILT_BYTES;
    use serde_json::json;
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let most = PANE_MAX_BUILT_BYTES as usize;
    assert_eq!(most, 1024 * 1024);
    let built = |bytes: usize| format!("SELECT length(hex(zeroblob({})))", bytes / 2);
    // `hex` wants a byte more than it makes
    assert_eq!(
        pane(&mut conn, &built(most - 2)),
        Ok(vec![vec![json!(most - 2)]])
    );
    assert_eq!(pane(&mut conn, &built(most + 2)), Err(TOO_BIG.into()));
    // the review's row: 32 columns of 16 MB each are not built, the first is refused
    let row = vec!["hex(zeroblob(8000000))"; 32].join(", ");
    assert_eq!(
        pane(&mut conn, &format!("SELECT {row}")),
        Err(TOO_BIG.into())
    );
    // the user's own `ccboard query`, on a connection of its own, is held to 16 MiB as before
    let mut own = open_readonly(&path).unwrap();
    let rows = query_readonly(&mut own, &built(most + 2), &[], None).unwrap();
    assert_eq!(rows.rows, [[json!(most + 2)]]);
}

#[test]
fn a_panes_row_has_64_columns_at_most_so_64_mib_before_it_is_read() {
    use ccboard_core::store::query::{PANE_MAX_BUILT_BYTES, PANE_MAX_COLUMNS};
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let columns = |n: usize, of: &str| {
        let list: Vec<String> = (0..n).map(|i| format!("{of} AS c{i}")).collect();
        format!("SELECT {}", list.join(", "))
    };
    let most = PANE_MAX_COLUMNS as usize;
    assert_eq!(
        pane(&mut conn, &columns(most, "1")).map(|r| r[0].len()),
        Ok(most)
    );
    assert_eq!(
        pane(&mut conn, &columns(most + 1, "1")),
        Err("too many columns in result set".into())
    );
    // what SQLite holds for one row: every column at its longest
    assert_eq!(most * PANE_MAX_BUILT_BYTES as usize, 64 * 1024 * 1024);
    // and the widest row of the longest values is refused for its size, as before
    assert_eq!(
        pane(&mut conn, &columns(most, "hex(zeroblob(500000))")),
        Err(QueryError::TooLarge.to_string())
    );
}

#[test]
fn a_panes_like_and_glob_are_short_and_few() {
    use ccboard_core::store::query::{PANE_MAX_PATTERN_BYTES, PANE_MAX_PATTERNS};
    use serde_json::json;
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let most = PANE_MAX_PATTERN_BYTES as usize;
    assert_eq!((most, PANE_MAX_PATTERNS), (100, 10));
    for word in ["LIKE", "GLOB"] {
        let matched = |bytes: usize| format!("SELECT 'a' {word} '{}'", "a".repeat(bytes));
        assert_eq!(pane(&mut conn, &matched(most)), Ok(vec![vec![json!(0)]]));
        assert_eq!(
            pane(&mut conn, &matched(most + 1)),
            Err("LIKE or GLOB pattern too complex".into())
        );
    }
    // ten in one statement, wherever they are written; not eleven
    let many = |n: usize| {
        let (with, rest) = (n / 2, n - n / 2);
        format!(
            "WITH t(x) AS (SELECT {}) SELECT x + {} FROM t",
            vec!["('a' LIKE 'b')"; with].join(" + "),
            vec!["('a' GLOB 'b')"; rest].join(" + ")
        )
    };
    assert_eq!(
        pane(&mut conn, &many(PANE_MAX_PATTERNS)),
        Ok(vec![vec![json!(0)]])
    );
    assert_eq!(
        pane(&mut conn, &many(PANE_MAX_PATTERNS + 1)),
        Err("a pane's statement may hold 10 LIKE and GLOB at most".into())
    );
    // the count is one statement's: the next one starts at none
    assert_eq!(
        pane(&mut conn, &many(PANE_MAX_PATTERNS)),
        Ok(vec![vec![json!(0)]])
    );
    // `ccboard query` counts none
    let mut own = open_readonly(&path).unwrap();
    assert!(query_readonly(&mut own, &many(PANE_MAX_PATTERNS + 1), &[], None).is_ok());
}

#[test]
fn a_panes_statement_is_8_kib_at_most_and_attaches_nothing() {
    use ccboard_core::store::query::PANE_MAX_SQL_BYTES;
    let (tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    // with the `SELECT * FROM (` and `) LIMIT 50` around it: 26 bytes
    let room = PANE_MAX_SQL_BYTES as usize - 26;
    let long = |bytes: usize| format!("SELECT 1 {}", " ".repeat(bytes - 9));
    assert_eq!(pane(&mut conn, &long(room)).map(|r| r.len()), Ok(1));
    let over = pane(&mut conn, &format!("SELECT 1 + {}1", " ".repeat(room)));
    assert_eq!(over, Err("statement too long".into()));
    let other = tmp.join("other.sqlite");
    drop(db::open(&other).unwrap());
    let attach = format!("ATTACH DATABASE '{}' AS other", other.display());
    assert!(pane(&mut conn, &attach).is_err());
    assert!(pane(&mut conn, "SELECT count(*) FROM other.sessions").is_err());
}

#[test]
fn a_pane_reads_every_table_and_a_stored_text_up_to_one_mebibyte() {
    use ccboard_core::store::query::PANE_MAX_BUILT_BYTES;
    use serde_json::json;
    let (_tmp, path) = database();
    let most = PANE_MAX_BUILT_BYTES as usize;
    {
        let conn = db::open(&path).unwrap();
        conn.execute_batch(&format!(
            "INSERT INTO prompts(session_id, turn, seq, text) VALUES
               ('made-up', 1, 1, hex(zeroblob({})) || ' at'),
               ('made-up', 2, 2, hex(zeroblob({})) || ' over');
             INSERT INTO fts_prompts(text, session_id, turn, seq) VALUES ('short needle', 'made-up', 3, 3);",
            (most - 3) / 2 ,
            most / 2
        ))
        .unwrap();
    }
    let mut conn = open_readonly(&path).unwrap();
    // every table and view of the schema, whole, and all of them joined to the sessions
    let tables = pane(
        &mut conn,
        "SELECT name FROM sqlite_master WHERE type IN ('table', 'view') AND name NOT LIKE 'fts_%\\_%' ESCAPE '\\' AND name <> 'prompts'",
    )
    .unwrap();
    assert!(tables.len() > 10, "{tables:?}");
    for table in &tables {
        let name = table[0].as_str().unwrap();
        let all = pane(&mut conn, &format!("SELECT * FROM \"{name}\""));
        assert!(all.is_ok(), "{name}: {all:?}");
    }
    let joined = pane(
        &mut conn,
        "SELECT * FROM sessions s JOIN turns t ON t.session_id = s.id JOIN calls c ON c.session_id = s.id",
    );
    assert!(joined.is_ok(), "{joined:?}");
    // a long statement of the ordinary kind: three `WITH` parts, window functions, a
    // subquery, a join (323 steps of the 680 a pane's statement may be)
    let long = pane(
        &mut conn,
        "WITH per AS (SELECT session_id, tool, count(*) AS n, sum(duration_ms) AS ms, \
         avg(duration_ms) AS mean FROM calls WHERE status IN ('ok','error') GROUP BY session_id, tool), \
         ranked AS (SELECT *, row_number() OVER (PARTITION BY session_id ORDER BY n DESC) AS r, \
         sum(n) OVER (PARTITION BY session_id) AS total FROM per), \
         top AS (SELECT * FROM ranked WHERE r <= 5) \
         SELECT s.title, s.project, top.tool, top.n, top.ms, round(100.0 * top.n / top.total, 1) AS share, \
         (SELECT count(*) FROM turns t WHERE t.session_id = s.id) AS turns, \
         CASE WHEN top.mean > 1000 THEN 'slow' WHEN top.mean > 100 THEN 'medium' ELSE 'fast' END AS speed, \
         strftime('%Y-%m-%d', s.started) AS day FROM top JOIN sessions s ON s.id = top.session_id \
         WHERE s.started > '2020-01-01' ORDER BY s.started DESC, top.n DESC",
    );
    assert!(long.is_ok(), "{long:?}");
    let found = pane(
        &mut conn,
        "SELECT turn FROM fts_prompts WHERE fts_prompts MATCH 'needle' AND session_id = 'made-up'",
    );
    assert_eq!(found, Ok(vec![vec![json!(3)]]));
    // a stored text a byte short of one mebibyte is read whole
    let at = pane(
        &mut conn,
        "SELECT text FROM prompts WHERE session_id = 'made-up' AND turn = 1",
    )
    .unwrap();
    let text = at[0][0].as_str().unwrap();
    assert!(text.len() == most - 1 && text.ends_with(" at"));
    // a longer one is not read at all, cut or measured; its row's other columns are
    for sql in [
        "SELECT text FROM prompts WHERE session_id = 'made-up' AND turn = 2",
        "SELECT substr(text, 1, 10) FROM prompts WHERE session_id = 'made-up' AND turn = 2",
        "SELECT length(text) FROM prompts WHERE session_id = 'made-up' AND turn = 2",
        "SELECT * FROM prompts WHERE session_id = 'made-up'",
    ] {
        assert_eq!(pane(&mut conn, sql), Err(TOO_BIG.into()), "{sql}");
    }
    assert_eq!(
        pane(
            &mut conn,
            "SELECT turn, seq FROM prompts WHERE session_id = 'made-up' ORDER BY turn"
        ),
        Ok(vec![vec![json!(1), json!(1)], vec![json!(2), json!(2)]])
    );
    // `ccboard query` reads it, cut at 1 MiB, as before
    let mut own = open_readonly(&path).unwrap();
    let cut = query_readonly(
        &mut own,
        "SELECT text FROM prompts WHERE session_id = 'made-up' AND turn = 2",
        &[],
        None,
    )
    .unwrap();
    assert_eq!(cut.rows[0][0].as_str().unwrap().len(), most);
}

// ---- a pane's instr, replace and trim (the `functions` feature) --------------------------

#[test]
fn a_panes_instr_replace_and_trim_answer_as_sqlites_own() {
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let mut own = open_readonly(&path).unwrap();
    let texts = [
        "NULL",
        "''",
        "' '",
        "'a'",
        "'aaa'",
        "'abcabc'",
        "'  padded  '",
        "'xxhixx'",
        "'héllo wörld'",
        "'日本語のテキスト'",
        "'é'",
        "'語'",
        "'%_'",
        "42",
        "-7",
        "x'6162'",
        "x'00ff00'",
        "x'a9'",
        "x'80'",
        "x'61a9'",
        "x'c3'",
        "x'c3a9'",
        "x''",
        "zeroblob(3)",
    ];
    let mut asked = 0;
    let mut same = |sql: String| {
        let sql = format!("SELECT typeof({sql}), {sql}, hex({sql})");
        let theirs = query_readonly(&mut own, &sql, &[], None)
            .map(|r| r.rows)
            .map_err(|e| e.to_string());
        assert!(theirs.is_ok(), "{sql}: {theirs:?}");
        assert_eq!(pane(&mut conn, &sql), theirs, "{sql}");
        asked += 1;
    };
    // bytes that are not UTF-8: a pane's `instr` takes them in two blobs, and refuses
    // them otherwise, as its `replace` and trims do (the next test)
    let utf8 = |text: &str| !["x'00ff00'", "x'a9'", "x'80'", "x'61a9'", "x'c3'"].contains(&text);
    let blob = |text: &str| text.starts_with("x'") || text.starts_with("zeroblob");
    for x in texts {
        for f in ["trim", "ltrim", "rtrim"] {
            if utf8(x) {
                same(format!("{f}({x})"));
            }
        }
        for y in texts {
            if (utf8(x) && utf8(y)) || (blob(x) && blob(y)) {
                same(format!("instr({x}, {y})"));
            }
            if utf8(x) && utf8(y) {
                for f in ["trim", "ltrim", "rtrim"] {
                    same(format!("{f}({x}, {y})"));
                }
                for z in ["NULL", "''", "'Z'", "'日本'", "9", "'aa'"] {
                    same(format!("replace({x}, {y}, {z})"));
                }
            }
        }
    }
    assert!(asked > 2000, "{asked}");
    // the shipped example's count of a letter, and a table's column
    let sql = "SELECT sum(length(text) - length(replace(lower(text), 'a', ''))), \
               sum(instr(text, 'e')), group_concat(trim(substr(text, 1, 5), 'D '), '|') FROM answers";
    let theirs = query_readonly(&mut own, sql, &[], None).unwrap().rows;
    assert_eq!(pane(&mut conn, sql), Ok(theirs));
}

#[test]
fn a_panes_instr_replace_and_trim_say_what_they_do_not_take() {
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    for (sql, said) in [
        (
            "SELECT instr(1.5, '5')",
            "instr takes no real number in a pane's query: CAST it AS TEXT",
        ),
        (
            "SELECT trim(1.5)",
            "trim takes no real number in a pane's query: CAST it AS TEXT",
        ),
        (
            "SELECT replace(x'ff', 'a', 'b')",
            "replace takes only UTF-8 text in a pane's query",
        ),
        (
            "SELECT rtrim('a', x'ff')",
            "rtrim takes only UTF-8 text in a pane's query",
        ),
        // SQLite's answers 0 here: the byte is the second of the character
        (
            "SELECT instr('é', x'a9')",
            "instr takes only UTF-8 text in a pane's query, or two blobs",
        ),
        // 600,000 bytes that are not UTF-8, searched for 300,000 of them
        (
            "SELECT instr(CAST(x'ff' || zeroblob(600000) AS BLOB), CAST(x'ff' || zeroblob(300000) AS BLOB))",
            "instr takes only blobs that are UTF-8 when they are this long, in a pane's query",
        ),
        // an answer that would be 500,000 times 100 bytes is refused before it is built
        (
            "SELECT length(replace(hex(zeroblob(250000)), '0', hex(zeroblob(50))))",
            TOO_BIG,
        ),
    ] {
        assert_eq!(pane(&mut conn, sql), Err(said.into()), "{sql}");
    }
    assert_eq!(
        pane(&mut conn, "SELECT instr(CAST(1.5 AS TEXT), '5')"),
        Ok(vec![vec![serde_json::json!(3)]])
    );
}

#[test]
fn a_panes_long_instr_replace_and_trim_end_inside_the_time_limit() {
    // second security review, 5a: one `instr` over 800,000 bytes compared 160,000 million
    // and ran 19.6 s (a release build), with nothing to stop it. Here each statement makes
    // three such calls: SQLite's own are stopped at the first loop past 5 s, these answer
    use serde_json::json;
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let looped = |call: &str| {
        format!(
            "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 3) \
             SELECT sum({call}) FROM c"
        )
    };
    // the review's call: 400,000 zeros and a one are not in 800,000 zeros
    let instr = "instr(hex(zeroblob(400000)), hex(zeroblob(200000)) || (x > 0))";
    assert_eq!(pane(&mut conn, &looped(instr)), Ok(vec![vec![json!(0)]]));
    // nothing to replace, after 800,000 near matches
    let replace = "length(replace(hex(zeroblob(400000)), hex(zeroblob(200000)) || (x > 0), ''))";
    assert_eq!(
        pane(&mut conn, &looped(replace)),
        Ok(vec![vec![json!(3 * 800_000)]])
    );
    // a set of 50,000 different characters, the one that is there last
    let set = "(SELECT group_concat(char(n + 1000), '') FROM \
               (WITH RECURSIVE s(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM s WHERE n < 50000) SELECT n FROM s))";
    // one call: SQLite's own compares each of 400,000 characters with each of the set
    let trim = format!(
        "SELECT length(trim(hex(zeroblob(200000)) || 'x' || hex(zeroblob(200000)), {set} || '0'))"
    );
    assert_eq!(pane(&mut conn, &trim), Ok(vec![vec![json!(1)]]));
}

#[test]
fn a_panes_statement_is_a_program_of_680_steps_at_most() {
    // each call in a row is time nothing interrupts and a value held until the row is
    // done: 64 columns of three calls each are refused, 64 of one are taken
    let (_tmp, path) = database();
    let mut conn = open_readonly(&path).unwrap();
    let row = |calls: usize| {
        let column = vec!["length(upper(x))"; calls].join(" + ");
        format!(
            "WITH RECURSIVE t(x) AS (SELECT 'a' UNION ALL SELECT x || 'a' FROM t WHERE x = 'a') \
             SELECT {} FROM t",
            vec![column; 64].join(", ")
        )
    };
    assert_eq!(pane(&mut conn, &row(1)).map(|r| r.len()), Ok(2));
    assert_eq!(
        pane(&mut conn, &row(3)),
        Err(QueryError::TooComplex.to_string())
    );
    assert_eq!(
        QueryError::TooComplex.to_string(),
        "the statement does too much for one statement of a pane: ask for fewer columns or \
         calls in one statement"
    );
    // the next statement is its own
    assert_eq!(pane(&mut conn, &row(1)).map(|r| r.len()), Ok(2));
    // `ccboard query` takes it
    let mut own = open_readonly(&path).unwrap();
    assert!(query_readonly(&mut own, &row(3), &[], None).is_ok());
}
