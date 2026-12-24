# Changelog

## Unreleased

## 0.2.0-rc.3 (2026-12-24)

### Changed
- **The app is called CCVista; it was ccboard.** The command is `ccvista`, the data folder
  `ccvista`, the variables `CCVISTA_…`. The first start moves ccboard's data folder over
  when ccboard is not running and CCVista has no data yet; otherwise nothing is touched
  and it says so. Help → Update hook… replaces the old hook; a settings file exported by
  ccboard is still read. macOS sees a new app: it asks for notifications again, and
  Launch at login is to be turned on again.
- `@ccvista/pane-sdk` 0.5.0 (was `@ccboard/pane-sdk`): the messages between a pane and
  the board carry `ccvista: 1`. A pane built with an older SDK does not connect: build,
  copy and install it again. The JSON export's `format` is `ccvista-events/1`.
- The app has its own icon: a board whose main pane is a face, with two C's for eyes.

## 0.2.0-rc.2 (2026-12-23)

### Security
- A repository's own git config can no longer make ccboard run a program. The content
  filters it defines, its signature checker, external diff, text converters, pager,
  file-system monitor and hooks are turned off for ccboard's read-only git commands; a
  partial clone's missing objects are not fetched; and a submodule's uncommitted changes
  are no longer looked for, so the git pane does not list them.
- The server answers only requests that name it: `127.0.0.1`, `localhost` or `[::1]`
  at any port (so a forwarded port works: `ssh -L 9000:127.0.0.1:<port>`), with
  `--tailscale` this machine's tailnet name, and a host given with `ccboard serve
  --allow-host`. A web page on another name that resolves to this machine (DNS
  rebinding) gets nothing. `X-Forwarded-Host` makes an `Origin` the board's own only
  when it is the tailnet name or an allowed host, no longer from anyone.
- On macOS and Linux the files pane knows the folders it never previews by what they
  are, not only by their path: a session started under `/System/Volumes/Data/…` no
  longer reads `~/.ssh`, Claude Code's folder or application data by that second path.
- With no home folder, a data folder in the temp folder that is a link or belongs to
  another user is not used: ccboard saves nothing and says so; set `CCBOARD_DIR`.
- Redacted exports also replace GitLab, Slack app and DigitalOcean tokens, cookies,
  `.netrc` and `.npmrc` credentials, `name=value` inside a line, a Kubernetes or compose
  `name:`/`value:` pair, a password after a JSON body in a `curl` or `mysql` command,
  and a secret under a name in the plural or about a secret (`…_FILE`, `…_ENV`) when
  the value looks like one. A count under `…_TOKENS`, a path and a version stay.
- The webhook's post follows no redirect. Send a test reports a redirect by its
  status ("sent (302)"); it ended in a timeout before.
- ccboard makes its data folder for your user only (mode 0700 on macOS and Linux), and
  `server.json` too (0600). A data folder that is already there keeps the mode it has:
  on Linux, `chmod 700` it once.
- The files pane never previews a hidden file or folder of your home folder (`~/.ssh`,
  `~/.aws`, `~/.config`, `~/.netrc`), also when the session runs inside that folder,
  nor an application data folder of it (macOS: `~/Library/Application Support`,
  `Keychains`, `Cookies`, `Mail`, `Messages`, `Containers`, `Group Containers`; Windows:
  `~/AppData`, except its temp folder). The names are listed; the text is not read.
- A pane's install record (`ccboard-install.json`) is not served under another spelling
  of its name (capitals, on a disk that ignores case).
- `ccboard query` builds no value over 16 MiB ("string or blob too big"; a pane's
  query has a lower limit, below); the 8 MiB an answer may hold are counted as the JSON it is sent as; and eight
  pane queries run at once: one more is answered "busy: too many queries are running,
  ask again in a moment".
- A pane's query is held to more than `ccboard query` is: no value over 1 MiB built or
  read (a stored text longer than that cannot be read from a pane any more; it was cut
  at 1 MiB), a statement of 8 KiB and 680 steps of SQLite's program, 64 columns, and ten `LIKE` or `GLOB` with patterns
  of 100 bytes at most. The 5 seconds a query may run are checked at every loop of the
  statement; they were checked every 10,000 steps, and long steps ran far past them.
- In a pane's query `instr`, `replace`, `trim`, `ltrim` and `rtrim` are ccboard's own:
  the same answers, without the minutes SQLite's take over long texts. They take no
  real number and no text that is not UTF-8.
- One pane runs four of the eight pane queries at most: a pane whose queries all run
  long no longer has every other pane answered "busy".
- A redacted export no longer keeps: a password given to curl however `-u` is written;
  a secret given to a flag (`--db-password`, `--auth-token`, `mysql -p…`, `redis-cli
  -a`, `sshpass -p`, `docker login -p`); a value with blanks under a secret's name in
  JSON; a number or a list under such a name; a key in an `Authorization: Token`,
  `api-key` or `PRIVATE-TOKEN` header; a `password: value` settings line; a secret in an
  address's parameter; a Slack webhook address, an npm token, an Azure storage key. The
  secrets watcher uses the same rules. `MAX_TOKENS=4096` and `token_type` are no longer
  replaced: a name that counts tokens is no secret's name.
- A session id that names a file outside the archive is never recorded.
- The data folder is made for your user only also when the recorder is the first to
  write there.

### Fixed
- Tests pane: a test command that ended in an error, a test file that failed to load,
  and a run sent to the background are no longer shown as passed; a command that only
  names a test runner (`cat jest.config.js`, `npm run build`, `grep -rn "cargo test"
  docs/`) is no longer a run. A run
  reads "stopped: exit 101 · 5 passed before it stopped", "passed (no counts read)",
  "failed (exit 1)", or, when a pipe or `|| true` hides the runner's exit status and no
  summary was read (`cargo test | tail -5`), "ran; result not known (exit status
  hidden)". The review export says the same.
- `go test` counts tests, not packages, and a pytest summary printed in colour is read.
- A claim ("all tests pass") is backed only by a passing run that started after the
  last file change; a claim after a later edit, or after a run whose result is not
  known, is flagged. "All checks pass", "All green" and "Everything passes" are read
  as claims.
- `ccboard import-ccview` no longer makes the retention remove your own recent
  sessions: kept sessions and kept folders do not count toward the archive's size
  limit. The import says so before it asks, when what it brings in is larger than
  the limit.
- A file named `..jsonl` in the archive no longer empties it at the next retention;
  `import-ccview` skips a log whose name is not a session's id and says how many.
- With the app and `ccboard serve` side by side, a webhook post and a hand approval's
  count are no longer lost while Recording is turned on for a large archive.
- Deleting a session in the Sessions screen cannot remove one that resumed at that
  moment.
- Notes and bookmarks made while the board was disconnected were lost although it said
  "saved" and "bookmarked". They are kept, also when you leave the editor, and sent
  when the board is connected to that session again; "saved" and "bookmarked" are said
  only once the server has answered, "not saved yet: disconnected" until then.
- Notes and bookmarks the server could not save say so at once, with the reason ("not
  saved: …"); with no answer within 5 s on an open connection they say "not saved: no
  answer". What you typed stays in the editor and the next keystroke sends it again.
- Notes left within a second of typing and changed in another window no longer come
  back as the old text; each of two quick bookmark presses gets its own notice.
- A fault inside the server's update loop no longer freezes the board for good: the
  loop carries on, notes, settings and other saved data keep working, and if the fault
  repeats the board says "disconnected" instead of showing stale data as live.
- A long session opens much faster, and each of Claude's messages sends the board its
  own turn's tokens and the totals, not every turn again (about 0.5 KB in place of
  150 KB at 2,000 turns).
- The timeline no longer counts tool calls that ran side by side twice, and a turn's
  length is not shortened by a line with an earlier time.
- After a switch to a model Claude Code has not priced yet, the cost pane shows "+ ?"
  after the total and the turn has no cost, not $0.00.
- Keys: `Escape` always leaves a text field (the zoomed notes editor, Home's search
  box, the pin's seconds field); from a one-line field Alt+arrows and the board's Ctrl
  chords act; after Enter in the replay bar's turn field, space pauses again.
- With the pane menu open, keys no longer act on the panes behind it.
- A paused board no longer catches up under you while you read on downward.
- The filter key opens no dead box in a pane without a filter: the strip says the
  pane has none.
- Settings → Keys: "default" next to a key puts the action back on its own key, and an
  action that had taken that key since goes back to its default too (a line names it),
  so a swap can be undone. Saved or imported keys that clash are no longer used
  silently: a line says which action is not on its saved key and why. The notes
  editor's new-entry key is the one set there (it was always Ctrl+n).
- During a replay of a session that has its own tab, a click on that tab leaves the
  replay.
- After a reconnect the focus stays on the pane you were in, and no zoom is left on
  another pane.
- With CapsLock on, a letter key does what it does without it (`f` catches up), and
  Shift with a letter does the capital's action on Windows and Linux as on macOS.
- A character typed with AltGr is that character, also where AltGr is reported as
  Ctrl+Alt (Windows). Not run on Windows.
- While an input method composes (Japanese, Chinese, Korean), Escape and Enter are the
  input method's: they no longer leave the notes editor, the zoom, the filter box or the
  pane menu.
- With no database, the app's window still shows the session.
- The strip no longer clips its buttons: "what Claude is doing" shrinks and ends in
  "…".
- Look: keyboard focus is a 2 px ring on every control in both themes; a field's
  edge, coloured text on a selected row and an empty field's hint are easier to see;
  a disabled control looks disabled; the small buttons take clicks on at least 24 by
  24 px; columns of figures no longer shift as they tick; a line cut with "…" shows
  the whole of it on hover; the delete confirmation has the danger colour's edge.
- Risk rules: text a command only carries (a commit message, an `echo`), a dry run
  and a question are no longer flagged.

- An older ccboard no longer runs on a data folder a newer one wrote: every command
  says "this data folder was written by a newer ccboard (schema N; this one knows M):
  update ccboard, or point CCBOARD_DIR at another folder", `ccboard serve` does not
  start, and the app runs without a database, records nothing and says so.
- After an update that reads the logs differently, archived sessions are indexed again
  at the first `ccboard` command that searches or lists (once; it can take a while).
- A browser tab left open across an update of `ccboard serve` says "this page is from
  another version of ccboard: reload" and stops, where it showed whatever it understood.
- The strip says "no database: …" with the reason for as long as the server has none.
- Splitting, closing or moving a pane no longer resets the other panes: open entries,
  the scroll position, a running game, a loaded web page and a user pane's page stay as
  they were. A filter, the focus and the zoom stay with their pane. Saved layouts from
  earlier versions load as before.
- A log line with half an emoji in it (a lone surrogate escape) is read, no longer
  dropped.
- A lint, build or type-check claim is backed only by a command that runs the tool
  (also behind `uv run`, `npx`, `pnpm exec`, `python -m`, `sh -c`), not by one that
  names it; `--help` and `--version` back nothing.
- The tests pane's head, trend and counter describe the last run, whatever its kind
  (they skipped a run with no counts), and Copy board as text says it in the pane's
  words.
- A failed test run followed by another command (`cargo test; echo done`, `cargo test
  || true`, `cargo test &`) was shown as passed when no summary was read: its exit
  status counts only when it is the runner's own (the runner ends the line, or only
  `&&` follows). Output that says the build broke (`error: could not compile`) is a
  failed run whatever the status says.
- A test run whose summary counts no test (every test filtered out or skipped) reads
  "ran no test; result not known", not a green "0 passed"; `mvn -DskipTests` and
  `gradle -x test` are no test run.
- Test runs are seen when captured (`OUT=$(cargo test)`), in a container (`docker
  compose exec app pytest`), over `ssh`, and behind `caffeinate`, `time`, `nix develop
  -c`, `mise exec` and `direnv exec`.
- A change to a Markdown file after a passing run no longer unbacks a "tests pass"
  claim.
- One very long pipeline in a Bash command (thousands of commands) could end the app;
  a command of many heredocs or `mktemp` folders is read in time that grows with its
  length.
- Risk rules: `rm -rf ~ --help` is flagged (`--help` clears a command only before
  `--`, never for `rm`); a search for a quoted command is not; what `find -exec` runs,
  what a shell reads from a here-string or from `echo`, and a download piped into
  `( … )` are judged as commands. A path written `C:/…`, `C:\…` or `/c/…` is one folder
  when compared with the project, so `rm -rf` in a Windows temp folder is a danger.
- A fault while following one session no longer stops the other sessions in that
  update.
- Redaction and the secrets watcher no longer slow down on a text with thousands of
  hits.
- The git pane says when git is too old for it (older than 2.26), where it was empty.
- `ccboard clean --archive-days` no longer removes the archive of a running session.
- Deleting a session whose files cannot be removed says which file stayed and keeps
  the session listed; the retention does not count it removed.
- Help → Install hook… from an AppImage is refused and says to install the .deb
  package: the AppImage's path changes at each start. Not run on Linux.
- An anonymized export takes a Windows home folder and user name out however the path
  is spelled. On Windows, git and `hostname` open no console window (not run on
  Windows).
- Escape on the Sessions delete question closes the question, not the screen.
- The messages pane parsed every message's Markdown again on each event and click; it
  parses each text once.
- What Claude is doing in the strip, cut with "…", shows its whole text on hover.
- A session id that ends in a blank or a dot is refused.

### Added
- The tests pane sees `make test` (and `just`), mocha, rspec, dotnet, maven, gradle,
  phpunit, deno, swift, ctest, tox, nox and playwright, also behind a launcher (`npx`,
  `uv run`, `bundle exec`, `sh -c`). A runner whose summary is not read is listed by
  its exit status.
- 22 more built-in risk rules, each with its switch in Settings → Advanced: deletes by
  `find` and `rsync`, changes outside the project, git history rewrites and remote
  branch deletes, `--no-verify`, a secret uploaded, a download decoded into a shell,
  database wipes, docker and kubectl deletes, infrastructure destroys, cloud deletes,
  disk erases, shutdowns, system configuration. Publishing (`npm publish`, `cargo
  publish`) is a caution: marked, never notified. The older rules catch the variants
  they missed.
- `ccboard init --yes` adds the hook without asking, for a script.
- `ccboard serve --allow-host NAME` also answers requests that name that host (a
  reverse proxy or tunnel of your own, a container); `NAME:PORT` for one port only.
- Screens and the pane menu take the keyboard focus and give it back; Tab stays inside
  them; the Sessions delete question opens on Cancel. Screen readers: the focused pane,
  the selected entry, notices and connection loss are announced; panes, tabs, Settings
  controls, key buttons, the tests trend and the plot have names. Not heard in a screen
  reader yet.
- A webhook address that is not `http://` or `https://` says "not saved: a webhook
  address starts with http:// or https://".
- Every command's `--help` ends with examples.
- Each release from now on carries `SHA256SUMS.txt`, the SHA-256 of every file in it
  (the README says how to check a download).
- Troubleshooting: what to do when the board says "disconnected" again and again.

### Changed
- When two ccboards run on one data folder (the app and `ccboard serve`), the first is
  the owner: only it records, applies the retention, deletes sessions and posts to the
  webhook. The second shows sessions, says so in Settings under Recording, and takes
  over within a couple of seconds when the first quits. A session open only in the
  second one's board is not recorded while the first runs.
- An opened diff shows the first 1,000 lines of each file and an opened command the
  last 1,000 lines of its output; Enter again shows all, once more closes. Copy still
  takes all of it, and a filter still finds what is not drawn.
- A game's focus ring is 2 px, as every other.
- `@ccboard/pane-sdk` 0.4.0: `pane.copy(text)` returns a promise. It resolves when the
  board took the text and rejects when the board refused it: with a `LimitError`
  (`limit: "copy"`) for a text over 1,048,576 characters or a fourth copy in one
  second, with a plain error for a pane the user is not in. A pane that called `copy`
  and ignored the result should now catch it (`pane.copy(text).catch(() => {})`). A
  pane keeps the SDK copy it was installed with; build, copy and install again to take
  0.4.0.
- `ccboard --help` no longer lists `hook` and `measure`; both work as before.
- Every `[y/N]` question takes `y`, `Y` or `yes`.
- An unknown value for `stats --format`, `grep --in` or `export --only` is an error
  that names the known ones.
- The README says what ccboard does on your machine and how to open a downloaded
  build; the help's privacy and troubleshooting pages were corrected against the code.
- Your own panes: `copy` is taken three times a second, 1,048,576 characters at most,
  and only from the focused pane; in the SDK `pane.copy()` now returns a promise.
  `settings.get` is answered twenty times a second, `select` and `found` are taken
  fifty times a second each, and a refusal for a limit is a `LimitError` that names it.
- Your own panes: a test run's `ok` (and a turn's `tests_ok`) is `null` when the
  result is not known, and a run has `exit_code`; the cost slice has `unpriced_tokens`.
  An archived session keeps its old test results until `ccboard reindex`.
- A release tag must match the version in the app (a suffix such as `-rc.1` aside); a
  tag with a suffix is a pre-release; the release build fails if `Cargo.lock` or
  `pnpm-lock.yaml` would change.

## 0.2.0-rc.1 (2026-12-23)

### Core and command line
- One approval prompt gives one "Claude needs your approval" notification. A second
  comes for the same prompt only to say the command is dangerous, when ccboard saw the
  prompt before the command; never a plain one after the dangerous one, and no second
  one when another command is logged while the prompt is open. The webhook gets the
  same.
- With the desktop app and `ccboard serve` running side by side on the same data, a
  command you approve by hand is counted once (it was twice in the approvals pane), and
  the webhook gets each event of a recorded session once: from the one that records it.
  Each still shows its own system notification.
- `ccboard import-ccview` marks the sessions it brings in that are older than the
  archive's days to keep, and says how many before it asks (the retention removed them
  soon after the app next started, and nothing said so).
- Security: with a session started in your home folder or in a folder above it, the
  files pane no longer previews a hidden file of your home folder either (`~/.netrc`,
  `~/.npmrc`, `~/.zsh_history`); it says "a hidden file or folder of your home folder:
  not read". A project's own hidden files are still previewed.
- A finding (a dangerous command, a secret, an unverified claim) sits right after the
  entry that caused it when a log is read in one go; it came after the turns that
  followed, and its turn's own entries lacked it.
- A session open in two Claude Code processes shows the one that waits for you or
  works, not an idle one that changed later (the tab said "your turn", and "Claude
  finished" was sent, while Claude worked).
- A tool call whose result never comes (Claude Code killed during a command) no longer
  adds tool time to its turn; the turn's tools could sum to more than the turn lasted.
- A command that ended well and printed a first line "Exit code 3" keeps that line and
  its own exit code. A background task's output is found when a folder on its path is
  named like `my.outputs`.
- A redacted JSON export, and a tool call's inputs in any redacted export, replace the
  whole value under a key that names a secret (`"password": "correct horse battery"`
  kept two words; a value with `&` or a quote stayed whole).
- Security: with a session started in a folder above your home folder (`/Users`, `/`),
  the files pane never previews a file in a hidden folder of your home folder
  (`~/.ssh`, `~/.aws`, `~/.config`); and Claude Code's `~/.claude.json` is never
  previewed.
- `ccboard query` and a pane's query: an answer holds at most 8 MiB of values ("the
  answer is larger than 8 MB: ask for fewer rows or shorter values"), and one text
  value is cut at 1 MiB.
- The retention no longer removes an archived session while it is being replayed or
  followed, and no longer takes a session a recorder has just started on.
- The commands that bring the index up to date before they read leave a session that is
  being recorded to its recorder (its rows could go in twice), and index a long archive
  a piece at a time instead of holding it whole in memory; `ccboard reindex` keeps such
  a session's rows.
- `ccboard ps --kill` kills hard only the processes it listed (a process id taken by
  another program meanwhile is left alone), and counts the ones it killed hard as
  stopped.
- `ccboard serve --tailscale` stops with an error when `tailscale serve` ends at once
  (HTTPS not enabled for the tailnet, logged out), before it prints an address that
  would not work.
- `ccboard hook --carry-over` reads the previous log from its end, not whole, at every
  session start; carried notes begin with one "carried over" line, not one more each
  time. A to-do list made by the task tools more than 64 MiB back in a log is carried
  without the items made there, or not at all.
- `ccboard import-ccview` skips links in a session's folder (a link to a folder was
  copied as that folder).
- The hook refuses a session id with a colon or a leading dot, as the rest of ccboard
  does.
- During quiet hours the settings are read once a minute, not on every tick, while a
  session you left holds notifications; a setting changed then is seen up to a minute
  later for those.
- A redacted export and the secrets watcher now find a password given on a command line
  (`--password=…`, `--password …`), `curl -u user:password`, an `Authorization: Basic …`
  or `X-Api-Key: …` header, and `aws_secret_access_key = …`. A flag's help text, a
  placeholder and a `$VARIABLE` are left alone.
- A redacted export keeps an SSH remote readable (`git@github.com:org/repo` came out as
  `[email]:org/repo`), and a tool call's line no longer repeats a value given under a
  secret's name (`api_key`) that was already replaced in its input.
- Security, macOS and Linux: a new archive log, its `meta.json`, the copies of tool
  results and task outputs and a new database are created for your user only (0600; they
  were 0644). Files already there keep the mode they have.
- `bash <(curl …)` is flagged as `curl … | bash` is (a download run by a shell unread).
- `ccboard init` and the app's Install hook… refuse a `settings.json` in which one of the
  hook's events holds something that is not a list, instead of replacing it.
- `ccboard config import` refuses a file that sets a risk rule that does not exist, and
  imports nothing of it.
- A paced replay no longer stalls after a line whose tool input holds a `"timestamp"`
  far in the future.
- Search no longer loses a line after a write to the archive was cut short (a full
  disk). The rows a failed write to the search index kept are written at the next poll,
  also when the session has ended and its log no longer grows.
- The context gauge and its forecast keep their value after an answer with no usage
  numbers (one Claude Code makes up itself); it emptied the gauge. Token counts near the
  largest number stop there. A `local_command` line with no known tag no longer starts a
  turn. The "log format" count keeps at most 64 kinds by name, the rest as "other".
- A session whose reading could not be started is tried again (it was never followed).
- A session whose command was cut off (Claude Code killed, then resumed) no longer reads
  "working" for ever once Claude answers. A session open in two Claude Code processes
  shows the state of either (which one: the entry above), and one process ending no longer hides
  the other. A session's row on Home agrees with its tab when Claude Code writes a
  status word this version does not know.
- A redacted JSON export always parses (a replacement could cut an escaped character
  in half). A secret set as `NAME="two words"` or holding a `#` is replaced whole.
- A heredoc written with `cat` or `tee` is flagged again when its body holds `$(…)` or
  backticks under an unquoted end word (the shell runs those while writing the file).
- "While you were away" also comes for a session the tab left during quiet hours (it was
  lost when a newer session took the tab).
- A dangerous command on a `~/…` path is flagged also when the home folder is under a
  temporary folder.
- Search and `ccboard query` see every tool call of a long session (the `calls` table
  kept only the newest 5,000 of each pass).
- A background task whose output file is in a folder with a space in its name has its
  output again. A named pipe in the project folder no longer hangs the files pane.
- Security: a delete request naming the session `.` emptied the whole archive; such a
  name is refused everywhere. The files pane never previews a file under Claude Code's
  folder or ccboard's data folder (a session started in the home folder could).
- `ccboard serve` and `ccboard panes dev` stopped right after starting (Ctrl+C, `ccboard ps
  --kill`) no longer leave `server.json` behind.
- Windows: `ccboard ps` lists `ccboard.exe` and `ccboard-app.exe`; a session id with a
  colon is refused where an archived session is named.
- While the app is busy with a long catch-up, a board that connects or a user pane that loads no longer stops the rest of the board from answering.
- A redacted export no longer loses everything between a quoted "BEGIN … PRIVATE KEY"
  line and an "END" line far after it (whole turns went, and a JSON export could stop
  parsing); a real key is still replaced whole. Markers less than 8,000 characters
  apart are still read as one key.
- A redacted export and the secrets watcher now find a secret set inside a command line
  (`cd app && DB_PASSWORD=… npm run x`, `docker run -e POSTGRES_PASSWORD=…`), not only
  at the start of a line.
- The risk rules no longer flag a script that is only written with a heredoc
  (`cat > x.sh <<EOF … rm -rf … EOF`); one a shell may run still is, and your own rules
  still read the whole command. `rm -rf ../..` and
  `rm -rf ./*` are danger, as `..` and `*` are.
- Coming back to a session whose permission prompt or question is still open no longer
  notifies (and calls the webhook) a second time.
- A write to the search index that fails (the database busy during a delete's cleanup or
  a `reindex`) no longer drops those prompts, commands and findings from search: they
  are written at the next one.
- A status word in Claude Code's live file that ccboard does not know no longer reads as
  "your turn" (and "finished" was sent while Claude worked): the log decides.
- `ccboard init` reads Claude Code's `settings.json` again after you answer `y`, so what
  was saved while its question was open is kept; and it refuses a settings file that is
  not an object, or whose `hooks` is not one, instead of replacing it.
- The desktop app, when stopped from outside (`kill`, a tool that closes the port's
  owner), says so in the debug log ("stopped from outside", with the signal) and quits as
  Quit does, the windows saved. The next start's "an earlier run ended without quitting"
  now gives `last_seen`, the time of that run's last log line.
- The debug log names the command run (`grep`, `query`) and no longer its first argument,
  so what you searched for is not in `debug-logs/` nor in the zip of `debug send`.
- A background task's output is read only from a `.output` file, and the board can ask
  the app to open only `rules.toml`: a crafted log line or frame can no longer name
  another file.
- The dangerous-command rules see more: a command followed by `2>&1` or `2>/dev/null`
  (`git checkout -- . 2>&1` was missed), commands inside `for … do`, `if … then`, `( … )`,
  `$( … )` and backticks, `bash -c "$(curl …)"`, `git clean --force`, `git branch --delete
  --force`, `git -C dir checkout .`. Two false alarms are gone: `kill -1 <pid>` and `git
  restore --staged .`.
- A session on a 1M-context model no longer gets "Context nearly full" at 170k tokens: the
  context window is read from the model the log names (`[1m]`), and the cost pane's gauge
  and forecast use it.
- The hook writes a session pointer only for a `SessionStart`; a history row's change is
  read without holding up the other boards.
- A risk rule turned off in Settings → Advanced (or a watcher switched off) stays off after
  Claude Code truncates or replaces the session's log.
- An HTML export shows an image's address as text instead of loading the image when opened.
- `ccboard clean --archive-days 0` (or `--archive-max-mb 0`) means no limit, as the settings
  do; it removed every session older than a day.
- Reads Claude Code's session logs as they grow: prompts, answers, tool calls and their
  results, to-dos, background tasks, context, usage and cost; counts what it does not
  understand instead of failing.
- Finds the live session for a folder (hook pointer files, Claude Code's live status, the
  newest log) and Claude's state: working, your turn, needs approval, needs input.
- Watchers for dangerous commands, secrets in output and unverified claims; your own
  risk rules in `rules.toml`.
- An archive of every session and a SQLite index: search, statistics, file history,
  approvals, notes, bookmarks, layouts, settings; retention by age and size, applied once an
  hour; `reindex` rebuilds the index from the archive.
- Exports as Markdown, HTML, JSON and a review, with secrets redacted by default from the board and the HTTP API (`ccboard export --redact` on the command line).
- `ccboard`: `status`, `sessions`, `grep`, `stats`, `history`, `approvals`, `export`,
  `clean`, `reindex`, `query` (read-only SQL), `ps`, `hook`, `init`, `audit`,
  `import-ccview`, `panes`, `measure`, `serve`, `config` (settings and layouts to a
  file and back).
- `CCBOARD_DEBUG=1` writes a debug log in the data folder.

### Server and board
- Notifications: the title names the project folder ("Claude needs your approval ·
  demo"), so two sessions' notices are told apart; the folder's name only. A new
  setting, Settings → Notification sound: default or none.
- Copying says "copied…" only when the clipboard took the text, and "not copied" when
  the browser refused it: a pane's copy, Copy board as text, the resume command, a
  search hit's line, the board's address in Settings.
- Security: Export saves only the answer to its last click. An earlier click's answer
  that came later (the unredacted one after a redacted one was asked for) could still
  be saved.
- Home: an "Ended today" card prints when the session ended (one begun yesterday showed
  yesterday's time).
- The files pane: `y`, `Y`, `g` and Ctrl+o no longer act on a marked file that `t` or
  the filter took out of the list; with a file open they act on that one.
- A replay asked for in a pane that the server refuses (it has no archive of that
  session) says "replay refused: …" on the strip; the pane stayed empty with no word.
- A pane closed while it showed another session, or dropped by a preset or a loaded
  layout, no longer leaves that session followed until the page is reloaded.
- Layouts and settings changed while the board is disconnected are sent as the newest
  layout per name and one settings change, not every one in turn.
- The notes pane says "notes cannot be read" when there is no database, not
  "loading…" for good.
- A user pane's slow query no longer holds up the rest of its own window (the strip,
  the other panes' requests).
- While Home is open the panes behind it take no key (`z`, the arrows, Enter, `/` and
  Ctrl+w acted on panes nobody saw); `h` leaves Home also when a files pane has the
  focus. `End` no longer makes a pane behind Home or a screen catch up.
- Home's "Ended today" lists the sessions that ended today. It listed those that
  started today, so one begun before midnight was missing.
- Search: Enter on "more" loads the next fifty (it opened the marked hit).
- The files pane: Enter no longer opens a marked file that `t` or the filter took out of
  the list. Two files panes on one session each show their own file (one stayed on
  "reading…").
- A background task whose id holds a quote no longer replaces the tasks pane with an
  error.
- Settings → Import… lists what the file would change and asks before applying it (it
  applied at once, a webhook address and the archive's limits included).
- With a session started in your home folder, the files pane never previews a file in
  one of its hidden folders (`~/.ssh`, `~/.aws`, `~/.config`).
- Documents corrected: the hook registers four events (SessionEnd too); the webhook gets
  the budget and context notifications as well; SECURITY lists git on the project folder
  and every program ccboard runs; the schema's finding kinds include `loop`.
- Security: Export never saves the answer to an earlier click (an unredacted file could
  be saved by a click that asked for a redacted one). The page pane checks an address
  from a saved or imported layout as it checks a typed one.
- A notes pane on a leaf showing another session reads that session's notes first; it
  no longer replaces them with what was typed into an empty box.
- A layout or a setting saved while the board was disconnected is sent when the
  connection is back, not lost.
- A pane added or moved after a click on a turn no longer pauses the board. Escape
  closes a filter box that lost the keyboard's focus. A game no longer keeps the keys
  after Alt+arrow moved to another pane. The tests pane goes back to a turn's run when
  the turn is selected again.
- The timeline counts a command that was still running when a queued prompt started the
  next turn as the command's time, not the model's. ⏮ on a replay sends the session once.
- An old turn's events that arrive after the tab moved to another session are no longer
  shown as that session's turn.
- To-dos sorted "by number" are in number order (they were in the order received).
- Settings → "Copy the board's address with its token": the address a browser on this
  Mac opens the board with. Anyone with it can read your sessions.
- The files pane opens on the list of files with none open: click one, or move with ↓ and
  ↑ and press Enter. It used to open the last file Claude touched.
- The files pane draws its list of files (in the app the list stayed empty and only the
  opened file showed).
- Two copies of one user pane on the board each get the answers to their own `query`
  requests (both got the first answer, one of them for the wrong question).
- Enter and Space on a button reached with Tab (a Home card, a tab, "Esc · close") press
  it; and while a screen is open (Settings, Sessions, Help…) keys no longer act on the
  panes behind it (Ctrl+w closed one, `z` zoomed). A button left focused behind an open
  screen is not pressed by Enter or Space.
- An installed pane whose frame goes to another page is cut off from the board (nothing
  sent, nothing taken, "failed · reload"): a pane without network permission could
  leave its sandbox that way and keep receiving the session.
- A pane's own replay of the session the strip is replaying no longer starts the strip's
  replay over, and pausing or stepping one no longer moves the other.
- Notes: what you typed in the last second is saved when the editor goes away (leaving
  its zoom, swapping the pane); before, it was lost.
- Ctrl+O's "diff of this turn" and "diff of the session" no longer refuse a file changed
  through shell commands ("the file could not be rebuilt from the log"): the diff then
  shows each change as the log has it, and says so on its first line. A file changed
  outside Claude between two edits is rebuilt again from the next edit on.
- Copy resume command for an archived session: in its row's menu on the Sessions screen
  and on the replay bar ("⧉ resume").
- A session that ends keeps a card on Home under "Ended today" (ENDED, Open, Copy resume
  command), also when its tab had been closed with ×; before, its card just went.
- ⌘N after closing the last window brings that window back with its layout, instead of
  opening a new one beside the hidden one (which showed the default layout, and left one
  more hidden window connected each time).
- Home's card of a session whose cost Claude Code has not saved yet shows no cost instead
  of "$0.00".
- A background agent in the agents pane says "running in the background" while it runs,
  not Claude Code's launch notice ("Async agent launched successfully…").
- `Escape` on a pane's filter keeps the pane on the entry of the match you were on instead
  of jumping to an early turn, and the same word typed again starts at its first match
  instead of after the old place. Catching up (`f`) no longer leaves the turns pane
  highlighting the turn a scroll had reached.
- A layout whose pane is named `constructor` or `toString` (an imported settings file)
  shows "unknown pane" instead of a blank board.
- The messages pane shows an image in a prompt or an answer as its address instead of
  loading it: showing a message no longer contacts the site an image names.
- A replay opened from Home no longer arrives finished with its buttons greyed: it waits at
  its first turn, paused, with everything read; step through it, pick a speed, or resume to
  see the rest at once. A replay's tab comes back at the speed it was opened with, and ⏮ at
  full speed starts paused too.
- The help names what it left out: Keys… in the pane menu, Save layout as… in the File
  menu, a click (board) and a right-click (menu) on the menu bar icon, a double-click to
  open an entry, costly turns marked only once five turns have a cost, and the one-turn
  export's file name (`<id8>-turn-<N>`).
- A new layout preset, `ten`: three columns (to-dos, tasks, notes, errors; turns,
  messages, system; diffs, commands, context), in View → Layouts and the pane menu.
- With no session yet, the app's board says to start Claude Code and points at Help → Install
  hook…, not at the `ccboard init` command; the README starts from the app and has a section
  for testers.
- Copy resume command quotes the folder so that no folder name can run a command when the line
  is pasted into Terminal.
- Ctrl+O's turn diff and session diff are two files, so opening one no longer rewrites the
  other in your editor.
- A setting changed in one window shows in the other window's Settings screen at once.
- Your own panes follow the board's pause like the built-in ones (a manifest with
  `"timeline": false` opts out), and the SDK tells every listener when the session changes.
- Open in editor builds a Windows path the editors accept (`vscode://file/C:/…`).
- Small pane fixes: a click in agents pauses the board; Enter in tasks opens the task a
  selection landed on; `y` in turns copies the prompt; the files pane lists the project once
  per burst of new files instead of once per file; the tests pane reads its own session's
  output when shown beside another.
- A connection the server accepts and closes at once backs off like any other instead of
  retrying every second.
- × on the pinned session's tab unpins it, so the return to the pin no longer brings the
  hidden tab back.
- Following keeps the end in view when the last entry grows (a running command's output), and
  dragging a pane's scrollbar pauses the board like a wheel scroll does.
- Home, the sessions screen and the pane menu each keep their own list of archived
  sessions: a search typed in one no longer changes the others.
- A refused replay (an archived session that is gone) says so and goes back to the live
  session instead of leaving a dead ▶ tab; "Edit rules…", "Delete" in Sessions and Ctrl+O's
  diff each act only on their own answer.
- "New window" (on a new session) and Settings → Advanced → Edit rules… work in the app again:
  the server's shell wrapper did not pass the two on to the app.
- Help → Open the board in your browser: the same board as a browser tab on this Mac.
- The help screen loads when first opened, as a file of its own.
- The Web page pane is back in the pane menu.
- Costly turns: a turn that cost far more than the session's usual one is marked ⬆ in the
  turns, recap and cost panes (Settings → Mark costly turns).
- A "Context nearly full" notification when a session's context passes 85 % of the window,
  once until it falls back; the cost pane's context bar marks the point.
- Budget alerts: a daily and a weekly limit in US dollars, with one notification when
  passed; today's and this week's spend in Settings, and today's share in the cost pane.
- Sessions: keep a session (or a whole project's) from the archive's retention, delete
  sessions you no longer want (their notes too if you say so), pick several with the
  checkboxes; the archive's and the index's sizes under the table.
- Replay controls: start again, pause, the next turn (`.`), the end (`>`), the speed while
  it plays, and "turn N of M" with a field to go to a later turn.
- Ctrl+O on a change in the diffs pane offers three things: the file at the changed line,
  the diff of that turn's changes to it, or the session's whole diff of it, opened in your
  editor as a `.diff` file. In the files pane it offers the file or the session's diff.
- Settings → Advanced: turn a risk rule off or down, or stop it notifying; your own rules in
  rules.toml get a notify switch. The secrets, claims and loops watchers can each be turned
  off there too.
- Two sessions side by side: Show another session here… in a pane's menu puts a running or
  archived session in that pane; the strip and the tabs stay the main one's.
- The board has one place in time: scroll up in one pane and every reading pane goes to
  that turn and pauses with it; the turns pane's highlight follows your scroll; catching up
  brings them all back together. The strip says '⏸ paused · f to catch up' instead of
  counting panes.
- A Home tab: every session as a card (running, ended today, older by search); a click
  shows it on the board; + goes there; `h` opens it.
- × on a running session's tab hides it until Home opens it again.
- A replay is a tab in the strip (▶) instead of taking the board over; the live session is
  a click away.
- Copy resume command on an ended session: the `cd … && claude --resume <id>` line, ready to
  paste.
- A local server (token, origin check, optional Tailscale with a login gate) sends the
  session to the board over one WebSocket.
- The board: a strip with the state, a layout of panes you split, move, close and save
  (`Ctrl+p`, dividers, `Ctrl+Alt+arrows`), zoom, a selection every pane follows,
  following and pausing, filters, bookmarks, copy, history on demand, replays of archived
  sessions, settings with a keys editor, export, two themes.
- Panes: commands, messages, diffs, turns, to-dos, recap, errors, questions, files, cost,
  tests, tasks (with live output), web, git, timeline, context, system, notes, history,
  plot, agents, approvals, a web page, and two games.
- Settings, layouts, notes and bookmarks are kept with recording off too.

### Desktop app (macOS)
- Notifications sound: by the notification library's source they were silent on macOS
  until now; Settings → Notification sound → none keeps them silent.
- Security: a user pane's frame can load only ccboard's own pages inside the app's
  windows, so a pane cannot take its frame to another site there (this relies on the
  system's web view; in a browser tab the rule is not set).
- A menu-bar or tray item that is a board key (Zoom pane, Pane menu…, Catch up, Follow
  newest, Copy board as text) does nothing while a screen or Home covers the panes, as
  the key itself.
- ⌘W on the `main` window while another window is on screen: the next new window is
  `main` again, with its layout (it could not be reached again until the next start).
- Help → Turn on Claude Code's to-do tools…: shows the one line it adds to Claude Code's
  settings, asks, and adds it, so the To-dos pane has a list to show on every model; the
  same item takes it out again. A value you set yourself is left alone.
- Install hook… leaves Claude Code's settings alone, and says so, when the file or its
  `hooks` is not the shape it expects (it used to replace that part).
- A saved window that cannot be opened no longer stops the app from starting; a failed save
  after the file dialog is said; `ccboard ps --kill` waits up to 5 s for a clean exit.
- The macOS app needs macOS 10.15 or newer.
- More than one window: File → New Window (⌘N), and 'New window' when a session starts;
  each window keeps its own layout and pinned session.
- At start the app reads a session's log once, not twice for half a minute; the debug log
  no longer says another follower records it.
- The help puts the board over Tailscale before the webhook as the way to get alerts on
  another device.
- When macOS asks whether ccboard may read your Desktop, Documents or Downloads, the
  question now says why (the project's files and git); the help explains it.
- Menu bar icon in the state's colour; notifications for approval, a question, the end of
  a turn and a dangerous command or secret (state and pane name only, never the
  session's content); links and saving through the system; launch at login; a webhook.
- Help → Install hook… (Update…, Remove…) registers the `ccboard` command bundled in the
  app as Claude Code's hook, after asking; Help → Debug log turns the debug log on from
  the next start, and Help → Open debug log shows it.

### Phase 9: attention, looking back, seeing the work
- A menu bar in the app (the screens, layouts, theme, density, help) and a help screen.
- Attention: a reminder after N idle minutes with the window hidden, a notice when a
  background task ends, quiet hours with one summary after, a loop detector (a command
  that fails again and again, a file edited over and over with nothing run, tests that
  never pass), and a quick glance in the tray's menu.
- Looking back: a search screen over prompts, commands, files, answers and notes (the
  prompt library), the approvals pane with the rules to add, a day view in the sessions
  screen, and exporting one turn.
- Seeing the work: the agents pane, opening a changed file in your editor at its line,
  side-by-side diffs (`v`), and copying the whole board as text (`Ctrl+y`).
- Health: what the parser could not read, by shape (never values); `ccboard config` for
  settings and layouts.
- The hook from the app (Help → Install hook…), a lighter first page for long sessions,
  panes that show what fits their size, and find in a pane (marks, a counter, `Enter` and
  `Shift+Enter` to step).
- Several running sessions as rows in the strip, a click follows one; ↑ and ↓ select the
  next and previous entry; `c` clears what errors and tasks show, `d` shows it again.
- Following: a strip row puts its session on the board, which stays there when it ends
  and comes back after a restart while it runs; rows show whenever a running session is
  not the one on the board; `F` (View → Follow newest session) shows the newest. When
  the session on the board ends, the strip says so and offers the one running now. In
  Sessions, a running session opens live (Follow); Replay is there for every row. Two
  settings, When a new session starts and When the session on the board ends (switch, ask
  or stay; both ask), and `/clear` or `claude` again in the same folder are followed at once.
- Install hook… from a copy of the app outside Applications asks first (Install anyway or
  Cancel): the hook would point into a folder that can change.
- A line of code such as `tokens: bool,` is no longer reported (or redacted) as a secret;
  `API_TOKEN=…` and the like still are.
- Closing a resumed copy of a session no longer hides the original, still running in
  another terminal.
- The panes' "Follow all" is now **Catch up** (View → Catch up (every pane), `f`; the
  marker says "catching up in N s"), so "follow" means only which session the board
  shows. A changed key for it is kept. Your own panes: `props.following` is now
  `props.atLatest` (`@ccboard/pane-sdk` 0.2.0).
- The help says how to run `ccboard serve` (and `--tailscale`) from the command inside the
  desktop app.
- Help → Check for updates… opens the releases page in the browser (ccboard asks nothing
  itself).
- Turning on Help → Debug log offers to restart ccboard now, so the log starts at once.
- Settings → Webhook URL has a Send a test button: it posts a test message to the address
  typed and says how it went ("sent (200)", or the error); the help has the ntfy steps.
- The debug log has a heartbeat once a minute (windows, sessions followed, memory, how far
  each session's log is read).
- The debug log keeps one file per run, deleting runs older than 7 days and beyond 50 MB
  (Settings → Keep debug logs); `ccboard debug on | off | send` turns it on and gathers it
  into a zip on the Desktop when the app does not open (without macOS's `._` files).
- Help → Save debug logs… saves the same zip where you choose.
- The debug log starts with the build (version and commit) and the machine, records a
  crash's backtrace, and says when an earlier run ended without quitting.
- The debug log says why the window followed a session, asked, or let go, and lists the
  running sessions as they change (ids and yes/no only).
- The app no longer opens on an empty board at some starts.
- `claude --resume` no longer leaves empty ENDED tabs behind, and a session is asked about
  and gets its tab once it has a first prompt.
- "Stay" on an ended session is remembered: going back to its tab no longer asks again.
- A session that ends keeps its tab, marked ENDED, until you close it with ×, so its
  conversation stays a click away.
- A pinned tab (📌): look at another session, and after a minute without touching the
  board the window comes back to the pinned one; the strip counts down, and a click on the
  count opens its options (on or off, the seconds, Go back now). `F` shows the newest running session and
  unpins; back to live returns to where you were; a restart reopens on the pinned session
  (or the one shown last). The rows run oldest on the left.
- A new session in another folder now asks (or switches, as set) also right after the app
  starts or reconnects; the first list of running sessions was being lost.
- A new Claude Code session followed before its first prompt (by a strip row, Follow,
  Switch, or after `/clear`) now fills the board once it starts, instead of staying empty.
- A background agent launched without `run_in_background` (newer Claude Code) shows as
  running in the agents pane until it ends, not as done at once.
- A tool the API runs itself (the advisor) shows in messages as "used advisor", and no
  longer counts as an unknown log shape.
- The Web page pane is turned off (YouTube no longer plays embedded, and a site does not
  fit a pane); a layout that has it shows a notice there.
- A tester kit (`make tester`): the app with a guide, for someone trying it on their Mac.

### Your own panes
- Install and `ccboard panes dev` refuse a manifest with a slice name that is not one
  (the refusal lists them; `session` and `system` are refused too), a `tileThreshold`
  that is not `{w, h}` numbers, a built-in pane's id (`id "cost" is a built-in pane's
  id: choose another`) and a path with a `\`. **A pane already installed with an
  unknown slice or a bad threshold is no longer listed by `panes list` or shown by the
  board, and `panes remove` answers "no installed pane named": install a corrected
  folder under the same id, which replaces it.** A misspelt slice was `null` for ever,
  and a pane with a built-in's id installed and never showed.
- `ccboard panes remove <id>` also deletes the pane's settings and prints `removed <id>
  and its settings`; a pane installed later under the same id found the old ones.
- `ccboard panes install` asks for the database in full: "`<id>` asks to read ccboard's
  database: every recorded session, your notes, bookmarks, approvals and ccboard's
  settings (read-only SQL). Allow?". With `--yes` it first prints what it accepts. Its
  last line says to reload the board if it is open. `panes dev` prints `allowed without
  asking: …`. An origin's refusal says the port is optional.
- Under `ccboard panes dev` a changed `manifest.json` takes effect at the reload,
  without reloading the browser tab (new slices, page, title, a database permission
  just added). Installing or removing a pane still needs an open board reloaded.
- `@ccboard/pane-sdk` 0.3.0: `render` draws once for a burst of messages, not once per
  message, and stopping it cancels a draw that was waiting; `connect()` in a page
  opened by itself rejects at once and says to use `ccboard panes dev`; two `connect()`
  calls in one page no longer settle each other's calls; the types say what arrives
  (`onSlice`'s handler gets `T | null`, `select` takes `Selected`, a `query` parameter
  may be a number, bound as text). Not run in a browser or the desktop app.
- The `letter-count-sql` example asks for 1,000 rows (it showed the first 50 turns);
  `make examples` installs the SDK's packages first.
- A pane's frame is limited in what it asks at once: four open `history` requests, four
  open queries, ten `settings.set` a second; a further one is refused with an error
  that says so. A pane with no permissions could flood the board and the server.
- The SDK rejects a call the board has not answered after 30 s ("no answer from the
  board after 30 s"); `connect(channel, { timeout })` sets another time. Three calls
  that hung now answer: `settings.get("constructor")`, `settings.set` with a value JSON
  cannot hold, a query with a huge `limit`.
- An answer to `history` or a query that comes after the pane's frame was remade (a
  reload, a pane hidden and shown) is dropped, not given to the new page.
- A pane's `.htm`, `.jpg`, `.gif`, `.webp`, `.wasm`, `.txt` and `.map` files are served
  as what they are (a pane whose entry was `index.htm` showed nothing).
- A pane's page opened by itself in a browser tab runs sandboxed too. A pane's
  selection leaves out a call or a file longer than 4,096 characters.
- The pane SDK has a README, and docs/USER_PANES.md says what the code does: every
  slice's fields, the limits and their errors, what does not work in a pane, debugging.
- Security: a pane's `select` message could carry any request to the server (change a
  setting, write notes, open an address) whatever its permissions. It now carries a
  turn, a line, a call and a file, and nothing else.
- A pane's settings limit (64 KB) is counted in bytes on the board as on the server: a
  large value in a non-Latin script was reported saved and then lost.
- Install a folder as a sandboxed pane (`ccboard panes install`), with the `@ccboard/pane-sdk`
  package, a dev loop (`ccboard panes dev`) and four examples.
