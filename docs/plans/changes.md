# Suggested changes, for the owner to triage

> Written 2026-12-11 with the features map; groups A and B worked through on 2026-12-11 and 2026-12-12 (what is left of them says so); ([docs/FEATURES.md](../FEATURES.md)): what a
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

(all six done on 2026-12-11: A1 to A6 are commits on `dev`)

## B. Before v1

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

### B9. User panes (one left)
- The keys editor cannot see user-pane keys (SPEC 9.2 declares them in the manifest; the
  registry `lib/keys.ts` lists built-in panes only). F-56, F-50. (Done on 2026-12-11: a
  user pane is linked to the board's place in time unless its manifest says
  `timeline: false`; the SDK's second `init` calls every typed listener.)

### B10. Panes that break a shared rule (one left)
- `errors` feeds a grouped list to `useNewDivider` and `userTop` (`errors/index.tsx`): the
  divider index assumes append order and a user scroll places the board by group position.
  Fix: compute the divider by id set, or mark errors `timeline: false` and drop `onUserTop`.
  **Needs the owner's word** on which. (The other six items of B10 were done on 2026-12-11:
  agents is linked to the board's place like commands and pauses on a click, tasks' Enter
  opens the landed task, turns' `y` copies the prompt, commands declares `diffs`, the files
  pane lists the project once per burst of new files, the stale `sub` closures in commands
  and tasks.) F-64.

### B11. A reconnect while the session ended loses the banner (the `none` half is done)
- After a reconnect (FRESH resets `ended`, `liveKnown`), a same-id `session` frame does not
  re-derive `ended` from the first `live` list (`apply.ts` `endedNow`, `endedOnArrival`): the
  "This session ended" banner is lost. A fix would mark the session ended when the first
  `live` of a connection lacks it, but an older Claude Code writes no live files at all, and
  `endedOnArrival` refuses to guess for that reason. **Needs the owner's word**: accept the
  lost banner, or mark ended only when the list is non-empty and lacks the session. F-42.

### B13. Desktop app (two left, both the owner's call)
- The board page is served with no `Content-Security-Policy` (`crates/serve/src/routes.rs:109-115`;
  `tauri.conf.json:14` `"csp": null`); only `/panes/` files get one. SECURITY.md promises none,
  so a gap in the promise, not a broken one; the inline style and script budget needs checking
  first. F-30.
- `release.yml`'s `tauri-action@v1` inputs are unverified (TODO 127); the two steps duplicate
  everything but the env block. F-38.
- (Done on 2026-12-11: a saved window that cannot be built is a warning, not a failed start,
  and `windows.open` no longer travels in `ccboard config export`; a failed save after the
  dialog is said to the user and written off the main thread; `ccboard ps --kill` waits up to
  5 s for a clean exit before the hard kill.)

### B15. Capped slices that are not capped
- `Web.entries` (`state/web.rs:45`), `Tests.runs` (`state/tests.rs:37`), `Background.tasks`
  (`state/background.rs:54`) and per-file `Touch.versions` (`state/files.rs:54`) grow without a
  cap, against SPEC E.9.2's "newest 5,000"; `web` and `background` also look up by linear scan
  per result. Make `web` and `tests` `Keyed` with `MAX_ENTRIES`. F-04, F-70, F-68, F-69, F-66.

### B18. Found by the second pass of the FOL, PRO and PAN reviews
- **Agents and approvals have no tile-size test** (SPEC 9.2); one test each. F-78, F-79.
- **The archive's index ignores the risk overrides**: `store/index.rs:263` and
  `archive.rs:98`, `:185` build `Watchers::default()` (built-ins only, no `rules.toml`, no
  settings, no switches), so an archived session's `risk` column and findings can differ from
  what the live board showed. Decide and document, or pass the config in. F-09, F-21.
- **`Batch.replay` is false almost at once for a paced replay** with speed above 0; if the
  board relies on `replay: true` to skip animations during a replay (SPEC 6), it gets none.
  Confirm on the board side. F-27, F-41.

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
  `deny.toml:23-48`; `keptSetting` (board) and `config::kept` (core); the 20 s default in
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

### C7. sysinfo 0.37 → 0.40, after v1 (Dependabot #31, declined for v1 on 2026-12-12)
- **What:** in 0.40 creating a `System` returns a `Result`; eight places make one and use it
  at once: `crates/core/src/follow/status.rs:76`, `:296` (is a Claude Code process alive),
  `crates/core/src/protocol/hub.rs:113` (the heartbeat's memory), `:2304` (the system
  pane's sampler), `crates/core/src/diag.rs:258` (the debug log's machine line),
  `crates/cli/src/ps.rs:81`, `crates/cli/src/measure.rs:62`,
  `crates/core/tests/common/mod.rs:193`.
- **First:** read 0.38 to 0.40's changelog and API (the one in #31 is cut off), not only
  the compiler's errors.
- **Decide per place** what an error does: the alive check most carefully (it decides
  running or ended), the sample and the debug line skip or say "unknown", `ps` and
  `measure` print the error. A test that an error keeps a followed session as it was; a
  DECISIONS line; lift the `ignore` in `.github/dependabot.yml`. F-05, F-31, F-36, F-39.

### C8. chrono is unmaintained (RUSTSEC-2026-0543, found 2026-12-13)
- **What:** <https://rustsec.org/advisories/RUSTSEC-2026-0543>: unmaintained, every version;
  not a vulnerability. `deny.toml` ignores it so `cargo deny check advisories` passes in CI;
  lift that ignore when chrono is gone.
- **Where:** only `ccboard-core` pulls it in (`cargo tree -i chrono --workspace --target all`),
  so replacing it there clears the advisory. No serde on chrono types, so the wire format and
  the index do not change. About 20 uses in four files: `chrono::Local::now()` for the
  machine's offset and the quiet-hours wall clock (`requests.rs:751-753`, `hub.rs:2223-2224`,
  `hub.rs:2446-2447`); `FixedOffset`, `NaiveDate::parse_from_str("%Y-%m-%d")`,
  `from_timestamp_millis`, `format("%Y-%m-%d")` and the weekday in `store/search.rs`
  (`day_bounds`, `local_day`, `local_day_start`, `local_week_start`, `days`); tests build
  `FixedOffset` by hand in `crates/core/tests/store.rs` (227, 475, 1097, 1380, 1394), so the
  outputs they pin are plain strings and seconds.
- **Options:** `jiff` or `time` (a new dependency each: a DECISIONS line). DECISIONS
  2026-11-30 (phase 9) asks for the machine's own offset with no time-zone database; check
  that the pick does that on macOS, Linux and Windows in a multithreaded process (**verify
  first**: `time`'s local offset is said to refuse that on Unix). Or no crate for the date
  math (a fixed offset makes it arithmetic) and keep only the local offset to solve.
- **Not urgent:** the code chrono runs here is small and settled. F-14, F-16, F-22, F-52.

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
  `Search` and `Sessions` request per keystroke; the Escape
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
