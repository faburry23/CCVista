//! Secret rules (port of the reference's `export/redact.py`): known secret formats,
//! secret-looking assignments, and long random-looking tokens. The secrets watcher
//! uses [`find`] to name what it saw; exports use the same tables to redact.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

/// A JSON key that names a secret, as the `secret-field` rule reads it (any case).
const SECRET_KEY: &str = r"[a-z0-9_.\-]*(?:password|passwd|secret|token|api_?key)[a-z0-9_.\-]*";

/// What stands between a command's name and one of its flags: the rest of the command,
/// to the next `|`, `;` or `&` that no quote holds and no backslash escapes, a line
/// continued with a backslash included (a quoted URL with `&` in it, a header with `;`).
/// Between double quotes a backslash escapes what follows it: `-d "{\"name\":\"x\"}"` is
/// one argument, and its `\"` closes nothing (the second review of 2026-12-23).
/// The regex crate matches in time linear in the text whatever the pattern's shape.
const GAP: &str = r"(?:[^\n|;&'\x22\\]|\x22(?:[^\x22\n\\]|\\(?s:.))*\x22|'[^'\n]*'|\\(?s:.))*?";

/// A whole key that may name a secret ([`names_field`]).
static SECRET_KEY_ONLY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("(?i)^{SECRET_KEY}$")).expect("a valid pattern"));

/// What a JSON object's key says of what stands under it, as the `secret-field` rule
/// reads one.
fn names_field(key: &str) -> Named {
    if SECRET_KEY_ONLY.is_match(key) {
        named(key)
    } else {
        Named::Nothing
    }
}

/// (name, pattern, group to replace; 0 = the whole match). Where a rule has more groups
/// after that one, the first that took part is replaced ([`secret_of`]). A group called
/// `name` (or `name2`) holds the name the value stands under.
pub static SECRET_RULES: LazyLock<Vec<(&'static str, Regex, usize)>> = LazyLock::new(|| {
    let rule =
        |name, pattern: &str, group| (name, Regex::new(pattern).expect("a valid pattern"), group);
    vec![
        rule(
            "private-key",
            // a key and nothing far from it: at most 8,000 characters between the
            // markers (a 4096-bit key behind a long `path:3:` on every line is under
            // 6,000). With `.*?` a BEGIN quoted in one turn and an END in a much later
            // one took every turn between (issue 28). Not narrower than that: two rules
            // on what a key's lines look like each missed a real key shown by a tool,
            // and a key left in an export is worse than text lost between two markers.
            // This pattern is the BEGIN marker alone: [`private_keys`] looks for the END
            // (as one pattern, `.{0,8000}?` between the markers, a megabyte of BEGIN
            // lines took 39 s; the second security review of 2026-12-23)
            r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----",
            0,
        ),
        rule("anthropic-key", r"\bsk-ant-[A-Za-z0-9_\-]{20,}", 0),
        rule(
            "openai-key",
            r"\bsk-(?:proj-|svcacct-)?[A-Za-z0-9_\-]{32,}",
            0,
        ),
        rule(
            "github-token",
            r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,})",
            0,
        ),
        rule("gitlab-token", r"\bglpat-[A-Za-z0-9_\-]{20,}", 0),
        rule("digitalocean-token", r"\bdo[por]_v1_[a-f0-9]{64}\b", 0),
        rule("npm-token", r"\bnpm_[A-Za-z0-9]{36}\b", 0),
        rule("aws-access-key", r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b", 0),
        // `xapp-1-…` is an app's token
        rule(
            "slack-token",
            r"\b(?:xox[abposr]|xapp-[0-9]+)-[A-Za-z0-9\-]{10,}",
            0,
        ),
        // an incoming webhook's address is its own credential: the three parts after
        // `/services/`, and after `/triggers/` (a workflow's webhook)
        rule(
            "slack-webhook",
            r"\bhooks\.slack\.com/(?:services/(T[A-Za-z0-9]{6,}/B[A-Za-z0-9]{6,}/[A-Za-z0-9]{16,})|triggers/(T[A-Za-z0-9]{6,}/[0-9]+/[A-Za-z0-9]{16,}))",
            1,
        ),
        // an Azure connection string's key (`…;AccountKey=…;…`)
        rule(
            "azure-key",
            r"\b(?:AccountKey|SharedAccessKey)=([A-Za-z0-9+/]{20,}={0,2})",
            1,
        ),
        rule("google-api-key", r"\bAIza[0-9A-Za-z_\-]{35}", 0),
        rule(
            "stripe-key",
            r"\b(?:sk|rk|pk)_(?:live|test)_[0-9A-Za-z]{16,}",
            0,
        ),
        rule(
            "jwt",
            r"\beyJ[A-Za-z0-9_\-]{8,}\.eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}",
            0,
        ),
        rule(
            "bearer-token",
            r"(?i)\b(?:authorization:\s*)?bearer\s+([A-Za-z0-9._~+/\-]{16,}=*)",
            1,
        ),
        rule(
            "url-password",
            r"\b[a-z][a-z0-9+.\-]*://[^\s/:@'\x22<>]+:([^\s/@'\x22<>]+)@",
            1,
        ),
        // A parameter of an address whose name is, or ends in, key, token, secret, sig,
        // signature or password (`?api_key=…`, `&access_token=…`, `&sig=…`; `&amp;` as
        // HTML writes `&`; after `#` too, where an OAuth redirect puts its token): eight characters or more, up to the next `&`, `#`, blank or
        // quote; a `$VARIABLE` and a `{placeholder}` are none
        rule(
            "url-parameter",
            r"(?i)(?:[?&#]|&amp;)(?:[a-z0-9_.\-]*[_.\-])?(?:[a-z0-9]*token|[a-z0-9]*password|[a-z0-9]*secret|api_?key|key|sig|signature|passwd)=([^\s&#'\x22<>${]{8,})",
            1,
        ),
        // Credentials given to a command or sent in a header (issue 39). Each is narrow:
        // a flag's help text, a sentence and a `$VARIABLE` stay (the watcher reads
        // command output with these rules, and a gap is better than prose replaced)
        //
        // `aws_secret_access_key = …` as ~/.aws/credentials writes it; in upper case it
        // is secret-assignment's. Only this name: any lower-case `password = …` is code.
        // The value has a digit with twelve characters before or after it (a name in
        // code, `awsSecretAccessKey`, has none)
        rule(
            "aws-secret-key",
            r"\baws_secret_access_key[ \t]*[=:][ \t]*['\x22]?([A-Za-z0-9/+]{12,}[0-9][A-Za-z0-9/+]*={0,2}|[A-Za-z0-9/+]*[0-9][A-Za-z0-9/+]{12,}={0,2})",
            1,
        ),
        // `--password=value` and `--password value`, and any flag whose name ends in
        // password, passwd, passphrase, secret, token, api-key or secret-access-key
        // (`--db-password`, `--auth-token`):
        // between quotes the whole value (a `$` only between single quotes, where the
        // shell leaves it); with none, four characters or more with a digit among them,
        // up to a blank, a quote or one of the shell's `< > | & ;` (`--password string`,
        // `--password=PASS` are a help text's, `--password 2>/dev/null` a redirection)
        rule(
            "password-flag",
            r"(?m)(?:^|[\s'\x22])--(?i:(?:[a-z0-9]+[\-_])*(?:password|passwd|passphrase|secret|token|(?:api|secret)[\-_]?key|secret[\-_]access[\-_]key))(?:=|[ \t]+)(?:\x22([^\x22\n$][^\x22\n]{3,})\x22|'([^'\n]{4,})'|([0-9][^\s'\x22<>|&;]{3,}|[^\s'\x22<>|&;0-9$\[\-](?:[0-9][^\s'\x22<>|&;]{2,}|[^\s'\x22<>|&;0-9](?:[0-9][^\s'\x22<>|&;]+|[^\s'\x22<>|&;0-9]+[0-9][^\s'\x22<>|&;]*))))",
            1,
        ),
        // The short flags of the programs that take a password that way, each on its own
        // command (the program's name after a blank, one of `| ; & (`, a quote that
        // opens a command given to another program, or a path that ends in `bin/`;
        // then a blank: `/var/lib/mysql` and `mysql-host` are none): `mysql -pVALUE`
        // (joined only: after `-p` and a blank mysql asks, and the next word is the
        // database), `sshpass -p VALUE` (as its first option or after `-v`: a later `-p`
        // is ssh's port), `docker login -p VALUE`, `redis-cli -a VALUE` (both also
        // joined), `mongosh -p VALUE` and its tools. Any value but a `$VARIABLE`, a word
        // that stands for one ([`stands_for_a_value`]), a port mapping and what starts
        // with a blank (the words after a quoted `'mysql -p'`)
        rule(
            "password-option",
            &format!(
                r"(?m)(?:^|[\s|;&('\x22]|bin/)(?:(?:mysql[a-z]*|mariadb[a-z\-]*)(?:[ \t]{GAP})??[ \t]-p|sshpass[ \t]+(?:-v[ \t]+)?-p[ \t]*|docker[ \t]+login(?:[ \t]{GAP})??[ \t]-p[ \t]*|redis-cli(?:[ \t]{GAP})??[ \t](?:-a[ \t]*|--pass[ \t]+)|mongo(?:sh|dump|restore|export|import)?(?:[ \t]{GAP})??[ \t]-p[ \t]+)(?:\x22([^\x22\n$][^\x22\n]*)\x22|'([^'\n]+)'|([^\s'\x22$<>|&;\-][^\s'\x22<>|&;]*))"
            ),
            1,
        ),
        // `curl -u user:password` on curl's own command, as curl takes it: `--user`,
        // `-u` joined to other short flags (`-sSu`) or to its value (`-uuser:password`),
        // and the proxy's (`-U`, `--proxy-user`). The user may be a `$VARIABLE`, hold a
        // blank between quotes or be left out (`-u :password`), the password not
        rule(
            "curl-user",
            &format!(
                r"\bcurl\b{GAP}[ \t](?:-[A-Za-z0-9]*[uU][ \t]*|--(?:proxy-)?user(?:=|[ \t]+))(?:\x22[^:'\x22\n]*:([^\x22\n$][^\x22\n]*)\x22|'[^:'\x22\n]*:([^'\n$][^'\n]*)'|(?:[^\s:'\x22<\-][^\s:'\x22<]*)?:([^\s'\x22$<][^\s'\x22]*))"
            ),
            1,
        ),
        // `Authorization: Basic <base64>`, also as a JSON or dict field. Base64 has a
        // capital or a digit after its first character ("authentication" has none) and
        // ends at a blank, a quote or the line's end (`HTTPBasicAuth(user, pw)` does not)
        rule(
            "basic-auth",
            r"(?m)(?i:\bauthorization['\x22]?\s*[:=]\s*['\x22]?basic)\s+([A-Za-z0-9+/][a-z]*[A-Z0-9+/][A-Za-z0-9+/]{4,}={0,2})(?:$|[\s'\x22\\,;&])",
            1,
        ),
        // A key or a token in a header, also as a JSON or dict field: `X-Api-Key`,
        // `api-key`, `X-Auth-Key` (and `-secret-key`, `-access-key`), a name that ends in
        // `-token` (`PRIVATE-TOKEN`, `X-Auth-Token`), `Token:` alone after a quote, and
        // `Authorization` with any scheme or none (`Authorization: Token …`; Basic and
        // Bearer have their rules above). The value holds a digit with eight characters
        // before or after it (a variable's name in code has none), ends where a header
        // does, and looks like a secret ([`looks_secret`])
        rule(
            "api-key-header",
            r"(?im)(?:\b(?:proxy-)?authorization['\x22]?\s*[:=]\s*['\x22]?(?:[a-z][a-z0-9_\-]*[ \t]+)?|(?:^|[^a-z0-9_\-])(?:(?:[a-z0-9]+-)*api-?key|(?:[a-z0-9]+-)*(?:auth|secret|access)-key|(?:[a-z0-9]+-)+token)['\x22]?\s*[:=]\s*['\x22]?|['\x22]token:[ \t]+)([a-z0-9_~+/.\-]{8,}[0-9][a-z0-9_~+/.\-]*=*|[a-z0-9_~+/.\-]*[0-9][a-z0-9_~+/.\-]{8,}=*)(?:$|[\s'\x22\\,;&)}\]])",
            1,
        ),
        // Cookies sent or set in a header: what a `Cookie:` header holds, whole (to the
        // quote or the line's end), and the first pair's value of a `Set-Cookie:` (its
        // attributes stay). Eight characters or more with a digit among them, and no
        // `<placeholder>` or `$VARIABLE` ([`is_secret`])
        rule(
            "cookie",
            r"(?im)\bset-cookie['\x22]?\s*:\s*['\x22]?[^\s=;'\x22]+=([^\s;'\x22]{8,})|(?:^|[^a-z0-9_\-])cookie['\x22]?\s*:\s*['\x22]?([^\s=;'\x22]+=[^'\x22\n]{8,})",
            1,
        ),
        // `machine HOST login USER password VALUE` (or `default login …` at a line's
        // start) as ~/.netrc writes it, on one line or several. The host holds a dot or
        // a colon or is `localhost` ("each machine needs login and password set" is a
        // sentence); any value but a word that stands for one
        rule(
            "netrc-password",
            r"(?m)(?:\bmachine[ \t]+(?:localhost|[^\s.:]*[.:]\S*)|^[ \t]*default)\s+login\s+\S+\s+password\s+(\S+)",
            1,
        ),
        // `//registry/:_authToken=VALUE`, `//registry/:_auth=`, `:_password=` as
        // ~/.npmrc writes them, and `_auth=` or `_authToken=` as a line's first
        // characters (an older npm token is a UUID, which no other rule takes). The
        // value is of a token's characters and ends the line: a `${VARIABLE}` and code
        // (`_auth = HTTPBasicAuth(user, pw)`, an indented `_password = …`) are none
        rule(
            "npm-auth",
            r"(?m)(?://[^\s=]*:_(?:authToken|auth|password)|^_auth(?:Token)?)[ \t]*=[ \t]*['\x22]?([A-Za-z0-9+/=_.\-]{8,})['\x22]?[ \t]*$",
            1,
        ),
        // `- name: DB_PASSWORD` and `value: …` on the next line, as Kubernetes and
        // compose files write a variable: the name decides as an assignment's does
        // ([`named`]); a switch, a `$VARIABLE` and a `{{ template }}` are none
        rule(
            "named-value",
            r"(?m)^[ \t]*(?:-[ \t]+)?name:[ \t]*['\x22]?(?P<name>[A-Za-z0-9_.\-]+)['\x22]?[ \t]*\r?\n[ \t]*value:[ \t]*(?:\x22([^\x22\n]{4,})\x22|'([^'\n]{4,})'|([^\s'\x22#][^\s]{3,}))",
            2,
        ),
        // KEY=value / KEY: value where the name says it is secret (.env files, configs),
        // also on a diff's added or removed line (review STO-18). The name in upper case,
        // as an environment variable is: in any case, a declaration in code (`tokens:
        // bool,`) read as a secret whose value was its type (owner's note 8; lower-case
        // `key: value` is secret-field's and the random-token rule's)
        rule(
            "secret-assignment",
            // at the start of a line `NAME = value` or `NAME: value`; inside a line only
            // `NAME=value` after a blank or a quote, as a shell takes it (`cd x && DB_PASSWORD=… cmd`,
            // `docker run -e POSTGRES_PASSWORD=…`: issue 28). The value is what stands
            // between two quotes of one kind, on one line; with no quotes, or one that
            // never closes, it runs to the next blank or quote, and `#` starts a comment
            // only as its first character (issue 39: `"correct horse battery"` lost one
            // word, `hunt#er22` four letters). Not every such name names a secret, and
            // not every value is one: [`named`], [`is_secret`]
            r"(?m)(?:^[ \t]*(?:[+\-][ \t]*)?(?:export[ \t]+)?(?P<name>[A-Z0-9_]*(?:PASSWORD|PASSWD|PASS|PWD|SECRET|TOKEN|API_?KEY|PRIVATE_KEY|CREDENTIALS?)[A-Z0-9_]*)[ \t]*[=:][ \t]*|[ \t'\x22](?P<name2>[A-Z0-9_]*(?:PASSWORD|PASSWD|PASS|PWD|SECRET|TOKEN|API_?KEY|PRIVATE_KEY|CREDENTIALS?)[A-Z0-9_]*)=)(?:\x22([^\x22\n]{4,})\x22|'([^'\n]{4,})'|['\x22]?([^\s'\x22#][^\s'\x22]{3,}))",
            3,
        ),
        // `name=value` inside a line, the name in any case and ending in password,
        // passwd, secret, token or api_key: `…;Password=x;…` (a connection string),
        // `host=db password=x`, `export api_key=x`, `db_password=x ./run.sh`. After a
        // blank, `;` or a quote; the value has no blank, quote, bracket, comma or `$`,
        // ends at a blank, `;`, `&` or a quote (a call's argument, `password=pw)`, does
        // not), and must look like a secret ([`looks_secret`])
        rule(
            "inline-assignment",
            r"(?im)(?:^|[\s;'\x22])(?P<name>(?:[a-z0-9]+_)*(?:password|passwd|secret|token|api_?key))=([^\s;&'\x22()\[\]{}<>,$=][^\s;&'\x22()\[\]{}<>,$]{5,})(?:$|[\s;&'\x22])",
            2,
        ),
        // `password: value`, `passwd = "value"` at a line's start, the name in any case,
        // as YAML, TOML and ini files write a setting. A name in lower case is also a
        // declaration in code (`password: String,`, owner's note 8), so here the value
        // must look like a secret ([`looks_secret`]): eight characters or more with no
        // blank, a digit and a letter among them, between quotes or up to the line's end
        // (or a comment), and none of `( ) [ ] { } < > , ; $`
        rule(
            "secret-setting",
            r"(?m)^[ \t]*(?:[+\-][ \t]*)?(?P<name>[A-Za-z0-9_.\-]*(?i:password|passwd|secret|token|api_?key)[A-Za-z0-9_.\-]*)[ \t]*[=:][ \t]*(?:\x22([^\x22\s]{8,})\x22|'([^'\s]{8,})'|([^\s'\x22()\[\]{}<>,;$]{8,})[ \t]*(?:$|[ \t]#))",
            2,
        ),
        // "password": "value" in JSON / dict output: the value runs to the quote that
        // closes it, of the kind that opened it (plain, written out as `\"` inside a
        // shell string, `&quot;` in HTML, `'`), on one line, blanks and `&` included (a
        // quote written `\"` or `\'` inside closes nothing). A plain `"` that never
        // closes (an output cut short) takes the rest of the line; any other ends at a
        // blank or a quote, as before
        rule(
            "secret-field",
            &format!(
                r#"(?i)(?:\\?"|&quot;|')(?P<name>{SECRET_KEY})(?:\\?"|&quot;|')\s*:\s*(?:\\"([^"\n]{{4,}}?)\\"|"((?:[^"\\\n]|\\.){{4,}})"|&quot;([^\n]{{4,}}?)&quot;|'((?:[^'\\\n]|\\.){{4,}})'|"([^"\\\n]{{4,}})(?m:$)|(?:\\?"|&quot;|')([^"'&\\\s]{{4,}}))"#
            ),
            2,
        ),
    ]
});

/// Words a rule's match must contain. Some rules start with a case-insensitive
/// `\b` the regex engine cannot search fast; the literal check skips most texts first.
static PREFILTER: LazyLock<HashMap<&'static str, Regex>> = LazyLock::new(|| {
    HashMap::from([
        ("bearer-token", Regex::new(r"(?i)bearer").unwrap()),
        ("basic-auth", Regex::new(r"(?i)authorization").unwrap()),
        (
            "api-key-header",
            Regex::new(r"(?i)authorization|api-?key|-key|token").unwrap(),
        ),
        (
            "secret-setting",
            Regex::new(r"(?i)password|passwd|secret|token|api_?key").unwrap(),
        ),
        ("curl-user", Regex::new(r"curl").unwrap()),
        ("cookie", Regex::new(r"(?i)cookie").unwrap()),
        ("netrc-password", Regex::new(r"login").unwrap()),
        ("npm-auth", Regex::new(r"_auth|_password").unwrap()),
        ("named-value", Regex::new(r"value:").unwrap()),
        (
            "inline-assignment",
            Regex::new(r"(?i)password|passwd|secret|token|api_?key").unwrap(),
        ),
        (
            "password-option",
            Regex::new(r"mysql|mariadb|sshpass|login|redis-cli|mongo").unwrap(),
        ),
        // the rule's bounded span is a large pattern: only where a key is named
        ("private-key", Regex::new(r"PRIVATE KEY-----").unwrap()),
        (
            "secret-assignment",
            // the case is the rule's own (upper): in any case the short words leave the
            // engine no fast search, and every text of a log is read for this
            Regex::new(r"PASS|PWD|SECRET|TOKEN|API_?KEY|PRIVATE_KEY|CREDENTIAL").unwrap(),
        ),
    ])
});

/// The END marker of the `private-key` rule.
static KEY_END: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"-----END [A-Z0-9 ]*PRIVATE KEY-----").expect("a valid pattern"));

/// Characters at most between a private key's two markers.
const KEY_BETWEEN: usize = 8_000;

/// The private keys in `text`: each BEGIN marker (`begin`) to the first END marker after
/// it, when at most [`KEY_BETWEEN`] characters lie between them; a BEGIN inside a key
/// found starts none. Both kinds of marker are found once, so the time is linear in the
/// text.
fn private_keys(begin: &Regex, text: &str) -> Vec<(usize, usize)> {
    let ends: Vec<(usize, usize)> = KEY_END
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let mut out = Vec::new();
    let (mut next, mut from) = (0, 0);
    for b in begin.find_iter(text) {
        if b.start() < from {
            continue;
        }
        while ends.get(next).is_some_and(|(start, _)| *start < b.end()) {
            next += 1;
        }
        let Some(&(start, end)) = ends.get(next) else {
            break;
        };
        // a character is one to four bytes: only a span between the two is counted
        let bytes = start - b.end();
        if bytes <= KEY_BETWEEN
            || (bytes <= 4 * KEY_BETWEEN && text[b.end()..start].chars().count() <= KEY_BETWEEN)
        {
            out.push((b.start(), end));
            from = end;
        }
    }
    out
}

/// Where the rule `name` finds a secret in `text`: byte spans in the text's order, none
/// over another.
fn spans(name: &str, pattern: &Regex, group: usize, text: &str) -> Vec<(usize, usize)> {
    if name == "private-key" {
        return private_keys(pattern, text);
    }
    pattern
        .captures_iter(text)
        .filter_map(|found| secret_of(name, &found, group))
        .map(|secret| (secret.start(), secret.end()))
        .collect()
}

/// What a rule's match replaces: its group, or the first after it that took part (the
/// assignment rule has one per way of writing a value). `None` where the pattern
/// matched what is no secret after all ([`is_secret`]): [`find`] and
/// [`redact_secrets`] both ask here, so the watcher and an export agree.
fn secret_of<'t>(
    rule: &str,
    found: &regex::Captures<'t>,
    group: usize,
) -> Option<regex::Match<'t>> {
    let secret = if group == 0 {
        found.get(0)
    } else {
        (group..found.len()).find_map(|i| found.get(i))
    }?;
    let name = found.name("name").or_else(|| found.name("name2"));
    is_secret(rule, name.map(|n| n.as_str()), secret.as_str()).then_some(secret)
}

/// What a pattern cannot say (the regex crate has no look-ahead): whether the `value`
/// a rule matched, under `name` where the rule has one, is one to replace.
fn is_secret(rule: &str, name: Option<&str>, value: &str) -> bool {
    if name.is_some_and(|n| !named(n).holds(value)) {
        return false;
    }
    match rule {
        // `docker build --secret id=npm,src=.npmrc` names a mount
        "password-flag" => !value.starts_with("id=") && !describes_a_value(value),
        "api-key-header" | "secret-setting" | "inline-assignment" => looks_secret(value),
        "cookie" => value.bytes().any(|b| b.is_ascii_digit()) && !value.contains(['<', '$']),
        "netrc-password" => !stands_for_a_value(value),
        "named-value" => !is_switch(value) && !value.starts_with(['$', '{']),
        // `docker run --name mysql -p3306:3306` maps a port
        "password-option" => {
            !stands_for_a_value(value)
                && !value.starts_with(char::is_whitespace)
                && !(value.contains(':') && value.bytes().all(|b| b.is_ascii_digit() || b == b':'))
        }
        // `USE_API_KEY=false` is a switch. A number under a name whose only secret word
        // is "token" is a count (`MAX_TOKEN=4096`); a password made of digits is one
        "secret-assignment" => {
            let counts = name.is_some_and(|n| {
                let n = n.to_ascii_lowercase();
                !["passw", "secret", "key", "credential"]
                    .iter()
                    .any(|w| n.contains(w))
            });
            !is_switch(value) && !(counts && value.bytes().all(|b| b.is_ascii_digit()))
        }
        _ => true,
    }
}

/// Words between a flag's quotes that say what goes there: `--password "the password you
/// chose"`, `"your token here"`. Several words, no digit, and "password",
/// "passphrase", "token" or "your" among them; `"correct horse battery"` and `'it is a
/// secret'` are passphrases.
fn describes_a_value(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    value.contains(char::is_whitespace)
        && !value.bytes().any(|b| b.is_ascii_digit())
        && ["password", "passphrase", "token", "your "]
            .iter()
            .any(|w| lower.contains(w))
}

/// Whether a value under a name that is not sure to hold a secret (a header, a
/// setting in lower case) looks like one: a digit and a letter, and not a path or a
/// URL, a name with dots (`self.token2`, `config.db1.password`), or a word that stands
/// for a value.
fn looks_secret(value: &str) -> bool {
    let dotted_name = value.contains('.')
        && value.split('.').all(|part| {
            part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
    value.bytes().any(|b| b.is_ascii_digit())
        && value.bytes().any(|b| b.is_ascii_alphabetic())
        && !dotted_name
        && !value.contains("://")
        && !value.starts_with(['/', '~'])
        && !value.starts_with("./")
        && !stands_for_a_value(value)
}

/// `true`, `false` and what else a switch holds, in any case.
fn is_switch(value: &str) -> bool {
    const WORDS: [&str; 6] = ["true", "false", "null", "none", "undefined", "nil"];
    WORDS.contains(&value.to_ascii_lowercase().as_str())
}

/// What a name says of the value under it ([`named`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    /// No secret.
    Nothing,
    /// A secret (`DB_PASSWORD`, `authToken`, `api_key`).
    Secret,
    /// Tokens, which are secrets or a count of words (`AUTH_TOKENS`, `max_tokens`).
    Tokens,
    /// Something about a secret (`token_type`, `PASSWORD_FILE`, `JWT_SECRET_VERSION`).
    About,
    /// A password by a short word, in a name of two words or more (`DB_PASS`,
    /// `MYSQL_PWD`; `PWD` alone is the working folder, `PASS:` a test's result).
    Short,
}

impl Named {
    /// Whether `value`, under a name that says this, is a secret. Under "tokens": when
    /// it looks like one ([`looks_secret`]) and is no count (`4096`, `32k`). Under a
    /// name about a secret: only when it is one by itself ([`secret_by_itself`]); the
    /// second review of 2026-12-23 found a secret under `MY_TOKEN_VAR`, `PASSWORD_ENV`
    /// and `AUTH_TOKENS` left in an export.
    fn holds(self, value: &str) -> bool {
        match self {
            Named::Nothing => false,
            Named::Secret => true,
            Named::Tokens => looks_secret(value) && !is_count(value),
            Named::About => secret_by_itself(value),
            // no folder (`BUILD_PWD=/srv/x`), no `$VARIABLE`, no number
            Named::Short => {
                value.bytes().any(|b| b.is_ascii_alphabetic())
                    && !value.starts_with(['/', '~', '.', '$'])
            }
        }
    }
}

/// A number as a setting writes a count: `4096`, `200_000`, `1.5`, `32k`, `2M`.
fn is_count(value: &str) -> bool {
    let digits = value.trim_end_matches(['k', 'K', 'm', 'M']);
    value.len() - digits.len() <= 1
        && digits.starts_with(|c: char| c.is_ascii_digit())
        && digits
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '_' | '.' | ','))
}

/// Whether a value under a name that tells about a secret (`…_FILE`, `…_ENV`,
/// `…_VERSION`, `…_PREFIX`) is a secret all the same, not what the name says: twelve
/// characters or more, a small letter, a capital and a digit among them, looking like
/// one ([`looks_secret`]: no path from `/`, `~` or `./`, no URL, no name with dots, no
/// placeholder), not starting with a digit (a number, a time, a version) and not
/// ending as a file's name does (`.json`) or holding a `\` (a Windows path). A
/// variable's name (`OPENAI_KEY1`) has no small letter.
fn secret_by_itself(value: &str) -> bool {
    let has = |f: fn(&u8) -> bool| value.bytes().any(|b| f(&b));
    let file = value.rsplit_once('.').is_some_and(|(stem, ext)| {
        !stem.is_empty()
            && (1..=5).contains(&ext.len())
            && ext.bytes().all(|b| b.is_ascii_alphanumeric())
    });
    value.len() >= 12
        && has(u8::is_ascii_lowercase)
        && has(u8::is_ascii_uppercase)
        && !value.starts_with(|c: char| c.is_ascii_digit())
        && !file
        && !value.contains('\\')
        && looks_secret(value)
}

/// What a variable's, a key's or a setting's name says of its value: a secret,
/// something about one, or neither. Its words (parted at `_`, `-`, `.` and where a
/// capital follows a small letter; digits at a word's end dropped) are read: one must
/// end in a secret's word (`DB_PASSWORD`, `authToken`, `passwords`, `api_key`), or the
/// name names none. When the last says what is told about the secret (`token_type`,
/// `secret_name`, `TOKEN_EXPIRY`, `PASSWORD_FILE`) the name is about one. "tokens" is a
/// secret's word of its own kind when no other stands in the name: `max_tokens`,
/// `MAX_OUTPUT_TOKENS` count them, `AUTH_TOKENS` holds some, and the value tells which
/// ([`Named::holds`]). "tokenizer" is another word.
fn named(name: &str) -> Named {
    const SECRETS: [&str; 11] = [
        "password",
        "passwords",
        "passwd",
        "passwds",
        "secret",
        "secrets",
        "token",
        "credential",
        "credentials",
        "apikey",
        "apikeys",
    ];
    // what a name ends in when its value is about the secret
    const ABOUT: [&str; 46] = [
        "type",
        "types",
        "name",
        "names",
        "hint",
        "expiry",
        "expires",
        "expire",
        "expiration",
        "ttl",
        "lifetime",
        "timeout",
        "url",
        "uri",
        "endpoint",
        "path",
        "file",
        "dir",
        "len",
        "length",
        "size",
        "count",
        "limit",
        "budget",
        "usage",
        "header",
        "prefix",
        "suffix",
        "required",
        "enabled",
        "disabled",
        "policy",
        "field",
        "format",
        "version",
        "algorithm",
        "kind",
        "env",
        "var",
        "placeholder",
        "label",
        "regex",
        "pattern",
        "rotation",
        "age",
        "strength",
    ];
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut small = false;
    for c in name.chars() {
        let parts = matches!(c, '_' | '-' | '.') || (small && c.is_ascii_uppercase());
        if parts {
            words.push(std::mem::take(&mut word));
        }
        if !matches!(c, '_' | '-' | '.') {
            word.push(c.to_ascii_lowercase());
        }
        small = c.is_ascii_lowercase();
    }
    words.push(word);
    let words: Vec<&str> = words
        .iter()
        .map(|w| w.trim_end_matches(|c: char| c.is_ascii_digit()))
        .filter(|w| !w.is_empty())
        .collect();
    let secret = |(i, w): (usize, &&str)| {
        SECRETS.iter().any(|s| w.ends_with(s))
            || (matches!(*w, "key" | "keys") && i > 0 && matches!(words[i - 1], "api" | "private"))
    };
    let tokens = words.iter().filter(|w| w.ends_with("tokens")).count();
    let secrets = words.iter().enumerate().filter(|w| secret(*w)).count();
    let short = words.len() > 1 && words.iter().any(|w| matches!(*w, "pass" | "pwd"));
    match words.last() {
        _ if secrets + tokens == 0 && !short => Named::Nothing,
        Some(w) if ABOUT.contains(w) => Named::About,
        _ if secrets > 0 => Named::Secret,
        _ if tokens > 0 => Named::Tokens,
        _ => Named::Short,
    }
}

/// A word a manual writes where a value goes: `sshpass -p password`, `-p <password>`,
/// `-p ****`.
fn stands_for_a_value(value: &str) -> bool {
    const WORDS: [&str; 12] = [
        "password",
        "passwd",
        "pass",
        "pwd",
        "pw",
        "secret",
        "token",
        "key",
        "string",
        "value",
        "yourpassword",
        "changeme",
    ];
    let lower = value.to_ascii_lowercase();
    let first = value.chars().next();
    WORDS.contains(&lower.as_str())
        || first.is_some_and(|c| matches!(c, '<' | '[' | '{' | '$'))
        || first.is_some_and(|c| !c.is_ascii_alphanumeric() && value.chars().all(|x| x == c))
        || (value.len() >= 3 && lower.chars().all(|c| c == 'x'))
}

/// Whether `rule` can match `text` at all.
fn may_match(rule: &str, text: &str) -> bool {
    PREFILTER.get(rule).is_none_or(|p| p.is_match(text))
}

static HEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-fA-F\-]+$").unwrap());

/// Characters of a token (the reference's `[A-Za-z0-9+_\-]`; "/" splits paths).
fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '+' | '_' | '-')
}

/// Long tokens: 32 or more token characters, then up to two "=", not touching other
/// token characters on either side.
pub fn tokens(text: &str) -> Vec<(usize, usize)> {
    // Token characters are ASCII, so bytes give the same offsets as characters, faster
    static TABLE: LazyLock<[bool; 256]> =
        LazyLock::new(|| std::array::from_fn(|b| token_char(b as u8 as char)));
    let bytes = text.as_bytes();
    let is_token = |i: usize| i < bytes.len() && TABLE[bytes[i] as usize];
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !is_token(i) {
            i += 1;
            continue;
        }
        let start = i;
        while is_token(i) {
            i += 1;
        }
        let end = i;
        if end - start < 32 {
            continue;
        }
        let pads = text[end..]
            .bytes()
            .take(2)
            .take_while(|b| *b == b'=')
            .count();
        let mut k = pads;
        while k > 0 && text[end + k..].chars().next().is_some_and(token_char) {
            k -= 1;
        }
        out.push((start, end + k));
    }
    out
}

fn entropy(s: &str) -> f64 {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in s.chars() {
        *counts.entry(c).or_default() += 1;
    }
    let n = s.chars().count() as f64;
    -counts
        .values()
        .map(|c| *c as f64 / n * (*c as f64 / n).log2())
        .sum::<f64>()
}

/// A long token that is probably a credential, not a hash, id, path or word: letters of
/// both cases and digits, high entropy, and not plain hex.
pub fn looks_random(token: &str) -> bool {
    let core = token.trim_end_matches('=');
    if core.len() < 32 || HEX.is_match(core) {
        return false;
    }
    if core.chars().filter(|c| matches!(c, '-' | '_')).count() > 3 {
        return false; // dash-separated words: paths, slugs, encoded folder names
    }
    let has = |f: fn(&char) -> bool| core.chars().any(|c| f(&c));
    has(char::is_ascii_lowercase)
        && has(char::is_ascii_uppercase)
        && has(char::is_ascii_digit)
        && entropy(core) >= 4.3
}

/// Where a secret is in a text, by rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretSpan {
    /// The rule that matched.
    pub rule: &'static str,
    /// Byte offset of the start.
    pub start: usize,
    /// Byte offset of the end.
    pub end: usize,
}

/// Where the secrets in `text` are. With `random_tokens`, also long random-looking
/// tokens (the `random-token` rule).
pub fn find(text: &str, random_tokens: bool) -> Vec<SecretSpan> {
    // in the text's order and none over another, after each rule: a span is looked up
    // among the earlier ones by a search, not by reading them all (40,000 assignments
    // took 3.2 s in the secrets watcher; the second review of 2026-12-23)
    let mut out: Vec<SecretSpan> = Vec::new();
    for (name, pattern, group) in SECRET_RULES.iter() {
        if !may_match(name, text) {
            continue;
        }
        let fresh: Vec<SecretSpan> = spans(name, pattern, *group, text)
            .into_iter()
            // what an earlier rule found is found: one secret, one name
            .filter(|(start, end)| {
                let at = out.partition_point(|s| s.end <= *start);
                out.get(at).is_none_or(|s| s.start >= *end)
            })
            .map(|(start, end)| SecretSpan {
                rule: name,
                start,
                end,
            })
            .collect();
        if !fresh.is_empty() {
            out.extend(fresh);
            out.sort_by_key(|s| s.start);
        }
    }
    if random_tokens {
        let mut random = Vec::new();
        for (a, b) in tokens(text) {
            // the token starts or ends inside what a rule found
            let starts = out.partition_point(|s| s.end <= a);
            let ends = out.partition_point(|s| s.end < b);
            let overlaps = out.get(starts).is_some_and(|s| s.start <= a)
                || out.get(ends).is_some_and(|s| s.start < b);
            if looks_random(&text[a..b]) && !overlaps {
                random.push(SecretSpan {
                    rule: "random-token",
                    start: a,
                    end: b,
                });
            }
        }
        out.extend(random);
    }
    out.sort_by_key(|s| s.start);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_rules_and_spans() {
        let gh = format!("ghp_{}", "Fake".repeat(9));
        let aws = format!("AKIA{}", "FAKE".repeat(4));
        let text = format!("x={gh} and {aws}");
        let spans: Vec<(&str, &str)> = find(&text, true)
            .iter()
            .map(|s| (s.rule, &text[s.start..s.end]))
            .collect();
        assert_eq!(
            spans,
            [
                ("github-token", gh.as_str()),
                ("aws-access-key", aws.as_str())
            ]
        );
        assert!(find("3f2a9c1d0e commit", true).is_empty());
    }

    #[test]
    fn random_tokens_but_not_hashes_or_paths() {
        let token = "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA";
        assert_eq!(
            find(&format!("key {token} end"), true)[0].rule,
            "random-token"
        );
        assert!(find(&format!("key {token} end"), false).is_empty());
        assert!(find("0123456789abcdef0123456789abcdef01234567", true).is_empty());
        assert!(find("-Users-dev-Desktop-some-long-project-folder-name-x", true).is_empty());
        assert_eq!(tokens(&format!("{token}==")), [(0, token.len() + 2)]);
        // Byte offsets stay right next to multi-byte characters
        let text = format!("é{token}ü");
        assert_eq!(tokens(&text), [(2, 2 + token.len())]);
    }

    #[test]
    fn a_declaration_in_code_is_no_secret_assignment() {
        // owner's note 8: the name was matched in any case, so a parameter `tokens: bool,`
        // read as a TOKEN whose value was its type; a name now looks like an environment
        // variable (upper case, digits, `_`), as in .env files
        for code in [
            "        tokens: bool,\n",
            "    password: String,\n",
            "  token: string;\n",
            "    api_key: Option<String>,\n",
            "fn scan(secret: &str) {}\n",
        ] {
            assert!(
                find(code, false).is_empty(),
                "{code:?}: {:?}",
                find(code, false)
            );
        }
        for line in [
            "API_TOKEN=abc123\n",
            "export DB_PASSWORD=\"hunter22\"\n",
            "SECRET_KEY: s3cr3t\n",
            "-API_KEY=old1\n",
        ] {
            let hits = find(line, false);
            assert_eq!(
                hits.iter().map(|h| h.rule).collect::<Vec<_>>(),
                ["secret-assignment"],
                "{line:?}"
            );
        }
    }

    #[test]
    fn an_assignment_inside_a_command_line_is_found() {
        // issue 28: the rule looked at the start of a line only, so a variable set in
        // front of a command or given to `docker run -e` stayed in a redacted export
        for (line, secret) in [
            ("cd app && DB_PASSWORD=hunter22 npm run x\n", "hunter22"),
            (
                "docker run -e POSTGRES_PASSWORD=s3cr3t-pw postgres\n",
                "s3cr3t-pw",
            ),
            ("env API_KEY='abcd1234' ./run.sh\n", "abcd1234"),
            ("$ GITHUB_TOKEN=\"ghx-1234\" gh api user\n", "ghx-1234"),
            (
                "docker run -e \"POSTGRES_PASSWORD=hunter22\" postgres\n",
                "hunter22",
            ),
        ] {
            let hits = find(line, false);
            assert_eq!(
                hits.iter()
                    .map(|h| (h.rule, &line[h.start..h.end]))
                    .collect::<Vec<_>>(),
                [("secret-assignment", secret)],
                "{line:?}"
            );
        }
        // inside a line only `NAME=value`, written as a shell writes it: prose and code
        // with the word in them stay
        for line in [
            "the API_KEY: see the vault\n",
            "if MAX_TOKENS == limit {\n",
            "let x = SECRET_LEN = 4096;\n",
        ] {
            assert!(
                find(line, false).is_empty(),
                "{line:?}: {:?}",
                find(line, false)
            );
        }
    }

    #[test]
    fn a_name_inside_an_address_is_no_assignment_but_a_parameter() {
        let line = "curl https://x.example/?MY_TOKEN=abcd1234\n";
        let rules: Vec<_> = find(line, false).iter().map(|h| h.rule).collect();
        assert_eq!(rules, ["url-parameter"]);
    }

    #[test]
    fn an_assignment_s_value_is_taken_whole() {
        // issue 39: the value ended at the first blank, quote or `#`, so a quoted
        // passphrase kept all but its first word and a `#` inside a password kept what
        // came after it (or, under four characters before it, the whole password)
        let mut wrong = Vec::new();
        for (line, secret) in [
            (
                "export DB_PASSWORD=\"correct horse battery\"\n",
                "correct horse battery",
            ),
            ("DB_PASSWORD='it is a secret' ./run.sh\n", "it is a secret"),
            ("DB_PASSWORD=hunt#er22-9981\n", "hunt#er22-9981"),
            ("DB_PASSWORD=p#ssw0rd-9981\n", "p#ssw0rd-9981"),
            // a comment starts after a blank; a quote that never closes ends at a blank
            ("DB_PASSWORD=hunter22 # the old one\n", "hunter22"),
            ("DB_PASSWORD=\"hunter22 and\n", "hunter22"),
        ] {
            let hits = find(line, false);
            let got: Vec<_> = hits
                .iter()
                .map(|h| (h.rule, &line[h.start..h.end]))
                .collect();
            if got != [("secret-assignment", secret)] {
                wrong.push(format!("{line:?}: {got:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(find("API_KEY= #todo-later\n", false).is_empty());
        assert_eq!(
            redact_secrets(
                "export DB_PASSWORD=\"correct horse battery\"\n",
                &mut Report::default()
            ),
            "export DB_PASSWORD=\"[REDACTED:secret-assignment]\"\n"
        );
    }

    #[test]
    fn credentials_given_to_a_command_or_a_header_are_found() {
        // issue 39: formats no rule matched (every value here is made up)
        let cases: [(&str, &str, &str); 14] = [
            (
                "aws_secret_access_key = madeUp/value+made/up0001\n",
                "aws-secret-key",
                "madeUp/value+made/up0001",
            ),
            (
                "aws_secret_access_key=madeUp/value+made/up0001\n",
                "aws-secret-key",
                "madeUp/value+made/up0001",
            ),
            (
                "mysql --password=hunter22 -h db.example\n",
                "password-flag",
                "hunter22",
            ),
            (
                "mysqldump --user app --password hunter22 shop\n",
                "password-flag",
                "hunter22",
            ),
            (
                "tool --password \"correct horse battery\" run\n",
                "password-flag",
                "correct horse battery",
            ),
            (
                "tool --password='made up words' run\n",
                "password-flag",
                "made up words",
            ),
            (
                "curl -u alice:hunter22 https://x.example/api\n",
                "curl-user",
                "hunter22",
            ),
            (
                "curl -s --user alice:hunter22 https://x.example/api\n",
                "curl-user",
                "hunter22",
            ),
            (
                "curl -u \"alice:made up words\" https://x.example/api\n",
                "curl-user",
                "made up words",
            ),
            (
                "Authorization: Basic bWFkZTp1cHZhbHVl\n",
                "basic-auth",
                "bWFkZTp1cHZhbHVl",
            ),
            (
                "curl -H \"authorization: basic bWFkZTp1cA==\" https://x.example\n",
                "basic-auth",
                "bWFkZTp1cA==",
            ),
            (
                "{\"Authorization\": \"Basic bWFkZTp1cHZhbHVl\"}\n",
                "basic-auth",
                "bWFkZTp1cHZhbHVl",
            ),
            (
                "curl -H 'X-Api-Key: made-up-key-0001' https://x.example\n",
                "api-key-header",
                "made-up-key-0001",
            ),
            (
                "headers = {\"x-api-key\": \"made-up-key-0001\"}\n",
                "api-key-header",
                "made-up-key-0001",
            ),
        ];
        let mut wrong = Vec::new();
        for (i, (line, rule, value)) in cases.iter().enumerate() {
            let hits = find(line, false);
            let got: Vec<_> = hits
                .iter()
                .map(|h| (h.rule, &line[h.start..h.end]))
                .collect();
            if got != [(*rule, *value)] {
                let rules: Vec<_> = hits.iter().map(|h| (h.rule, h.start, h.end)).collect();
                wrong.push(format!("case {i}: wanted {rule}, found {rules:?}"));
            }
            let out = redact_secrets(line, &mut Report::default());
            if out.contains(value) || !out.contains(&format!("[REDACTED:{rule}]")) {
                wrong.push(format!("case {i}: not replaced"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn help_texts_prose_and_variables_are_no_credentials() {
        // issue 39: what the new rules must leave: a flag's help, a sentence, code that
        // names a variable, another program's `-u`
        let lines = [
            // aws-secret-key
            "set aws_secret_access_key in ~/.aws/credentials\n",
            "aws_secret_access_key = <your secret key>\n",
            "aws_secret_access_key = $AWS_SECRET\n",
            "aws_secret_access_key=awsSecretAccessKey,\n",
            // password-flag
            "  -p, --password string   Password\n",
            "  -W, --password    force password prompt\n",
            "  --password=PASS  the password to use\n",
            "usage: tool [--password=<password>] [--host HOST]\n",
            "the --password option is required\n",
            "docker login --password-stdin registry.example\n",
            "tool --password \"$DB_PASS\" --password=$DB_PASS run\n",
            "tool --password --verbose\n",
            "mysql -u root --password 2>/dev/null\n",
            "mysql -u root --password 2>&1 | head\n",
            "tool --password 3 retries\n",
            // curl-user
            "curl -u alice https://x.example:8080/api\n",
            "curl -u \"$USER:$PASS\" https://x.example\n",
            "curl -u <user>:<token> https://x.example\n",
            "curl --user-agent \"probe: 1.0\" https://x.example\n",
            "docker run -u 1000:1000 image\n",
            "git push -u origin HEAD:main\n",
            "curl -s https://x.example | sort -u k:v1\n",
            // basic-auth
            "Authorization: Basic authentication is required\n",
            "WWW-Authenticate: Basic realm=\"made up\"\n",
            "Authorization: Basic <credentials>\n",
            "Authorization: Basic $ENCODED\n",
            // api-key-header
            "send the key in the X-Api-Key: header\n",
            "x-api-key: required\n",
            "curl -H \"x-api-key: $ANTHROPIC_API_KEY\" https://x.example\n",
            "  'x-api-key': process.env.ANTHROPIC_API_KEY,\n",
            "  \"x-api-key\": apiKeyFromTheEnvironment(),\n",
        ];
        let mut wrong = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let hits = find(line, false);
            if !hits.is_empty() {
                let rules: Vec<_> = hits.iter().map(|h| (h.rule, h.start, h.end)).collect();
                wrong.push(format!("line {i}: {rules:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_private_key_is_its_own_lines_never_the_document_between_two_markers() {
        // issue 28: `.*?` between a BEGIN and a later END took whatever lay between: a
        // BEGIN line quoted in one turn and an END line in a later one replaced the
        // turns between them (and broke a JSON export)
        let between = "The second turn says something long enough to be a line.\n".repeat(200);
        let quoted = format!(
            "grep found `-----BEGIN RSA PRIVATE KEY-----` in docs/x.md.\n\n## Turn 2\n\n{between}\nand the end marker is -----END RSA PRIVATE KEY-----\n"
        );
        assert!(
            find(&quoted, false).iter().all(|h| h.rule != "private-key"),
            "{:?}",
            find(&quoted, false)
        );
        assert_eq!(redact_secrets(&quoted, &mut Report::default()), quoted);
        // a key is found whole: plain, with its PEM headers, and with `\n` written out
        // as in a JSON string
        let body = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7\nVJTUt9Us8cKjMzEfYyjiWA4R4/M2bS1GB4t7NXp98C3SC6dVMvDu\n";
        for key in [
            format!("-----BEGIN PRIVATE KEY-----\n{body}-----END PRIVATE KEY-----"),
            format!(
                "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\nDEK-Info: AES-256-CBC,0A1B\n\n{body}-----END RSA PRIVATE KEY-----"
            ),
            format!(
                "-----BEGIN OPENSSH PRIVATE KEY-----\\n{}-----END OPENSSH PRIVATE KEY-----",
                body.replace('\n', "\\n")
            ),
        ] {
            let text = format!("before\n{key}\nafter");
            let hits: Vec<_> = find(&text, false)
                .into_iter()
                .filter(|h| h.rule == "private-key")
                .collect();
            assert_eq!(hits.len(), 1, "{key}");
            assert_eq!(&text[hits[0].start..hits[0].end], key);
        }
        // a key as a tool shows it, each line behind a number or a path: nothing of it
        // is left in an export (the export runs no random-token rule to catch a line)
        let lines: Vec<&str> = body.lines().collect();
        for (prefix, sep) in [
            ("     ", "\t"),
            ("", "→"),
            ("/Users/dev/.ssh/id_rsa:", ":"),
            (
                "/Users/someone/Desktop/Development/Rust/project/keys/id_rsa:",
                ":",
            ),
            ("> ", ""),
            ("+", ""),
        ] {
            let mut text = String::from("before\n");
            let mut n = 0;
            let mut line = |l: &str| {
                n += 1;
                let number = if sep.is_empty() {
                    String::new()
                } else {
                    format!("{n}{sep}")
                };
                format!("{prefix}{number}{l}\n")
            };
            text += &line("-----BEGIN RSA PRIVATE KEY-----");
            for l in &lines {
                text += &line(l);
            }
            text += &line("-----END RSA PRIVATE KEY-----");
            text += "after\n";
            let out = redact_secrets(&text, &mut Report::default());
            assert!(
                lines.iter().all(|l| !out.contains(l)) && out.contains("[REDACTED:private-key]"),
                "{prefix:?} {sep:?}: {out}"
            );
            assert!(
                out.starts_with("before\n") && out.ends_with("after\n"),
                "{out}"
            );
        }
    }

    #[test]
    fn the_prefilters_keep_every_match() {
        let bearer = "Authorization: BEARER abcdefghijklmnopqrstuvwxyz";
        assert_eq!(find(bearer, false)[0].rule, "bearer-token");
        assert_eq!(
            find("export API_KEY=hunter22\n", false)[0].rule,
            "secret-assignment"
        );
        assert_eq!(
            find("DB_CREDENTIALS: abcd", false)[0].rule,
            "secret-assignment"
        );
        assert_eq!(
            find("AUTHORIZATION: BASIC bWFkZTp1cHZhbHVl", false)[0].rule,
            "basic-auth"
        );
        assert_eq!(
            find("X-API-KEY: made-up-key-0001", false)[0].rule,
            "api-key-header"
        );
        for (text, rule) in [
            ("APIKEY: made-up-key-0001", "api-key-header"),
            ("Private-TOKEN: made-up-key-0001", "api-key-header"),
            ("AUTHORIZATION: made-up-key-0001", "api-key-header"),
            ("Passwd: made-up-key-0001", "secret-setting"),
            ("Api_Key = 'made-up-key-0001'", "secret-setting"),
            ("mariadb-dump -pmade-up", "password-option"),
            ("docker login -p made-up", "password-option"),
            ("redis-cli -a made-up", "password-option"),
            ("sshpass -pmade-up ssh h", "password-option"),
            ("curl -umade:up", "curl-user"),
        ] {
            assert_eq!(find(text, false)[0].rule, rule, "{text}");
        }
    }

    #[test]
    fn an_assignment_on_a_diff_line_is_found() {
        // review STO-18: a removed or added line of a rendered diff starts with - or +
        let diff =
            "@@ -1,2 +1 @@\n-API_KEY=s3cretpass7\n+ export SMTP_PASSWORD=hunter22\n DEBUG=1\n";
        let found: Vec<&str> = find(diff, false)
            .iter()
            .map(|s| &diff[s.start..s.end])
            .collect();
        assert_eq!(found, ["s3cretpass7", "hunter22"]);
        // a flag is not a diff line: it is the flag rule's
        let flag: Vec<_> = find("--api_key=s3cretpass7\n", false)
            .iter()
            .map(|s| s.rule)
            .collect();
        assert_eq!(flag, ["password-flag"]);
    }
}

/// What `redact` replaced: (rule, line, a masked preview).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// Each replacement.
    pub hits: Vec<(String, usize, String)>,
}

/// The line a place of a text is on, for places asked in the text's order: each asks
/// only for the lines since the one before (counted from the text's start for every hit,
/// a megabyte of hits took 7 to 43 s to redact; the second security review of
/// 2026-12-23).
#[derive(Default)]
struct Lines {
    at: usize,
    before: usize,
}

impl Lines {
    /// The line (from 1) of the byte `start` of `text`, not before the last place asked.
    fn of(&mut self, text: &str, start: usize) -> usize {
        let start = start.min(text.len()).max(self.at);
        let more = text.as_bytes()[self.at..start].iter();
        self.before += more.filter(|b| **b == b'\n').count();
        self.at = start;
        self.before + 1
    }
}

impl Report {
    fn add(&mut self, rule: &str, line: usize, secret: &str) {
        let preview = if secret.chars().count() > 8 {
            secret.chars().take(4).collect::<String>() + "…"
        } else {
            "…".into()
        };
        self.hits.push((rule.to_string(), line, preview));
    }

    /// The report written next to a redacted export; it never repeats a secret.
    pub fn summary(&self) -> String {
        if self.hits.is_empty() {
            return "ccvista --redact: nothing replaced.\n".into();
        }
        let mut counts: Vec<(String, usize)> = Vec::new();
        for (rule, _, _) in &self.hits {
            match counts.iter_mut().find(|(r, _)| r == rule) {
                Some((_, n)) => *n += 1,
                None => counts.push((rule.clone(), 1)),
            }
        }
        counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let mut out = vec![
            "ccvista --redact report (secrets are not repeated here)".to_string(),
            String::new(),
        ];
        out.extend(counts.iter().map(|(rule, n)| format!("{n:5}  {rule}")));
        out.extend([
            String::new(),
            "line   rule                 starts with".to_string(),
        ]);
        // line 0: replaced in the log's text before rendering (review STO-4)
        out.extend(self.hits.iter().map(|(rule, line, preview)| {
            let line = if *line == 0 {
                "log".to_string()
            } else {
                line.to_string()
            };
            format!("{line:<6} {rule:<20} {preview}")
        }));
        out.join("\n") + "\n"
    }
}

/// Who and where the export was made, to anonymize.
#[derive(Debug, Clone, Default)]
pub struct Identity {
    /// The home folder.
    pub home: String,
    /// The user name.
    pub user: String,
    /// The host name (first part).
    pub host: String,
}

impl Identity {
    /// This machine's home, user and host.
    pub fn of_this_machine() -> Self {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_default();
        let user = home.rsplit(['/', '\\']).next().unwrap_or("").to_string();
        let host = crate::process::command("hostname")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let host = host.split('.').next().unwrap_or("").to_string();
        Self { home, user, host }
    }
}

static EMAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}\b").unwrap());

fn alnum_at(text: &str, i: usize, before: bool) -> bool {
    let c = if before {
        text[..i].chars().next_back()
    } else {
        text[i..].chars().next()
    };
    c.is_some_and(|c| c.is_ascii_alphanumeric())
}

/// Whether the address at `start..end` is git's user on a host, not a person's e-mail:
/// `git@github.com:org/repo` or `ssh://git@github.com/org/repo` (issue 39). Only the
/// user `git`: `alice@build.example.com:/srv` names a person and stays an address.
fn ssh_remote(text: &str, start: usize, end: usize) -> bool {
    let path_follows = text[end..]
        .strip_prefix(':')
        .and_then(|rest| rest.chars().next())
        .is_some_and(|c| !c.is_whitespace());
    text[start..end].starts_with("git@") && (path_follows || text[..start].ends_with("://"))
}

/// Replace every match of `pattern` whose neighbours pass `ok` with `with`.
fn replace_checked(
    text: &str,
    pattern: &Regex,
    with: &dyn Fn(&regex::Captures) -> String,
    ok: &dyn Fn(&str, usize, usize) -> bool,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for c in pattern.captures_iter(text) {
        let m = c.get(0).unwrap();
        if !ok(text, m.start(), m.end()) {
            continue;
        }
        out.push_str(&text[last..m.start()]);
        out.push_str(&with(&c));
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

/// Secrets replaced by `[REDACTED:<rule>]`, random-looking tokens by
/// `[REDACTED:token?]`, and the home path, user, host and e-mail addresses anonymized.
/// It cannot promise to catch everything: review the export and the report.
pub fn redact(text: &str, who: &Identity, report: &mut Report) -> String {
    anonymize(redact_secrets(text, report), who)
}

/// Every string in a JSON value with its secrets replaced, as [`redact_secrets`] does;
/// keys stay. Each replacement is reported with line 0: found in the log, before
/// rendering (review STO-4).
pub fn redact_value(value: &mut serde_json::Value, report: &mut Report) {
    use serde_json::Value;
    match value {
        Value::String(s) => {
            if let Some(clean) = redact_in_log(s, report) {
                *s = clean;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| redact_value(v, report)),
        Value::Object(map) => map.values_mut().for_each(|v| redact_value(v, report)),
        _ => {}
    }
}

/// A whole JSON document redacted as [`redact`] does a text, string by string and never
/// across one's end (issue 39: over the document's text a replacement could take half
/// of an escape, `\n` or `\"`, and the result did not parse). Keys are cleaned as the
/// text pass cleaned them, and what stands under a key that names a secret
/// (`"api_key": "…"`) is replaced as [`redact_fields`] does. Replacements are reported
/// with line 0.
pub fn redact_document(value: &mut serde_json::Value, who: &Identity, report: &mut Report) {
    use serde_json::Value;
    let clean = |s: &str, report: &mut Report| {
        let secrets = redact_in_log(s, report).unwrap_or_else(|| s.to_string());
        anonymize(secrets, who)
    };
    match value {
        Value::String(s) => *s = clean(s, report),
        Value::Array(items) => {
            for v in items {
                redact_document(v, who, report);
            }
        }
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, mut v) in std::mem::take(map) {
                redact_below(&mut v, names_field(&key), report);
                redact_document(&mut v, who, report);
                out.insert(clean(&key, report), v);
            }
            *map = out;
        }
        _ => {}
    }
}

/// What stands under a key that names a secret (`"api_key": "…"`) replaced as the
/// `secret-field` rule does, at any depth: a string, a number, and every string and
/// number of a list or an object under such a key; reported with line 0. Whether
/// something was.
pub fn redact_fields(value: &mut serde_json::Value, report: &mut Report) -> bool {
    use serde_json::Value;
    match value {
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |any, v| redact_fields(v, report) | any),
        Value::Object(map) => map
            .iter_mut()
            .fold(false, |any, (key, v)| match names_field(key) {
                Named::Nothing => redact_fields(v, report) | any,
                named => redact_below(v, named, report) | any,
            }),
        _ => false,
    }
}

/// Every string and number at or under `value`, which stands under a key that names a
/// secret, replaced whole, whatever it holds (issue 39: the rule's own value stopped at
/// a blank, a quote, `&` or a backslash). What stays: a text of fewer than the rule's
/// four characters, one replaced already, `true`, `false` and `null`; and under a key
/// that counts tokens or tells about a secret (`named`), every number and each text that
/// is no secret there ([`Named::holds`]). Whether something was replaced.
fn redact_below(value: &mut serde_json::Value, named: Named, report: &mut Report) -> bool {
    use serde_json::Value;
    let name = "secret-field";
    if named == Named::Nothing {
        return false;
    }
    let text = match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => {
            return items
                .iter_mut()
                .fold(false, |any, v| redact_below(v, named, report) | any);
        }
        Value::Object(map) => {
            return map
                .values_mut()
                .fold(false, |any, v| redact_below(v, named, report) | any);
        }
        Value::Bool(_) | Value::Null => return false,
    };
    if text.chars().count() < 4 || text.starts_with("[REDACTED") {
        return false;
    }
    if named != Named::Secret && (value.is_number() || !named.holds(&text)) {
        return false;
    }
    report.add(name, 1, &text);
    *value = Value::String(format!("[REDACTED:{name}]"));
    true
}

/// A text read from the log with its secrets replaced, as [`redact_secrets`] does, or
/// `None` when it holds none; each replacement is reported with line 0 (found in the
/// log, before rendering).
pub fn redact_in_log(text: &str, report: &mut Report) -> Option<String> {
    let mut found = Report::default();
    let clean = redact_secrets(text, &mut found);
    if found.hits.is_empty() {
        return None;
    }
    report
        .hits
        .extend(found.hits.into_iter().map(|(rule, _, p)| (rule, 0, p)));
    Some(clean)
}

/// Secrets replaced by `[REDACTED:<rule>]` and random-looking tokens by
/// `[REDACTED:token?]`; nothing anonymized.
pub fn redact_secrets(text: &str, report: &mut Report) -> String {
    let mut text = text.to_string();
    for (name, pattern, group) in SECRET_RULES.iter() {
        if !may_match(name, &text) {
            continue;
        }
        let (mut out, mut last, mut lines) = (String::new(), 0, Lines::default());
        for (a, b) in spans(name, pattern, *group, &text) {
            if text[a..b].starts_with("[REDACTED") {
                continue;
            }
            report.add(name, lines.of(&text, a), &text[a..b]);
            out.push_str(&text[last..a]);
            out.push_str(&format!("[REDACTED:{name}]"));
            last = b;
        }
        if last > 0 {
            out.push_str(&text[last..]);
            text = out;
        }
    }
    let source = text.clone();
    let mut out = String::new();
    let (mut last, mut lines) = (0, Lines::default());
    for (a, b) in tokens(&source) {
        if !looks_random(&source[a..b]) {
            continue;
        }
        report.add("random-token", lines.of(&source, a), &source[a..b]);
        out.push_str(&source[last..a]);
        out.push_str("[REDACTED:token?]");
        last = b;
    }
    out.push_str(&source[last..]);
    out
}

/// The home folder as text may spell it. A Windows home (`C:\Users\ana`, from
/// USERPROFILE) is also written with `/` (the core's own spelling) and, inside JSON, with
/// each `\` doubled (read-through of 2026-12-23, W7). A home with no drive and no `\` has
/// its one spelling.
fn home_spellings(home: &str) -> Vec<String> {
    let mut all = vec![home.to_string()];
    let b = home.as_bytes();
    let drive = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    if drive || home.contains('\\') {
        let back = home.replace('/', "\\");
        for spelled in [home.replace('\\', "/"), back.replace('\\', "\\\\"), back] {
            if !all.contains(&spelled) {
                all.push(spelled);
            }
        }
    }
    all
}

fn anonymize(mut text: String, who: &Identity) -> String {
    if !who.home.is_empty() && who.home != "/" {
        for home in home_spellings(&who.home) {
            text = text.replace(&home, "~");
        }
        let encoded: String = who
            .home
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        text = text.replace(&format!("{encoded}-"), "-~-"); // Claude Code's folder names
    }
    text = replace_checked(&text, &EMAIL, &|_| "[email]".into(), &|t, start, end| {
        !ssh_remote(t, start, end)
    });
    if who.host.len() >= 5 {
        let host = Regex::new(&format!(r"\b{}\b", regex::escape(&who.host))).unwrap();
        text = host.replace_all(&text, "[host]").into_owned();
    }
    if who.user.is_empty() {
        return text;
    }
    // short user names ("max", "dev") would scrub ordinary words: only where they are
    // clearly a user name; longer ones anywhere as a whole word
    let u = regex::escape(&who.user);
    // after `/Users/`, and as Windows and JSON write it: `\Users\`, `\\Users\\`
    let in_path = Regex::new(&format!(
        r"(?i)((?:/|\\{{1,2}})(?:Users|home)(?:/|\\{{1,2}})){u}"
    ))
    .unwrap();
    text = replace_checked(
        &text,
        &in_path,
        &|c| format!("{}[user]", &c[1]),
        &|t, _, end| !alnum_at(t, end, false),
    );
    let at = Regex::new(&format!(r"(?i){u}@")).unwrap();
    text = replace_checked(&text, &at, &|_| "[user]@".into(), &|t, start, _| {
        !alnum_at(t, start, true)
    });
    if who.user.len() >= 5 {
        let word = Regex::new(&format!(r"(?i){u}")).unwrap();
        text = replace_checked(&text, &word, &|_| "[user]".into(), &|t, start, end| {
            !alnum_at(t, start, true) && !alnum_at(t, end, false)
        });
    }
    text
}
