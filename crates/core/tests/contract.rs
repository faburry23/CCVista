//! tests/fixtures/contract.json: the names and numbers the board, the SDK and the docs
//! repeat, as this crate's own code gives them (the architecture review of 2026-12-23,
//! change 6). Every value comes from the code (a serialized enum variant, a constant, a
//! function's answer), never from a literal typed here, and the board's test
//! `app/src/contract.test.ts` reads the same file: a name changed on one side fails on
//! the other. The one exception: the keys `archive_days` and `archive_max_mb`, which the
//! hub writes where it reads them and has no constant for; their values are constants.
//!
//! `CCVISTA_UPDATE_EXPECTED=1 cargo test -p ccvista-core --test contract` rewrites it.

use std::path::PathBuf;

use ccvista_core::follow::LiveState;
use ccvista_core::model::{FindingKind, FindingLevel};
use ccvista_core::protocol::notify::{self, Kind};
use ccvista_core::protocol::{frames, hub};
use ccvista_core::state::status::CallStatus;
use ccvista_core::state::tests::RunEntry;
use ccvista_core::state::{self, Op};
use ccvista_core::store::query;
use ccvista_core::{diag, follow, panes, watch};
use serde_json::{Value, json};

/// Every value of an enum, from its first: `next` is a match without a wildcard, so a new
/// variant does not compile until it is listed.
fn chain<T: Copy>(first: T, next: fn(T) -> Option<T>) -> Vec<T> {
    let mut out = vec![first];
    while let Some(n) = next(out[out.len() - 1]) {
        out.push(n);
    }
    out
}

/// Each value as the wire has it.
fn wire<T: serde::Serialize>(all: &[T]) -> Value {
    all.iter()
        .map(|v| serde_json::to_value(v).unwrap())
        .collect()
}

fn live_states() -> Vec<LiveState> {
    use LiveState::*;
    chain(Working, |s| match s {
        Working => Some(YourTurn),
        YourTurn => Some(NeedsApproval),
        NeedsApproval => Some(NeedsInput),
        NeedsInput => Some(NotRunning),
        NotRunning => None,
    })
}

fn call_statuses() -> Vec<CallStatus> {
    use CallStatus::*;
    chain(Running, |s| match s {
        Running => Some(Stale),
        Stale => Some(Ok),
        Ok => Some(Error),
        Error => Some(Note),
        Note => Some(Denied),
        Denied => Some(Interrupted),
        Interrupted => None,
    })
}

fn finding_kinds() -> Vec<FindingKind> {
    use FindingKind::*;
    chain(Danger, |k| match k {
        Danger => Some(Secret),
        Secret => Some(Claim),
        Claim => Some(Loop),
        Loop => None,
    })
}

fn finding_levels() -> Vec<FindingLevel> {
    use FindingLevel::*;
    chain(Danger, |l| match l {
        Danger => Some(Caution),
        Caution => Some(Info),
        Info => None,
    })
}

fn notice_kinds() -> Vec<Kind> {
    use Kind::*;
    chain(Approval, |k| match k {
        Approval => Some(Question),
        Question => Some(Finished),
        Finished => Some(Finding),
        Finding => Some(Idle),
        Idle => Some(Task),
        Task => Some(Away),
        Away => Some(Budget),
        Budget => Some(Compaction),
        Compaction => None,
    })
}

/// The `op` of every delta, as it is sent.
fn delta_ops() -> Vec<Value> {
    let ops = [
        Op::Upsert {
            key: String::new(),
            value: Value::Null,
        },
        Op::Remove {
            key: String::new(),
            dropped: None,
        },
        Op::Set { value: Value::Null },
    ];
    // every variant is in the list above: a new one does not compile here
    for op in &ops {
        match op {
            Op::Upsert { .. } | Op::Remove { .. } | Op::Set { .. } => {}
        }
    }
    ops.iter()
        .map(|op| serde_json::to_value(op).unwrap()["op"].clone())
        .collect()
}

/// A test run's fields as the tests slice sends them: with every optional one there, and
/// those left out (not `null`) when the run has none.
fn tests_run() -> Value {
    let run = |exit_code| {
        let entry = RunEntry {
            call_id: String::new(),
            turn: 0,
            seq: 0,
            command: String::new(),
            run: Default::default(),
            ok: None,
            is_error: false,
            exit_code,
            duration_ms: None,
        };
        serde_json::to_value(entry).unwrap()
    };
    let (full, bare) = (run(Some(0)), run(None));
    let keys = |v: &Value| -> Vec<String> { v.as_object().unwrap().keys().cloned().collect() };
    let left_out: Vec<String> = keys(&full)
        .into_iter()
        .filter(|k| bare.get(k).is_none())
        .collect();
    json!({
        "fields": keys(&full),
        "left_out_when_none": left_out,
        // nobody knows how it went: `null`, never absent and never false
        "ok_when_unknown": bare["ok"],
    })
}

/// The settings the core reads, and the value each has when unset, where the core has
/// one.
fn settings() -> Value {
    let on = watch::Switches::default();
    let switches = [on.secrets, on.claims, on.loops];
    let mut defaults = serde_json::Map::new();
    for (key, value) in watch::SWITCH_KEYS.iter().zip(switches) {
        defaults.insert((*key).to_string(), json!(value));
    }
    defaults.insert(hub::COMPACTION_SHARE.into(), json!(hub::COMPACTION_DEFAULT));
    defaults.insert("archive_days".into(), json!(hub::ARCHIVE_DAYS));
    defaults.insert("archive_max_mb".into(), json!(hub::ARCHIVE_MAX_MB));
    defaults.insert(diag::KEEP_DAYS.into(), json!(diag::KEEP_DAYS_DEFAULT));
    defaults.insert(diag::KEEP_MB.into(), json!(diag::KEEP_MB_DEFAULT));
    let mut notify: Vec<&str> = notice_kinds().into_iter().map(Kind::setting).collect();
    // a secret's own switch (Notice::setting), the sound, and the end of quiet hours
    let secret = notify::Notice {
        kind: Kind::Finding,
        title: String::new(),
        body: String::new(),
        turn: 0,
        finding: Some("secret"),
    };
    notify.extend([secret.setting(), notify::SOUND, notify::QUIET_TO]);
    json!({
        "defaults": defaults,
        "notify": notify,
        "follow": [follow::ON_NEW_SESSION, follow::ON_SESSION_END],
        "pane_prefix": ccvista_core::protocol::PANE_SETTINGS,
    })
}

fn contract() -> Value {
    json!({
        "protocol_version": frames::VERSION,
        "delta_ops": delta_ops(),
        "live_states": wire(&live_states()),
        "call_statuses": wire(&call_statuses()),
        "finding_kinds": wire(&finding_kinds()),
        "finding_levels": wire(&finding_levels()),
        "pane_slices": panes::slice_names(),
        "cost_totals_key": state::cost::TOTALS_KEY,
        "tests_run": tests_run(),
        "settings": settings(),
        "limits": {
            "first_page": hub::FIRST_PAGE,
            "silence_max_ms": hub::SILENCE_MAX.as_millis() as u64,
            "max_pane_queries": hub::MAX_PANE_QUERIES,
            "max_queries_per_pane": hub::MAX_QUERIES_PER_PANE,
            "query_default_rows": query::DEFAULT_LIMIT,
            "query_max_rows": query::MAX_LIMIT,
            "query_time_ms": query::TIME_LIMIT.as_millis() as u64,
            "query_max_bytes": query::MAX_BYTES,
            "pane_folder_max_bytes": panes::MAX_BYTES,
            "slice_max_entries": state::MAX_ENTRIES,
            "prompt_max": state::turns::PROMPT_MAX,
            "preview_max": state::turns::PREVIEW_MAX,
            "git_max_dirty": state::git::MAX_DIRTY,
            "questions_risks_max": state::questions::RISKS_MAX,
            "web_show_results": state::web::SHOW_RESULTS,
            "autocompact_share": state::cost::AUTOCOMPACT_SHARE,
        },
    })
}

#[test]
fn contract_json_holds_what_the_code_says() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/contract.json");
    let want = format!("{}\n", serde_json::to_string_pretty(&contract()).unwrap());
    if std::env::var_os("CCVISTA_UPDATE_EXPECTED").is_some() {
        std::fs::write(&path, want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        have.replace("\r\n", "\n"),
        want,
        "tests/fixtures/contract.json is stale: CCVISTA_UPDATE_EXPECTED=1 cargo test -p \
         ccvista-core --test contract, then `pnpm -C app exec vitest run src/contract.test.ts`"
    );
}

#[test]
fn the_lists_are_whole() {
    // what the chains must reach: a chain that skipped a variant would still compile
    assert_eq!(live_states().len(), 5);
    assert_eq!(call_statuses().len(), 7);
    assert_eq!(finding_kinds().len(), 4);
    assert_eq!(finding_levels().len(), 3);
    assert_eq!(notice_kinds().len(), 9);
    assert_eq!(delta_ops().len(), 3);
}
