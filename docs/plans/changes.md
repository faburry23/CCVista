# Suggested changes, for the owner to triage

> Written 2026-12-11 with the features map ([docs/FEATURES.md](../FEATURES.md)): what a
> whole-codebase read by eight area reviewers suggests changing in the code or the
> architecture, with the evidence. Nothing here is decided; the owner picks, and a picked
> item becomes a step in `steps.md` or a note in `owner-notes.md`. Numbered, never ticked:
> status lives in TODO.md. Every `path:line` was checked against the tree on 2026-12-11;
> line numbers move, search for the name.

**How to read.** *Blocks v1*: a user hits it in the first week, or it loses data or a
promise SECURITY.md makes. *Before v1*: real, narrow, an hour or two each. *After v1*:
architecture and test-shape items, worth doing once the screens are settled. Within a
group the order is by how many features an item touches. The feature ids are the map's.

## A. Blocks v1

### A1. "New window" and "Edit rules…" do nothing in the app: the serve shell wrapper does not forward two methods
- **What:** `crates/serve/src/webhook.rs` `impl Shell for WebhookShell` forwards nine methods
  (`:71-107`) but not `new_window` nor `open_path`; the trait's empty defaults run instead
  (`crates/core/src/shell.rs:76`, `:80`). Every host shell is wrapped (`crates/serve/src/lib.rs:145`),
  so `AppShell::new_window` and `AppShell::open_path` are never called from the hub
  (`crates/core/src/protocol/requests.rs:389-395`), while the board sends both in the app
  (`app/src/shell/Strip.tsx` `answerNew("window")`, `app/src/shell/Screens.tsx` Edit rules…).
- **Why the tests pass:** the hub tests use a test shell directly
  (`crates/core/tests/hub.rs::a_new_window_frame_reaches_the_shell_with_its_session`,
  `::open_path_opens_only_a_file_in_the_app_folder`); the wrapper's own test
  `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` lists eight names.
- **Fix:** two one-line forwards; extend that test's `Recording` shell and expected list with
  both names; a comment on the trait that wrappers must forward every default method. Features
  F-34, F-26, F-09. Effort: small.

### A2. `ccboard clean --archive-days 0` or `--archive-max-mb 0` deletes the archive
- **What:** `crates/cli/src/queries.rs:450-458` passes `Some(0.0)` to `clean_archive`, which
  reads it as "older than 0 days" / "over 0 MB" (`crates/core/src/store/archive.rs:647-666`):
  every session not held, kept or updated in the last 24 h goes. SECURITY.md's row says "0 for
  no limit" (`crates/core/src/footprint.rs:306-307`); the hub maps 0 to None (`hub.rs:1607-1614`),
  the command does not.
- **Fix:** map `<= 0.0` to None in the CLI (or inside `clean_archive`), with a test in
  `crates/cli/tests/cli.rs`. F-20, F-39. Effort: small.

### A3. The HTML export loads external images
- **What:** `crates/core/src/export/html.rs:85-100` rewrites `Tag::Link` only; an image in an
  answer or a note (`![](https://host/pixel.png)`) passes through as `<img src>` and is fetched
  when the file opens, against "self-contained, no external assets" (EXPORT.md, the
  2026-12-02 decision).
- **Fix:** drop images, or keep `data:` ones only, in `markdown()`; a test in
  `crates/core/tests/export.rs`. F-25. Effort: small.

### A4. The macOS deployment target disagrees: `.cargo/config.toml` 10.13, `tauri.conf.json` 10.15
- **What:** `.cargo/config.toml` sets `MACOSX_DEPLOYMENT_TARGET = "10.13"`; `tauri.conf.json:21`
  says `10.15` (phase 1.4). The Cargo reference ("Configuration", `[env]`) says a variable
  already set in the environment is not overridden unless `force = true`, and the file's own
  comment says Tauri passes the minimum as this variable: so under `tauri build` 10.15
  applies and under `cargo build -p ccboard` 10.13. The C crates rebuild between the two
  runs, which the file exists to prevent, and the sidecar is built for another minimum than
  the app. To see it: `MACOSX_DEPLOYMENT_TARGET=10.15 cargo build -p ccboard` after a
  `make build` recompiles ring and libsqlite3-sys.
- **Fix:** `10.15` in the config, a DECISIONS line (the 2026-12-05 · 4.4 line says 10.13).
  F-38. Effort: trivial.

### A5. A rule the user turned off fires again after Claude Code replaces or truncates the log
- **What:** `crates/core/src/follow/follower.rs:455-457` `Follower::restart` builds
  `Watchers::default()` and copies back only `risk.rules`: `RiskWatch.overrides`
  (`rules.enabled`, `rules.<name>.level/notify`) and `Watchers.on` (the three switches) return
  to defaults. The hub's `switched()` (`hub.rs:1663`, `:1869`) re-greets with the same
  follower and does not call `configure` again (only at build and on a `settings_put`).
- **Fix:** `restart()` keeps `watchers.on` and `watchers.risk.overrides`, or the hub
  reconfigures in `switched`. Test: a follower with a rule off, truncate the log, poll, assert
  no finding. F-07, F-09 to F-12. Effort: small.

### A6. A client dropped while its subscription is being built leaves a followed, recorded entry for ever
- **What:** `hub.rs:472-479` runs the Build off the lock; if the client went away meanwhile,
  `install` adds the follower (`hub.rs:1115-1117`, `:1146-1148`) to an entry with no
  subscriber and `empty_since: None`, so the idle close never fires. Reachable on a big log:
  `last_seen` is set before the Build and the client's pings queue behind it.
- **Fix:** in `subscribe`/`replay`, when `clients.get_mut(&id)` is None after the Build, call
  `release(&key)` or set `empty_since`. Same place: `hub.rs:477` ignores `install`'s `true`,
  so other subscribers of a `none` entry are not re-greeted when a session appears through a
  `receive`-side Build; call `switched(&key)` when it returns true. F-28. Effort: small.

## B. Before v1

### B1. The linked board misses two scroll cases
- A delta that makes the last entry taller without adding one (a running command's growing
  output, a test run's counts) does not re-anchor the list while following:
  `app/src/lib/VirtualList.tsx:82-87` re-anchors on `items.length` only (SPEC E.4's last rule).
  Fix: also re-anchor on `v.getTotalSize()` growth while `atLatest`.
- A scrollbar drag is not a user scroll (`VirtualList.tsx:60-74`, `:148-150` arm on wheel,
  touch, key only, as plan 3.11 said): it neither pauses nor places the turn. Fix: arm on
  `pointerdown` over the list too. F-48, every reading pane.

### B2. Two sessions side by side: the subscription's following and its leaf leak
- `app/src/lib/subs.ts:54-69` `backToMain` does not call `followSub(sub)`: the pause timers
  in `lib/follow.ts` keep ticking for up to 20 s and `useUi.follow[sub]` stays; `nextSub`
  hands the same name out again, so a session shown within those 20 s inherits a pause it
  never started. Fix: `followSub(sub)` and delete `follow[sub]` in `backToMain`.
- `showHere` on a leaf that already has a `sub` does not release the previous one
  (`PaneMenu.tsx:376`, `:397` call it without `backToMain` first). Fix: `backToMain(path)`
  first when `here?.sub`. F-44, F-48.

### B3. Hiding the pinned tab is undone by the pin's return
- `app/src/shell/Strip.tsx:616-625` `hideTab` keeps `pinned` while `closeTab` (`:607`) unpins;
  `usePinReturn` then follows the pin after `follow.return_seconds`, and `follow()` (`:142-145`)
  removes the id from `hiddenTabs`. Fix: unpin on hide, or refuse to hide the pinned tab. F-42.

### B4. A divider drag can stick
- `app/src/layout/Board.tsx:310-329` `Divider` listens on `window` for `pointermove`/`pointerup`
  with no `setPointerCapture`, no `pointercancel`, no `preventDefault`: released over the web
  page pane's native webview (not DOM) or outside the window, `pointerup` may never come and
  the divider follows the mouse until the next click. Fix: capture the pointer on the divider,
  handle `pointercancel`. F-45, F-80.

### B5. Requests without an id: four screens cannot tell whose error or reply they got
- `error` frames carry no request id (`store/apply.ts:135-138`), so: `useFileDiff` pairs by
  "an error newer than the last one I saw" (`lib/OpenMenu.tsx:147-157`); the sessions screen's
  `askedDelete` never resets after a successful delete (`Screens.tsx:1084-1108`; the next
  `bad_frame` from anything says "not deleted"); a refused `replay` has no error path at all
  (`Search.tsx:86-102`, `lib/replay.ts:30-58`; `jumpTo` never clears); "Edit rules…" waits for
  any `rules` reply (`Screens.tsx:843-860`). The export screen solved the same shape with a
  marker. Fix (one change, four users): a `req` on these requests echoed on `error` and on the
  reply, as `query` has. F-26, F-52, F-27, F-09, F-22. Effort: medium, server and board.

### B6. One `sessions` store field, three askers
- Home, the sessions screen and the pane menu's archived list all send `sessions` and read
  `useBoard.sessions` (`Home.tsx:146`, `Screens.tsx:1014`, `PaneMenu.tsx:236`): a reply for
  one filter lands in the others. Fix: with B5's `req`, or a field per asker. F-43, F-52, F-45.

### B7. The hub does file and database work under its lock
- `sessions_reply` walks the whole archive (`requests.rs:345` `archive_bytes`) and stats every
  row (`:340` `mark_kept`) on every `sessions`, keep and delete frame: with a 2 GB archive of
  thousands of tool-result files, a directory walk under the lock per keystroke in the
  sessions filter. Fix: cache the size (recompute on the recorder's tick or after a delete).
- `clean_archive` runs under the lock hourly and at `clean_now` (`hub.rs:1619-1627`): walks,
  deletes files and rows. Fix: a worker like the recorder's takeover.
- `Recorder::poll` (file copy, meta write, index inserts) runs under the lock every tick for
  every recorded entry (`hub.rs:1660`), bounded by `MAX_READ_PER_POLL` (64 MB worst case).
- `find` runs a settings SELECT per entry per second (`hub.rs:1273` before the early-outs);
  `setting_u64` every 5 s per entry (`hub.rs:1954`), `all_settings` per delivery (`:2097`),
  `compaction_share` per cost change (`:1696`). Fix: read settings once per tick.
- `system.rs:22` samples CPU and memory under the lock once a second. F-28, F-20, F-19, F-14.

### B8. Reconnect with the backoff reset too early
- `app/src/transport/ws.ts:59` sets `attempt = 0` in `onopen`, before `welcome`: a server that
  accepts the socket and closes it for a non-4403 reason is retried every second for ever.
  Fix: reset on the first frame. F-40.

### B9. User panes
- Every user pane is registered `timeline: false` (`app/src/userPanes/index.tsx:376`), so
  `atLatest` is fixed to `true` (`Board.tsx:125-128`) and a reading user pane never sees a
  pause, though USER_PANES.md and the SDK type it as the board's state. Fix: take `timeline`
  from the manifest, or say in the docs that user panes are never linked.
- The SDK's re-`init` does not call the typed listeners (`sdk/pane-sdk/src/index.ts:216-219`):
  a pane drawing from `onSlice`/`onEvents` keeps the old session after a switch. Fix: call
  each listener set once after `init`.
- The keys editor cannot see user-pane keys (SPEC 9.2 declares them in the manifest; the
  registry `lib/keys.ts` lists built-in panes only). F-56, F-50.

### B10. Panes that break a shared rule
- `agents` `pick` does not `pause()` (`agents/index.tsx:124-127`); every other list pane does
  (E.1.2). One line.
- `errors` feeds a grouped list to `useNewDivider` and `userTop` (`errors/index.tsx:240-250`,
  `:256`, `:371`): the divider index assumes append order and a user scroll places the board
  by group position. Fix: compute the divider by id set, or mark errors `timeline: false`.
- `tasks`/`agents`/`history` `expand` acts on cursor-or-last or `rows[0]`
  (`tasks/index.tsx:158-161`, `agents/index.tsx:122-123`, `history/index.tsx:96`) instead of
  `currentOf(shown, reveal, cursor)`: Enter after a jump from another pane opens the wrong entry.
- `turns` has no `copy` key (`turns/index.tsx:141-142`); SPEC 3.3 promises `y` copies the prompt.
- Declared slices differ from read ones: commands reads `diffs` (`Full.tsx:242`), notes reads
  `turns` (`notes/index.tsx:38`): the edge and unread dot miss those changes. Declare them.
- `useProject` re-sends `project_files` on every edit of a new file (`files/index.tsx:211-215`):
  a full directory walk per touched file on a 20,000-file project. Debounce or cache on the server.
- Stale `sub` in `useOldOutputs.fetch` (`commands/data.ts:109-119`) and tasks' `task_output`
  polling (`tasks/index.tsx:147-153`) when a leaf's subscription changes without a remount.
  F-78, F-64, F-69, F-76, F-61, F-58, F-75, F-66.

### B11. `none` leaves the selection; a reconnect while the session ended loses the banner
- `store/apply.ts:223-231` the `none` frame keeps `selection`; one line. F-41.
- After a reconnect (FRESH resets `ended`, `liveKnown`), a same-id `session` frame does not
  re-derive `ended` from the first `live` list (`apply.ts:68-71`, `:139-166`): the "This
  session ended" banner is lost. Fix: compare the first `live` of a connection with
  `subs.main.session.id`. F-42.

### B12. Notifications
- `Inner.notifiers` is never pruned (`hub.rs:257`, `:2384`): a `HashSet` of every call id per
  session for the life of the app; `away` notices of a closed session are never summarized.
  Fix: drop the notifier when the last entry on that session is removed (`hub.rs:1475-1477`),
  releasing `away` as a summary. F-13, F-14.
- SPEC 3.7 and E.2.2 promise a click "brings the board to the front on that session"; the app
  shows the last-focused window only (`app/src-tauri/src/shell.rs:47-58`). A DECISIONS line
  narrowing it, or pass the session through `tray::show`'s hash. F-13.
- `settings_put` replies to the sender only (`requests.rs:174-176`) while `put_settings`
  broadcasts: with two windows the other window's Settings screen is stale. F-24, F-34.

### B13. Desktop app
- `app/src-tauri/src/lib.rs:63-67`: a failed `windows::build` during restore aborts `setup`
  with `?`; a bad `windows.open` (it travels in `ccboard config export`, `config.rs:19`) can
  stop the app from starting. Fix: dedupe, warn and continue; consider leaving `windows.open`
  out of `config::kept`. F-34, F-24.
- `shell.rs:98-104`: a failed write after the save dialog is silent to the user and runs on the
  main thread. Notify as `menu.rs:325-329` does. F-25.
- `crates/cli/src/ps.rs:112`: 1 s between TERM and KILL is shorter than the app's own quit
  (`lib.rs:143` waits 2 s); `ccboard ps --kill` can hard-kill mid-quit, losing `windows.open`
  and leaving `server.json`. Poll for exit up to 3 to 5 s. F-39.
- The board page is served with no `Content-Security-Policy` (`crates/serve/src/routes.rs:109-115`;
  `tauri.conf.json:14` `"csp": null`); only `/panes/` files get one. SECURITY.md promises none,
  so a gap in the promise, not a broken one; the inline style and script budget needs checking
  first. F-30.
- `release.yml`'s `tauri-action@v1` inputs are unverified (TODO 127); the two steps duplicate
  everything but the env block. F-38.

### B14. Windows paths in the editor link
- `app/src/lib/editor.ts:31-33` `encodePath` splits on `/` only: `C:\Users\…` becomes
  `C%3A%5CUsers…` inside `vscode://file/`. CI builds Windows. F-26.

### B15. Capped slices that are not capped
- `Web.entries` (`state/web.rs:45`), `Tests.runs` (`state/tests.rs:37`), `Background.tasks`
  (`state/background.rs:54`) and per-file `Touch.versions` (`state/files.rs:54`) grow without a
  cap, against SPEC E.9.2's "newest 5,000"; `web` and `background` also look up by linear scan
  per result. Make `web` and `tests` `Keyed` with `MAX_ENTRIES`. F-04, F-70, F-68, F-69, F-66.

### B16. Documents that make a promise the code does not keep
- SECURITY.md (generated from `footprint.rs:177-182`) misses the `-wal`/`-shm` side files and
  the `hostname` program `Identity::of_this_machine` spawns (`redact.rs:384-388`). F-37, F-25.
- SPEC 3.6's menu list lacks six items the menu has (Debug log, Search…, Save layout as…,
  Home, Copy board as text, Saved layouts…). F-33.
- SPEC 7.3 says `questions` holds the permission prompt and dialog; the code takes them from
  the live status (`questions.rs:1-3`); no DECISIONS line. F-65.
- SPEC 12 does not list `debug.keep_days`/`debug.keep_mb`; SPEC 9.2 says a pane declares its
  keys in its manifest while `lib/keys.ts` owns the list. F-24, F-50.
- `DEFAULTS` in `Screens.tsx:48-83` is the board's copy of SPEC 12 and the core's defaults
  (`notify.compaction_share`, `ARCHIVE_DAYS`…): a default changed in one place shows the old
  value in the other. Short term a sentence in SPEC 12; long term the `settings` frame carries
  the defaults. F-51, F-24.

### B17. Two small repairs declined on 2026-12-11, kept here
- Ctrl+O writes the turn diff and the session diff to one file name
  (`requests.rs` `file_diff`, `format!("{session}-{flat}.diff")`): the second pick rewrites the
  file the editor has open. Name by scope too. `remove_diffs` matches `<session>-` so the
  cleanup is unchanged. F-26.
- "New window" from a browser tab opens `window.location.href` plus `&session=`
  (`Strip.tsx:213-217`): the token was stripped from that address at load (`ws.ts:12-26`), so
  the new tab works only because the browser copies the opener's `sessionStorage`; it also
  inherits the opener's `window` label. Put the token back and drop `window`. F-34, F-40.

### B18. Found by the second pass of the FOL, PRO and PAN reviews
- **`ccboard hook` treats any unknown or missing `hook_event_name` as `SessionStart`**
  (`crates/cli/src/hook.rs:40-54`: writes the pointer, removes `<id>.ended`). If Claude Code
  ever sends another event to the registered command, a session is "started". Untested. F-08.
- **`file_change` reads a whole archived log under the hub lock** (`hub.rs:926`; DECISIONS
  note 11 says so). Move it next to `file_diff` in `Hub::receive`. F-76, F-28.
- **The tests pane calls `fullOutput()` without the leaf's `sub`** (`tests/index.tsx:123`,
  `:283`; the default `"main"` at `commands/data.ts:54`): on another subscription the pane
  never uses its own event ring. Make `sub` required. F-68, F-58, F-44.
- **Agents and approvals have no tile-size test** (SPEC 9.2); one test each. F-78, F-79.
- **The archive's index ignores the risk overrides**: `store/index.rs:263` and
  `archive.rs:98`, `:185` build `Watchers::default()` (built-ins only, no `rules.toml`, no
  settings, no switches), so an archived session's `risk` column and findings can differ from
  what the live board showed. Decide and document, or pass the config in. F-09, F-21.
- **`Batch.replay` is false almost at once for a paced replay** with speed above 0; if the
  board relies on `replay: true` to skip animations during a replay (SPEC 6), it gets none.
  Confirm on the board side. F-27, F-41.
- **`new_window.session` reaches the app unvalidated** (`requests.rs:395`); the app's
  `window_url` filters it (`windows.rs:is_session_id`), so safe today; validate in the hub
  too, as `safe_id` does for ids. F-34.

## C. After v1: architecture

### C1. `Strip.tsx` (976 lines) and `Screens.tsx` (1,609 lines) hold several features each
- `Strip.tsx` holds the follow policy (pure functions and hooks, `:27-396`, `:603-639`,
  `:733-768`) and the strip's UI; the policy is imported by `lib/replay.ts`, `lib/summary.ts`,
  `Home.tsx`, `PaneMenu.tsx`, `Screens.tsx`, `Shell.tsx`. `lib/replay.ts:4` imports from
  `shell/Strip` and `Strip.tsx:12` from `lib/replay`: a cycle that works only while both are
  used inside functions. Split: `shell/follow.ts` (policy, `WORDS`, `elapsed`, `projectOf`),
  `shell/Tabs.tsx`, `shell/Pin.tsx`, `Strip.tsx` (the line, `EndedBanner`, the question).
- `Screens.tsx` holds five screens, `DEFAULTS`, the replay bar and the help loader. Split:
  `Settings.tsx`, `Sessions.tsx`, `Export.tsx`, `ReplayBar.tsx`, `Screens.tsx`; `SessionRow`
  moves to `store/types.ts` (imported by `Home.tsx:14`, `PaneMenu.tsx:25`).
- `Shell.tsx:37-119` `moveTurn`, `labelOf`, `toggleMark`, `nextMark`, `lastTurn` are
  selection and bookmark logic tested only through the whole Shell; `lib/marks.ts`.
- `lib/summary.ts:5-6` imports from `shell/Strip` and `panes/commands/data`: a `lib/` module
  depending upward. F-42, F-51, F-52, F-25, F-27, F-23, F-55.

### C2. The hub's `Inner` is one lock for every feature
- Every request handler, every tick's follower poll, the recorder, the retention, the budget
  check, the system sample and the settings reads run under one `Mutex` (B7 lists the heavy
  ones). The 2026-12-05 review moved the catch-up and `search`/`export`/`file_diff` off it; the
  next candidates are the recorder's poll and the archive walk. The map's F-28 entry carries the
  field-by-field table of who touches what. F-28.

### C3. The board's global stores and module state
- `useBoard`, `useUi`, `useNotice` and `lib/follow.ts`'s `timers`/`drivers` are module-level:
  every test must reset all four (`test/board.tsx:33-39`); one forgotten reset leaks into the
  next test. `subPatch`/`setSub` create a subscription that `apply.ts:65` would drop (asymmetric
  guard, `store/sub.ts:32-42`): a late `setSub("s2")` after `backToMain` resurrects it. F-41.
- `apply.ts:139-166` the `live` case is the most branched function in the store and has no
  unit test (`apply.test.ts`); the Strip tests drive it through the UI. Table-driven tests of
  `liveChange`/`endedNow`/`keptTabs`. F-42.
- `store/slices.ts:28-44` `SHAPES` mirrors the Rust snapshots' field names: a renamed field in
  Rust silently empties a slice on the board. A shared fixture check beyond `mixed.json`. F-41, F-04.

### C4. One rule written in several places
- `is_board` in core `requests.rs:423-426` and app `windows.rs:67-72`; `asRegex` in
  `Search.tsx` and `store/search.rs`; the network-crate list in `Makefile:5`, `ci.yml:84`,
  `deny.toml:11-36`; `keptSetting` (board) and `config::kept` (core); the 20 s default in
  `lib/follow.ts:13` and `store/ui.ts:79`; three size clamps for a leaf (`tree.ts:74`, `:125`,
  `Board.tsx:318`); `Changes` in `files/index.tsx:97-119` re-implements `fileRows`
  (`diffs/index.tsx:183-259`). F-34, F-22, F-38, F-24, F-48, F-45, F-66.

### C5. Index and archive consistency
- `clean_archive`'s row removal is not one transaction (`archive.rs:669-674`), unlike
  `delete_session`; a takeover with no database leaves a permanent index hole
  (`archive.rs:188-192`, `:233-235`, `hub.rs:1753`); `index_file` treats an equal-size rewrite
  as current (`index.rs:288`); an unreadable log is "infinitely old" and first to go, a corrupt
  meta.json loses `keep_projects` (`archive.rs:547-564`, `:637-641`); duplicate bookmark rows
  for one turn through `set_marks` (`notes.rs:95-108`, PK with a nullable `line`). F-20, F-21, F-23.

### C6. Adapter edges
- `ClaudeAdapter::resume` starts with empty pending maps, so a result whose call was before
  the resume offset is counted `orphan-result` and shows in the errors pane's "log format"
  line after history on demand (`adapter/claude/mod.rs:111-116`, `result.rs:56-59`). F-01, F-07.
- A spilled test output defeats the test parser (`content` is the preview); read the summary
  from the spilled file, or parse `toolUseResult.stdout`. **Verify first** on a real result. F-68.
- `reprice` writes `Some(0.0)` for a turn whose model has no saved cost yet (`turns.rs:126-129`);
  the board's median skips nulls, not zeros, so zeros depress it. F-18.
- `mark_stale` stales every earlier turn's running call on each prompt while the other slices
  keep them pending (`calls.rs:101-110`); `timing` and `turns` disagree on a turn's end
  (`timing.rs:95` vs `turns.rs:209-218`); a no-op overwrite counts every line as added
  (`diff.rs:72-77`). F-58, F-72, F-60.

## D. Nice to have, by area

- **FOL:** symlinked project folders compare canonical against Claude Code's text
  (`locator.rs:160` vs `:330`); `Watch::new/wait` has no caller outside tests (`watch.rs:46-86`);
  the hook treats an unknown event as `SessionStart` (`crates/cli/src/hook.rs:40-54`);
  `Follower::seek` on a live follower sets `seek_to` (`follower.rs:566`); level overrides reach
  user rules (`risk.rs:619-622`), decide and document; SPEC 7.2's source order is stale.
- **PRO:** `ReplayPause` lacks the `pace` guard `replay_control` has (`hub.rs:986-994`);
  `webhook_test` spawns an unnamed thread per request (`hub.rs:843`); `tray_owner` stats every
  live log per `send_status` (`hub.rs:2040-2049`); store errors answered with silence
  (`requests.rs:18-31`); `layout_put` unbounded (`requests.rs:124-127`); stale comment on
  `replay_sent` (`hub.rs:203-204`); PROTOCOL.md does not say a typed-but-malformed frame is
  dropped silently nor that `hello.v` is unchecked.
- **STO:** lock and copy errors logged every tick without a said-once guard
  (`archive.rs:120-123`, `:164-167`); `copy_if_grown` is "if size differs" (`archive.rs:440`);
  settings and diag reads open the DB read-write with migrations and a 5 s busy wait before the
  debug log exists (`settings.rs:37`, `:48`, `diag.rs:145`, `paths.rs:135`); `secrets_out`'s
  silent fallback (`export/mod.rs:107-111`); `config::import` stores unvalidated layouts
  (`config.rs:95-98`); `remove_diffs` prefix can cross ids (`archive.rs:735-739`); `search`
  `limit: 0` returns one hit (`search.rs:217`); a punctuation-only pattern scans everything
  (`search.rs:172-175`); the HTML export has no Bookmarks section (`html.rs:480-506`); the HTTP
  export omits notes and bookmarks (`routes.rs:229-247`); `db::quick_check` has no caller.
- **SYS:** `hook_menu.rs:227` the outside-Applications warning is macOS-only; `hook_menu.rs:198`
  mutates a menu item off the main thread (**verify first**); `menu.rs:293-297` an updates
  failure only logs; the debug flag tick is read once at start (`menu.rs:198`); `tray.rs:157-170`
  writes `launch_at_login` at every start; `CCBOARD_COMMIT` can go stale on a same-branch commit
  (`build.rs`); `measure.rs:71-76` a hand-given pid gets `node` as its name; `status.rs:34-39`
  `--any` silently wins over `--project`; `panes.rs:90-95` `open`/`xdg-open` only; the webhook's
  redirect policy is undecided; `routes.rs:306` says "silent" for a timeout the serve crate does
  not have; the version lives in three files (`tauri.conf.json`, the workspace, `VERSION`).
- **BRD:** `jump.ts:88-93` re-flashes on every soft selection while a neighbour scrolls;
  `apply.ts:77-81` rebuilds `subs` even for an empty patch; `find.tsx:286-287` re-subscribes
  `find_next` every render; `transport/history.ts:23` one listener per request for 10 s;
  `main.tsx:46` StrictMode double-sends `subscribe` in dev; the placeholder leaf has no way into
  the menu (`Board.tsx:230-235`); `PaneMenu.tsx:144` keys by label (two sessions of one project
  on one day collide; React warns); "Reset layout" can load a user layout named `default`
  (`PaneMenu.tsx:349-352`); `RunningCard` re-follows the board's own session (`Home.tsx:31-34`);
  the title's "…" can outlive its view (`PaneFrame.tsx:116`); `Export` duplicates `saveAs`
  (`Screens.tsx:1312-1320`) and "exporting…" sticks after a switch (`:1311`); the help's same
  `helpAt` twice does not re-scroll (`Help.tsx:198-200`); no retry after a failed help import;
  `Search` and `Sessions` request per keystroke; `resume.ts:8` escapes `"` only; the Escape
  order in `Shell.tsx:162-169` has six hand-kept layers with four tested.
- **PAN:** `useCostly()` computed three times (turns, recap, cost); `Markdown()` called as a
  plain function (`messages/index.tsx:157-161`) relies on react-markdown being synchronous;
  `drawnMarkdown` cache survives a session switch (`:148`, `:163`); `sideRows`/`fileRows`
  recomputed per render (`diffs/index.tsx:283-289`); `fullOutput`/`drawnText` default
  `sub = "main"` hides a missing argument (`commands/data.ts:54`, `:87`); the page pane is
  `kind: "active"` without `useActiveLoop` (`page/index.tsx:26`), consistent with SPEC 3.5's
  text and not with 9.2's rule; `add_child` failure is a warn with no frame to the pane
  (`app/src-tauri/src/shell.rs:232-236`); `useCanvas` redraws on every render
  (`games/common.tsx:166-179`).
- **ADP/STA:** `FindingLevel::Info` is not in Appendix A (`model.rs:394-395`); `write_diff`'s
  `data.get("content")` branch is dead (`diff.rs:150-153`); `Todos.changed` never pruned
  (`todos.rs:34`); `read_status` treats a failed `git status` as clean (`git.rs:171`);
  `AUTOCOMPACT_SHARE` 0.92 has no source (`cost.rs:18-19`); reminders file under the previous
  turn (`user.rs:91-96` vs `:163-164`); a doc comment split in `status.rs:333-336`.

(the four area reviews still running on 2026-12-11 add their items below when they land)
- **FOL, PRO, PAN, second pass:**
  - `live` is re-broadcast to every client on every cost change of a followed session
    (`hub.rs:1562` compares the whole `LiveSession`, `turns`/`cost_usd` included): compare on
    identity and state, or send turn and cost at a slower cadence. F-42, F-43.
  - `select` crosses live and replay entries of one log (`hub.rs:892-898`, `entries_on` does not
    exclude `pace`); a product call. F-47.
  - The cost pane's `Counters` sends a `spend` frame from a title-row component
    (`cost/index.tsx:129-132`); two cost panes double it. F-67, F-16.
  - The tasks list is not virtualised (`tasks/index.tsx:257`); the history pane's `expand`
    always shows `rows[0]` (`history/index.tsx:96`); the context pane's local hook is named
    `useContext` (`context/index.tsx:39`); `useContextSamples` writes a ref during render
    (`plot/index.tsx:105`); plot is `passive` while SPEC 3.5 calls charts active. F-69, F-76, F-73, F-77.
  - The `system` pane declares a slice name that is not in `SLICES` (`store/types.ts:228-242`)
    and `lib/edge.ts` reads `s.changed["system"]` on the sub while the sample is board-level:
    the pane's edge may never light. F-74, F-46.
  - SPEC 7.7's method list is stale by four (`new_window`, `open_path`, `launch_at_login`,
    `webhook_test`); the `Alert.event` doc (`shell.rs:44`) lists six events while SPEC 12 names
    `budget` and `compaction` as webhook events too; `frames.rs:336-337` lists three shell
    actions of five. F-13, F-15, F-29.
  - The symlinked-project comparison (`locator.rs:160` vs `:330`), `Follower::seek` on a live
    follower, a rush over a 220 MB archive as 30,000 one-line polls (bounded by
    `MAX_READ_PER_POLL`; fine, unmeasured). F-05, F-07, F-27.
  - Help lacks ↑/↓ stepping, expand-all and the commands pane's Ctrl+O; DECISIONS 4.3's sandbox
    list differs from `page/index.tsx:378`; Appendix D's web-pane tile wording; `useBest` keeps a
    score with recording off until reload, unsaid in help. F-53, F-80, F-81.
