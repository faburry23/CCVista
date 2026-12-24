//! Everything CCVista reads, writes, deletes, listens on and sends: one table for
//! `docs/SECURITY.md` (generated from it; a test fails when it is stale), `ccvista audit`
//! (which prints it with the real paths) and PLAN section 11 (which points here). Review
//! SYS-24 = DOC-4, SYS-25, FOL-13 = DOC-5: three lists had drifted apart.
//!
//! In a path, `~/.claude` stands for Claude Code's folder and `<app dir>` for this app's;
//! `ccvista audit` puts the real ones in.

/// What CCVista does with a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Reads it.
    Read,
    /// Writes it.
    Write,
    /// Deletes it.
    Delete,
    /// Listens on it.
    Listen,
    /// Sends to it.
    Send,
}

impl Act {
    /// The word `ccvista audit` prints.
    pub fn word(self) -> &'static str {
        match self {
            Act::Read => "read",
            Act::Write => "write",
            Act::Delete => "delete",
            Act::Listen => "listen",
            Act::Send => "send",
        }
    }
}

/// One row: what, where, when, and what for.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    /// Read, write...
    pub act: Act,
    /// The path or address.
    pub path: &'static str,
    /// When (empty for a read: its "what" says when).
    pub when: &'static str,
    /// What it is, and why.
    pub what: &'static str,
}

const fn row(act: Act, path: &'static str, when: &'static str, what: &'static str) -> Row {
    Row {
        act,
        path,
        when,
        what,
    }
}

use Act::{Delete, Listen, Read, Send, Write};

/// The table.
pub const ROWS: &[Row] = &[
    row(
        Read,
        "`~/.claude/projects/<project>/<session-id>.jsonl`",
        "",
        "the session log Claude Code writes",
    ),
    row(
        Read,
        "`~/.claude/projects/<project>/<session-id>/tool-results/*.txt`",
        "",
        "large tool outputs Claude Code spilled to disk",
    ),
    row(
        Read,
        "`~/.claude/sessions/<pid>.json`",
        "",
        "whether a Claude Code process is live and what it is doing",
    ),
    row(
        Read,
        "`<app dir>/sessions/<session-id>.json`",
        "",
        "the hook's pointer files, about once a second: which log belongs to which session; then the log each one names, wherever the hook was told it is",
    ),
    row(
        Read,
        "`<app dir>/wake`",
        "",
        "only its modification time: the hook touched it, so read the live status now",
    ),
    row(
        Read,
        "`<app dir>/sessions/<session-id>.ended`",
        "",
        "its modification time and the process ids in it: the hook saw that session end in one of those processes, so that process's run of it is not running",
    ),
    row(
        Read,
        "`<app dir>/debug-log.on`",
        "",
        "at every start: only whether it exists",
    ),
    row(
        Read,
        "`<app dir>/debug-runs/<pid>.json`",
        "",
        "while the debug log is on, at start: the marks of earlier runs, to say which ended without quitting",
    ),
    row(
        Read,
        "`<app dir>/debug-logs/`",
        "",
        "while the debug log is on, at start: the files' names, times and sizes, to keep the newest within the limits, and the time on the last line of a run that never quit; `ccvista debug send` and Help → Save debug logs… copy them",
    ),
    row(
        Read,
        "`~/.claude/settings.json`",
        "",
        "the desktop app, at start and when you click its Help → … hook item, and `ccvista init` before adding the hook: only whether CCVista's hook is registered, and where. The app's Help → Turn on (or off) Claude Code's to-do tools… item: only whether `env` has `CLAUDE_CODE_ENABLE_TODO_TOOLS`",
    ),
    row(
        Read,
        "`<app dir>/panes/<id>/`",
        "",
        "your installed panes' files, served to the board under a strict Content-Security-Policy (step 8.1)",
    ),
    row(
        Read,
        "a settings file you name",
        "",
        "only `ccvista config import <file>` or the settings screen's Import…: the file you pick, nothing else",
    ),
    row(
        Read,
        "`<app dir>/rules.toml`",
        "",
        "your own risk rules (step 6.1), when the file exists; read again when it changes",
    ),
    row(
        Read,
        "the followed session's project folder, through `git`",
        "",
        "`git status` and `git log`, read-only, for the branch, the changed files and the last commits the board shows, and before them the names of the content filters in the repository's git config (run so that git starts no program that config names: its file-system monitor, hooks, filters and signature checker are turned off, a submodule's uncommitted changes are not looked for, and a partial clone's missing objects are not fetched); nothing when the folder is no git repository",
    ),
    row(
        Read,
        "the session's project folder",
        "",
        "only while a files pane is open: the list of its files (git's list, or a walk that skips hidden and build folders) and the text of the file you select, at most 512 KB; never a file outside the folder, also through a link; never one under Claude Code's or CCVista's own folder, nor Claude Code's `~/.claude.json`; and never a hidden file of your home folder (`~/.netrc`, `~/.npmrc`, `~/.zsh_history`) nor one in a hidden folder of it (`~/.ssh`, `~/.aws`, `~/.config`), nor one in an application data folder of it (macOS: `~/Library/Application Support`, `Keychains`, `Cookies`, `Mail`, `Messages`, `Containers`, `Group Containers`; Windows: `~/AppData` except `AppData\\Local\\Temp`), also when the session runs in that folder",
    ),
    row(
        Read,
        "a background task's output file, as Claude Code named it in the log (or the archive's copy)",
        "",
        "while that task is open in the tasks pane: its last 40 lines, read from its last 256 KB once a second; and, while recording is on, every 5 s when it grew, to copy it into the archive (only files whose name ends in `.output`)",
    ),
    row(
        Read,
        "a previous version's folder under `~/.claude`",
        "",
        "only when you run the import command for it and say yes: its archived sessions, notes, bookmarks, layouts and keys",
    ),
    row(
        Write,
        "`~/.claude/settings.json`",
        "only when you say yes to the app's Help → Install hook… (or Update hook…, Remove hook…) or run `ccvista init` and answer `y` or `yes` (`ccvista init --yes` does not ask)",
        "the hook registration (added, moved to this app, or taken out; your own hooks and settings stay, in their order; a link to the file stays a link, and the file keeps its permissions)",
    ),
    row(
        Write,
        "`~/.claude/settings.json`",
        "only when you say yes to the app's Help → Turn on Claude Code's to-do tools… (or Turn off…)",
        "one line in `env`, `\"CLAUDE_CODE_ENABLE_TODO_TOOLS\": \"1\"`, added or taken out; shown before it is written; a value you set yourself, or a file or `env` of another shape, is left as it is and said so",
    ),
    row(
        Write,
        "`~/.claude/.settings.json.<pid>.tmp`",
        "for a moment, while settings.json is written",
        "the new file before it replaces the old one; removed if the write fails",
    ),
    row(
        Read,
        "the machine's host name (the `hostname` program, run once per export)",
        "when an export is made with secrets redacted (the board, the HTTP API, `ccvista export --redact`)",
        "so your user name and host name can be replaced in the text. The other programs CCVista runs: read-only `git` commands; `ditto` (macOS) to zip the debug logs for `ccvista debug send`; your system's opener for `ccvista panes dev`; `tailscale` only with `--tailscale`. Never `claude`",
    ),
    row(
        Write,
        "`<app dir>/rules.toml`",
        "only when you press Settings → Advanced → Edit rules… and there is none",
        "a template: every built-in rule named, as comments, and two example rules, commented out; never over your file",
    ),
    row(
        Write,
        "`<app dir>/ccvista.sqlite` (and SQLite's own `ccvista.sqlite-wal`, `ccvista.sqlite-shm` beside it)",
        "while the app or `ccvista serve` runs; also the hook (to copy notes into a new session) and the commands that search or list (`sessions`, `grep`…), which bring the index up to date; `ccvista reindex` (the index, rebuilt), `ccvista clean` (the rows of the archived sessions it removes) and `ccvista import-ccview` (what it brings in); `ccvista config import` (your settings and layouts); and `ccvista panes remove <id>` (that pane's settings)",
        "your settings, layouts, notes and bookmarks; and, while recording is on, the index used for search and statistics",
    ),
    row(
        Write,
        "`~/Library/Application Support/ccboard/` (macOS; the platform's data folder elsewhere)",
        "once, at the first start that finds the data this app kept under its old name, ccboard, and only when CCVista's own folder is empty and ccboard is not running",
        "renamed to `<app dir>`, with the database and the panes' install records inside; never when `$CCVISTA_DIR` is set",
    ),
    row(
        Write,
        "`<app dir>/archive/<session-id>.jsonl` and `<app dir>/archive/<session-id>/tool-results/`",
        "while recording is on",
        "copies of the session logs",
    ),
    row(
        Write,
        "`<app dir>/archive/<session-id>.meta.json`",
        "while recording is on, after each copy",
        "the session's id, folder, title, Claude Code version, times, turns, the original log's path and the archived size",
    ),
    row(
        Write,
        "`<app dir>/archive/<session-id>.lock`",
        "while recording is on",
        "an empty file one process holds locked, so only one records a session (`ccvista clean` removes one nobody holds)",
    ),
    row(
        Write,
        "`<app dir>/owner.lock`",
        "when the app, `ccvista serve` or `ccvista panes dev` starts (`serve --no-record`: when a session is deleted from its board); never removed",
        "an empty file the first of them holds locked for as long as it runs: that one records, applies the retention, deletes and posts to the webhook; one started beside it only follows and shows, until the first ends",
    ),
    row(
        Write,
        "`<app dir>/archive/<session-id>.keep`",
        "when you keep a session in the sessions screen; removed when you stop keeping it",
        "an empty file: the retention never removes that session",
    ),
    row(
        Write,
        "`<app dir>/archive/<session-id>/tasks/`",
        "while recording is on, every 5 s",
        "copies of the background tasks' `.output` files the log names, when they grew",
    ),
    row(
        Write,
        "`<app dir>/diffs/<session-id>-<path>-turn<N>.diff` or `…-session.diff`",
        "only when you pick a diff from Ctrl+O on a change (the path with `/`, `\\` and `:` as `_`; written again each time)",
        "a file's diff over a turn or the session, rebuilt from the log, for your editor to open",
    ),
    row(
        Write,
        "`<app dir>/sessions/<session-id>.json`",
        "when the hook runs at a session's start, or at its next turn when it has none (a session started before the hook; never rewritten then); the app removes one whose log is gone once it is a day old",
        "which log belongs to the live session",
    ),
    row(
        Write,
        "`<app dir>/sessions/<session-id>.ended`",
        "when the hook runs at a session's end (`/exit`, `/clear`, logout); removed when that session resumes, with its pointer, or once it is a week old",
        "the time the session ended, and the ids of the processes above the hook (numbers only; one is the Claude Code process that ended)",
    ),
    row(
        Write,
        "`<app dir>/wake`",
        "when the hook runs",
        "touched so the board refreshes at once",
    ),
    row(
        Write,
        "`<app dir>/debug-logs/<start time>-<pid>.log` (the app, `serve`) and `<app dir>/debug-logs/commands.log` (the other commands)",
        "only when `CCVISTA_DEBUG=1`, or Help → Debug log is ticked (or `ccvista debug on`); at each start, runs older than 7 days and then the oldest beyond 50 MB are deleted (Settings → Keep debug logs), never the current one; `commands.log` keeps its last 1 MB",
        "debug messages: ids, paths, counts and errors, never session content; at start the build's version and commit and the machine (system, processor, cores, memory); a crash's panic and backtrace",
    ),
    row(
        Write,
        "`<app dir>/debug-runs/<pid>.json`",
        "the desktop app and `ccvista serve`, while the debug log is on: at start, removed at a clean quit; an earlier run's is removed once reported",
        "this run's process id, start time, version, commit and command",
    ),
    row(
        Write,
        "`<app dir>/debug-log.on`",
        "when you tick the app's Help → Debug log, or run `ccvista debug on` (removed when you untick it, or `ccvista debug off`)",
        "turns the debug log on at the next start",
    ),
    row(
        Write,
        "`~/Desktop/ccvista-debug-<time>.zip` (a folder elsewhere than macOS), or where you choose",
        "only `ccvista debug send` (the Desktop) or the app's Help → Save debug logs… (the place chosen in its dialog; on macOS made first in the system's temporary folder, removed once zipped)",
        "a copy of the debug logs and the run marks, to send with a report; never the archive nor anything under `~/.claude`",
    ),
    row(
        Write,
        "`<app dir>/server.json`",
        "while a server runs (removed when it stops)",
        "its port and process id, for `ccvista audit`",
    ),
    row(
        Write,
        "`<app dir>/panes/<id>/` and its `ccvista-install.json`",
        "`ccvista panes install`",
        "a copy of the pane's folder, and the permissions you accepted for it",
    ),
    row(
        Write,
        "the file you name (or `ccvista-<time>-<id>.<format>` in the current folder) and `<that file>.redact.txt`",
        "`ccvista export`",
        "the export; with `--redact`, also the report of what was replaced (never the secrets)",
    ),
    row(
        Write,
        "a file you name",
        "`ccvista config export <file>` or the settings screen's Export…; `ccvista measure --log <file>`",
        "your settings and layouts; or CPU and memory samples (numbers only)",
    ),
    row(
        Write,
        "`~/Library/Application Support/com.felipeburry.ccvista/.window-state.json` (macOS; the platform's config folder elsewhere)",
        "desktop app, when it quits",
        "the window's position and size",
    ),
    row(
        Write,
        "`~/Library/WebKit/com.felipeburry.ccvista/` (macOS)",
        "desktop app, by the system's web view",
        "the system web view's own caches; the board keeps only the server's token for the open window there (session storage, gone when the window closes)",
    ),
    row(
        Write,
        "`~/Library/LaunchAgents/CCVista.plist` (macOS; the platform's equivalent elsewhere)",
        "desktop app, only while \"Launch at login\" is on (off unless you turn it on; removed when you turn it off)",
        "starts the app when you log in",
    ),
    row(
        Delete,
        "`<app dir>/archive/<session-id>…` (old archived sessions), their rows in the database and their `<app dir>/diffs/<session-id>-…` files",
        "while recording is on: about two minutes after the app or `ccvista serve` starts, then once an hour; or `ccvista clean --archive-days N --archive-max-mb N`",
        "CCVista's own copies past \"Keep the archive\" (90 days and 2,000 MB by default; 0 for no limit), oldest first; never Claude Code's logs, never one used in the last 24 hours, being recorded or kept, never your notes and bookmarks",
    ),
    row(
        Delete,
        "`<app dir>/archive/<session-id>…`, its `<app dir>/diffs/<session-id>-…` files and its rows in the database; with your choice, its notes and bookmarks",
        "only when you delete it in the sessions screen",
        "one archived session (kept or not; never one running, followed by a board or being recorded); then the database is compacted (`VACUUM`)",
    ),
    row(
        Delete,
        "`<app dir>/panes/<id>/`",
        "`ccvista panes remove <id>`",
        "an installed pane; its settings (`pane:<id>` in the database's settings) are deleted with it",
    ),
    row(
        Delete,
        "its own temporary and lock files",
        "when they are done with",
        "nothing of yours",
    ),
    row(
        Listen,
        "`127.0.0.1:<random port>`",
        "while the app or `ccvista serve` runs",
        "the local server the board connects to: a token and an Origin check on every connection; `/api/health` (the version) and `/panes/<id>/…` (your installed panes' own files, with `Access-Control-Allow-Origin: *`) need no token, and nothing from a session is served there",
    ),
    row(
        Listen,
        "`tailscale serve` on your tailnet",
        "only `ccvista serve --tailscale`",
        "the same server for your own devices, behind your Tailscale login (`--allow LOGIN` limits which)",
    ),
    row(
        Send,
        "the webhook URL you set (`webhook_url`)",
        "only when you set one",
        "`{\"event\", \"session\", \"turn\", \"state\", \"kind\"}` for approval, question, finished, finding, idle and task; posted by the server, never by the core",
    ),
];

fn table(act: Act, with_when: bool) -> Vec<String> {
    let mut out = if with_when {
        vec![
            "| Path | When | What |".to_string(),
            "|---|---|---|".to_string(),
        ]
    } else {
        vec!["| Path | What |".to_string(), "|---|---|".to_string()]
    };
    for r in ROWS.iter().filter(|r| r.act == act) {
        out.push(if with_when {
            format!("| {} | {} | {} |", r.path, r.when, r.what)
        } else {
            format!("| {} | {} |", r.path, r.what)
        });
    }
    out
}

/// The generated part of `docs/SECURITY.md`: what it reads, writes and deletes.
pub fn markdown() -> String {
    let mut out = vec!["## What it reads".to_string(), String::new()];
    out.extend(table(Act::Read, false));
    out.extend([
        String::new(),
        "If `CLAUDE_CONFIG_DIR` is set, CCVista reads under that folder instead of `~/.claude`."
            .into(),
        String::new(),
        "## What it writes".into(),
        String::new(),
    ]);
    out.extend(table(Act::Write, true));
    out.extend([
        String::new(),
        "`<app dir>` is `~/Library/Application Support/ccvista` on macOS, the platform's data"
            .into(),
        "directory on Linux and Windows, `$CCVISTA_DIR` when that is set, or, with no home".into(),
        "folder at all, `ccvista-<your user name>` in the system's temp folder (never Claude"
            .into(),
        "Code's). When CCVista makes that folder it makes it for your user only (mode 0700 on"
            .into(),
        "macOS and Linux); one already there keeps the mode it has. Nothing else is written."
            .into(),
        String::new(),
        "## What it deletes".into(),
        String::new(),
    ]);
    out.extend(table(Act::Delete, true));
    out.join("\n") + "\n"
}

/// A row's path with the real folders: `~/.claude` → `claude`, `<app dir>` → `app`.
pub fn resolve(path: &str, claude: &str, app: &str) -> String {
    path.replace('`', "")
        .replace("~/.claude", claude)
        .replace("<app dir>", app)
}
