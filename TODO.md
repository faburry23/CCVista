# Open work

The one place where status lives: every open item is here, and only here, with a checkbox.
Detail lives in the file an item links to; when an item is done, tick it (or delete it) in
the same commit. What each document is for: CLAUDE.md, "The documents". Work happens on
`dev`; `main` changes through a pull request.

## Before every commit, Claude: keep every file current (read this each time)

The owner found on 2026-12-09 that a whole session kept only this file and the owner's
notes current, while `docs/plans/next.md` and CLAUDE.md still said to push after each
commit (a rule the owner replaced: commit at every step; push only when the owner asks,
and a push opens the pull request with it; merge only when told), a closed issue stayed open and done notes stayed. CLAUDE.md had the
docs rules; they were not applied. So, at every commit, not only at the end of a session:

1. **Re-read CLAUDE.md** "The documents", "Before each commit, the docs checklist" and
   "Rules that are never broken". The owner's word in this conversation wins over any
   file; a file that says otherwise is fixed in the same commit.
2. **The checklist, every line, every time:** this file (tick, add, or delete a done
   line); `docs/SPEC.md` if behaviour changed; one `docs/DECISIONS.md` line if something
   was chosen; `docs/help/` if the user sees it; `CHANGELOG.md` if a user would notice.
3. **`docs/plans/`, every file, not only owner-notes:**
   - `next.md`: its order matches "Next for Claude" below; a done phase's section is
     deleted; its working rules match CLAUDE.md's (push only when asked, and then push
     and open the pull request together; merge only when told).
   - `steps.md`: a done step is deleted (its record goes to `docs/archive/phases.md`).
   - `owner-notes.md`: a note done and checked by the owner is deleted; links to it fixed.
   - `issues.md`: an issue the owner confirmed gone moves to `docs/archive/issues.md`.
   - A plan file whose work is all done moves to `docs/archive/` with the archive header.
4. **The owner's checks:** when the owner reports a test, record each result here the
   same day (ticked, or what is left), not only in the notes.
5. **Before saying "done" to the owner,** run
   `git diff --stat origin/dev` and look at each plan file once: is anything in it no
   longer true?

## Next for Claude, in order: the road to v1

**What v1 is (owner, 2026-12-10):** the whole backlog, on the latest crates and packages,
with two or more windows; the release users are given to test. Linux and Windows ship as
CI-built packages, untested by hand. The three cost features (9.10 to 9.12) and the Web
page pane are in. Updates stay as today: Help → Check for updates… opens the releases page
in the browser and the app itself never connects (the opt-in signed updater, note 32, is
after v1). How to work and the index: [plans/next.md](docs/plans/next.md); each phase's
steps: `docs/plans/phase-N-*.md` (linked below). Done lines are deleted here (git keeps
them); what the owner still has to check is under "Owner checks".

**First, what the session of 2026-12-23 left** (the hand-over,
[handover-2026-12-23.md](docs/plans/handover-2026-12-23.md), says how to do each; in this order).
- [x] **Pull request 44** (`dev` to `main`): every check passed, `bench` and macOS
  included, and the owner merged it on 2026-12-23. `bench` runs only on pull requests and
  `make test` skips it: **run `make bench` by hand after a change to `state/`, `watch/`,
  `follow/`, `adapter/` or `export/redact.rs`**.
- [x] **The full check on `dev`:** `make lint && make test` exit 0 three times on
  2026-12-23, the last after the pane query batch: 1576 passed, 0 failed, 9 ignored.
  After it came documentation commits and one Windows-only lint fix in `paths.rs`.
  `Help.test.tsx` "? opens the help screen" timed out only in agents' runs under load.
- [x] **A pane's query limits** (`store/query.rs`): on `dev`, seven commits, documented.
  Its three decisions are the owner's (the hand-over, section 7).
- [x] **The documents the batches owe:** written for every batch (two passes and the
  query batch's own).
- [x] **The wiki** (`~/Desktop/Development/Rust/ccboard-wiki/`, outside the repository):
  pushed on 2026-12-23; its CHANGELOG link points at `main` since 2026-12-24.
- [x] **Push `dev` and open the pull request** to `main`: done 2026-12-23, pull request 44.
- [x] **One owner per data folder** (the architecture review's change 4): on `dev`, six
  commits "Owner: …". Its trade-off is the owner's to confirm (the hand-over, section 7).
- [x] **A request id on what saves** (the architecture review's change 5, the wire
  part): on `dev`, three commits "Protocol: …"; a failed notes or bookmark write says
  "not saved:" and why. It was built under the owner's "full auth for tonight", after
  being named to the owner as one of six things taken as allowed; the owner did not answer
  that point by name, so it is theirs to confirm (the hand-over's section 7).
- [ ] **The open decisions for the owner:** the list is the hand-over's section 7
  ([handover-2026-12-23.md](docs/plans/handover-2026-12-23.md#7-open-decisions-for-the-owner));
  nothing there is built until the owner says.
- [ ] **The open findings worth doing first** (issues.md 39, "Open"): `store/search.rs`
  reads a NULL `tests_ok` as "no test ran"; `archive_bytes` and `index::ensure` still
  take `..jsonl` for a session; an approval notice dropped because a board
  window is in front is never repeated; a user of the app alone never re-indexes after
  an indexer change (the owner's re-index at start is not built: `index_file` indexes
  without the session lock); "your turn" for ever with no live file and no hook (a gap
  in SPEC 7.2: the owner decides the rule first); a panic inside `Follower::poll` still
  loses the rest of that chunk; the hook command's quoting on Windows and a tray guard
  on Linux (skipped: the hand-over's appendix, "Platform fixes").

**Phase 1, the upgrades** ([phase-1-upgrades.md](docs/plans/phase-1-upgrades.md); so
everything after is built once, on the versions that ship; one commit each).
- [x] **notify 7 → 9** (1.1). Done 2026-12-10, no code change; CI on the three
  systems with the v1 pull request.
- [ ] **React 18 → 19, react-markdown 10, @types/react 19** (1.2). Built 2026-12-10 (873
  tests, no warning); left: the owner checks the board by hand (every pane once, the
  games, a replay, Settings, Help), then tick. 2026-12-15: every pane opened (issues 8, 9);
  left: the games, a replay, Settings, Help.
- [x] **eslint-plugin-react-hooks 5 → 7** (1.3); work through the new warnings.
- [x] **eslint 9 → 10, @eslint/js 10** (1.3b), if typescript-eslint accepts it.
- [x] **Vite 6 → 8 with @vitejs/plugin-react 6** (1.4; the build target and the macOS
  minimum made to agree).
- [x] **vitest 4 → 5 and jsdom 25 → 31** (1.5; app and SDK together).
- [x] **tokio-tungstenite 0.29, similar 3, getrandom 0.4** (1.6).
- [ ] **TypeScript 5.9 → 7** (1.7) once typescript-eslint supports it. 6.0.3 is in since
  2026-12-12 (Dependabot #34), in the SDK too since 2026-12-12 (by hand), so 1.7 is 6 → 7 in
  both folders; 7 waits: typescript-eslint 8.75.0 supports `>=4.8.4 <6.1.0`.
- [x] **`dependabot.yml` offers majors again** (1.8).
- [x] **The pull request after the upgrades** (1.9): pull request #28, phases 1 to 5 and the
  changes.md fixes, merged by the owner 2026-12-12.

**Phase 2, fixes and decisions that shape what follows** ([phase-2-fixes.md](docs/plans/phase-2-fixes.md)).
- [x] **Note 22** a new session neither asks nor switches: fixed 2026-12-08; checked by the
  owner 2026-12-15 (`claude` in another folder and a prompt: the tab comes and it asks;
  Stay keeps the board).
- [x] **Note 30** the duplicate follower for 30 s after start (2.2; decided 2026-12-10: the
  board subscribes by id from the start, the hub sends `live` on every connect). Checked
  2026-12-15 in the owner's debug log of the installed app (e390165, two `claude`
  running), not `make dev`: one `board: first subscribe` line, no "another follower
  records this session".
- [x] **Note 31** the webhook (2.3): kept, the owner decided 2026-12-10; the help puts
  Tailscale first.
- [x] **Note 40** macOS's file-access question (2.4): usage strings in Info.plist, a help line.
- [x] **Phase 10's second "Done when"** (2.5): every archived step re-read against the
  code; [the re-read](docs/archive/2026-12-10-reread.md).

**Phase 3, the board's structure** ([phase-3-home-linked-board.md](docs/plans/phase-3-home-linked-board.md)).
- [ ] **Home** (note 35; 3.1 to 3.7; the design confirmed by the owner 2026-12-10, the
  menu-bar dot dropped): the `live` frame's turn and cost (3.2), the tab and cards and `h`
  (3.3), × hides a tab (3.4), a replay is a tab (3.5), Copy resume command (3.6), the
  owner's test (3.7). Built 2026-12-10 (3.2 to 3.6). The owner's test 2026-12-15: `h`, ×
  and back from Home, Copy resume command pass; issues 4 and 5 found; left: a replay tab.
- [ ] **Note 38** the linked board (3.11 to 3.14; SPEC 3.3's rewrite confirmed by the owner
  2026-12-10): VirtualList's user scroll (3.11), a scroll sets the shared turn (3.12), one paused state
  (3.13), the strip's words, SPEC and help (3.14). Built 2026-12-10. The owner's test
  2026-12-15: scrolling messages pauses the board and the others follow, `f` catches up;
  issues 6 and 7 found (the highlight after `f`, Esc after a filter).

**Phase 4, windows** ([phase-4-windows.md](docs/plans/phase-4-windows.md); expand with the advisor first).
- [ ] **Note 10** more than one window: File → New Window, a layout and a follow target
  per window, Close Window hides to the tray only for the last one. Built 2026-12-10 (4.1 to
  4.7); left: the owner's check (4.8). 2026-12-15: ⌘N opens a second window, ⌘W closes
  it; issue 16 (it comes back with `main`'s layout, not its own).
- [ ] **Note 17** a session per window and split views of two sessions (the store kept per
  subscription, each pane bound to one): a phase of its own, after note 10. Built 2026-12-11
  (4.11 to 4.20); left: the owner's check.

**Phase 5, the advanced user's features** ([phase-5-features.md](docs/plans/phase-5-features.md); expand with the advisor first).
- [ ] **Note 7** the risk rules: an Advanced section in Settings (the set on or off, a
  level and a notify switch per built-in rule), Edit rules… creates `rules.toml` from a
  template; the "finding" switch split into dangerous commands and secrets; the secrets,
  claims and loops watchers each on or off. Built 2026-12-11 (5.1a to 5.1f); left: the
  owner's check (phase-5-features.md, end of 5.1). 2026-12-15: `rm-recursive` at caution
  shows ⚠; left: the rest of 5.1's check.
- [ ] **Note 11** Ctrl+O in diffs: this turn's or the session's changes to the file in VS
  Code as a `.diff` file written in CCVista's folder (the owner decided 2026-12-10). Built
  2026-12-11 (5.2a to 5.2d); left: the owner's check (phase-5-features.md, end of 5.2).
  2026-12-15: issue 12 (2 and 3 fail on changes made through Bash).
- [ ] **Note 15** replay controls: go to the end, go to a turn, step, change the speed.
  Built 2026-12-11 (5.3a to 5.3d); left: the owner's check (phase-5-features.md, end of
  5.3).
- [ ] **Note 16** Sessions: delete one, keep one, a project's default; the database's size.
  Built 2026-12-11 (5.4a to 5.4d); left: the owner's check (phase-5-features.md, end of
  5.4).
- [ ] **9.10 Budget alerts**, **9.11 Compaction warning**, **9.12 Turn-cost outliers**
  (steps.md; one each). Built 2026-12-11; left: the owner's checks (each step's "Done
  when" in steps.md).
- [ ] **The Web page pane back on** (4.3 and B.15a–c in steps.md): back in the pane menu
  2026-12-11 (4.3a); left: why YouTube no longer plays (the owner's description first,
  then the user agent, phase-5-features.md 5.6) and the owner's checks below.
- [x] **Note 1** the main JS file over 500 kB: measured; the help screen loads on demand;
  the warning stays (owner, 2026-12-11).
- [x] **Note 36** a Help item "Open the board in your browser" only (the owner decided
  2026-12-10; tailnet sharing stays the command inside the app). Built 2026-12-11; left:
  the owner's check (in the app, Help → Open the board in your browser opens a tab that
  shows the same board, and a link in it opens in that browser): passed 2026-12-15;
  issue 13 found (the token not visible).

**Phase 6, release plumbing and the owner's checks** ([phase-6-plumbing.md](docs/plans/phase-6-plumbing.md)).
- [ ] **`tauri-action` v1 inputs** checked in `release.yml`; version 0.2.0 in
  `tauri.conf.json` and the workspace (in since 2026-12-22, step 6.1b); a pre-release tag whose `.dmg` opens on a fresh user
  account by the README's steps (4.4's remaining part; no updater). 6.1 and 6.2 expanded
  2026-12-21 (6.3 was not expanded; its parts 1, 2 and 3 were built 2026-12-22 from the
  plan's "Decided" list and the owner's answers, the Note 26 line below); the inputs checked the same day against the pinned v1.0.0:
  nothing to change in `release.yml` (6.1a); 0.2.0 is in and on `main` (6.1b; pull request 41,
  CI green on the three systems, merged by the owner 2026-12-22); the tag `v0.2.0-rc.1` exists, its draft release is gone (2026-12-24); `v0.2.0-rc.2` was tagged, built and published by the
  owner (seen published 2026-12-24), who installed it and said it works; left: the `.dmg` of `v0.2.0-rc.3` on a fresh account (6.1c).
- [ ] **The owner's checks** under "Owner checks" and "Waiting on the owner" below, triaged:
  each ticked, or moved to after v1 by the owner.
- [ ] **Note 26** better notifications (6.3): text, colours, sounds; the duplicate "Claude needs
  your approval" after the dangerous-command one. Built 2026-12-22: the title names the
  project folder; one switch for the sound (`notify.sound`, "default" or "none"; the
  owner: "one switch for sound"); colours: a system notification takes none, nothing to
  build. The duplicate (part 1) is built as **one notice per open prompt** (owner,
  2026-12-22), not the plan's skip by call id, which matched neither real case found:
  a second notice for the same prompt only to say the command is dangerous (issues.md
  39, "Plan 6.3", with what is not verified). Left: the owner's checks below.

**Phase 7, last, once the screens are settled** ([phase-7-tour-spanish.md](docs/plans/phase-7-tour-spanish.md)).
- [ ] **Note 27** a tour on first launch, skippable, again from Help → Tour.
- [ ] **Note 28** Spanish, and everything ready for other languages (board, help, menus,
  notifications).

**Phase 8, the release** ([phase-8-release.md](docs/plans/phase-8-release.md)).
- [ ] CHANGELOG's Unreleased cut into 1.0.0; README's status line and install steps for the
  packages; version 1.0.0.
- [ ] **4.5 the eight-hour run** as acceptance: numbers into docs/MEASURE.md, memory grown
  less than 20 %.
- [ ] Tag `v1.0.0`; the release page lists the four packages and how to open them.
- After v1: the opt-in signed updater (note 32), and whatever the owner adds.

## Waiting on the owner (built; only the owner can finish these)

- [x] **The rename to CCVista** (from ccboard, 2026-12-24; docs/DECISIONS.md, "name"):
  merged with pull request 45 on 2026-12-24; the owner says the rename's changes are all
  checked (2026-12-24).
- [ ] **The pre-release `v0.2.0-rc.3`:** its notes
  ([0.2.0-rc.3.md](docs/release-notes/0.2.0-rc.3.md)), CHANGELOG and README are written
  (2026-12-24). Left: `dev` pushed and merged; then the owner's tag and the publishing
  ([phase-6-plumbing.md](docs/plans/phase-6-plumbing.md), 6.1c, has the commands).
- [ ] **Rust 1.101 or newer** (pinned to 1.100.1 on 2026-12-24): look again in the second
  half of January 2027. Known on macOS: one complaint left of its linter, "items after a
  test module" (`crates/core/src/export/redact.rs`, the tests go to the file's end);
  Windows and Linux not seen.
- [ ] **The wiki says ccboard still** (`~/Desktop/Development/Rust/ccboard-wiki/`, outside
  the repository; seen 2026-12-24): its pages for the new name, pushed on the owner's word.
- [ ] **changes.md, groups A and B** (owner, 2026-12-11: do them; C and D wait for the
  owner's triage). One commit per item, the item deleted from
  [docs/plans/changes.md](docs/plans/changes.md) when done. Done: A1 to A6, B1 to B6, B8 to B14 (B9, B10, B11 and B13 in part), B16 to B18 (B18 in part). Left: B7, B15, and the open halves.

Steps of the old PLAN section 14; each one's full text is in
[docs/plans/steps.md](docs/plans/steps.md).

- [ ] **3.7 Parity check and first measurement.** Parity is in docs/archive/PARITY.md; the server's
  numbers in docs/MEASURE.md. Left for the owner: the Chrome tab's CPU while Claude works
  (Chrome's task manager), ten minutes of the `twelve` layout on a live session.
- [ ] **4.4 Release build** (the step's old name: "and updater"). The tag builds the four
  packages (seen with a test tag, 0.2, 2026-12-04, since deleted), unsigned until the
  owner provides secrets; the README says how to open them. Left: a `.dmg` that opens on
  the owner's Mac or a fresh user account (phase 6.1c, the owner's pre-release tag).
  No updater in v1 (SPEC section 10, DECISIONS): the opt-in signed updater is after v1
  (note 32) and would need a signing keypair from the owner. The `.dmg` is Apple silicon
  only; an Intel build would add an `x86_64` runner.
- [ ] **4.5 All-day measurement.** Eight hours on the owner's side monitor, `make measure`
  every 30 s; numbers into docs/MEASURE.md, memory grown less than 20 %. A run was started
  2026-12-02 on 599bc0a (`--find --seconds 28800 --interval 30 --log ~/Desktop/measure.csv`);
  the WebKit helper (not seen by the sampler) was at 64 MB at the start: note its end value.
  2026-12-15 on e390165: cut after 1 h 34 min when the app closed by itself (issue 14);
  the partial figures in docs/MEASURE.md; to run again from the start of a day.
  2026-12-16, 09:46 to 17:46, e390165, `ten`, one window: memory fell (the app 96 → 33 MB,
  its page 156 → 97 MB), CPU under 1 % each; the window was covered most of the day
  (docs/MEASURE.md, with the caveat). 2026-12-17, 09:49 to 17:49, the same install, `ten`,
  one window, visible on Sidecar: memory fell again (the app 54 → 30 MB, its page 106 → 3
  MB), CPU under 1 %; the internet went down at 15:00, so Claude worked five hours, not
  eight (docs/MEASURE.md). 2026-12-21, 10:05 to 18:05, e390165, `ten`: memory did not grow
  and CPU stayed low, but the debug log shows the board on an idle session most of the day
  (the working one was read only from 17:49) and no board from 10:24 to 11:42: not counted
  (docs/MEASURE.md). Left: another run with the board on the working session all day.
- [ ] **5.1 Games.** Built; in Chrome the runner held 60 fps. Left for the owner: 60 fps in the
  desktop app, and the keys stay in the game (focus a Runner or Snake pane).
- [ ] **7.1, 7.2, 7.3** other devices and systems. 7.3: the core tests pass on Windows in
  CI, the `.msi` builds and fetches WebView2 (2026-12-04); left: a manual run on a Windows
  machine or VM, noted in a commit. 7.2: the `.AppImage` and `.deb` build; left: a live
  session in an Ubuntu VM, the tray, WebKitGTK quirks. 7.1 was set aside by the owner.
- [ ] **8.2 SDK and dev loop.** Built. Left for the owner: build a pane from the tutorial in
  docs/USER_PANES.md without reading the app's code.
- [ ] **9.13 Tester kit.** `make tester` gives the zip (13 MB, checked 2026-12-04). After
  the owner checks below: Help →
  Debug log ticks and a restart writes this run's file in debug-logs (checked by the owner
  2026-12-09); unzip the kit on a Mac without Rust (or a
  fresh user) and double-click both `.command` files; then send the zip with TESTER.md.

## Owner checks (built and tested; only you can check these, in the built app)

**The fixes of 2026-12-23, as one walk** (none was seen in a window: the tests read the
style sheets or run in jsdom; in this order, in the build made after the merge).
- [ ] **Opening the build** the pre-release `.dmg` on your Mac: say what `xattr -dr
  com.apple.quarantine /Applications/CCVista.app` did: the app opens after it, or the
  message macOS still gives.
- [ ] **Selected rows** in both themes, select a row in commands, errors and diffs: the
  coloured text on it (an error's red, a diff's green and red, a dim note) is readable.
- [ ] **Field edges** the edge of a text field and of a select is visible on every
  surface in both themes: Settings, the filter box, Home's search, the replay bar's
  go-to field; a disabled control in Settings looks disabled and is still readable.
- [ ] **The focus ring** Tab through the strip, a screen and a pane's tools: a 2 px
  ring in the accent colour on each control, none cut off by its neighbour; the small
  buttons (a pane's tools, the find box's ↓ ↑, the page bar) take a click a little
  outside their glyph and nothing moved; the delete confirmation in Sessions has a red
  edge.
- [ ] **The strip's ellipsis** while Claude runs a command with a long first line, the
  strip's text ends in … and the buttons after it are whole; the pin's button looks
  plain; what follows a question or a notice keeps its size.
- [ ] **The notes editor's keys** on the Mac, typing in the notes editor: Option+arrows
  move the caret by a word; Ctrl+p, Ctrl+y and Ctrl+w do nothing to the board; Escape
  leaves the editor (and the zoom); the new-entry key set in Settings adds an entry.
  In a one-line field (Home's search, the replay bar's go-to): Alt+arrows move the
  pane focus, Ctrl+p opens the pane menu, Escape leaves the field. Escape in the
  zoomed Web page pane's address bar leaves it too.
- [ ] **Other keys** `/` in a pane with no filter (cost, timeline) opens no box and
  the strip says so; with the pane menu open, `z`, Ctrl+w and the menu bar's View
  items do nothing behind it; with CapsLock on, `f` catches up; during a replay, a
  click on that session's own tab leaves the replay; a paused board does not catch up
  while you scroll on down through one long turn.
- [ ] **Panes keep what they hold** open an entry and scroll in one pane, then split,
  close and move the others: it stays as it was; a Web page pane and a user pane do
  not reload, and a moved page follows its pane; two panes of one view keep their own
  filters after a move; the focus and the zoom stay with their pane (Alt+arrows while
  zoomed, Escape); the gaps, a divider's hit area, a nested divider's drag and the
  smallest pane look right; Tab order after a split; quit and reopen; an old named
  layout loads; a second window.
- [ ] **Notes with no connection** (in a browser tab on `ccvista serve`: stop the
  server, type in the notes editor, start it again) the head says "not saved yet:
  disconnected", then "saved", and the text is there after a reload.
- [ ] **The Host check over Tailscale** `ccvista serve --tailscale`, then the board
  from another device of the tailnet by its tailnet name: it loads. Never run behind
  a real `tailscale serve`; if the page is refused, say what the browser shows.
- [ ] **The data folder's permissions** an existing folder keeps the mode it had
  (0755 from earlier versions; new ones are made 0700): `chmod 700` it if you want it
  closed to other users of the Mac; the release notes say so.
- [ ] **Private vulnerability reporting** the README sends a security report to the
  repository's Security tab → Report a vulnerability: turn it on in the repository's
  settings (Code security), or that page offers nothing.
- [x] **Publish rc.2, not rc.1:** `v0.2.0-rc.2` is published (seen 2026-12-24). The old
  draft `v0.2.0-rc.1` is gone (2026-12-24).
- [x] **The release workflow at that tag:** seen in the run of `v0.2.0-rc.2`
  (2026-12-23, read 2026-12-24): the version job passed, the Rust channel step worked on
  Windows, Tauri took `-- --locked`, the release has the four packages and
  `SHA256SUMS.txt`, is a pre-release, and is one, not two.

**The batches merged after that walk was written** (2026-12-23; none was seen in a
window, heard in a screen reader or run on Windows or Linux).
- [ ] **Two CCVistas on one data folder** start the app, then `ccvista serve` in a
  terminal: it prints the note that another CCVista owns the data folder. In the
  serve board, Settings shows the line under Recording, and Delete… in Sessions says
  "not deleted: another CCVista owns this data folder: delete it there". One webhook
  post per approval. Quit the app: `serve` takes over within seconds. `ccvista serve
  --no-record` first, then the app: the app records. `ccvista clean --archive-days 30`
  beside the app prints its note. Then say yes or no to the trade-off (the hand-over,
  section 7): a session open only in the second one's board is not recorded.
- [ ] **Long outputs capped** a command with an output over 1,000 lines: Enter opens its
  last 1,000, Enter again shows all, once more closes. A large new file in diffs,
  unified and side by side: its first 1,000 lines. Filter a word far from the shown
  part: it is found. `Y` copies all of it. "expand all" opens long entries at the cap.
  The messages pane feels the same.
- [ ] **Notes and bookmarks not saved** with a data folder that cannot be written: the
  notes head says "not saved:" and why, `b` says "… · not saved: …"; what you typed
  stays.
- [ ] **Keys after the second board review** a Japanese input method: Escape during a
  composition leaves the editor alone. Settings → Keys: swap two keys, then "default"
  on one: both go back and a line names the other; import `{"keys":{"zoom":"e"}}`: a
  line says which action is not on its saved key. The "expand all" button's click area
  against the first row; a game's focus ring.
- [ ] **VoiceOver** the steps are in
  [handover-a11y-review.md](docs/plans/handover-a11y-review.md) (two walk-throughs).
  The new ones: `,` then Tab stays inside Settings, Escape returns the focus; Sessions
  ⋯ Delete…: the focus is on Cancel, Escape closes the question only; Alt+arrow says the
  pane ("Turns pane"); `y` says "copied" once; a notice while Settings is open (it may
  be silent); quit `ccvista serve`: "disconnected" is said once, and "connected again"
  once.
- [ ] **A webhook address that is not http** type `ftp://x` in Settings → Webhook URL:
  the line under the field says "not saved: a webhook address starts with http:// or
  https://".
- [ ] **The board through a forwarded port** `ssh -L 9000:127.0.0.1:<port>` (or any
  port forward) and the board at `127.0.0.1:9000`: it loads. `ccvista serve
  --allow-host NAME` behind a proxy of yours, if you have one.
- [ ] **Windows and Linux** the walk-throughs are in
  [handover-platform-readthrough.md](docs/plans/handover-platform-readthrough.md); the
  steps with something new to confirm: Windows 3, 4, 6, 8, 10 and the W31 delete check;
  Linux 2 and 6 (Install hook… from an AppImage is refused). On both: with CapsLock on,
  Shift+F follows the newest session; a character typed with AltGr (`[` on a Spanish
  or German layout) is that character, not a board key.

- [ ] **Issue 39, a pane's manifest** with the app open, `ccvista panes dev` on an
  example (`examples/panes/clock`), change its manifest's `title`, save: the pane shows
  the new title without reloading the page. And `ccvista panes install` of a folder
  whose manifest's id is `cost` is refused ("id "cost" is a built-in pane's id: choose
  another").
- [ ] **6.3, notification titles** with the board's window not in front: a notification
  for a session in the folder `demo` reads "Claude finished · demo" (and so for an
  approval, a question, a finding); never the path.
- [ ] **6.3, notification sound** Settings → Notification sound on "default": a
  notification plays the Mac's notification sound (none was ever heard before: say
  whether one is now); on "none" it comes silently.
- [ ] **6.3, a dangerous command's approval** with the board's window not in front,
  let Claude ask to run a command CCVista marks as dangerous: say how many
  notifications came and what each said. Expected: one, "Needs approval · a dangerous
  command (commands pane)"; or two, a plain "Needs approval (questions pane)" and then
  the dangerous one. Never a plain one after the dangerous one.
- [ ] **Issue 39, a hidden file of the home folder** with a session started in your
  home folder, open the files pane and select `~/.npmrc` (or `~/.zshrc`): the name is
  listed, and instead of its text the pane shows "a hidden file or folder of your home
  folder: not read".
- [ ] **Issue 39, ⌘W on `main`** with a second window (⌘N) on screen, ⌘W on the first
  window, then ⌘N: the new window has the first window's layout (it is `main` again),
  not a fresh `default`.
- [ ] **Issue 39, Export twice quickly** on a long session: Export with "Redact
  secrets" unticked, and at once again with it ticked: one file is saved, the redacted
  one.
- [ ] **Issue 39, "not copied"** Ctrl+y, `y` on a search hit and Copy resume command
  still say "copied…" and the clipboard holds the text; if "not copied" ever shows, note
  what you did (it is said when the system refuses the clipboard).
- [ ] **Issue 39, the menu bar behind a screen** with Settings open, View → Zoom pane,
  Pane menu…, Catch up, Home and Copy board as text do nothing; on Home the same but
  View → Home, which leaves it; with neither open they act.
- [ ] **Issue 39, the files pane's other keys** mark a file Claude did not touch, press
  `t`: `y`, `Y`, `g` and Ctrl+o do nothing (with a file open, `y` copies that one);
  `t` again and they act on the mark.
- [ ] **Issue 39, an Ended today card** of a session begun before midnight shows the
  time it ended, not yesterday's.

- [ ] **Issue 39, Home's keys** on Home with a board behind it: `z`, the arrows, Enter,
  `/`, Ctrl+w and End do nothing to the panes (leave Home: the layout, the zoom and the
  place are as they were); `h` and Escape leave Home, also when a files pane has the
  focus; `,` opens Settings over Home and Escape goes back to Home. With Settings open,
  End scrolls the screen, not the pane behind.
- [ ] **Issue 39, Ended today** a session started before midnight and ended after it is
  under Home's "Ended today" the next morning, not missing.
- [ ] **Issue 39, Search's "more"** a search with more than fifty hits: Tab to "more",
  Enter: the next fifty come and no replay opens.
- [ ] **Issue 39, the files pane's Enter** mark a file Claude did not touch with the
  arrows, press `t` (touched only): Enter opens nothing; `t` again: the mark is back
  and Enter opens the file.
- [ ] **Issue 39, two files panes** two files panes on one session, a different file
  open in each: both show their file, none stays on "reading…".
- [ ] **Issue 9** Help → Turn on Claude Code's to-do tools…: the dialog shows the line and
  the file; Yes adds it to `~/.claude/settings.json` and nothing else changes; a new
  Claude Code session keeps a to-do list and the To-dos pane shows it; Turn off… takes
  the line out.
- [ ] **Issue 2** Home → Replay on an ended card: the bar says "⏸ replay paused … turn 1 of
  N", ⏭ steps a turn and ▶ shows the rest; no "replay done" with greyed controls.
- [ ] **Issue 3** a session on a `[1m]` model at about 180k of context: no "context nearly
  full" notification, and the cost pane says "/ 1.0M … · 1M window".
- [ ] **Issue 4** Home: the card of a long session shows no cost until one is known, never
  a false $0; then open that session's cost pane and say whether it shows a total (why it
  had no saved cost is still to find out).
- [ ] **Issue 5** Home: close a running session's tab with ×, then `/exit` in it: its card
  stays, under "Ended today", with ENDED, Open and Copy resume command.
- [ ] **Issue 6** scroll messages (the board pauses, turns highlights that turn), click
  another pane, `f`: every pane goes to the end and turns no longer keeps the old turn
  highlighted.
- [ ] **Issue 7** `/` a phrase in messages, Enter to step to a match, Esc: the pane stays
  on the entry the find was on, no jump to an unrelated turn. (A filter cleared before any
  Enter still keeps the list's offset: known, in issues.md.)
- [ ] **Issue 8** the files pane's full view: it opens on the list of files with none open; a
  click opens one; ↓ / ↑ move a mark over the files and Enter opens the marked one.
- [ ] **Issue 12** in diffs, Ctrl+O then 2, and then 3, on a change made through Bash (the
  TODO.md of 2026-12-15): VS Code opens a diff (the changes as logged when the file
  cannot be rebuilt), not "the file could not be rebuilt from the log".
- [ ] **Issue 13** Settings → "This board in a browser" → Copy the board's address with its
  token: pasted into a browser on this Mac it opens the board; the warning is beside the
  button.
- [ ] **Issue 14** the Ports test again (close the app's listener in the Ports app): the
  app quits as ⌘Q does, and its debug log ends with `stopped from outside: quitting
  signal="…"` (it tells which signal Ports sends); after a hard kill, the next start's
  warning says when the run was last seen.
- [ ] **Issue 15** (a look, not a fix: the loss was not reproduced with made-up logs) the
  debug log of a day the same session ran in two `claude` at once: is there an "archive:
  recording stopped" line for it? And its replay's turns against what the two tabs showed.
- [ ] **Issue 16** one window on screen, ⌘W (it hides to the tray), then ⌘N: that window is
  shown again with its layout, and no new `w2` comes on `default`; Close All, then ⌘N,
  shows `main` again. (Still open in issues.md: a browser tab saves its layout over the
  app's `main`.)
- [ ] **Issue 17** Sessions: a row's ⋯ menu → Copy resume command, and a replay's bar →
  "⧉ resume": the clipboard holds `cd '<folder>' && claude --resume <id>`, and Claude Code
  resumes the session with it.
- [ ] **Issue 18** zoomed commands: `/` a word, Enter a few times, Esc, `/` the same word,
  Enter: it starts at the first match again (1/N), not where it was left.
- [ ] **Issue 19** a background agent while it runs: the agents pane says "running in the
  background", not "Async agent launched successfully…"; and note what the pane shows when
  the agent ends (the sentence "This agent's report was delivered…" there would be a
  log-format change to report).
- [ ] **Issue 22** (two checks) an installed user pane still loads, and still works
  after the board's panes are moved, swapped and zoomed: none shows "failed · reload".
  And a pane that sets `location` to another site (a test pane whose script does
  `location = "https://example.com/"`) does not get there in the app's window: the
  frame never shows that site (note what it does show). Not run before: this is the
  check that says whether the app's web view applies the rule.
- [ ] **Issue 26** Claude's state: end Claude Code during a command and resume the
  session: the board does not stay on "working" for the cut-off call; the same session in
  two `claude` at once: the board says working while either works, not "your turn".
- [ ] **Issue 34** keys: Tab to a Home card or a strip tab, then Enter or Space: it is
  pressed; with Settings open, `j`, `k`, `z`, Ctrl+w move nothing behind it; a filter box
  that lost the focus (click another pane) closes on Esc; in a game, Alt+arrow to another
  pane: the keys are the board's again.
- [ ] **4.3 and B.15a–c** the Web page pane (steps.md 4.3): a YouTube watch address in the
  pane with `CCVISTA_DEBUG=1`: what the page shows (a player that does not start, "video
  player configuration error", "browser not supported", a blank page); zoom and un-zoom
  with ⤢ / ⤡, ✕ closes the page, a new address can be typed while zoomed; play a video,
  zoom three times and drag a divider: nothing freezes; hiding the pane frees its memory
  (Activity Monitor, note the numbers).

- [ ] **B.17** (safety): with Claude Code in auto mode, have it run
  `rm -rf ~/ccvista-check-does-not-exist` (no prompt): the "CCVista found something"
  notification shows, not only the errors pane's ☠. Tried 2026-12-15: Claude Code asked
  for permission first; the notification came after the approval, which the owner takes
  as right; left: the no-prompt case, if Claude Code ever runs it without asking.
- [ ] **9.1** menu bar and help: every item does something visible (Settings…, Export…,
  Sessions…, Zoom pane, Pane menu…, Catch up (every pane), each layout, theme and density (2026-12-15:
  the owner went through them; issue 11, Copy board as text); About shows
  the version; Close Window hides to the tray); `?` and Help → CCVista Help open the help,
  Help → Keys opens it at the keys table; Help → Open data folder; Help → Open debug log.
- [ ] **9.2** attention: "Remind me after Claude waited" at 1 minute with the window hidden
  gives one "Claude is waiting for you", not again until the next wait (seen working by
  the owner 2026-12-15; the tray menu's two lines too); the tray menu's
  first line while Claude works and its second on a question or an approval; quiet hours
  around now hold a finished turn and bring it back as "While you were away…"; three
  retries of a failing command show "↻ loop" in errors and on the command.
- [ ] **9.3** looking back: S, a word you typed last week, Enter on a hit: the replay opens
  with that turn selected in every pane, "back to live" returns; S with kind "prompts" and
  no words lists your newest prompts; the approvals pane lists a rule you recognise after a
  hand approval (recorded from 2026-11-30 on); the sessions screen's squares show your
  days in local time and a click filters; select a turn, e, "Only turn N".
- [ ] **9.4** seeing the work: the agents pane shows an Agent call of yours; Settings → Open
  in editor → VS Code, then Ctrl+o on a change in diffs opens VS Code at that line; v in
  diffs shows a real diff side by side; Ctrl+y and paste in a chat: it reads well.
- [ ] **9.5** health: on a log line CCVista does not know, the errors pane's "log format"
  entry → shapes shows keys and types to paste into docs/LOG_FORMAT.md; after the next
  Claude Code update, `CCVISTA_REAL_LOGS=1 cargo test -p ccvista-core --test real_logs --
  --nocapture`; `ccvista config export ~/Desktop/c.json`, then
  `CCVISTA_DIR=/tmp/fresh ccvista config import ~/Desktop/c.json` brings your settings and
  layouts.
- [ ] **9.6** the hook from the app: the Done-when ([archive/phases.md](docs/archive/phases.md), 9.6) from `/Applications` (Install hook…,
  Update hook…, Remove hook…; a translocated copy is refused).
- [ ] **9.7** the lighter first page: open the longest archived session; Activity Monitor's
  peak for `ccvista-app` under 250 MB above idle. (Seen 2026-12-05 from the build folder:
  the longest, 16.3 MB, put the app at 84 MB, 97 MB back on the live session.)
- [ ] **9.8** panes that fit: cost smallest and zoomed, system zoomed, no pane spills on the
  iPad screen.
- [x] **9.9** find in a pane (checked by the owner 2026-12-16 in zoomed messages and commands: the count, Enter and Shift+Enter in
  the box, the ↓ ↑ buttons pass, wrapping from the first to the last and back, Enter held
  down steps fast; Esc is issue 7; the place kept per word is issue 18): the Done-when ([archive/phases.md](docs/archive/phases.md), 9.9) on the Mac (zoomed messages and commands).
- [x] **FLW-4** (the lock, since replaced by the pin): the pin checked by the owner
  2026-12-09 (note 37). The old steps, for the record: click a strip row, then `/exit` that
  session: the board stays and the strip says "This session ended · go to … · stay"; Sessions
  → Follow on a running session follows it live; replay another, "back to live" comes back to
  the locked one; quit and reopen while it runs: the app opens on it; `F` lets go.
- [x] **Note 39** Help → Save debug logs…: the zip lands where chosen; unzipped, the logs
  and run marks are there. Checked by the owner 2026-12-15.
- [x] **FLW-5** the two settings, with nothing changed in Settings: start Claude Code in
  another folder: the strip asks "New session in … · Switch · Stay", and Stay keeps the
  board; `/exit` the session on the board while another runs: "This session ended · go to …
  · stay", and stay keeps it readable; `/clear` in the session on the board: followed at once.
  Checked by the owner 2026-12-15: the question and Stay, `/exit` of the session on the
  board while another works, `/clear`; and a second `claude` in the same folder asks too
  and gets a tab of its own.
- [ ] Delete the local branch `backup-before-email-rewrite` once happy with the pushed history
  (it holds the pre-rewrite commits with the personal address; never push it).
- [x] **FLW-1 to FLW-3** (following): checked by the owner 2026-12-07 with the hook from
  `cargo install` and `ccvista init` (it offered `SessionEnd`): the late pointer, the
  `.ended` mark, a restart opens on the running session. Left: paste one real `SessionEnd`
  input into LOG_FORMAT §9 (optional).

## Known issues (detail in [docs/plans/issues.md](docs/plans/issues.md))

- [ ] **4 to 19. Found in the owner's test of e390165** (2026-12-15; 14, the app closing,
  was the Ports app ending it: closed by the owner's test): Home's $0 card (4),
  an ended card disappears (5), the turns highlight after `f` (6), Esc after a filter (7),
  files opens on a file (8), to-dos empty (9), help's filter (10, closed: it works),
  Copy board as text (11, closed: it works),
  Ctrl+O 2 and 3 (12), the browser tab's token (13), a session run twice in the archive
  (15), a second window loses its layout (16), no resume command for an archived session
  (17, 2026-12-16), the find box remembers its place per word (18, 2026-12-16), a background
  agent shows the launch notice (19, 2026-12-16).
  Fixed in code 2026-12-22, left: the owner's check of each (a line per issue under "Owner
  checks"): 6, 7 (when a match was
  stepped to), 18 (Esc forgets the place, the owner's choice), 19 (the launch notice; what
  an ended agent shows is still to watch), 4 (no false $0; why that session had no saved
  cost is still to find out), 16 (⌘N shows a hidden window first; untested in the app), 5 (the ended card stays on
  Home), 17 (Copy resume command in the Sessions menu and on the replay bar), 14's proposal (a
  stop from outside is logged and quits cleanly; the next start says when the run was last
  seen), 12 (a diff that cannot be rebuilt shows the changes as logged), 8 (files opens on
  the list; a click, or the arrows and Enter, open a file), 13 (Settings copies the
  board's address with its token), 9 (Help → Turn on Claude Code's to-do tools…). 15 was
  tried with made-up logs and not reproduced: left, the owner's look in the debug log.

- [ ] **20 to 38. Found by the code review of 2026-12-22** (seven reviewers, one per area;
  each entry in issues.md says whether it was proved by a test, read again, or only
  reported): dangerous commands the rules miss (20, fixed in code 2026-12-22), the messages pane loads images named
  in the log (21, fixed in code 2026-12-22), a user pane can leave its sandbox by navigating (22, the bridge closes at a second load; in
  the desktop app the board's page is served with `frame-src 'self'`, not run in a
  webview; open by choice in a browser tab), two
  subscriptions share one replay (23, fixed in code), `task_output` reads any path (24, fixed in code), `open_path`
  opens any file in CCVista's folder (25, fixed in code), Claude's state wrong (26, fixed in code but the reused pid: the owner's call), notifications
  repeated or lost (27, both fixed in code), secrets an export keeps (28, fixed in code), the debug log keeps command words
  (29, fixed in code), `init` writes a stale copy (30, fixed in code, the app's Install hook… too), the index can lose rows (31; fixed in code: a failed write, the calls past 5,000, the half line), the server waits on
  the hub's lock (32, fixed in code; a client that stops reading and a panic inside a tick are left), a leaf named `constructor` blanks the board (33, fixed in code), board keys (34; all four fixed in code, left: the owner's check),
  things lost or crossed on the board (35; fixed in code: the notes' last second, two leaves' query replies, a pane drawn after a click pausing the board, a layout or setting saved while disconnected; the rest reported), tests
  bound to the clock (36, fixed; the 50 ms of the 20 MB carry-over runs nowhere now: the owner's call; of the tests' own review fifteen of 21 are fixed, six left), Windows only
  (37; an id with a colon and `ccvista ps` fixed in code, the rest needs a Windows machine), smaller ones (38; fixed in code: to-dos by number, the idle
  reminder, a decimal status time, a pane's settings in bytes, a late history answer, an
  output path with a space, a preview of a named pipe, ⏮ greeting twice, a call's time
  across a queued prompt, the tests pane going back to a turn's run, a replay's time
  from a nested timestamp, an import's check of a rule's name, a worker that cannot
  start (by reading, no test); the rest in issues.md).

- [ ] **39. The second sweep of 2026-12-22** (four reviewers): fixed in code: a user
  pane's `select` could send any frame, the session id `.` emptied the archive, the files
  pane could preview Claude Code's and CCVista's own folders, `serve` and `panes dev`
  killed while starting left `server.json`, Export saving an earlier answer, a notes
  pane on another session's leaf, the page pane's address from a layout, a redacted JSON
  export that does not parse, `secret-assignment` cutting a value, a heredoc body with
  `$(…)`. Decided by the owner 2026-12-22 and built: hidden folders under the home
  folder never previewed; Settings → Import… lists and asks. Fixed in code the same
  evening, each line in issues.md: `bash <(curl …)`, the failed flush's retry, a hook
  event that is not a list, the board's smaller ones (left: the owner's checks, under
  "Owner checks"), the redaction's smaller ones, the archive's file modes, a call line
  repeating a secret, four of the log-parsing sweep's seven. Fixed in code later the same
  day, each line in issues.md: nine of the third sweep's fifteen (a pane's frame limited
  in what it asks, a query on a worker, "not copied", the three unanswered messages and
  the SDK's 30 s, an answer for a frame that was remade, `main` back after ⌘W, the file types, the sandbox in a pane's policy,
  "Exit code N", the output path), twelve of the fourth sweep's sixteen (a query's size
  limit, subscriptions given up, `serve --tailscale`, the indexer and a recorded
  session, the retention and a replayed one, the lock file, the carry-over hook, `ps
  --kill`, a refused replay in a pane, links in an import, the hook's ids, an empty
  entry), ten of the seventeen of the review of the day's commits (Export's request id,
  the home folder above the project and `~/.claude.json`, a secret-named field, two
  processes ranked by state, held frames, the notes pane with no database, tool time
  without a result, the held settings, a selection's length), the menu bar's keys behind
  a screen or Home, the files pane's `y`, `Y`, `g` and Ctrl+o, the Ended today card;
  plan 6.3's titles and sound. Decided by the owner 2026-12-22 and built the same
  evening, each line in issues.md: of the app and `ccvista serve` on one data folder,
  the one that records counts approvals and posts to the webhook; `import-ccview` marks
  the sessions older than the retention's days to keep; one approval notice per open
  prompt (6.3 part 1); hidden files directly in the home folder are not previewed
  either; a finding sits right after the event that caused it (the first kept patch).
  Left as they are by the owner's word, not built: exit codes that differ between
  commands and a pane with the database permission reading the settings table (both
  after v1); Enter and Space on a strip button with a screen open (issue 34's test
  holds); the second kept patch, a late task notification's time (dropped until it has
  a design). Open, the owner's call: on Home the board's own keys that are not screens
  are silent. Also open: what those five fixes leave (issues.md says it under each:
  the budget alert posted twice in two cases, Recording turned off in one process, two
  things not verified about the approval notice), what the reports still only report,
  a background agent stopped with `TaskStop`; the hand-over note at the top of issue 39
  lists what is owed.
  **2026-12-23:** six harsh reviews, an architecture review and a visual audit of
  0.2.0-rc.1; about 130 commits on `dev` fix most of what they found (the tests pane
  and claims, the archive and import, redaction, git and the server's security, the
  board's keys and focus, cost and timing, the risk rules, a pane's limits, the tick,
  the release workflow, the command line, version checks, ids for layout leaves).
  issues.md 39, its last part, says per review what is fixed, with the test, and what
  is open. Not pushed; the full check on the merged `dev` is the first line of "Next
  for Claude"; left for what shows in the app: the walk under "Owner checks".

- [ ] **3. "Context nearly full" at 88 % on a 1M session at 20 %** (2026-12-15). The cost
  slice guessed a 200k window below 200k instead of reading the `model` attachment's
  `[1m]`: fixed in code 2026-12-22, left: the owner's check. Open: the 92 % auto-compact
  point does not match Claude Code's 33k buffer (the owner's `/context` on a 200k session
  first), and the `PreCompact` hook.

- [ ] **2. A replay from Home opens already finished, its controls greyed** (2026-12-12).
  Home, a ▶ tab clicked again, a search hit and the pane menu replay at full speed, so the
  replay is done on arrival; Sessions uses its speed menu. Fixed in code 2026-12-22 (the
  owner's choice: full speed, then paused at turn 1; a search hit and a pane's own replay
  stay as they were); left: the owner's check.

- [x] **1. The app froze while quitting, and the Mac with it** (2026-11-29). Fixed in code
  2026-11-30 (the server stops within 2 s). Closed 2026-12-08: the owner quit with Cmd+Q on
  a live session and it closed quickly, and reopened on that session. The whole-Mac freeze
  was never explained; reopen this if it comes back. Detail: [archive/issues.md](docs/archive/issues.md).

## Backlog: the owner's notes of 2026-12-05

Every open note is in a phase of "Next for Claude" above (owner, 2026-12-10: all of it is
v1). Each note's detail (where, what was seen, what is wanted) is in
[docs/plans/owner-notes.md](docs/plans/owner-notes.md).
1. Done 2026-12-11: measured; the help screen loads on demand; the warning stays (owner).
2. Done 2026-12-05: `make build` builds the board once, and its two cargo runs no longer
   rebuild each other's C dependencies (Decisions log, 4.4).
3. Tests that depend on time or memory: count the work; the live heap, not RSS.
4. Done 2026-12-08: background agents launched without `run_in_background` show running.
5. Done 2026-12-08: `server_tool_use` and `*_tool_result` blocks are known to the adapter.
6. Done 2026-12-08: closed by the owner's check (the danger comes before the approval).
7. The risk rules: an Advanced settings section to turn them off, change levels, add more.
   Built 2026-12-11 (5.1a to 5.1f); left: the owner's check (phase 5 above).
   Since note 8 (2026-12-08), a lower-case `password: hunter22` or `password=hunter22`
   (a YAML or config file printed by a command) is found by no rule; a switch for a
   case-insensitive `secret-assignment` would bring it back for those who want it.
8. Done 2026-12-08: `secret-assignment` no longer reports code declarations.
9. Done 2026-12-08: Install hook… from outside /Applications asks first.
10. More than one window (two monitors, two projects). Built 2026-12-10 (4.1 to 4.7);
    left: the owner's check (phase 4 above; issue 16).
11. Ctrl+O in diffs: show the changes in VS Code (this turn's, or the session's). Built
    2026-12-11 (5.2a to 5.2d); left: the owner's check (phase 5 above; issue 12).
12. Done 2026-12-07 (FLW-4, FLW-5): the new-session question, the window's lock; its
    "New window" answer came with note 10 (built 2026-12-10).
13. Done 2026-12-07 (FLW-3, FLW-4): Sessions follows a running session; back to live goes
    to the lock.
14. Done 2026-12-07 (FLW-1, FLW-2): `SessionEnd` marks the session ended.
15. Replay controls: go to the end, go to a turn, step, change the speed. Built
    2026-12-11 (5.3a to 5.3d); left: the owner's check (phase 5 above).
16. Sessions: delete one, keep one (retention skips it), a project's default; database
    size. Built 2026-12-11 (5.4a to 5.4d); left: the owner's check (phase 5 above).
17. Windows like Word or Excel: a session per window, and split views of two sessions.
    Built 2026-12-11 (4.11 to 4.20); left: the owner's check (phase 4 above).

From the test of the `dev` build, 2026-12-07 (same file, notes 18 and 19):
18. A new session in another project became a strip row, not a question. Rows are fine
    for one screen; the owner also wants windows, for two monitors, on the same project or
    on two (with notes 10, 17). FLW-5's question shows "New window" in the app since
    note 10 was built (2026-12-10); the owner's check of it is note 10's.
19. Done 2026-12-07 (FLW-5d): an end asks by default, and Stay keeps it readable.

From the test of the app after #23, 2026-12-08 (same file, notes 20 to 25; noted, not
worked on yet):
20. The debug log: done 2026-12-09 (one file per run, kept 7 days / 50 MB in Settings;
    `ccvista debug on|off|send`; crashes; the header; following lines; a heartbeat once a
    minute). Left: the notice decision lines.
22. Fixed 2026-12-08/09 (the first list kept; a locked window asks; rows oldest first);
    checked by the owner 2026-12-15 (`claude` in another folder and a prompt: the tab
    comes and it asks; Stay keeps the board).
23. Done 2026-12-08: a session followed before its log exists is read once the log comes.
24. Done 2026-12-09: an ended session's tab stays until closed with ×. Open: a +.
26. Someday: better notifications: their text, colours, different sounds; and the plain
    "Claude needs your approval" that follows the dangerous-command one (a duplicate).
27. Someday: a tour on first launch (the board darkened but one part, step by step);
    skippable, again from Help → Tour. Before note 28.
28. Someday: Spanish, and everything ready for other languages (the board, the help, the
    menus, the notifications); once the screens settle, around v1.
29. Done 2026-12-08: a resumed copy of a session that ends no longer hides the original
    (the `.ended` mark names the process that ended). Checked by the owner 2026-12-15: the
    same session open twice, closing one keeps the other live (issue 15 found).
30. Done 2026-12-10, checked by the owner's debug log 2026-12-15: the board subscribes by
    id from the start, so "another follower records this session" is gone.
31. Done 2026-12-10: the webhook stays as built (Send a test, the ntfy steps); the help
    puts the board over Tailscale first (owner's choice A).
32. Updates: the owner chose for v1 (2026-12-09) a Help item that opens the releases page
    in the browser (built 2026-12-09); someday, perhaps an opt-in, signed update check.
35. A "Home" tab (owner, 2026-12-09): cards of every session, tabs opened from it, + goes
    there; × hides a running tab; replays as tabs; "Copy resume command" on ended ones.
    Built 2026-12-10 (3.2 to 3.6; the menu-bar dot dropped by the owner); the owner's test
    2026-12-15 passed but for a replay tab, still to check (phase 3 above; issues 4, 5).
36. `serve` and Tailscale from the desktop app: the command is inside the app (the
    help's line on it written 2026-12-09, help 70). Done 2026-12-11, as the owner decided
    2026-12-10: a Help item "Open the board in your browser" only, checked by the owner
    2026-12-15 (issue 13 found); tailnet sharing stays the command.
37. **The build of PR #26** (owner's test, 2026-12-09): restart, debug log by run,
    heartbeat, pin and countdown, stay, resume, no empty board, Check for updates, Catch
    up, help all pass. Done 2026-12-10: no `._` files in `debug send`'s zip, and Help →
    Save debug logs… (note 39). The webhook: kept as built, the owner decided 2026-12-10
    (note 31). Closed:
    the debug-off notification was delivered; times stay UTC; the countdown ignores mouse
    moves; the paused tile is by design. Left for the owner: a new session right after
    start, running `serve`.
39. Done 2026-12-10: Help → "Save debug logs…", `debug send` from the menu with a save
    dialog. Checked by the owner 2026-12-15.
41. Claude Code features worth knowing (a survey of its documentation, 2026-12-15): hook
    events, the status line's input, commands; nothing decided, for the owner to pick.
40. macOS asks for access to the user's files at each new install (owner, 2026-12-09): a
    usage text in Info.plist, a help line; Linux and Windows do not ask. Done (2.4): the
    usage strings are in Info.plist, the help has its line.
38. Catching up selects the last turn (the turns pane highlights it); scrolling a pane
    such as messages moves the turns pane's highlight with it (owner, 2026-12-09). Built
    2026-12-10 (3.11 to 3.14): the linked board, one place in time and one paused state
    for all panes; the strip says "⏸ paused · f to catch up", no count. The owner's test
    2026-12-15 passed; issues 6 and 7 found (phase 3 above).

## Left open by the reviews' fix plans (docs/archive/, 2026-12-02 and 2026-12-05), by id

- ADP-14 (2026-12-05, 7): `MAP_HOLDERS` hides the keys of the data-keyed maps known today;
  a drift survey that finds another adds it there.
- STO-13 (6): the day view uses one UTC offset for the year (Decisions log).
- Phase 5, unverified: `<bash-stderr>` alone and `<local-command-stderr>` were not in the
  owner's logs (LOG_FORMAT §4 says so); sidechain prompts are tested with made-up lines only.
  (`<bash-input>` and `<bash-stdout>` were seen in them on 2026-12-05: owner's note 5.)
