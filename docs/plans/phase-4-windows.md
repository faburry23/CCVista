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
