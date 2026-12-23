# Phase 4: windows

> **Live plan** (2026-12-10), architecture level. Rules: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). The owner's notes: [owner-notes.md](owner-notes.md) 10, 17, 18.
> **First step of this phase: ask the advisor to expand this file into steps of the template
> against the code as it is then** (phase 3 changed the strip and the store), commit the
> expansion (`Docs: phase 4 expanded into steps`), then start. Everything marked *verify
> first* is from memory.

## Part A: more than one window (note 10)

**What the owner wants:** the same session on two monitors, or one window per project when
Claude works on two; File → New Window (⌘N); the question's third answer "New window"
(`NEW_WINDOW` in `Strip.tsx`, the code path exists, the button is hidden).

**What exists:** the server takes any number of boards, each its own client with its own
subscriptions; two boards on one session share the selected turn (`select` frames go to
every entry on the same log); notifications are one per session however many boards. The
app has one window, label `main` (`app/src-tauri/src/lib.rs` `setup`,
`WebviewWindowBuilder::new(app, "main", …)`); `tray::show` finds `"main"`; the menu's
hashes go to `"main"` (`menu.rs` `act` → `tray::show(app, Some(hash))`); the web page
pane's child webviews attach to `"main"` (`shell.rs` `page_on_main`); the capability
`app/src-tauri/capabilities/default.json` lists `windows: ["main"]`; `tauri-plugin-window-
state` remembers each window by its label; the single-instance plugin shows `main`. The
board saves one layout, `last` (`Shell.tsx`), and two follow keys, `follow.pin` and
`follow.last` (`Strip.tsx` `PIN_KEY`, `LAST_KEY`).

**Decided (2026-12-10):**
1. **Labels** `main`, `w2`, `w3`, … (the next free number). The board URL gets
   `&window=<label>`; `main` keeps today's URL so nothing changes for it.
2. **Per-window keys:** the layout `last` becomes `last:<label>` and the follow keys
   `follow.pin:<label>`, `follow.last:<label>` for every window **but `main`**, which keeps
   the unsuffixed names (existing settings keep working). One helper in the board,
   `lib/window.ts`: `windowLabel()` from the URL (default `main`) and `scoped(key)`.
3. **The board never creates a window** (no Tauri IPC, SPEC 4.1). "New window" goes through
   the `shell` frame as the web page pane does: action `new_window`, args `{ session?:
   string }`; `Shell::new_window(&self, session: Option<&str>)` in `crates/core/src/shell.rs`
   (a no-op by default; the server's host does nothing: a browser tab opens `window.open` on
   its own address instead, the board decides by `inApp()`). `AppShell` creates the window
   with the board URL plus `&window=<label>` and, when a session is given, `&session=<id>`,
   which `live.ts` reads for the first subscribe (phase 2.2b's restore effect takes it as
   the strongest target).
4. **File → New Window** (⌘N) is an app-side menu item (no hash): it calls the same code
   with no session. The "New window" button in the question (`NEW_WINDOW = true`) sends the
   `shell` frame with the new session's id and answers Stay for its own window.
5. **Which window a menu item or the tray acts on:** the window focused last. The app keeps
   the label of the last focused window (`WindowEvent::Focused(true)`) in a managed state;
   `tray::show` and `act` use it; with none, `main`.
6. **Close:** `CloseRequested` hides the window when it is the last visible one (the tray
   keeps the app); otherwise it closes it (`window.close()` after `prevent_close`?: *verify
   first* in Tauri 2 whether `destroy` or letting the close through is right). A closed
   window's layout and follow keys stay in the settings (the user may open ⌘N again and get
   `w2` back with its layout).
7. **Reopen at start:** the labels of the windows open at quit are saved as the setting
   `windows.open` (a JSON array) by the app at `RunEvent::Exit`; at `setup` every saved label
   is created again (the window-state plugin restores each one's position: *verify first*
   that it restores by label for windows created after setup, or create them in setup).
8. **Capability:** `windows: ["main", "w*"]` (*verify first* that Tauri 2 capabilities take
   glob patterns in `windows`; else list `w2` to `w9` and refuse a tenth with a notification
   "ccboard opens up to 9 windows").
9. **Web page pane webviews:** the board sends `page` ops with id `<label>/page-<n>`;
   `AppShell::page` splits the label and attaches to that window (`page_on_main` becomes
   `page_on(label, …)`).
10. **The pin's return, the questions, the ended banner** are per window already (each
    board is its own JS). Two windows on one session both ask on a new session: accepted.
11. **Notifications' click** brings `main` to the front (unchanged).

**Files:** `app/src-tauri/src/lib.rs`, `menu.rs`, `tray.rs`, `shell.rs`,
`capabilities/default.json`, `app/src/lib/window.ts` (new), `app/src/shell/Shell.tsx`
(layout key), `Strip.tsx` (follow keys, `NEW_WINDOW`), `app/src/transport/live.ts`
(`&session=`), `crates/core/src/shell.rs` (`new_window`), `crates/core/src/protocol/
hub.rs` (the `shell` frame's `new_window` arm), `docs/PROTOCOL.md` (`shell` row),
`docs/SPEC.md` 10 (item 2: "windows", not "the main window"), 3.2 (the question's third
answer), 12 (`windows.open`), `docs/help/10-start.md` (a "Windows" section), 40-screens
(File → New Window), `docs/SECURITY.md` ("What it writes": nothing new).

**Tests:** board: two labels keep layouts and follow keys apart (`lib/window.test.ts`,
`Shell.test`), the question's third button sends the `shell` frame; core: the hub routes
`new_window` to the shell (a fake shell records it); app: `menu.rs` test lists the new item
as app-side (no hash); hand check by the owner on two monitors (TODO "Owner checks").

**Open questions for the owner at build time:** none; the decisions above stand unless the
owner says otherwise when asked to check.

## Part A, the steps (expanded 2026-12-10 by the advisor, against the code of that day)

The decisions above stay as the record. Facts checked before this expansion (2026-12-10,
from the crates' own sources): a capability's `windows` takes glob patterns (tauri-utils
2.11.0, `acl/capability.rs`: "Can be a glob pattern"); `tauri-plugin-window-state` 2.5.1
restores every window by its label when it becomes ready (`on_window_ready`), so windows
created after `setup` are restored too; Tauri 2.13's `Window::close()` emits
`CloseRequested` again and `destroy()` force-closes without events, so a non-last window is
closed by not calling `prevent_close`. Gaps the decisions left are settled in the steps.

### 4.1 The board's keys per window

- **Read first:** `app/src/shell/Shell.tsx` (`layout_get`/`layout_put` `"last"`, and the
  `layout?.name !== "last"` check), `app/src/shell/Strip.tsx` (`PIN_KEY`, `LAST_KEY`,
  `pinOf`, `lastOf`, `save`), `app/src/shell/PaneMenu.tsx` (how it hides `last` from the
  saved layouts: *verify first*; if it filters by the literal name, extend to `last:*`).
- **Change:** new `app/src/lib/window.ts`: `windowLabel(loc = window.location)` (the
  `window` param, default `"main"`) and `scoped(key, loc)` (`main` → `key`; else
  `${key}:${label}`). Call `scoped()` at the use sites (`pinOf`, `lastOf`, `save`, the three
  `last` places), not at module load: the constants stay, so tests and the settings export
  keep working.
- **Test:** `lib/window.test.ts` (both labels, both helpers); `Strip.test.tsx` with
  `?window=w2` set before render (reset in `afterEach`): a pin puts `follow.pin:w2` and the
  restore reads it; `App.test.tsx`: `layout_get` and `layout_put` name `last:w2`.
- **Done when:** green; with no `window` param every existing test passes unchanged.
- **Docs:** SPEC 12's settings table gains the three suffixed names.
- **Commit:** `Notes: 10a each window keeps its own layout and follow keys`.

### 4.2 A window opened on a session subscribes it first

- **Read first:** `app/src/transport/ws.ts` `takeToken` (the idiom: read once, strip from
  the address), `app/src/main.tsx`, `Strip.tsx` `firstSubscribe`, `app/src/store/ui.ts`.
- **Change (settled):** `live.ts` `takeSession(loc)` mirrors `takeToken`: reads `session`,
  removes it from the address, returns the id; `main.tsx` puts it in a new
  `useUi.startSession: string | null`; `firstSubscribe` takes it as the strongest target
  while that session runs (else pin, last, newest, any as before), traces `how: "window"`,
  and clears `startSession`. Consumed once: a reconnect after the user moved on follows
  `last:<label>`, not the address.
- **Test:** `following.test.tsx`: `startSession` set and running → one subscribe to it,
  `how: "window"`, `startSession` null after; not running → the pin wins as before.
  `live.test.ts`: `takeSession` strips the param.
- **Done when:** green.
- **Commit:** `Notes: 10b a window opened on a session starts there`.

### 4.3 The shell frame's `new_window`

- **Read first:** `crates/core/src/shell.rs` (the trait; `page` is the no-op precedent),
  `crates/core/src/protocol/requests.rs` (the `shell` arms), `crates/core/tests/hub.rs`'s
  recording shell (`Notes`), `docs/PROTOCOL.md` `shell` row.
- **Change:** `fn new_window(&self, _session: Option<&str>) {}` on the trait; the arm
  `"new_window" => shell.new_window(args.get("session").and_then(Value::as_str))`.
- **Test:** `hub.rs` `a_new_window_frame_reaches_the_shell_with_its_session`: with and
  without `session`.
- **Done when:** green.
- **Docs:** PROTOCOL `shell` row: `new_window {session?}`.
- **Commit:** `Notes: 10c the hub routes new_window to the shell`.

### 4.4 The question's third answer

- **Read first:** `Strip.tsx` `NEW_WINDOW`, `answerNew`, `NewSessionQuestion`; `live.ts`
  `inApp`.
- **Change:** `NEW_WINDOW = true`; `"window"`: in the app send `{type: "shell", action:
  "new_window", args: {session: id}}`; in a browser tab `window.open(<its own address with
  session=id>)`; then as Stay.
- **Test:** `Strip.test.tsx`: the button shows; the app (`app=1`) sends the frame and no
  subscribe; a tab calls a stubbed `window.open` with the id in the address.
- **Done when:** green.
- **Docs:** SPEC 3.2 (the question's three answers), help 10-start "Which session the board
  shows", CHANGELOG (with 4.5's sentence).
- **Commit:** `Notes: 10d "New window" in the new-session question`.

### 4.5 The app opens windows; ⌘N; the focused window

- **Read first:** `app/src-tauri/src/lib.rs` whole, `shell.rs` whole (its three `"main"`
  uses: name in the commit what each is and which take the focused label; the notification
  click stays `main`, decision 11), `tray.rs` `show`, `menu.rs` (`act`, `items()`, the
  app-side ids, `the_app_side_items_send_no_hash`), `capabilities/default.json`. *Verify
  first*: the `MenuItem` accelerator form (`"CmdOrCtrl+N"`), and `WindowEvent::Focused(bool)`
  in Tauri 2.13's `WindowEvent`.
- **Change:** a managed `Windows { open: Mutex<Vec<String>>, focused: Mutex<String> }` and
  a managed `BoardUrl(String)` set in `setup` (`AppShell` is built before the server runs,
  so it reads the address from state). `AppShell::new_window(session)` runs on the main
  thread (as `page` does): the lowest free label (`w2`, `w3`…; a closed `w2` comes back),
  `WebviewWindowBuilder` on `board_url + &window=<label>` (+ `&session=<id>`), the same
  title and sizes as `main`. Capability `windows: ["main", "w*"]`. `on_window_event`:
  `Focused(true)` → `focused = label`; `CloseRequested` → when this is the last visible
  window, `prevent_close` and hide (today); else nothing (the close goes through; never
  call `close()` from inside it); `Destroyed` → the label leaves `open`. `tray::show`,
  `act`'s hash and `save_logs`'s dialog parent use `focused` (default `main`). File → "New
  Window", an app-side item (no hash), `CmdOrCtrl+N`, above "Close Window"; its `act` arm
  calls `new_window(None)`.
- **Test:** pure functions unit-tested: `next_label(&["main", "w3"]) == "w2"`;
  `close_action(visible_count)`; `menu.rs`'s app-side test lists the item. No automated
  window test.
- **Done when:** green; the owner's check is 4.8.
- **Docs:** SPEC 10 item 2 ("windows", the focused one), help 40-screens File → New Window,
  CHANGELOG: "More than one window: File → New Window (⌘N), and 'New window' when a session
  starts; each window keeps its own layout and pinned session." DECISIONS, verbatim:
  `- <date> · owner's note 10 · More than one window: labels main, w2, w3… (the lowest free;
  a closed window's label and keys come back); every window but main keeps its layout and
  follow keys under suffixed names; the board never opens a window itself (the shell
  frame's new_window; a browser tab opens its own address); menu items and the tray act on
  the window focused last; the last visible window hides to the tray, the others close; the
  windows open at quit come back at start.`
- **Commit:** `Notes: 10e File → New Window and the app's windows`.

### 4.6 The windows open at quit come back

- **Read first:** `lib.rs` `RunEvent::Exit`, `tray.rs` `toggle_recording`
  (`hub.put_settings`), `ccboard_core::store::settings` (*verify first*: a reader usable in
  `setup` beside `recording(&dirs.app)`; if none, ask the advisor).
- **Change (settled):** at `Exit`, before the server stops, the setting `windows.open` = the
  visible labels but `main`; at `setup`, after `main`, each saved label is created again
  (window-state restores each by label when ready: checked). `main` is always created.
  Checked 2026-12-10 with the advisor: `RunEvent::Exit` fires on the event loop's
  `LoopDestroyed` (tauri-runtime-wry 2.13), and `tauri-plugin-window-state` 2.5.1 asks each
  window `is_visible()`, `is_maximized()`, `is_minimized()` at that same event
  (`update_state`), in this app already: so the windows can be asked there.
  `ExitRequested` fires only for `app.exit()`; Cmd+Q and the tray's Quit end at `Exit`
  without it, so `Exit` is the one point every quit passes. In the `Exit` arm the labels are
  read on the main thread first; `put_settings` runs on the stop's thread, before the stop
  and under its 2 s wait (the hub's lock may be held: not on the main thread); when the wait
  runs out the setting is not saved, the trade the stop already makes. The reader is
  `store::settings::windows_open(app_dir)`, shaped as `recording()`; what it returns is
  filtered to board labels but `main` before a window is made.
- **Test:** a pure `labels_to_save(windows)` leaves out `main` and hidden ones. The owner's
  check in 4.8.
- **Done when:** green.
- **Docs:** SPEC 12 `windows.open`; SECURITY "What it writes" unchanged (a setting in the
  database).
- **Commit:** `Notes: 10f the open windows come back at start`.

### 4.7 Web page webviews per window

- **Read first:** `app/src/panes/page` (how ids are built), `main.tsx`'s `close_all` on
  connect, `shell.rs` `page`/`page_on_main`. The pane is off (`PAGE_PANE`, phase 5): this is
  plumbing only.
- **Change (settled):** the board prefixes `<label>/` on every page id, `all` included;
  `AppShell::page` splits at the first `/` and attaches to that window; `close_all` closes
  that window's only. Found 2026-12-10, settled with the advisor: the core's `page_op`
  (`crates/core/src/protocol/requests.rs`) took only letters, digits, `-` and `_` in an id,
  so it refused `/`; it now takes `<window>/<page>` (the label `main` or `wN`, one `/`, the
  page in the old characters, 40 at most), and `Shell::page`'s doc says so. Tauri 2.13
  allows `/` in a webview label (tauri-runtime `is_label_valid`: alphanumerics, `-`, `/`,
  `:`, `_`).
- **Test:** a Rust unit test for the split; `page.test.tsx`: the ids carry the label.
- **Done when:** green.
- **Commit:** `Notes: 10g page webviews attach to their window`.

### 4.8 Stop: the owner's check

- **Ask the owner** to check, and record each answer in TODO.md "Owner checks": ⌘N opens a
  second window; a layout change in it survives closing it (⌘W) and ⌘N again; a pin in one
  window does not move the other; "New window" from the question opens on that session;
  closing the last visible window hides to the tray; quit with two open, start again, both
  are back. Not in the list: 4.7's web page webviews per window, since the Web page pane is
  off until phase 5 (`PAGE_PANE`).

## Part B: a session per window and split views (note 17)

**What the owner wants:** a replay in a window while the live session goes on (Part A gives
it: ⌘N, then Replay in that window); and, in one window, two views side by side: two
sessions (live or replayed), or two places of one session, as Excel's New Window and Split.

**What exists:** `useBoard` holds one session's data; the protocol names a subscription
(`sub`, always `"main"`); every pane reads `useBoard` directly; a leaf in the layout tree
has a `view` only (`app/src/layout/tree.ts`).

**Decided (2026-12-10), the shape of the change (a phase of its own, after Part A, after
Home and the linked board):**
1. **Per-subscription store.** `useBoard` keeps the board-wide fields (connection, settings,
   layouts, live, tabs, pins, sessions rows, days, search, userPanes, errors). The
   per-session fields (`session`, `meta`, `events`, `tailSeq`, `loading`, `olderEvents`,
   `slices`, `status`, `skipped*`, `recording`, `selection`, `changed`, `generation`,
   `notes`, `marks*`, `replaying`, `returnTo`?, `project`, `file`, `taskOutput`,
   `fileChange`, `fileHistory`, `approvals`, `system*`) move into `subs: Record<string,
   SubState>`; `applyFrame` routes by the frame's `sub`. A hook `useSub(selector)` reads the
   current subscription's state through a React context the leaf provides (`SubContext`,
   default `"main"`). Every pane's `useBoard((s) => s.events)` becomes `useSub((s) =>
   s.events)`: mechanical, one commit per group of panes, tests adjusted the same way.
2. **A leaf names its subscription:** `leaf.sub?: string` in the layout tree (absent =
   `"main"`), saved with the layout. The pane menu gains "Show another session here…"
   (a list of the running sessions and Replay of an archived one): it creates `sub: "s2"`
   (next free), subscribes it (`subscribe` or `replay` with that `sub`), and sets the leaf's
   `sub`. "Back to the main session" clears it and unsubscribes when no leaf uses it.
3. **The strip and the tabs** are `main`'s. A leaf on another sub shows that session's
   project name in its title row, dimmed, so the user sees which is which.
4. **The linked board per sub:** the shared place and the paused state are per sub (the
   board-level follow state from 3.13 becomes one per sub, kept in `useUi` by sub).
5. **Two places of one session:** two leaves on two subs that follow the same session id:
   the hub already shares a follower across entries on the same log? *Verify first* in
   `hub.rs` `subscribe`/`key_of` (one entry per target; two subs of one client on the same
   session id map to the same entry, so yes); their places are independent because the
   soft selection is per sub.
6. **The SDK:** `connect()` keeps working for `main`; a user pane on another sub gets that
   sub's props (nothing new in the API; `docs/USER_PANES.md` one paragraph).

**Files:** `store.ts`, `apply.ts`, `ui.ts`, `layout/tree.ts`, `Board.tsx`, `PaneMenu.tsx`,
every `panes/*/Full.tsx` and `Tile.tsx`, `shell/*.tsx` that read session data (Strip,
Screens' Export of "the session"), `transport/history.ts`, `transport/live.ts`,
`sdk/pane-sdk`, `docs/SPEC.md` 3.2 and 9.1, `docs/PANES.md`, `docs/PROTOCOL.md` (no new
frame; `sub` is used as designed), the help ("Two sessions side by side").

**Tests:** `apply.test.ts` routes by sub; a leaf on `s2` shows that session's commands while
`main` shows the other's (`linking.test.tsx` with two fake subscriptions); the layout saves
and loads `sub`; every pane test passes under the context (they render inside a default
provider).

**Ask the advisor** before the first commit of Part B with the expanded steps and the list
of files `grep -rln "useBoard(" app/src/panes` gives: the order of the mechanical commits.

## Part B, the steps (expanded 2026-12-11 by the advisor, against the code of that day)

Found before this expansion: the hub keeps `subs: sub → key` per client already, and two
subs of one client on one session id share an entry (`key_of`: `session:<id>`); a replay's
key is `replay:<client>:<session>`, shared too; 39 frame fields carry `sub`. On the board,
`applyFrame` ignores `sub` today and 22 sends hard-code `"main"`
(`grep -rn 'sub: "main"' app/src`). Readers of session data: the panes `approvals`,
`commands/data.ts`, `context`, `diffs`, `errors`, `files`, `games/common`, `git`,
`history`, `messages`, `notes`, `page`, `plot`, `questions`, `recap`, `system`, `tasks`,
`turns` (direct `useBoard`), and `agents`, `cost`, `timeline`, `todos`, `web` (through
`lib/slice.ts`); `lib/` `slice`, `older`, `edge`, `ack`, `follow`, `TurnBar`, `editor`,
`replay`; `shell/` `Strip`, `Screens`, `Shell`, `Home`, `Search`, `PaneMenu`, `PaneFrame`;
`layout/Board.tsx`; `userPanes/index.tsx`; `transport/connect.ts`, `history.ts`.

**The order:** readers first against an alias (`useSub` for `"main"` reads the top-level
fields as `useBoard` does: 4.12 to 4.15 change nothing at runtime, and their tests do not
change); then one flip (4.16) moves `main` into `subs.main` and routes frames by `sub`, the
only step whose tests move; then the second sub (4.17, 4.18), following per sub (4.19), the
SDK and docs (4.20). No mirror written twice: the alias makes it unneeded.

### 4.11 `SubState`, `useSub`, `useSubName`

- **Read first:** `app/src/store/store.ts` whole; `store/apply.ts` (which frames set which
  fields); `lib/slice.ts`. *Verify first:* every `ServerFrame` variant in `frames.rs` with a
  `sub` field (`grep -n "sub: String\|sub: Option<String>" -B12 crates/core/src/protocol/
  frames.rs`); a store field set only by those frames, plus the board's own `selection`,
  `replaying`, `returnTo`, `generation`, `changed`, is per sub; everything else stays
  board-wide. That rule decides the list, not decision 1's from memory: write the resulting
  list into this step.
  **Found 2026-12-11:** the frames with a `sub` are approvals, error (optional), events,
  file, file_change, file_history, marks, none, notes, project_files, recorder, replay_state,
  select, session, skipped, snapshot, state, status, system, task_output. So the per-sub
  fields are `session`, `meta`, `none`, `status`, `slices`, `events`, `tailSeq`, `loading`,
  `olderEvents`, `changed`, `generation`, `selection`, `skipped`, `skippedShapes`,
  `recording`, `notes`, `marks`, `markList`, `marksLoaded`, `replaying`, `returnTo`,
  `project`, `file`, `taskOutput`, `fileChange`, `fileHistory`, `approvals`: 27 fields.
  Board-wide stay `ended` and `asking` (the `session` frame touches them, `live` too),
  `errors` (an `error` frame's `sub` is optional), and `system` and `systemHistory`: the
  rule put those two per sub, since the `system` frame names a `sub`, but a sample is the
  machine's, not a session's, and the board asks for samples on `main` only, so a system
  pane on `s2` would have stayed empty (found by the advisor after 4.20, moved back by
  `Notes: 17k`).
- **Change:** `interface SubState` with those fields and `emptySub()`; `BoardState extends
  SubState` and gains `subs: Record<string, SubState>` (`{}` at start: `main` lives at the
  top level until 4.16). New `store/sub.ts`: `SubContext` (default `"main"`),
  `useSubName()`, `useSub(selector)` = `useBoard((s) => selector(name === "main" ? s :
  s.subs[name] ?? EMPTY))`, `getSub(name)` for reads outside a hook. `resetBoard` covers
  `subs`.
- **Test:** `store/sub.test.tsx`: under no provider `useSub` reads the top-level `events`;
  under `SubContext.Provider value="s2"` it reads `subs.s2`, and `EMPTY` when absent.
- **Done when:** green; nothing else changed.
- **Commit:** `Notes: 17a the store's per-session fields have a name`.

### 4.12 lib reads the current subscription

- **Change:** `lib/slice.ts` (`useWhole`, `useEntries`, `useRest`), `lib/older.tsx`,
  `lib/edge.ts`, `lib/ack.ts`, `lib/follow.ts`, `lib/TurnBar.tsx`, `lib/editor.ts`: every
  `useBoard((s) => <per-sub field>)` → `useSub`; a board-wide read stays `useBoard`; a
  `useBoard.getState().<per-sub>` → `getSub(useSubName())` where a hook is legal, else the
  function takes `sub`.
- **Test / Done when:** the existing suites pass unchanged (the proof it was mechanical);
  the commit names any line that could not be, and why.
- **Commit:** `Notes: 17b the slice hooks and lib read the current subscription`.

### 4.13, 4.14, 4.15 the panes read their subscription

- 4.13 the reading panes (messages, `commands/data.ts`, diffs, errors, turns, timeline,
  recap, tests, web); 4.14 the state panes (cost, context, git, system, plot, todos,
  questions); 4.15 the rest and the frame (tasks, files, history, notes, approvals, agents,
  page, `games/common`, `userPanes/index.tsx`, `shell/PaneFrame.tsx`, `layout/Board.tsx`'s
  three reads).
- **Change per file:** reads → `useSub`; every `sub: "main"` the pane sends → the sub from
  `useSubName()` (tasks, notes, files ×2, history ×2, approvals). `Board.tsx`'s `select`
  and `place` keep `sub: "main"` until 4.17.
- **Done when, each:** the suites pass unchanged.
- **Commits:** `Notes: 17c the reading panes read their subscription`, `Notes: 17d the
  state panes read their subscription`, `Notes: 17e the other panes and the frame read
  their subscription`.

### 4.16 The flip: main's session lives in `subs.main`; frames route by `sub`

- **Read first:** `apply.ts` whole, `transport/connect.ts` `FRESH`, every writer of a
  per-sub field (`grep -rn "useBoard.setState" app/src | grep -v test`), `Strip.tsx`,
  `Shell.tsx`, `Screens.tsx`, `Home.tsx`, `Search.tsx`, `lib/replay.ts`.
- **Change:** `BoardState` no longer extends `SubState`; `subs` starts `{ main: emptySub()
  }`; `useSub` reads `s.subs[name]` for every name; `setSub(name, patch)`, and the writers
  use it (`"main"` for the shell's: decision 3); `applyFrame`: a frame with `sub` →
  `subs[sub]` only (an unknown sub is dropped: a late frame after an unsubscribe); without
  `sub` → board-wide as today. `touched`/`lastUpdate` stay board-wide (the strip's).
  **Corrected 2026-12-11 with the advisor:** `FRESH` does not reset `subs` to `{ main:
  emptySub() }` (this line said so first): that would clear the slices, the selection and
  the marks on every reconnect and set `generation` back to 0, which remounts every pane
  (`generation` is PaneFrame's key) and races the server's `session` frame. `FRESH` keeps
  today's behaviour: it patches `subs.main`'s `replaying` and `returnTo`, the two
  per-session fields it reset before, and leaves the other subscriptions to 4.17's
  resubscribe. A write that changes a per-sub and a board-wide field does it in one
  `setState` (`subPatch`), so the user-pane bridge's subscription sees no half-state.
- **Test:** `apply.test.ts`: a `state` frame with `sub: "s2"` lands in `subs.s2` and leaves
  `main` untouched; a frame for an unknown sub changes nothing. The existing tests:
  `useBoard.getState().session` and the like → `getSub("main")`; `useBoard.setState({
  selection })` → `setSub("main", …)`; the commit lists the files. The count stays the
  same plus the new ones.
- **Done when:** green.
- **Docs:** SPEC 9.1 (the store): one sentence.
- **Commit:** `Notes: 17f main's session lives in subs.main; frames route by sub`.

### 4.17 A leaf names its subscription

- **Read first / verify first:** `layout/tree.ts` `parse` keeps an unknown leaf field or
  drops it; whether `ClientFrame` has an `unsubscribe` (if not, the hub's 30 s idle close is
  the unsubscribe: say so in 4.18 and send nothing); what `sub` the hub stamps on a `select`
  it forwards to the same client's other sub on the same log (`hub.rs`'s `select`
  broadcast): route it by its `sub` either way, and write here what it is, the day it is
  found (the one place the "two places of one session" promise could be wrong).
  **Found 2026-12-11:** `parse` kept only `view` and `args`, so it drops an unknown field:
  it now keeps a `sub` of the form `s<number>`. `ClientFrame::Unsubscribe { sub }`
  exists: 4.18 sends it. The hub's `select` broadcast skips the client that sent it
  (`broadcast(key, Some(id), …)`), so a click on one subscription never reaches the same
  board's other subscription on the same session: two places of one session stay
  independent, as decision 5 wants, and the board sets the selection on the leaf's own
  subscription only. Also: `changeView` (Change pane to…) and a leaf's `setArgs` keep its
  `sub`; `requestHistory` takes the sub and ignores another subscription's answer.
- **Change:** `leaf.sub?: string` (saved; absent = `main`); `Board.tsx` Leaf:
  `<SubContext.Provider value={sub}>` around the frame, `select`/`place`/`setSub` on `sub`,
  `requestHistory: (turn) => api.history(turn, sub)` (`BoardApi.history(turn, sub =
  "main")`; `transport/history.ts` takes it); `PaneFrame` shows the sub's project name, dim,
  after the title when `sub !== "main"`. Board-wide `subTargets: Record<string, { session:
  string } | { replay: string; speed: number }>` (not in `FRESH`); setting
  `subTargets[sub]` creates `subs[sub] = emptySub()` in the same `setState`, before the
  `subscribe`/`replay` frame is sent (an unknown sub's frames are dropped); an effect in `Board`'s
  root sends each non-main target's `subscribe`/`replay` again when the connection opens; a
  leaf whose sub has no target shows an empty frame saying "Show another session here… in
  the pane menu".
- **Test:** `tree.test.ts` round-trips `sub`; `linking.test.tsx`: two leaves, `main` and
  `s2`, frames pushed with each sub: commands on `s2` shows s2's calls while main's pane
  shows the other's, and a click in one sends `select` with its own sub; a reconnect sends
  s2's subscribe again from `subTargets`.
- **Done when:** green.
- **Docs:** SPEC 9.3 (the layout format): `sub`.
- **Commit:** `Notes: 17g a leaf on another subscription`.

### 4.18 The pane menu: Show another session here…

- **Read first:** `PaneMenu.tsx` (`List`, `step.kind`, how Load layout asks the server),
  `Home.tsx` (the running cards' data), `Screens.tsx` `Sessions` (rows), `lib/replay.ts`.
- **Change:** a pane menu item "Show another session here…" → a list: the running sessions
  with a log (project · state), then "Replay an archived session…" → the archived rows
  (`{type: "sessions"}` on open, as Sessions does). Picking: the next free sub (`s2`, `s3`…,
  the lowest not in `subTargets`), `subscribe {sub, session}` or `replay {sub, session,
  speed: 0}` through `startReplay(id, speed, send, label, sub)` (it gains the parameter,
  `"main"` by default), `subTargets[sub]` and `subs[sub] = emptySub()` set in one
  `setState` before the frame goes, the leaf's `sub` set in the tree. "Back to
  the main session" (on a leaf with `sub !== "main"`): clears the leaf's `sub`; when no
  leaf uses it, `unsubscribe` if the frame exists, else nothing (the hub closes it after
  30 s), and `subTargets`/`subs` drop it. The strip, tabs, Home and the screens stay main's
  (decision 3).
- **Test:** `PaneMenu.test.tsx`: the list names a running session; picking it sends
  `subscribe` with `sub: "s2"` and the leaf's `sub` is `s2`; a second pick elsewhere gets
  `s3`; Back to the main session clears it and drops `subTargets.s2`.
- **Done when:** green.
- **Docs:** help 20-panes or 10-start "Two sessions side by side"; SPEC 3.2 one paragraph;
  CHANGELOG: "Two sessions side by side: Show another session here… in a pane's menu puts a
  running or archived session in that pane; the strip and the tabs stay the main one's."
- **Commit:** `Notes: 17h Show another session here…`.

### 4.19 Following per subscription

- **Change:** `useUi.follow: Record<string, { paused: boolean; left: number }>` replaces
  `boardPaused`/`pausedLeft`; `lib/follow.ts` keeps the timers per sub in a module map
  (`pauseSub(sub, seconds)`, `followSub(sub)`, the driver per sub); `Board`'s root provides
  nothing: each Leaf reads `useUi((s) => s.follow[sub])` and calls its sub's functions;
  `catch_up`/`f` follows every sub; the strip reads `follow.main`.
- **Test:** `follow.test.tsx`: a pause on `s2` leaves `main` following and the strip quiet;
  `f` follows both; the countdown per sub (fake timers). `linking.test.tsx`'s four 3.13
  tests pass with `follow.main`.
- **Done when:** green.
- **Docs:** SPEC 3.3 "Following": "per subscription; the strip shows the main one's."
- **Commit:** `Notes: 17i one place in time per subscription`.

### 4.20 The SDK, the docs, the owner's check

- **Change:** `userPanes/index.tsx` reads through `useSub` already (4.15): a user pane on
  another sub gets that sub's props with no SDK change; `docs/USER_PANES.md` one paragraph;
  `docs/PANES.md` (`useSub`, never `useBoard`, for session data); PROTOCOL unchanged (say
  so: `sub` used as designed).
- **Docs:** DECISIONS: `- <date> · owner's note 17 · One store per subscription (subs.main
  and s2, s3…), every pane reading its leaf's; a leaf names its subscription in the layout;
  the pane menu puts a running or archived session in a pane; the strip, tabs, Home and
  screens stay main's; following and the place in time are per subscription; the hub
  needed nothing new (it kept subs per client already).`
- **Commit:** `Notes: 17j the SDK and the help for two sessions side by side`.
- **Ask the owner:** two sessions running, Show another session here… on one pane; a replay
  beside the live one; a saved layout with the split, reopened; `f` with one paused. Record
  in TODO.md "Owner checks".
