//! A pane's queries run on workers, a few at a time (security review, 2026-12-23): each
//! may take 5 s and hold what SQLite builds for it, and a pane could start as many as it
//! sent frames. Past the cap a query is answered "busy" at once, and a slot comes free
//! when a query ends.

mod common;

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use ccboard_core::paths::Dirs;
use ccboard_core::protocol::hub::{Hub, HubConfig, MAX_PANE_QUERIES};
use ccboard_core::shell::NoopShell;
use common::{TempDir, wait_until};
use serde_json::{Value, json};

/// A count with no end: it always runs into the pane query's 5 s limit.
const ENDLESS: &str =
    "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) SELECT count(*) FROM c";

/// Tick until `n` answers to queries have come (with those already in `got`).
fn answers(hub: &Hub, rx: &Receiver<String>, got: &mut Vec<Value>, n: usize, what: &str) {
    wait_until(
        || {
            hub.tick();
            while let Ok(text) = rx.try_recv() {
                let frame: Value = serde_json::from_str(&text).unwrap();
                if frame["type"] == "query" {
                    got.push(frame);
                }
            }
            got.len() >= n
        },
        Duration::from_secs(30),
        what,
    );
}

#[test]
fn a_panes_queries_past_the_cap_are_answered_busy_and_a_slot_comes_free() {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    std::fs::create_dir_all(dirs.claude.join("sessions")).unwrap();
    drop(ccboard_core::store::db::open(&ccboard_core::store::db_path(&dirs.app)).unwrap());
    let folder = tmp.join("pane");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("index.html"), "<p>x</p>").unwrap();
    std::fs::write(
        folder.join("manifest.json"),
        json!({"id": "heavy", "title": "heavy", "permissions": {"query": true}}).to_string(),
    )
    .unwrap();
    let accepted = ccboard_core::panes::Accepted {
        query: true,
        network: vec![],
    };
    ccboard_core::panes::install(&dirs.app, &folder, &accepted).unwrap();
    let hub = Hub::new(HubConfig {
        dirs,
        project: tmp.join("proj"),
        record: false,
        forced_off: false,
        shell: Arc::new(NoopShell),
    });
    let (id, rx) = hub.connect();
    let ask = |req: usize, sql: &str| {
        let frame = json!({"type": "query", "pane": "heavy", "req": req, "sql": sql});
        hub.receive(id, &frame.to_string());
    };
    // three more than may run at once, each for its whole 5 s
    let extra = 3;
    for req in 0..MAX_PANE_QUERIES + extra {
        ask(req, ENDLESS);
    }
    // the three past the cap are answered at once, while the others still run
    let mut got = Vec::new();
    answers(
        &hub,
        &rx,
        &mut got,
        extra,
        "the answers to the queries past the cap",
    );
    let busy: Vec<(u64, String)> = got
        .iter()
        .take(extra)
        .map(|f| {
            (
                f["req"].as_u64().unwrap(),
                f["error"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let cap = MAX_PANE_QUERIES as u64;
    let said = "busy: too many queries are running, ask again in a moment";
    assert_eq!(
        busy,
        [
            (cap, said.into()),
            (cap + 1, said.into()),
            (cap + 2, said.into())
        ],
    );
    // the others run into their time limit and give their slots back
    answers(
        &hub,
        &rx,
        &mut got,
        MAX_PANE_QUERIES + extra,
        "the queries' ends",
    );
    let stopped = got
        .iter()
        .filter(|f| f["error"] == "the query was stopped after 5 seconds")
        .count();
    assert_eq!(stopped, MAX_PANE_QUERIES, "{got:?}");
    ask(100, "SELECT 1 + 1");
    answers(
        &hub,
        &rx,
        &mut got,
        MAX_PANE_QUERIES + extra + 1,
        "a query after them",
    );
    assert_eq!(
        got.last().unwrap()["result"]["rows"],
        json!([[2]]),
        "{got:?}"
    );
}
