//! The store: schema, recorder, indexer, search, stats, history, notes, bookmarks,
//! layouts, settings, approvals, retention and reindex. Ported from the reference's
//! index, grep, stats, history, recorder, marks, approvals and clean tests.

mod common;

use std::path::PathBuf;
use std::time::Instant;

use ccvista_core::adapter::claude::time::parse_ms;
use ccvista_core::store::archive::{Recorder, clean_archive, clean_archive_except};
use ccvista_core::store::search::{SearchOptions, history, search, sessions, stats};
use ccvista_core::store::{db, index, layouts, notes, settings};
use common::{TempDir, budget, fixtures, set_mtime};
use rusqlite::Connection;
use serde_json::json;

const MIXED: &str = "11111111-2222-4333-8444-555555555555";
const TASKS: &str = "ce36fae0-cb8e-4c38-8587-9a4e4098ea4e";

struct Store {
    _tmp: TempDir,
    archive: PathBuf,
    conn: Connection,
}

fn store() -> Store {
    let tmp = TempDir::new();
    let archive = tmp.join("archive");
    std::fs::create_dir_all(&archive).unwrap();
    let conn = db::open(&tmp.join("ccvista.sqlite")).unwrap();
    Store {
        _tmp: tmp,
        archive,
        conn,
    }
}

impl Store {
    fn add(&self, fixture: &str, id: &str) -> PathBuf {
        let path = self.archive.join(format!("{id}.jsonl"));
        std::fs::copy(fixtures().join(fixture), &path).unwrap();
        // fs::copy keeps the fixture's mtime on macOS; retention reads it as the age, so
        // it is set: to the tests' fixed "now", never the clock's (review FOL-19)
        set_mtime(&path, LATER);
        path
    }

    fn add_text(&self, id: &str, text: &str) -> PathBuf {
        let path = self.archive.join(format!("{id}.jsonl"));
        std::fs::write(&path, text).unwrap();
        path
    }

    fn count(&self, sql: &str) -> i64 {
        self.conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }
}

fn opts() -> SearchOptions {
    SearchOptions::default()
}

fn kinds(list: &[&str]) -> SearchOptions {
    SearchOptions {
        kinds: list.iter().map(|k| k.to_string()).collect(),
        ..opts()
    }
}

#[test]
fn schema_has_a_version_and_survives_a_reopen() {
    let tmp = TempDir::new();
    let path = tmp.join("x.sqlite");
    let conn = db::open(&path).unwrap();
    assert_eq!(db::version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert!(db::quick_check(&conn));
    drop(conn);
    let conn = db::open(&path).unwrap();
    assert_eq!(
        db::version(&conn).unwrap(),
        db::SCHEMA_VERSION,
        "no migration runs twice"
    );
}

#[test]
fn index_and_search_by_kind() {
    let s = store();
    s.add("mixed.jsonl", MIXED);
    s.add("tasks.jsonl", TASKS);
    assert_eq!(index::ensure(&s.conn, &s.archive).unwrap(), 2);
    let hits = search(&s.conn, "pytest", &opts()).unwrap();
    let found: Vec<(&str, &str, i64)> = hits
        .iter()
        .map(|h| (h.session_id.as_str(), h.kind.as_str(), h.turn))
        .collect();
    assert_eq!(found, [(MIXED, "commands", 1)]);
    let hits = search(&s.conn, "echo one", &opts()).unwrap();
    let mut found: Vec<(&str, &str)> = hits
        .iter()
        .map(|h| (h.session_id.as_str(), h.kind.as_str()))
        .collect();
    found.sort();
    found.dedup();
    assert_eq!(
        found,
        [(TASKS, "answers"), (TASKS, "commands"), (TASKS, "prompts")]
    );
    let prompts = search(&s.conn, "echo one", &kinds(&["prompts"])).unwrap();
    assert!(prompts.iter().all(|h| h.kind == "prompts") && !prompts.is_empty());
    let mut files: Vec<String> = search(&s.conn, "hello.py", &kinds(&["files"]))
        .unwrap()
        .into_iter()
        .map(|h| h.line)
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            "/Users/dev/demo/hello.py",
            "/Users/dev/demo/hello.py",
            "/Users/dev/demo/test_hello.py"
        ]
    ); // edit, sed, create
    assert_eq!(
        search(&s.conn, r"rm -rf \w+", &opts()).unwrap()[0].line,
        "rm -rf build",
        "a regex"
    );
    assert!(search(&s.conn, "PYTEST", &opts()).unwrap().is_empty());
    let ignore = SearchOptions {
        ignore_case: true,
        ..opts()
    };
    assert!(!search(&s.conn, "PYTEST", &ignore).unwrap().is_empty());
}

#[test]
fn an_invalid_regex_is_searched_as_the_words_typed() {
    // review 2026-12-02: "C++" is not a regex; the search found nothing and said nothing
    let s = store();
    s.add_text(
        "cpp-session",
        "{\"type\": \"user\", \"timestamp\": \"2026-11-24T10:00:00.000Z\", \"message\": {\"role\": \"user\", \"content\": \"port the parser to C++ please\"}}\n",
    );
    // review STO-1: Rust's regex parser takes "C++" as (C+)+, a valid regex, so the
    // fallback never ran and every line with a "C" matched; "a[b" is really invalid
    s.add_text(
        "claude-session",
        "{\"type\": \"user\", \"timestamp\": \"2026-11-24T11:00:00.000Z\", \"message\": {\"role\": \"user\", \"content\": \"ask Claude about Cargo\"}}\n",
    );
    s.add_text(
        "bracket-session",
        "{\"type\": \"user\", \"timestamp\": \"2026-11-24T12:00:00.000Z\", \"message\": {\"role\": \"user\", \"content\": \"index it with a[b and go\"}}\n",
    );
    index::ensure(&s.conn, &s.archive).unwrap();
    let hits = search(&s.conn, "C++", &kinds(&["prompts"])).unwrap();
    let lines: Vec<&str> = hits.iter().map(|h| h.line.as_str()).collect();
    assert_eq!(
        lines,
        ["port the parser to C++ please"],
        "a lone C is no C++"
    );
    let stacked = search(&s.conn, "a**", &kinds(&["prompts"])).unwrap();
    assert!(
        stacked.is_empty(),
        "a stacked quantifier is literal: {stacked:?}"
    );
    let bracket = search(&s.conn, "a[b", &kinds(&["prompts"])).unwrap();
    let lines: Vec<&str> = bracket.iter().map(|h| h.line.as_str()).collect();
    assert_eq!(
        lines,
        ["index it with a[b and go"],
        "an invalid regex is literal"
    );
    let valid = search(&s.conn, r"to C\+\+", &kinds(&["prompts"])).unwrap();
    assert_eq!(valid.len(), 1, "a valid regex still is one: {valid:?}");
    assert!(
        search(&s.conn, "C++ rust", &kinds(&["prompts"]))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_empty_query_with_a_kind_lists_the_newest() {
    // phase 9.3a: the prompt library is the prompts kind with no query; no FTS, newest
    // session first, then its latest line
    let s = store();
    s.add("mixed.jsonl", MIXED);
    s.add("tasks.jsonl", TASKS);
    index::ensure(&s.conn, &s.archive).unwrap();
    let all = search(&s.conn, "", &kinds(&["prompts"])).unwrap();
    assert!(all.len() >= 3, "{all:?}");
    assert!(
        all.iter()
            .all(|h| h.kind == "prompts" && !h.line.is_empty())
    );
    let newest = all.iter().map(|h| h.started.clone()).max().unwrap();
    assert_eq!(all[0].started, newest);
    for pair in all.windows(2) {
        assert!(
            pair[0].started > pair[1].started
                || (pair[0].started == pair[1].started && pair[0].turn >= pair[1].turn),
            "{pair:?}"
        );
    }
    let two = search(
        &s.conn,
        "  ",
        &SearchOptions {
            limit: 2,
            ..kinds(&["prompts"])
        },
    )
    .unwrap();
    assert_eq!(two, all[..2]);
    assert!(search(&s.conn, "", &kinds(&["nope"])).unwrap().is_empty());
}

#[test]
fn the_day_view_groups_by_the_local_day_it_is_given() {
    // phase 9.3c: a session that starts at 23:30 UTC is on the 24th in UTC and on the
    // 25th two hours east; the offset is a parameter, never the machine's zone
    use ccvista_core::store::search::days;
    use chrono::FixedOffset;
    let s = store();
    let late = std::fs::read_to_string(fixtures().join("mixed.jsonl"))
        .unwrap()
        .replace("2026-11-24T10:00:", "2026-11-24T23:30:");
    s.add_text(MIXED, &late);
    s.add("tasks.jsonl", TASKS);
    index::ensure(&s.conn, &s.archive).unwrap();
    // "now" is given too: the day after the fixtures
    let now = 1_795_651_200.0; // 2026-11-26T00:00:00Z
    let utc = days(&s.conn, 366.0, now, FixedOffset::east_opt(0).unwrap()).unwrap();
    let east = days(
        &s.conn,
        366.0,
        now,
        FixedOffset::east_opt(2 * 3600).unwrap(),
    )
    .unwrap();
    let on = |rows: &[ccvista_core::store::search::DayRow], day: &str| {
        rows.iter().find(|r| r.day == day).map(|r| r.sessions)
    };
    let mixed_utc = on(&utc, "2026-11-24").unwrap();
    assert!(mixed_utc >= 1);
    assert_eq!(
        on(&east, "2026-11-25").unwrap_or(0),
        on(&utc, "2026-11-25").unwrap_or(0) + 1
    );
    assert_eq!(on(&east, "2026-11-24").unwrap_or(0), mixed_utc - 1);
    // the turns, cost and time travel with the session
    let total = |rows: &[ccvista_core::store::search::DayRow]| {
        rows.iter()
            .map(|r| (r.sessions, r.turns))
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    };
    assert_eq!(total(&utc), total(&east));
    assert_eq!(total(&utc).0, 2);
    assert!(utc.windows(2).all(|w| w[0].day < w[1].day), "oldest first");
}

#[test]
fn a_second_run_does_not_reparse_and_a_grown_archive_is_reindexed() {
    let s = store();
    s.add("mixed.jsonl", MIXED);
    let tasks = s.add("tasks.jsonl", TASKS);
    index::ensure(&s.conn, &s.archive).unwrap();
    assert_eq!(index::ensure(&s.conn, &s.archive).unwrap(), 0);
    common::append(&tasks, b"{\"type\": \"user\", \"message\": {\"role\": \"user\", \"content\": \"one more prompt about zebras\"}}\n");
    assert_eq!(index::ensure(&s.conn, &s.archive).unwrap(), 1);
    let hits = search(&s.conn, "zebras", &opts()).unwrap();
    assert_eq!(
        hits.iter().map(|h| h.kind.as_str()).collect::<Vec<_>>(),
        ["prompts"]
    );
    let commands = s.count(&format!(
        "SELECT count(*) FROM fts_commands WHERE session_id = '{TASKS}'"
    ));
    let listed = search(
        &s.conn,
        "echo",
        &SearchOptions {
            limit: 999,
            ..kinds(&["commands"])
        },
    )
    .unwrap()
    .len();
    assert_eq!(commands as usize, listed, "no duplicate rows");
}

#[test]
fn the_recorder_archives_and_indexes() {
    let s = store();
    let log = s._tmp.join("live.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "live-session", &s.archive);
    assert!(r.poll(Some(&s.conn)) > 0);
    assert!(r.owner);
    assert_eq!(
        std::fs::read(r.archive()).unwrap(),
        std::fs::read(&log).unwrap(),
        "a byte-for-byte mirror"
    );
    assert_eq!(
        s.count("SELECT count(*) FROM fts_commands WHERE session_id = 'live-session'"),
        6
    );
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'live-session'"),
        3
    );
    assert_eq!(
        s.count("SELECT count(*) FROM turns WHERE session_id = 'live-session'"),
        3
    );
    let (turns, project): (i64, String) = s
        .conn
        .query_row(
            "SELECT turns, project FROM sessions WHERE id = 'live-session'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((turns, project.as_str()), (3, "/Users/dev/demo"));
    common::append(&log, b"{\"type\": \"user\", \"timestamp\": \"2026-11-24T11:00:00.000Z\", \"message\": {\"content\": \"and the docs\"}}\n");
    assert!(r.poll(Some(&s.conn)) > 0);
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'live-session'"),
        4
    );
    assert!(s.archive.join("live-session.meta.json").exists());
}

#[cfg(unix)]
#[test]
fn the_archive_and_the_database_are_made_for_their_user_only() {
    // issue 39: the archive's files and the database hold session content and were
    // made with the default mode (0644: readable by every user of the machine)
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let set = |p: &std::path::Path, m: u32| {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap()
    };
    let s = store();
    let database = s._tmp.join("ccvista.sqlite");
    let dir = s._tmp.join("project-logs");
    std::fs::create_dir_all(dir.join("sess/tool-results")).unwrap();
    let output = dir.join("sess/tool-results/b1.txt");
    std::fs::write(&output, b"big output").unwrap();
    let log = dir.join("sess.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    // the modes of what is copied are set, not the umask's: readable by all
    set(&output, 0o644);
    set(&log, 0o644);
    let mut r = Recorder::new(&log, "sess", &s.archive);
    assert!(r.poll(Some(&s.conn)) > 0);
    let wal = s._tmp.join("ccvista.sqlite-wal");
    assert!(wal.exists(), "the database's write-ahead log is there");
    let made = [
        database.clone(),
        wal,
        s._tmp.join("ccvista.sqlite-shm"),
        s.archive.join("sess.jsonl"),
        s.archive.join("sess.meta.json"),
        s.archive.join("sess/tool-results/b1.txt"),
    ];
    let wrong: Vec<String> = made
        .iter()
        .filter(|p| mode(p) != 0o600)
        .map(|p| format!("{:?} is {:o}", p.file_name().unwrap(), mode(p)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");

    // a mode the user set on a file already there is kept: on the next write, and
    // when the database is opened again
    let kept = [
        made[0].clone(),
        made[3].clone(),
        made[4].clone(),
        made[5].clone(),
    ];
    for p in &kept {
        set(p, 0o640);
    }
    common::append(&log, b"{\"type\": \"user\", \"timestamp\": \"2026-11-24T11:00:00.000Z\", \"message\": {\"content\": \"and the docs\"}}\n");
    common::append(&output, b", and more");
    // a new recorder: one copies the outputs again only every five seconds
    drop(r);
    let mut r = Recorder::new(&log, "sess", &s.archive);
    assert!(r.poll(Some(&s.conn)) > 0);
    assert_eq!(
        std::fs::read(&kept[3]).unwrap(),
        b"big output, and more",
        "the grown output was copied again"
    );
    drop(db::open(&database).unwrap());
    let wrong: Vec<String> = kept
        .iter()
        .filter(|p| mode(p) != 0o640)
        .map(|p| format!("{:?} is {:o}", p.file_name().unwrap(), mode(p)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn only_one_recorder_records_and_a_replaced_log_stops_it() {
    let s = store();
    let log = s._tmp.join("live.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut first = Recorder::new(&log, "one", &s.archive);
    let mut second = Recorder::new(&log, "one", &s.archive);
    assert!(first.poll(None) > 0);
    assert_eq!(second.poll(None), 0);
    assert!(!second.owner);
    std::fs::write(&log, b"{}\n").unwrap(); // shorter: replaced or truncated
    assert_eq!(first.poll(None), 0);
    assert!(first.stopped.is_some());
    assert_eq!(
        std::fs::read(first.archive()).unwrap(),
        std::fs::read(fixtures().join("mixed.jsonl")).unwrap(),
        "the archive stays"
    );
}

#[test]
fn tool_results_are_copied_but_never_read() {
    let s = store();
    let dir = s._tmp.join("project-logs");
    std::fs::create_dir_all(dir.join("sess/tool-results")).unwrap();
    std::fs::write(dir.join("sess/tool-results/b1.txt"), b"big output").unwrap();
    let log = dir.join("sess.jsonl");
    std::fs::copy(fixtures().join("tasks.jsonl"), &log).unwrap();
    Recorder::new(&log, "sess", &s.archive).poll(None);
    assert_eq!(
        std::fs::read(s.archive.join("sess/tool-results/b1.txt")).unwrap(),
        b"big output"
    );
}

fn two_days(s: &Store) {
    s.add("mixed.jsonl", "aaaaaaaa-mixed"); // 2026-11-24, 3 turns, cost-state
    let tasks = std::fs::read_to_string(fixtures().join("tasks.jsonl")).unwrap();
    let tasks = tasks
        .replace("2026-11-24", "2026-11-26")
        .replace("/Users/dev/ccview-fixture", "/Users/dev/demo");
    s.add_text("bbbbbbbb-tasks", &tasks);
    index::ensure(&s.conn, &s.archive).unwrap();
}

#[test]
fn stats_per_day_and_project() {
    let s = store();
    two_days(&s);
    let now = parse_ms("2026-11-26T12:00:00Z").unwrap() as f64 / 1000.0;
    let rows = stats(&s.conn, Some(7.0), None, now).unwrap();
    let days: Vec<(&str, u64, u64)> = rows
        .iter()
        .map(|r| (r.day.as_str(), r.sessions, r.turns))
        .collect();
    assert_eq!(days, [("2026-11-26", 1, 1), ("2026-11-24", 1, 3)]);
    let mixed = &rows[1];
    assert_eq!(
        (mixed.project.as_str(), mixed.commands, mixed.failed),
        ("/Users/dev/demo", 6, 1)
    );
    assert_eq!((mixed.test_turns, mixed.test_green), (1, 1));
    assert_eq!(
        mixed.top_files[0],
        ("/Users/dev/demo/hello.py".to_string(), 2)
    );
    assert!(mixed.cost > 0.0 && mixed.working > 0.0 && mixed.waiting > 0.0);
    assert_eq!(mixed.pass_rate, Some(1.0));
    let recent: Vec<String> = stats(&s.conn, Some(1.0), None, now)
        .unwrap()
        .into_iter()
        .map(|r| r.day)
        .collect();
    assert_eq!(recent, ["2026-11-26"]);
    assert!(
        stats(&s.conn, None, Some("/Users/other"), now)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn history_newest_first_with_the_turns_prompt() {
    let s = store();
    let old = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    s.add_text("aaaaaaaa-1111", &old.replace("2026-11-24", "2026-11-20"));
    s.add_text("bbbbbbbb-2222", &old);
    index::ensure(&s.conn, &s.archive).unwrap();
    let hello = "/Users/dev/demo/hello.py";
    let found = history(&s.conn, Some(hello), None, None, 100).unwrap();
    let order: Vec<(&str, i64)> = found.iter().map(|c| (&c.session_id[..8], c.turn)).collect();
    assert_eq!(
        order,
        [
            ("bbbbbbbb", 3),
            ("bbbbbbbb", 1),
            ("aaaaaaaa", 3),
            ("aaaaaaaa", 1)
        ]
    );
    assert_eq!(found[1].prompt, "Fix the greeting and run the tests");
    assert_eq!((found[1].added, found[1].removed), (1, 1));
    let without = history(&s.conn, Some(hello), None, Some("bbbbbbbb-2222"), 100).unwrap();
    assert_eq!(without[0].session_id, "aaaaaaaa-1111");
    assert_eq!(
        history(&s.conn, None, Some("/Users/dev/demo"), None, 100)
            .unwrap()
            .len(),
        6
    );
}

#[test]
fn sessions_list_filters() {
    let s = store();
    s.add("mixed.jsonl", MIXED);
    s.add("tasks.jsonl", TASKS);
    index::ensure(&s.conn, &s.archive).unwrap();
    assert_eq!(sessions(&s.conn, None, None, 50).unwrap().len(), 2);
    let greeting = sessions(&s.conn, Some("greeting"), None, 50).unwrap();
    // review STO-15: `%` and `_` typed into the sessions filter are letters, not wildcards:
    // "%" matched every session and "f_x" matched "Fix" before
    assert_eq!(sessions(&s.conn, Some("%"), None, 50).unwrap().len(), 0);
    assert_eq!(sessions(&s.conn, Some("f_x"), None, 50).unwrap().len(), 0);
    assert_eq!(
        greeting.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        [MIXED]
    );
    assert_eq!(greeting[0].turns, 3);
}

#[test]
fn sessions_of_a_local_day_are_counted_at_its_offset() {
    // review PRO-8 = STO-2: the day is filtered in SQL, with the bounds `local_day` uses
    use ccvista_core::store::search::local_day;
    let s = store();
    let two_east = chrono::FixedOffset::east_opt(2 * 3600).unwrap();
    for (id, started) in [
        ("late", "2026-11-01T21:59:59.000Z"), // 23:59:59 on 1 November there
        ("early", "2026-11-01T22:30:00.000Z"), // 00:30 on 2 November there
    ] {
        s.conn
            .execute(
                "INSERT INTO sessions(id, started, last_update) VALUES (?1, ?2, ?2)",
                [id, started],
            )
            .unwrap();
        assert!(local_day(started, two_east).is_some());
    }
    let on = |day: &str| -> Vec<String> {
        sessions(&s.conn, None, Some((day, two_east)), 50)
            .unwrap()
            .into_iter()
            .map(|r| r.id)
            .collect()
    };
    assert_eq!(on("2026-11-01"), ["late"]);
    assert_eq!(on("2026-11-02"), ["early"]);
    assert!(on("not a day").is_empty());
}

#[test]
fn notes_and_bookmarks_are_kept_and_searchable() {
    let s = store();
    notes::notes_set(&s.conn, "s1", "remember the zebra migration").unwrap();
    assert_eq!(
        notes::notes_get(&s.conn, "s1").unwrap(),
        "remember the zebra migration"
    );
    assert_eq!(notes::notes_get(&s.conn, "nope").unwrap(), "");
    assert_eq!(search(&s.conn, "zebra", &opts()).unwrap()[0].kind, "notes");
    assert!(notes::toggle_mark(&s.conn, "s1", 3, None, "  fix   the bug ").unwrap());
    assert!(notes::toggle_mark(&s.conn, "s1", 1, Some(7), "line").unwrap());
    let marks = notes::marks(&s.conn, "s1").unwrap();
    assert_eq!(
        marks.iter().map(|m| (m.turn, m.line)).collect::<Vec<_>>(),
        [(1, Some(7)), (3, None)]
    );
    assert_eq!(marks[1].label, "fix the bug");
    assert_eq!(notes::next_mark(&marks, Some(1)).unwrap().turn, 3);
    assert_eq!(
        notes::next_mark(&marks, Some(3)).unwrap().turn,
        1,
        "wraps around"
    );
    assert!(
        !notes::toggle_mark(&s.conn, "s1", 3, None, "").unwrap(),
        "again removes it"
    );
    notes::set_marks(&s.conn, "s1", &[2, 5]).unwrap();
    let turns: Vec<i64> = notes::marks(&s.conn, "s1")
        .unwrap()
        .iter()
        .map(|m| m.turn)
        .collect();
    assert_eq!(turns, [1, 2, 5]);
}

#[test]
fn layouts_and_settings() {
    let s = store();
    let tree = json!({"split": "right", "size": 0.6, "first": {"view": "commands"}, "second": {"view": "diffs"}});
    layouts::put(&s.conn, "last", &tree).unwrap();
    assert_eq!(layouts::list(&s.conn).unwrap(), ["last"]);
    assert_eq!(layouts::get(&s.conn, "last").unwrap(), Some(tree));
    assert!(layouts::delete(&s.conn, "last").unwrap());
    assert_eq!(layouts::get(&s.conn, "last").unwrap(), None);
    let values = [
        ("theme".to_string(), json!("dark")),
        ("follow_again_seconds".to_string(), json!(30)),
    ]
    .into();
    settings::put(&s.conn, &values).unwrap();
    assert_eq!(settings::get_all(&s.conn).unwrap(), values);
    settings::put(&s.conn, &[("theme".to_string(), json!(null))].into()).unwrap();
    assert!(
        !settings::get_all(&s.conn).unwrap().contains_key("theme"),
        "null goes back to the default"
    );
}

#[test]
fn the_old_finding_switch_reads_as_both_new_ones() {
    // owner's note 7: `notify.finding` (an older config) stands for `notify.danger` and
    // `notify.secret` while they are unset; a new one set wins
    let s = store();
    settings::put(
        &s.conn,
        &[("notify.finding".to_string(), json!(false))].into(),
    )
    .unwrap();
    let all = settings::get_all(&s.conn).unwrap();
    assert_eq!(
        (all.get("notify.danger"), all.get("notify.secret")),
        (Some(&json!(false)), Some(&json!(false)))
    );
    settings::put(
        &s.conn,
        &[("notify.secret".to_string(), json!(true))].into(),
    )
    .unwrap();
    let all = settings::get_all(&s.conn).unwrap();
    assert_eq!(all.get("notify.secret"), Some(&json!(true)));
    assert_eq!(all.get("notify.danger"), Some(&json!(false)));
}

#[test]
fn the_windows_open_at_quit_are_read_back() {
    // owner's note 10: the app saves the labels at quit and opens them again at start
    let dir = TempDir::new();
    assert!(
        settings::windows_open(&dir.join("")).is_empty(),
        "no database yet"
    );
    let conn = db::open(&ccvista_core::store::db_path(&dir.join(""))).unwrap();
    settings::put(
        &conn,
        &[("windows.open".to_string(), json!(["w2", "w4"]))].into(),
    )
    .unwrap();
    assert_eq!(settings::windows_open(&dir.join("")), ["w2", "w4"]);
    settings::put(&conn, &[("windows.open".to_string(), json!("w2"))].into()).unwrap();
    assert!(
        settings::windows_open(&dir.join("")).is_empty(),
        "not a list"
    );
}

#[test]
fn approvals_become_allow_rules() {
    let s = store();
    let now = LATER;
    for (cmd, age) in [
        ("uv run pytest -q tests", 1.0),
        ("uv run pytest", 2.0),
        ("git push origin main", 3.0),
        ("FOO=1 make build", 4.0),
        ("ls -la", 9.0 * 86400.0),
    ] {
        settings::record_approval(&s.conn, Some("/p"), cmd, now - age).unwrap();
    }
    // ties keep the order first seen, oldest first
    let rules: Vec<(String, u64)> = settings::suggest(&s.conn, Some(7.0), now)
        .unwrap()
        .into_iter()
        .map(|x| (x.rule, x.count))
        .collect();
    assert_eq!(
        rules,
        [
            ("Bash(uv run pytest:*)".to_string(), 2),
            ("Bash(make build:*)".to_string(), 1),
            ("Bash(git push:*)".to_string(), 1),
        ]
    );
    assert_eq!(
        settings::prefix("python3 -m pytest -x"),
        "python3 -m pytest"
    );
    assert_eq!(settings::prefix("npm test && npm run lint"), "npm test");
}

#[test]
fn retention_removes_only_what_it_should() {
    let s = store();
    let tasks = s.add("tasks.jsonl", TASKS);
    s.add("mixed.jsonl", MIXED);
    index::ensure(&s.conn, &s.archive).unwrap();
    notes::notes_set(&s.conn, TASKS, "keep me").unwrap();
    set_mtime(&tasks, LATER - 40.0 * 86400.0); // no meta: the mtime is its age
    // the diffs Ctrl+O wrote for each session (owner's note 11)
    let diffs = s.archive.parent().unwrap().join("diffs");
    std::fs::create_dir_all(&diffs).unwrap();
    let tasks_diff = diffs.join(format!("{TASKS}-_x_a.py.diff"));
    let mixed_diff = diffs.join(format!("{MIXED}-_x_a.py.diff"));
    for f in [&tasks_diff, &mixed_diff] {
        std::fs::write(f, "--- a/a.py\n").unwrap();
    }
    let dry = clean_archive(
        &s.archive,
        Some(&s.conn),
        Some(30.0),
        None,
        &[],
        true,
        LATER,
    );
    assert_eq!(
        dry.iter()
            .map(|a| a.session_id.as_str())
            .collect::<Vec<_>>(),
        [TASKS]
    );
    assert!(
        tasks.exists() && tasks_diff.exists(),
        "a dry run removes nothing"
    );
    let gone = clean_archive(
        &s.archive,
        Some(&s.conn),
        Some(30.0),
        None,
        &[],
        false,
        LATER,
    );
    assert_eq!(gone.len(), 1);
    assert!(
        !tasks.exists() && s.archive.join(format!("{MIXED}.jsonl")).exists(),
        "the recent one stays"
    );
    assert!(
        !tasks_diff.exists() && mixed_diff.exists(),
        "a removed session's diffs go with it"
    );
    assert_eq!(
        s.count(&format!(
            "SELECT count(*) FROM fts_commands WHERE session_id = '{TASKS}'"
        )),
        0
    );
    assert_eq!(
        notes::notes_get(&s.conn, TASKS).unwrap(),
        "keep me",
        "notes stay"
    );
    let keep = search(&s.conn, "keep", &opts()).unwrap();
    assert_eq!(keep.len(), 1, "and stay searchable");
    index::reindex(&s.conn, &s.archive).unwrap();
    let keep = search(&s.conn, "keep", &opts()).unwrap();
    assert_eq!(keep.len(), 1, "reindex keeps them too");
    let all = clean_archive(
        &s.archive,
        Some(&s.conn),
        None,
        Some(0.0),
        &[],
        false,
        LATER,
    );
    assert!(
        all.is_empty(),
        "nothing updated in the last 24 hours goes, even over the size limit"
    );
}

#[test]
fn a_limit_of_zero_is_no_limit_for_every_caller() {
    // changes.md A2 (2026-12-11): `ccvista clean --archive-days 0` passed Some(0.0) through
    // and removed every old session, while the hub mapped 0 to None; the rule is the
    // function's now, so SECURITY's "0 for no limit" holds for both
    let s = store();
    let old = LATER - 40.0 * 86400.0;
    for (fixture, id) in [("tasks.jsonl", TASKS), ("mixed.jsonl", MIXED)] {
        let log = s.add(fixture, id);
        set_mtime(&log, old);
    }
    for (days, max_mb) in [
        (Some(0.0), None),
        (None, Some(0.0)),
        (Some(0.0), Some(0.0)),
        (Some(-1.0), Some(-5.0)),
    ] {
        let gone = clean_archive(&s.archive, None, days, max_mb, &[], true, LATER);
        assert!(gone.is_empty(), "{days:?} {max_mb:?}: {gone:?}");
    }
    let gone = clean_archive(&s.archive, None, Some(30.0), None, &[], true, LATER);
    assert_eq!(gone.len(), 2, "a real limit still removes the old ones");
}

#[test]
fn a_kept_session_and_a_kept_project_survive_the_retention() {
    // owner's note 16: keep stops the retention, for one session or a whole folder
    use ccvista_core::store::archive::{mark_kept, set_kept};
    use ccvista_core::store::search::SessionRow;
    let s = store();
    let old = LATER - 40.0 * 86400.0;
    for (fixture, id) in [
        ("tasks.jsonl", TASKS),
        ("mixed.jsonl", MIXED),
        ("claims.jsonl", "claims"),
    ] {
        let log = s.add(fixture, id);
        set_mtime(&log, old);
    }
    set_kept(&s.archive, TASKS, true).unwrap();
    assert!(s.archive.join(format!("{TASKS}.keep")).exists());
    // a meta.json without a time: the log's mtime stays its age
    std::fs::write(
        s.archive.join(format!("{MIXED}.meta.json")),
        json!({"project": "/p/keep"}).to_string(),
    )
    .unwrap();
    let keep = ["/p/keep".to_string()];
    let gone = clean_archive(&s.archive, None, Some(30.0), None, &keep, false, LATER);
    let ids: Vec<&str> = gone.iter().map(|a| a.session_id.as_str()).collect();
    assert_eq!(ids, ["claims"]);
    assert!(s.archive.join(format!("{TASKS}.jsonl")).exists());
    assert!(s.archive.join(format!("{MIXED}.jsonl")).exists());
    // no longer kept: it goes
    set_kept(&s.archive, TASKS, false).unwrap();
    let gone = clean_archive(&s.archive, None, Some(30.0), None, &keep, false, LATER);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].session_id, TASKS);
    // the sessions list's marks
    set_kept(&s.archive, MIXED, true).unwrap();
    let row = |id: &str, project: &str| SessionRow {
        id: id.into(),
        started: None,
        last_update: None,
        project: Some(project.into()),
        title: None,
        turns: 0,
        cost: None,
        size: 0,
        kept: false,
        project_kept: false,
    };
    let mut rows = vec![row(MIXED, "/p/keep"), row("other", "/p/other")];
    mark_kept(&mut rows, &s.archive, &keep);
    let marks: Vec<(bool, bool)> = rows.iter().map(|r| (r.kept, r.project_kept)).collect();
    assert_eq!(marks, [(true, true), (false, false)]);
}

#[test]
fn deleting_an_archived_session_removes_its_files_and_rows_and_its_notes_when_asked() {
    // owner's note 16: the user deletes a session from the sessions screen
    use ccvista_core::store::archive::{Refused, delete_session, set_kept};
    let s = store();
    s.add("mixed.jsonl", MIXED);
    s.add("tasks.jsonl", TASKS);
    index::ensure(&s.conn, &s.archive).unwrap();
    notes::notes_set(&s.conn, MIXED, "keep me").unwrap();
    notes::notes_set(&s.conn, TASKS, "and me").unwrap();
    notes::replace_marks(&s.conn, TASKS, &[(1, None, "here".into())]).unwrap();
    set_kept(&s.archive, MIXED, true).unwrap(); // kept: the retention's, not the user's
    std::fs::write(s.archive.join(format!("{MIXED}.meta.json")), "{}").unwrap();
    std::fs::create_dir_all(s.archive.join(MIXED).join("tool-results")).unwrap();
    std::fs::write(s.archive.join(MIXED).join("tool-results/a.txt"), "x").unwrap();
    let diffs = s.archive.parent().unwrap().join("diffs");
    std::fs::create_dir_all(&diffs).unwrap();
    std::fs::write(diffs.join(format!("{MIXED}-_x_a.py.diff")), "").unwrap();
    assert_eq!(delete_session(&s.archive, &s.conn, MIXED, false), Ok(()));
    for gone in [
        format!("{MIXED}.jsonl"),
        format!("{MIXED}.meta.json"),
        format!("{MIXED}.keep"),
        MIXED.to_string(),
    ] {
        assert!(!s.archive.join(&gone).exists(), "{gone}");
    }
    assert!(!diffs.join(format!("{MIXED}-_x_a.py.diff")).exists());
    assert_eq!(
        s.count(&format!(
            "SELECT count(*) FROM sessions WHERE id = '{MIXED}'"
        )),
        0
    );
    assert_eq!(
        s.count(&format!(
            "SELECT count(*) FROM fts_commands WHERE session_id = '{MIXED}'"
        )),
        0
    );
    assert_eq!(notes::notes_get(&s.conn, MIXED).unwrap(), "keep me");
    assert!(
        s.archive.join(format!("{TASKS}.jsonl")).exists(),
        "the other stays"
    );
    // with its notes and bookmarks
    assert_eq!(delete_session(&s.archive, &s.conn, TASKS, true), Ok(()));
    assert_eq!(notes::notes_get(&s.conn, TASKS).unwrap(), "");
    assert_eq!(
        s.count(&format!(
            "SELECT count(*) FROM bookmarks WHERE session_id = '{TASKS}'"
        )),
        0
    );
    assert_eq!(
        s.count(&format!(
            "SELECT count(*) FROM fts_notes WHERE session_id = '{TASKS}'"
        )),
        0
    );
    // one a recorder holds is refused
    let log = s._tmp.join("live.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "live", &s.archive);
    assert!(r.poll(None) > 0);
    assert_eq!(
        delete_session(&s.archive, &s.conn, "live", false),
        Err(Refused::Held)
    );
    assert!(s.archive.join("live.jsonl").exists());
}

#[test]
fn the_vacuum_runs_beside_a_connection_in_a_read_and_frees_the_pages() {
    // owner's note 16: after a delete, on its own connection, the hub's left open
    use ccvista_core::store::archive::delete_session;
    let s = store();
    s.add("mixed.jsonl", MIXED);
    index::ensure(&s.conn, &s.archive).unwrap();
    // pages enough to free: a fixture's rows fit in each table's first page
    let text = "note ".repeat(1000);
    for i in 0..50 {
        notes::notes_set(&s.conn, &format!("gone-{i}"), &text).unwrap();
    }
    delete_session(&s.archive, &s.conn, MIXED, true).unwrap();
    for i in 0..50 {
        delete_session(&s.archive, &s.conn, &format!("gone-{i}"), true).unwrap();
    }
    assert!(
        s.count("PRAGMA freelist_count") > 0,
        "the deletes freed pages"
    );
    s.conn.execute_batch("BEGIN").unwrap();
    assert_eq!(s.count("SELECT count(*) FROM sessions"), 0);
    db::vacuum(&s._tmp.join("ccvista.sqlite")).unwrap();
    s.conn.execute_batch("COMMIT").unwrap();
    assert_eq!(s.count("PRAGMA freelist_count"), 0);
}

#[test]
fn reindex_rebuilds_the_same_rows() {
    let s = store();
    s.add("mixed.jsonl", MIXED);
    s.add("claims.jsonl", "claims");
    index::ensure(&s.conn, &s.archive).unwrap();
    let dump = |conn: &Connection| -> Vec<String> {
        let mut out = Vec::new();
        for table in [
            "sessions",
            "turns",
            "prompts",
            "answers",
            "calls",
            "files",
            "file_versions",
            "tests",
            "findings",
        ] {
            let mut stmt = conn
                .prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2, 3"))
                .unwrap();
            let n = stmt.column_count();
            let rows = stmt
                .query_map([], |r| {
                    Ok((0..n)
                        .map(|i| format!("{:?}", r.get_ref(i).unwrap()))
                        .collect::<Vec<_>>()
                        .join("|"))
                })
                .unwrap();
            out.extend(rows.map(|r| format!("{table}:{}", r.unwrap())));
        }
        out
    };
    let before = dump(&s.conn);
    assert!(
        before.iter().any(|r| r.starts_with("findings:")),
        "the watchers' findings are indexed"
    );
    assert_eq!(index::reindex(&s.conn, &s.archive).unwrap(), 2);
    assert_eq!(dump(&s.conn), before);
}

#[test]
#[ignore]
fn search_over_a_hundred_sessions_is_fast() {
    let s = store();
    let mixed = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    for i in 0..100 {
        let id = format!("{i:08}-0000-4000-8000-000000000000");
        s.add_text(
            &id,
            &mixed.replace("11111111-2222-4333-8444-555555555555", &id),
        );
    }
    index::ensure(&s.conn, &s.archive).unwrap();
    let start = Instant::now();
    let hits = search(
        &s.conn,
        "pytest",
        &SearchOptions {
            limit: 50,
            ..opts()
        },
    )
    .unwrap();
    let took = start.elapsed();
    assert_eq!(hits.len(), 50);
    println!("search over 100 sessions: {took:?}");
    // review STO-17: a wall-clock budget, so this test is `--ignored` and `make bench`
    // runs it in --release; a loaded debug machine fails it for reasons not the search's
    assert!(took.as_secs_f64() < budget(0.1), "search took {took:?}");
}

#[test]
fn a_regex_search_gives_the_newest_hits_across_kinds_up_to_the_limit() {
    // review STO-5 (performance: the rows are ordered in SQL and read only until the
    // limit is reached, not all loaded and sorted); the behaviour it must keep: newest
    // session first, then the latest line, across kinds, at most `limit`
    let s = store();
    let line = |ts: &str, v: serde_json::Value| {
        let mut v = v;
        v["timestamp"] = serde_json::Value::String(ts.into());
        format!("{v}\n")
    };
    for (id, day) in [("old", "21"), ("mid", "22"), ("new", "23")] {
        let ts = format!("2026-11-{day}T10:00:00.000Z");
        let mut text = line(
            &ts,
            serde_json::json!({"type": "user", "message": {"role": "user", "content": format!("read main.rs of {id}")}}),
        );
        text += &line(
            &ts,
            serde_json::json!({"type": "assistant", "message": {"stop_reason": "tool_use", "content": [
                {"type": "tool_use", "id": format!("c_{id}"), "name": "Bash", "input": {"command": format!("cat main.rs # {id}")}}]}}),
        );
        s.add_text(id, &text);
    }
    index::ensure(&s.conn, &s.archive).unwrap();
    let three = SearchOptions {
        limit: 3,
        ..kinds(&["commands", "prompts"])
    };
    let hits = search(&s.conn, "main.rs", &three).unwrap();
    let got: Vec<(&str, &str)> = hits
        .iter()
        .map(|h| (h.session_id.as_str(), h.kind.as_str()))
        .collect();
    assert_eq!(
        got,
        [("new", "commands"), ("new", "prompts"), ("mid", "commands")],
        "{hits:?}"
    );
}

#[test]
fn a_line_longer_than_a_chunk_is_archived() {
    // review STO-7: with no newline in the CHUNK bytes after the archive's end, copy
    // returned 0 for good: the archive and the index froze at a long line (pasted images)
    use ccvista_core::store::archive::CHUNK;
    let s = store();
    let log = s._tmp.join("long.jsonl");
    let big = "x".repeat(CHUNK + 1024);
    let mut text = String::from(
        "{\"type\": \"user\", \"timestamp\": \"2026-11-24T10:00:00.000Z\", \"message\": {\"content\": \"first\"}}\n",
    );
    text += &format!(
        "{{\"type\": \"user\", \"timestamp\": \"2026-11-24T10:00:01.000Z\", \"message\": {{\"content\": \"{big}\"}}}}\n"
    );
    text += "{\"type\": \"user\", \"timestamp\": \"2026-11-24T10:00:02.000Z\", \"message\": {\"content\": \"after the long line\"}}\n";
    std::fs::write(&log, &text).unwrap();
    let mut r = Recorder::new(&log, "long-session", &s.archive);
    for _ in 0..4 {
        r.poll(Some(&s.conn));
    }
    assert_eq!(
        std::fs::metadata(r.archive()).unwrap().len(),
        text.len() as u64,
        "the archive got past the long line"
    );
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'long-session'"),
        3
    );
}

#[test]
fn without_a_database_the_recorder_keeps_no_index_rows() {
    // review STO-10: with no database every prompt, answer, command and finding was
    // queued for a flush that never came, for as long as recording ran
    let s = store();
    let log = s._tmp.join("nodb.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "no-db", &s.archive);
    assert!(r.poll(None) > 0, "it still archives");
    assert_eq!(r.pending_rows(), 0, "nothing waits for a database");
}

#[test]
fn a_change_is_found_by_its_normalized_path() {
    // review STO-11: file_versions keeps the normalized path, diffs_for the tool's raw
    // file_path; "/p/src/../a.py" never equalled "/p/a.py", so the history pane said
    // the change was not in the log any more
    let s = store();
    let log = s.add_text(
        "raw-path",
        concat!(
            "{\"type\": \"assistant\", \"timestamp\": \"2026-11-24T10:00:00.000Z\", \"message\": {\"stop_reason\": \"tool_use\", \"content\": [{\"type\": \"tool_use\", \"id\": \"w1\", \"name\": \"Write\", \"input\": {\"file_path\": \"/p/src/../a.py\", \"content\": \"print(1)\\n\"}}]}}\n",
            "{\"type\": \"user\", \"timestamp\": \"2026-11-24T10:00:01.000Z\", \"message\": {\"content\": [{\"type\": \"tool_result\", \"tool_use_id\": \"w1\", \"content\": \"File created\"}]}}\n",
        ),
    );
    let diffs = ccvista_core::store::change::change(&log, "w1", "/p/a.py").unwrap();
    assert_eq!(diffs.len(), 1, "{diffs:?}");
}

#[test]
fn the_day_view_takes_the_sessions_that_started_in_its_window() {
    // review STO-13: the window was on last_update, so a session that started before it
    // and went on inside it showed on its old start day, outside the window
    use ccvista_core::store::search::days;
    let s = store();
    let line = |ts: &str, text: &str| {
        format!(
            "{{\"type\": \"user\", \"timestamp\": \"{ts}\", \"message\": {{\"content\": \"{text}\"}}}}\n"
        )
    };
    s.add_text(
        "long-running",
        &(line("2026-11-14T10:00:00.000Z", "start")
            + &line("2026-11-25T10:00:00.000Z", "still here")),
    );
    s.add_text("recent", &line("2026-11-25T09:00:00.000Z", "new work"));
    index::ensure(&s.conn, &s.archive).unwrap();
    let now = 1_795_651_200.0; // 2026-11-26T00:00:00Z
    let utc = chrono::FixedOffset::east_opt(0).unwrap();
    let rows = days(&s.conn, 2.0, now, utc).unwrap();
    let got: Vec<(&str, i64)> = rows
        .iter()
        .map(|r| (r.day.as_str(), r.sessions as i64))
        .collect();
    assert_eq!(got, [("2026-11-25", 1)]);
}

#[test]
fn a_lock_a_recorder_holds_is_never_removed() {
    // review STO-14: `clean` probed a lock, then unlinked it; a recorder taking it in
    // between lost it, and a third could create a fresh one and record too (two writers
    // on one archive). The removal itself must refuse a held lock.
    use ccvista_core::store::archive::remove_free_lock;
    let s = store();
    let log = s._tmp.join("held.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "held", &s.archive);
    r.poll(None);
    assert!(r.owner);
    let lock = s.archive.join("held.lock");
    assert!(!remove_free_lock(&s.archive, "held"), "a held lock is kept");
    assert!(lock.exists());
    drop(r);
    assert!(remove_free_lock(&s.archive, "held"), "a free one goes");
    assert!(!lock.exists());
}

#[test]
fn a_project_filter_is_a_folder_not_a_like_pattern() {
    // review STO-15: `_` and `%` in a folder name were LIKE wildcards, and LIKE ignores
    // ASCII case: /work/my_app also took /work/myXapp and /Work/My_app
    use ccvista_core::store::search::history;
    let s = store();
    for (id, cwd) in [
        ("mine", "/work/my_app"),
        ("other", "/work/myXapp"),
        ("upper", "/Work/My_app"),
        ("deeper", "/work/myXapp/sub"),
    ] {
        s.add_text(
            id,
            &format!(
                concat!(
                    "{{\"type\": \"user\", \"cwd\": \"{cwd}\", \"timestamp\": \"2026-11-24T10:00:00.000Z\", \"message\": {{\"content\": \"go\"}}}}\n",
                    "{{\"type\": \"assistant\", \"cwd\": \"{cwd}\", \"timestamp\": \"2026-11-24T10:00:01.000Z\", \"message\": {{\"stop_reason\": \"tool_use\", \"content\": [{{\"type\": \"tool_use\", \"id\": \"w_{id}\", \"name\": \"Write\", \"input\": {{\"file_path\": \"{cwd}/sub/a.py\", \"content\": \"x = 1\\n\"}}}}]}}}}\n",
                    "{{\"type\": \"user\", \"cwd\": \"{cwd}\", \"timestamp\": \"2026-11-24T10:00:02.000Z\", \"message\": {{\"content\": [{{\"type\": \"tool_result\", \"tool_use_id\": \"w_{id}\", \"content\": \"File created\"}}]}}}}\n",
                ),
                cwd = cwd,
                id = id
            ),
        );
    }
    index::ensure(&s.conn, &s.archive).unwrap();
    let only = SearchOptions {
        project: Some("/work/my_app".into()),
        ..kinds(&["prompts"])
    };
    let found: Vec<String> = search(&s.conn, "", &only)
        .unwrap()
        .into_iter()
        .map(|h| h.session_id)
        .collect();
    assert_eq!(found, ["mine"], "sessions of /work/my_app");
    let changed: Vec<String> = history(&s.conn, None, Some("/work/my_app"), None, 50)
        .unwrap()
        .into_iter()
        .map(|c| c.session_id)
        .collect();
    assert_eq!(changed, ["mine"], "files under /work/my_app");
}

/// A fixed "now" for these tests (retention, approvals, the archive's mtimes):
/// 2027-01-15, long after every fixture.
const LATER: f64 = 1_800_000_000.0;

#[test]
fn retention_drops_the_seen_lists_of_the_sessions_it_removes() {
    // review BRD-21: `ack:<pane>:<session>` (the errors and tasks panes' cleared entries)
    // were never removed, and every `settings` frame carries them all
    let s = store();
    let now = 2_000_000_000.0;
    let tasks = s.add("tasks.jsonl", TASKS);
    let mixed = s.add("mixed.jsonl", MIXED);
    set_mtime(&tasks, now - 40.0 * 86400.0);
    set_mtime(&mixed, now - 3600.0);
    let list = |ids: &[&str]| serde_json::json!(ids);
    settings::put(
        &s.conn,
        &[
            (format!("ack:errors:{TASKS}"), list(&["1", "2"])),
            (format!("ack:tasks:{TASKS}"), list(&["b1"])),
            (format!("ack:errors:{MIXED}"), list(&["3"])),
            ("theme".to_string(), serde_json::json!("dark")),
        ]
        .into(),
    )
    .unwrap();
    let gone = clean_archive(&s.archive, Some(&s.conn), Some(30.0), None, &[], false, now);
    assert_eq!(gone.len(), 1);
    let keys: Vec<String> = settings::get_all(&s.conn).unwrap().into_keys().collect();
    assert_eq!(keys, [format!("ack:errors:{MIXED}"), "theme".to_string()]);
}

#[test]
fn retention_never_removes_a_session_a_recorder_holds() {
    // review STO-17: clean_archive's "never one a recorder holds" had no test
    let s = store();
    let log = s._tmp.join("held.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "held-one", &s.archive);
    r.poll(Some(&s.conn));
    assert!(r.owner);
    let free = s.add("tasks.jsonl", "free-one");
    set_mtime(&free, LATER - 60.0 * 86_400.0);
    let gone = clean_archive(
        &s.archive,
        Some(&s.conn),
        Some(30.0),
        None,
        &[],
        false,
        LATER,
    );
    let ids: Vec<&str> = gone.iter().map(|a| a.session_id.as_str()).collect();
    assert_eq!(ids, ["free-one"]);
    assert!(s.archive.join("held-one.jsonl").exists());
    assert!(s.archive.join("held-one.lock").exists());
}

#[test]
fn retention_never_removes_a_session_in_use() {
    // issue 39 (the fourth sweep, 7): a replayed session has no recorder and no lock
    let s = store();
    for id in ["replayed", "free-one"] {
        let log = s.add("tasks.jsonl", id);
        set_mtime(&log, LATER - 60.0 * 86_400.0);
    }
    let in_use = std::collections::HashSet::from(["replayed".to_string()]);
    // by age, and by size (a limit under any session's size)
    for (days, max_mb) in [(Some(30.0), None), (None, Some(0.000_001))] {
        let gone = clean_archive_except(
            &s.archive,
            Some(&s.conn),
            days,
            max_mb,
            &[],
            &in_use,
            true,
            LATER,
        );
        let ids: Vec<&str> = gone.iter().map(|a| a.session_id.as_str()).collect();
        assert_eq!(ids, ["free-one"], "{days:?} {max_mb:?}");
    }
    // without the list both go, as before
    let gone = clean_archive(
        &s.archive,
        Some(&s.conn),
        Some(30.0),
        None,
        &[],
        true,
        LATER,
    );
    assert_eq!(gone.len(), 2);
}

#[test]
fn retention_by_size_removes_the_oldest_until_under_the_limit() {
    // review STO-17: `max_mb` was tested only with every session recent
    let s = store();
    let mut paths = Vec::new();
    for (i, (fixture, id)) in [
        ("tasks.jsonl", "oldest"),
        ("mixed.jsonl", "middle"),
        ("todowrite.jsonl", "newest"),
    ]
    .into_iter()
    .enumerate()
    {
        let p = s.add(fixture, id);
        set_mtime(&p, LATER - (90.0 - 10.0 * i as f64) * 86_400.0);
        paths.push(p);
    }
    let newest = std::fs::metadata(&paths[2]).unwrap().len() as f64;
    let mb = newest / (1024.0 * 1024.0);
    let gone = clean_archive(&s.archive, Some(&s.conn), None, Some(mb), &[], false, LATER);
    let ids: Vec<&str> = gone.iter().map(|a| a.session_id.as_str()).collect();
    assert_eq!(
        ids,
        ["oldest", "middle"],
        "the oldest first, until under the limit"
    );
    assert!(paths[2].exists() && !paths[0].exists() && !paths[1].exists());
}

#[test]
fn the_recorder_copies_only_task_output_files() {
    // review STO-D1: the recorder copied every file a <task-notification>'s
    // <output-file> named, every 5 s; a log line could name any file. Task outputs are
    // `*.output` files.
    let s = store();
    let out = s._tmp.join("b1.output");
    let other = s._tmp.join("notes.txt");
    std::fs::write(&out, "built\n").unwrap();
    std::fs::write(&other, "private\n").unwrap();
    let note = |task: &str, file: &std::path::Path| {
        json!({"type": "user", "timestamp": "2026-11-24T10:00:01.000Z", "message": {"content": format!(
            "<task-notification><task-id>{task}</task-id><output-file>{}</output-file><status>completed</status><summary>done</summary></task-notification>",
            file.display())}})
        .to_string()
            + "\n"
    };
    let log = s._tmp.join("tasks-log.jsonl");
    std::fs::write(&log, note("b1", &out) + &note("b2", &other)).unwrap();
    let mut r = Recorder::new(&log, "copies", &s.archive);
    r.poll(None);
    let tasks = s.archive.join("copies").join("tasks");
    assert!(tasks.join("b1.output").exists(), "a task's output is kept");
    assert!(
        !tasks.join("notes.txt").exists(),
        "another file is not copied"
    );
}

#[cfg(unix)]
#[test]
fn an_atomic_write_keeps_a_link_and_the_files_mode_and_leaves_no_temp_file() {
    // review SYS-3: settings.json kept as a link into a dotfiles folder, mode 0600: the
    // rename replaced the link with a plain file of the umask's mode (0644), and a failed
    // rename left the temp file next to it
    use ccvista_core::store::archive::write_atomic;
    use std::os::unix::fs::PermissionsExt;
    let tmp = TempDir::new();
    let dotfiles = tmp.join("dotfiles");
    std::fs::create_dir_all(&dotfiles).unwrap();
    let real = dotfiles.join("settings.json");
    std::fs::write(&real, "{}").unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
    let claude = tmp.join("claude");
    std::fs::create_dir_all(&claude).unwrap();
    let link = claude.join("settings.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write_atomic(&link, b"{\"hooks\": {}}\n").unwrap();
    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link stays a link"
    );
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "{\"hooks\": {}}\n");
    let mode = std::fs::metadata(&real).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "the file keeps its mode");
    // a rename that fails (a folder is in the way) leaves nothing behind
    let blocked = claude.join("taken");
    std::fs::create_dir_all(blocked.join("inside")).unwrap();
    assert!(write_atomic(&blocked, b"x").is_err());
    let left: Vec<String> = std::fs::read_dir(&claude)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".tmp"))
        .collect();
    assert!(left.is_empty(), "temp files left: {left:?}");
}

#[cfg(unix)]
#[test]
fn an_atomic_write_never_follows_a_link_put_at_its_temp_name() {
    // review SYS-30: the temp file was created with `File::create`, which follows a link
    // at its (predictable) name, writing into the link's target; the rename then put the
    // link itself in place of settings.json
    use ccvista_core::store::archive::write_atomic;
    let tmp = TempDir::new();
    let dir = tmp.join("claude");
    std::fs::create_dir_all(&dir).unwrap();
    let settings = dir.join("settings.json");
    std::fs::write(&settings, "{}").unwrap();
    let elsewhere = tmp.join("elsewhere.txt");
    std::fs::write(&elsewhere, "not yours").unwrap();
    let planted = dir.join(format!(".settings.json.{}.tmp", std::process::id()));
    std::os::unix::fs::symlink(&elsewhere, &planted).unwrap();
    write_atomic(&settings, b"{\"hooks\": {}}\n").unwrap();
    assert_eq!(std::fs::read_to_string(&elsewhere).unwrap(), "not yours");
    let meta = std::fs::symlink_metadata(&settings).unwrap();
    assert!(meta.file_type().is_file(), "settings.json is a plain file");
    assert_eq!(
        std::fs::read_to_string(&settings).unwrap(),
        "{\"hooks\": {}}\n"
    );
    // what was at the temp name is left as it was
    assert!(
        std::fs::symlink_metadata(&planted)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn the_spend_of_a_local_day_and_week() {
    // phase 9.10a: turns' costs summed by their start, at the day view's offset
    use ccvista_core::store::search::{local_day_start, local_week_start, spend};
    let s = store();
    let secs = |ts: &str| parse_ms(ts).unwrap() as f64 / 1000.0;
    // at +02:00: Sunday 23:30, Monday 00:10, Tuesday 12:00 (twice: one without a cost)
    for (session, turn, started, cost) in [
        ("sun", 1, "2026-12-06T21:30:00.000Z", Some(1.0)),
        ("mon", 1, "2026-12-06T22:10:00Z", Some(2.0)),
        ("tue", 1, "2026-12-08T10:00:00.000Z", Some(4.0)),
        ("tue", 2, "2026-12-08T10:30:00.000Z", None),
    ] {
        s.conn
            .execute(
                "INSERT INTO turns(session_id, turn, started, cost) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![session, turn, started, cost],
            )
            .unwrap();
    }
    let plus2 = chrono::FixedOffset::east_opt(2 * 3600).unwrap();
    let now = secs("2026-12-08T11:00:00Z"); // Tuesday 13:00 local
    let today = local_day_start(now, plus2);
    let week = local_week_start(now, plus2);
    assert_eq!(today, secs("2026-12-07T22:00:00Z"), "Tuesday 00:00 local");
    assert_eq!(week, secs("2026-12-06T22:00:00Z"), "Monday 00:00 local");
    assert_eq!(spend(&s.conn, week, today).unwrap(), 2.0, "Monday only");
    assert_eq!(
        spend(&s.conn, today, now).unwrap(),
        4.0,
        "a turn with no cost adds 0"
    );
    assert_eq!(spend(&s.conn, week, now).unwrap(), 6.0, "the week's two");
    // at -05:00 the week starts on Monday too, from any day of it
    let minus5 = chrono::FixedOffset::west_opt(5 * 3600).unwrap();
    let monday = secs("2026-12-07T05:00:00Z");
    for now in [
        "2026-12-07T05:30:00Z", // Monday 00:30
        "2026-12-08T18:00:00Z", // Tuesday 13:00
        "2026-12-14T04:00:00Z", // Sunday 23:00
    ] {
        assert_eq!(local_week_start(secs(now), minus5), monday, "{now}");
    }
    assert_eq!(
        local_week_start(secs("2026-12-14T05:00:00Z"), minus5),
        secs("2026-12-14T05:00:00Z"),
        "the next Monday"
    );
}

#[test]
fn a_flush_that_fails_keeps_its_rows_for_the_next_one() {
    // issue 31: `flush` emptied its pending rows before writing, so a write that failed
    // (the database busy during a VACUUM or a reindex) dropped that chunk's prompts,
    // commands and findings from search for good
    let conn = db::open_in_memory().unwrap();
    let bytes = std::fs::read(fixtures().join("mixed.jsonl")).unwrap();
    let (adapter, events) = common::parse_bytes(&bytes);
    use ccvista_core::adapter::Adapter as _;
    let mut indexer = index::Indexer::new("s1");
    indexer.feed(&events, adapter.meta(), bytes.len() as u64);
    let waiting = indexer.pending_rows();
    assert!(waiting > 0);
    // the database refuses writes
    conn.execute_batch("PRAGMA query_only = ON").unwrap();
    assert!(indexer.flush(&conn).is_err());
    assert_eq!(indexer.pending_rows(), waiting, "nothing dropped");
    // and takes them again: everything is there, once
    conn.execute_batch("PRAGMA query_only = OFF").unwrap();
    indexer.flush(&conn).unwrap();
    assert_eq!(indexer.pending_rows(), 0);
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(count("prompts"), 3);
    assert_eq!(count("fts_prompts"), 3, "not twice");
    assert_eq!(count("sessions"), 1);
}

#[test]
fn a_log_two_processes_append_to_is_archived_whole() {
    // issue 15: the same session open in two Claude Code processes, both appending to
    // one log. Each appends whole lines; a poll may come when one has written half of
    // its line. Nothing is skipped and nothing is copied twice
    use std::io::Write;
    let s = store();
    let log = s._tmp.join("two.jsonl");
    std::fs::write(&log, b"").unwrap();
    let open = || std::fs::OpenOptions::new().append(true).open(&log).unwrap();
    let (mut a, mut b) = (open(), open());
    let line = |who: &str, n: usize| {
        format!(
            "{{\"type\": \"user\", \"timestamp\": \"2026-11-24T10:{:02}:{:02}.000Z\", \"message\": {{\"content\": \"{who} says {n}\"}}}}\n",
            n / 60,
            n % 60
        )
    };
    let mut r = Recorder::new(&log, "two", &s.archive);
    for n in 0..40 {
        let (text, other) = (line("a", 2 * n), line("b", 2 * n + 1));
        // a writes half of its line, the recorder looks, a finishes, b writes all of its
        let half = text.len() / 2;
        a.write_all(&text.as_bytes()[..half]).unwrap();
        r.poll(Some(&s.conn));
        a.write_all(&text.as_bytes()[half..]).unwrap();
        b.write_all(other.as_bytes()).unwrap();
        if n % 3 == 0 {
            r.poll(Some(&s.conn));
        }
    }
    for _ in 0..3 {
        r.poll(Some(&s.conn));
    }
    assert!(r.stopped.is_none(), "{:?}", r.stopped);
    assert_eq!(
        std::fs::read(r.archive()).unwrap(),
        std::fs::read(&log).unwrap(),
        "the archive is the log, byte for byte"
    );
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'two'"),
        80
    );
    assert_eq!(
        s.count("SELECT count(DISTINCT text) FROM prompts WHERE session_id = 'two'"),
        80,
        "each prompt once"
    );
}

#[test]
fn deleting_a_name_that_is_not_a_sessions_id_removes_nothing() {
    // issue 39: `archive.join(".")` is the archive folder: deleting the session "." removed
    // every archived session, kept and recorded ones too
    let s = store();
    s.add("mixed.jsonl", "one");
    s.add("tasks.jsonl", "two");
    let before = |dir: &std::path::Path| {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let had = before(&s.archive);
    assert!(had.len() >= 2, "{had:?}");
    for name in [".", "", "..", "a/b", "./"] {
        assert!(
            ccvista_core::store::archive::delete_session(&s.archive, &s.conn, name, true).is_err(),
            "{name:?}"
        );
        assert_eq!(before(&s.archive), had, "{name:?}");
    }
}

#[test]
fn every_call_of_a_long_session_is_indexed() {
    // issue 31: the calls were read back from the state at the flush, which keeps the
    // newest MAX_ENTRIES: the older ones of a long archive never reached the table
    let s = store();
    let path = s.archive.join("long.jsonl");
    let calls = ccvista_core::state::MAX_ENTRIES + 1;
    common::write_big_log(&path, calls, 2);
    assert!(index::index_file(&s.conn, &path, "long").unwrap());
    assert_eq!(
        s.count("SELECT count(*) FROM calls WHERE session_id = 'long'"),
        calls as i64
    );
    assert_eq!(
        s.count("SELECT count(*) FROM calls WHERE session_id = 'long' AND id = 'toolu_0'"),
        1,
        "the oldest call"
    );
}

/// A prompt's log line.
fn prompt_line(text: &str, second: u32) -> String {
    format!(
        "{{\"type\": \"user\", \"timestamp\": \"2026-11-24T11:00:{second:02}.000Z\", \"message\": {{\"content\": \"{text}\"}}}}\n"
    )
}

#[test]
fn a_write_to_the_archive_cut_short_loses_no_line() {
    // issue 31: a write cut short (disk full) left half a line in the archive; the next
    // poll copied the rest and read it as a line of its own, so that line was in the
    // archive and not in the index (a prompt: later turn numbers one low)
    let s = store();
    let log = s._tmp.join("live.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "cut", &s.archive);
    assert!(r.poll(Some(&s.conn)) > 0);
    let (one, two) = (
        prompt_line("and the docs", 0),
        prompt_line("then the tests", 1),
    );
    common::append(&log, one.as_bytes());
    common::append(&log, two.as_bytes());
    // what a write cut short leaves: the first line and half of the second
    common::append(r.archive(), one.as_bytes());
    common::append(r.archive(), &two.as_bytes()[..two.len() / 2]);
    assert!(r.poll(Some(&s.conn)) > 0);
    assert_eq!(
        std::fs::read(r.archive()).unwrap(),
        std::fs::read(&log).unwrap(),
        "a byte-for-byte mirror"
    );
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'cut'"),
        5,
        "both prompts indexed"
    );
    assert_eq!(
        s.count("SELECT turns FROM sessions WHERE id = 'cut'"),
        5,
        "and counted"
    );
}

#[test]
fn a_takeover_of_an_archive_that_ends_in_half_a_line_loses_no_line() {
    // issue 31: the same half line met by the recorder that takes the archive over
    let s = store();
    let log = s._tmp.join("live.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let (one, two) = (
        prompt_line("and the docs", 0),
        prompt_line("then the tests", 1),
    );
    common::append(&log, one.as_bytes());
    common::append(&log, two.as_bytes());
    let whole = std::fs::read(&log).unwrap();
    let archive = s.archive.join("half.jsonl");
    std::fs::write(&archive, &whole[..whole.len() - two.len() / 2]).unwrap();
    let mut r = Recorder::new(&log, "half", &s.archive);
    assert!(r.poll(Some(&s.conn)) > 0);
    assert_eq!(std::fs::read(&archive).unwrap(), whole);
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'half'"),
        5,
        "both prompts indexed"
    );
    assert_eq!(s.count("SELECT turns FROM sessions WHERE id = 'half'"), 5);
}

#[test]
fn an_import_refuses_a_setting_for_a_rule_that_does_not_exist() {
    // issue 38: `settings_put` refuses `rules.<name>.…` for no built-in rule; a file
    // imported wrote it
    use ccvista_core::store::config;
    let s = store();
    let file = json!({"ccvista": 1, "settings": {
        "theme": "dark", "rules.no-such-rule.level": "danger"}});
    let refused = config::plan(&s.conn, &file).unwrap_err();
    assert!(refused.contains("rules.no-such-rule.level"), "{refused}");
    assert!(config::import(&s.conn, &file).is_err());
    assert!(
        settings::get_all(&s.conn).unwrap().is_empty(),
        "nothing of the file is written"
    );
    // a built-in rule's settings and the rules' switch are taken
    let file = json!({"ccvista": 1, "settings": {
        "rules.enabled": false, "rules.sudo.level": "off", "rules.chmod-777.notify": false}});
    assert_eq!(config::import(&s.conn, &file).unwrap().settings.len(), 3);
}

#[test]
fn rows_a_failed_flush_kept_are_written_at_the_next_poll_without_new_lines() {
    // issue 39: the rows a failed flush kept were tried again only when the log grew;
    // a session that had ended stayed without them
    let s = store();
    let log = s._tmp.join("live.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "retry", &s.archive);
    assert!(r.poll(Some(&s.conn)) > 0);
    common::append(&log, prompt_line("and the docs", 0).as_bytes());
    // the database refuses writes while the line is archived
    s.conn.execute_batch("PRAGMA query_only = ON").unwrap();
    assert!(r.poll(Some(&s.conn)) > 0, "archived all the same");
    s.conn.execute_batch("PRAGMA query_only = OFF").unwrap();
    let prompts = "SELECT count(*) FROM prompts WHERE session_id = 'retry'";
    assert_eq!(s.count(prompts), 3, "the flush failed");
    // the log does not grow again
    assert_eq!(r.poll(Some(&s.conn)), 0);
    assert_eq!(s.count(prompts), 4, "written at the next poll");
    assert_eq!(s.count("SELECT turns FROM sessions WHERE id = 'retry'"), 4);
    assert_eq!(r.poll(Some(&s.conn)), 0);
    assert_eq!(
        s.count("SELECT count(*) FROM fts_prompts WHERE session_id = 'retry'"),
        4,
        "once"
    );
}

#[test]
fn a_session_a_recorder_holds_is_left_to_its_recorder() {
    // sweep 4, finding 6: every reading command of the CLI (`index::ensure`) removed and
    // re-indexed a session whose size differed from its row's, also one a recorder was
    // writing at that moment: its rows went in twice
    let s = store();
    let log = s._tmp.join("held.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "held", &s.archive);
    r.poll(None); // archived, with no database: no row says its size
    assert!(r.owner);
    assert_eq!(
        index::ensure(&s.conn, &s.archive).unwrap(),
        0,
        "held: its recorder indexes it"
    );
    assert_eq!(s.count("SELECT count(*) FROM sessions"), 0);
    // the same for a reindex: the rows its recorder wrote stay
    r.close();
    let mut r = Recorder::new(&log, "held", &s.archive);
    r.poll(Some(&s.conn));
    assert!(r.owner);
    let rows = "SELECT count(*) FROM fts_prompts WHERE session_id = 'held'";
    let had = s.count(rows);
    assert!(had > 0);
    assert_eq!(index::reindex(&s.conn, &s.archive).unwrap(), 0);
    assert_eq!(s.count(rows), had, "a reindex took a held session's rows");
    // free again: indexed as any other
    drop(r);
    common::append(&s.archive.join("held.jsonl"), b"\n");
    assert_eq!(index::ensure(&s.conn, &s.archive).unwrap(), 1);
    assert_eq!(s.count(rows), had);
}

#[test]
fn an_archive_is_indexed_a_chunk_at_a_time() {
    // sweep 4, finding 6: `index_file` read the log whole and kept every event until one
    // write, where the recorder's own re-read goes a chunk at a time (review STO-6). The
    // writes are counted: one for a small log, one per chunk for a long one.
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    let mut s = store();
    let writes = Arc::new(AtomicUsize::new(0));
    let counter = writes.clone();
    let _ = s.conn.commit_hook(Some(move || {
        counter.fetch_add(1, Relaxed);
        false
    }));
    let small = s.archive.join("small.jsonl");
    common::write_big_log(&small, 10, 2_000);
    assert!(index::index_file(&s.conn, &small, "small").unwrap());
    let one = writes.swap(0, Relaxed);
    let big = s.archive.join("big.jsonl");
    let groups = 2_000;
    let (size, _) = common::write_big_log(&big, groups, 2_000);
    let chunk = ccvista_core::store::archive::CHUNK as u64;
    assert!(size > chunk && size < 2 * chunk, "{size}");
    assert!(index::index_file(&s.conn, &big, "big").unwrap());
    let two = writes.load(Relaxed);
    assert_eq!(two, one + 1, "the writes for a log of two chunks");
    // all of it is there, under the file's size
    assert_eq!(
        s.count("SELECT count(*) FROM prompts WHERE session_id = 'big'"),
        groups as i64
    );
    assert_eq!(
        s.count("SELECT count(*) FROM calls WHERE session_id = 'big'"),
        groups as i64
    );
    assert_eq!(
        s.count("SELECT size FROM sessions WHERE id = 'big'"),
        size as i64
    );
    assert_eq!(
        s.count("SELECT turns FROM sessions WHERE id = 'big'"),
        groups as i64
    );
    assert_eq!(
        index::index_file(&s.conn, &big, "big"),
        Ok(false),
        "current"
    );
}

#[test]
fn the_retention_never_empties_the_archive_for_a_file_named_dot_dot_jsonl() {
    // the retention's removal had not the floor `delete_session` has (`Refused::NotAnId`).
    // A file `..jsonl` in the archive folder (its stem is `.`) was listed as a session;
    // once it was old, the retention removed "its folder", `archive/.`: every session,
    // the kept ones and the one recorded a minute ago too
    use ccvista_core::store::archive::set_kept;
    let tmp = TempDir::new();
    let archive = tmp.join("archive");
    std::fs::create_dir_all(archive.join("recent/tool-results")).unwrap();
    let now = 1_767_225_600.0; // 2026-01-01 00:00 UTC
    for id in ["kept", "recent"] {
        let log = archive.join(format!("{id}.jsonl"));
        std::fs::write(&log, "{\"type\": \"user\"}\n").unwrap();
        set_mtime(&log, now - 60.0);
    }
    std::fs::write(archive.join("recent/tool-results/out.txt"), "made up").unwrap();
    set_kept(&archive, "kept", true).unwrap();
    let odd = archive.join("..jsonl");
    std::fs::write(&odd, "{\"type\": \"user\"}\n").unwrap();
    set_mtime(&odd, now - 200.0 * 86_400.0);
    let gone: Vec<String> = clean_archive(&archive, None, Some(90.0), None, &[], false, now)
        .into_iter()
        .map(|a| a.session_id)
        .collect();
    let left = |name: &str| archive.join(name).exists();
    assert_eq!(
        (
            left("kept.jsonl"),
            left("kept.keep"),
            left("recent.jsonl"),
            left("recent/tool-results/out.txt")
        ),
        (true, true, true, true),
        "removed as {gone:?}: the kept session's log, its marker, the recent log, its folder"
    );
}

#[test]
fn the_recorder_refuses_a_session_id_that_leaves_the_archive() {
    // the id is what Claude Code's live file (`sessionId`) or a pointer file says: one
    // like `../../escaped` joined to the archive folder is a file outside it, and the
    // recorder made its lock there and copied the log there
    let tmp = TempDir::new();
    let archive = tmp.join("app").join("archive");
    std::fs::create_dir_all(&archive).unwrap();
    let log = tmp.join("log.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let mut r = Recorder::new(&log, "../../escaped", &archive);
    let owner = r.take_over(None);
    let copied = r.poll(None);
    let outside = ["jsonl", "lock", "meta.json"].map(|ext| tmp.join(&format!("escaped.{ext}")));
    let written: Vec<_> = outside.iter().filter(|p| p.exists()).collect();
    assert!(
        written.is_empty(),
        "written outside the archive: {written:?}"
    );
    assert_eq!((owner, copied), (false, 0));
    assert_eq!(r.stopped.as_deref(), Some("not a session id"));
    assert!(!r.may_take_over());
}

#[test]
fn deleting_a_session_holds_its_lock_until_its_files_are_gone() {
    // the delete asked whether a recorder held the lock, let it go, and then removed the
    // rows and the files: a recorder that took the lock in between (the session resumed
    // at that moment; here as the rows' removal is committed) lost its archive and its
    // lock file under it, and went on as the owner of a session that was gone
    use ccvista_core::store::archive::delete_session;
    use std::sync::{Arc, Mutex};
    let mut s = store();
    let log = s._tmp.join("old.jsonl");
    std::fs::copy(fixtures().join("mixed.jsonl"), &log).unwrap();
    let archived = s.archive.join("old.jsonl");
    std::fs::copy(&log, &archived).unwrap();
    assert_eq!(index::ensure(&s.conn, &s.archive).unwrap(), 1);
    let resumed = Arc::new(Mutex::new(None));
    let (slot, dir) = (resumed.clone(), s.archive.clone());
    let _ = s.conn.commit_hook(Some(move || {
        let mut r = Recorder::new(&log, "old", &dir);
        r.poll(None);
        *slot.lock().unwrap() = Some(r);
        false
    }));
    let deleted = delete_session(&s.archive, &s.conn, "old", false);
    let _ = s.conn.commit_hook(None::<fn() -> bool>);
    let owner = resumed.lock().unwrap().as_ref().map(|r| r.owner);
    assert_eq!(
        (deleted, archived.exists(), owner),
        (Ok(()), false, Some(false)),
        "deleted, its log gone, and no recorder owns it"
    );
}

#[test]
fn a_log_rewritten_with_other_content_stops_the_recorder_and_the_archive_stays() {
    // the archive must stay a prefix of the log: a log replaced by one as long or longer
    // has other bytes where the archive ends, and appending its tail would mix two logs
    let s = store();
    let log = s._tmp.join("live.jsonl");
    let first = prompt_line("one", 1) + &prompt_line("two", 2);
    std::fs::write(&log, &first).unwrap();

    // longer, with other content
    let mut r = Recorder::new(&log, "longer", &s.archive);
    assert!(r.poll(None) > 0);
    assert_eq!(std::fs::read_to_string(r.archive()).unwrap(), first);
    let other = prompt_line("eno", 1) + &prompt_line("owt", 2) + &prompt_line("three", 3);
    std::fs::write(&log, &other).unwrap();
    assert_eq!(r.poll(None), 0);
    assert_eq!(
        r.stopped.as_deref(),
        Some("the log no longer matches the archive")
    );
    assert_eq!(
        std::fs::read_to_string(r.archive()).unwrap(),
        first,
        "nothing of the other log is appended"
    );
    // stopped for good: a later line is not archived either
    common::append(&log, prompt_line("four", 4).as_bytes());
    assert_eq!(r.poll(None), 0);
    assert_eq!(std::fs::read_to_string(r.archive()).unwrap(), first);

    // the same length, with other content: nothing to copy yet, and the next line of the
    // other log is refused
    std::fs::write(&log, &first).unwrap();
    let mut r = Recorder::new(&log, "same", &s.archive);
    assert!(r.poll(None) > 0);
    let other = prompt_line("eno", 1) + &prompt_line("owt", 2);
    assert_eq!(other.len(), first.len());
    std::fs::write(&log, &other).unwrap();
    assert_eq!(r.poll(None), 0);
    assert_eq!(std::fs::read_to_string(r.archive()).unwrap(), first);
    common::append(&log, prompt_line("three", 3).as_bytes());
    assert_eq!(r.poll(None), 0);
    assert_eq!(
        r.stopped.as_deref(),
        Some("the log no longer matches the archive")
    );
    assert_eq!(
        std::fs::read_to_string(r.archive()).unwrap(),
        first,
        "nothing of the other log is appended"
    );
}

#[test]
fn a_turns_failed_test_count_is_written_for_a_failing_run_only() {
    // claims.jsonl: turn 1 runs no tests, turn 2's run fails ("3 failed, 5 passed"),
    // turn 3's passes ("8 passed"), turn 4 runs none
    let s = store();
    let path = s.add("claims.jsonl", "claims");
    assert!(index::index_file(&s.conn, &path, "claims").unwrap());
    let mut stmt = s
        .conn
        .prepare(
            "SELECT turn, tests_ok, tests_failed FROM turns WHERE session_id = 'claims' ORDER BY turn",
        )
        .unwrap();
    let rows: Vec<(i64, Option<bool>, Option<i64>)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows,
        [
            (1, None, None),
            (2, Some(false), Some(3)),
            (3, Some(true), None),
            (4, None, None),
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_session_whose_files_cannot_be_removed_is_not_reported_deleted_and_keeps_its_rows() {
    // read-through of 2026-12-23, W31: the rows went first, every file error was
    // dropped and the delete said done. On Windows a log another program holds cannot be
    // removed; here the same is made with a folder nothing can be removed from
    use ccvista_core::store::archive::{Refused, clean_archive, delete_session};
    use std::os::unix::fs::PermissionsExt;
    let s = store();
    let log = s.add("mixed.jsonl", MIXED);
    let old = s.add("tasks.jsonl", TASKS);
    set_mtime(&old, LATER - 90.0 * 86400.0);
    index::ensure(&s.conn, &s.archive).unwrap();
    // the lock files are there as after a recording (none can be made in such a folder)
    for id in [MIXED, TASKS] {
        std::fs::write(s.archive.join(format!("{id}.lock")), "").unwrap();
    }
    let rows = |id: &str| s.count(&format!("SELECT count(*) FROM sessions WHERE id = '{id}'"));
    assert_eq!((rows(MIXED), rows(TASKS)), (1, 1));
    let mode =
        |m: u32| std::fs::set_permissions(&s.archive, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o500);
    let deleted = delete_session(&s.archive, &s.conn, MIXED, false);
    let cleaned = clean_archive(
        &s.archive,
        Some(&s.conn),
        Some(30.0),
        None,
        &[],
        false,
        LATER,
    );
    mode(0o700);
    assert_eq!(
        deleted,
        Err(Refused::Left(vec![format!("{MIXED}.jsonl")])),
        "the delete says what stayed"
    );
    assert!(log.exists());
    assert_eq!(rows(MIXED), 1, "its rows stay with its log");
    assert_eq!(
        (cleaned.len(), old.exists(), rows(TASKS)),
        (0, true, 1),
        "the retention reports nothing removed, and the rows stay with the log"
    );
    // once the files can go, both do what they say
    assert_eq!(delete_session(&s.archive, &s.conn, MIXED, false), Ok(()));
    assert!(!log.exists());
    assert_eq!(rows(MIXED), 0);
    let cleaned = clean_archive(
        &s.archive,
        Some(&s.conn),
        Some(30.0),
        None,
        &[],
        false,
        LATER,
    );
    assert_eq!((cleaned.len(), old.exists(), rows(TASKS)), (1, false, 0));
}

#[cfg(unix)]
#[test]
fn a_refused_delete_stops_at_the_first_file_that_stays() {
    // the log is tried first: when it stays, the meta and the keep marker are not taken
    // from a session that is still listed. A log that cannot be removed while the rest
    // could is made here with a folder at its name (`remove_file` refuses a folder)
    use ccvista_core::store::archive::{Refused, delete_session, set_kept};
    let s = store();
    let held = s.archive.join("held.jsonl");
    std::fs::create_dir_all(&held).unwrap();
    std::fs::write(s.archive.join("held.meta.json"), "{}").unwrap();
    set_kept(&s.archive, "held", true).unwrap();
    assert_eq!(
        delete_session(&s.archive, &s.conn, "held", false),
        Err(Refused::Left(vec!["held.jsonl".into()]))
    );
    for stays in ["held.jsonl", "held.meta.json", "held.keep"] {
        assert!(s.archive.join(stays).exists(), "{stays}");
    }
    std::fs::remove_dir(&held).unwrap();
    assert_eq!(delete_session(&s.archive, &s.conn, "held", false), Ok(()));
    for gone in ["held.meta.json", "held.keep", "held.lock"] {
        assert!(!s.archive.join(gone).exists(), "{gone}");
    }
}
