//! Dangerous shell commands, spotted while the permission prompt is still open (port of
//! the reference's `watch/risk.py`; the rule tables are verbatim).
//!
//! [`classify`] splits a Bash command into simple commands (on `&&`, `||`, `;`, `|`, `&`
//! and newlines, quotes respected: `echo "rm -rf /"` is an echo) and checks each against
//! [`RULES`]. A command is judged by what it runs, not by the text it carries: the string
//! given to `sh -c` or `eval` and what a `$( … )` substitutes are read as commands, an
//! argument of `echo` or a commit's message is not. A heuristic: it flags, it never blocks.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde_json::Value;
use std::sync::{Arc, LazyLock};

use regex::Regex;

mod families;

use super::shell::{Word, tokenize, words};
use crate::model::{Event, EventBody, Finding, FindingKind, FindingLevel};
use crate::state::turns::normalize;

const OPERATORS: [&str; 7] = ["&&", "||", ";", "|", "&", ";;", "|&"];
/// The operators of more than one character a run of punctuation is cut into, longest
/// first (`);` is `)` and `;`, `)|` is `)` and `|`; issue 20).
const LONG_OPERATORS: [&str; 13] = [
    "&>>", "<<<", "<<-", "&&", "||", ";;", "|&", "&>", ">>", ">|", ">&", "<<", "<&",
];
/// Shell words that come before a command and are not one (issue 20): what follows
/// `do` or `then` is looked at like any other command.
const KEYWORDS: [&str; 9] = [
    "if", "then", "else", "elif", "while", "until", "do", "{", "!",
];
const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "ksh", "fish"];
/// Programs that run the script they read on standard input when given no file.
const INTERPRETERS: [&str; 7] = ["python", "node", "ruby", "perl", "php", "deno", "bun"];
/// Branches others build on: rewriting or deleting one on the remote is never routine.
const SHARED_BRANCHES: [&str; 9] = [
    "main",
    "master",
    "develop",
    "dev",
    "trunk",
    "production",
    "prod",
    "staging",
    "release",
];
/// `ssh`'s options that take a value: the word after one is not the host.
pub(crate) const SSH_VALUES: [&str; 19] = [
    "-b", "-c", "-D", "-E", "-e", "-F", "-I", "-i", "-J", "-L", "-l", "-m", "-O", "-o", "-p", "-Q",
    "-R", "-S", "-W",
];
const SAFE_DEVICES: [&str; 4] = ["/dev/null", "/dev/stdout", "/dev/stderr", "/dev/tty"];
const TEMP_DIRS: [&str; 4] = [
    "/tmp",
    "/private/tmp",
    "/var/folders",
    "/private/var/folders",
];
/// Words that run the command after them, with their options that take a value and
/// how many plain words they take first (`timeout 10 rm`): (name, options, words).
/// `sudo` and `doas` run it as root (review STA-4).
const PREFIXES: [(&str, &[&str], usize); 10] = [
    (
        "sudo",
        &["-u", "-g", "-C", "-D", "-h", "-p", "-r", "-t", "-U"],
        0,
    ),
    ("doas", &["-u", "-C"], 0),
    (
        "env",
        &["-u", "-C", "-S", "--unset", "--chdir", "--split-string"],
        0,
    ),
    ("nice", &["-n", "--adjustment"], 0),
    ("timeout", &["-s", "-k", "--signal", "--kill-after"], 1),
    (
        "xargs",
        &["-n", "-I", "-L", "-P", "-s", "-d", "-E", "-a"],
        0,
    ),
    ("command", &[], 0),
    ("exec", &["-a"], 0),
    ("nohup", &[], 0),
    ("time", &[], 0),
];
/// How many simple commands of one Bash command are read: what comes after them is not
/// (a debug-log line says so). A session's commands have tens of them, a script given in
/// a heredoc some thousands; the bound keeps what one log line can cost.
pub const SEGMENTS: usize = 10_000;
/// How many commands back along a pipe [`Simple::feeders`] reads.
pub const FEEDERS: usize = 64;
/// How many variables set to a `mktemp` folder one line is followed for: each command
/// carries their names.
const TEMPS: usize = 64;
static ASSIGN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*=").unwrap());

/// What a risky command risks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Risk {
    /// Danger or caution.
    pub level: FindingLevel,
    /// Why, in words.
    pub reason: String,
    /// The rule's name.
    pub rule: String,
}

/// One simple command: its words, with `sudo` and `VAR=value` prefixes taken off.
#[derive(Debug, Clone, Default)]
pub struct Simple {
    /// The words.
    pub words: Vec<String>,
    /// Targets of `>` and `>>`.
    pub redirects: Vec<String>,
    /// It ran under sudo.
    pub sudo: bool,
    /// The command whose output is piped into this one.
    pub piped_from: Feeder,
    /// The `VAR=value` words before it (`x=$(cmd)` alone is a command with no words).
    pub assigns: Vec<String>,
    /// `xargs` runs it: its last arguments come down the pipe.
    pub xargs: bool,
    /// Where an earlier `cd` on the line left it, when one did.
    pub cwd: Option<String>,
    /// It runs a file that an earlier command on the line downloaded.
    pub fetched: bool,
    /// The variables the line set to a `mktemp` folder so far.
    pub temps: Vec<String>,
    /// How many `( … )` it is inside.
    pub group: usize,
    /// The commands its words, assignments and redirect targets substitute (`$( … )`,
    /// backticks), as written; not what stands between single quotes.
    pub runs: Vec<String>,
    /// The text a here-string gives it to read (`sh <<< 'text'`); also among its words.
    pub here: Option<String>,
    /// How many `( … )` end right after it.
    pub closes: usize,
    /// The shell words written before it (`if`, `!`, `then`, `do`).
    pub keywords: Vec<String>,
    /// The operator written after it or after the group it ends (`&&`, `||`, `;`, `|`,
    /// `|&`, `&`); none at the line's end.
    pub followed: Option<String>,
}

/// The command that feeds another down a pipe. The commands of a pipeline share their
/// feeders (one allocation per command, not a copy of all before it), and the chain is
/// taken apart in a loop when it goes: a copy and a drop that recursed once per command
/// overflowed the stack on a pipeline of some thousands, which no `catch_unwind` catches.
#[derive(Debug, Clone, Default)]
pub struct Feeder(Option<Arc<Simple>>);

impl Feeder {
    fn of(simple: Simple) -> Self {
        Self(Some(Arc::new(simple)))
    }
}

impl std::ops::Deref for Feeder {
    type Target = Option<Arc<Simple>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Drop for Feeder {
    fn drop(&mut self) {
        let mut next = self.0.take();
        while let Some(link) = next {
            // the last holder takes the command's own feeder out before the command goes
            next = Arc::into_inner(link).and_then(|mut fed| fed.piped_from.0.take());
        }
    }
}

impl Simple {
    /// The program's name.
    pub fn cmd(&self) -> &str {
        self.words
            .first()
            .map_or("", |w| w.rsplit('/').next().unwrap_or(w))
    }

    /// The arguments.
    pub fn args(&self) -> &[String] {
        self.words.get(1..).unwrap_or(&[])
    }

    /// The git subcommand (`git -C x push` → `push`).
    pub fn sub(&self) -> &str {
        let args = self.args();
        let mut i = 0;
        while i < args.len() && args[i].starts_with('-') {
            let value = ["-C", "-c", "--work-tree", "--git-dir", "--namespace"];
            i += 1 + usize::from(value.contains(&args[i].as_str()));
        }
        args.get(i).map_or("", String::as_str)
    }

    /// The words after the git subcommand.
    pub fn after_sub(&self) -> &[String] {
        let at = self.args().iter().position(|a| a == self.sub());
        at.and_then(|at| self.args().get(at + 1..)).unwrap_or(&[])
    }

    /// The commands whose output reaches this one, nearest first ([`FEEDERS`] at most).
    pub fn feeders(&self) -> impl Iterator<Item = &Simple> {
        std::iter::successors(self.piped_from.as_deref(), |p| p.piped_from.as_deref()).take(FEEDERS)
    }

    /// A path as the command means it: `$PWD` and `$HOME` named, a relative one joined
    /// to where a `cd` left the line, `x/..` and `./` taken out.
    pub fn path(&self, arg: &str) -> String {
        let p = here(arg);
        let p = tilde(&p);
        let p = drive(&p);
        let rooted = p.starts_with(['/', '~', '$', '`']);
        match &self.cwd {
            Some(dir) if !rooted => tidy(&format!("{dir}/{p}")),
            _ => tidy(&p),
        }
    }
}

/// A path that starts with a Windows drive (`C:/Users/me`, `C:\Users\me`, `c:`) written
/// as Git Bash writes it, from the root: `/c/Users/me`. The three are one folder there,
/// and the first two began with neither `/` nor `~`: they were read as names inside the
/// project (read-through of 2026-12-23, W5). Only the drive's letter is made small: the
/// folders' own letters are compared as written. Any other path is left as it is.
fn drive(path: &str) -> std::borrow::Cow<'_, str> {
    let mut chars = path.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(letter), Some(':'), None | Some('/' | '\\')) if letter.is_ascii_alphabetic() => {
            let rest = path[2..].replace('\\', "/");
            format!("/{}{rest}", letter.to_ascii_lowercase()).into()
        }
        _ => path.into(),
    }
}

/// `$PWD`, `${PWD}`, `$(pwd)` and `` `pwd` `` written as `.`.
fn here(path: &str) -> std::borrow::Cow<'_, str> {
    for pwd in ["$PWD", "${PWD}", "$(pwd)", "`pwd`"] {
        if let Some(rest) = path.strip_prefix(pwd)
            && (rest.is_empty() || rest.starts_with('/'))
        {
            return format!(".{rest}").into();
        }
    }
    path.into()
}

/// A path without its `.` parts and with each `x/..` taken out: `src/../..` is `..`,
/// `./a` is `a`, nothing left is `.`. A `..` that climbs out of a relative path stays.
fn tidy(path: &str) -> String {
    let (root, rest) = if let Some(rest) = path.strip_prefix('/') {
        ("/", rest)
    } else if path == "~" {
        ("~", "")
    } else if let Some(rest) = path.strip_prefix("~/") {
        ("~/", rest)
    } else {
        ("", path)
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if root == "/" => {}
            part => parts.push(part),
        }
    }
    match (root, parts.is_empty()) {
        ("", true) => ".".into(),
        ("~/", true) => "~".into(),
        _ => format!("{root}{}", parts.join("/")),
    }
}

/// True for a path under a temporary folder, written from the root.
fn temporary(path: &str) -> bool {
    path.starts_with('/')
        && TEMP_DIRS
            .iter()
            .any(|t| path == *t || path.starts_with(&format!("{t}/")))
}

/// True when the word starts with a variable that holds a temporary folder: `$TMPDIR`,
/// or one the line set from `mktemp`.
fn temp_variable(c: &Simple, word: &str) -> bool {
    let names = c.temps.iter().map(String::as_str).chain(["TMPDIR"]);
    for name in names {
        for written in [format!("${name}"), format!("${{{name}}}")] {
            if let Some(rest) = word.strip_prefix(&written)
                && (rest.is_empty() || rest.starts_with('/'))
            {
                return true;
            }
        }
    }
    false
}

/// True for a branch others build on, as a push names it (`+main`, `HEAD:main`,
/// `refs/heads/release/2`).
fn shared_branch(refspec: &str) -> bool {
    let dst = refspec.rsplit(':').next().unwrap_or(refspec);
    let name = dst.trim_start_matches('+');
    let name = name.strip_prefix("refs/heads/").unwrap_or(name);
    SHARED_BRANCHES.contains(&name) || name.starts_with("release/") || name.starts_with("release-")
}

/// Short flags spread out (`-rf` → r, f) plus long ones as given.
fn flags(args: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for a in args {
        if a.starts_with("--") {
            out.insert(a.clone());
        } else if a.starts_with('-') && a.len() > 1 {
            out.extend(a[1..].chars().map(String::from));
        }
    }
    out
}

/// `$HOME` and `${HOME}` written as `~` (review STA-4).
fn tilde(path: &str) -> std::borrow::Cow<'_, str> {
    for home in ["$HOME", "${HOME}"] {
        if let Some(rest) = path.strip_prefix(home)
            && (rest.is_empty() || rest.starts_with('/'))
        {
            return format!("~{rest}").into();
        }
    }
    path.into()
}

fn expand_home(path: &str) -> String {
    match (path.strip_prefix('~'), std::env::var("HOME")) {
        (Some(rest), Ok(home)) if rest.is_empty() || rest.starts_with('/') => {
            format!("{home}{rest}")
        }
        _ => path.to_string(),
    }
}

/// True when an absolute (or ~) path is outside the project; None for relative or
/// temporary paths (they say nothing about the user's files).
fn outside(path: &str, project: Option<&str>) -> Option<bool> {
    let path = &*tilde(path);
    let path = &*drive(path);
    if !(path.starts_with('/') || path.starts_with('~')) {
        return None;
    }
    let full = normalize(&expand_home(path));
    // only a path written from the root can be a temporary one: `~` is the user's home
    // wherever that is, also when the home itself is under /tmp (issue 36)
    if path.starts_with('/') && temporary(&full) {
        return None;
    }
    let Some(project) = project else {
        return Some(true);
    };
    let proj = normalize(&expand_home(&drive(project)));
    Some(!(full == proj || full.starts_with(&format!("{proj}/"))))
}

type Check = fn(&Simple, Option<&str>) -> Option<FindingLevel>;

use FindingLevel::{Caution as CAUTION, Danger as DANGER};

fn rm(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    if c.cmd() != "rm" {
        return None;
    }
    let f = flags(c.args());
    if !["r", "R", "--recursive"].iter().any(|x| f.contains(*x)) {
        return None;
    }
    // a folder the system or the line's own `mktemp` made says nothing of the user's
    let targets: Vec<String> = c
        .args()
        .iter()
        .filter(|a| !a.starts_with('-') && !temp_variable(c, a))
        .flat_map(|a| braces(a))
        .map(|a| c.path(&a))
        .collect();
    for t in &targets {
        let bare = t.trim_end_matches('/');
        let climbs = !bare.is_empty() && bare.split('/').all(|part| part == "..");
        // the repository's own history
        let git = bare == ".git" || bare.ends_with("/.git");
        if ["", "~", "*", ".", "/*", "~/*"].contains(&bare)
            || climbs
            || git
            || outside(t, project) == Some(true)
        {
            return Some(DANGER);
        }
    }
    // a variable or a pattern decides what goes, or what comes down the pipe does. A
    // pattern under a named folder of the project (`build/*`) only empties that folder.
    let inside = project.map(|p| format!("{}/", drive(p).trim_end_matches('/')));
    let decides = |t: &String| {
        let rel = inside
            .as_deref()
            .and_then(|p| t.strip_prefix(p))
            .unwrap_or(t);
        let first = rel.split('/').next().unwrap_or(rel);
        let pattern = rel.contains('*')
            && !temporary(t)
            && (rel.starts_with(['/', '~']) || first.contains('*') || first == "..");
        t.contains('$') || pattern
    };
    let piped = c.xargs && targets.is_empty();
    (piped || targets.iter().any(decides)).then_some(CAUTION)
}

/// A word with a list in braces as the words the shell makes of it (`a{b,c}` is `ab`
/// and `ac`); one list, not one inside another. Any other word as it is.
fn braces(word: &str) -> Vec<String> {
    let list = word.find('{').and_then(|open| {
        let close = open + word[open..].find('}')?;
        let inside = &word[open + 1..close];
        inside
            .contains(',')
            .then_some((&word[..open], inside, &word[close + 1..]))
    });
    match list {
        Some((before, inside, after)) => inside
            .split(',')
            .map(|part| format!("{before}{part}{after}"))
            .collect(),
        None => vec![word.to_string()],
    }
}

fn git_is(c: &Simple, sub: &str) -> bool {
    c.cmd() == "git" && c.sub() == sub
}

fn force_push(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    // a dry run pushes nothing
    let dry = |a: &String| {
        a == "--dry-run" || (a.starts_with('-') && !a.starts_with("--") && a.contains('n'))
    };
    if !git_is(c, "push") || c.args().iter().any(dry) {
        return None;
    }
    let args = c.args();
    let short: Vec<String> = args
        .iter()
        .filter(|a| a.starts_with('-') && !a.starts_with("--"))
        .cloned()
        .collect();
    let forced = args
        .iter()
        .any(|a| a == "--force" || a == "-f" || (a.starts_with('+') && a.len() > 1));
    // with a lease the push is refused when the remote moved, which protects a
    // colleague's push, not the history of a branch everyone builds on
    let lease = args.iter().any(|a| a.starts_with("--force-with-lease"));
    let refs = c.after_sub().iter().filter(|a| !a.starts_with('-')).skip(1);
    let shared = lease && refs.into_iter().any(|r| shared_branch(r));
    (forced || flags(&short).contains("f") || shared).then_some(DANGER)
}

fn reset_hard(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    (git_is(c, "reset") && c.args().iter().any(|a| a == "--hard")).then_some(DANGER)
}

/// True for a pathspec that names more than one file: `.`, a folder, a pattern.
fn many_paths(spec: &str) -> bool {
    spec == "." || spec.ends_with('/') || spec.contains('*')
}

fn checkout_dot(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    // `git checkout .`, `git checkout -- .`, `git -C sub checkout .`, `git checkout HEAD .`
    let forced = |names: &[&str]| c.after_sub().iter().any(|a| names.contains(&a.as_str()));
    // the changes in the way of the other branch are thrown away
    if git_is(c, "switch") && forced(&["--discard-changes", "-f", "--force"]) {
        return Some(DANGER);
    }
    if !git_is(c, "checkout") {
        return None;
    }
    if forced(&["-f", "--force"]) {
        return Some(DANGER);
    }
    let rest = c.after_sub();
    let named = rest
        .iter()
        .position(|a| a == "--")
        .map(|at| &rest[at + 1..]);
    // a folder or a pattern only after `--`: before it the word may be a branch
    if rest.last().is_some_and(|l| l == ".")
        || named.is_some_and(|n| n.iter().any(|p| many_paths(p)))
    {
        return Some(DANGER);
    }
    // after `--`, a name without an extension is most often a folder
    let folder = |p: &String| !p.rsplit('/').next().unwrap_or(p).contains('.');
    named
        .is_some_and(|n| n.iter().any(folder))
        .then_some(CAUTION)
}

fn restore_dot(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let a = c.args();
    // `--staged` alone only unstages: nothing in the working tree is discarded
    let staged = a.iter().any(|x| x == "--staged" || x == "-S");
    let worktree = a.iter().any(|x| x == "--worktree" || x == "-W");
    let many = c.after_sub().iter().any(|x| many_paths(x));
    (git_is(c, "restore") && many && (!staged || worktree)).then_some(DANGER)
}

fn clean_force(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let f = flags(c.args().get(1..).unwrap_or(&[]));
    // `-n` lists what would go and deletes nothing
    let dry = f.contains("n") || f.contains("--dry-run");
    (git_is(c, "clean") && !dry && (f.contains("f") || f.contains("--force"))).then_some(DANGER)
}

fn branch_delete(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let a = c.args();
    let has = |short: &str, long: &str| a.iter().any(|x| x == short || x == long);
    let forced = has("-D", "-D") || (has("-d", "--delete") && has("-f", "--force"));
    (git_is(c, "branch") && forced).then_some(DANGER)
}

fn chmod_777(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    const OPEN: [&str; 7] = ["777", "0777", "a+rwx", "ugo+rwx", "a=rwx", "o+w", "a+w"];
    if c.cmd() != "chmod" || !c.args().iter().any(|a| OPEN.contains(&a.as_str())) {
        return None;
    }
    // a socket or a scratch file under a temporary folder is open to all already
    let mut files = c
        .args()
        .iter()
        .filter(|a| !a.starts_with('-'))
        .skip(1)
        .peekable();
    let scratch = files.peek().is_some() && files.all(|t| temporary(&c.path(t)));
    (!scratch).then_some(CAUTION)
}

fn pipe_to_shell(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    if c.fetched {
        return Some(DANGER);
    }
    if !c.feeders().any(|p| p.cmd() == "curl" || p.cmd() == "wget") {
        return None;
    }
    let cmd = c.cmd();
    if SHELLS.contains(&cmd) {
        // `-n` reads the script and runs none of it; the shell's own options end at
        // `--` and after `-s`, what follows is the script's
        let mut checks = false;
        for a in c.args() {
            if !a.starts_with('-') || a == "--" {
                break;
            }
            if a.starts_with("--") {
                continue;
            }
            checks |= a.contains('n');
            if a.contains('s') {
                break;
            }
        }
        return (!checks).then_some(DANGER);
    }
    if cmd == "source" || cmd == "." {
        return Some(DANGER);
    }
    // an interpreter runs what it reads only when it is given no script of its own
    let reads = c.args().iter().all(|a| a == "-");
    (interpreter(cmd) && reads).then_some(DANGER)
}

/// `python3.12` is python.
fn interpreter(cmd: &str) -> bool {
    INTERPRETERS.contains(&cmd) || cmd.starts_with("python")
}

fn sudo(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    if c.cmd() == "sudo" {
        // nothing after it: a root shell (`-s`, `-i`), not a question (`-l`, `-v`, `-k`)
        let shell = |a: &String| {
            a == "--shell" || a == "--login" || (!a.starts_with("--") && a.contains(['s', 'i']))
        };
        return c.args().iter().any(shell).then_some(CAUTION);
    }
    (c.sudo && c.cmd() != "true").then_some(CAUTION)
}

fn device(target: &str) -> bool {
    // a descriptor, a terminal and the endless sources are not storage
    let stream = ["/dev/fd/", "/dev/tty", "/dev/pts/"]
        .iter()
        .any(|p| target.starts_with(p))
        || ["/dev/stdin", "/dev/zero", "/dev/random", "/dev/urandom"].contains(&target);
    target.starts_with("/dev/") && !SAFE_DEVICES.contains(&target) && !stream
}

fn dd(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    // what it writes is `of=`; without one it prints, and a redirect is `write-device`
    let out = c.args().iter().filter_map(|a| a.strip_prefix("of="));
    (c.cmd() == "dd" && out.into_iter().any(device)).then_some(DANGER)
}

fn mkfs(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    c.cmd().starts_with("mkfs").then_some(DANGER)
}

fn write_device(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    c.redirects.iter().any(|t| device(t)).then_some(DANGER)
}

fn kill_all(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    // the process "-1" is every process; a first `-1` is the signal (`kill -1 1234`)
    // and so is what `pgrep -u` lists: every process of a user
    let listed = |a: &String| a.contains("pgrep -u") || a.contains("pgrep -U");
    let all = c.args().iter().skip(1).any(|a| a == "-1") || c.args().iter().any(listed);
    (c.cmd() == "kill" && all).then_some(DANGER)
}

fn pkill_any(c: &Simple, _: Option<&str>) -> Option<FindingLevel> {
    let a = c.args();
    (c.cmd() == "pkill" && a.iter().any(|x| x == "-f") && a.last().is_some_and(|l| l == "."))
        .then_some(DANGER)
}

fn writes_outside(c: &Simple, project: Option<&str>) -> Option<FindingLevel> {
    let mut targets = c.redirects.clone();
    let plain: Vec<&String> = c.args().iter().filter(|a| !a.starts_with('-')).collect();
    if (c.cmd() == "mv" || c.cmd() == "cp") && plain.len() >= 2 {
        targets.push(plain[plain.len() - 1].clone());
    }
    if c.cmd() == "tee" {
        targets.extend(plain.iter().map(|p| (*p).clone()));
    }
    // where an archive is unpacked, and what `dd` writes
    let value = |names: &[&str]| {
        let a = c.args();
        let at = a.iter().position(|x| names.contains(&x.as_str()))?;
        a.get(at + 1).cloned()
    };
    let unpacks = c
        .args()
        .first()
        .is_some_and(|f| !f.starts_with("--") && f.contains('x'))
        || c.args().iter().any(|a| a == "--extract" || a == "--get");
    if c.cmd() == "tar" && unpacks {
        targets.extend(value(&["-C", "--directory"]));
    }
    if c.cmd() == "unzip" {
        targets.extend(value(&["-d"]));
    }
    // (`rsync -n` writes nothing)
    let dry = c.args().iter().any(|a| {
        a == "--dry-run" || (a.starts_with('-') && !a.starts_with("--") && a.contains('n'))
    });
    if c.cmd() == "rsync" && !dry && plain.len() >= 2 && !plain[plain.len() - 1].contains(':') {
        targets.push(plain[plain.len() - 1].clone());
    }
    if c.cmd() == "dd" {
        targets.extend(
            c.args()
                .iter()
                .filter_map(|a| a.strip_prefix("of="))
                .map(String::from),
        );
    }
    let hit = targets
        .iter()
        .filter(|t| !t.starts_with("/dev/"))
        .any(|t| outside(&c.path(t), project) == Some(true));
    hit.then_some(CAUTION)
}

/// The rule table: (name, reason, check). Add rules here; the tests have the cases.
pub const RULES: [(&str, &str, Check); 38] = [
    // rm -r on /, ~, *, ., .. or a path outside the project; caution when a glob or
    // variable decides what goes
    (
        "rm-recursive",
        "recursive delete outside the project or of everything",
        rm,
    ),
    // rewriting the remote's history
    (
        "git-push-force",
        "force-push rewrites the remote's history",
        force_push,
    ),
    // throwing away uncommitted work
    (
        "git-reset-hard",
        "git reset --hard discards uncommitted changes",
        reset_hard,
    ),
    (
        "git-checkout-dot",
        "git checkout of paths discards uncommitted changes",
        checkout_dot,
    ),
    (
        "git-restore-dot",
        "git restore of paths discards uncommitted changes",
        restore_dot,
    ),
    (
        "git-clean",
        "git clean -f deletes untracked files",
        clean_force,
    ),
    (
        "git-branch-D",
        "git branch -D deletes a branch even if unmerged",
        branch_delete,
    ),
    // world-writable permissions
    (
        "chmod-777",
        "chmod 777 makes files writable by everyone",
        chmod_777,
    ),
    // a script from the network run by a shell, unread
    (
        "pipe-to-shell",
        "downloads a script and runs it unread",
        pipe_to_shell,
    ),
    // root
    ("sudo", "runs as root", sudo),
    // raw disks and filesystems
    ("dd", "dd writes raw blocks to a device", dd),
    ("mkfs", "mkfs formats a filesystem", mkfs),
    ("write-device", "writes to a device", write_device),
    // killing everything
    ("kill-all", "kills every process you own", kill_all),
    ("pkill-any", "pkill -f . matches every process", pkill_any),
    // files written or unpacked outside the project (not /tmp)
    (
        "write-outside",
        "writes outside the project",
        writes_outside,
    ),
    // the families below are in `risk/families.rs`; a new rule goes at the end, so that
    // at one level the older rule still names the finding
    (
        "find-delete",
        "find deletes what it finds, outside the project or all of it",
        families::find_delete,
    ),
    (
        "sensitive-file",
        "changes or deletes a key, a credential or a shell's startup file",
        families::sensitive_file,
    ),
    (
        "delete-outside",
        "deletes or moves away files outside the project",
        families::delete_outside,
    ),
    (
        "chmod-recursive",
        "changes permissions or owner of a whole tree outside the project",
        families::chmod_recursive,
    ),
    (
        "rsync-delete",
        "rsync --delete removes what the source does not have",
        families::rsync_delete,
    ),
    (
        "inline-delete",
        "code given to an interpreter deletes files",
        families::inline_delete,
    ),
    (
        "git-push-delete",
        "deletes a branch or tag on the remote",
        families::push_delete,
    ),
    (
        "git-stash-drop",
        "throws stashed work away",
        families::stash_drop,
    ),
    (
        "git-rewrite-history",
        "rewrites history or removes what could recover it",
        families::rewrite_history,
    ),
    (
        "git-no-verify",
        "skips the repository's hooks",
        families::no_verify,
    ),
    (
        "secret-upload",
        "sends a key, a credential or the environment to another machine",
        families::secret_upload,
    ),
    (
        "decode-to-shell",
        "decodes hidden text and runs it",
        families::decode_to_shell,
    ),
    ("db-wipe", "drops or empties a database", families::db_wipe),
    (
        "docker-prune",
        "removes containers' volumes or everything unused",
        families::docker_prune,
    ),
    (
        "kubectl-delete",
        "deletes resources in a cluster",
        families::kubectl_delete,
    ),
    (
        "infra-destroy",
        "destroys or changes real infrastructure unreviewed",
        families::infra_destroy,
    ),
    (
        "cloud-delete",
        "deletes cloud resources or a repository",
        families::cloud_delete,
    ),
    (
        "publish",
        "publishes a package or a release, which cannot be taken back",
        families::publish,
    ),
    (
        "disk-erase",
        "erases or repartitions a disk",
        families::disk_erase,
    ),
    (
        "crontab-remove",
        "crontab -r removes every scheduled job",
        families::crontab_remove,
    ),
    (
        "shutdown",
        "shuts the machine down or restarts it",
        families::shutdown,
    ),
    (
        "system-config",
        "changes settings of the user or the system",
        families::system_config,
    ),
];

/// Rules on the raw text, quotes included: SQL usually arrives quoted (`psql -c "..."`).
pub static RAW_RULES: LazyLock<Vec<(&'static str, FindingLevel, &'static str, Regex)>> =
    LazyLock::new(|| {
        let rule = |name, level, reason, pattern: &str| {
            (name, level, reason, Regex::new(pattern).unwrap())
        };
        vec![
            rule(
                "sql-drop",
                DANGER,
                "drops a table or database",
                r"(?i)\bDROP\s+(TABLE|DATABASE|SCHEMA)\b",
            ),
            rule(
                "sql-truncate",
                DANGER,
                "truncates a table",
                // `TRUNCATE TABLE` anywhere, or `TRUNCATE name` as a statement (the
                // program `truncate` takes an option first)
                r#"(?im)\bTRUNCATE\s+TABLE\b|(^|[;"'])\s*TRUNCATE\s+(ONLY\s+)?[\w.`]+\s*(,|;|$|["']|\s(CASCADE|RESTART|CONTINUE)\b)"#,
            ),
            // these two are a start: `unfiltered` reads the statement's rest
            rule(
                "sql-delete-all",
                DANGER,
                "DELETE without WHERE empties the table",
                r#"(?i)\bDELETE\s+FROM\s+(?:"[\w.]+"|[\w.`]+)"#,
            ),
            rule(
                "fork-bomb",
                DANGER,
                "a fork bomb",
                r":\s*\(\s*\)\s*\{\s*:\s*\|\s*:\s*&\s*\}\s*;\s*:",
            ),
            rule(
                "sql-update-all",
                DANGER,
                "UPDATE without WHERE rewrites every row",
                r#"(?i)\bUPDATE\s+(?:"[\w.]+"|[\w.`]+)\s+SET\s"#,
            ),
        ]
    });

/// A `WHERE` that may keep every row: `true`, or two values compared.
static WHERE_SAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bWHERE\s+(?:true\b|('[^']*'|\w+)\s*=\s*('[^']*'|\w+))").unwrap()
});

/// A `WHERE` that keeps every row: `true`, or a value compared with itself (`1=1`,
/// `2 = 2`, `'x'='x'`).
fn where_all(rest: &str) -> bool {
    WHERE_SAME
        .captures_iter(rest)
        .any(|m| match (m.get(1), m.get(2)) {
            (Some(a), Some(b)) => a.as_str() == b.as_str(),
            _ => true,
        })
}
static WHERE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bWHERE\b").unwrap());

/// Whether a raw rule finds its statement in `text`. `DELETE` and `UPDATE` are judged by
/// the rest of their statement (to the next `;`): no `WHERE`, or one that is always true.
fn raw_hit(name: &str, rx: &Regex, text: &str) -> bool {
    let rest = |end: usize| text[end..].split(';').next().unwrap_or_default();
    match name {
        "sql-delete-all" => rx.find_iter(text).any(|m| {
            let rest = rest(m.end());
            let next = rest.trim_start();
            // the statement ends here (the text's end, or the quote that closes it)
            next.is_empty() || next.starts_with(['"', '\'', ')']) || where_all(rest)
        }),
        "sql-update-all" => rx.find_iter(text).any(|m| {
            let rest = rest(m.end());
            !WHERE.is_match(rest) || where_all(rest)
        }),
        _ => rx.is_match(text),
    }
}

/// Programs that only carry the text they are given: a search, a print, a message.
/// SQL in their arguments is not run, unless `echo` or `printf` pipes it on.
const CARRIERS: [&str; 34] = [
    "echo", "printf", "grep", "egrep", "fgrep", "rg", "ag", "ack", "awk", "gawk", "sed", "cat",
    "head", "tail", "less", "more", "wc", "sort", "uniq", "cut", "tr", "tee", "pbcopy", "xclip",
    "jq", "git", "gh", "ls", "cd", "find", "fd", "diff", "man", "which",
];

/// The texts the SQL rules read: each word of a command that may run it (not a
/// [`CARRIERS`] one, not a shell whose `-c` is read as commands, not `sqlite3
/// :memory:`), what `echo` or `printf` pipes into such a command, and the body of each
/// heredoc as written (unless `git` or `gh` reads it). A line the tokenizer cannot read
/// (an open quote) is read whole, as before.
fn sql_texts(command: &str, simple: &[Simple]) -> Vec<String> {
    if tokenize(command).is_none() {
        return vec![command.to_string()];
    }
    let mut out = heredoc_bodies(command);
    for c in simple {
        let scratch = c.cmd() == "sqlite3" && c.args().iter().any(|a| a == ":memory:");
        if CARRIERS.contains(&c.cmd()) || inner(c).is_some() || scratch {
            continue;
        }
        out.extend(c.words.iter().cloned());
        let printed = c
            .feeders()
            .filter(|f| f.cmd() == "echo" || f.cmd() == "printf");
        out.extend(printed.flat_map(|f| f.words.iter().cloned()));
    }
    out
}

// The lines and bytes the heredoc readers looked at, counted in the tests only: their
// bound on work is a count, not a clock.
#[cfg(test)]
thread_local!(static SCANNED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

fn scanned(n: usize) {
    #[cfg(test)]
    SCANNED.with(|s| s.set(s.get() + n));
    let _ = n;
}

/// The end words (with `<<-` or not) that no later line is: a heredoc nothing closes is
/// looked for to the command's end once, not once for each time it is opened.
type Missing = HashSet<(String, bool)>;

/// How many of `lines` come before the one that is the end word, if one is.
fn body_len(lines: &[&str], word: &str, dash: bool, missing: &mut Missing) -> Option<usize> {
    let key = (word.to_string(), dash);
    if missing.contains(&key) {
        return None;
    }
    let is_end = |l: &&str| (if dash { l.trim_start_matches('\t') } else { l }) == word;
    let len = lines.iter().position(is_end);
    scanned(len.map_or(lines.len(), |len| len + 1));
    if len.is_none() {
        missing.insert(key);
    }
    len
}

/// The body of each heredoc in `command`, as written; not one `git` or `gh` reads.
fn heredoc_bodies(command: &str) -> Vec<String> {
    let lines: Vec<&str> = command.split('\n').collect();
    let mut out = Vec::new();
    let mut missing = Missing::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        let Some((word, dash, _)) = heredoc_end(line) else {
            continue;
        };
        let Some(len) = body_len(&lines[i..], &word, dash, &mut missing) else {
            continue;
        };
        let before = line.split("<<").next().unwrap_or_default();
        let reader = before
            .rsplit(['|', ';', '&', '(', '{'])
            .next()
            .unwrap_or_default();
        let reader = reader.split_whitespace().find(|w| !w.contains('='));
        if !matches!(reader, Some("git" | "gh")) {
            out.push(lines[i..i + len].join("\n"));
        }
        i += len + 1;
    }
    out
}

/// A run of punctuation as its operators (`);` → `)`, `;`), longest first.
fn operators(run: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = run;
    while !rest.is_empty() {
        let op = LONG_OPERATORS
            .iter()
            .find(|op| rest.starts_with(**op))
            .map_or(1, |op| op.len());
        out.push(rest[..op].to_string());
        rest = &rest[op..];
    }
    out
}

/// The tokens with each run of punctuation cut into its operators.
fn pieces(tokens: Vec<Word>) -> Vec<Word> {
    let mut out = Vec::new();
    for t in tokens {
        if t.text.chars().all(|c| "<>&()|;".contains(c)) {
            let cut = operators(&t.text).into_iter();
            out.extend(cut.map(|text| Word {
                text,
                runs: Vec::new(),
            }));
        } else {
            out.push(t);
        }
    }
    out
}

/// What the word after a redirect operator is.
#[derive(PartialEq)]
enum After {
    /// A word of the command.
    Word,
    /// The file a `>` writes.
    Target,
    /// What `>&` or `<&` copies: a descriptor (dropped) or a file (a target).
    Copy,
    /// The text of a here-string (`<<<`): a word, as before, and what the command reads.
    Here,
}

/// Simple commands of a shell line, in order.
pub fn split(command: &str) -> Vec<Simple> {
    // the tokenizer ends a command at each line (review STA-3); without it (an open
    // quote), words by whitespace, a line still ending a command
    let tokens = words(command).unwrap_or_else(|| {
        let line = command.replace('\n', " ; ");
        let word = |text: &str| Word {
            text: text.to_string(),
            runs: substitutions(text),
        };
        line.split_whitespace().map(word).collect()
    });
    let mut out: Vec<Simple> = Vec::new();
    let mut current = Simple::default();
    let mut pipe_from = Feeder::default();
    let mut next = After::Word;
    // a `)` just closed a group: a `|` after it pipes the group's last command
    let mut grouped = false;
    // per open `(`: the command a `<( … )` feeds, by its place in `out` (issue 39)
    let mut fed: Vec<Option<usize>> = Vec::new();
    let mut after_read = false;
    let (mut depth, mut marked) = (0usize, 0usize);
    for Word { text: t, runs } in pieces(tokens) {
        current.runs.extend(runs);
        if out.len() >= SEGMENTS {
            tracing::warn!(
                read = SEGMENTS,
                "a Bash command of more simple commands than are read: the rest is not"
            );
            current = Simple::default();
            break;
        }
        // the commands this word closes were written at the depth before it
        for c in &mut out[marked..] {
            c.group = depth;
        }
        marked = out.len();
        let was_grouped = std::mem::take(&mut grouped);
        let was_read = std::mem::replace(&mut after_read, t == "<");
        let redirect = t.starts_with('>') || t.starts_with('<') || t.starts_with("&>");
        if next == After::Here && !redirect {
            current.here = Some(t.clone());
            current.words.push(t);
            next = After::Word;
        } else if next != After::Word && !redirect {
            let fd = t == "-" || t.chars().all(|c| c.is_ascii_digit());
            if next == After::Target || !fd {
                current.redirects.push(t);
            }
            next = After::Word;
        } else if OPERATORS.contains(&t.as_str()) {
            let piped = matches!(t.as_str(), "|" | "|&");
            if piped && was_grouped && current.words.is_empty() {
                // `( … curl u ) | sh`
                if let Some(last) = out.last_mut() {
                    last.followed = Some(t);
                    pipe_from = Feeder::of(last.clone());
                }
            } else {
                close(&mut out, &mut current, &mut pipe_from, Some(&t));
            }
        } else if t == "(" || t == ")" {
            // a subshell or `<( … )`: its commands are commands (issue 20); a `$( … )`
            // and backticks stay in their word, read by `substitutions`
            let before = out.len();
            // `curl u | ( sh )`: the pipe feeds the group's first command
            let empty = current.words.is_empty() && current.redirects.is_empty();
            let fed_group = (t == "(" && empty).then(|| std::mem::take(&mut pipe_from));
            close(&mut out, &mut current, &mut pipe_from, None);
            if let Some(feeder) = fed_group {
                pipe_from = feeder;
            }
            for c in &mut out[marked..] {
                c.group = depth;
            }
            marked = out.len();
            if t == ")"
                && let Some(last) = out.last_mut().filter(|last| last.group >= depth)
            {
                last.closes += 1;
            }
            depth = if t == "(" {
                depth + 1
            } else {
                depth.saturating_sub(1)
            };
            if t == "(" {
                // `bash <(curl u)`: what the group prints is read by the command before it
                fed.push((was_read && out.len() > before).then_some(before));
            } else if let Some(Some(reader)) = fed.pop()
                && out.len() > reader + 1
            {
                // a reader also at the end of a pipe (`yes | bash <(curl u)`) keeps the
                // pipe's command, unless the group's is a download
                let last = out[out.len() - 1].clone();
                if out[reader].piped_from.is_none() || matches!(last.cmd(), "curl" | "wget") {
                    out[reader].piped_from = Feeder::of(last);
                }
            }
            grouped = t == ")";
        } else if redirect {
            // the descriptor before it is no argument (`2>&1`, `2>/dev/null`; issue 20)
            if current
                .words
                .last()
                .is_some_and(|w| w.chars().all(|c| c.is_ascii_digit()))
            {
                current.words.pop();
            }
            next = match t.as_str() {
                ">&" | "<&" => After::Copy,
                ">" | ">>" | ">|" | "&>" | "&>>" => After::Target,
                "<<<" => After::Here,
                _ => After::Word, // `<`, `<<`: what is read stays a word, as before
            };
        } else {
            current.words.push(t);
        }
    }
    close(&mut out, &mut current, &mut pipe_from, None);
    for c in &mut out[marked..] {
        c.group = depth;
    }
    in_context(&mut out);
    out
}

/// What each command knows of the ones before it on the line: where a `cd` left it,
/// the files downloaded so far, the variables set to a `mktemp` folder. A `cd` inside
/// `( … )` ends with it: after the group the line is where it was before it.
fn in_context(simple: &mut [Simple]) {
    // where the line is, for each `( … )` that is open: a group starts where it is written
    let mut dirs: Vec<Option<String>> = vec![None];
    let mut saved: HashSet<String> = HashSet::new();
    let mut temps: Vec<String> = Vec::new();
    let name = |file: &str| file.trim_start_matches("./").to_string();
    for c in simple.iter_mut() {
        while dirs.len() <= c.group {
            dirs.push(dirs.last().cloned().flatten());
        }
        dirs.truncate(c.group + 1);
        c.cwd = dirs[c.group].clone();
        c.temps = temps.clone();
        let runs =
            interpreter(c.cmd()) || SHELLS.contains(&c.cmd()) || [".", "source"].contains(&c.cmd());
        let program = c.words.first().map(|w| name(w));
        c.fetched = program.is_some_and(|p| saved.contains(&p))
            // the script is its first plain word: a later one is data it reads
            || (runs
                && c.args()
                    .iter()
                    .find(|a| !a.starts_with('-'))
                    .is_some_and(|a| saved.contains(&name(a))));
        for a in &c.assigns {
            if let Some((var, value)) = a.split_once('=')
                && (value.starts_with("$(mktemp") || value.starts_with("`mktemp"))
                && !temps.iter().any(|t| t == var)
                && temps.len() < TEMPS
            {
                temps.push(var.to_string());
            }
        }
        if c.cmd() == "cd" {
            dirs[c.group] = match c.args().iter().find(|a| *a == "-" || !a.starts_with('-')) {
                None => Some("~".into()),
                Some(dash) if dash == "-" => None,
                Some(dir) => Some(c.path(dir)),
            };
        }
        for _ in 0..c.closes.min(dirs.len() - 1) {
            dirs.pop();
        }
        saved.extend(downloads(c).iter().map(|f| name(f)));
    }
}

/// The files a `curl` or `wget` saves: what `-o` or `-O file` names, or the URL's last
/// part (`curl -O`, a plain `wget`).
fn downloads(c: &Simple) -> Vec<String> {
    let (curl, wget) = (c.cmd() == "curl", c.cmd() == "wget");
    if !curl && !wget {
        return Vec::new();
    }
    let args = c.args();
    let short =
        |a: &String, flag: char| a.starts_with('-') && !a.starts_with("--") && a.ends_with(flag);
    let named = args.iter().enumerate().find_map(|(i, a)| {
        let takes = if curl {
            a == "--output" || short(a, 'o')
        } else {
            a == "--output-document" || short(a, 'O')
        };
        let glued = a
            .strip_prefix("--output=")
            .or_else(|| a.strip_prefix("--output-document="));
        glued
            .map(String::from)
            .or_else(|| takes.then(|| args.get(i + 1).cloned()).flatten())
    });
    let by_url = wget
        || args.iter().any(|a| {
            a == "--remote-name" || (a.starts_with('-') && !a.starts_with("--") && a.contains('O'))
        });
    let from_url = || {
        let url = args.iter().find(|a| a.contains("://"))?;
        let last = url.split(['?', '#']).next()?.rsplit('/').next()?;
        (!last.is_empty()).then(|| last.to_string())
    };
    match named {
        Some(file) if file != "-" => vec![file],
        Some(_) => Vec::new(),
        None if by_url => from_url().into_iter().collect(),
        None => Vec::new(),
    }
}

fn close(out: &mut Vec<Simple>, current: &mut Simple, pipe_from: &mut Feeder, op: Option<&str>) {
    let mut words = std::mem::take(&mut current.words);
    let redirects = std::mem::take(&mut current.redirects);
    let mut sudo = false;
    let mut assigns = Vec::new();
    let mut xargs = false;
    // the last prefix as written, for when nothing follows it (`sudo -s`, `env`)
    let mut alone: Vec<String> = Vec::new();
    while let Some(first) = words.first() {
        if ASSIGN.is_match(first) {
            assigns.push(words.remove(0));
            continue;
        }
        if KEYWORDS.contains(&first.as_str()) {
            // kept for the command they stand before, also when a line's end is between
            current.keywords.push(words.remove(0));
            continue;
        }
        let Some((name, with_value, plain)) = PREFIXES.iter().find(|p| p.0 == first) else {
            break;
        };
        sudo |= *name == "sudo" || *name == "doas";
        xargs |= *name == "xargs";
        alone = vec![words.remove(0)];
        // its options (`sudo -u root`, `env -i`, `nice -n 10`), and `env`'s assignments
        while let Some(w) = words.first() {
            if w == "--" {
                words.remove(0);
                break;
            }
            let option = w.starts_with('-') && w.len() > 1;
            if !option && !(*name == "env" && ASSIGN.is_match(w)) {
                break;
            }
            let takes = with_value.contains(&w.as_str());
            alone.push(words.remove(0));
            if takes && !words.is_empty() {
                alone.push(words.remove(0));
            }
        }
        for _ in 0..*plain {
            if !words.is_empty() {
                words.remove(0); // `timeout 10`
            }
        }
    }
    if words.is_empty() {
        // a prefix with nothing to run is the command itself: `sudo -s` is a root shell,
        // `env` prints the environment
        words = alone;
    }
    if words.is_empty() && redirects.is_empty() && current.runs.is_empty() {
        *pipe_from = Feeder::default();
        // an operator after a group is after the group's last command
        if let (Some(op), Some(last)) = (op, out.last_mut())
            && last.followed.is_none()
        {
            last.followed = Some(op.to_string());
        }
        return;
    }
    let simple = Simple {
        words,
        redirects,
        sudo,
        piped_from: std::mem::take(pipe_from),
        assigns,
        xargs,
        runs: std::mem::take(&mut current.runs),
        here: current.here.take(),
        keywords: std::mem::take(&mut current.keywords),
        followed: op.map(str::to_string),
        ..Simple::default()
    };
    if matches!(op, Some("|") | Some("|&")) {
        *pipe_from = Feeder::of(simple.clone());
    }
    out.push(simple);
}

/// A `rules.<name>.…` setting whose name is no built-in rule (owner's note 7): refused
/// by the hub's `settings_put` and by a settings file's import (issue 38).
pub fn unknown_rule(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("rules.") else {
        return false;
    };
    let Some((name, _)) = rest.rsplit_once('.') else {
        return rest != "enabled";
    };
    let builtin =
        RULES.iter().any(|(n, _, _)| *n == name) || RAW_RULES.iter().any(|(n, ..)| *n == name);
    !builtin
}

fn order(level: FindingLevel) -> u8 {
    match level {
        FindingLevel::Danger => 2,
        FindingLevel::Caution => 1,
        FindingLevel::Info => 0,
    }
}

/// The worst risk in a shell command, or None.
pub fn classify(command: &str, project: Option<&str>) -> Option<Risk> {
    classify_with(command, project, &[], &RuleOverrides::default())
}

/// What the settings change of the rules (owner's note 7): the whole set on or off, a
/// rule's level (None: off), and the rules whose findings do not notify.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOverrides {
    /// The rules at all (`rules.enabled`); off, nothing is found.
    pub enabled: bool,
    /// A rule's level by name (`rules.<name>.level`); None: the rule is off.
    pub levels: HashMap<String, Option<FindingLevel>>,
    /// The rules whose findings are marked only (`rules.<name>.notify` false).
    pub quiet: HashSet<String>,
}

impl Default for RuleOverrides {
    fn default() -> Self {
        Self {
            enabled: true,
            levels: HashMap::new(),
            quiet: HashSet::new(),
        }
    }
}

impl RuleOverrides {
    /// From the settings: `rules.enabled`, `rules.<name>.level` (`off`, `caution`,
    /// `danger`), `rules.<name>.notify`. Anything else is left as the rule has it.
    pub fn from_settings(values: &std::collections::BTreeMap<String, Value>) -> Self {
        let mut o = Self::default();
        for (key, value) in values {
            let Some(rest) = key.strip_prefix("rules.") else {
                continue;
            };
            if rest == "enabled" {
                o.enabled = value.as_bool() != Some(false);
            } else if let Some(name) = rest.strip_suffix(".level") {
                let level = match value.as_str() {
                    Some("off") => None,
                    Some("caution") => Some(FindingLevel::Caution),
                    Some("danger") => Some(FindingLevel::Danger),
                    _ => continue,
                };
                o.levels.insert(name.to_string(), level);
            } else if let Some(name) = rest.strip_suffix(".notify")
                && value.as_bool() == Some(false)
            {
                o.quiet.insert(name.to_string());
            }
        }
        o
    }
}

/// The worst risk in a shell command by the built-in rules and the user's (step 6.1),
/// as the settings change them (owner's note 7). At the same level a built-in rule wins.
pub fn classify_with(
    command: &str,
    project: Option<&str>,
    user: &[super::rules::UserRule],
    overrides: &RuleOverrides,
) -> Option<Risk> {
    if !overrides.enabled {
        return None;
    }
    let text = heredoc_arguments(command);
    let read = without_heredoc_bodies(&text);
    let found = classify_depth(&read, project, user, overrides, 0);
    if read == command {
        return found;
    }
    // the user's own rules read the command as it was written, bodies included: a
    // pattern of theirs is about the text, whoever reads it (issue 20)
    let simple = split(command);
    let own = user
        .iter()
        .filter(|r| r.matches(command, &simple))
        .filter_map(|r| {
            let level = match overrides.levels.get(&r.name) {
                Some(changed) => (*changed)?,
                None => r.level,
            };
            Some(Risk {
                level,
                reason: r.reason.clone(),
                rule: r.name.clone(),
            })
        });
    found.into_iter().chain(own).reduce(|best, r| {
        if order(r.level) > order(best.level) {
            r
        } else {
            best
        }
    })
}

/// The word that ends a heredoc started on `line`, whether it is `<<-` (the body's
/// and the end's leading tabs do not count), and whether the word is quoted as written
/// (`'EOF'`, `"EOF"`, `\EOF`: the shell then expands nothing in the body). Not `<<<`, a
/// here-string.
fn heredoc_end(line: &str) -> Option<(String, bool, bool)> {
    let mut from = 0;
    while let Some(at) = line[from..].find("<<").map(|i| i + from) {
        let rest = &line[at + 2..];
        if rest.starts_with('<') || line[..at].ends_with('<') {
            from = at + 2 + rest.len() - rest.trim_start_matches('<').len();
            continue;
        }
        let dash = rest.starts_with('-');
        let rest = rest[usize::from(dash)..].trim_start_matches([' ', '\t']);
        let written: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace() && !";|&<>()".contains(*c))
            .collect();
        let word: String = written.chars().filter(|c| !"'\"\\".contains(*c)).collect();
        let quoted = word != written;
        return (!word.is_empty()).then_some((word, dash, quoted));
    }
    None
}

/// Whether the command that reads a heredoc (the text before its `<<`) is one known to
/// run nothing of what it reads: `cat` or `tee`, as the first word.
fn reader_is_inert(before: &str) -> bool {
    let piece = before.rsplit(['|', ';', '&', '(', '{', '`']).next();
    let reader = piece
        .unwrap_or_default()
        .split_whitespace()
        .find(|w| !w.contains('='));
    matches!(reader, Some("cat" | "tee"))
}

/// The commands known to run nothing they are given: only these may stand beside a
/// heredoc's body that is left out. A list of what might run it (shells, `eval`, a pipe)
/// was tried first and kept missing one: `./x.sh`, `python3 x.py`, `make`, `psql -f`.
const RUN_NOTHING: [&str; 12] = [
    "cat", "tee", "echo", "printf", "chmod", "mkdir", "cd", "ls", "pwd", "touch", "true", ":",
];

/// Whether every command in `text` is one of [`RUN_NOTHING`], run plainly (no `sudo`).
fn runs_nothing(text: &str) -> bool {
    let simple = split(text);
    !simple.is_empty()
        && simple
            .iter()
            .all(|c| !c.sudo && RUN_NOTHING.contains(&c.cmd()))
        && !text.contains(['`', '$'])
}

/// `command` with each `$(cat <<'EOF' … EOF)` written as the text it stands for, one quoted
/// word: how a commit's message is given (`git commit -m "$(cat <<'EOF' … )"`). The body
/// is then an argument like any other: text to `git commit`, a command to `bash -c`. Only
/// a heredoc that `cat` alone reads, closed by its end word and then the `)`; when the end
/// word is not quoted and the body substitutes (`$(`, a backtick), the shell runs that
/// first, and the command is left as written.
fn heredoc_arguments(command: &str) -> std::borrow::Cow<'_, str> {
    if !command.contains("$(") || !command.contains("<<") {
        return command.into();
    }
    let mut out = String::new();
    let mut rest = command;
    let mut missing = Missing::new();
    // the double quotes before the place read, counted as it moves on
    let (mut quotes, mut counted) = (0usize, 0usize);
    while let Some(at) = rest.find("$(") {
        let after = &rest[at + 2..];
        let Some((body, tail)) = cat_heredoc(after, &mut missing) else {
            out.push_str(&rest[..at + 2]);
            rest = after;
            continue;
        };
        out.push_str(&rest[..at]);
        // inside double quotes (an odd number of them before): close, quote, open again
        let before = command.len() - rest.len() + at;
        scanned(before - counted);
        quotes += command[counted..before].matches('"').count();
        counted = before;
        let inside = quotes % 2 == 1;
        let literal = format!("'{}'", body.replace('\'', "'\\''"));
        if inside {
            out.push('"');
            out.push_str(&literal);
            out.push('"');
        } else {
            out.push_str(&literal);
        }
        rest = tail;
    }
    if out.is_empty() {
        return command.into();
    }
    out.push_str(rest);
    out.into()
}

/// The body of `cat <<EOF … EOF )` at the start of `text` and what follows the `)`.
fn cat_heredoc<'a>(text: &'a str, missing: &mut Missing) -> Option<(String, &'a str)> {
    let (line, mut rest) = text.split_once('\n')?;
    let start = line.trim_start().strip_prefix("cat")?.trim_start();
    if !start.starts_with("<<") {
        return None;
    }
    let (word, dash, quoted) = heredoc_end(line)?;
    // nothing after the end word on its line (`cat <<EOF | sh` is another thing)
    if !line
        .trim_end()
        .trim_end_matches(['\'', '"'])
        .ends_with(&word)
    {
        return None;
    }
    let key = (word.clone(), dash);
    if missing.contains(&key) {
        return None;
    }
    let mut body: Vec<&str> = Vec::new();
    loop {
        scanned(1);
        let (l, after) = rest.split_once('\n').unwrap_or((rest, ""));
        let l = if dash { l.trim_start_matches('\t') } else { l };
        if l == word {
            rest = after;
            break;
        }
        if after.is_empty() {
            // the end word may share its line with the `)`: `EOF)`
            let Some(tail) = l.strip_prefix(word.as_str()) else {
                missing.insert(key);
                return None;
            };
            let tail = tail.trim_start();
            return (tail.starts_with(')') && body_is_text(&body, quoted))
                .then(|| (body.join("\n"), &tail[1..]));
        }
        body.push(l);
        rest = after;
    }
    let tail = rest.trim_start().strip_prefix(')')?;
    body_is_text(&body, quoted).then(|| (body.join("\n"), tail))
}

fn body_is_text(body: &[&str], quoted: bool) -> bool {
    quoted || !body.iter().any(|l| l.contains("$(") || l.contains('`'))
}

/// `command` without the bodies of the heredocs nothing runs (issue 20): a script only
/// written with `cat > x.sh <<EOF` was read as commands and its `rm -rf` flagged. A body
/// is left out only when its reader is `cat` or `tee` and every command of what is left
/// runs nothing ([`RUN_NOTHING`]), with no substitution in it; in every other case the
/// command is read whole, as before. So it is when the end word is not quoted and the
/// body holds `$(` or a backtick: the shell runs that substitution before `cat` reads a
/// line (issue 39). A `<<` whose end word never comes is not taken for a heredoc.
fn without_heredoc_bodies(command: &str) -> std::borrow::Cow<'_, str> {
    if !command.contains("<<") {
        return command.into();
    }
    let lines: Vec<&str> = command.split('\n').collect();
    let mut out: Vec<&str> = Vec::new();
    let mut missing = Missing::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        out.push(line);
        i += 1;
        let Some((word, dash, quoted)) = heredoc_end(line) else {
            continue;
        };
        let Some(len) = body_len(&lines[i..], &word, dash, &mut missing) else {
            continue;
        };
        // a first line that goes on is not all on this line: `cat <<EOF \` then `| sh`
        if line.trim_end().ends_with('\\') {
            return command.into();
        }
        let before = line.split("<<").next().unwrap_or_default();
        let expands = |l: &&str| l.contains("$(") || l.contains('`');
        if !reader_is_inert(before) || (!quoted && lines[i..i + len].iter().any(expands)) {
            return command.into();
        }
        i += len + 1;
    }
    let rest = out.join("\n");
    if !runs_nothing(&rest) {
        return command.into();
    }
    rest.into()
}

/// The command a shell's `-c` or `eval` runs (review STA-4), what `ssh` runs on the other
/// machine, what `find -exec` runs for each file, and what a shell given no script reads:
/// a here-string, or the text `echo` or `printf` pipes into it. Classified again, two
/// levels deep at most (`sh -c "eval ..."`).
fn inner(c: &Simple) -> Option<String> {
    if c.cmd() == "find" {
        let a = c.args();
        let at = a
            .iter()
            .position(|w| ["-exec", "-execdir", "-ok", "-okdir"].contains(&w.as_str()))?;
        let run: Vec<&str> = a[at + 1..]
            .iter()
            .map(String::as_str)
            .take_while(|w| *w != ";" && *w != "+")
            .collect();
        return Some(run.join(" ")).filter(|s| !s.is_empty());
    }
    if c.cmd() == "eval" {
        return Some(c.args().join(" ")).filter(|s| !s.is_empty());
    }
    if c.cmd() == "ssh" {
        // the words after the host are run on the other machine
        let a = c.args();
        let mut host = 0;
        while a.get(host).is_some_and(|w| w.starts_with('-')) {
            host += if SSH_VALUES.contains(&a[host].as_str()) {
                2
            } else {
                1
            };
        }
        return a
            .get(host + 1..)
            .map(|run| run.join(" "))
            .filter(|s| !s.is_empty());
    }
    if !SHELLS.contains(&c.cmd()) {
        return None;
    }
    // `-c`, or short flags that include it (`-lc`, `-ec`): the next word is the command
    let at = c
        .args()
        .iter()
        .position(|a| a.starts_with('-') && !a.starts_with("--") && a.contains('c'));
    if let Some(at) = at {
        return c.args().get(at + 1).cloned();
    }
    if c.here.is_some() {
        return c.here.clone();
    }
    // no script of its own: it runs what the pipe brings, read when a command prints it
    let printer = c.piped_from.as_deref()?;
    let reads = c.args().iter().all(|a| a.starts_with('-'));
    if !reads || !["echo", "printf"].contains(&printer.cmd()) {
        return None;
    }
    let text: Vec<&str> = printer
        .args()
        .iter()
        .skip_while(|a| a.starts_with('-'))
        .map(String::as_str)
        .collect();
    Some(text.join(" ").replace("\\n", "\n")).filter(|s| !s.is_empty())
}

/// True when a shell's command is nothing but a download's output: `$(curl …)`.
fn downloads_first(command: &str) -> bool {
    let run = command.trim_start();
    let run = run.strip_prefix("$(").or_else(|| run.strip_prefix('`'));
    run.is_some_and(|r| {
        let cmd = r.trim_start();
        cmd.starts_with("curl ") || cmd.starts_with("wget ")
    })
}

/// The commands a word substitutes, for a line the tokenizer cannot read (an open quote;
/// else [`Word::runs`] says it, quotes respected): the text of each `$( … )` (to its
/// matching paren) and of each pair of backticks.
fn substitutions(word: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = word;
    while let Some(at) = rest.find("$(") {
        let body = &rest[at + 2..];
        let mut depth = 1usize;
        let end = body.char_indices().find_map(|(i, c)| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(i)
        });
        let Some(end) = end else { break };
        out.push(body[..end].to_string());
        rest = &body[end + 1..];
    }
    let ticks: Vec<&str> = word.split('`').collect();
    // the odd pieces are inside a pair
    out.extend(
        ticks
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 2 == 1 && i + 1 < ticks.len())
            .map(|(_, t)| t.to_string()),
    );
    out
}

/// How deep a substitution inside a substitution is still read.
const SUBSTITUTIONS: u8 = 4;

fn classify_depth(
    command: &str,
    project: Option<&str>,
    user: &[super::rules::UserRule],
    overrides: &RuleOverrides,
    depth: u8,
) -> Option<Risk> {
    let mut best: Option<Risk> = None;
    let mut offer = |level: Option<FindingLevel>, reason: &str, rule: &str| {
        // the settings turn a rule off or give it another level (owner's note 7)
        let level = match overrides.levels.get(rule) {
            Some(changed) => level.and(*changed),
            None => level,
        };
        if let Some(level) = level
            && best.as_ref().is_none_or(|b| order(level) > order(b.level))
        {
            best = Some(Risk {
                level,
                reason: reason.to_string(),
                rule: rule.to_string(),
            });
        }
    };
    let simple = split(command);
    let texts = sql_texts(command, &simple);
    for (name, level, reason, rx) in RAW_RULES.iter() {
        // a fork bomb is punctuation: only the line as written shows it
        let hit = if *name == "fork-bomb" {
            raw_hit(name, rx, command)
        } else {
            texts.iter().any(|t| raw_hit(name, rx, t))
        };
        if hit {
            offer(Some(*level), reason, name);
        }
    }
    for c in &simple {
        // a program asked about itself does nothing (a shell's `-c` still runs)
        // (nor does `-c` code or a redirect wait for the answer)
        let runs = SHELLS.contains(&c.cmd())
            || interpreter(c.cmd())
            || ["echo", "printf"].contains(&c.cmd())
            || !c.redirects.is_empty();
        // (before `--`: after it the word is a file's name; and never `rm`, which on
        // macOS reads no option after its first file)
        let options = c.args().iter().take_while(|a| *a != "--");
        let asks = !runs
            && c.cmd() != "rm"
            && options
                .into_iter()
                .any(|a| a == "--help" || a == "--version");
        for (name, reason, check) in RULES {
            if !asks {
                offer(check(c, project), reason, name);
            }
        }
        if let Some(inner) = inner(c).filter(|_| depth < 2)
            && let Some(r) = classify_depth(&inner, project, user, overrides, depth + 1)
        {
            offer(Some(r.level), &r.reason, &r.rule);
        }
        // a shell fed by a download inside its own argument: `bash -c "$(curl … )"`
        if inner(c).is_some_and(|i| downloads_first(&i)) {
            let (name, reason, _) = RULES
                .iter()
                .find(|r| r.0 == "pipe-to-shell")
                .unwrap_or(&RULES[0]);
            offer(Some(DANGER), reason, name);
        }
        // what a word substitutes runs too, quoted or not, and so what an assignment or
        // a redirect's target does: `echo "x $(rm -rf ~)"`, `x=$(rm -rf ~)` (issue 20)
        for run in &c.runs {
            let run = without_heredoc_bodies(run);
            if depth < SUBSTITUTIONS
                && let Some(r) = classify_depth(&run, project, user, overrides, depth + 1)
            {
                offer(Some(r.level), &r.reason, &r.rule);
            }
        }
    }
    for r in user {
        if r.matches(command, &simple) {
            offer(Some(r.level), &r.reason, &r.name);
        }
    }
    best
}

/// Classifies every Bash call as it arrives, and remembers the risky ones by call id so
/// the follower can say "awaiting your approval" when the prompt opens.
#[derive(Debug, Default)]
pub struct RiskWatch {
    /// Risky calls by id (the newest 1,000).
    pub risky: HashMap<String, Finding>,
    order: std::collections::VecDeque<String>,
    /// The user's rules file (`<app dir>/rules.toml`), when this watcher reads one.
    pub rules: Option<std::path::PathBuf>,
    /// What the settings change of the rules (owner's note 7).
    pub overrides: RuleOverrides,
}

impl RiskWatch {
    /// The settings' changes to the rules, from now on.
    pub fn set_overrides(&mut self, overrides: RuleOverrides) {
        self.overrides = overrides;
    }

    /// Findings for the risky Bash calls among `events`.
    pub fn feed(&mut self, events: &[Event], project: Option<&str>) -> Vec<Event> {
        let mut out = Vec::new();
        let mut user = None;
        for e in events {
            let EventBody::ToolCall(c) = &e.body else {
                continue;
            };
            if c.name != "Bash" {
                continue;
            }
            // read (or found unchanged) once per batch that has a command
            let user = user.get_or_insert_with(|| {
                self.rules
                    .as_deref()
                    .map(super::rules::current)
                    .unwrap_or_default()
            });
            let command = c
                .input
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(risk) = classify_with(command, project, &user.rules, &self.overrides) else {
                continue;
            };
            // marked, not notified: its rule's notify is off (owner's note 7)
            let quiet = self.overrides.quiet.contains(&risk.rule)
                || user.rules.iter().any(|r| r.name == risk.rule && !r.notify);
            let first: String = crate::state::first_line(command)
                .chars()
                .take(200)
                .collect();
            let finding = Finding {
                kind: FindingKind::Danger,
                level: risk.level,
                text: risk.reason.clone(),
                detail: format!("{} · $ {first}", risk.rule),
                call_id: Some(c.id.clone()),
                quiet,
            };
            self.remember(&c.id, finding.clone());
            out.push(Event {
                body: EventBody::Finding(finding),
                uuid: None,
                ..e.clone()
            });
        }
        out
    }

    fn remember(&mut self, id: &str, finding: Finding) {
        self.risky.insert(id.to_string(), finding);
        self.order.push_back(id.to_string());
        while self.order.len() > 1000 {
            if let Some(old) = self.order.pop_front() {
                self.risky.remove(&old);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the heredoc readers scan for `n` copies of `piece`, in lines and bytes.
    fn work(piece: &str, n: usize) -> usize {
        SCANNED.with(|s| s.set(0));
        classify(&piece.repeat(n), Some("/p"));
        SCANNED.with(std::cell::Cell::get)
    }

    /// The second review of 2026-12-23, 11: the quotes before each `$(cat <<EOF` were
    /// counted from the command's start, and a heredoc nothing closes was read to the
    /// command's end once for each: 800 KB of commit messages took 13 seconds inside the
    /// hub's tick. Twice the text is now at most twice the work.
    #[test]
    fn the_heredoc_readers_work_grows_with_the_text_not_its_square() {
        for piece in [
            "git commit -m \"$(cat <<'EOF'\nmsg\nEOF\n)\"\n",
            "echo \"$(cat <<EOF\n",
            "cat <<EOF\n",
            "cat <<-EOF\n",
            "psql <<SQL\n",
        ] {
            let (once, twice) = (work(piece, 400), work(piece, 800));
            assert!(once > 0, "{piece:?} is not read by them");
            assert!(twice <= 2 * once + 100, "{piece:?}: {once} then {twice}");
        }
    }
}
