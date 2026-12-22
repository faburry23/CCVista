# Review of the commits of 2026-12-22 (read-only agent; nothing was run or proved)

Kept from the session of 2026-12-22 for the owner to triage (never a status).


Nothing was changed, built or run. Line numbers are those of commit `2035ad1`
(`git show 2035ad1:<path>`); `HEAD` moved on during the review (at least ten more commits,
`4a46552` to `4c9800d` among them), and those were not reviewed. The findings rest on
`git diff 1a6448f..2035ad1` and `git show 2035ad1:`; some surrounding code (`hub.rs`,
`archive.rs`, `index.rs`, `notify.rs`) was read in the working tree after `HEAD` had
moved, so a line number in those may be a few lines off. No real log, archive or
credential file was opened. None of the findings was found already written in
`docs/plans/issues.md` or `handover-sweep3-report.md` (a keyword search only, the files
were not read through); 2(b) is a decision logged in `docs/DECISIONS.md`.

Overall: no fix was found that undoes another of today's, and the focus files in the core
(`assistant.rs`, `status.rs`, `hub.rs`, `timing.rs`, `index.rs`) hold up for the inputs
their commits name. The findings that matter are three security fixes that a neighbouring
input still gets past (1, 2, 3).

## Findings, most serious first

### 1. Export still saves an earlier click's answer when it arrives after the later click
- Commit `a556abd`, `app/src/shell/Screens.tsx:1423-1436` and `:1522-1526`.
- Sequence: untick "Redact secrets", click Export on a big session (the server renders
  off its lock, it can take seconds); tick "Redact secrets" and click Export again (the
  button is never disabled), or press Esc, reopen Export and click. The first answer
  (not redacted) arrives next: `asked` is true, the session matches, it is saved as the
  redacted export. The second answer then stays in the store.
- Lines: `useBoard.setState({ exported: null }); setAsked(true); api.send(...)` and
  `if (!asked || !exported || exported.session !== session) return;`. Nothing ties an
  answer to its request: clearing the store only removes answers that have already come.
- Sure: certain by reading. By its commit message, the test covers only an answer that
  arrived before the second click (the test was not read).
- Smallest fix: the `export` frame and its answer carry no request id today
  (`frames.rs:287`, `:825`; the off-lock path in `hub.rs` sends the answer without
  `with_req`). Add an optional `req` to the frame, echo it on the answer, keep the last
  one sent in a module-level variable (not component state: Esc and reopen must not
  lose it), and save only the answer that carries it. Disabling the button while
  `asked` closes the double click but not Esc and reopen.

### 2. The home folder's secrets are still previewed in two cases (and a third the owner chose)
- Commit `2830189` (and `a87b245`), `crates/core/src/project.rs:128-134`, `:172-186`;
  caller `crates/core/src/protocol/hub.rs:1101`.
- (a) The project folder is above the home folder (a session started in `/Users` or `/`,
  or a replayed archive whose log says `cwd: "/"`): `home_hidden` returns false at
  `if root != home { return false; }`, so `~/.ssh/id_ed25519` and `~/.aws/credentials`
  are read.
- (b) Hidden files directly in the home folder are read (`parts.next().is_some()`):
  `~/.netrc`, `~/.git-credentials`, `~/.npmrc`, `~/.pgpass`, `~/.zsh_history`. This one is
  not a defect of the commit: `docs/DECISIONS.md` (2026-12-22, issue 39, "the two choices
  as built") logs it, naming `~/.netrc` and `~/.npmrc`. It is here for the owner to see
  the list once more.
- (c) `~/.claude.json` (Claude Code's own file, beside the folder in `never`; it can hold
  MCP servers' `env` keys and account data) is one of those hidden files, so it is read.
- Lines: `if root != home { return false; }` and
  `parts.next().is_some() && first.is_some_and(|c| c.as_os_str().to_string_lossy().starts_with('.'))`.
- Sure: certain by reading for the logic. What `~/.claude.json` holds on the owner's
  machine was not looked at (a guess from Claude Code's format).
- Smallest fix: in `home_hidden`, replace `root != home` by `!home.starts_with(&root)`
  and strip the prefix `home` (not `root`) from `real`; treat a hidden file of the home
  folder like a hidden folder (drop the `parts.next().is_some()` condition, or keep a
  short allow-list), and add `<home>/.claude.json` to `never` in `hub.rs:1101`.

### 3. A JSON export keeps part or all of a value under a secret's key
- Commit `2919425`, `crates/core/src/export/redact.rs:674-691` (`redact_field`), rule
  `secret-field` at `:80-83`.
- Input: `{"password": "correct horse battery"}` in a tool's input gives
  `"[REDACTED:secret-field] horse battery"`; `{"password": "p&ss w0rd"}` or
  `{"api_key": "ab\"cdefgh"}` gives no match at all (the rule's value is
  `([^"'&\\\s]{4,})`, so it stops at a blank, a quote, `&` or a backslash, and needs four
  characters before one) and the whole value stays.
- Lines: `Some(format!("{}[REDACTED:{name}]{}", &value[..a], &value[b..]))`.
- Sure: certain by reading (the regular expression). This is the old `secret-field`
  rule's limit, which the text pass before `2919425` had too: the commit did not bring
  it, it carried it over to the one place where the whole value is in hand. `cbebd3f`
  fixed the same defect for `NAME="correct horse battery"` an hour later, but not here.
  Still open at `HEAD`: `a8e8f40` (after the range) adds `redact_fields` for a call's
  line, and it calls the same `redact_field`.
- Smallest fix: in `redact_field`, when the key matches the rule's name part and the
  value is four characters or more and does not start with `[REDACTED`, replace the whole
  value.

### 4. Of two live processes on one session, an idle one updated later hides a working one
- Commit `e21743e`, `crates/core/src/follow/status.rs:186-211` (`scan`), line 197.
- Sequence: process B starts a long turn at 10:00 (`busy`, `statusUpdatedAt` 10:00);
  process A on the same session finishes at 10:05 (`idle`, 10:05). `scan` takes the file
  with the newest `statusUpdatedAt`, so the tab says "your turn" (and "Claude finished" is
  notified) while B works until B's status next changes. `live_sessions` uses the same
  rule, so the running list agrees with it.
- Lines: `if newest.as_ref().is_none_or(|n| updated(&d) > updated(n)) { newest = Some(d); }`.
- Sure: certain by reading for the rule; how often two processes share a session is the
  owner's to say (the commit's own first test is this case with the times the other way).
- Smallest fix: rank by state first (waiting, then busy, then idle), then by time.

### 5. Frames held while disconnected grow without end and are replayed one by one
- Commit `8c55248`, `app/src/transport/ws.ts:61`, `:82`, `:139-141`.
- Sequence 1: the board stays disconnected (the server stopped; or `refused`, after which
  nothing is ever sent) and the user moves dividers: `Shell.tsx:456` sends a `layout_put`
  of `last` 500 ms after every change; each is pushed, none replaces an earlier one. On
  the next connection every one is sent, each a write to the database.
- Sequence 2 (the question asked: can a stale layout replace a newer one from another
  window?): yes, but no more than a connected window already does. `scoped("last")`
  (`app/src/lib/window.ts:11`) is `last` for the app's main window and for every browser
  tab, `last:<label>` for the app's other windows. So a browser tab that reconnects
  sends its held `last` over the one the main window saved since; the same tab, while
  connected, replaces it at every change anyway (last writer wins), and what it sends is
  the layout it shows now. A window that is open is not changed by it (a layout is read
  once per connection). The same holds for a named layout and for a settings key.
- Lines: `else if (frame.type === "layout_put" || frame.type === "settings_put") this.held.push(frame);`
- Sure: certain by reading for both; only the growth is a defect.
- Smallest fix: keep one held `layout_put` per `name` (replace it) and merge held
  `settings_put` values into one frame; drop what is held on `refused`.

### 6. The main thread's answer forgets calls: a result that does come later is an orphan
- Commit `e21743e`, `crates/core/src/adapter/claude/assistant.rs:53-62`;
  `crates/core/src/adapter/claude/result.rs:56-59`.
- Sequence: the same session open in two processes (the case this very commit handles in
  `status.rs`, and `cd5877d` tests two writers on one log): process A runs a long command,
  process B answers a prompt with `end_turn`; A's pending call is forgotten. A's result
  then arrives: counted as `orphan-result` (a false "log format changed" count), built
  with no call (no duration, no tool name), and `after_result` gets `None`, so a to-do
  update or a background task start from that result is lost. The calls slice still pairs
  it by id, so the commands pane shows it right.
- In a single process I found no way for a real result to follow a main-thread
  `end_turn` text: a queued prompt (the case of `998fe5e`) puts the result before the next
  answer. The timing and calls slices track their own pending calls and are not touched by
  this change; the follower's `waiting_since`, `doing()` and `waiting_on()` read the
  adapter and now agree with it.
- Lines: `if ended && answered && !env.sidechain && !is_error { self.calls.retain(|c| c.sidechain); }`
- Sure: likely for two processes; a guess that it matters in practice.
- Smallest fix: none needed for one process. For two, keep the forgotten ids in a small
  bounded set and do not count their late result as `orphan-result`.

### 7. A notes pane stays "loading…" and read-only for ever when `notes_get` gets no `notes` answer
- Commit `bd61c5c`, `app/src/panes/notes/index.tsx:124`, `:165`; `app/src/store/apply.ts:331`;
  server `crates/core/src/protocol/requests.rs:64-70`.
- Inputs: no database (`request` answers `no_store`, never a `notes` frame); a failed
  read (`.logged()?` gives no answer at all); a subscription with no session.
  `notesLoaded` is set only by a `notes` frame, and nothing asks again until the session
  or the connection changes.
- In the normal paths it does load: the request is sent only while the connection is
  open, after the `subscribe`, and again after every switch (the `generation` in the
  effect's list), including a replay started again (`8c7dfba`).
- Lines: `if (!loaded) return;`, `readOnly={!loaded}`, and the only place that sets it,
  `return { notes: f.text, notesLoaded: true };`.
- Sure: certain by reading. Narrow: with no database a save would fail too, but the pane
  says "loading…", not why.
- Smallest fix: in the notes pane, when an error `no_store` (or any error for this sub)
  arrives after the ask, say "notes cannot be read" instead of "loading…"; or have the
  server answer a failed `notes_get` with an error frame.

### 8. A call whose result never comes is now counted as tool time up to the turn's end
- Commit `998fe5e`, `crates/core/src/state/timing.rs:84-93`.
- Sequence: two calls start at second 2; one gets its result at second 10, the other
  never does; Claude writes text until second 60; the next prompt. The dead call is
  credited `last.end_ms - start` = 58 s of "bash", the tools' sum is 66 s for a 60 s
  turn, and "model" is 0 (`saturating_sub`). Before, the dead call was forgotten and the
  model had 52 s.
- Lines: `*last.tools.entry((*kind).to_string()).or_default() += (last.end_ms - *start).max(0) as u64;`
- Sure: likely (by reading; it needs a call with no result and later events in its turn).
- Smallest fix: give the old turn the time so far only when the result does come (keep
  the start, and at the result split at the prompt's time), or skip calls the adapter no
  longer waits for.

### 9. The status reader's scan: the cost is bounded, but it is paid per followed running session
- Commit `e21743e`, `crates/core/src/follow/status.rs:159`, `:186-205`.
- Each read (once a second per follower, `STATUS_EVERY`) now reads and parses every
  `*.json` in Claude Code's sessions folder, and for each file of this session asks the
  system whether the pid lives and reads the `.ended` mark. Before, a running session
  read one file. A session with no live file was already scanned every second, and
  `live_sessions` reads the same folder once a second too. So the new cost is (followed
  running sessions) × (files in the folder) small reads a second; the folder holds one
  file per Claude Code process plus any left by a crash.
- Lines: `let found = self.scan();` (no cached file any more) and
  `for path in json_files(&self.sessions_dir) { match read_live(&path, &self.session_id) {`.
- Sure: certain by reading; not measured.
- Smallest fix, if it shows in `make measure`: read the folder once per hub tick and hand
  the parsed files to every reader.

### 10. `release_held` reads every setting from the database on every tick while one orphan notifier holds
- Commit `a42b6b9`, `crates/core/src/protocol/hub.rs:2275-2312`, line 2292.
- With nothing held it only walks the notifiers (cheap). During quiet hours, once a
  session that held notices is no longer followed, each tick runs `all_settings()` (a
  query of the whole settings table) until the quiet hours end, all night.
- Lines: `let settings = self.all_settings();`
- Sure: certain by reading; the cost is one small query per tick.
- Smallest fix: do it at most once a minute (the quiet hours are judged by the minute).

### 11. On Home, the board's own keys that are not screens no longer act
- Commit `8601c87`, `app/src/shell/Shell.tsx:532-538`.
- With Home open, theme, density, layout, `follow_newest`, `copy_board`, the pane menu
  and the replay keys are dropped (anything not in `OVER_A_SCREEN` and not `home`). The
  block itself is needed: with `view` null, `actionFor` (`app/src/lib/keys.ts:461`) still
  gives the "entries" and "board" keys (ArrowDown, Enter, z), which would reach the
  hidden pane. It is only wider than "the panes take no key".
- Lines: `if (ui.home && action != null && action !== "home" && !OVER_A_SCREEN.has(action)) return;`
- Sure: certain by reading; whether the owner wants theme or follow-newest on Home is a
  choice.
- Smallest fix: block only the actions that act on a pane (zoom, close, filter, move,
  turn keys), or allow a named list on Home.

### 12. With a screen open, Enter and Space on a strip button do nothing
- Commit `74503bc` (it widened an older rule), `app/src/shell/Shell.tsx:490-494`.
- `.screen` is `inset: 48px 24px 24px` (`shell.css:895`): the strip stays visible. Tab to
  a strip tab, press Enter: `control && !control.closest(".screen")` takes the press.
  Before today this was already so for a keyboard-focused button; today it is so for any.
- Lines: `if (ui.screen != null && control && !control.closest(".screen")) { e.preventDefault(); return; }`
- Sure: likely (read, not tried in the app).
- Smallest fix: take the press only when the control is inside the board's own element
  (the panes and Home), not anywhere outside `.screen`.

### 13. The session-id floor on Windows: a name of blanks and dots
- Commit `a87b245`, `crates/core/src/protocol/hub.rs:714-719`,
  `crates/core/src/store/archive.rs:716`, `:736`.
- Input: the id `" ."` or `" "`: it passes (not empty, no dot first, no separator). On
  Windows a path's last name loses its trailing dots and blanks, so
  `remove_dir_all(dir.join(" ."))` may be the archive folder itself, the defect the fix
  was for.
- Lines: `!session.is_empty() && !session.starts_with('.') && !session.contains(['/', '\\', ':']) && !session.contains("..")`
  and `let _ = std::fs::remove_dir_all(dir.join(session_id));`.
- Sure: a guess (Windows path rules, not tried). On macOS and Linux it names nothing.
- Smallest fix: allow only `[A-Za-z0-9_-]` (every real id is a UUID or `agent-…`), in
  `safe_id`, in `delete_session` and in `routes.rs`.

### 14. `ccboard serve`: Ctrl+C while the server starts no longer ends the process
- Commit `8b55ecd`, `crates/serve/src/lib.rs:123`; `crates/cli/src/serve.rs` (the watch is
  made before `start`).
- From `Stop::watch()` the signals are kept, and nothing reads them until `stop.wait()`.
  If `start(cfg)` or the `tailscale` step hangs, Ctrl+C and SIGTERM do nothing.
- Lines: `let stop = ccboard_serve::Stop::watch().context(...)?; let running = start(cfg).context(...)?;`
  and, much later, `stop.wait()`.
- Sure: likely by reading; it needs a start that hangs.
- Smallest fix: none unless it is seen; a second signal could exit at once.

### 15. The indexer's copies of calls during `index_file`
- Commit `84a8a10`, `crates/core/src/store/index.rs:87-91`.
- `index_file` feeds a whole archive and flushes once, so every call of the session is
  held as a `CallEntry` (up to eight lines of 1,000 characters each) until then. The
  events of the whole file are in memory at that point anyway, so this adds at most a
  fraction. In the recorder the copy is one clone per changed call between flushes.
- A call pushed out of the state (after 5,000 newer ones) whose result comes later keeps
  "running" in the table: the calls slice returns no delta for it.
- Lines: `if let Some(c) = self.state.calls.get(key) { self.pending.calls.insert(key.clone(), c.clone()); }`
- Sure: certain by reading; small.
- Smallest fix: none needed.

### 16. A pane's selection: `call` and `file` are any string of any length
- Commit `a87b245`, `app/src/userPanes/index.tsx:48-49`.
- The frame can no longer carry another type or subscription (fixed: the keys are picked
  one by one and `type`, `sub` come last in `Board.tsx`). What is left: a pane with no
  permissions can send megabytes in `file`, which goes to the server and to every board
  on the session.
- Lines: `...(typeof call === "string" ? { call } : {}), ...(typeof file === "string" ? { file } : {}),`
- Sure: certain by reading; low.
- Smallest fix: refuse strings over about 4,096 characters.

### 17. A background task's output path ends at the first ".output" of the line
- Commit `2ef5cc4`, `crates/core/src/adapter/claude/background.rs:121-125`.
- Input: a folder named `x.output.d` (the path is cut there, as before for the first
  word), or a message with no path ending in `.output` whose sentence mentions ".output"
  later on the line (the "path" is then half a sentence; before it was none).
- Lines: `let line = rest.lines().next()?; let end = line.find(".output")? + ".output".len();`
- Sure: a guess.
- Smallest fix: take up to the last `.output` that is followed by a blank, a `.` and a
  blank, or the end of the line.

## Not verified (no finding)
- `never` and `home_hidden` compare paths by exact case (`project.rs:128`,
  `real.starts_with(d)`). With the home folder as project, a path typed in another case
  (`library/application support/ccboard/server.json`) would get past `never` only if
  `canonicalize` keeps the case as typed on macOS; I believe it returns the stored case,
  so probably no gap. A test with such a path would settle it.

## Looked at and found sound
- `0977bf8` (history answer dropped after a switch): the worker carries the session id;
  the board's request ends after 10 s (`transport/history.ts`). A→B→A delivers, rightly.
  On the board, panes are keyed by the subscription's `generation` (`Board.tsx:197`), the
  messages pane drops a late answer (`gone`), and `useOldOutputs` matches by call id.
- `8c7dfba` (replay again greeted once): the replay's key is per client and subscription,
  so skipping `switched` for a `Replay` frame loses nothing.
- `fill_followed` (`e21743e`): only when the follower's status is inferred and the pid is
  the row's.
- `460878e` and the `~` rule in `a42b6b9`: quoted words (`'EOF'`, `"EOF"`, `\EOF`),
  `<<-`, backticks and `$(` behave as the commit says; `$((1+1))` is read whole (a false
  alarm at most).
- `cbebd3f`: the three value forms; `secret_of` changes no other rule at this commit
  (the others have one group).
- `2919425`: the JSON document pass handles `turn` as `render` does, and keys are
  cleaned; it always parses (it is serialised by serde).
- `ccc26be`: every reader of `args.url` in the page pane goes through `argsUrl`;
  `localhost` for `127.0.0.1` is another origin to the browser, so it cannot reach the
  board.
- `11bd792`: the module's listener runs before each bridge's; an answer someone waits
  for is not dropped.
- `d8e0781`, `be01ce8`, `60d95de`, `ec5482e`, `fe2c0ed`, `b093979`, `92bc0b5`, `e91dbc9`
  (the preview still checks `file.path !== path`), `05b73fe`, `61e6f29`, `964270c`,
  `5c095af`, `475fa78`.
- The three Shell commits do not undo each other: Escape closes a screen, then Home, then
  a zoom, then the filter box.

## Tests
- Of the test files read in full (those of `e21743e`, `998fe5e`, `2919425`, `460878e`,
  `8c55248`, `8601c87`, `2830189`, and the inline ones of `cbebd3f`), none was
  found that cannot fail. The others were not read. `keys34.test.tsx` (`74503bc`) mocks
  `Element.matches` to stand for a click-focused button: it asserts the implementation's
  way of asking, not a browser's behaviour.
- `a556abd`'s test, by its commit message (the test itself was not read), covers only the
  answer that arrived before the second click (finding 1).
- `e21743e`'s status tests use the test's own pid for both files, which is right for
  "alive" but cannot tell two processes apart (finding 4 is not covered).

## Coverage
Read fully (diff and the code around it): `0977bf8`, `a87b245`, `a42b6b9`, `8c7dfba`,
`998fe5e`, `84a8a10`, `8c55248`, `a556abd`, `bd61c5c`, `ccc26be`, `2919425`, `cbebd3f`,
`460878e`, `e21743e`, `2830189`, `0796f2c`, `8601c87`, `11bd792`, `ec5482e`, `74503bc`
(the Shell part), `d8e0781`, `61e6f29`.

Skimmed (the source diff read, the surrounding code or the tests not, or only partly):
`8b55ecd`, `475fa78`, `2ef5cc4` (not `scripts/check-links.mjs`), `be01ce8`, `60d95de`,
`fe2c0ed`, `b093979`, `92bc0b5`, `e91dbc9`, `05b73fe`, `964270c`, `5c095af`, `6b2d95d`
(its three code lines), and the test files of most commits (read in full only for
`e21743e`, `998fe5e`, `2919425`, `460878e`, `8c55248`, `8601c87`, `2830189`).

Not reached (tests only, not read): `cd5877d`, `0013730`, `952734d` (its six lines seen
in passing), the moved `held_hub.rs` of `74503bc`, `hub_slow_history.rs` of `0977bf8`,
the hub tests of `a42b6b9`, `8c7dfba` and `e21743e`.

Skipped as asked (docs, TODO, CHANGELOG only): `da96d92`, `c7514e3`, `81a2296`,
`2b9083b`, `81d6a48`, `fe3a17e`, `2fe7f5c`, `3a52230`, `521e455`, `0d1b580`, `e665026`,
`72becc0`, `2672f7a`, `2035ad1` (of its two unapplied patches the timing one was read,
so that it is not reported as a defect; the findings-order one was not).

Not reviewed: the commits after `2035ad1` now on `dev` (at least ten).
