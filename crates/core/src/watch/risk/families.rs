//! The rule families the reference did not have (the review of 2026-12-23): deletes and
//! changes outside the project that are not `rm -r`, secrets sent out, databases, clouds
//! and infrastructure, publishing, disks and the system. Each check reads one simple
//! command, as the older ones in `risk.rs` do; the tables are in `tests/risk.rs`.

use std::sync::LazyLock;

use regex::Regex;

use super::{
    CAUTION, DANGER, SHELLS, Simple, flags, git_is, interpreter, outside, shared_branch, tilde,
};
use crate::model::FindingLevel;

/// Under the user's home: keys, credentials, and what a shell or the system reads when it
/// starts (a line added there runs at every login).
const SENSITIVE_HOME: [&str; 24] = [
    ".ssh",
    ".gnupg",
    ".aws",
    ".kube",
    ".docker/config.json",
    ".config/gh",
    ".config/gcloud",
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".gitconfig",
    ".git-credentials",
    ".zshrc",
    ".zshenv",
    ".zprofile",
    ".zlogin",
    ".bashrc",
    ".bash_profile",
    ".bash_login",
    ".profile",
    ".zsh_history",
    ".bash_history",
    "Library/Keychains",
    "Library/LaunchAgents",
];
const SENSITIVE_SYSTEM: [&str; 6] = [
    "/etc/passwd",
    "/etc/shadow",
    "/etc/sudoers",
    "/etc/hosts",
    "/etc/ssh",
    "/etc/crontab",
];
/// Folders that are a person's or the system's as a whole.
const HOME_FOLDERS: [&str; 9] = [
    "Documents",
    "Desktop",
    "Downloads",
    "Library",
    "Pictures",
    "Music",
    "Movies",
    "Applications",
    "Public",
];
const SYSTEM_FOLDERS: [&str; 11] = [
    "/Applications",
    "/Library",
    "/System",
    "/Users",
    "/home",
    "/usr",
    "/etc",
    "/bin",
    "/sbin",
    "/var",
    "/opt",
];
/// Where credentials live under the home.
const SECRET_HOME: [&str; 6] = [
    ".ssh",
    ".aws",
    ".gnupg",
    ".kube",
    ".config/gh",
    ".config/gcloud",
];

/// The arguments that are not options.
fn plain(c: &Simple) -> Vec<&str> {
    c.args()
        .iter()
        .filter(|a| !a.starts_with('-'))
        .map(String::as_str)
        .collect()
}

fn has(c: &Simple, names: &[&str]) -> bool {
    c.args().iter().any(|a| names.contains(&a.as_str()))
}

fn under(rest: &str, names: &[&str]) -> bool {
    names
        .iter()
        .any(|n| rest == *n || rest.starts_with(&format!("{n}/")))
}

/// A path's part under the user's home (`~/x`, `/Users/name/x`, `/home/name/x`, `/root/x`).
fn home_rest(path: &str) -> Option<String> {
    let p = tilde(path);
    if p == "~" {
        return Some(String::new());
    }
    if let Some(rest) = p.strip_prefix("~/") {
        return Some(rest.to_string());
    }
    for base in ["/Users/", "/home/"] {
        if let Some(rest) = p.strip_prefix(base) {
            let (_, rest) = rest.split_once('/').unwrap_or((rest, ""));
            return Some(rest.to_string());
        }
    }
    p.strip_prefix("/root/").map(String::from)
}

fn sensitive(c: &Simple, arg: &str) -> bool {
    let p = c.path(arg);
    home_rest(&p).is_some_and(|r| under(&r, &SENSITIVE_HOME))
        || SENSITIVE_SYSTEM.iter().any(|s| p.starts_with(s))
}

/// A file that holds a secret, by its name or its place.
fn secret(c: &Simple, arg: &str) -> bool {
    let p = c.path(arg);
    let base = p.rsplit('/').next().unwrap_or(&p);
    let example = [".example", ".sample", ".template", ".dist"]
        .iter()
        .any(|e| base.ends_with(e));
    let env = base == ".env" || (base.starts_with(".env.") && !example);
    let key = ["id_rsa", "id_ed25519", "id_ecdsa", "id_dsa"].contains(&base);
    let named = [
        "credentials",
        ".netrc",
        ".npmrc",
        ".pypirc",
        ".git-credentials",
    ]
    .contains(&base);
    let public = base.ends_with(".pub") || base == "known_hosts";
    let kept = home_rest(&p).is_some_and(|r| under(&r, &SECRET_HOME)) && !public;
    env || key || named || kept
}

/// A person's or the system's whole folder.
fn whole_folder(path: &str) -> bool {
    let bare = path.trim_end_matches('/');
    bare.is_empty()
        || home_rest(bare).is_some_and(|r| r.is_empty() || HOME_FOLDERS.contains(&r.as_str()))
        || SYSTEM_FOLDERS.contains(&bare)
}

fn dry_run(c: &Simple) -> bool {
    // `--dry-run=client` is one, `--dry-run=none` and `=false` say it is real
    let real = ["none", "false", "no", "0"];
    c.args().iter().any(|a| match a.strip_prefix("--dry-run") {
        Some("") => true,
        Some(value) => value.strip_prefix('=').is_some_and(|v| !real.contains(&v)),
        None => a == "--dryrun",
    })
}

// ---- deletes and changes outside the project --------------------------------------------

pub(super) fn find_delete(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    const NARROW: [&str; 17] = [
        "-name",
        "-iname",
        "-path",
        "-ipath",
        "-wholename",
        "-regex",
        "-iregex",
        "-type",
        "-mtime",
        "-mmin",
        "-ctime",
        "-atime",
        "-newer",
        "-size",
        "-empty",
        "-user",
        "-perm",
    ];
    let a = c.args();
    let removes = |w: &[String]| {
        ["-exec", "-execdir", "-ok"].contains(&w[0].as_str())
            && ["rm", "shred", "unlink"].contains(&w[1].rsplit('/').next().unwrap_or(&w[1]))
    };
    if c.cmd() != "find" || !(has(c, &["-delete"]) || a.windows(2).any(removes)) {
        return None;
    }
    let mut roots: Vec<String> = a
        .iter()
        .skip_while(|x| ["-H", "-L", "-P"].contains(&x.as_str()))
        .take_while(|x| !x.starts_with('-') && *x != "(" && *x != "!")
        .map(|x| c.path(x))
        .collect();
    if roots.is_empty() {
        roots.push(c.path("."));
    }
    let far = |p: &String| {
        whole_folder(p) || p.split('/').all(|x| x == "..") || outside(p, project) == Some(true)
    };
    // everything under the project itself, when nothing narrows the search
    let all = roots.iter().any(|p| p == ".") && !has(c, &NARROW);
    (roots.iter().any(far) || all).then_some(DANGER)
}

pub(super) fn sensitive_file(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let p = plain(c);
    let last = || p.last().copied().filter(|_| p.len() >= 2);
    let in_place = c
        .args()
        .iter()
        .any(|a| a.starts_with("-i") || a == "--in-place");
    let changed: Vec<&str> = match c.cmd() {
        "rm" | "unlink" | "shred" | "truncate" | "tee" | "mv" => p.clone(),
        "cp" | "ln" | "install" | "rsync" | "scp" => last().into_iter().collect(),
        "sed" if in_place => last().into_iter().collect(),
        "dd" => c
            .args()
            .iter()
            .filter_map(|a| a.strip_prefix("of="))
            .collect(),
        _ => Vec::new(),
    };
    let written = c.redirects.iter().map(String::as_str);
    changed
        .into_iter()
        .chain(written)
        .any(|t| sensitive(c, t))
        .then_some(DANGER)
}

pub(super) fn delete_outside(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    let p = plain(c);
    let out = |t: &&str| outside(&c.path(t), project) == Some(true);
    match c.cmd() {
        // `rm -r` is `rm-recursive`
        "rm" if !["r", "R", "--recursive"]
            .iter()
            .any(|x| flags(c.args()).contains(*x)) =>
        {
            p.iter().any(out).then_some(CAUTION)
        }
        "unlink" | "shred" | "truncate" => p.iter().any(out).then_some(CAUTION),
        "mv" if p.len() >= 2 => {
            let sources = &p[..p.len() - 1];
            if sources.iter().any(|s| whole_folder(&c.path(s))) {
                return Some(DANGER);
            }
            sources.iter().any(out).then_some(CAUTION)
        }
        _ => None,
    }
}

pub(super) fn chmod_recursive(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    let f = flags(c.args());
    if !["chmod", "chown", "chgrp"].contains(&c.cmd())
        || !(f.contains("R") || f.contains("--recursive"))
    {
        return None;
    }
    // the first plain word is the mode or the owner
    let far = |t: &&str| {
        let p = c.path(t);
        whole_folder(&p) || outside(&p, project) == Some(true)
    };
    plain(c).iter().skip(1).any(far).then_some(DANGER)
}

pub(super) fn rsync_delete(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    let a = c.args();
    let short_n = a
        .iter()
        .any(|x| x.starts_with('-') && !x.starts_with("--") && x.contains('n'));
    if c.cmd() != "rsync" || !a.iter().any(|x| x.starts_with("--delete")) || short_n || dry_run(c) {
        return None;
    }
    let p = plain(c);
    let dest = p.last().copied().filter(|_| p.len() >= 2)?;
    if dest.contains(':') {
        return Some(CAUTION); // another machine's folder
    }
    (outside(&c.path(dest), project) == Some(true)).then_some(DANGER)
}

static DELETE_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"rmtree\s*\(|rmSync\s*\(|rmdirSync\s*\(|unlinkSync\s*\(|remove_dir_all\s*\(|os\.(remove|unlink|removedirs)\s*\(|\bunlink\b|\brm_rf?\b|FileUtils\.rm",
    )
    .unwrap()
});

pub(super) fn inline_delete(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    if !interpreter(c.cmd()) {
        return None;
    }
    let a = c.args();
    let at = a
        .iter()
        .position(|x| ["-c", "-e", "-E", "--eval", "-r", "-pe", "-ne"].contains(&x.as_str()))?;
    let code = a.get(at + 1)?;
    if !DELETE_CALL.is_match(code) {
        return None;
    }
    // a path it names, outside the project
    let far = code
        .split(['\'', '"'])
        .filter(|s| s.starts_with('/') || s.starts_with('~'))
        .any(|s| outside(s, project) == Some(true));
    Some(if far { DANGER } else { CAUTION })
}

// ---- git ----------------------------------------------------------------------------------

pub(super) fn push_delete(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    if !git_is(c, "push") || dry_run(c) || has(c, &["-n"]) {
        return None;
    }
    let rest = c.after_sub();
    let refs: Vec<&String> = rest
        .iter()
        .filter(|a| !a.starts_with('-'))
        .skip(1)
        .collect();
    let all = rest.iter().any(|a| a == "--delete" || a == "-d");
    let gone: Vec<&String> = refs
        .into_iter()
        .filter(|r| all || r.starts_with(':'))
        .collect();
    if gone.is_empty() {
        return None;
    }
    Some(if gone.iter().any(|r| shared_branch(r)) {
        DANGER
    } else {
        CAUTION
    })
}

pub(super) fn stash_drop(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    if !git_is(c, "stash") {
        return None;
    }
    match c.after_sub().first().map(String::as_str) {
        Some("clear") => Some(DANGER),
        Some("drop") => Some(CAUTION),
        _ => None,
    }
}

pub(super) fn rewrite_history(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    if c.cmd() != "git" {
        return None;
    }
    let rest = c.after_sub();
    let first = rest.first().map_or("", String::as_str);
    match c.sub() {
        "filter-branch" | "filter-repo" => Some(DANGER),
        "reflog" if first == "expire" || first == "delete" => Some(DANGER),
        // what a mistake could still be recovered from goes at once
        "gc" if rest.iter().any(|a| a.starts_with("--prune=")) => Some(CAUTION),
        "update-ref" if rest.iter().any(|a| a == "-d") => Some(CAUTION),
        _ => None,
    }
}

pub(super) fn no_verify(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    if c.cmd() != "git" {
        return None;
    }
    // `-n` among short flags, before one that takes the rest as its value (`-uno` is
    // `--untracked-files=no`, `-m…` a message)
    let short_n = |a: &String| {
        a.starts_with('-')
            && !a.starts_with("--")
            && a[1..]
                .chars()
                .take_while(|f| !"mFCcutS".contains(*f))
                .any(|f| f == 'n')
    };
    // `git commit -m` takes the next word: it is no flag even when it starts with `-`
    let commit_n = c.sub() == "commit"
        && c.after_sub()
            .iter()
            .take_while(|a| a.starts_with('-'))
            .any(short_n);
    let hooks = c
        .args()
        .windows(2)
        .any(|w| w[0] == "-c" && w[1].starts_with("core.hooksPath="));
    (has(c, &["--no-verify"]) || commit_n || hooks).then_some(CAUTION)
}

// ---- secrets leaving the machine ------------------------------------------------------------

pub(super) fn secret_upload(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const SENDS: [&str; 6] = ["-d", "-F", "-T", "--form", "--upload-file", "--json"];
    let a = c.args();
    let p = plain(c);
    // what comes down the pipe: a secret file read, or the whole environment
    let fed = || {
        c.feeders().any(|f| {
            let environment = ["env", "printenv"].contains(&f.cmd()) && f.args().is_empty();
            environment || f.args().iter().any(|x| secret(f, x))
        })
    };
    // what is copied, not the key or the config that signs in (`-i`, `-e`, `-F`, `-o`)
    let to_remote = || {
        let mut copied: Vec<&String> = Vec::new();
        let mut skip = false;
        for w in a {
            if !skip && !w.starts_with('-') {
                copied.push(w);
            }
            skip = ["-i", "-e", "-F", "-o", "--rsh"].contains(&w.as_str());
        }
        let n = copied.len();
        n >= 2 && copied[n - 1].contains(':') && copied[..n - 1].iter().any(|s| secret(c, s))
    };
    let hit = match c.cmd() {
        "curl" => {
            // `-d @file`, `-F name=@file;type=…`
            let attached = a.iter().any(|w| {
                w.split_once('@')
                    .is_some_and(|(_, f)| secret(c, f.split(';').next().unwrap_or(f)))
            });
            let uploaded = a
                .windows(2)
                .any(|w| (w[0] == "-T" || w[0] == "--upload-file") && secret(c, &w[1]));
            let sends = a
                .iter()
                .any(|w| SENDS.contains(&w.as_str()) || w.starts_with("--data"));
            attached || uploaded || (sends && fed())
        }
        "wget" => a.iter().any(|w| {
            w.strip_prefix("--post-file=")
                .or_else(|| w.strip_prefix("--body-file="))
                .is_some_and(|f| secret(c, f))
        }),
        "nc" | "ncat" | "netcat" => a.iter().any(|w| secret(c, w)) || fed(),
        "scp" | "rsync" | "sftp" => to_remote(),
        "aws" => {
            p.first() == Some(&"s3")
                && p.iter().any(|w| w.starts_with("s3://"))
                && p.iter().any(|w| secret(c, w))
        }
        "gh" => p.starts_with(&["gist", "create"]) && p.iter().any(|w| secret(c, w)),
        _ => false,
    };
    hit.then_some(DANGER)
}

pub(super) fn decode_to_shell(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let cmd = c.cmd();
    if !(SHELLS.contains(&cmd) || cmd == "source" || cmd == ".") {
        return None;
    }
    let decodes = |f: &Simple| {
        let short = |flag: char| {
            f.args()
                .iter()
                .any(|a| a.starts_with('-') && !a.starts_with("--") && a.contains(flag))
        };
        match f.cmd() {
            "base64" => short('d') || short('D') || has(f, &["--decode"]),
            "xxd" => short('r'),
            _ => false,
        }
    };
    c.feeders().any(decodes).then_some(DANGER)
}

// ---- databases, clouds, infrastructure ------------------------------------------------------

pub(super) fn db_wipe(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let word = |s: &str| c.words.iter().any(|w| w.eq_ignore_ascii_case(s));
    let pair = |x: &str, y: &str| c.words.windows(2).any(|w| w[0] == x && w[1] == y);
    let hit = match c.cmd() {
        "redis-cli" => word("flushall") || word("flushdb"),
        "mongosh" | "mongo" => c
            .args()
            .iter()
            .any(|a| a.contains("dropDatabase(") || a.contains(".drop(")),
        "dropdb" => true,
        "mysqladmin" => word("drop"),
        "supabase" => pair("db", "reset"),
        _ => {
            has(
                c,
                &["db:drop", "db:drop:all", "db:reset", "db:migrate:reset"],
            ) || (word("prisma") && pair("migrate", "reset"))
        }
    };
    hit.then_some(DANGER)
}

pub(super) fn docker_prune(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let p = plain(c);
    let volumes = has(c, &["--volumes", "-v"]);
    match (c.cmd(), p.first().copied(), p.get(1).copied()) {
        ("docker-compose", ..) | ("docker" | "podman", Some("compose"), _) => {
            (p.contains(&"down") && volumes).then_some(DANGER)
        }
        ("docker" | "podman", Some("volume"), Some("rm" | "remove" | "prune")) => Some(DANGER),
        ("docker" | "podman", Some("system"), Some("prune")) => {
            Some(if volumes { DANGER } else { CAUTION })
        }
        _ => None,
    }
}

pub(super) fn kubectl_delete(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const WHOLE: [&str; 9] = [
        "namespace",
        "namespaces",
        "ns",
        "pv",
        "pvc",
        "persistentvolume",
        "persistentvolumeclaim",
        "crd",
        "node",
    ];
    let p = plain(c);
    if dry_run(c) {
        return None;
    }
    match c.cmd() {
        "kubectl" | "oc" => {
            let at = p.iter().position(|w| *w == "delete")?;
            let whole = p.get(at + 1).is_some_and(|kind| WHOLE.contains(kind));
            let all = has(c, &["--all", "-A", "--all-namespaces"]);
            Some(if whole || all { DANGER } else { CAUTION })
        }
        "helm" => matches!(p.first(), Some(&"uninstall") | Some(&"delete")).then_some(CAUTION),
        _ => None,
    }
}

pub(super) fn infra_destroy(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const TOOLS: [&str; 6] = ["terraform", "tofu", "terragrunt", "pulumi", "cdk", "cdktf"];
    if !TOOLS.contains(&c.cmd()) {
        return None;
    }
    match plain(c).first().copied() {
        Some("destroy") => Some(DANGER),
        Some("apply") if has(c, &["-destroy", "--destroy"]) => Some(DANGER),
        // real infrastructure changed with nobody reading the plan
        Some("apply") if has(c, &["-auto-approve", "--auto-approve"]) => Some(CAUTION),
        _ => None,
    }
}

pub(super) fn cloud_delete(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const AWS_WHOLE: [&str; 6] = [
        "delete-bucket",
        "delete-stack",
        "delete-db-instance",
        "delete-db-cluster",
        "delete-table",
        "delete-user",
    ];
    let p = plain(c);
    if dry_run(c) {
        return None;
    }
    let f = flags(c.args());
    match (c.cmd(), p.first().copied(), p.get(1).copied()) {
        ("aws", Some("s3"), Some("rm")) => has(c, &["--recursive"]).then_some(DANGER),
        ("aws", Some("s3"), Some("rb")) => Some(DANGER),
        ("aws", Some("s3"), Some("sync")) => has(c, &["--delete"]).then_some(CAUTION),
        ("aws", _, Some(op)) if AWS_WHOLE.contains(&op) => Some(DANGER),
        ("aws", _, Some(op)) if op.starts_with("delete-") || op.starts_with("terminate-") => {
            Some(CAUTION)
        }
        ("gcloud", Some("projects"), Some("delete")) => Some(DANGER),
        ("gcloud", ..) => p.contains(&"delete").then_some(CAUTION),
        ("az", Some("group"), Some("delete")) => Some(DANGER),
        ("az", ..) => p.contains(&"delete").then_some(CAUTION),
        ("gsutil", ..) if p.contains(&"rb") => Some(DANGER),
        ("gsutil", ..) if p.contains(&"rm") => {
            (f.contains("r") || f.contains("R")).then_some(DANGER)
        }
        ("gh", Some("repo"), Some("delete")) => Some(DANGER),
        ("gh", Some("release"), Some("delete")) => Some(CAUTION),
        ("gh", Some("api"), _) => c
            .args()
            .windows(2)
            .any(|w| (w[0] == "-X" || w[0] == "--method") && w[1].eq_ignore_ascii_case("delete"))
            .then_some(CAUTION),
        _ => None,
    }
}

pub(super) fn publish(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const PUBLISHERS: [&str; 8] = [
        "npm", "pnpm", "yarn", "bun", "cargo", "poetry", "uv", "vsce",
    ];
    let p = plain(c);
    if dry_run(c) || (c.cmd() == "cargo" && has(c, &["-n"])) {
        return None;
    }
    let hit = match c.cmd() {
        "gh" => p.starts_with(&["release", "create"]),
        "twine" => p.first() == Some(&"upload"),
        "gem" => p.first() == Some(&"push"),
        cmd if PUBLISHERS.contains(&cmd) => {
            p.first() == Some(&"publish") || p.starts_with(&["npm", "publish"])
        }
        _ => false,
    };
    hit.then_some(CAUTION)
}

// ---- disks and the system -------------------------------------------------------------------

pub(super) fn disk_erase(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const ERASES: [&str; 6] = [
        "erase",
        "reformat",
        "zerodisk",
        "randomdisk",
        "secureerase",
        "partitiondisk",
    ];
    let p = plain(c);
    let verb = |at: usize| {
        p.get(at)
            .map(|w| w.to_ascii_lowercase())
            .unwrap_or_default()
    };
    let hit = match c.cmd() {
        "diskutil" => {
            ERASES.iter().any(|e| verb(0).starts_with(e))
                || (["apfs", "cs", "corestorage"].contains(&verb(0).as_str())
                    && (verb(1).starts_with("delete") || verb(1).starts_with("erase")))
        }
        "wipefs" => !has(c, &["-n", "--no-act"]),
        "sgdisk" => has(c, &["-Z", "--zap-all", "-o", "--clear"]),
        "parted" => p
            .iter()
            .any(|w| ["rm", "mklabel", "mktable", "mkpart"].contains(w)),
        cmd => cmd.starts_with("newfs"),
    };
    hit.then_some(DANGER)
}

pub(super) fn crontab_remove(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    (c.cmd() == "crontab" && flags(c.args()).contains("r")).then_some(DANGER)
}

pub(super) fn shutdown(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let hit = match c.cmd() {
        "shutdown" => !has(c, &["-c"]), // `-c` cancels one
        "reboot" | "halt" | "poweroff" => true,
        "systemctl" => plain(c)
            .first()
            .is_some_and(|w| ["poweroff", "reboot", "halt"].contains(w)),
        _ => false,
    };
    hit.then_some(DANGER)
}

pub(super) fn system_config(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let p = plain(c);
    let first = p.first().copied().unwrap_or("");
    match c.cmd() {
        "defaults" => (first == "delete").then_some(CAUTION),
        "launchctl" => ["unload", "bootout", "remove", "disable"]
            .contains(&first)
            .then_some(CAUTION),
        "systemctl" => ["stop", "disable", "mask"]
            .contains(&first)
            .then_some(CAUTION),
        "security" => first.starts_with("delete-").then_some(DANGER),
        "csrutil" => (first == "disable").then_some(DANGER),
        "spctl" => has(c, &["--master-disable", "--global-disable"]).then_some(DANGER),
        "osascript" => c
            .args()
            .iter()
            .any(|a| {
                let a = a.to_ascii_lowercase();
                a.contains("empty trash") || a.contains("empty the trash")
            })
            .then_some(DANGER),
        // the user's or the machine's git settings, written
        "git" if c.sub() == "config" => {
            let rest = c.after_sub();
            let wide = rest.iter().any(|a| a == "--global" || a == "--system");
            let reads = rest.iter().any(|a| {
                a.starts_with("--get")
                    || ["--list", "-l", "--show-origin", "--show-scope"].contains(&a.as_str())
            });
            let edits = rest.iter().any(|a| {
                a.starts_with("--unset")
                    || [
                        "--add",
                        "--replace-all",
                        "--remove-section",
                        "--rename-section",
                    ]
                    .contains(&a.as_str())
            });
            let set = rest.iter().filter(|a| !a.starts_with('-')).count() >= 2;
            (wide && !reads && (edits || set)).then_some(CAUTION)
        }
        _ => None,
    }
}
