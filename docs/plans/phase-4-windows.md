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
