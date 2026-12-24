//! Git: branch, ahead/behind, uncommitted files (marking those Claude changed this
//! session) and the commits made during the session. Only read-only git commands run
//! (`rev-parse`, `status`, `log`), and only when the caller asks for a refresh (the hub:
//! after a tool result, at most every `GIT_EVERY`).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use super::diff::{diffs_for, is_file_change};
use super::turns::normalize;
use super::{Delta, Slice, set};
use crate::model::{Event, EventBody, ToolCall};

/// Commits listed.
pub const MAX_COMMITS: usize = 50;
/// Uncommitted files listed; `dirty_count` has them all (review STA-2).
pub const MAX_DIRTY: usize = 1_000;
/// A git command running longer is killed, and that refresh reads nothing.
pub const GIT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// One uncommitted file.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dirty {
    /// The two-letter porcelain status (" M", "??", ...).
    pub status: String,
    /// The file (absolute).
    pub path: String,
    /// Claude changed it this session.
    pub claude: bool,
}

/// One commit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Commit {
    /// The short hash.
    pub hash: String,
    /// The commit time (ISO 8601).
    pub time: String,
    /// The subject line.
    pub subject: String,
    /// The `--shortstat` line.
    pub stat: String,
}

/// The git slice.
#[derive(Debug, Default, Serialize)]
pub struct Git {
    /// The folder is in a git repository (known after the first refresh).
    pub ok: bool,
    /// Why not, when not.
    pub error: String,
    /// The branch.
    pub branch: String,
    /// Commits ahead of the upstream.
    pub ahead: u64,
    /// Commits behind the upstream.
    pub behind: u64,
    /// Uncommitted files, at most `MAX_DIRTY`: past that, those Claude changed first.
    pub dirty: Vec<Dirty>,
    /// Uncommitted files in all.
    pub dirty_count: usize,
    /// Commits since the session started.
    pub commits: Vec<Commit>,
    #[serde(skip)]
    changed: BTreeSet<String>,
    /// Calls that may change files, waiting for their result, with their turn.
    #[serde(skip)]
    pending: std::collections::HashMap<String, (ToolCall, u32)>,
    /// Commits are listed from this time on (the session's first timestamp).
    #[serde(skip)]
    pub since: Option<String>,
}

/// The config keys that name a program git may run, each set to a value that runs
/// nothing (`-c` wins over the repository's config). The repository's config is not
/// CCVista's user's: a session may be in a freshly cloned or unpacked repository
/// (review STA-14; security review, 2026-12-23).
const NO_PROGRAMS: &[&str] = &[
    "core.fsmonitor=false",
    "core.hooksPath=/dev/null",
    "log.showSignature=false",
    "diff.external=",
    "core.pager=cat",
    "core.sshCommand=false",
    "core.askPass=",
    "credential.helper=",
    "protocol.ext.allow=never",
    "core.alternateRefsCommand=",
    "uploadpack.packObjectsHook=",
];

/// `git -C root` with nothing after it yet: the environment and the `-c` overrides every
/// git command of CCVista's runs under.
fn bare(root: &Path) -> Command {
    let mut git = crate::process::command("git");
    // `git status` may refresh and rewrite the index (taking index.lock) unless told not
    // to: that is a write, and it can make a git command Claude runs at the same moment fail
    git.env("GIT_OPTIONAL_LOCKS", "0");
    // never a question on the terminal, never a pager; and a partial clone's missing
    // objects are not fetched: the fetch is network, and it runs the program
    // `remote.<name>.uploadpack` or `core.sshCommand` names
    git.env("GIT_TERMINAL_PROMPT", "0");
    git.env("GIT_PAGER", "cat");
    git.env("GIT_NO_LAZY_FETCH", "1");
    git.env_remove("GIT_EXTERNAL_DIFF");
    git.env_remove("GIT_ASKPASS");
    for pair in NO_PROGRAMS {
        git.args(["-c", pair]);
    }
    git.arg("-C").arg(root);
    git
}

/// The names of the content filters (`filter.<name>.clean`, `.smudge`, `.process`) the
/// repository's own config defines, the files it includes and a worktree's config with
/// it. A filter is a program git runs on a file's content (`git status` does, for a
/// changed file an attribute gives the filter to), and no option turns filters off: each
/// is overridden by its name. Reading the config runs nothing. The user's own filters
/// (global and system config, git-lfs for one) are theirs and stay. `None` when the
/// config cannot be read: then no git command is run.
fn filters(root: &Path) -> Option<Vec<String>> {
    let mut cmd = bare(root);
    cmd.args([
        "config",
        "--show-scope",
        "--includes",
        "--name-only",
        "-z",
        "--get-regexp",
        r"^filter\..*\.(clean|smudge|process)$",
    ]);
    let (status, stdout) = output_within(cmd, GIT_TIMEOUT)?;
    // 1: no such key
    if !status.success() {
        return (status.code() == Some(1)).then(Vec::new);
    }
    Some(filter_names(&String::from_utf8_lossy(&stdout)))
}

/// The oldest git whose `git config --show-scope` [`filters`] can ask (2.26, March 2020).
const GIT_NEEDED: (u32, u32) = (2, 26);

/// The two first numbers of `git --version`'s line: "git version 2.54.0 (Apple
/// Git-157)", "git version 2.47.1.windows.2".
fn version_of(line: &str) -> Option<(u32, u32)> {
    let mut numbers = line.trim().strip_prefix("git version ")?.split('.');
    let major = numbers.next()?.parse().ok()?;
    let minor: String = numbers
        .next()?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    Some((major, minor.parse().ok()?))
}

/// What the git pane says when `version` is older than [`GIT_NEEDED`].
fn too_old_text(version: (u32, u32)) -> Option<String> {
    (version < GIT_NEEDED).then(|| {
        format!(
            "git {}.{} is too old for the git pane ({}.{} needed)",
            version.0, version.1, GIT_NEEDED.0, GIT_NEEDED.1
        )
    })
}

/// Why the repository's config could not be read, when that is git's age: an older git
/// does not know `--show-scope`, no git command is then run, and the git pane was empty
/// with no word why (the second review of 2026-12-23). `git --version` is asked once in
/// the process's life.
fn too_old(root: &Path) -> Option<String> {
    static VERSION: std::sync::OnceLock<Option<(u32, u32)>> = std::sync::OnceLock::new();
    let version = VERSION.get_or_init(|| {
        let mut cmd = bare(root);
        cmd.arg("--version");
        run(cmd).and_then(|line| version_of(&line))
    });
    too_old_text((*version)?)
}

/// The filters' names in `git config --show-scope --name-only -z`'s output
/// (`<scope>\0filter.<name>.<key>\0`, again and again), those of the repository only.
fn filter_names(listed: &str) -> Vec<String> {
    let mut names = BTreeSet::new();
    let mut fields = listed.split('\0');
    while let (Some(scope), Some(key)) = (fields.next(), fields.next()) {
        let name = key
            .strip_prefix("filter.")
            .and_then(|k| k.rsplit_once('.'))
            .map(|(name, _)| name);
        if let (true, Some(name)) = (matches!(scope, "local" | "worktree"), name) {
            names.insert(name.to_string());
        }
    }
    names.into_iter().collect()
}

/// The git command `args` (the subcommand first) in `root`, which writes nothing and runs
/// no program the repository names: every git command in CCVista is made here. `None`
/// when the repository's config cannot be read (see [`filters`]).
pub(crate) fn command(root: &Path, args: &[&str]) -> Option<Command> {
    // `rev-parse` reads no file's content
    let filters = match args.first() {
        Some(&"rev-parse") => Vec::new(),
        _ => filters(root)?,
    };
    Some(command_without(root, args, &filters))
}

/// [`command`], with the repository's filters already read.
fn command_without(root: &Path, args: &[&str], filters: &[String]) -> Command {
    let mut git = bare(root);
    // by the environment, not `-c name=value`: a filter's name may hold `=`
    let mut n = 0;
    for name in filters {
        for (key, value) in [
            ("clean", ""),
            ("smudge", ""),
            ("process", ""),
            ("required", "false"),
        ] {
            git.env(
                format!("GIT_CONFIG_KEY_{n}"),
                format!("filter.{name}.{key}"),
            );
            git.env(format!("GIT_CONFIG_VALUE_{n}"), value);
            n += 1;
        }
    }
    if n > 0 {
        git.env("GIT_CONFIG_COUNT", n.to_string());
    }
    let Some((sub, rest)) = args.split_first() else {
        return git;
    };
    git.arg(sub);
    match *sub {
        // no `gpg.program` for a signed commit, no external diff, no text converter
        "log" | "show" => git.args(["--no-show-signature", "--no-ext-diff", "--no-textconv"]),
        "diff" => git.args(["--no-ext-diff", "--no-textconv"]),
        // a submodule's uncommitted changes are found by running `git status` in it,
        // under its own config and its own filters: only its commit is compared
        "status" => git.arg("--ignore-submodules=dirty"),
        _ => &mut git,
    };
    git.args(rest);
    git
}

/// Run `cmd` and read its stdout; `None` when it fails to start or runs past `limit`
/// (it is killed then).
fn output_within(
    mut cmd: Command,
    limit: std::time::Duration,
) -> Option<(std::process::ExitStatus, Vec<u8>)> {
    use std::io::Read;
    use std::process::Stdio;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    // stdout is read on its own thread, so a full pipe never blocks the child
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    match rx.recv_timeout(limit) {
        Ok(buf) => child.wait().ok().map(|status| (status, buf)),
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            None
        }
    }
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    run(command(root, args)?)
}

fn run(cmd: Command) -> Option<String> {
    let (status, stdout) = output_within(cmd, GIT_TIMEOUT)?;
    status
        .success()
        .then(|| String::from_utf8_lossy(&stdout).into_owned())
}

/// What one refresh read from git: no `&Git` needed, so it runs on a worker while the
/// hub goes on (review PRO-6 = STA-2), and [`Git::apply_read`] then matches it with the files
/// Claude changed.
#[derive(Debug, Default)]
pub struct GitRead {
    /// `None`: not a git repository.
    top: Option<String>,
    branch: Option<String>,
    ahead: u64,
    behind: u64,
    /// (two-letter status, absolute path), in git's order.
    dirty: Vec<(String, String)>,
    commits: Vec<Commit>,
    /// Why nothing was read in a folder that is a repository (git is too old).
    error: Option<String>,
}

impl GitRead {
    /// Read git's view of `root` now (runs read-only git commands); commits from
    /// `since` on.
    pub fn read(root: &Path, since: Option<&str>) -> Self {
        let Some(top) = git(root, &["rev-parse", "--show-toplevel"]) else {
            return Self::default();
        };
        let top = top.trim().to_string();
        // read once for the commands below; unreadable: nothing more is run
        let Some(filters) = filters(root) else {
            return Self {
                error: too_old(root),
                ..Self::default()
            };
        };
        let git = |args: &[&str]| run(command_without(root, args, &filters));
        let mut read = Self::default();
        read.read_status(&git, &top);
        read.commits = read_commits(&git, since);
        read.top = Some(top);
        read
    }

    /// Branch, ahead/behind and the uncommitted files, from one
    /// `status --porcelain=v2 --branch -z`. Its records are `# branch.<key> <value>`,
    /// `1 XY <6 fields> path`, `2 XY <7 fields> path` followed by the old path as a field
    /// of its own, `u XY <8 fields> path` and `? path`; paths are relative to the top.
    fn read_status(&mut self, git: &dyn Fn(&[&str]) -> Option<String>, top: &str) {
        let status = git(&["status", "--porcelain=v2", "--branch", "-z"]).unwrap_or_default();
        let dirty =
            |status: &str, path: &str| (status.to_string(), normalize(&format!("{top}/{path}")));
        let mut fields = status.split('\0');
        while let Some(entry) = fields.next() {
            if let Some(head) = entry.strip_prefix("# branch.head ") {
                self.branch = Some(head.to_string());
            } else if let Some(ab) = entry.strip_prefix("# branch.ab ") {
                let mut parts = ab
                    .split(' ')
                    .map(|n| n.trim_start_matches(['+', '-']).parse().unwrap_or(0));
                (self.ahead, self.behind) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
            } else if let Some(path) = entry.strip_prefix("? ") {
                self.dirty.push(dirty("??", path));
            } else {
                // the number of space-separated fields before the path, by record type
                let before = match entry.split(' ').next() {
                    Some("1") => 8,
                    Some("2") => 9,
                    Some("u") => 10,
                    _ => continue,
                };
                if entry.starts_with('2') {
                    fields.next(); // the old path: not a row of its own
                }
                let mut parts = entry.splitn(before + 1, ' ');
                let xy = parts.nth(1).unwrap_or("");
                if let Some(path) = parts.nth(before - 2) {
                    self.dirty.push(dirty(&xy.replace('.', " "), path));
                }
            }
        }
    }
}

fn read_commits(git: &dyn Fn(&[&str]) -> Option<String>, since: Option<&str>) -> Vec<Commit> {
    let n = MAX_COMMITS.to_string();
    let mut args = vec!["log", "--format=%h%x1f%cI%x1f%s", "-n", &n];
    let since = since.map(|s| format!("--since={s}"));
    if let Some(since) = &since {
        args.push(since);
    }
    let sized = [&args[..], &["--shortstat"]].concat();
    // a commit's size needs its files' content: in a partial clone some of it is not
    // there and is not fetched (see `bare`), so the log fails; then the commits without
    // their sizes
    let log = git(&sized).or_else(|| git(&args)).unwrap_or_default();
    let mut commits: Vec<Commit> = Vec::new();
    for line in log.lines() {
        let parts: Vec<&str> = line.splitn(3, '\u{1f}').collect();
        if let [hash, time, subject] = parts[..] {
            commits.push(Commit {
                hash: hash.into(),
                time: time.into(),
                subject: subject.into(),
                stat: String::new(),
            });
        } else if let (false, Some(last)) = (line.trim().is_empty(), commits.last_mut()) {
            last.stat = line.trim().to_string();
        }
    }
    commits
}

impl Git {
    /// Calls kept while they wait for their result (tests).
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Read git's view of `root` now (runs read-only git commands) and apply it.
    pub fn refresh(&mut self, root: &Path) -> Vec<Delta> {
        let read = GitRead::read(root, self.since.as_deref());
        self.apply_read(read)
    }

    /// What a [`GitRead`] found, with the files Claude changed marked.
    pub fn apply_read(&mut self, read: GitRead) -> Vec<Delta> {
        if read.top.is_none() {
            self.ok = false;
            self.error = read.error.unwrap_or_else(|| "not a git repository".into());
            return vec![set(Self::NAME, &*self)];
        }
        (self.ok, self.error) = (true, String::new());
        if let Some(branch) = read.branch {
            self.branch = branch;
        }
        (self.ahead, self.behind) = (read.ahead, read.behind);
        self.dirty = read
            .dirty
            .into_iter()
            .map(|(status, path)| Dirty {
                status,
                claude: self.changed.contains(&path),
                path,
            })
            .collect();
        self.dirty_count = self.dirty.len();
        if self.dirty.len() > MAX_DIRTY {
            // a stable sort: git's order within each group
            self.dirty.sort_by_key(|d| !d.claude);
            self.dirty.truncate(MAX_DIRTY);
        }
        self.commits = read.commits;
        vec![set(Self::NAME, &*self)]
    }
}

impl Slice for Git {
    const NAME: &'static str = "git";

    fn apply(&mut self, event: &Event) -> Vec<Delta> {
        if self.since.is_none() {
            self.since = event.ts.clone();
        }
        match &event.body {
            // only a call that can change files matters here (review STA-12)
            EventBody::ToolCall(c)
                if c.name == "Bash" || super::diff::EDIT_TOOLS.contains(&c.name.as_str()) =>
            {
                self.pending.insert(c.id.clone(), (c.clone(), event.turn));
                Vec::new()
            }
            EventBody::UserPrompt(_) => {
                self.pending
                    .retain(|_, (_, t)| super::still_pending(*t, event.turn));
                Vec::new()
            }
            EventBody::ToolResult(r) => {
                let Some((call, _)) = self.pending.remove(&r.tool_use_id) else {
                    return Vec::new();
                };
                if r.is_error || !is_file_change(&call, Some(r)) {
                    return Vec::new();
                }
                let mut changed = false;
                for d in diffs_for(&call, Some(r)) {
                    let path = normalize(&d.path);
                    changed |= self.changed.insert(path.clone());
                    for f in self.dirty.iter_mut().filter(|f| f.path == path) {
                        f.claude = true;
                    }
                }
                if changed {
                    vec![set(Self::NAME, &*self)]
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn every_command_is_built_with_the_overrides_and_its_own_flags() {
        let args = |sub: &[&str], filters: &[String]| -> (Vec<String>, Vec<(String, String)>) {
            let cmd = command_without(Path::new("/made-up"), sub, filters);
            let text = |s: &std::ffi::OsStr| s.to_string_lossy().into_owned();
            (
                cmd.get_args().map(text).collect(),
                cmd.get_envs()
                    .filter_map(|(k, v)| Some((text(k), text(v?))))
                    .collect(),
            )
        };
        let after = |sub: &[&str]| {
            let (all, _) = args(sub, &[]);
            let at = all.iter().position(|a| a == "/made-up").unwrap();
            all[at + 1..].join(" ")
        };
        assert_eq!(
            after(&["log", "-n", "1"]),
            "log --no-show-signature --no-ext-diff --no-textconv -n 1"
        );
        assert_eq!(
            after(&["show", "HEAD"]),
            "show --no-show-signature --no-ext-diff --no-textconv HEAD"
        );
        assert_eq!(after(&["diff"]), "diff --no-ext-diff --no-textconv");
        assert_eq!(
            after(&["status", "-z"]),
            "status --ignore-submodules=dirty -z"
        );
        assert_eq!(after(&["ls-files", "-z"]), "ls-files -z");
        let (all, env) = args(&["status"], &["a=b.c".to_string()]);
        // each override written out here, not read from the table it checks (the second
        // review of 2026-12-23: nine of them could be deleted with no test failing)
        let overrides: Vec<&str> = all
            .windows(2)
            .filter(|w| w[0] == "-c")
            .map(|w| w[1].as_str())
            .collect();
        assert_eq!(
            overrides,
            [
                "core.fsmonitor=false",
                "core.hooksPath=/dev/null",
                "log.showSignature=false",
                "diff.external=",
                "core.pager=cat",
                "core.sshCommand=false",
                "core.askPass=",
                "credential.helper=",
                "protocol.ext.allow=never",
                "core.alternateRefsCommand=",
                "uploadpack.packObjectsHook=",
            ]
        );
        // what the user's own environment may name is taken out of git's
        let cmd = command_without(Path::new("/made-up"), &["status"], &[]);
        for name in ["GIT_ASKPASS", "GIT_EXTERNAL_DIFF"] {
            assert!(
                cmd.get_envs().any(|(k, v)| k == name && v.is_none()),
                "{name} is removed"
            );
        }
        let has = |k: &str, v: &str| env.iter().any(|(key, value)| key == k && value == v);
        assert!(has("GIT_CONFIG_COUNT", "4"));
        assert!(has("GIT_CONFIG_KEY_0", "filter.a=b.c.clean") && has("GIT_CONFIG_VALUE_0", ""));
        assert!(has("GIT_CONFIG_KEY_2", "filter.a=b.c.process"));
        assert!(has("GIT_CONFIG_KEY_3", "filter.a=b.c.required"));
        assert!(has("GIT_CONFIG_VALUE_3", "false"));
        assert!(has("GIT_NO_LAZY_FETCH", "1") && has("GIT_TERMINAL_PROMPT", "0"));
        assert!(has("GIT_PAGER", "cat") && has("GIT_OPTIONAL_LOCKS", "0"));
    }

    #[test]
    fn a_git_too_old_to_read_the_config_is_named_in_the_pane() {
        // the second review of 2026-12-23: older than 2.26 the pane was empty, no word why
        for (line, version) in [
            ("git version 2.54.0 (Apple Git-157)\n", Some((2, 54))),
            ("git version 2.47.1.windows.2\n", Some((2, 47))),
            ("git version 2.25.1\n", Some((2, 25))),
            ("git version 1.8.3.1", Some((1, 8))),
            ("git version 2.26.0-rc1", Some((2, 26))),
            ("git version 3.0", Some((3, 0))),
            ("git version 2.9rc0", Some((2, 9))),
            ("not git", None),
            ("git version two", None),
            ("", None),
        ] {
            assert_eq!(version_of(line), version, "{line:?}");
        }
        assert_eq!(
            too_old_text((2, 25)).as_deref(),
            Some("git 2.25 is too old for the git pane (2.26 needed)")
        );
        assert_eq!(
            too_old_text((1, 99)).as_deref(),
            Some("git 1.99 is too old for the git pane (2.26 needed)")
        );
        assert_eq!(too_old_text((2, 26)), None);
        assert_eq!(too_old_text((3, 0)), None);
        // this machine's git is asked and is new enough: the tests of this file need it
        assert_eq!(too_old(Path::new(".")), None);
        // the pane's line: the reason when there is one, else that it is no repository
        let mut git = Git::default();
        let old = GitRead {
            error: too_old_text((2, 25)),
            ..GitRead::default()
        };
        git.apply_read(old);
        assert!(!git.ok);
        assert_eq!(
            git.error,
            "git 2.25 is too old for the git pane (2.26 needed)"
        );
        git.apply_read(GitRead::default());
        assert_eq!(git.error, "not a git repository");
    }

    #[test]
    fn the_repositorys_filters_are_named_and_the_users_own_are_not() {
        let listed = "local\0filter.one.clean\0local\0filter.one.smudge\0\
                      global\0filter.lfs.process\0worktree\0filter.a=b.c.process\0\
                      system\0filter.sys.clean\0";
        assert_eq!(filter_names(listed), ["a=b.c", "one"]);
        assert!(filter_names("").is_empty());
    }

    #[test]
    fn a_command_past_its_limit_is_killed() {
        // review STA-2: a hung git (a network mount, a huge repository) held the hub
        let mut slow = Command::new("sleep");
        slow.arg("5");
        let out = output_within(slow, std::time::Duration::from_millis(100));
        assert!(out.is_none(), "a hung git was not killed: {out:?}");
        let mut quick = Command::new("echo");
        quick.arg("hi");
        let (status, stdout) = output_within(quick, std::time::Duration::from_secs(60)).unwrap();
        assert!(status.success());
        assert_eq!(stdout, b"hi\n");
    }
}
