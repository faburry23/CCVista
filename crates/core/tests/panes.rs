//! User panes (step 8.1): install, list, remove; the manifest's rules; the CSP; the
//! files a pane may serve; only what the manifest asked for can be accepted.

mod common;

use ccboard_core::panes::{self, Accepted};
use common::TempDir;
use serde_json::json;

fn pane_folder(tmp: &TempDir, manifest: serde_json::Value) -> std::path::PathBuf {
    let folder = tmp.join("src-pane");
    std::fs::create_dir_all(folder.join("lib")).unwrap();
    std::fs::write(folder.join("manifest.json"), manifest.to_string()).unwrap();
    std::fs::write(folder.join("index.html"), "<p>hi</p>").unwrap();
    std::fs::write(folder.join("lib/app.js"), "console.log(1)").unwrap();
    std::fs::write(folder.join(".secret"), "no").unwrap();
    folder
}

fn manifest() -> serde_json::Value {
    json!({"id": "letter-count", "title": "Letter count", "kind": "passive",
        "slices": ["turns"], "version": "1.0.0", "tileThreshold": {"w": 200, "h": 100},
        "permissions": {"query": true, "network": ["https://api.example.com"]}})
}

#[test]
fn install_list_remove() {
    let tmp = TempDir::new();
    let app = tmp.join("app");
    let folder = pane_folder(&tmp, manifest());
    // the user accepts the database and an origin the manifest never asked for
    let asked = Accepted {
        query: true,
        network: vec!["https://evil.example".into()],
    };
    let done = panes::install(&app, &folder, &asked).unwrap();
    assert_eq!(
        done.accepted,
        Accepted {
            query: true,
            network: vec![]
        }
    );
    assert_eq!(
        done.manifest.rest["tileThreshold"],
        json!({"w": 200, "h": 100})
    );
    let all = panes::list(&app);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].manifest.entry, "index.html");
    // its files, not hidden ones, not the install record, nothing outside
    assert!(panes::file(&app, "letter-count", "lib/app.js").is_some());
    assert!(panes::file(&app, "letter-count", ".secret").is_none());
    assert!(panes::file(&app, "letter-count", panes::INSTALL).is_none());
    assert!(panes::file(&app, "letter-count", "../letter-count/index.html").is_none());
    assert!(panes::file(&app, "../app", "index.html").is_none());
    // installing again replaces it; remove takes it away
    panes::install(&app, &folder, &Accepted::default()).unwrap();
    assert!(!panes::get(&app, "letter-count").unwrap().accepted.query);
    panes::remove(&app, "letter-count").unwrap();
    assert!(panes::list(&app).is_empty());
    assert!(panes::remove(&app, "letter-count").is_err());
}

#[test]
fn bad_manifests_are_refused_with_the_reason() {
    for (change, says) in [
        (json!({"id": "Bad Id"}), "id"),
        (json!({"title": " "}), "title"),
        (json!({"kind": "loud"}), "kind"),
        (json!({"entry": "missing.html"}), "entry"),
        (json!({"entry": "../index.html"}), "entry"),
        (
            json!({"permissions": {"network": ["ftp://x"]}}),
            "network origin",
        ),
    ] {
        let tmp = TempDir::new();
        let mut m = manifest();
        for (k, v) in change.as_object().unwrap() {
            m[k] = v.clone();
        }
        let folder = pane_folder(&tmp, m);
        let err = panes::install(&tmp.join("app"), &folder, &Accepted::default())
            .unwrap_err()
            .to_string();
        assert!(
            err.starts_with("manifest.json: ") && err.contains(says),
            "{err}"
        );
    }
}

#[test]
fn the_csp_allows_the_accepted_origins_only() {
    let none = panes::csp(&Accepted::default());
    assert!(none.contains("connect-src 'none'"));
    assert!(none.contains("default-src 'none'"));
    assert!(none.contains("frame-ancestors 'self'"));
    // issue 39 (sweep 3, finding 15): the page opened by itself, as a tab, is sandboxed
    // as it is in the board's frame: scripts, and no same origin
    assert!(none.ends_with("; sandbox allow-scripts"), "{none}");
    let one = panes::csp(&Accepted {
        query: false,
        network: vec!["https://api.example.com".into()],
    });
    assert!(one.contains("connect-src https://api.example.com;"));
}

fn refusal(change: serde_json::Value) -> Option<String> {
    let tmp = TempDir::new();
    let mut m = manifest();
    for (k, v) in change.as_object().unwrap() {
        m[k] = v.clone();
    }
    let folder = pane_folder(&tmp, m);
    panes::read_manifest(&folder).err().map(|e| e.to_string())
}

#[test]
fn an_unknown_slice_and_a_bad_tile_threshold_are_refused_by_name() {
    // issue 39 (the SDK review, D2): a misspelt slice ("turn") was accepted and was
    // `null` in the pane for ever; a tileThreshold of any shape went on to the board
    let err = refusal(json!({"slices": ["turns", "turn"]})).expect("\"turn\" is no slice");
    assert!(err.starts_with("manifest.json: slices: \"turn\""), "{err}");
    // the message lists every name: the core's slices, then the two the board adds
    for name in ccboard_core::state::SLICES
        .iter()
        .chain(&["events", "status"])
    {
        assert!(err.contains(name), "{name} is not in: {err}");
    }
    // every name of the list is accepted
    let all = panes::slice_names();
    assert_eq!(all.len(), ccboard_core::state::SLICES.len() + 2);
    assert_eq!(refusal(json!({"slices": all})), None);
    // the board gives a user pane no `session` or `system` slice
    for name in ["session", "system"] {
        assert!(refusal(json!({"slices": [name]})).is_some(), "{name}");
    }
    for bad in [
        json!({"w": "200", "h": 100}),
        json!({"w": 200}),
        json!([200, 100]),
        json!(200),
        json!(null),
    ] {
        let err = refusal(json!({"tileThreshold": bad})).expect("not {w, h} numbers");
        assert!(
            err.starts_with("manifest.json: tileThreshold ") && err.contains(&bad.to_string()),
            "{err}"
        );
    }
    assert_eq!(refusal(json!({"tileThreshold": {"w": 0, "h": 12.5}})), None);
    // left out is still fine: the pane is never told `tile`
    let tmp = TempDir::new();
    let mut m = manifest();
    m.as_object_mut().unwrap().remove("tileThreshold");
    assert!(panes::read_manifest(&pane_folder(&tmp, m)).is_ok());
}

#[test]
fn a_built_in_panes_id_is_refused_at_install() {
    // issue 39 (the SDK review, D1): a pane named `cost` installed, the command said
    // "installed", and the board left it out without a word
    let tmp = TempDir::new();
    let app = tmp.join("app");
    let mut m = manifest();
    m["id"] = json!("cost");
    let folder = pane_folder(&tmp, m);
    let err = panes::install(&app, &folder, &Accepted::default())
        .expect_err("cost is a built-in pane")
        .to_string();
    assert_eq!(
        err,
        "manifest.json: id \"cost\" is a built-in pane's id: choose another"
    );
    assert!(!panes::dir(&app).join("cost").exists(), "nothing is copied");
    // `panes dev` would open the built-in pane in its place
    assert!(panes::dev(&folder).is_err());
    // one installed before this rule is still listed, so it can be removed
    std::fs::create_dir_all(panes::dir(&app)).unwrap();
    std::fs::rename(&folder, panes::dir(&app).join("cost")).unwrap();
    assert_eq!(panes::list(&app).len(), 1);
    panes::remove(&app, "cost").unwrap();
    // every id of the list is one a manifest could have
    assert!(panes::BUILT_IN.iter().all(|id| panes::good_id(id)));
    assert!(panes::BUILT_IN.contains(&"plot") && !panes::BUILT_IN.contains(&"letter-count"));
}

#[test]
fn a_path_with_a_backslash_is_refused() {
    // issue 39 (the SDK review, A9): the hidden-file rule split on `/` only, so on
    // Windows `sub\.env` was one part that does not start with a dot, and the file
    // system then read `\` as a separator
    for path in [
        "sub\\.env",
        "lib\\app.js",
        "\\index.html",
        "..\\x",
        "a/b\\c",
    ] {
        assert!(!panes::good_path(path), "{path}");
    }
    assert!(panes::good_path("lib/app.js"));
    let tmp = TempDir::new();
    let folder = pane_folder(&tmp, manifest());
    // a file that really has the character in its name (possible outside Windows)
    if std::fs::write(folder.join("lib\\app.js"), "x").is_ok() {
        assert!(panes::file_in(&folder, "lib\\app.js").is_none());
    }
    let mut m = manifest();
    m["entry"] = json!("lib\\app.js");
    let err = panes::read_manifest(&pane_folder(&tmp, m)).unwrap_err();
    assert!(err.to_string().contains("entry"), "{err}");
}

#[test]
fn an_origin_may_leave_the_port_out_and_the_refusal_says_so() {
    // issue 39 (the SDK review, D2): `http://host` passed while the doc comment said
    // `http://host:port` and the refusal said only "write https://host". The port is
    // optional (docs/USER_PANES.md, permissions.network): code and words agree now
    for ok in [
        "https://api.example.com",
        "https://api.example.com:8443",
        "http://localhost",
        "http://localhost:8080",
    ] {
        assert!(panes::good_origin(ok), "{ok}");
    }
    for bad in [
        "ftp://x",
        "https://",
        "https://a/b",
        "http://[::1]:80",
        "a.com",
    ] {
        assert!(!panes::good_origin(bad), "{bad}");
    }
    let err = refusal(json!({"permissions": {"network": ["https://a.com/path"]}})).unwrap();
    assert_eq!(
        err,
        "manifest.json: network origin \"https://a.com/path\": write https://host or \
         http://host, with :port when it needs one, and no path"
    );
}

#[cfg(unix)]
#[test]
fn a_second_name_of_the_install_record_is_not_served() {
    // the second review of 2026-12-23: the identity half of the install-record check
    // had no test. A hard link under an ordinary name is the record itself: only what
    // the file is can tell, its name and its path say nothing
    let tmp = TempDir::new();
    let folder = pane_folder(&tmp, manifest());
    std::fs::write(folder.join(panes::INSTALL), "{\"query\": true}").unwrap();
    std::fs::hard_link(folder.join(panes::INSTALL), folder.join("data.json")).unwrap();
    std::fs::hard_link(folder.join(panes::INSTALL), folder.join("lib/more.json")).unwrap();
    assert_eq!(panes::file_in(&folder, "data.json"), None);
    assert_eq!(panes::file_in(&folder, "lib/more.json"), None);
    assert_eq!(panes::file_in(&folder, panes::INSTALL), None);
    // another file with the same text is the pane's own, and so is the record's old
    // file once the record has another (a pane's file renamed, not the record)
    std::fs::copy(folder.join(panes::INSTALL), folder.join("copy.json")).unwrap();
    assert!(panes::file_in(&folder, "copy.json").is_some());
    std::fs::rename(folder.join("copy.json"), folder.join("renamed.json")).unwrap();
    assert!(panes::file_in(&folder, "renamed.json").is_some());
    assert!(panes::file_in(&folder, "index.html").is_some());
    // the record renamed away keeps its second names out for as long as one is the
    // record; with no record in the folder nothing is one
    std::fs::rename(folder.join(panes::INSTALL), folder.join("was-record.json")).unwrap();
    assert!(panes::file_in(&folder, "data.json").is_some());
}
