//! What a redacted export must not give away, and what it must leave as it was (the
//! review of 2026-12-23). Every value here is made up. A failure names its case by
//! number, never the value.

mod common;

use ccvista_core::export::redact::{Identity, Report, find, redact_fields, redact_secrets};
use ccvista_core::export::{Options, Transcript, render_redacted};
use serde_json::json;

/// The cases (a command, its output, the value planted in one of them) whose value is
/// still in a redacted export, as "format: case N" (N from 1). The log is made up: one
/// Bash call per case, each with one result.
fn kept(cases: &[(&str, &str, &str)]) -> Vec<String> {
    let tmp = common::TempDir::new();
    let path = tmp.join("made-up.jsonl");
    let mut text = json!({"type": "user", "cwd": "/Users/dev/demo",
        "message": {"role": "user", "content": "run them"}})
    .to_string()
        + "\n";
    for (i, (command, output, _)) in cases.iter().enumerate() {
        let id = format!("c{i}");
        text += &(json!({"type": "assistant", "message": {"content": [{"type": "tool_use",
            "id": id, "name": "Bash", "input": {"command": command}}]}})
        .to_string()
            + "\n");
        text += &(json!({"type": "user", "message": {"content": [{"type": "tool_result",
            "tool_use_id": id, "content": output}]}})
        .to_string()
            + "\n");
    }
    std::fs::write(&path, text).unwrap();
    let t = Transcript::load(&path).unwrap();
    let mut kept = Vec::new();
    for format in ["md", "html", "json", "review"] {
        let plain = ccvista_core::export::render(&t, format, &Options::default()).unwrap();
        let mut report = Report::default();
        let out = render_redacted(
            &t,
            format,
            &Options::default(),
            &Identity::default(),
            &mut report,
        )
        .unwrap();
        for (i, (_, _, planted)) in cases.iter().enumerate() {
            // the case is a case only where the plain export shows the value
            if format != "review" {
                assert!(plain.contains(planted), "{format}: case {} is shown", i + 1);
            }
            if out.contains(planted) {
                kept.push(format!("{format}: case {}", i + 1));
            }
        }
    }
    kept
}

/// The lines (by number, from 0) in which a rule finds something or that redaction
/// changes.
fn touched(lines: &[&str]) -> Vec<usize> {
    (0..lines.len())
        .filter(|i| {
            let line = lines[*i];
            !find(line, false).is_empty() || redact_secrets(line, &mut Report::default()) != line
        })
        .collect()
}

#[test]
fn a_password_given_to_curl_is_gone_however_u_is_written() {
    let cases = [
        // after a quoted URL with `&` in it
        (
            "curl \"https://example.com/api?a=1&b=2\" -u admin:PLANTED1x9",
            "ok",
            "PLANTED1x9",
        ),
        // -u joined to other short flags, and to its value (both are curl's own syntax)
        (
            "curl -sSu admin:PLANTED2x9 https://example.com/api",
            "ok",
            "PLANTED2x9",
        ),
        (
            "curl -uadmin:PLANTED3x9 https://example.com/api",
            "ok",
            "PLANTED3x9",
        ),
        // the user from a variable, the password written out
        (
            "curl -u \"$USER:PLANTED4x9\" https://example.com/api",
            "ok",
            "PLANTED4x9",
        ),
        // after a header with `;` in it, and on a continuation line
        (
            "curl -H 'Accept: a/b;q=1' -u admin:PLANTED5x9 https://example.com",
            "ok",
            "PLANTED5x9",
        ),
        (
            "curl https://example.com/api \\\n  -u admin:PLANTED6x9",
            "ok",
            "PLANTED6x9",
        ),
    ];
    let kept = kept(&cases);
    assert!(kept.is_empty(), "still in the redacted export: {kept:#?}");
    // another program's -u, and curl's own with nothing to hide
    let lines = [
        "curl -s https://x.example && docker run -u 1000:1000 image",
        "curl -s 'https://x.example/a;b' | sort -u k:v1",
        "curl -sS https://x.example/api -o out:1",
        "curl -sSu \"$USER:$PASS\" https://x.example",
        "curl -Lu alice https://x.example:8080/api",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

#[test]
fn a_quote_written_with_a_backslash_ends_no_argument_before_the_password() {
    // the second review of 2026-12-23, finding 2: a JSON body between double quotes
    // (`-d "{\"name\":\"x\"}"`) put the quotes out of step, and the password after it
    // stayed. The same gap stands before mysql's -p
    let cases = [
        (
            "curl -X POST -d \"{\\\"name\\\":\\\"x\\\"}\" -u admin:PLANTED1x9 https://api.example/x",
            "ok",
            "PLANTED1x9",
        ),
        (
            "curl -H \"Content-Type: application/json\" -d \"{\\\"a\\\": 1}\" -u admin:PLANTED2x9 https://api.example/x",
            "ok",
            "PLANTED2x9",
        ),
        (
            "curl -d \"a\\\"b\" -u user:PLANTED3x9 https://x.example",
            "ok",
            "PLANTED3x9",
        ),
        // a backslash written out before the closing quote closes nothing either
        (
            "curl -d \"C:\\\\\" -u user:PLANTED4x9 https://x.example",
            "ok",
            "PLANTED4x9",
        ),
        (
            "mysql -e \"select \\\"a;b\\\"\" -pPLANTED5x9 shop",
            "ok",
            "PLANTED5x9",
        ),
    ];
    let kept = kept(&cases);
    assert!(kept.is_empty(), "still in the redacted export: {kept:#?}");
    // the argument still ends at its own closing quote: what a pipe or `;` starts after
    // it is another command
    let lines = [
        "curl -d \"{\\\"a\\\": 1}\" https://x.example | sort -u k:v1",
        "curl -d \"a\\\"b\" https://x.example; docker run -u 1000:1000 image",
        "mysql -e \"select \\\"a\\\"\" shop; mkdir -p a1b2",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

#[test]
fn a_secret_given_to_a_command_s_flag_is_gone() {
    let cases = [
        // between single quotes the shell leaves a `$`
        (
            "mysql --password='$PLANTED1x9' -u root",
            "ok",
            "$PLANTED1x9",
        ),
        // any flag that ends in password, passwd, secret, token or api-key
        (
            "deploy --db-password=PLANTED2x9 --port 1",
            "ok",
            "PLANTED2x9",
        ),
        (
            "deploy --auth-token PLANTED3x9 --port 1",
            "ok",
            "PLANTED3x9",
        ),
        ("deploy --client_secret=PLANTED4x9", "ok", "PLANTED4x9"),
        ("deploy --api-key PLANTED5x9", "ok", "PLANTED5x9"),
        // the short flags of the programs that take a password that way
        ("mysql -u root -pPLANTED6x9 shop", "ok", "PLANTED6x9"),
        ("sshpass -p 'PLANTED7x9' ssh host", "ok", "PLANTED7x9"),
        (
            "docker login -u me -p PLANTED8x9 registry.example",
            "ok",
            "PLANTED8x9",
        ),
        ("redis-cli -a PLANTED9x9 ping", "ok", "PLANTED9x9"),
        ("sshpass -pPLANTEDaaxb ssh host", "ok", "PLANTEDaaxb"),
    ];
    let kept = kept(&cases);
    assert!(kept.is_empty(), "still in the redacted export: {kept:#?}");
    // flags that only begin like one, and the same letters on other programs
    let lines = [
        "tool --max-tokens 4096 run",
        "tool --token-file x1y2z3 run",
        "aws secretsmanager get-secret-value --secret-id prod/db1x",
        "tool --secret-name prod/db1 run",
        "docker login --password-stdin registry.example",
        "docker build --secret id=npm1,src=.npmrc .",
        "mkdir -p a1b2",
        "ssh -p 2222 host",
        "docker run -p 8080:80 image",
        "cp -a src1 dst",
        "mysql -h db.example -P 3306",
        "mysql -u root -p shopdb1",
        "sshpass -p \"$SSH_PASS\" ssh host",
        "sshpass -p password ssh host",
        "docker login -u me && docker run -p 8080:80 image",
        // the program's name where it is no command
        "find /var/lib/mysql -print",
        "find /var/lib/mysql -path '*.ibd'",
        "ssh mysql-host -p2222",
        "docker run --name mysql -p3306:3306 mysql:8",
        "sshpass -e ssh -p 2222 host",
        "ls redis-cli -a",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

#[test]
fn a_value_in_json_text_is_gone_up_to_its_closing_quote() {
    let cases = [
        // JSON printed by a command: the value has a blank, or an `&`
        (
            "cat config.json",
            "{\n  \"password\": \"correct PLANTED1x9 battery\"\n}",
            "PLANTED1x9",
        ),
        (
            "cat other.json",
            "{\n  \"db_password\": \"p&ss PLANTED2x9\"\n}",
            "PLANTED2x9",
        ),
        // JSON inside a shell string
        (
            "curl -d \"{\\\"password\\\": \\\"correct PLANTED3x9 battery\\\"}\" https://example.com/login",
            "ok",
            "PLANTED3x9",
        ),
        // a quote written out inside the value, and a key with a dot
        (
            "cat third.json",
            "{\"api_key\": \"ab\\\"cd PLANTED4x9\", \"n\": 1}",
            "PLANTED4x9",
        ),
        (
            "cat fourth.json",
            "{\"db.password\": \"correct PLANTED5x9\"}",
            "PLANTED5x9",
        ),
        // Python's way of writing it
        (
            "python show.py",
            "{'password': 'correct PLANTED6x9 battery'}",
            "PLANTED6x9",
        ),
    ];
    let kept = kept(&cases);
    assert!(kept.is_empty(), "still in the redacted export: {kept:#?}");
    // what follows the value on its line stays
    assert_eq!(
        redact_secrets(
            "{\"password\": \"made up words\", \"port\": 5432}",
            &mut Report::default()
        ),
        "{\"password\": \"[REDACTED:secret-field]\", \"port\": 5432}"
    );
}

#[test]
fn a_key_in_a_header_and_a_secret_in_a_settings_line_are_gone() {
    let hex40 = "0a1b2c3d4e5f60718293a4b5c6d7e8f901234567";
    let hex32 = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";
    // written in two parts so that no scanner of this repository reads a token here
    let gitlab = concat!("glpat", "-mAdEuP0123456789abcd");
    let header = |h: &str| format!("curl -H '{h}' https://example.com/api");
    let commands = [
        header(&format!("Authorization: Token {hex40}")),
        header(&format!("api-key: {hex32}")),
        header(&format!("PRIVATE-TOKEN: {gitlab}")),
        header(&format!("X-Auth-Token: {hex32}")),
    ];
    let yaml = "db:\n  user: app\n  password: s3cr3tPassw0rd\n";
    let toml = "[db]\npasswd = \"PLANTED6x9zz\"\n";
    let listed = "- secret: PLANTED7x9zz # the old one\n";
    let cases = [
        (commands[0].as_str(), "ok", hex40),
        (commands[1].as_str(), "ok", hex32),
        (commands[2].as_str(), "ok", gitlab),
        (commands[3].as_str(), "ok", hex32),
        ("cat config.yml", yaml, "s3cr3tPassw0rd"),
        ("cat config.toml", toml, "PLANTED6x9zz"),
        ("cat list.yml", listed, "PLANTED7x9zz"),
    ];
    let kept = kept(&cases);
    assert!(kept.is_empty(), "still in the redacted export: {kept:#?}");
    // each is found once, by one rule (the watcher names what it saw once)
    for (i, text) in [
        format!("Authorization: Token {hex40}\n"),
        "{\"Authorization\": \"Basic bWFkZTp1cHZhbHVl\"}\n".to_string(),
        "Authorization: Bearer abcdefghij0123456789\n".to_string(),
        format!("api-key: {hex32}\n"),
        "deploy --api-key=abcdefgh01234567\n".to_string(),
        yaml.to_string(),
        "DB_PASSWORD=s3cr3tPassw0rd\n".to_string(),
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(find(text, false).len(), 1, "text {i}");
    }
    // a declaration in code, a sentence, a variable, a path: none is a secret
    let lines = [
        "password: required",
        "  password: String,",
        "    token: Option<Token2Kind>,",
        "password: changeme",
        "  secret: ${DB_SECRET_1}",
        "token = get_token2(session)",
        "token = self.token2cache",
        "password_file: /run/secrets/db1password",
        "secret_name: prod/database1",
        "token_type: bearer2legacy",
        "  password: 12345678",
        "authorization: required",
        "Authorization: Token <your-token-1234>",
        "Authorization: token $GITHUB_TOKEN_12345",
        "authorization = oauth2_session.token",
        "private-token: see the settings page",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

#[test]
fn a_call_s_input_under_a_secret_s_name_is_replaced_whatever_its_shape() {
    // a number, a list or an object under such a key, and a key with a dot
    let inputs = [
        json!({"password": 48_291_537}),
        json!({"passwords": ["PLANTED-one-1", "PLANTED-two-2"]}),
        json!({"secrets": {"db": "PLANTED-three-3", "more": [{"pin": 48_291_537}]}}),
        json!({"db.password": "correct PLANTED battery"}),
        json!({"outer": [{"apiKey": "PLANTED-four-4"}]}),
    ];
    let mut kept = Vec::new();
    for (i, mut v) in inputs.into_iter().enumerate() {
        let mut report = Report::default();
        let found = redact_fields(&mut v, &mut report);
        let text = v.to_string();
        if !found || report.hits.is_empty() || text.contains("PLANTED") || text.contains("48291537")
        {
            kept.push(i);
        }
    }
    assert!(kept.is_empty(), "inputs left as they were: {kept:?}");
    // under such a key a flag, nothing, and a value of under four characters stay
    let mut input = json!({"token": true, "secret": null, "password": 123, "passwd": "abc"});
    let before = input.clone();
    assert!(!redact_fields(&mut input, &mut Report::default()));
    assert_eq!(input, before);
}

#[test]
fn ordinary_text_is_left_alone() {
    let lines = [
        "Run with --password \"the password you chose\" to log in",
        "authorization = basic HTTPBasicAuth(user, pw)",
        "set --token \"your token here\" first",
        "anthropic-version: 2023-06-01",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
    // replaced on purpose, where the syntax says a secret stands: after `--password` a
    // word with a digit, also when it is a file's name; after `x-api-key:` a value with
    // a digit, also when it reads as a version
    assert_eq!(
        redact_secrets("wget --password sha256sum.txt", &mut Report::default()),
        "wget --password [REDACTED:password-flag]"
    );
    assert_eq!(
        redact_secrets("x-api-key: version2024-10-22", &mut Report::default()),
        "x-api-key: [REDACTED:api-key-header]"
    );
}

#[test]
fn a_key_that_only_mentions_a_secret_is_left_alone() {
    // a call's input: no key here holds a secret
    let mut input = json!({"tokenizer": "cl100k_base", "token_type": "Bearer",
        "secret_name": "prod/db", "next_page_token_hint": "none", "max_tokens": 4096,
        "input_tokens": 123_456, "usage": {"output_tokens": 98_765},
        "password_file": "/run/secrets/db", "tokenUrl": "https://x.example/oauth"});
    let before = input.clone();
    assert!(!redact_fields(&mut input, &mut Report::default()));
    assert_eq!(input, before);
    // the same keys in a text
    let text = before.to_string();
    assert_eq!(redact_secrets(&text, &mut Report::default()), text);
}

#[test]
fn a_setting_that_counts_tokens_is_no_secret() {
    let lines = [
        "MAX_TOKENS=4096",
        "export CLAUDE_CODE_MAX_OUTPUT_TOKENS=32000",
        "TOKENIZERS_PARALLELISM=false",
        "TOKEN_EXPIRY = 3600",
        "cd app && MAX_THINKING_TOKENS=31999 claude",
        "MAX_TOKEN=4096",
        "USE_API_KEY=false",
        "PASSWORD_FILE=/run/secrets/db1",
        "TOKEN_URL=https://x.example/oauth2/token",
        "API_KEY_ENV=OPENAI_KEY1",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
    // a name that says more than "the secret" after it still names one, and a password
    // made of digits is one
    for (i, line) in [
        "SECRET_KEY_BASE=abcd1234",
        "DB_PASSWORD_PROD=hunter22",
        "GITHUB_TOKEN_2=ghx-1234",
        "DB_PASSWORD=48291537",
        "AWS_SECRET_ACCESS_KEY=madeUp/value+made/up0001",
        "VAULT_SECRET_ID=made-up-0001",
    ]
    .iter()
    .enumerate()
    {
        let out = redact_secrets(line, &mut Report::default());
        assert!(out.ends_with("=[REDACTED:secret-assignment]"), "line {i}");
    }
    // only a flag's value is taken for a description of one: an assignment's and a
    // field's are replaced whatever their words
    assert_eq!(
        redact_secrets(
            "export DB_PASSWORD=\"open your eyes wide\"",
            &mut Report::default()
        ),
        "export DB_PASSWORD=\"[REDACTED:secret-assignment]\""
    );
    assert_eq!(
        redact_secrets(
            "{\"password\": \"this token is mine\", \"secret_id\": \"true\"}",
            &mut Report::default()
        ),
        "{\"password\": \"[REDACTED:secret-field]\", \"secret_id\": \"[REDACTED:secret-field]\"}"
    );
}

#[test]
fn a_value_under_a_name_in_the_plural_or_about_a_secret_is_judged_by_what_it_is() {
    // the second review of 2026-12-23, finding 3: "tokens" was no secret's word at all,
    // and a name that ends in file, env, var, version, prefix… cleared whatever stood
    // under it
    let gone = [
        "AUTH_TOKENS=Zq7abcd1234efgh",
        "GITHUB_TOKENS=Zq7abcd1234efgh,Zq7ijkl5678mnop",
        "{\"tokens\": \"Zq7abcd1234efgh\"}",
        "DB_PASSWORD_FILE=Zq7abcd1234efgh",
        "PASSWORD_ENV=Zq7abcd1234efgh",
        "MY_TOKEN_VAR=Zq7abcd1234efgh",
        "JWT_SECRET_VERSION=Zq7abcd1234efgh",
        "API_TOKEN_PREFIX=Zq7abcd1234efgh",
        "{\"password_field\": \"Zq7abcd1234efgh\"}",
    ];
    let kept: Vec<&str> = gone
        .into_iter()
        .filter(|line| redact_secrets(line, &mut Report::default()).contains("Zq7"))
        .collect();
    assert_eq!(kept, [""; 0]);
    // a call's input: a list of tokens, and a secret under a name about one
    let mut input = json!({"refresh_tokens": ["Zq7abcd1234efgh", "Zq7ijkl5678mnop"],
        "client_secret_label": "Zq7abcd1234efgh"});
    assert!(redact_fields(&mut input, &mut Report::default()));
    assert!(!input.to_string().contains("Zq7"), "{input}");
    // the nearest values that are what the name says: a count, a variable, a word; a
    // path, a version, a time, a variable's name, a short prefix, a name
    let lines = [
        "MAX_TOKENS=32k",
        "CONTEXT_TOKENS=200_000",
        "MAX_TOKENS=$LIMIT",
        "MAX_TOKENS=unlimited",
        "{\"tokens\": \"4096\"}",
        "{\"max_tokens\": \"32k\"}",
        "DB_PASSWORD_FILE=config/Prod2Credentials.json",
        "DB_PASSWORD_FILE=C:\\Users\\Dev\\Prod2Credentials.txt",
        "JWT_SECRET_VERSION=1.4.2-Beta1.build7",
        "JWT_SECRET_VERSION=v12",
        "TOKEN_EXPIRY=2026-12-23T10:00:00Z",
        "PASSWORD_ENV=DB_PASSWORD_PROD_1",
        "MY_TOKEN_VAR=GITHUB_TOKEN2",
        "API_TOKEN_PREFIX=sk-ant-",
        "SECRET_NAME=prod-db-credentials-1",
        "{\"token_type\": \"Bearer\", \"secret_name\": \"prod-db-credentials-1\"}",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
    let mut input = json!({"tokens": {"input": 123_456, "output": "32k"},
        "token_ttl": 3600, "secret_version": "1.4.2", "password_file": "~/.pgpass"});
    let before = input.clone();
    assert!(!redact_fields(&mut input, &mut Report::default()));
    assert_eq!(input, before);
}

#[test]
fn the_fixtures_without_secrets_export_with_nothing_replaced() {
    // the export's own document has keys of its own: none may read as a secret's name
    let mut hits = Vec::new();
    for name in [
        "mixed",
        "tasks",
        "todowrite",
        "claims",
        "usermod",
        "agents",
        "questions",
        "web",
    ] {
        let t = Transcript::load(&common::fixtures().join(format!("{name}.jsonl"))).unwrap();
        for format in ["md", "html", "json"] {
            let mut report = Report::default();
            let _ = render_redacted(
                &t,
                format,
                &Options::default(),
                &Identity::default(),
                &mut report,
            );
            let summary = report.summary();
            if !summary.contains("nothing replaced") {
                hits.push(format!("{name} as {format}:\n{summary}"));
            }
        }
    }
    assert!(hits.is_empty(), "{}", hits.join("\n"));
}

#[test]
fn a_secret_in_an_address_or_of_a_known_shape_is_gone() {
    let hook = format!("T{}/B{}/{}", "0MADEUP00", "0MADEUP11", "mAdEuP".repeat(4));
    let npm = format!("npm_{}", "mAdEuP".repeat(6));
    let azure = format!("{}==", "mAdEuP0+/".repeat(9));
    let commands = [
        format!("curl -X POST https://hooks.slack.com/services/{hook} -d '{{}}'"),
        format!("echo //registry.npmjs.org/:_authToken={npm} >> .npmrc"),
        format!(
            "az storage blob list --connection-string \"DefaultEndpointsProtocol=https;AccountName=made;AccountKey={azure};EndpointSuffix=core.windows.net\""
        ),
    ];
    let cases = [
        // a parameter of an address whose name says key, token, secret, sig or password
        (
            "curl \"https://example.com/v1/items?api_key=PLANTED1x9&page=2\"",
            "ok",
            "PLANTED1x9",
        ),
        (
            "curl https://example.com/v1/items?page=2&access_token=PLANTED2x9",
            "ok",
            "PLANTED2x9",
        ),
        (
            "wget \"https://example.com/file.zip?expires=1700000000&sig=PLANTED3x9%3D\"",
            "ok",
            "PLANTED3x9",
        ),
        (
            "curl 'https://example.com/hook?signature=PLANTED4x9&key=PLANTED5x9'",
            "ok",
            "PLANTED4x9",
        ),
        (
            "curl 'https://example.com/hook?signature=PLANTEDaax9&key=PLANTED5x9'",
            "ok",
            "PLANTED5x9",
        ),
        (
            "open",
            "see https://example.com/login?user=me&password=PLANTED6x9#top",
            "PLANTED6x9",
        ),
        (
            "open",
            "<a href=\"https://example.com/x?a=1&amp;secret=PLANTED7x9\">x</a>",
            "PLANTED7x9",
        ),
        // known shapes
        (commands[0].as_str(), "ok", hook.as_str()),
        (commands[1].as_str(), "ok", npm.as_str()),
        (commands[2].as_str(), "ok", azure.as_str()),
        // sshpass with no quotes
        ("sshpass -p PLANTED8x9 ssh host", "ok", "PLANTED8x9"),
    ];
    let kept = kept(&cases);
    assert!(kept.is_empty(), "still in the redacted export: {kept:#?}");
    // each is found once
    for (i, text) in [
        "https://example.com/v1?api_key=PLANTED1x9&page=2".to_string(),
        format!("https://hooks.slack.com/services/{hook}"),
        format!("//registry.npmjs.org/:_authToken={npm}"),
        format!("AccountName=made;AccountKey={azure};"),
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(find(text, false).len(), 1, "text {i}");
    }
    // a parameter that tells about one, a variable, a short word, a shell's `&`
    let lines = [
        "https://example.com/v1?token_type=bearer2legacy&page=2",
        "https://example.com/v1?max_tokens=40960000",
        "https://example.com/v1?api_key=$API_KEY_12345",
        "https://example.com/v1?key=${KEY12345}&x=1",
        "https://example.com/search?sort=name&key=id",
        "https://example.com/v1?keyboard=qwerty12345",
        "make build &token=1",
        "https://hooks.slack.com/services/T000/B000/XXXX",
        "npm_config_registry=https://registry.example.com/long/path/here/0123456789",
        "AccountKey=<your key>",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

/// The texts (by number, from 0) whose planted value `Zq7…` a redacted text still shows.
fn shown(texts: &[&str]) -> Vec<usize> {
    (0..texts.len())
        .filter(|i| redact_secrets(texts[*i], &mut Report::default()).contains("Zq7"))
        .collect()
}

#[test]
fn the_shapes_next_to_the_ones_a_rule_knew_are_gone_too() {
    // the second review of 2026-12-23, finding 10: the nearest way of writing each
    // thing a rule already replaced (every value is made up and starts `Zq7`)
    let gone = [
        // curl: the proxy's user, a user with a blank in it, no user at all
        "curl --proxy-user user:Zq7abcd1234 https://x.example",
        "curl -U user:Zq7abcd1234 https://x.example",
        "curl -u \"user name:Zq7abcd1234\" https://x.example",
        "curl -u :Zq7abcd1234 https://x.example",
        // a program by its path, and inside a command given to another
        "/usr/local/bin/mysql -pZq7abcd db",
        "docker exec db sh -c 'mysql -pZq7abcd'",
        "ssh host \"mysql -pZq7abcd\"",
        // the value joined to its flag, a flag before it, two more flags and programs
        "docker login -u me -pZq7abcd",
        "redis-cli -aZq7abcd ping",
        "sshpass -v -p Zq7abcd ssh host",
        "aws configure set --secret-access-key Zq7abcd1",
        "gpg --passphrase Zq7abcd1234 -c x",
        "mongosh -u me -p Zq7abcd1",
        // JSON text: `\'` inside single quotes, and an output cut before the quote
        "{'password': 'it\\'s Zq7'}",
        "{\"password\": \"abc Zq7",
        // headers: a key by another name, `Token:` alone, a key with dots in it
        "curl -H 'X-Auth-Key: Zq7abcd1234' https://x.example",
        "curl -H 'Token: Zq7abcd1234' https://x.example",
        "headers = {\"X-Api-Key\": \"Zq7.abcd.1234\"}",
        // an address: the part after `#` (an OAuth redirect), Slack's other webhook
        "https://x.example/cb#access_token=Zq7abcd1234",
        "https://hooks.slack.com/triggers/T0000Zq7A/123/Zq7abcdefghijklmnopq",
        // names
        "MYSQL_PWD=Zq7abcd1234 mysql -u root",
        "DB_PASS=Zq7abcd1234",
    ];
    assert_eq!(shown(&gone), [0usize; 0]);
    // the nearest text to each that holds nothing to hide
    let lines = [
        "curl --proxy-user \"$PROXY_USER:$PROXY_PASS\" https://x.example",
        "curl -U proxyuser https://x.example:8080/api",
        "curl -u \"alice\" -H \"X-Note: made up 1\" https://x.example",
        "curl -u : --negotiate https://x.example:8443/api",
        "curl -XPUT https://x.example:8080/a1",
        "ls /usr/local/bin/mysql -p",
        "grep 'mysql -p' docs/setup1.md 'and more'",
        "ssh host \"mysql -u root -p shopdb1\"",
        "docker login -u me --password-stdin registry1.example",
        "redis-cli --askpass -h cache1",
        "sshpass -v -e ssh -p 2222 host",
        "aws configure set --secret-access-key-id-file x1y2z3",
        "gpg --passphrase-file pass1.txt -c x",
        "gpg --passphrase-fd 0 -c x1",
        "mongosh --port 27017 -u me -p",
        "mongosh mongodb-host1 -u me",
        "{'password': 'no'}",
        "the \"password\": field takes text1",
        "curl -H 'X-Sort-Key: created2024desc' https://x.example",
        "curl -H 'Idempotency-Key: order1234abcd' https://x.example",
        "say 'Token: required' in the 401 answer of v2",
        "headers = {\"X-Api-Key\": config.keys.primary1}",
        "https://x.example/docs#section-2-tokens=and-more",
        "https://hooks.slack.com/triggers/help/123/overview1234567890",
        "PWD=/Users/dev/project1",
        "OLDPWD=/Users/dev/project1",
        "BUILD_PWD=/srv/build/a1b2c3",
        "PASS: tests/login_works1.sh",
        "TESTS_PASS=1234",
        "ALL_PASS=true",
        "BYPASS_CHECK=yes1234",
        "COMPASS_URL=http1234",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

#[test]
fn a_windows_home_is_taken_out_however_its_path_is_spelled() {
    // read-through of 2026-12-23, W7: the home was replaced only as the environment
    // spells it (`C:\Users\ana`) and the user only after `/Users/`; the core itself
    // sends `C:/Users/ana`, JSON holds `C:\\Users\\ana`, and a name under five letters
    // is not looked for as a word
    use ccvista_core::export::redact::redact;
    let out = |home: &str, text: &str| {
        let who = Identity {
            home: home.into(),
            user: "ana".into(),
            host: String::new(),
        };
        redact(text, &who, &mut Report::default())
    };
    let rows = [
        // the app started from Explorer or cmd: USERPROFILE
        (r"C:\Users\ana", r"cd C:\Users\ana\proj", r"cd ~\proj"),
        (r"C:\Users\ana", "cd C:/Users/ana/proj", "cd ~/proj"),
        (
            r"C:\Users\ana",
            r#"{"cwd":"C:\\Users\\ana\\proj"}"#,
            r#"{"cwd":"~\\proj"}"#,
        ),
        (
            r"C:\Users\ana",
            r"dir c:\users\ana\proj",
            r"dir c:\users\[user]\proj",
        ),
        (
            r"C:\Users\ana",
            "ls /c/Users/ana/proj",
            "ls /c/Users/[user]/proj",
        ),
        // the app started from Git Bash: HOME
        ("/c/Users/ana", "ls /c/Users/ana/proj", "ls ~/proj"),
        (
            "/c/Users/ana",
            r"cd C:\Users\ana\proj",
            r"cd C:\Users\[user]\proj",
        ),
        (
            "/c/Users/ana",
            r#"{"cwd":"C:\\Users\\ana\\proj"}"#,
            r#"{"cwd":"C:\\Users\\[user]\\proj"}"#,
        ),
        (
            "/c/Users/ana",
            "cd C:/Users/ana/proj",
            "cd C:/Users/[user]/proj",
        ),
        // a home with no drive is as it was: only its own spelling is `~`
        ("/Users/ana", "ls /Users/ana/proj", "ls ~/proj"),
        ("/Users/ana", r"a \Users\anatomy\x", r"a \Users\anatomy\x"),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(home, text, want)| {
            let got = out(home, text);
            (got != *want).then(|| format!("home {home}: {text:?} gave {got:?}, want {want:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn more_common_shapes_of_a_secret_are_gone() {
    // the second security review of 2026-12-23: shapes in common use with a clean rule
    let gone = [
        // tokens known by their start
        "token is glpat-Zq7kQ2mW7pLr4Tn9Vb3Y ok",
        "CI uses glpat-Zq7_Y8kQ2mW7pLr4Tn-Vb3 here",
        "SLACK=xapp-1-A0123456789-1234567890123-Zq7def0123456789abcdef0123456789",
        // cookies
        "curl -H 'Cookie: session=Zq7kQ2mW7pLr4Tn9Vb3YcD6f' https://a.example",
        "curl -H \"Cookie: a=1; session=Zq7kQ2mW7pLr4Tn9Vb3YcD6f\" https://a.example",
        "Set-Cookie: sessionid=Zq7kQ2mW7pLr4Tn9Vb3YcD6f; HttpOnly; Path=/",
        // a name in small or mixed letters, inside a line
        "Server=db;Database=app;User Id=sa;Password=Zq7rS3cret!x;Encrypt=true",
        "psql \"host=db user=ana password=Zq7rS3cretx dbname=app\"",
        "db_password=Zq7rS3cretx ./run.sh",
        "export api_key=Zq7kQ2mW7pLr4Tn9",
        // .netrc, on one line and on three
        "machine api.example.com login ana password Zq7rS3cretx",
        "machine api.example.com\n  login ana\n  password Zq7rS3cretx\n",
        "default login ana password Zq7rS3cretx",
        // .npmrc
        "//registry.npmjs.org/:_authToken=Zq7b2c3d-4e5f-6a7b-8c9d-0e1f2a3b4c5d",
        "//registry.example/:_auth=Zq7hOnBhc3N3b3JkMQ==",
        // Kubernetes and compose YAML
        "  - name: DB_PASSWORD\n    value: Zq7rS3cretx",
        "        - name: \"API_TOKEN\"\n          value: \"Zq7 with a blank\"",
    ];
    assert_eq!(shown(&gone), [0usize; 0]);
    let hex = "0123456789abcdef".repeat(4);
    let text = format!("doctl auth init -t dop_v1_{hex}");
    assert!(!redact_secrets(&text, &mut Report::default()).contains(&hex));
    let lines = [
        "the glpat- prefix names a GitLab token",
        "glpat-<your-token-goes-here-123>",
        "xapp-1 is the first app",
        "dop_v1_0123 is too short",
        "Cookie: the browser sends name=value pairs with every request2",
        "Set-Cookie: theme=dark; Path=/",
        "Set-Cookie: sessionid=<session id 123>; HttpOnly",
        "curl -H 'Cookie: lang=en' https://a.example/v2",
        "conn = connect(host=h1, password=pw1234abc)",
        "password=os.environ['DB_PASSWORD_1']",
        "password=$DB_PASSWORD1 ./run.sh",
        "if password==expected1234:",
        "token_type=Bearer1234 grant=x",
        "Set-Cookie: v=1; Max-Age=3600; Path=/",
        "max_tokens=4096abc",
        "set password=<password1234> in the file",
        "machine api.example.com login ana password <password>",
        "the machine asks for a login and a password1234",
        "//registry.npmjs.org/:_authToken=${NPM_TOKEN_1}",
        "_authority=example1234",
        "the default login and password are both admin1",
        "each machine needs login and password set1",
        "by default login with password hunter22",
        "    _auth = HTTPBasicAuth(user, pw12)",
        "private _auth = inject(AuthService1);",
        "    _password = hash_value_x",
        "x = self._password=hashed_value_x",
        "  - name: DB_HOST\n    value: db1.internal.example",
        "  - name: DB_PASSWORD\n    valueFrom: secret1234",
        "  - name: DB_PASSWORD\n    value: ${{ secrets.DB_PASSWORD_1 }}",
        "  - name: MAX_TOKENS\n    value: \"4096\"",
        "  - name: USE_API_KEY\n    value: false",
    ];
    assert_eq!(touched(&lines), [0usize; 0]);
}

#[test]
fn many_hits_are_found_once_each_in_order_and_reported_on_their_lines() {
    // what the linear paths must keep (the second reviews of 2026-12-23): an earlier
    // rule's span wins, the spans come in the text's order, each hit names its line
    let key = format!("sk-ant-{}", "aB3dE6gH9j".repeat(3));
    let text = format!(
        "API_KEY={key}\nplain\nDB_PASSWORD=hunter22\n\nnote aB3dE6gH9jK2mN5pQ8sTaB3dE6gH9jK2mN5pQ8sT end\nTOKEN=abcd1234\n"
    );
    let found: Vec<(&str, &str)> = find(&text, true)
        .iter()
        .map(|s| (s.rule, &text[s.start..s.end]))
        .collect();
    assert_eq!(
        found,
        [
            ("anthropic-key", key.as_str()),
            ("secret-assignment", "hunter22"),
            ("random-token", "aB3dE6gH9jK2mN5pQ8sTaB3dE6gH9jK2mN5pQ8sT"),
            ("secret-assignment", "abcd1234"),
        ]
    );
    let mut report = Report::default();
    let out = redact_secrets(&text, &mut report);
    assert_eq!(
        out,
        "API_KEY=[REDACTED:anthropic-key]\nplain\nDB_PASSWORD=[REDACTED:secret-assignment]\n\nnote [REDACTED:token?] end\nTOKEN=[REDACTED:secret-assignment]\n"
    );
    let lines: Vec<(&str, usize)> = report
        .hits
        .iter()
        .map(|(r, l, _)| (r.as_str(), *l))
        .collect();
    assert_eq!(
        lines,
        [
            ("anthropic-key", 1),
            ("secret-assignment", 3),
            ("secret-assignment", 6),
            ("random-token", 5),
        ]
    );
    // a thousand hits: as many spans, in order, the last on its own line
    let many = "DB_PASSWORD=hunter22\n".repeat(1000);
    let spans = find(&many, true);
    assert_eq!(spans.len(), 1000);
    assert!(spans.windows(2).all(|w| w[0].end <= w[1].start));
    let mut report = Report::default();
    redact_secrets(&many, &mut report);
    assert_eq!(report.hits.len(), 1000);
    assert_eq!(report.hits[999].1, 1000);
}

#[test]
fn a_private_key_is_found_between_its_nearest_markers() {
    let begin = "-----BEGIN RSA PRIVATE KEY-----";
    let end = "-----END RSA PRIVATE KEY-----";
    let keys = |text: &str| -> Vec<String> {
        find(text, false)
            .iter()
            .filter(|s| s.rule == "private-key")
            .map(|s| text[s.start..s.end].to_string())
            .collect()
    };
    // markers with no end are no key, however many
    assert_eq!(keys(&format!("{begin}\n").repeat(500)), [""; 0]);
    // the last BEGIN before an END is near enough when the first is not; a BEGIN inside
    // a key starts none; two keys are two
    let far = "x".repeat(8_001);
    let text = format!("{begin}{far}{begin}\nabc\n{end} and {begin}\n{begin}\ndef\n{end}{end}");
    assert_eq!(
        keys(&text),
        [
            format!("{begin}\nabc\n{end}"),
            format!("{begin}\n{begin}\ndef\n{end}")
        ]
    );
    // 8,000 characters between the markers, not one more; characters, not bytes
    for (between, found) in [
        ("x".repeat(8_000), true),
        ("x".repeat(8_001), false),
        ("é".repeat(8_000), true),
        ("é".repeat(8_001), false),
    ] {
        let text = format!("a {begin}{between}{end} b");
        assert_eq!(keys(&text).len(), usize::from(found), "{}", between.len());
    }
}

/// How long `find` (the secrets watcher runs it on every prompt, command and output)
/// and `redact_secrets` take on texts with very many hits, printed. The second reviews
/// of 2026-12-23: 39 s for 1 MiB of key markers, 7 to 43 s a MiB to redact many hits.
/// `cargo test --release -p ccvista-core --test redact -- --ignored --nocapture timing`
/// (`CCVISTA_TIMING_BYTES` for another size than 1 MiB).
#[test]
#[ignore = "a measurement: run it in a release build"]
fn timing_of_texts_with_very_many_hits() {
    let bytes: usize = std::env::var("CCVISTA_TIMING_BYTES")
        .ok()
        .and_then(|b| b.parse().ok())
        .unwrap_or(1 << 20);
    let mut slow = Vec::new();
    for piece in [
        "the quick brown fox jumps over the lazy dog\n",
        // what the rules' first filters let through to the heavier patterns
        "test result: ok. 12 passed; 0 failed; finished in 0.10s\n",
        "the token count of each key-value pass is in the cookie login value: table\n",
        "curl \" ",
        "curl \\",
        "-----BEGIN PRIVATE KEY-----\n",
        "-----BEGIN PRIVATE KEY----- ",
        "AKIAABCDEFGHIJKLMNOP\n",
        "API_TOKEN=abcd1234efgh5678\n",
        "password: hunter2hunter2\n",
        "\"token\": \"abcd1234abcd1234\", ",
        "aB3dE6gH9jK2mN5pQ8sTaB3dE6gH9jK2mN5pQ8sT ",
    ] {
        let text = piece.repeat(bytes / piece.len());
        let start = std::time::Instant::now();
        let hits = find(&text, true).len();
        let found = start.elapsed().as_secs_f64();
        let start = std::time::Instant::now();
        let mut report = Report::default();
        let _ = redact_secrets(&text, &mut report);
        let redacted = start.elapsed().as_secs_f64();
        println!(
            "{piece:?} x {}: find {found:.2} s ({hits} hits), redact {redacted:.2} s ({} replaced)",
            bytes / piece.len(),
            report.hits.len()
        );
        // a release build does a MiB of any of these in well under a second
        if found.max(redacted) > 5.0 * (bytes as f64 / (1 << 20) as f64).max(1.0) {
            slow.push(piece);
        }
    }
    assert!(slow.is_empty(), "took long: {slow:?}");
}
