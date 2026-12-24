//! Exports, compared with expected files under `tests/expected/` and with the
//! reference's own output for the same fixtures (`tests/expected/reference/`).
//!
//! `CCVISTA_UPDATE_EXPECTED=1 cargo test -p ccvista-core --test export` rewrites the
//! expected files from the current code.

mod common;

use std::path::PathBuf;

use ccvista_core::export::redact::{Identity, Report, redact};
use ccvista_core::export::{FORMATS, Options, Transcript, render, render_redacted};
use common::fixtures;

const FIXTURES: [&str; 5] = ["mixed", "tasks", "todowrite", "claims", "usermod"];

fn expected_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/expected")
}

/// A fixture's transcript, loaded from a copy named like the reference's run
/// (`<name>.jsonl`), so the session file name matches.
fn transcript(name: &str) -> Transcript {
    Transcript::load(&fixtures().join(format!("{name}.jsonl"))).unwrap()
}

/// Lines that hold the export time or a log path, which differ on every run.
fn stable(text: &str) -> String {
    let lines = text.lines().filter(|l| {
        !l.contains("Exported by ") && !l.contains("\"exported_at\"") && !l.contains("\"log\"")
    });
    let out: Vec<String> = lines
        .map(|l| l.split(" · exported by ").next().unwrap_or(l).to_string())
        .collect();
    out.join("\n")
}

#[test]
fn outputs_match_the_expected_files() {
    let update = std::env::var_os("CCVISTA_UPDATE_EXPECTED").is_some();
    for name in FIXTURES {
        let t = transcript(name);
        for format in ["md", "html", "json", "review"] {
            let got = stable(&render(&t, format, &Options::default()).unwrap());
            let path = expected_dir().join(format!("{name}.{format}"));
            if update {
                std::fs::write(&path, &got).unwrap();
                continue;
            }
            let want = std::fs::read_to_string(&path)
                .unwrap_or_else(|_| panic!("missing {}", path.display()));
            assert_eq!(got, want, "{name}.{format}");
        }
    }
}

/// What differs from the reference's output on purpose (docs/EXPORT.md): the product
/// name, and the reference's syntax colouring in HTML.
fn like_reference(text: &str) -> String {
    stable(text).replace("from ccview", "from CCVista")
}

#[test]
fn markdown_and_review_match_the_reference() {
    for name in FIXTURES {
        let t = transcript(name);
        for format in ["md", "review"] {
            let ours = stable(&render(&t, format, &Options::default()).unwrap());
            let path = expected_dir()
                .join("reference")
                .join(format!("{name}.{format}"));
            let theirs = like_reference(&std::fs::read_to_string(&path).unwrap());
            let trim = |s: &str| {
                s.lines()
                    .map(str::trim_end)
                    .collect::<Vec<_>>()
                    .join("\n")
                    .trim()
                    .to_string()
            };
            assert_eq!(
                trim(&ours),
                trim(&theirs),
                "{name}.{format} differs from the reference"
            );
        }
    }
}

#[test]
fn markdown_has_prompts_answers_commands_and_diffs() {
    let t = render(&transcript("mixed"), "md", &Options::default()).unwrap();
    assert!(t.contains("> Fix the greeting and run the tests"));
    assert!(t.contains("**Claude:**\n\nDone: greeting fixed, tests pass."));
    assert!(t.contains("```bash\npython -m pytest -q\n```") && t.contains("1 passed in 0.01s"));
    assert!(
        t.contains("**✎ edit** `/Users/dev/demo/hello.py`")
            && t.contains("-print('helo')\n+print('hello')")
    );
    assert!(t.contains("**$ changed by the command** `/Users/dev/demo/hello.py`"));
    assert!(
        t.contains("**✗ failed (exit 2)**")
            && t.contains("**⊘ denied**")
            && t.contains("~ No matches found")
    );
    assert!(t.contains("Contains command output verbatim"));
}

#[test]
fn html_answers_keep_no_script_links() {
    // review 2026-12-02: raw HTML is shown as text, but a Markdown link to `javascript:`
    // survived into the export as a working link
    use ccvista_core::export::html::markdown;
    let out = markdown(
        "[run](javascript:alert(1)) and [docs](https://example.com/a?b=1) and [top](#top) \
         and [mail](mailto:a@b.c) and [odd](JavaScript:void(0))",
    );
    assert!(!out.to_ascii_lowercase().contains("javascript:"), "{out}");
    assert!(out.contains(r#"href="https://example.com/a?b=1""#), "{out}");
    assert!(out.contains(r##"href="#top""##), "{out}");
    assert!(out.contains(r#"href="mailto:a@b.c""#), "{out}");
    assert_eq!(out.matches(r##"href="#">"##).count(), 2, "{out}");
}

#[test]
fn html_exports_load_no_image() {
    // changes.md A3 (2026-12-11): an image in an answer or a note was written as <img src>,
    // fetched from the network when the file opened; the export is self-contained
    use ccvista_core::export::html::markdown;
    let out =
        markdown("see ![a pixel](https://host.example/p.png) and ![](data:image/png;base64,AAAA)");
    assert!(!out.contains("<img"), "{out}");
    assert!(!out.contains("src="), "{out}");
    assert!(
        out.contains("[image https://host.example/p.png: a pixel]"),
        "{out}"
    );
}

#[test]
fn only_streams_and_thinking() {
    let md = |only: Option<&str>, thinking| {
        let o = Options {
            only: only.map(str::to_string),
            thinking,
            ..Options::default()
        };
        render(&transcript("mixed"), "md", &o).unwrap()
    };
    let (cmds, diffs, conv) = (
        md(Some("commands"), false),
        md(Some("diffs"), false),
        md(Some("conversation"), false),
    );
    assert!(
        cmds.contains("pytest") && !cmds.contains("Fix the greeting") && !cmds.contains("```diff")
    );
    assert!(diffs.contains("```diff") && !diffs.contains("pytest"));
    assert!(conv.contains("Fix the greeting") && !conv.contains("```bash"));
    assert!(!md(None, false).contains("Need to look at hello.py first."));
    assert!(md(None, true).contains("Need to look at hello.py first."));
}

#[test]
fn cut_and_fence() {
    use ccvista_core::export::markdown::{cut, fence};
    let text: String = (0..100)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let short = cut(&text, Some(10));
    assert!(
        short.contains("line 0") && short.contains("line 99") && short.contains("90 lines omitted")
    );
    assert_eq!(cut(&text, None), text);
    let f = fence("```\nnot the end\n```", "");
    assert!(f.starts_with("````") && f.ends_with("````"));
}

#[test]
fn todo_list_at_the_end() {
    let t = render(&transcript("tasks"), "md", &Options::default()).unwrap();
    assert!(t.trim_end().ends_with("- [x] Run 'echo three'"));
}

#[test]
fn html_escapes_everything_from_the_log() {
    let mut t = transcript("mixed");
    t.notes = "Look: <script>alert(1)</script> *ok*\n\n<div onclick=x>block</div>".into();
    let html = render(&t, "html", &Options::default()).unwrap();
    assert!(!html.contains("<script>alert"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;") && html.contains("<em>ok</em>"));
    assert!(!html.contains("<div onclick") && html.contains("&lt;div onclick=x&gt;"));
}

#[test]
fn json_carries_diffs_not_tool_data() {
    let doc: serde_json::Value =
        serde_json::from_str(&render(&transcript("mixed"), "json", &Options::default()).unwrap())
            .unwrap();
    assert_eq!(doc["format"], "ccvista-events/1");
    let edit = doc["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["tool_use_id"] == "toolu_edit1")
        .unwrap();
    assert!(edit.get("data").is_none());
    assert_eq!(edit["diffs"][0]["kind"], "edit");
}

#[test]
fn redaction_replaces_secrets_and_anonymizes() {
    let gh = format!("ghp_{}", "Fake".repeat(9));
    let text = format!(
        "token {gh}\nAPI_KEY=supersecretvalue\nsee /Users/maxwell/proj and maxwell@example.com on host bigbox\nby maxwell\n"
    );
    let who = Identity {
        home: "/Users/maxwell".into(),
        user: "maxwell".into(),
        host: "bigbox".into(),
    };
    let mut report = Report::default();
    let out = redact(&text, &who, &mut report);
    assert!(!out.contains(&gh) && out.contains("[REDACTED:github-token]"));
    assert!(out.contains("API_KEY=[REDACTED:secret-assignment]"));
    assert!(
        out.contains("~/proj")
            && out.contains("[email]")
            && out.contains("[host]")
            && out.contains("by [user]")
    );
    assert_eq!(report.hits.len(), 2);
    assert!(
        !report.summary().contains(&gh),
        "the report never repeats a secret"
    );
    let short = Identity {
        home: "/home/dev".into(),
        user: "dev".into(),
        host: String::new(),
    };
    let out = redact(
        "/home/dev/x and dev@x.io and the dev team",
        &short,
        &mut Report::default(),
    );
    assert_eq!(
        out, "~/x and [email] and the dev team",
        "short names only where clearly a user name"
    );
}

#[test]
fn an_ssh_remote_is_no_email_address() {
    // issue 39: `git@github.com:org/repo` came out as `[email]:org/repo`
    let who = Identity::default();
    for (i, (text, wanted)) in [
        (
            "git remote add origin git@github.com:org/repo.git\n",
            "git remote add origin git@github.com:org/repo.git\n",
        ),
        (
            "origin\tssh://git@github.com/org/repo.git (fetch)\n",
            "origin\tssh://git@github.com/org/repo.git (fetch)\n",
        ),
        // an address stays one: before a colon, at a line's end, and with a path
        // after it when it is a person's
        ("ask bob@example.com: he knows\n", "ask [email]: he knows\n"),
        ("write to bob@example.com:\n", "write to [email]:\n"),
        ("mail git@example.com about it\n", "mail [email] about it\n"),
        (
            "scp x alice@build.example.com:/srv/x\n",
            "scp x [email]:/srv/x\n",
        ),
    ]
    .iter()
    .enumerate()
    {
        let out = redact(text, &who, &mut Report::default());
        assert_eq!(out, *wanted, "case {i}");
    }
}

#[test]
fn one_turn_only() {
    // phase 9.3d: every format keeps only the turn asked for; the file is named for it
    use ccvista_core::export::export_name;
    let t = transcript("mixed");
    let prompt = |n: u32| {
        t.turns
            .iter()
            .find(|x| x.number == n)
            .and_then(|x| x.prompt.as_ref())
            .map(|(_, p)| p.text.lines().next().unwrap_or("").to_string())
            .unwrap()
    };
    let (first, second) = (prompt(1), prompt(2));
    assert_ne!(first, second);
    let o = Options {
        turn: Some(2),
        ..Options::default()
    };
    for format in FORMATS {
        let text = render(&t, format, &o).unwrap();
        // JSON escapes; compare on a few plain words of each prompt
        let words = |p: &str| p.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
        assert!(text.contains(&words(&second)), "{format}: turn 2's prompt");
        assert!(
            !text.contains(&words(&first)),
            "{format}: nothing of turn 1"
        );
    }
    // the review keeps the files turn 1 changed out of turn 2's export
    let whole = render(&t, "review", &Options::default()).unwrap();
    let one = render(&t, "review", &o).unwrap();
    assert!(whole.contains("hello.py") && !one.contains("hello.py"));
    assert_eq!(
        export_name("11111111-2222", "md", Some(2)),
        "11111111-turn-2.md"
    );
    assert_eq!(
        export_name("11111111-2222", "review", Some(3)),
        "11111111-turn-3.review.md"
    );
}

/// An export as the board, the HTTP API and `ccvista export --redact` make it.
fn exported(t: &Transcript, format: &str, who: &Identity) -> String {
    let mut report = Report::default();
    let out = render_redacted(t, format, &Options::default(), who, &mut report).unwrap();
    assert!(
        !report.summary().contains("hunter22"),
        "the report never repeats a secret"
    );
    out
}

#[test]
fn a_planted_env_secret_is_redacted_in_every_format() {
    // review STO-4: the assignment rule needs the name at a line's start, which the
    // rendered formats rarely keep (`+` in a diff, `> ` in a quote, a tag in HTML, `\n`
    // escaped in JSON); a short password is no random-looking token either
    let dir = common::TempDir::new();
    let mut log = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    let line = |v: serde_json::Value| format!("{v}\n");
    log += &line(
        serde_json::json!({"type": "user", "timestamp": "2026-11-24T10:01:00.000Z",
        "message": {"role": "user", "content": "API_KEY=k3yvalue9\nput that in the env too"}}),
    );
    log += &line(
        serde_json::json!({"type": "assistant", "timestamp": "2026-11-24T10:01:01.000Z",
        "message": {"stop_reason": "tool_use", "content": [{"type": "tool_use", "id": "toolu_env",
            "name": "Edit", "input": {"file_path": "/Users/dev/demo/.env",
            "old_string": "SMTP_HOST=mail.example.org",
            "new_string": "SMTP_HOST=mail.example.org\nSMTP_PASSWORD=hunter22"}}]}}),
    );
    log += &line(
        serde_json::json!({"type": "user", "timestamp": "2026-11-24T10:01:02.000Z",
        "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "toolu_env",
            "content": "The file /Users/dev/demo/.env has been updated."}]},
        "toolUseResult": {"filePath": "/Users/dev/demo/.env",
            "oldString": "SMTP_HOST=mail.example.org",
            "newString": "SMTP_HOST=mail.example.org\nSMTP_PASSWORD=hunter22"}}),
    );
    let path = dir.join("mixed.jsonl");
    std::fs::write(&path, log).unwrap();
    let t = Transcript::load(&path).unwrap();
    let who = Identity::default();
    for format in FORMATS {
        let plain = render(&t, format, &Options::default()).unwrap();
        assert!(plain.contains("hunter22"), "{format}: the edit is exported");
        let out = exported(&t, format, &who);
        // the message names the place, never the value (code scanning alert 9)
        for (n, planted) in ["hunter22", "k3yvalue9"].into_iter().enumerate() {
            assert!(!out.contains(planted), "{format} keeps planted value {n}");
        }
    }
}

#[test]
fn a_redacted_json_export_always_parses() {
    // issue 39: the rendered JSON was redacted a second time as text, where a string is
    // escaped: the `n` of a `\n` glued to the token after it made a random-looking one
    // (`\[REDACTED:token?]`, no JSON escape), and a value before `\"` took the backslash
    // with it (the string ended early)
    let dir = common::TempDir::new();
    let token = "A1B2C3D4E5F6G7H8J9K0L1M2N3P4Q5R6S7T8U9V0";
    let mut log = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    let line = |v: serde_json::Value| format!("{v}\n");
    log += &line(
        serde_json::json!({"type": "user", "timestamp": "2026-11-24T10:01:00.000Z",
        "message": {"role": "user",
            "content": format!("the order id is\n{token}\nplease look it up")}}),
    );
    log += &line(
        serde_json::json!({"type": "assistant", "timestamp": "2026-11-24T10:01:01.000Z",
        "message": {"stop_reason": "tool_use", "content": [
            {"type": "tool_use", "id": "toolu_run", "name": "Bash",
                "input": {"command": "docker run -e \"API_TOKEN=$TK\" img"}},
            {"type": "tool_use", "id": "toolu_login", "name": "mcp__vault__login",
                "input": {"api_key": "abcd1234efgh", "note": "C:\\Users\\dev \"quoted\""}}]}}),
    );
    let path = dir.join("mixed.jsonl");
    std::fs::write(&path, log).unwrap();
    let t = Transcript::load(&path).unwrap();
    let who = Identity {
        home: "/Users/dev".into(),
        user: "dev".into(),
        host: String::new(),
    };
    let md = exported(&t, "md", &who);
    let json = exported(&t, "json", &who);
    let doc: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("no JSON ({e}):\n{json}"));
    // what the export says is still there, each string as it was written
    let texts = doc.to_string();
    assert!(texts.contains("please look it up"), "{json}");
    assert!(texts.contains(r#"-e \"API_TOKEN="#), "{json}");
    // and it keeps nothing the Markdown export of the same log takes out: the order id
    // (no random-looking token: capitals and digits only) stays in both, the home
    // folder in neither
    // (the message names the value by its place, never prints it: CodeQL reads a value
    // printed from here as a secret written to a log)
    let taken = [token, "$TK", "abcd1234efgh", "/Users/dev"];
    for (n, value) in taken.iter().enumerate() {
        assert!(
            md.contains(value) || !json.contains(value),
            "the JSON export keeps value {n} of the list, the Markdown one does not"
        );
    }
    assert!(md.contains(token) && json.contains(token), "the order id");
    // a string under a key that names a secret is still the secret-field rule's
    let login = doc["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "toolu_login")
        .unwrap();
    assert_eq!(login["input"]["api_key"], "[REDACTED:secret-field]");
    // its neighbour keeps its backslashes and quotes; the user in its Windows path is
    // taken out as after `/Users/` (read-through of 2026-12-23, W7)
    assert_eq!(login["input"]["note"], "C:\\Users\\[user] \"quoted\"");
    assert!(!json.contains("/Users/dev"), "{json}");
}

#[test]
fn a_value_under_a_secret_s_name_is_not_repeated_in_the_call_s_line() {
    // issue 39: an MCP call's line shows its first input value. Under `api_key` that
    // value was replaced in the JSON export's `input` only: `vault · login <the value>`
    // stayed in its `summary` and in the Markdown and HTML call lines
    let dir = common::TempDir::new();
    let mut log = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    log += &format!(
        "{}\n",
        serde_json::json!({"type": "assistant", "timestamp": "2026-11-24T10:01:01.000Z",
        "message": {"stop_reason": "tool_use", "content": [
            {"type": "tool_use", "id": "toolu_login", "name": "mcp__vault__login",
                "input": {"api_key": "abcd1234efgh", "team": "made-up-team"}}]}})
    );
    let path = dir.join("mixed.jsonl");
    std::fs::write(&path, log).unwrap();
    let t = Transcript::load(&path).unwrap();
    let who = Identity::default();
    for format in ["md", "html", "json"] {
        let plain = render(&t, format, &Options::default()).unwrap();
        assert!(
            plain.contains("abcd1234efgh"),
            "{format}: the call is exported"
        );
        let out = exported(&t, format, &who);
        assert!(
            !out.contains("abcd1234efgh"),
            "{format} keeps the value of the call's first input"
        );
        assert!(out.contains("[REDACTED:secret-field]"), "{format}");
    }
    let json = exported(&t, "json", &who);
    assert!(json.contains("made-up-team"), "the other input stays");
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    let login = doc["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "toolu_login")
        .unwrap();
    assert_eq!(login["summary"], "vault · login [REDACTED:secret-field]");
    assert_eq!(login["input"]["api_key"], "[REDACTED:secret-field]");
}

#[test]
fn a_value_under_a_secret_s_name_is_replaced_whole() {
    // issue 39 (the review of 2026-12-22, 3): the rule's value stops at a blank, a quote,
    // `&` or a backslash, so `"password": "correct horse battery"` kept two words and a
    // value with one of those among its first four characters stayed whole
    use ccvista_core::export::redact::redact_fields;
    let mut input = serde_json::json!({
        "password": "correct horse battery",
        "db_password": "p&ss w0rd",
        "api_key": "ab\"cdefgh",
        "nested": [{"Auth-Token": "a\\b c", "secret": "pässwörd"}],
        // these stay: three characters, already replaced, a key that names no secret,
        // a value that is no string
        "token": "abc",
        "passwd": "[REDACTED:github-token]",
        "note": "correct horse battery",
        "max_tokens": 4096,
    });
    let mut report = Report::default();
    assert!(redact_fields(&mut input, &mut report));
    assert_eq!(
        input,
        serde_json::json!({
            "password": "[REDACTED:secret-field]",
            "db_password": "[REDACTED:secret-field]",
            "api_key": "[REDACTED:secret-field]",
            "nested": [{"Auth-Token": "[REDACTED:secret-field]",
                        "secret": "[REDACTED:secret-field]"}],
            "token": "abc",
            "passwd": "[REDACTED:github-token]",
            "note": "correct horse battery",
            "max_tokens": 4096,
        })
    );
    assert_eq!(report.hits.len(), 5, "{:?}", report.hits);
    assert!(report.hits.iter().all(|h| h.0 == "secret-field"));
    // a whole document's fields go the same way
    let mut doc = serde_json::json!({"input": {"password": "correct horse battery"}});
    ccvista_core::export::redact::redact_document(&mut doc, &Identity::default(), &mut report);
    assert_eq!(doc["input"]["password"], "[REDACTED:secret-field]");
    // nothing to replace: said so
    let mut plain = serde_json::json!({"note": "text", "token": "abc"});
    assert!(!redact_fields(&mut plain, &mut report));
}

#[test]
fn a_secret_only_in_a_files_original_is_redacted_in_the_review() {
    // review STO-18: the review rebuilds a file's content before its first change from the
    // raw log's `originalFile` (the adapter drops it), so a secret only there skipped the
    // redaction of the transcript's strings, and its removed line ("-API_KEY=…") was
    // missed by the assignment rule's line-start anchor
    let dir = common::TempDir::new();
    let mut log = std::fs::read_to_string(fixtures().join("mixed.jsonl")).unwrap();
    let line = |v: serde_json::Value| format!("{v}\n");
    let file = "/Users/dev/demo/settings.env";
    log += &line(
        serde_json::json!({"type": "assistant", "timestamp": "2026-11-24T10:01:01.000Z",
        "message": {"stop_reason": "tool_use", "content": [{"type": "tool_use", "id": "toolu_w",
            "name": "Write", "input": {"file_path": file, "content": "DEBUG=0\n"}}]}}),
    );
    log += &line(
        serde_json::json!({"type": "user", "timestamp": "2026-11-24T10:01:02.000Z",
        "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "toolu_w",
            "content": format!("The file {file} has been updated.")}]},
        "toolUseResult": {"type": "update", "filePath": file, "content": "DEBUG=0\n",
            "originalFile": "API_KEY=s3cretpass7\nDEBUG=1\n"}}),
    );
    let path = dir.join("mixed.jsonl");
    std::fs::write(&path, log).unwrap();
    let t = Transcript::load(&path).unwrap();
    let plain = render(&t, "review", &Options::default()).unwrap();
    assert!(
        plain.contains("-API_KEY=s3cretpass7"),
        "the original's line is in the review's diff:\n{plain}"
    );
    let mut report = Report::default();
    let out = render_redacted(
        &t,
        "review",
        &Options::default(),
        &Identity::default(),
        &mut report,
    )
    .unwrap();
    assert!(!out.contains("s3cretpass7"), "the review keeps it:\n{out}");
    assert!(
        report
            .hits
            .iter()
            .any(|(rule, _, _)| rule == "secret-assignment"),
        "{report:?}"
    );
    // one turn of it, too
    let turn = t.events.last().unwrap().turn;
    let one = Options {
        turn: Some(turn),
        ..Options::default()
    };
    let out = render_redacted(&t, "review", &one, &Identity::default(), &mut report).unwrap();
    assert!(!out.contains("s3cretpass7"), "one turn's review keeps it");
}

#[test]
fn zero_lines_kept_is_one_and_never_a_panic() {
    // review STO-3: `--lines 0` made `limit - head` underflow in cut and html's diff
    let t = transcript("mixed");
    let zero = Options {
        lines: 0,
        ..Options::default()
    };
    for format in FORMATS {
        let out = std::panic::catch_unwind(|| render(&t, format, &zero));
        assert!(out.is_ok(), "{format} panicked with lines 0");
    }
    assert_eq!(
        ccvista_core::export::markdown::cut("a\nb\nc", Some(0)),
        "a\n… 2 lines omitted …"
    );
}

#[test]
fn the_review_shows_the_home_it_is_given_as_a_tilde() {
    // review STO-16: rel() read HOME while rendering; HOME=/ turned every "/" into "~",
    // and the expected files depended on the tester's home
    let dir = common::TempDir::new();
    let log = dir.join("outside.jsonl");
    let lines = [
        r#"{"type": "user", "cwd": "/Users/dev/demo", "timestamp": "2026-11-24T10:00:00.000Z", "message": {"content": "fix the other one"}}"#,
        r#"{"type": "assistant", "cwd": "/Users/dev/demo", "timestamp": "2026-11-24T10:00:01.000Z", "message": {"stop_reason": "tool_use", "content": [{"type": "tool_use", "id": "w1", "name": "Write", "input": {"file_path": "/Users/dev/other/a.py", "content": "x = 1\n"}}]}}"#,
        r#"{"type": "user", "cwd": "/Users/dev/demo", "timestamp": "2026-11-24T10:00:02.000Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "w1", "content": "File created"}]}}"#,
    ];
    std::fs::write(&log, lines.join("\n") + "\n").unwrap();
    let t = Transcript::load(&log).unwrap();
    let with = |home: Option<&str>| {
        let o = Options {
            home: home.map(str::to_string),
            ..Options::default()
        };
        render(&t, "review", &o).unwrap()
    };
    assert!(with(Some("/Users/dev")).contains("## ~/other/a.py"));
    let root = with(Some("/"));
    assert!(root.contains("## /Users/dev/other/a.py"), "{root}");
    assert!(with(None).contains("## /Users/dev/other/a.py"));
}

#[test]
fn the_review_says_of_a_test_run_what_the_tests_pane_says() {
    // the review read the counts alone: a run that stopped was "· 5 passed"
    let dir = common::TempDir::new();
    let log = dir.join("runs.jsonl");
    let call = |at: u32, id: &str, command: &str| {
        format!(
            r#"{{"type": "assistant", "cwd": "/Users/dev/demo", "timestamp": "2026-11-24T10:00:{at:02}.000Z", "message": {{"stop_reason": "tool_use", "content": [{{"type": "tool_use", "id": "{id}", "name": "Bash", "input": {{"command": "{command}"}}}}]}}}}"#
        )
    };
    let result = |at: u32, id: &str, content: &str, is_error: bool| {
        format!(
            r#"{{"type": "user", "cwd": "/Users/dev/demo", "timestamp": "2026-11-24T10:00:{at:02}.000Z", "message": {{"content": [{{"type": "tool_result", "tool_use_id": "{id}", "content": "{content}", "is_error": {is_error}}}]}}}}"#
        )
    };
    let ok = "test result: ok. 5 passed; 0 failed; 0 ignored; finished in 0.1s";
    let lines = [
        r#"{"type": "user", "cwd": "/Users/dev/demo", "timestamp": "2026-11-24T10:00:00.000Z", "message": {"content": "run the tests"}}"#.to_string(),
        // the first test binary passed, the second one aborted
        call(1, "stopped", "cargo test --workspace"),
        result(2, "stopped", &format!("Exit code 101\\n{ok}\\nerror: test failed, to rerun pass `--test b`"), true),
        // the build failed and `tail` exited 0
        call(3, "piped", "cargo test 2>&1 | tail -5"),
        result(4, "piped", "error: could not compile `core`", false),
        call(5, "passed", "cargo test"),
        result(6, "passed", ok, false),
        // `tail` exited 0 and showed no summary
        call(9, "hidden", "cargo test -q | tail -1"),
        result(10, "hidden", "warning: unused variable", false),
        call(11, "none", "cargo test no_such_test"),
        result(12, "none", "test result: ok. 0 passed; 0 failed; 0 ignored; 9 filtered out; finished in 0.0s", false),
        call(7, "failed", "cargo test -p core"),
        result(8, "failed", "Exit code 101\\ntest result: FAILED. 4 passed; 1 failed; 0 ignored; finished in 0.1s", true),
    ];
    std::fs::write(&log, lines.join("\n") + "\n").unwrap();
    let t = Transcript::load(&log).unwrap();
    let review = render(&t, "review", &Options::default()).unwrap();
    let line = |command: &str| {
        let found = review.lines().find(|l| l.contains(&format!("`{command}`")));
        found.unwrap_or_else(|| panic!("no line for {command} in:\n{review}"))
    };
    let said = |command: &str| line(command).split(" — ").nth(1).unwrap().to_string();
    assert_eq!(
        said("cargo test --workspace"),
        "**✗ failed (exit 101)** · 1.0s · stopped, 5 passed before it stopped"
    );
    assert_eq!(
        said("cargo test 2>&1 | tail -5"),
        "✓ · 1.0s · tests: failed"
    );
    assert_eq!(
        said("cargo test -q | tail -1"),
        "✓ · 1.0s · tests: result not known (exit status hidden)"
    );
    assert_eq!(
        said("cargo test no_such_test"),
        "✓ · 1.0s · tests: result not known (no test ran)"
    );
    assert_eq!(said("cargo test"), "✓ · 1.0s · 5 passed");
    assert_eq!(
        said("cargo test -p core"),
        "**✗ failed (exit 101)** · 1.0s · 4 passed, 1 failed"
    );
}
