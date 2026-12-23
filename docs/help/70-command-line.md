# The command line

`ccboard` works without the board too. `ccboard <command> --help` says more about each.

- `status`: Claude's state in one line; the exit code is the state (0 working, 1 your
  turn, 2 needs approval, 3 needs input, 4 not running, 5 no session, 6 an error).
- `sessions`: the archived sessions; "kept" marks one the retention never removes (kept, or its folder kept).
- `grep`: search every archived session (commands, files, prompts, answers, notes).
- `stats`: per day and project: turns, cost, working and waiting time, failures, tests.
- `history`: the earlier sessions that changed a file.
- `approvals`: the commands you approved by hand, and the allow rules to paste.
- `export`: a session as Markdown, HTML, JSON or a review.
- `clean`: remove stale lock files, and old archived sessions when asked (`--dry-run`
  shows what would go). `--archive-days` leaves a running session, and says so when a
  ccboard is running on the data folder (that one applies the retention itself).
- `serve`: serve the board on this machine (and, with `--tailscale`, your tailnet; when
  `tailscale serve` ends at once, `serve` stops with an error before it prints an
  address). `serve --allow-host NAME` also answers requests that name that host: use it
  for a reverse proxy or tunnel of your own, or a container (`host.docker.internal`).
  `NAME` counts at any port; `NAME:PORT` only at that one. A forwarded local port (`ssh
  -L 9000:127.0.0.1:<port>`) needs no flag. Beside the app (or another `serve`) on the
  same data folder it prints a note: the first one started records, applies the
  retention and deletes; this one shows the sessions and takes over by itself when that
  one quits.
- `reindex`: rebuild the database from the archive.
- `query`: a read-only SQL query on the database (1,000 rows and an answer of 8 MiB as
  JSON at most; one text value is cut at 1 MiB, and a statement that builds a value over
  16 MiB fails with "string or blob too big").
- `ps`: the ccboard processes running on this machine; `ps --kill` stops them, or
  only the ids you name (it asks each to stop, waits, then kills only the ones it listed
  that still run).
- `hook`: what Claude Code runs on its events; `init` registers it (and asks first;
  `init --yes` adds it without asking, for a script).
- `audit`: everything ccboard reads, writes and listens on, with the real paths.
- `panes`: install, list and remove your own panes; `panes dev` while you write one.
- `config`: `config export <file>` writes your settings and saved layouts to a file,
  `config import <file>` merges one back (it shows the changes and asks).
- `measure`: CPU and memory of every ccboard process and Claude Code for a while.
- `debug`: `debug on` / `debug off` turns the debug log on or off from the next start,
  `debug send` gathers it into a zip on the Desktop (Troubleshooting).

`ccboard --help` lists them, except `hook` and `measure` (Claude Code runs the first, the
second is a developer's tool: both work, and `ccboard hook --help` answers), and with
`import-ccview`, which imports an earlier tool's archive. Before it asks, it says how many of the sessions it would bring in are
older than the days the archive is kept ("2 of them are older than 90 days: they are
marked to keep, so the retention leaves them."): those get the same mark as Keep in the
Sessions screen (🔒), so the retention does not remove them; Unkeep there takes it off.
When what it would bring in is larger than the archive's size limit it says that too,
before it asks: the kept ones do not count toward the limit, and of the others the
retention removes the oldest. A file there whose name is not a session's id is skipped,
and counted ("1 log is skipped: its name is not a session's id.").

Where a command asks `[y/N]` (`init`, `import-ccview`, `config import`, `panes install`),
`y`, `Y` or `yes` says yes and anything else says no; `--yes` on each skips the question.

A value a command does not know (`stats --format`, `grep --in`, `export --format`,
`export --only`) is an error that names the ones it knows.

## With only the desktop app

The command is inside the app. In Terminal, on macOS:
```
/Applications/ccboard.app/Contents/MacOS/ccboard serve
```
prints an address with its token: open it in a browser on this Mac. To open the board from
your other devices on your own tailnet (Tailscale installed and logged in here):
```
/Applications/ccboard.app/Contents/MacOS/ccboard serve --tailscale --allow you@example.com
```
`--allow` limits it to your Tailscale login; without it, anyone on your tailnet who has the
address can open it. It runs while the Terminal window is open; `Ctrl+C` stops it. The app's
own window keeps working meanwhile.
