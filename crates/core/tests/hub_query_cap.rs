//! A pane's queries run on workers, a few at a time (security review, 2026-12-23): each
//! may take 5 s and hold what SQLite builds for it, and a pane could start as many as it
//! sent frames. Past the cap a query is answered "busy" at once, and a slot comes free
//! when a query ends. One pane has four of the eight at most (second security review,
//! 5b: eight slow queries of one pane refused every other pane for as long as they ran).

mod common;

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use ccboard_core::paths::Dirs;
use ccboard_core::protocol::hub::{Hub, HubConfig, MAX_PANE_QUERIES, MAX_QUERIES_PER_PANE};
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

const BUSY: &str = "busy: too many queries are running, ask again in a moment";
const STOPPED: &str = "the query was stopped after 5 seconds";

/// A hub over a made-up database, with each of `panes` installed and allowed to query.
fn hub_with(tmp: &TempDir, panes: &[&str]) -> Arc<Hub> {
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    std::fs::create_dir_all(dirs.claude.join("sessions")).unwrap();
    drop(ccboard_core::store::db::open(&ccboard_core::store::db_path(&dirs.app)).unwrap());
    for id in panes {
        let folder = tmp.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("index.html"), "<p>x</p>").unwrap();
        std::fs::write(
            folder.join("manifest.json"),
            json!({"id": id, "title": id, "permissions": {"query": true}}).to_string(),
        )
        .unwrap();
        let accepted = ccboard_core::panes::Accepted {
            query: true,
            network: vec![],
        };
        ccboard_core::panes::install(&dirs.app, &folder, &accepted).unwrap();
    }
    Hub::new(HubConfig {
        dirs,
        project: tmp.join("proj"),
        record: false,
        forced_off: false,
        shell: Arc::new(NoopShell),
    })
}

fn ask(hub: &Hub, client: u64, pane: &str, req: usize, sql: &str) {
    let frame = json!({"type": "query", "pane": pane, "req": req, "sql": sql});
    hub.receive(client, &frame.to_string());
}

/// The answers of `pane` in `got`: each one's `req` and its error, or "" for rows.
fn of(got: &[Value], pane: &str) -> Vec<(u64, String)> {
    got.iter()
        .filter(|f| f["pane"] == pane)
        .map(|f| {
            (
                f["req"].as_u64().unwrap(),
                f["error"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

#[test]
fn a_panes_queries_past_its_four_are_answered_busy_and_a_slot_comes_free() {
    let tmp = TempDir::new();
    let hub = hub_with(&tmp, &["heavy"]);
    let (id, rx) = hub.connect();
    // three more than one pane may run at once, each for its whole 5 s
    let (own, extra) = (MAX_QUERIES_PER_PANE, 3);
    for req in 0..own + extra {
        ask(&hub, id, "heavy", req, ENDLESS);
    }
    // the three past the cap are answered at once, while the others still run
    let mut got = Vec::new();
    answers(&hub, &rx, &mut got, extra, "the answers past the cap");
    let cap = own as u64;
    assert_eq!(
        of(&got[..extra], "heavy"),
        [
            (cap, BUSY.into()),
            (cap + 1, BUSY.into()),
            (cap + 2, BUSY.into())
        ],
    );
    // the others run into their time limit and give their slots back
    answers(&hub, &rx, &mut got, own + extra, "the queries' ends");
    let stopped = got.iter().filter(|f| f["error"] == STOPPED).count();
    assert_eq!(stopped, own, "{got:?}");
    ask(&hub, id, "heavy", 100, "SELECT 1 + 1");
    answers(&hub, &rx, &mut got, own + extra + 1, "a query after them");
    assert_eq!(
        got.last().unwrap()["result"]["rows"],
        json!([[2]]),
        "{got:?}"
    );
}

#[test]
fn one_pane_that_fills_its_places_does_not_refuse_another_pane() {
    // second security review, 5b: pane `heavy` sent eight queries that never end, and
    // pane `light` was answered "busy" for as long as they ran
    assert_eq!((MAX_PANE_QUERIES, MAX_QUERIES_PER_PANE), (8, 4));
    let tmp = TempDir::new();
    let hub = hub_with(&tmp, &["heavy", "light", "third"]);
    // two windows: the cap is the pane's, whichever client asks
    let (first, rx) = hub.connect();
    let (second, rx2) = hub.connect();
    for req in 0..MAX_PANE_QUERIES {
        let client = if req % 2 == 0 { first } else { second };
        ask(&hub, client, "heavy", req, ENDLESS);
    }
    ask(&hub, first, "light", 100, "SELECT 1 + 1");
    // a pane's limits are the hub's too: this value is over a pane's 1 MiB
    ask(
        &hub,
        first,
        "light",
        101,
        "SELECT length(hex(zeroblob(600000)))",
    );
    let mut got = Vec::new();
    let until = |got: &mut Vec<Value>, what: &str, done: &dyn Fn(&[Value]) -> bool| {
        wait_until(
            || {
                hub.tick();
                for text in rx.try_iter().chain(rx2.try_iter()) {
                    let frame: Value = serde_json::from_str(&text).unwrap();
                    if frame["type"] == "query" {
                        got.push(frame);
                    }
                }
                done(got)
            },
            Duration::from_secs(60),
            what,
        );
    };
    // heavy's four past its own cap and light's two are answered while heavy's first
    // four still run
    until(&mut got, "the busy answers and the other pane's", &|got| {
        of(got, "light").len() == 2 && of(got, "heavy").len() >= 4
    });
    let mut heavy = of(&got, "heavy");
    heavy.sort();
    assert_eq!(
        heavy,
        [
            (4, BUSY.into()),
            (5, BUSY.into()),
            (6, BUSY.into()),
            (7, BUSY.into())
        ],
        "{got:?}"
    );
    let mut light = of(&got, "light");
    light.sort();
    assert_eq!(
        light,
        [(100, String::new()), (101, "string or blob too big".into())],
        "{got:?}"
    );
    let two = got.iter().find(|f| f["req"] == 100).unwrap();
    assert_eq!(two["result"]["rows"], json!([[2]]));
    // the eight in all still hold: light takes the four left, a third pane gets none
    for req in 200..200 + MAX_QUERIES_PER_PANE {
        ask(&hub, second, "light", req, ENDLESS);
    }
    ask(&hub, first, "third", 300, "SELECT 1");
    until(&mut got, "the third pane's answer", &|got| {
        !of(got, "third").is_empty()
    });
    assert_eq!(of(&got, "third"), [(300, BUSY.into())], "{got:?}");
    // every one of the eight ends at its time limit, and the third pane is answered
    until(&mut got, "the eight queries' ends", &|got| {
        got.iter().filter(|f| f["error"] == STOPPED).count() >= MAX_PANE_QUERIES
    });
    let stopped = got.iter().filter(|f| f["error"] == STOPPED).count();
    assert_eq!(stopped, MAX_PANE_QUERIES, "{got:?}");
    ask(&hub, first, "third", 301, "SELECT 1");
    until(&mut got, "the third pane's query after them", &|got| {
        of(got, "third").len() == 2
    });
    assert_eq!(got.last().unwrap()["result"]["rows"], json!([[1]]));
}
