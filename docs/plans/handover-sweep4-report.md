# The fourth sweep, 2026-12-22 (read-only agent; nothing was run or proved)

Kept from the session of 2026-12-22 for the owner to triage (never a status).


Everything below is from reading; nothing was proved with a test. No real log, archive,
credentials file or app data folder was opened. Checked against what is already known:
`docs/plans/issues.md` (20 to 39 read in full, the rest searched by keyword for each
finding), `handover-tests-report.md` and `handover-sweep3-report.md` (read in full),
`docs/plans/changes.md` (lines 100 to 215 read, the rest searched by keyword). Where one
of them already names part of a finding, the finding says so.

**Overall:** no way was found for the pane `query` to write, attach a database or read
another file, and the CLI's deletes stay inside the app folder. 16 findings: two medium
(two CCVista processes on one data folder; a pane's query with no size limit), one
medium-low (a leaked subscription), one that is the owner's call (imported old sessions and
the retention), the rest low.

## Findings, most serious first

### 1. The app and `ccvista serve` side by side: webhook posts and approvals twice, and "Recording off" in one leaves the other recording (medium)
- Each process has its own hub (`crates/serve/src/lib.rs:223`; the app starts one the same
  way, `app/src-tauri/src/lib.rs:50` `ccvista_serve::start(ServeConfig { ... })`), and "one
  entry per session counts approvals and notifies" is per hub only:
  `crates/core/src/protocol/hub.rs:1842` `let approved = Self::approved(entry, &batch.events).filter(|_| first);`
  and `:1868-1873` `if let (Some((project, command)), true, Some(db)) = (approved, self.cfg.record, self.db.as_ref()) { ... record_approval(db, ...) }`.
  `first_on_session` (`:2220-2238`) looks at this hub's entries; the archive's lock is not asked.
- Input: the desktop app open on a session, and a browser tab on `ccvista serve` (for
  example `--tailscale`, for a phone) on the same session. Result: every hand approval is
  two rows in `approvals` (`ccvista approvals` and the approvals pane count double); every
  notice goes to the webhook twice (`hub.rs:2344-2367` `self.cfg.shell.alert(...)`; both
  shells are `WebhookShell`, `serve/src/lib.rs:229`, `webhook.rs:95-104`). `check_budget`
  (`hub.rs:2384-2425`) needs no client at all: with both processes running and a budget
  set, the budget alert is posted twice.
- Recording: `cfg.record` is read at start and changed only by this hub's own
  `settings_put` or tray (`requests.rs:161-164`, `tray.rs:146`). Turn Recording off in the
  app: its recorders are dropped (`hub.rs:855-858` `entry.recorder = None;`), the lock is
  free, and the other process's recorder takes it on its next try (`archive.rs:137-139`,
  `hub.rs:1909`) and goes on archiving and indexing. The same for the watchers' settings
  (`set_watch_config` runs only in the hub that got the `settings_put`).
- How sure: certain by reading; not run.
- Smallest fix: count an approval and post to the webhook only from the entry whose
  recorder owns the lock (`entry.recorder.owner`), with today's rule when recording is
  off; read `recording` from the database on the tick that tries the lock (the retention
  already reads its settings each time).

### 2. A pane's `query` has a row limit and a time limit but no size limit: one statement can take all the memory (medium; needs a pane with the database permission)
- `crates/core/src/store/query.rs:94` `let wrapped = format!("SELECT * FROM ({inner}) LIMIT {limit}");`,
  `:123-129` every row is pushed into a `Vec`, text copied (`:73`
  `ValueRef::Text(t) => Value::String(String::from_utf8_lossy(t).into_owned())`), then the
  whole answer is one frame (`requests.rs:522-549`, `hub.rs:421-423`). The connection sets
  no `SQLITE_LIMIT_LENGTH` (rusqlite's `limits` feature is not on, `crates/core/Cargo.toml:14`),
  so one value may be 1,000,000,000 bytes.
- Input: `SELECT hex(zeroblob(100000000)) FROM (WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c LIMIT 1000) SELECT x FROM c)`:
  200 MB of text per row, up to 1,000 rows; the 5 s stop (`:96`, a check every 10,000 VM
  steps) lets tens of such rows through. The app (the hub lives in it) is killed for
  memory or swaps the machine. `ccvista query` has the same hole, against the user's own
  shell only.
- Looked for and not found in the same file: a write (the connection is read-only and the
  statement must be `readonly()`), `ATTACH` or `PRAGMA` (SQLite's check calls them
  read-only, but they cannot stand inside `SELECT * FROM ( … )`), a second statement (the
  wrapper makes it a syntax error), `load_extension` (off by default).
- How sure: certain that no size limit exists; how much memory is by reading, not run.
- Smallest fix: stop collecting once the rows' bytes pass a cap (for example 8 MiB, a new
  `QueryError::TooLarge`) and cut one value at 1 MiB; or turn `limits` on and set
  `SQLITE_LIMIT_LENGTH` on the read-only connection.

### 3. A pane closed while it shows another session leaves that subscription followed for good (medium-low; memory, and a follower in the hub)
- `app/src/lib/subs.ts:59-82` `backToMain` is the only place that sends
  `{ type: "unsubscribe", sub }` and deletes `subTargets[sub]` and `subs[sub]`. Its only
  callers are the pane menu's way back to the strip's session (`shell/PaneMenu.tsx:344`)
  and `showHere`.
- `app/src/store/ui.ts:171-181` `closePane` (`const tree = removeLeaf(s.tree, s.focused); ... setLayout(tree);`),
  a preset (`Shell.tsx:294`, `PaneMenu.tsx:275`) and a loaded layout (`Shell.tsx:449`) drop
  the leaf and nothing else.
- Result: the hub keeps the entry (follower, recorder, watcher), the board keeps applying
  its frames into `subs.s2` (up to 5,000 events and every slice), and
  `layout/Board.tsx:412-432` subscribes it again on every reconnect, until the page is
  reloaded. Each "show a session here" followed by a close adds one (`nextSub` never
  reuses a name still in `subTargets`).
- How sure: certain by reading (a search finds no other `unsubscribe`); not run.
- Smallest fix: an effect on the tree in `Board.tsx`: for every name in `subTargets` that
  no leaf carries, do what `backToMain`'s second half does.

### 4. `ccvista import-ccview` brings in old sessions and the retention removes them at the next sweep (the owner's call)
- `crates/core/src/store/archive.rs:553-565`: a session's age is its meta's `last_update`
  (the log's last line), else the log file's mtime; `:649`
  `.filter(|a| now - a.updated > KEEP_HOURS * 3600.0)` and `:654`
  `.filter(|a| now - a.updated > d * 86_400.0)`. The defaults are 90 days and 2,000 MB
  (`hub.rs:230-232`), the first sweep 120 s after the hub's first tick (`hub.rs:225`).
- `crates/cli/src/import.rs:69-75` copies `<id>.jsonl` and `<id>.meta.json` as they are
  (`std::fs::copy(&from, &to)?;`, which keeps the mtime on macOS, as CLAUDE.md notes) and
  prints "Imported N sessions". Every imported session whose last line is older than 90
  days is removed from the archive and the index two minutes after the app next starts
  (notes and bookmarks stay). Retention by the last line's time is the rule as written;
  what is not said anywhere is that an import is subject to it at once (DECISIONS
  2026-11-28, 1.10, says only "copies without overwriting").
- How sure: certain by reading.
- If the owner wants it changed, the smallest: `import-ccview` counts the sessions older
  than `archive_days`, says so before its question, and writes a `.keep` marker for them
  (`set_kept`).

### 5. `ccvista serve --tailscale` never looks at `tailscale serve` again (low-medium)
- `crates/cli/src/serve.rs:59-60`:
  `let proxy = Proxy::start(&cli, running.addr.port())?;`
  `println!("https://{name}/?token={}", running.token);`
  and `crates/serve/src/tailscale.rs:55-59` only spawns
  (`let child = Command::new(&cmd[0]).args(&cmd[1..]).spawn()?;`); the child is waited for
  in `Drop` alone.
- Input: `tailscale serve` ends at once (HTTPS not enabled for the tailnet, port 443
  already served by another `tailscale serve` or a second `ccvista serve --tailscale`,
  logged out between `status` and `serve`), or dies later. Result: the tailnet address
  with the token is printed all the same, `ccvista serve` runs on and exits 0 at the end,
  and nothing says the address does not work. When 443 is served by something else, the
  printed address carries this server's token in its query string to that other service.
- How sure: certain that nothing watches the child; what `tailscale serve` does in each
  case is its own behaviour, not read here. (Issue 38 has the other end: a SIGHUP or a
  kill leaves `tailscale serve` running.)
- Smallest fix: after the spawn, wait up to about 2 s with `try_wait`; if it has ended,
  print its status and stop with an error before printing the address; while waiting for
  the stop signal, look once a second and say on stderr when the proxy ended.

### 6. Every reading command of the CLI re-indexes a session a recorder is writing: the whole log in memory, and rows doubled (low)
- `crates/cli/src/queries.rs:22-27` `store()` (sessions, grep, stats, history, approvals,
  export) calls `index::ensure`; `crates/core/src/store/index.rs:312-322`:
  `if known == Some(size as i64) { return Ok(false); } remove_session(conn, session_id)?; let Ok((events, meta)) = parse_with_watchers(path) ...`
  and `:285` `let bytes = std::fs::read(path)?;`, with every event kept until the flush.
- Memory: a stale session (after `import-ccview`, after a run with no database, after a
  failed flush) is read whole with all its events. The recorder's own re-read was made
  chunked for this (`archive.rs:181-209`, review STO-6); this path was not.
- Race: the archive's size differs from `sessions.size` between the recorder's append
  (`archive.rs:296-300`) and its flush (`:238`), and for as long as a failed flush keeps
  its rows. A `ccvista grep` then deletes the session's rows outside a transaction and
  inserts all of them again while the recorder inserts its chunk too: `fts_*` and
  `findings` have no key, so that chunk's rows are there twice (search hits and findings
  doubled) until the next takeover re-indexes; the board's search finds nothing in that
  session while the CLI parses.
- How sure: certain about the code; the race is likely (a small window), not run.
- Smallest fix: `index_file` leaves a session whose lock is held (`archive::held`) to its
  recorder, and feeds the file in chunks as `Recorder::resume` does.

### 7. The retention removes an archived session while it is being replayed (low)
- `hub.rs:1786-1794` calls `clean_archive(&dir, Some(db), days, max_mb, &keep, false, now_secs())`
  with no list of sessions in use; `archive.rs:646-650` spares only held, kept and
  under-24-hours ones. A replay has no recorder (`hub.rs:1394`
  `record: record && entry.pace.is_none(),`), so it is not held. The user's own delete
  does refuse a followed session (`requests.rs:200` `let running = self.running_ids();`).
- Input: a replay of a session older than `archive_days` (or among the oldest when the
  archive is over its size) open at the hourly sweep. Result: its log, meta, folder and
  index rows go under the replay; turns not in memory cannot be read again, and "start
  again" answers `no_archive`.
- How sure: certain by reading.
- Smallest fix: pass `running_ids()` to `clean_archive` and skip those.

### 8. An empty entry that is subscribed again can be closed while its session is read, and the log is then read a second time under the hub's lock (low)
- `hub.rs:1288-1291` `prepare` reuses an existing entry
  (`if !self.entries.contains_key(&key) { ... }`) and does not clear `empty_since`; only
  `subscribe` does (`:1200` `entry.empty_since = None;`), after `build.run` (`:516`). The
  idle close (`:1586-1587` `e.empty_since.is_some_and(|t| now.duration_since(t) > IDLE_CLOSE)`)
  does not look at `building`.
- Input: a board on a folder with no session yet disconnects (the entry is empty, with no
  follower); within 30 s it reconnects, a session with a long log has appeared, and the
  read crosses the 30 s. Result: the entry is removed, `install` returns false, `subscribe`
  makes a new one and `locate` (`:1360-1367`) reads the whole log again under the lock:
  every client waits for it.
- How sure: certain by reading; rare.
- Smallest fix: `prepare` sets `empty_since = None` on the entry it returns a build for
  (or the idle close skips an entry that is `building`).

### 9. A lock file is unlinked while it is the lock (low; the window is tiny)
- `archive.rs:575-579` `remove_free_lock`:
  `if file.try_lock().is_err() { return false; } let removed = std::fs::remove_file(&path).is_ok(); let _ = file.unlock();`.
  A recorder that has opened the file (`:157-162`) and not yet called `try_lock` (`:169`)
  then locks the unlinked file and is "owner"; the next recorder (another process) makes a
  new lock file and is owner too. Two owners append the same chunk: the copy holds it
  twice, and both stop with "the log no longer matches the archive".
- `clean_archive` (`:679-682`,
  `for ext in ["jsonl", "meta.json", "lock", "keep"] { let _ = std::fs::remove_file(...); }`)
  removes the files of sessions whose `held` was read when the list was made (`:639`, a
  walk of the whole archive). A recorder that took the lock since (an old session resumed
  at that moment) keeps a lock on a file that is gone, copies the log again from 0, and
  feeds its lines to an adapter that has seen them: turn numbers and index rows are wrong
  until the next takeover.
- How sure: certain about the order of calls; that it ever happens is a guess.
- Smallest fix: in `take_lock`, after `try_lock` succeeds, compare the open file with the
  path (same device and inode); if they differ, drop it and try again next time. In
  `clean_archive`, take each session's lock before removing its files, as
  `remove_free_lock` does.

### 10. The hook with `--carry-over` reads the whole previous log at every start, and the carried notes gain a line each time (low)
- `crates/cli/src/hook.rs:206` `let Ok(bytes) = std::fs::read(&prev) else { return String::new(); };`
  on every `SessionStart` with source `startup` or `clear`: Claude Code waits for the hook,
  and a 228 MB log (MEASURE 9.7's size) is that much memory and read time before every
  session. The test covers 20 MB, its 50 ms in a release build only (issue 36).
- `:249-256`: the copy is `"<!-- carried over from session {short} -->\n\n{}\n"` around
  the previous notes, which already begin with their own such line: after n sessions the
  notes start with n of them. The "previous session" is the newest other log by mtime
  (`:177` `logs.max_by(|a, b| mtime(a).total_cmp(&mtime(b)))`), so with two sessions
  running in one folder the notes come from whichever wrote last.
- How sure: certain by reading.
- Smallest fix: read the log backwards in blocks until a to-do line is found (or only its
  last N MiB); strip a leading "carried over" line before adding the new one.

### 11. `ccvista ps --kill`: the hard kill goes to a pid, not to the process that was listed; the count and the exit code say little (low)
- `crates/cli/src/ps.rs:134-138`:
  `for pid in &left { if let Some(p) = system.process(Pid::from_u32(*pid)) { p.kill(); } }`,
  after up to 5 s. The first pass was checked by name; this one is by number alone, so a
  CCVista process that ended in those seconds and whose pid another program got is killed
  with SIGKILL. Pids are rarely reused that fast: a guess that it happens.
- `:139` `println!("stopped {} of {total} process(es)", total - left.len());`: the ones
  just killed hard are counted as not stopped. The exit code is 0 in every case (`:140`),
  also when a pid given was "not a CCVista process".
- How sure: certain by reading.
- Smallest fix: keep each listed process's `start_time` and kill hard only when it is the
  same; count the hard-killed too; exit 1 when something asked for still runs or was not
  CCVista's.

### 12. A leaf's own replay that the server refuses stays an empty pane with no word (low)
- `app/src/lib/replay.ts:43-44`: a leaf's replay is sent without a `req`
  (`send({ type: "replay", sub, session: id, speed });`); `app/src/store/apply.ts:153`
  handles a refusal only for the strip's (`if (s.replayReq && f.req === s.replayReq.req)`),
  though the `error` frame carries the `sub` (`hub.rs:1220-1222`). The leaf keeps
  `replaying` set, shows nothing, and `Board.tsx:412-432` asks again on every reconnect.
- Input: a layout or a leaf on a replay of a session the retention has since removed.
- How sure: certain about the store; what the leaf draws was not read.
- Smallest fix: in the `error` case, for `code === "no_archive"` with a `sub` other than
  `main`, clear that subscription's `replaying` and keep the message for the leaf.

### 13. Exit codes a script cannot rely on (low; perhaps the owner's call)
- Declining the question: `config import` exits 1 (`crates/cli/src/config.rs:63-64`
  `println!("Nothing changed."); return Ok(1);`), `init` 0 (`init.rs:61-62`),
  `import-ccview` 0 (`import.rs:61-62`) but 1 when there is nothing to import (`:51-52`).
  `ps` without `--kill` exits 1 for "no CCVista processes", with `--kill` 0 for the same
  (`ps.rs:109-111`). `clean` exits 0 whether or not anything was removed, where `sessions`,
  `grep`, `stats`, `history`, `approvals` exit 1 for "nothing".
- How sure: certain by reading. SPEC was not read for a rule, so which ones are wrong is
  not settled here.
- Smallest fix: one rule in the help (0 done, 1 nothing found or declined) and the ones
  that differ brought to it.

### 14. A pane with the database permission reads the `settings` table too (low; hardening)
- `query.rs:59-66` opens the whole database file; nothing leaves a table out. `settings`
  holds `webhook_url` (a Slack or Discord address is a secret), other panes' `pane:<id>`
  values and the quiet hours; `notes` holds the user's notes. The question at install says
  `"{} asks to read your sessions' database (read-only SQL). Allow?"`
  (`crates/cli/src/panes.rs:148`). With a network origin accepted as well, the pane can
  send them.
- How sure: certain by reading.
- Smallest fix: say it in the question ("your sessions, notes and settings"), or refuse a
  statement that names `settings` with SQLite's authorizer on the read-only connection.

### 15. `import-ccview` follows links in a session's folder (low)
- `crates/cli/src/import.rs:25-26` `if from.is_dir() { copy_tree(&from, &to)?; }`:
  `is_dir` follows a link. A link to a parent folder under `ccview/archive/<id>/` recurses
  until the path is too long (an error after many copies); a link to any other folder
  copies that folder into the archive.
- How sure: certain by reading; the old tool's folders are the user's own, so only an odd
  set-up meets it.
- Smallest fix: `entry.file_type()` (which does not follow links) and skip links.

### 16. The hook accepts a session id with a colon or a leading dot (low)
- `crates/cli/src/hook.rs:93`
  `(!id.is_empty() && !id.contains(['/', '\\']) && !id.contains("..")).then_some(id)`,
  where the hub's `safe_id` (`hub.rs:714-719`) also refuses a first dot and a colon since
  issues 37 and 39. The id names `sessions/<id>.json` and `<id>.ended` (`:112-115`,
  `:153`): on Windows `C:x` is a file on another drive's current folder. The payload is
  Claude Code's own, so this needs a crafted hook call.
- How sure: certain by reading; Windows' handling of such a name was not run.
- Smallest fix: the same four checks as `safe_id` (one shared function).

## Looked for and not found
- **CLI:** `clean` removes only the `*.lock` of sessions neither held nor running, and
  what `clean_archive` lists; 0, negative and NaN limits are "no limit"
  (`archive.rs:637-638`). `init` reads again after the "y", refuses a root, a `hooks` or
  one of its events' values of the wrong shape (`hook_setup.rs:109-121`), and writes
  through a synced temporary file; `remove` takes out only commands that parse as ours
  and leaves a user's other commands in the same entry; `merge` appends to an event's
  list and skips an event that already has ours (`hook_setup.rs:126-264`; `has_ours`,
  `commands` and `parse` were not read). `hook` writes only under the app folder.
  `status` reads 64 KB. `debug`, `audit`, `config export`, `panes` write only what they
  name. `query` opens read-only. A second `ccvista serve` on the same port fails at
  `bind` and leaves `server.json` alone; on another port the newer one's `server.json`
  wins and each removes only its own (`serve/src/lib.rs:83-89`).
- **Store:** every statement binds its input; table and column names in `format!` come
  from constants. FTS words are quoted (`search.rs:73-80`), so operators, quotes and long
  words are literal. Migrations take the write lock and read the version again inside it.
  Notes and bookmarks survive the retention and a reindex; `delete_session` drops them
  only when asked, in one transaction.
- **Board:** frames for one subscription come in order on one socket and the hub makes
  each greeting under its lock, so a snapshot's chunks are never mixed with live events; a
  reconnect in the middle of them starts with a new `session` frame that empties the
  events. A `project_files` answer read for the session before a switch (`hub.rs:428-441`
  sends it without looking again) shows only for a moment: the files pane asks again when
  the session changes (`panes/files/index.tsx:218-226`) and one client's frames are
  answered in order. What grows without a cap is small and driven by the user or by
  sessions ending: `held` in `ws.ts:140-141`, `endedSeen` in `apply.ts:479-492`. Two
  windows save their layouts under their own names (`scoped("last")`); two browser tabs
  share `last`, the last writer wins, each reads it once per connection.
- **Hub:** a build for an entry that was closed meanwhile is dropped with its recorder
  (the lock is freed); a client gone during a build releases the entry made for it; a
  takeover job for a log the entry has left is dropped; `tick` installs builds before the
  entries are polled, so a switch's greeting and its first status are in one tick. With no
  database (`hub.rs:297-299`, never tried again) the archive is still copied, the index
  and the settings are not, and only the debug log says so (issue 39 and changes.md D
  name parts of this). On a full disk a failed flush keeps its rows and later chunks add
  to them (issue 39 names the retry).

## What was read
- **Fully:** `crates/cli/src/`: `main.rs`, `ps.rs`, `serve.rs`, `init.rs`, `hook.rs`,
  `status.rs`, `queries.rs`, `config.rs`, `import.rs`, `panes.rs`, `debug.rs`, `audit.rs`,
  `follow.rs`, `frames.rs`; `crates/core/src/store/`: `archive.rs`, `db.rs`, `query.rs`,
  `search.rs`, `index.rs`, `settings.rs`, `config.rs`, `notes.rs`, `layouts.rs`,
  `change.rs`, `mod.rs`; `crates/core/src/protocol/hub.rs` from line 160 to its end;
  `crates/serve/src/tailscale.rs`; `app/src/store/`: `apply.ts`, `store.ts`, `sub.ts`,
  `slices.ts`, `ui.ts`; `app/src/transport/`: `ws.ts`, `connect.ts`, `live.ts`,
  `history.ts`, `transport.ts`; `app/src/lib/follow.ts`, `subs.ts`, `replay.ts`;
  `docs/plans/issues.md` 20 to 39; both hand-over reports.
- **In part:** `crates/serve/src/lib.rs` (60 to 285), `webhook.rs` (`alert`),
  `crates/core/src/hook_setup.rs` (`unmergeable`, `merge`, `registered`, `remove`),
  `crates/core/src/protocol/requests.rs` (`pane_answer`, `pane_may_query`'s end, the
  delete's guard by search), `follow/locator.rs` (`poll`), `export/mod.rs` (`render`),
  `app/src-tauri/src/lib.rs` (40 to 62), `app/src/shell/Shell.tsx` (355 to 470),
  `layout/Board.tsx` (95 to 110, 395 to 440), `panes/files/index.tsx` (205 to 228),
  `docs/plans/changes.md` (100 to 215; the rest by keyword), `docs/plans/issues.md`
  outside 20 to 39 (by keyword), `docs/DECISIONS.md` (90 to 99).
- **Not at all:** `crates/cli/src/measure.rs`, `hub.rs` lines 1 to 159 (the heartbeat's
  types and `board_line`), `app/src/store/types.ts` (search only),
  `app/src/transport/fake.ts`, every test file, `crates/core/src/diag.rs`, `panes.rs`,
  `follow/` apart from `locator.rs`'s `poll`.
