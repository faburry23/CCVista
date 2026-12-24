# Security

CCVista watches Claude Code by reading the files Claude Code already writes. This page
lists everything it reads, writes and listens on, and what it never does. `ccvista audit`
prints the same list with the real paths on your machine and the port in use.

<!-- generated from crates/core/src/footprint.rs (`ccvista audit` prints the same rows); edit it there, then: CCVISTA_UPDATE_EXPECTED=1 cargo test -p ccvista-core --test footprint -->
## What it reads

| Path | What |
|---|---|
| `~/.claude/projects/<project>/<session-id>.jsonl` | the session log Claude Code writes |
| `~/.claude/projects/<project>/<session-id>/tool-results/*.txt` | large tool outputs Claude Code spilled to disk |
| `~/.claude/sessions/<pid>.json` | whether a Claude Code process is live and what it is doing |
| `<app dir>/sessions/<session-id>.json` | the hook's pointer files, about once a second: which log belongs to which session; then the log each one names, wherever the hook was told it is |
| `<app dir>/wake` | only its modification time: the hook touched it, so read the live status now |
| `<app dir>/sessions/<session-id>.ended` | its modification time and the process ids in it: the hook saw that session end in one of those processes, so that process's run of it is not running |
| `<app dir>/debug-log.on` | at every start: only whether it exists |
| `<app dir>/debug-runs/<pid>.json` | while the debug log is on, at start: the marks of earlier runs, to say which ended without quitting |
| `<app dir>/debug-logs/` | while the debug log is on, at start: the files' names, times and sizes, to keep the newest within the limits, and the time on the last line of a run that never quit; `ccvista debug send` and Help → Save debug logs… copy them |
| `~/.claude/settings.json` | the desktop app, at start and when you click its Help → … hook item, and `ccvista init` before adding the hook: only whether CCVista's hook is registered, and where. The app's Help → Turn on (or off) Claude Code's to-do tools… item: only whether `env` has `CLAUDE_CODE_ENABLE_TODO_TOOLS` |
| `<app dir>/panes/<id>/` | your installed panes' files, served to the board under a strict Content-Security-Policy (step 8.1) |
| a settings file you name | only `ccvista config import <file>` or the settings screen's Import…: the file you pick, nothing else |
| `<app dir>/rules.toml` | your own risk rules (step 6.1), when the file exists; read again when it changes |
| the followed session's project folder, through `git` | `git status` and `git log`, read-only, for the branch, the changed files and the last commits the board shows, and before them the names of the content filters in the repository's git config (run so that git starts no program that config names: its file-system monitor, hooks, filters and signature checker are turned off, a submodule's uncommitted changes are not looked for, and a partial clone's missing objects are not fetched); nothing when the folder is no git repository |
| the session's project folder | only while a files pane is open: the list of its files (git's list, or a walk that skips hidden and build folders) and the text of the file you select, at most 512 KB; never a file outside the folder, also through a link; never one under Claude Code's or CCVista's own folder, nor Claude Code's `~/.claude.json`; and never a hidden file of your home folder (`~/.netrc`, `~/.npmrc`, `~/.zsh_history`) nor one in a hidden folder of it (`~/.ssh`, `~/.aws`, `~/.config`), nor one in an application data folder of it (macOS: `~/Library/Application Support`, `Keychains`, `Cookies`, `Mail`, `Messages`, `Containers`, `Group Containers`; Windows: `~/AppData` except `AppData\Local\Temp`), also when the session runs in that folder |
| a background task's output file, as Claude Code named it in the log (or the archive's copy) | while that task is open in the tasks pane: its last 40 lines, read from its last 256 KB once a second; and, while recording is on, every 5 s when it grew, to copy it into the archive (only files whose name ends in `.output`) |
| a previous version's folder under `~/.claude` | only when you run the import command for it and say yes: its archived sessions, notes, bookmarks, layouts and keys |
| the machine's host name (the `hostname` program, run once per export) | so your user name and host name can be replaced in the text. The other programs CCVista runs: read-only `git` commands; `ditto` (macOS) to zip the debug logs for `ccvista debug send`; your system's opener for `ccvista panes dev`; `tailscale` only with `--tailscale`. Never `claude` |

If `CLAUDE_CONFIG_DIR` is set, CCVista reads under that folder instead of `~/.claude`.

## What it writes

| Path | When | What |
|---|---|---|
| `~/.claude/settings.json` | only when you say yes to the app's Help → Install hook… (or Update hook…, Remove hook…) or run `ccvista init` and answer `y` or `yes` (`ccvista init --yes` does not ask) | the hook registration (added, moved to this app, or taken out; your own hooks and settings stay, in their order; a link to the file stays a link, and the file keeps its permissions) |
| `~/.claude/settings.json` | only when you say yes to the app's Help → Turn on Claude Code's to-do tools… (or Turn off…) | one line in `env`, `"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"`, added or taken out; shown before it is written; a value you set yourself, or a file or `env` of another shape, is left as it is and said so |
| `~/.claude/.settings.json.<pid>.tmp` | for a moment, while settings.json is written | the new file before it replaces the old one; removed if the write fails |
| `<app dir>/rules.toml` | only when you press Settings → Advanced → Edit rules… and there is none | a template: every built-in rule named, as comments, and two example rules, commented out; never over your file |
| `<app dir>/ccvista.sqlite` (and SQLite's own `ccvista.sqlite-wal`, `ccvista.sqlite-shm` beside it) | while the app or `ccvista serve` runs; also the hook (to copy notes into a new session) and the commands that search or list (`sessions`, `grep`…), which bring the index up to date; `ccvista reindex` (the index, rebuilt), `ccvista clean` (the rows of the archived sessions it removes) and `ccvista import-ccview` (what it brings in); `ccvista config import` (your settings and layouts); and `ccvista panes remove <id>` (that pane's settings) | your settings, layouts, notes and bookmarks; and, while recording is on, the index used for search and statistics |
| `~/Library/Application Support/ccboard/` (macOS; the platform's data folder elsewhere) | once, at the first start that finds the data this app kept under its old name, ccboard, and only when CCVista's own folder is empty and ccboard is not running | renamed to `<app dir>`, with the database and the panes' install records inside; never when `$CCVISTA_DIR` is set |
| `<app dir>/archive/<session-id>.jsonl` and `<app dir>/archive/<session-id>/tool-results/` | while recording is on | copies of the session logs |
| `<app dir>/archive/<session-id>.meta.json` | while recording is on, after each copy | the session's id, folder, title, Claude Code version, times, turns, the original log's path and the archived size |
| `<app dir>/archive/<session-id>.lock` | while recording is on | an empty file one process holds locked, so only one records a session (`ccvista clean` removes one nobody holds) |
| `<app dir>/owner.lock` | when the app, `ccvista serve` or `ccvista panes dev` starts (`serve --no-record`: when a session is deleted from its board); never removed | an empty file the first of them holds locked for as long as it runs: that one records, applies the retention, deletes and posts to the webhook; one started beside it only follows and shows, until the first ends |
| `<app dir>/archive/<session-id>.keep` | when you keep a session in the sessions screen; removed when you stop keeping it | an empty file: the retention never removes that session |
| `<app dir>/archive/<session-id>/tasks/` | while recording is on, every 5 s | copies of the background tasks' `.output` files the log names, when they grew |
| `<app dir>/diffs/<session-id>-<path>-turn<N>.diff` or `…-session.diff` | only when you pick a diff from Ctrl+O on a change (the path with `/`, `\` and `:` as `_`; written again each time) | a file's diff over a turn or the session, rebuilt from the log, for your editor to open |
| `<app dir>/sessions/<session-id>.json` | when the hook runs at a session's start, or at its next turn when it has none (a session started before the hook; never rewritten then); the app removes one whose log is gone once it is a day old | which log belongs to the live session |
| `<app dir>/sessions/<session-id>.ended` | when the hook runs at a session's end (`/exit`, `/clear`, logout); removed when that session resumes, with its pointer, or once it is a week old | the time the session ended, and the ids of the processes above the hook (numbers only; one is the Claude Code process that ended) |
| `<app dir>/wake` | when the hook runs | touched so the board refreshes at once |
| `<app dir>/debug-logs/<start time>-<pid>.log` (the app, `serve`) and `<app dir>/debug-logs/commands.log` (the other commands) | only when `CCVISTA_DEBUG=1`, or Help → Debug log is ticked (or `ccvista debug on`); at each start, runs older than 7 days and then the oldest beyond 50 MB are deleted (Settings → Keep debug logs), never the current one; `commands.log` keeps its last 1 MB | debug messages: ids, paths, counts and errors, never session content; at start the build's version and commit and the machine (system, processor, cores, memory); a crash's panic and backtrace |
| `<app dir>/debug-runs/<pid>.json` | the desktop app and `ccvista serve`, while the debug log is on: at start, removed at a clean quit; an earlier run's is removed once reported | this run's process id, start time, version, commit and command |
| `<app dir>/debug-log.on` | when you tick the app's Help → Debug log, or run `ccvista debug on` (removed when you untick it, or `ccvista debug off`) | turns the debug log on at the next start |
| `~/Desktop/ccvista-debug-<time>.zip` (a folder elsewhere than macOS), or where you choose | only `ccvista debug send` (the Desktop) or the app's Help → Save debug logs… (the place chosen in its dialog; on macOS made first in the system's temporary folder, removed once zipped) | a copy of the debug logs and the run marks, to send with a report; never the archive nor anything under `~/.claude` |
| `<app dir>/server.json` | while a server runs (removed when it stops) | its port and process id, for `ccvista audit` |
| `<app dir>/panes/<id>/` and its `ccvista-install.json` | `ccvista panes install` | a copy of the pane's folder, and the permissions you accepted for it |
| the file you name (or `ccvista-<time>-<id>.<format>` in the current folder) and `<that file>.redact.txt` | `ccvista export` | the export; with `--redact`, also the report of what was replaced (never the secrets) |
| a file you name | `ccvista config export <file>` or the settings screen's Export…; `ccvista measure --log <file>` | your settings and layouts; or CPU and memory samples (numbers only) |
| `~/Library/Application Support/com.felipeburry.ccvista/.window-state.json` (macOS; the platform's config folder elsewhere) | desktop app, when it quits | the window's position and size |
| `~/Library/WebKit/com.felipeburry.ccvista/` (macOS) | desktop app, by the system's web view | the system web view's own caches; the board keeps only the server's token for the open window there (session storage, gone when the window closes) |
| `~/Library/LaunchAgents/CCVista.plist` (macOS; the platform's equivalent elsewhere) | desktop app, only while "Launch at login" is on (off unless you turn it on; removed when you turn it off) | starts the app when you log in |

`<app dir>` is `~/Library/Application Support/ccvista` on macOS, the platform's data
directory on Linux and Windows, `$CCVISTA_DIR` when that is set, or, with no home
folder at all, `ccvista-<your user name>` in the system's temp folder (never Claude
Code's). When CCVista makes that folder it makes it for your user only (mode 0700 on
macOS and Linux); one already there keeps the mode it has. Nothing else is written.

## What it deletes

| Path | When | What |
|---|---|---|
| `<app dir>/archive/<session-id>…` (old archived sessions), their rows in the database and their `<app dir>/diffs/<session-id>-…` files | while recording is on: about two minutes after the app or `ccvista serve` starts, then once an hour; or `ccvista clean --archive-days N --archive-max-mb N` | CCVista's own copies past "Keep the archive" (90 days and 2,000 MB by default; 0 for no limit), oldest first; never Claude Code's logs, never one used in the last 24 hours, being recorded or kept, never your notes and bookmarks |
| `<app dir>/archive/<session-id>…`, its `<app dir>/diffs/<session-id>-…` files and its rows in the database; with your choice, its notes and bookmarks | only when you delete it in the sessions screen | one archived session (kept or not; never one running, followed by a board or being recorded); then the database is compacted (`VACUUM`) |
| `<app dir>/panes/<id>/` | `ccvista panes remove <id>` | an installed pane; its settings (`pane:<id>` in the database's settings) are deleted with it |
| its own temporary and lock files | when they are done with | nothing of yours |
<!-- end of the generated part -->

Two more things about the data folder. `owner.lock` is empty, made 0600 on macOS and
Linux, and never removed. With no home folder, when `ccvista-<your user name>` in the
temp folder is already there as a link or belongs to another user, CCVista uses no data
folder, saves nothing and says so on stderr: set `CCVISTA_DIR` (macOS and Linux). To
learn its own user id for that check it makes and removes one empty file,
`.ccvista-owner-<pid>-<n>`, in the temp folder; the table above has no row for it.

## What it listens on

- `127.0.0.1` on a random free port: the local server the board connects to. Every
  WebSocket connection must present a random token created at start. Requests whose
  `Origin` does not match their `Host` are refused. So is, on every route, a request
  whose `Host` does not name this server: `127.0.0.1`, `localhost` or `[::1]` at any
  port (the port in `Host` is the one your browser asked for, which differs behind a
  forwarded port: `ssh -L 9000:127.0.0.1:<port>`), with `--tailscale` this machine's
  tailnet name, which `ccvista serve` reads from Tailscale before it starts, or a host
  given with `ccvista serve --allow-host NAME` (`NAME` at any port, `NAME:PORT` at that
  one only). A page on another name that resolves to this machine (DNS rebinding) is
  therefore not served. The headers a proxy adds are not trusted for this, and
  `X-Forwarded-Host` is believed for the `Origin` check only when it is one of those
  added names (the tailnet name or an allowed host). (Not run against a real `tailscale
  serve`.)
  The token gives full control of CCVista's own data, not only reading: whoever has it
  can read your sessions, change the settings (the webhook address among them), delete
  archived sessions and export.
  Two paths need no token: `/api/health`
  (the version) and `/panes/<id>/…`, your installed panes' own files, served with
  `Access-Control-Allow-Origin: *` because a sandboxed pane loads its scripts from an opaque
  origin. Nothing from a session is ever served there: a pane gets the session only through
  the board, inside its sandbox. A pane's install record (`ccvista-install.json`) is
  never served, under any spelling of its name. While `ccvista panes dev` runs, the same
  path also serves the files of the folder being written.
  What a pane gets through the board: every pane, whatever its manifest lists, can read
  the session shown in its place on the board; a pane you allowed the database at
  install can read all of it, with read-only SQL (docs/USER_PANES.md): the settings
  table too, the webhook address with it (left as it is until after v1). One answer is
  at most 8 MiB as the JSON it is sent as, a pane's statement builds or reads no value
  over 1 MiB, has 64 columns, 8 KiB, 680 steps of SQLite's program and ten `LIKE` or `GLOB` (each pattern 100 bytes)
  at most, and eight pane queries run at once, four of one pane at most (one more is answered
  "busy"), so a pane that keeps its queries running leaves the other panes theirs. The 5 s a
  query may take are asked between the steps of SQLite's program, not inside one
  function call: these limits bound a call, they do not stop one. `instr`, `replace`
  and the trims, which SQLite runs in time that grows with the square of their
  arguments' length, are replaced on a pane's connection by ones that do not.
  A pane installed with `network: none` can fetch nothing; that does not stop a pane in
  a browser tab from navigating its own frame to another page (the board then stops
  talking to it; docs/USER_PANES.md, "What the page may do").
  A pane's files are served with `sandbox allow-scripts` in their policy, as the board's
  frame has it: a pane's page opened by itself, in a tab, does not run in the server's
  own origin either. In the desktop app the board's page is served with
  `Content-Security-Policy: frame-src 'self'`, so a pane's frame loads only the server's
  own pages there; that the app's webview holds a frame's own navigation to it was not
  run (issues.md 22). The board in a browser tab (`ccvista serve`, `ccvista panes dev`,
  Help → Open the board in your browser) has no such rule: its web page pane frames
  other sites.
  The token is never shown in the address bar. Settings → "Copy the board's address with
  its token" puts the address with the token on your clipboard when you ask for it: anyone
  who has it, on this Mac, can read your sessions until CCVista next starts.
- With `--tailscale` only: `tailscale serve` on top of the local server, so devices on
  your own tailnet can open the board. Requests must carry a Tailscale login, and
  `--allow LOGIN` limits which logins are accepted.

## What it sends

- Only when you set a webhook URL in the settings (`webhook_url`): the server posts
  `{"event", "session", "turn", "state", "kind"}` to it for the notification events
  (approval, question, finished, finding, idle, task, budget, compaction). Nothing else of the session; the session field
  is the session's id. The posts come from the server (`ccvista-serve`), never from the
  core. A redirect is not followed: the post goes to the address you set and no other.
- Only when you click Settings → Send a test: one post of
  `{"event":"test","session":"","turn":0,"state":"test","kind":null}` to the address in
  the box.

- The board itself asks no other site for anything: a link opens in your browser only
  when you click it, and an image named in a message is shown as its address, not loaded.
  The Web page pane loads the address you type, in a view of its own.

## What never happens

- CCVista never sends input to Claude Code, never runs `claude`, and never controls it.
- The files pane previews files of a session's folder only, and never one under Claude
  Code's folder or CCVista's data folder, nor Claude Code's `~/.claude.json`. Wherever
  the session was started (your home folder, a folder above it, or a hidden folder
  itself), it never previews a hidden file of your home folder (`~/.netrc`, `~/.npmrc`,
  `~/.zsh_history`), a file in a hidden folder of it (`~/.ssh`, `~/.aws`, `~/.config`),
  nor a file in an application data folder of it: on macOS `~/Library/Application
  Support`, `Keychains`, `Cookies`, `Mail`, `Messages`, `Containers` and `Group
  Containers`; on Windows `~/AppData`, except `AppData\Local\Temp`. The names are
  listed; the text is not read. So a session started in `~/.config/nvim` previews
  nothing. A project's own hidden files (`.env`, `.github`) are previewed. On macOS and
  Linux the folders never previewed are recognised by what they are (device and inode),
  not only by their path, so a second path to the same folder, such as
  `/System/Volumes/Data/…` on macOS, is refused too. The Windows rule was not run on
  Windows.
- It never reads `~/.claude/.credentials*`, any keychain, or any environment variable
  ending in `_API_KEY`.
- The core library contains no network code. CI fails if it ever depends on an HTTP or
  WebSocket library.
- Git commands are read-only: `rev-parse`, `status`, `log`, `ls-files` and a read of
  the repository's git config, run so that git does not refresh its index. A
  repository's own config never makes CCVista run a program it names: its file-system
  monitor, hooks, signature checker, external diff, text converters, pager and the
  content filters defined in the repository's config (and the files it includes) are
  turned off, a submodule's uncommitted changes are not looked for, and a partial
  clone's missing objects are not fetched. What git may still run: the filters in your
  own global or system config (git-lfs, for one), unless the repository's config
  defines a filter of the same name (`git lfs install --local`): that name is turned
  off. With a git older than 2.26 CCVista cannot read the repository's config: it then
  runs neither `status` nor `log` there, and the git pane says "git 2.25 is too old for the
  git pane (2.26 needed)". Above that, CCVista does not check git's version: a git too
  old to know `GIT_NO_LAZY_FETCH` still fetches a partial clone's missing objects, and
  one too old to know `GIT_CONFIG_COUNT` (2.26 to 2.30) still runs the repository's
  filters.
- Notifications and webhooks carry the state (for example "needs approval") and the pane
  name, never the content of the session. A system notification's title also names the
  folder the session works in (its name, never its path); the webhook's post does not.
- Exports from the board and the HTTP API redact secrets by default; `ccvista export`, which writes a file on this machine, redacts with `--redact` (docs/EXPORT.md). Review an export before sharing it: redaction is best-effort.
