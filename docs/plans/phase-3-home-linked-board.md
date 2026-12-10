# Phase 3: the board's structure, Home and the linked board

> **Live plan** (2026-12-10). Rules and the step template: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). The owner's decisions: [owner-notes.md](owner-notes.md) 35
> and 38. The architecture below was written against the code of 2026-12-10; search for the
> names, not the line numbers.

## The board's architecture, as it is (read this before any step)

- **Store.** `app/src/store/store.ts` `useBoard` (zustand): one session's data (`session`,
  `events`, `slices`, `status`, `selection`, `replaying`, …) plus board-wide data (`live`,
  `endedTabs`, `pinned`, `stayed`, `returnTo`, `settings`, `layouts`, `sessions` = the
  archived rows, `days`). `app/src/store/ui.ts` `useUi`: the layout `tree`, `zoomed`,
  `focused`, `filters`, `paused: Set<Path>` (the leaves not following), `screen` (one of
  settings | sessions | export | help | search, drawn over the board), `menu`, `pinPop`,
  `returnLeft`. Frames arrive through `app/src/store/apply.ts` `applyFrame`.
- **Shell.** `app/src/shell/Shell.tsx`: the window (strip, board, keys, saving the layout
  `last`, the `#hash` actions `runHashAction`). `Strip.tsx`: the strip, the tabs
  (`SessionRows`), `follow(id, send, why)` (subscribe `sub: "main"` by id, saves
  `follow.last`), the pin (`pinHere`, `unpin`, `usePinReturn`, `ReturnCountdown`,
  `PinPopup`), the question (`NewSessionQuestion`, `answerNew`), `EndedBanner`, `closeTab`,
  `newestStarted`, `newestRunning`, `byStart`, `hasLog`, `trace` (a `log` frame for the
  debug log). `Screens.tsx`: Settings, `Sessions()` (rows, `open(id)` = replay, `followRow`),
  Export, `Screens()` (the switch), `ReplayBar`. `menu-actions.json` + `hash.ts`: the
  grammar the desktop menu uses (`#key/<id>`, `#screen/<name>`…); `app/src-tauri/src/
  menu.rs` `items()` lists the menu and the hash each item sends; a test on each side
  checks they agree.
- **Panes.** `app/src/panes/<name>/` with `manifest.ts` (`title`, `slices`, `timeline`,
  `tile`, `tileThreshold`), `Full.tsx`, sometimes `Tile`; `registry.ts` collects them;
  `types.ts` `PaneProps` (`selection`, `atLatest`, `pause`, `follow`, `visible`, `mode`,
  `focused`…). `app/src/layout/Board.tsx` renders each leaf: per leaf `useFollowState`
  (`lib/follow.ts`: `atLatest`, `left`, `pause`, `follow`, a timer that follows again after
  `followAgainSeconds`), writes `useUi.paused`, pauses on a selection from elsewhere
  (`timeline !== false` panes only), handles the `catch_up` key, `select(sel)` (sets
  `useBoard.selection` with `origin: "leaf:<path>"` and sends a `select` frame). Lists use
  `lib/VirtualList.tsx` (`onScrollUp` → pause, `onBottom` → follow, `onTop(index)` → the
  first row on screen, `revealKey` scrolls to the selection).
- **Keys.** `lib/keys.ts` `DEFAULT_KEYS` (`id`, `key`, `what`, `scope`); `Shell.tsx`
  `boardKey` runs the board-scope ones; the help's keys table is generated from them.
- **Hub.** `crates/core/src/protocol/hub.rs`: `Entry` per followed target (key from
  `key_of(&Target)`: a session id, `any`, a project, or `replay:<client>:<session>`),
  `subscribe`, `replay` (a replay entry starts over each time it is asked for: `prepare`),
  `live_sessions` (every `LOCATE_EVERY`, `crate::follow::live_sessions(&dirs)`, sends
  `Live` to every client on change), `tray_owner` (the entry whose log was modified last:
  what the tray shows), `send_status`. Frames: `crates/core/src/protocol/frames.rs`;
  `docs/PROTOCOL.md`.

---

## Part A: Home (note 35)

### 3.1 Restate the design to the owner and wait for the yes

**Ask the owner**, with this paragraph verbatim (edit nothing but the greeting), and build
nothing until the answer:

> Home, as decided on 2026-12-09, restated before I build it. **Home (🏠)** is the first
> tab in the strip's row of tabs, always there; so the row of tabs is always visible from
> now on (today it shows only while another session runs). Home is not a session: with it
> selected the board area shows cards instead of the panes. The cards: every running
> session (project, state in its colour with how long, the turn and the cost when ccboard
> follows that session, a session waiting for you highlighted); below them the sessions
> that ended today (Open, Replay, Copy resume command); below that a search box that lists
> older sessions (Open, Replay). **+** at the right end of the tab row goes to Home. A
> running session still gets its tab by itself; **× on a running tab hides it** until opened
> again from Home. **A replay is a tab** (▶ project · date) instead of taking the board
> over; one limit until split views (note 17): coming back to a replay tab after leaving it
> starts the replay over at full speed, because the server restarts a replay on each
> request and the board holds one session at a time. **Copy resume command** on an ENDED
> tab and on Home's ended cards puts `cd "<folder>" && claude --resume <id>` in the
> clipboard; ccboard never runs it. **The menu-bar dot** shows the most urgent running
> session (needs approval or input, then your turn, then working), and Settings gets "Menu
> bar icon: one slice per session" (up to three; more: the most urgent colour and a number).
> The key for Home is `h` (View → Home in the menu). Home cannot be pinned. I stop when
> Home is first visible, for your test, before the dot and the slices. Yes to all, or what
> changes?

If the owner changes something, write the change into this file (the step it touches) in a
docs commit before building; a change that touches the architecture above goes to the
advisor first.

### 3.2 The `live` frame carries the turn, the cost and the title of a followed session

- **Read first:** `crates/core/src/protocol/hub.rs` (`live_sessions`, `Entry`,
  `entries_on`), `crates/core/src/follow/mod.rs` or wherever `pub fn live_sessions` and
  the `LiveSession` struct live (`grep -rn "struct LiveSession" crates/core/src`),
  `crates/core/src/protocol/frames.rs` (`ServerFrame::Live`), `crates/core/src/state/
  cost.rs` (the cost slice: find the field that holds the session's total in US dollars,
  the one the cost pane shows as the total; grep `usd`), `crates/core/src/adapter/`'s
  `SessionMeta` (`turns`, `title`), `docs/PROTOCOL.md` the `live` row,
  `app/src/store/types.ts` `LiveSession`.
- **Change:**
  1. `LiveSession` (core) gains `turns: Option<u32>`, `cost_usd: Option<f64>`, `title:
     Option<String>` with `#[serde(skip_serializing_if = "Option::is_none")]`.
  2. In `live_sessions()`, after `let live = …` and before the `== self.live` compare: for
     each live session, find an entry whose follower's `session().session_id == s.id` and
     `pace.is_none()`; fill the three fields from `f.adapter().meta().turns`, the cost
     slice's total (`f.state()`: read how the hub reads a slice elsewhere, e.g. in
     `send_extras` or `state_get`), and `meta().title`. A session without a follower keeps
     `None`.
  3. Because the compare now sees the turn change, `Live` goes out on each turn of a
     followed session: that is wanted (Home's cards move). It is still at most once per
     `LOCATE_EVERY`.
  4. `app/src/store/types.ts` `LiveSession`: `turns?: number | null; cost_usd?: number |
     null; title?: string | null`.
- **Test:** `crates/core/tests/hub.rs`, `the_running_sessions_list_carries_the_turn_and_
  cost_of_a_followed_session`: a hub following a fixture session (see how existing hub
  tests make a session run, with the fake live status under `common/`); after a `live`
  frame, the entry of that session has `turns` equal to the fixture's prompts and
  `cost_usd` a number; another running session the hub does not follow has neither key.
- **Done when:** the test passes; `make test` green.
- **Docs:** PROTOCOL.md `live` row: add `turns?`, `cost_usd?`, `title?` "for a session the
  hub follows (Home's cards, note 35)".
- **Commit:** `Notes: 35a the running sessions carry turn, cost and title when followed`.

### 3.3 Home: the tab, the view, the key, the menu item

- **Read first:** `app/src/store/ui.ts`, `app/src/layout/Board.tsx` (where the tree is
  rendered: the root component that draws the leaves; the strip is outside it, in
  `Shell.tsx`), `app/src/shell/Strip.tsx` (`SessionRows`, `showsRows`, `follow`,
  `closeTab`), `app/src/shell/Screens.tsx` (`Sessions()`: how it asks `sessions` and
  renders rows; `localTime`, `money`, `size` helpers; `SessionRow`), `app/src/lib/keys.ts`
  (`DEFAULT_KEYS`: **verify first** that no board-scope key uses `h`; if one does, ask the
  advisor for the key), `app/src/shell/hash.ts`, `app/src/shell/menu-actions.json`,
  `app/src-tauri/src/menu.rs` `items()`, `app/src/shell/shell.css` (the strip's classes
  `strip-rows`, `strip-row`, `strip-tab`, `strip-close`), `docs/help/10-start.md` ("The
  strip", "Which session the board shows"), `docs/help/40-screens.md` ("The menu bar").
- **Change:**
  1. `ui.ts`: `home: boolean` (false), in `initialUi`. `resetUi` covers it.
  2. New `app/src/shell/Home.tsx` exporting `Home()`: reads `live` (filter `hasLog`),
     `endedTabs`, `sessions` (the archived rows, asked for with `{type: "sessions"}` when
     Home opens, as `Sessions()` does), `settings`. Three blocks, in this order, each a
     `<section>` with a heading: **Running** (one card per running session: the project
     name (`projectOf(cwd)` from Strip.tsx; export it), the state word in the state's
     colour (`WORDS` from Strip.tsx; export it) with `elapsed(since, now)`, "turn N" and
     "$X.XX" when the frame has them (`money` from Screens.tsx; export it), the title when
     there is one; the card has class `home-card state-<state>` and `waiting` when the state
     is `needs_approval` or `needs_input`; a click calls `follow(id, api.send, "home")` and
     sets `home: false`); **Ended today** (the archived rows whose `started` is today in
     local time (`localTime` logic in Screens.tsx; the day view's offset) and whose id is
     not running: project, title, turns, cost; buttons **Open** (adds the row to `endedTabs`
     as `{id, cwd: project, state: "not_running", has_log: true}` if not there, then
     `follow(id, api.send, "home: open")`, `home: false`), **Replay** (what `Sessions()`'s
     `open(id)` does at the speed 0 = at once; move that function to a shared place,
     `lib/replay.ts`, exported as `startReplay(id, speed, api)`; 3.5 changes it), **Copy
     resume command** (3.6)); **Older** (a search box, `sessions` with `query`, the same
     rows with **Replay only**: `follow(id)` resolves an id through `~/.claude/projects`
     (`locator.rs` `explicit`), not the archive, so an old session whose source log Claude
     Code has deleted would open on nothing; a session of today still has its log). An empty
     block says "none" in the dim class.
  3. `Board.tsx` (or the component that owns the board area): when `useUi.home` is true,
     render `<Home />` over the layout and give every leaf `hidden` (the path a zoom uses
     for the other panes: `hidden = zoomed != null && zoomed !== path`; add `|| home`). The
     leaves **stay mounted**: their scroll and expanded entries survive, and a user pane's
     bridge handshake does not run again. Screens still draw over Home as over the board.
     `Shell.tsx`'s `wantSystem` (system samples only while a system pane is on screen) adds
     `&& !home`, so no samples flow while Home shows.
  4. `Strip.tsx` `SessionRows`: the first tab is 🏠 (`button.strip-row.home`, `current`
     when `useUi.home`), a click sets `home: true`. The row is always rendered (remove the
     `showsRows` early return; keep the function for its test or delete the test). The last
     element is **+** (`button.strip-plus`, title "Home"), a click sets `home: true`. A
     click on a session tab sets `home: false` (inside `show`). The pin button is not
     rendered while `home`.
  5. `keys.ts`: `{ id: "home", key: "h", what: "Home: every session", scope: "board" }`.
     `Shell.tsx` `boardKey`: `home` toggles `useUi.home` (true → false returns to the
     board). `Escape` with `home` true and no screen open sets `home: false`.
  6. `menu-actions.json`: add `"#key/home"`; `menu.rs` `items()`: View → "Home" sending
     `#key/home`, right after "Follow newest session". The two tests (`hash.test.ts`,
     `menu.rs`'s `every_menu_item_sends_a_hash_the_board_accepts`) pass without change
     once both sides have it.
  7. CSS in `shell.css`: `.home` (a scrollable area, padding like a screen body), `.home-
     card` (a bordered block, the state colour as the left edge like a pane's edge,
     `waiting` with the warning background at low alpha), `.strip-row.home`, `.strip-plus`.
     Use the existing variables (`lib/theme.css`), no new colours.
- **Test:** `app/src/shell/Home.test.tsx`: renders Home with `live` of two sessions (one
  `needs_approval` with `turns: 3`, `cost_usd: 1.5`; one `working` without them) and
  `sessions` with one row of today and one of last month: the waiting card has class
  `waiting` and shows "turn 3" and "$1.50"; "Ended today" lists one row, "Older" the other
  after a query; a click on a card sends one `subscribe` with that id and sets `home` false;
  Open on an ended row adds an `endedTabs` entry and subscribes. `Strip.test.tsx`: the 🏠
  tab is first and **+** last with no session running; `h` opens Home and again closes it;
  the `#key/home` hash opens it. `hash.test.ts` and `menu.rs` tests pass.
- **Done when:** the tests pass; `make lint && make test` green; in `make dev` Home shows
  the running `claude` as a card, a click on it shows the board on it, and + comes back.
- **Docs:** `docs/help/10-start.md`: in "The strip", replace "While a Claude Code session
  runs that is not the one on the board, a row below lists each running session" with "A
  row of tabs under it: **🏠 Home** first, then one tab per running session (and the ended
  ones you kept), and **+** at the end, which goes to Home. Home shows every session as a
  card: the running ones with their state, turn and cost, the ones that ended today, and a
  search over older ones; a click on a card shows that session on the board. {key:home}
  opens Home from anywhere." Update "Which session the board shows" where it says the rows
  show only while another session runs. `40-screens.md` "The menu bar": add "Home" to the
  View list. SPEC 3.2 "The strip": the same change in its words (the tabs row always, Home
  first, + last). CHANGELOG: "A Home tab: every session as a card (running, ended today,
  older by search); a click shows it on the board; + goes there; `h` opens it."
  DECISIONS: `- <date> · owner's note 35 · Home is a board-level view (\`useUi.home\`), not
  a screen: it is a tab, lives under the strip like the sessions, and Escape or any tab
  leaves it; the leaves stay mounted and hidden while Home shows, as the other panes do
  under a zoom. Home's "Older" rows offer Replay only: an id is resolved through Claude
  Code's own log folder, which may no longer hold an old session's log.`
- **Commit:** `Notes: 35b Home: the tab, the cards, h and View → Home`.
- **Ask:** none in this step beyond the keys check in Read first.

### 3.4 × hides a running tab until Home opens it again

- **Read first:** `Strip.tsx` (`SessionRows`, `closeTab`), `store.ts` (`endedTabs`,
  `stayed`), `transport/connect.ts` (`FRESH`).
- **Change:** `store.ts`: `hiddenTabs: string[]` (not in `FRESH`: kept until the app
  quits, like `stayed`). `SessionRows`: every running tab gets the × (today only ended
  ones have it); for a running one × calls `hideTab(id, send)`: adds to `hiddenTabs`,
  `trace("hide tab")`, and when it is the session on the board, follows `newestStarted`
  of the others or opens Home when none. `tabs` filters out `hiddenTabs`. `follow()`
  removes the id from `hiddenTabs` (opening it from Home shows the tab again). Home's
  running cards show "(tab hidden)" dimly for a hidden one. A `live` list that no longer
  has a hidden id drops it from `hiddenTabs` (it ended; its ENDED tab is not shown either:
  hidden stays hidden).
- **Test:** `Strip.test.tsx`: × on a running tab removes it from the row and the board
  follows the other session; the card in Home still lists it and a click brings the tab
  back; a hidden session that ends leaves no ENDED tab.
- **Done when:** the tests pass; green.
- **Docs:** help 10-start "Which session the board shows": "× on a running session's tab
  hides the tab; Home still lists the session and a click there brings it back." SPEC 3.2
  one sentence the same. CHANGELOG: "× on a running session's tab hides it until Home
  opens it again."
- **Commit:** `Notes: 35c × hides a running tab`.

### 3.5 A replay is a tab

- **Read first:** `Screens.tsx` (`Sessions()`'s `open`, `ReplayBar`), `Search.tsx` (how a
  hit opens a replay: `jumpTo`), `store.ts` (`replaying`, `returnTo`), `Strip.tsx`
  (`SessionRows`, `follow`), `lib/replay.ts` from 3.3, `apply.ts` (the `session` frame with
  `switched`, `replay_state`).
- **Change:**
  1. `store.ts`: `replayTabs: { session: string; label: string; speed: number }[]` (not in
     `FRESH`). `startReplay(id, speed, api, label)` (lib/replay.ts) adds or moves the tab
     to the end, sets `replaying`, `returnTo` as today, sends `replay`, sets `home: false`.
  2. `SessionRows`: after the session tabs, one tab per `replayTabs` entry: "▶ <label>"
     (label = project name · the session's local date, built where the replay starts from
     the `SessionRow`); `current` while `replaying?.session` is it; × removes it from
     `replayTabs` and, when current, acts as "back to live" does (`ReplayBar`'s button:
     move that logic to `lib/replay.ts` `backToLive(api)`). A click on a replay tab that is
     not current calls `startReplay` again with speed 0 (at once): the owner was told it
     starts over.
  3. A click on a session tab or Home while replaying: `follow()` already sets `replaying:
     null`; the replay tab stays in the row (not current).
  4. `ReplayBar` stays (speed, pause, back to live); "back to live" leaves the tab.
  5. The search hit's replay and Sessions' Replay use `startReplay`.
- **Test:** `Strip.test.tsx` or a new `replayTabs.test.tsx`: Replay from Sessions adds a
  "▶" tab marked current; a click on a session tab leaves the replay (`replaying` null, the
  ▶ tab stays, not current); a click on the ▶ tab sends `replay` again with speed 0; × on
  it removes it; × on the current one also sends the back-to-live subscribe.
- **Done when:** green; in `make dev`, Sessions → Replay shows a ▶ tab, the live tab
  brings the live session back, the ▶ tab brings the replay back at once.
- **Docs:** help 40-screens "Sessions and replay": "A replay opens as a tab (▶) in the
  strip's row; your live session's tab is a click away and back; coming back to the replay
  starts it over at once; × closes it." SPEC 3.6 Sessions: the same sentence. CHANGELOG:
  "A replay is a tab in the strip (▶) instead of taking the board over; the live session is
  a click away." DECISIONS: `- <date> · owner's note 35 · A replay tab that is left and
  returned to starts over at once: the hub restarts a replay on each request and the board
  holds one session at a time until note 17's per-subscription store; the owner accepted
  this in the restatement of <date>.`
- **Commit:** `Notes: 35d a replay is a tab`.

### 3.6 Copy resume command

- **Read first:** `Shell.tsx` `boardKey` (the `copy` function the `y` key uses and where it
  comes from: `navigator.clipboard` in the app, a `shell` frame or not: read it), `Strip.tsx`
  (`SessionRows`' ended tabs), `Home.tsx`.
- **Change:** `lib/resume.ts`: `resumeCommand(cwd: string, id: string): string` returns
  `cd "<cwd>" && claude --resume <id>` with `"` in `cwd` escaped as `\"`. On an ENDED tab a
  small button ⧉ (title "Copy resume command") after the ×; on Home's ended cards a button
  with the words. Both call the board's copy function and `notify("resume command
  copied")`.
- **Test:** `lib/resume.test.ts`: the string, a quote escaped. `Home.test.tsx`: the button
  copies (the test's clipboard stub, as `y`'s tests do).
- **Done when:** green.
- **Docs:** help 10-start: "**Copy resume command** on an ended session's tab (⧉) or card
  puts `cd "<folder>" && claude --resume <id>` in your clipboard; paste it in any Terminal
  (`--resume` finds a session only from its own folder). ccboard never runs it." SECURITY.md
  "What it never does" is unchanged (nothing is run); CHANGELOG: "Copy resume command on an
  ended session: the `cd … && claude --resume <id>` line, ready to paste."
- **Commit:** `Notes: 35e Copy resume command`.

### 3.7 Stop: Home is first visible

**Ask the owner** to test Home (`make dev` or a build): Home's cards, a click, +, × on a
running tab, a replay tab, Copy resume command. List in your reply what to look at. Record
each result in TODO.md "Owner checks" the day it comes. Then 3.8.

### 3.8 The menu-bar dot shows the most urgent session

- **Read first:** `hub.rs` `tray_owner`, `send_status` (where `set_tray` is called),
  `crates/core/src/follow/` `LiveState` (its variants), `crates/core/tests/hub.rs` (a test
  with two sessions and a fake shell recording `set_tray` calls: `common/`).
- **Change:** `tray_owner()` picks by urgency first, then by the newest log: urgency order
  `NeedsApproval` = `NeedsInput` (3) > `YourTurn` (2) > `Working` (1) > `NotRunning` (0),
  read from each entry's follower `live().state`; among equals the newest mtime as today.
  A replay (`pace.is_some()`) never.
- **Test:** `hub.rs` `the_tray_shows_the_most_urgent_session`: two followed sessions, one
  working with the newer log, one needing approval: `set_tray` was last called with
  `NeedsApproval`; when the approval is answered, the working one.
- **Done when:** green.
- **Docs:** SPEC 3.7 first bullet: "The tray icon shows the state of the most urgent
  running session (needs approval or input, then your turn, then working; the newest among
  equals)". Help 40-screens "The menu bar icon": the same. CHANGELOG: "With several
  sessions, the menu bar icon shows the most urgent one." DECISIONS: `- <date> · owner's
  note 35 · The tray follows the most urgent running session, not the most recently
  modified log; the glance lines follow it too.`
- **Commit:** `Notes: 35f the menu-bar dot shows the most urgent session`.

### 3.9 Option: one slice per session in the menu-bar icon

- **Verify first:** `tauri::image::Image::new_owned(rgba: Vec<u8>, width, height)` exists
  in the Tauri version in `app/src-tauri/Cargo.lock` (expected; `cargo doc -p tauri` →
  `image::Image`). The tray icon size used today: `tray::icon` asserts width 44 (the PNGs
  under `app/src-tauri/icons/tray`, drawn by `scripts/tray-icons.py`: read it for the exact
  colours per state and the circle's geometry).
- **Read first:** `tray.rs` (`icon`, `set_tray` in `shell.rs` `AppShell::set_tray`),
  `crates/core/src/shell.rs` `TrayInfo`, `hub.rs` `send_status` (the call), `Screens.tsx`
  Settings (a checkbox row), SPEC 12 settings table.
- **Change:**
  1. Setting `tray.slices` (bool, off; SPEC 12 table; Settings → "Menu bar icon: one slice
     per session").
  2. `TrayInfo` gains `others: Vec<LiveState>` (the states of the other running followed
     sessions, most urgent first); the hub fills it in `send_status` when the setting is on
     (`setting_bool`, like `setting_u64`).
  3. `tray.rs` `icon_slices(states: &[LiveState]) -> Image<'static>`: a 44×44 RGBA buffer
     (transparent background), a filled circle of the same radius as the PNGs, split into
     `n = min(states.len(), 3)` equal pie slices from the top clockwise, each in its state's
     colour; with more than 3 sessions: one circle in the most urgent colour and the count
     drawn in white in a 3×5 pixel font scaled ×3 (digits 0 to 9 as `[u16; 10]` bitmaps; two
     digits side by side for 10 to 99). Pure pixel math, no new crate. `set_tray` uses it
     when `others` is not empty, else `icon(state)` as today.
- **Test:** `tray.rs` tests: `icon_slices` for one state equals the PNG's size and has the
  state's colour at the centre; for three states the pixel at the top-centre, bottom-left
  and bottom-right have the three colours in order; for five sessions the digit 5's pixels
  are white where the font says.
- **Done when:** green; the owner sees the slices with two `claude` sessions when the
  setting is on.
- **Docs:** help 40-screens "The menu bar icon": "Settings → Menu bar icon: one slice per
  session draws one slice per running session (up to three; more: the most urgent colour and
  their number)." SPEC 12 row; CHANGELOG: "Settings: the menu bar icon can show one slice per
  running session."
- **Commit:** `Notes: 35g one slice per session in the menu-bar icon`.

---

## Part B: the linked board (note 38)

**Decided by the owner (2026-12-09):** the board has one place in time: scroll messages
and the other reading panes follow to that turn; reading back pauses the whole board; catch
up brings every pane back together. The strip says "⏸ paused · f to catch up", no count.

**Decided on 2026-12-10 for the open points of note 38 (so they are not asked again):**
- The shared place is a **turn**. Scrolling inside one long turn moves nothing else;
  crossing into another turn does.
- **Only the pane the user scrolls sets it**; the others follow and send nothing back. A
  pane reports its top row only on **user input** (wheel, touch, keyboard inside the list);
  a programmatic scroll (`revealKey`, catch up) reports nothing, so there is no loop
  messages → turns → messages.
- The place set by a scroll is a **soft selection**: `selection.soft = true`. It stays on the
  board and is **never sent as a `select` frame** (a click still is).
- **Tiles stay at the latest.** Panes with `timeline: false` never pause (as today).
- **One paused state** for the board (`useUi.boardPaused`), one countdown (the strip),
  **the panes' own markers are dropped**; the "── new ──" divider stays per pane, driven by
  the board's `atLatest`.
- **A filter does not pause the board**; a filtered pane shows its nearest match to the
  shared turn and its own "filter active, Esc" marker (the one per-pane marker kept).
- Scrolling the driving pane to its bottom **catches up the board**.
- SDK: `props.atLatest` is the board's; `props.selection` may carry `soft: true`. Additive:
  `@ccboard/pane-sdk` 0.2.1.

### 3.10 Ask the owner before SPEC 3.3 is rewritten

**Ask the owner**, verbatim: "The linked board is next, as decided on 2026-12-09. SPEC 3.3
says the per-pane following 'must be kept the same' as the reference; the linked board
changes it to one paused state for the board. I will rewrite SPEC 3.3 in the last commit of
this part with a Decisions line saying you chose it. Confirm, and I start." Then 3.11.

### 3.11 VirtualList reports its top row on user scroll only

- **Read first:** `app/src/lib/VirtualList.tsx` (whole), its three test files, one pane
  that uses `onTop` (`panes/commands/Full.tsx` `setTop`) and `lib/follow.ts`
  `useNewDivider` (it consumes `top`).
- **Change:** `VirtualList` tracks `userScroll` (a ref set to `true` on `wheel`,
  `touchmove`, `keydown` of the list element, cleared 250 ms after the last of them with a
  timer, and cleared at once after a programmatic `scrollTo` it makes itself). `onScrollUp`,
  `onBottom` and a **new** `onUserTop?: (index: number) => void` fire only while
  `userScroll` is true; `onTop` keeps firing as today (the divider needs the first row at
  all times). Export nothing else.
- **Test:** `VirtualList.user.test.tsx`: a `wheel` event then a scroll fires `onUserTop`
  with the index and `onScrollUp`; a programmatic `scrollTo` (through `revealKey`) fires
  neither; after 250 ms of fake time the flag is clear.
- **Done when:** green; no pane changed yet.
- **Commit:** `Notes: 38a VirtualList tells a user scroll from a programmatic one`.

### 3.12 A scroll sets the shared turn (the turns highlight follows)

- **Read first:** `Board.tsx` (`select`, the selection effect), `panes/types.ts`
  (`PaneProps`), `store.ts` (`Selection`), each reading pane's `Full.tsx` that renders a
  `VirtualList` (messages, commands, diffs, errors, turns, timeline, recap, tests, web:
  `grep -rln "VirtualList" app/src/panes`), `apply.ts` (the `select` frame in),
  `sdk/pane-sdk` types (`Selection`), `docs/PANES.md`, `docs/USER_PANES.md`.
- **Change:**
  1. `Selection` gains `soft?: boolean`. `PaneProps` gains `place(turn: number): void`.
  2. `Board.tsx`: `place(turn)` sets `useBoard.selection = { turn, soft: true, src: view,
     origin: me }` when `turn` differs from the current selection's turn; sends no frame.
     The selection effect that pauses on a selection from elsewhere ignores none: a soft
     selection pauses too (the board, in 3.13; the leaf until then).
  3. Each reading pane: `onUserTop={(i) => props.place(rows[i].turn)}` with its rows'
     turn field (the pane's data knows it: `turn` on calls, events, diffs…); a row without a
     turn (the "── new ──" divider, a header row) is skipped: nothing is placed. Panes reveal
     a soft selection as they reveal a click's (`revealKey`), tiles and `timeline: false`
     panes ignore it (they do today: no reveal there).
  4. The turns pane highlights the selected turn already: nothing more.
  5. SDK: `Selection.soft?: boolean` in `sdk/pane-sdk`'s types; `package.json` 0.2.1;
     `docs/USER_PANES.md` one sentence under the selection prop.
- **Test:** `app/src/linking.test.tsx` (it renders panes together): a wheel scroll in
  messages to a row of turn 3 sets `selection.turn` 3 with `soft`, the turns pane's row 3
  has the selected class, **no** `select` frame was sent; a click still sends one.
- **Done when:** green.
- **Docs:** PROTOCOL.md unchanged (nothing new on the wire). CHANGELOG (part of 3.14's
  sentence). DECISIONS (3.14).
- **Commit:** `Notes: 38b a scroll sets the shared turn`.

### 3.13 One paused state for the board

- **Read first:** `Board.tsx` (per-leaf `useFollowState`, the `useUi.paused` effect, the
  `catch_up` handler, the paused marker JSX), `lib/follow.ts` (`useFollowState`,
  `useNewDivider`), `ui.ts` (`paused`), `Strip.tsx` (`paused` count), `Shell.tsx` (`f`),
  `follow.test.tsx`, `Board`'s tests, `App.test.tsx`.
- **Change:**
  1. `ui.ts`: `paused: Set<Path>` → `boardPaused: boolean` and `pausedLeft: number` (the
     seconds to catch up). `resetUi` covers them.
  2. One `useFollowState` for the board, in the component that renders all leaves
     (`Board`'s root), with `filtering = false` (filters do not pause the board). It writes
     `boardPaused` and `pausedLeft`. Each leaf receives `atLatest`, `pause`, `follow` from
     it as today's props; the per-leaf hook and the `useUi.paused` effect go.
  3. A leaf with a filter: `pause` from it is ignored (`filtering` per leaf stays local:
     the leaf's `pause` is wrapped to a no-op while its filter is set); its marker says
     "filter active, Esc" as today; the board's state is untouched.
  4. The paused marker per leaf is removed; `useNewDivider` keeps working with the
     board's `atLatest`.
  5. `onBottom` of the **driving** pane (the one that last called `place`, or any pane when
     none did) calls the board's `follow`: scrolling to the bottom catches up the board.
  6. `catch_up` (`f`, View → Catch up, the strip's click): the board's `follow()` once,
     then every list scrolls to its bottom (today's loop over `.vlist`).
- **Test:** `follow.test.tsx` and `linking.test.tsx`: a wheel scroll up in commands sets
  `boardPaused` true and messages stops following too (a new event does not scroll it);
  `f` sets it false and both are at the bottom; a filter typed in diffs leaves
  `boardPaused` false; scrolling the driving pane to its bottom sets it false; the
  countdown reaches 0 after `followAgainSeconds` and the board follows again (fake timers).
  Remove the tests that counted paused leaves.
- **Done when:** green.
- **Commit:** `Notes: 38c one paused state for the board`.

### 3.14 The strip's text, SPEC 3.3, the help

- **Read first:** `Strip.tsx` (the `strip-paused` JSX), `docs/SPEC.md` 3.3 "Following",
  `docs/help/10-start.md` "Catching up", `docs/PANES.md` (if it describes pausing),
  `docs/USER_PANES.md` (`atLatest`).
- **Change:** the strip shows, while `boardPaused`: `⏸ paused · catching up in <N> s ·
  <key> to catch up` (the key through `hint("catch_up", keys)`; the count of panes is gone;
  a click catches up). SPEC 3.3 "Following" bullet becomes: "**Following.** The board has one
  place in time. While Claude works every reading pane shows its newest entry. Scrolling up
  in one reading pane pauses the board: the other reading panes go to the turn it shows and
  stay with it as it scrolls; a click on an entry does the same, exactly (the selection).
  The strip says '⏸ paused · catching up in 20 s · f to catch up'. The board catches up
  after 20 s without interaction, on `End` or `f`, on a click on the strip's words, or when
  the pane being read is scrolled to its bottom; then every reading pane is at its newest
  entry again. Entries that arrive while paused start under a thin '── new ──' divider in
  each pane. A filter pauses nothing: the filtered pane shows what matches, nearest the
  board's place. Tiles and the panes of one current state (cost, to-dos, git…) never pause.
  (Until 2026-12, panes paused one by one, as the reference did; the owner chose one place
  in time on 2026-12-09.)" Help 10-start "Catching up": "The board has one place in time.
  Scroll up in messages (or any reading pane) and the whole board pauses: the other panes go
  to the turn you are reading and follow your scroll; the turns pane's highlight shows
  where you are. The strip says '⏸ paused · catching up in 20 s'; {key:catch_up} catches
  up (View → Catch up), so does a click on those words, `End`, or scrolling the pane you
  read back to its bottom. After a while without a key or a scroll the board catches up by
  itself (Settings → Catch up after). A filter in a pane pauses nothing. Notifications, the
  strip's state and the menu bar icon stay live while you read." `docs/USER_PANES.md`:
  "`atLatest` is the board's, not the pane's."
- **Test:** `Strip.test.tsx`: the paused text with no count; a click catches up.
- **Done when:** green; the owner sees it in `make dev`.
- **Docs:** CHANGELOG: "The board has one place in time: scroll up in one pane and every
  reading pane goes to that turn and pauses with it; the turns pane's highlight follows your
  scroll; catching up brings them all back together. The strip says '⏸ paused · f to catch
  up' instead of counting panes." DECISIONS: `- <date> · owner's note 38 · The linked board:
  one paused state and one place in time (a turn) for the reading panes, set by the pane
  the user scrolls (user input only, so a reveal never loops), kept on the board as a soft
  selection never sent to the server; filters pause nothing; the per-pane markers are gone,
  the strip is the one marker. SPEC 3.3 rewritten: the owner chose this over the
  reference's per-pane pausing on 2026-12-09.` SDK 0.2.1 in `sdk/pane-sdk/package.json`
  and its CHANGELOG if it has one.
- **Commit:** `Notes: 38d the strip's words, SPEC 3.3 and the help for the linked board`.
- **Ask:** the owner, after the commit: test the linked board (scroll messages: the turns
  highlight moves, commands and diffs follow; `f`; a filter). Record the result in TODO.md.
