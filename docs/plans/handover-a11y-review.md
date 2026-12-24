> An accessibility read-through of the board (2026-12-23). Nothing was seen or heard: no app, no browser, no screen reader; each claim is tagged ran / computed / read / recalled. A record with two walk-throughs, never a status.

# CCVista: accessibility review of the board (WCAG 2.2 AA)

2026-12-23. Base `61590c1` (`dev`). Five commits on top, HEAD **detached** at `a998b0b`
in the worktree `.claude/worktrees/agent-ad37e7c8674d92590`; the branch `a11y-fixes` points at
the same commit so it is not lost, and the patches are copied to
`/private/tmp/claude-501/s/591078920325/scratchpad/a11y-work/patches/`. Nothing pushed.

**Nothing here was seen or heard.** No app, no browser, no screen reader. Every claim is
tagged: **[ran]** a Testing Library query or a script I ran in jsdom (which has no layout,
no focus ring, no speech); **[computed]** arithmetic from `theme.css` / `shell.css` with
`contrast()` from `lib/theme.ts`; **[read]** from the code only; **[recalled]** what I
remember of how a browser or a screen reader behaves (WebKit and a status region inserted
with its text, scrollers that are not Tab stops, where Tab restarts after the focused
node is removed, forced colours dropping backgrounds and shadows, `inert`): not checked
against anything here, so each needs the walk-through at the end. What VoiceOver says is
always [recalled].

The [ran] evidence was gathered with scratch test files (deleted, never committed) on the
tree **with** my fixes applied, not on the base; none of the fixes touches what they
measured, except where a line says "before / now". Raw output:
`/private/tmp/claude-501/s/591078920325/scratchpad/a11y-work/evidence.txt`,
`evidence2.txt` and `contrast.txt`.

Severity: **blocker** = a group cannot do a core task at all; **serious** = a function is
out of reach or much harder; **minor** = wrong, with a way round.
Line numbers are at `a998b0b`, under `app/src/`.

No docs were edited (the task said so; CLAUDE.md's docs checklist was not run: no TODO
tick, no CHANGELOG line, no `docs/help` change, and no `docs/FEATURES.md` entry for the
new test file `app/src/a11y.test.tsx`: whoever merges owes that one. The fixes change
nothing a sighted user sees or presses).

---

## 1. Blockers

### B1. A screen reader user cannot read or drive a pane (4.1.2, 2.4.3, 1.3.1) — screen reader
- `shell/Shell.tsx:657` (one `keydown` on `window`), `layout/Board.tsx:199-205` (a leaf is a
  plain `div`), `panes/commands/Full.tsx:101` and 15 more panes (an entry is a `div` with
  `onClick`, no role, no `tabIndex`).
- The board's "focus" (which pane) and "selection" (which entry) live in the store. The
  browser's focus never follows them. **[ran]** after `Alt+ArrowRight` the board's focus
  moved to the next pane and `document.activeElement` was still `BODY`; in the commands
  pane 10 entries, 0 with a role, 0 with a `tabindex`.
- So `↓`, `Enter`, `g`, `[`, `]` change what is highlighted and say nothing. With VoiceOver
  the user can still read a pane top to bottom with VO+arrows as static text, but cannot
  tell which entry is selected, that `Enter` opened it, or which pane the keys go to.
  [recalled]
- The same holds after a pane closes: **[ran]** `Ctrl+w` typed in the page pane's address
  field closed the pane, the board's focus went to the next pane, `activeElement` = `BODY`.
  The keys go on working from `BODY` (the listener is on `window`), so a sighted keyboard
  user loses nothing; a screen reader is put back at the top of the page.
- Fixed here, as far as attributes go: each pane is a named region and the focused one has
  `aria-current` (commits 4 and 5), so "which pane" can at least be found. The selection
  is not exposed.
- Smallest real fix (not done: new behaviour): one visually hidden `aria-live="polite"`
  element in `Shell`, written when the focused pane or the selection changes ("Commands,
  turn 4, npm test, failed"). No roving tabindex, no change to Tab order. The proper fix
  (each list a `listbox`/`feed` with `aria-activedescendant` on a focusable pane) is a
  redesign of the frame and is the owner's call.

### B2. Screens open and close without the focus (2.4.3, 4.1.2, 2.4.11) — screen reader; keyboard-only for the dead Tab stops
- `shell/Screens.tsx:1640` `role="dialog"` with a label, no `aria-modal`, no focus moved in,
  nothing behind it made inert, no focus put back on close.
- **[ran]** `,` (Settings): `activeElement` = `BODY`, not inside the dialog. Export: `BODY`.
  Sessions and Search: their search field (`autoFocus`), good. Help has `autoFocus` on its
  filter [read; the lazy file did not load in my run]. After `Escape`, all five: `BODY`.
- **[ran]** while a screen is open there are 5 Tab stops outside it in the default layout
  (the strip's 📌, Home, +, and buttons in panes) and they come *first* in the page: the
  strip and every pane are before `.screen` in the document. `Shell.tsx:600` swallows
  Enter/Space on them, so they are stops that do nothing; the panes' ones are also
  hidden under the screen (2.4.11 Focus Not Obscured, new in 2.2 AA).
- A screen reader user who presses `,` hears nothing; the dialog is announced only if they
  go looking for it. [recalled]
- Smallest fix: (a) `tabIndex={-1}` on `.screen` and `ref.focus()` in an effect when
  `screen` changes and nothing inside took the focus (4 lines, `Screens.tsx`, the board-fix
  agent's file); (b) `inert` on `.strip`, `.replay-bar`, `.board` while `screen != null`
  (React 19 passes `inert` through, WebKit has it from 15.5 [recalled]: verify first), then `aria-modal="true"`
  is honest; (c) remember `document.activeElement` on open and focus it on close.
  The same three for the pane menu (`PaneMenu.tsx:480`; **[ran]** 1 stop inside, 5 outside,
  `BODY` after close) and the pin's pop-up (`Strip.tsx:848`, [read]: focus stays on the
  countdown button, the pop-up is the next thing in the page only by luck of order).

### B3. The delete confirmation never gets the focus (2.4.3, 3.3.4) — keyboard-only, screen reader
- `shell/Screens.tsx:1318` `role="alertdialog"`. It is drawn *above* the table, after the
  row's menu (`lib/OpenMenu.tsx`) has closed and dropped the focus.
- **[ran]** ⋯ → `Delete…`: confirmation shown, `activeElement` = `BODY`,
  `ask.contains(activeElement)` false; after Cancel: `BODY`; after Delete (the button goes
  with the question): `BODY`, and still `BODY` once the table is redrawn without the rows.
- A keyboard user has to Shift+Tab back from wherever the browser restarts (WebKit keeps
  the place of the removed node [recalled]) past the table to reach Delete / Cancel.
  **[ran]** `Escape` with the question open closes the whole Sessions screen, not the
  question. A screen reader may announce the
  alertdialog's text on insertion, and then has no focus in it. This is the board's one
  destructive action.
- Smallest fix: `autoFocus` on the **Cancel** button (`Screens.tsx:1332`, one attribute;
  Cancel so that Enter is safe). Not done: it moves the focus, which the task told me to
  report; and the menu must also give the focus back to ⋯ when it closes without a choice
  (`OpenMenu.tsx:47`, remember the opener).

### B4 (to verify by hand). The keyboard may not come back from a framed page (2.1.2) — keyboard-only
- `userPanes/index.tsx:678` (a user pane's iframe), `panes/page/index.tsx:387` (the web
  page pane in a browser tab), and in the desktop app the page pane's native child webview.
- `docs/USER_PANES.md:413-417` says it: after a click inside the frame "`Ctrl+p`, `/`,
  `Escape` and the rest do nothing on the board **until the user clicks** the pane's title
  row or another pane". There is no key relay in the bridge or the SDK. [read]
- In a browser an iframe is in the Tab order, so Tab walks into it (and every board key
  then goes dead with no sign of why) and Tab / Shift+Tab walk out again: not a trap, but
  an unexplained loss of the keyboard. In the desktop app the page pane is a native
  webview over the board: whether Tab can enter it or leave it I could not determine.
  If it cannot leave, that is a 2.1.2 failure (level A). Walk-through K9.
- Smallest fix for user panes: the SDK's `ready()` adds a `keydown` listener in the frame
  that posts `{type: "key", name}` for `Escape` and Ctrl/Alt chords, and the board runs it
  through `boardKey` (rate-limited like the rest). For the native webview: an
  accelerator in the app's menu ("Focus the board") that calls `window.set_focus()` on
  the main webview.

---

## 2. Findings by area

### 2.1 Keyboard-only

| # | where | WCAG | who | sev | evidence | smallest fix |
|---|---|---|---|---|---|---|
| K-1 | `shell/DayView.tsx:113-130` the day squares filter Sessions by day | 2.1.1 | keyboard | **serious** | [ran] a square has no `tabindex`; `.focus()` leaves focus on the search field; Enter/Space on it ask for nothing; a click asks `sessions` again. No other way to filter by day. | each square a `<button>` (371 Tab stops is too many: make the grid one stop with arrow keys, or add a `<input type="date">` beside "colour by" that calls `onPick`: 6 lines, no new pattern) |
| K-2 | `panes/history/index.tsx:96,127` | 2.1.1 | keyboard | **serious** | [read] `Enter` shows `rows[0]` only; rows 2..n open by click only; no `next_entry` handler | `usePaneKey("next_entry"/"prev_entry")` over a cursor, as `approvals` should too |
| K-3 | `panes/approvals/index.tsx:113` | 2.1.1 | keyboard | minor | [read] `setAt(i)` by click only; `y` copies the first rule, `Y` copies all | same cursor |
| K-4 | `layout/Board.tsx:457` leaves are in id order in the page | 2.4.3 | keyboard, screen reader | **serious** | [ran] commands, then turns added to its right, then git added to its left. On screen, by the x of each leaf's rectangle (`rects(tree)`): `git (0.00) > commands (0.25) > turns (0.50)`. In the page, which is the Tab order and a screen reader's reading order: `turns (l1) > git (l2) > commands (fs)` | the order is deliberate (a leaf taken out and put back reloads its frame). Either accept and say so in help, or keep the DOM and set nothing: there is no CSS that reorders Tab. A real fix is `tabIndex` managed per pane (roving), which is B1's fix |
| K-5 | `panes/tasks`, `agents`, `tests`, `web`, `todos`, `timeline`, `recap` | 2.1.1 | keyboard | minor | [read] no `next_entry`/`prev_entry`; `Enter` acts on the entry the selection landed on, else the clicked one, else the newest. Every entry is reachable through `[` `]` and `g` from another pane, not directly | a cursor per pane, as commands has |
| K-6 | `panes/files/index.tsx:144` a version row; `:453` double-click copies the path; `panes/notes/index.tsx:237` a bookmark row | 2.1.1 | keyboard | minor | [read] click only; equivalents exist (`[` `]`, `y`, `B`) but not for "this version" | — |
| K-7 | `lib/VirtualList.tsx:172`, `.help-text`, `.screen-body` scroll containers | 2.1.1 | keyboard | minor, verify | [read] no `tabIndex`; [recalled] WebKit does not make a scroller focusable, so PageDown scrolls nothing unless a pane key does. Help text: only by Tab to a contents link + Enter | `tabIndex={0}` on `.help-text` (adds a Tab stop: reported, not done) |
| K-8 | `shell/Help.tsx:193` a contents link scrolls, focus stays in the list | 2.4.3 | keyboard, SR | minor | [read] | focus the section's heading (`tabIndex={-1}`) after the scroll |
| K-9 | `shell/Screens.tsx:1366` Shift+click picks a range | 2.1.1 | keyboard | minor | [read] reads `shiftKey` of the change's native event; with Space it depends on the engine | each row's checkbox works alone |
| K-10 | Escape | 3.2.x | all | minor | Each takes its own Escape first: the row menu ([ran]: Escape on the menu closed it, Sessions stayed open, focus → `BODY`, not back on ⋯), key capture ([ran]), the filter box ([ran]: the box goes, focus → `BODY`; the pane's keys work from there), the pane menu (one step back) and the pin pop-up ([read]). Two surprises: [ran] with the delete question open Escape closes the Sessions screen; [read] in a Settings text field Escape closes the screen and drops the edit unsaved, silently | the row menu gives the focus back to its opener |
| K-11 | key capture `shell/Screens.tsx:132-156` | 2.1.2 | keyboard | **ok** | [ran] one key ends it whatever it is: `Tab` → "Tab is kept for the board itself", capture over, keys unchanged; `Escape` → capture over, screen still open. Not a trap. It does swallow that one Tab | — |
| K-12 | games `panes/games/common.tsx:117` | 2.1.2 | keyboard | **ok** | [read] Escape, Tab and every Ctrl/Alt/Cmd chord stay the board's | — |

Mouse actions with a key, checked [read]: title double-click = `z`; title right-click =
`Ctrl+p`; divider drag = `Ctrl+Alt+arrows`; split / close / move / change = pane menu;
tabs, ×, 📌, Home = buttons in Tab order; find ↑ ↓ = `Enter` / `Shift+Enter` in the box;
replay bar = buttons and space `.` `>`; notices need no dismissal (3 s); "New session ·
Switch · Stay" = buttons, early in Tab order, no key of their own.

### 2.2 Names and roles

| # | where | WCAG | who | sev | evidence | smallest fix |
|---|---|---|---|---|---|---|
| N-1 | Settings `shell/Screens.tsx:624,634,667,575` | 2.5.3, 3.3.2 | screen reader, voice control | **serious** | [ran] visible "Notify: needs approval" → name `notify.approval`; "Catch up after (s)" → `follow_again_seconds`; of 31 rows the name contains the visible label in 2. A screen reader says the config key | `aria-labelledby` to an id on the row's `<th>` (tests query the keys with `getByLabelText`: ~40 queries to move, so not "tiny"; or keep `aria-label` and add `aria-describedby` → th, which leaves the tests alone and gets the words read after the key) |
| N-2 | Keys editor `shell/Screens.tsx:189` | 2.4.6, 4.1.2 | screen reader | **serious** | [ran] 37 buttons named `"z"`, `"["`, `"]"`, `"f"`…; the table has 0 `<th>`. By Tab one hears "z, button" with no action | `aria-label={`${d.what}: ${shown(...)}`}` on the button (one attribute; a test reads `textContent`, not the name, but check `getByRole("button", {name})` uses first) |
| N-3 | Pane menu `shell/PaneMenu.tsx:123,143,157,480` | 4.1.2 | screen reader | **serious** | [ran] input: no `role`, no `aria-controls`, no `aria-activedescendant`, no `aria-expanded`; listbox: no name, 0 of 10 options have an id; "nothing matches" is an `<li>` with no role inside a listbox. Arrows move a class: nothing is said | attributes only (the arrow handling exists): input `role="combobox" aria-expanded aria-controls="menu-list" aria-activedescendant={`menu-opt-${at}`}`, `id` on each option, `aria-label` on the list, `role="presentation"` on the empty line. It changes the input's role, so tests that find it by label still pass; reported for the owner |
| N-4 | Row menu `lib/OpenMenu.tsx:54,84` | 4.1.2 | screen reader | **serious** | [ran] `role="menu"` focused itself, `aria-activedescendant` null, items have `role,class` only; after ArrowDown the focus is still the container. A menu that says "menu" and then nothing: worse than none | `id` per item + `aria-activedescendant` on the container (attributes only) |
| N-5 | Day view `shell/DayView.tsx:106,115` | 1.3.1, 4.1.2, 1.1.1 | screen reader | **serious** | [ran] `grid` with 0 `row` and 371 `gridcell`; a cell has no name (its data is in `title` only) and no text | see K-1; until then drop `role="grid"`/`gridcell` (a wrong pattern) and give the block `role="img"` with a one-line summary |
| N-6 | Sessions `shell/Screens.tsx:1363,1394` | 2.4.6 | screen reader | minor | [ran] checkbox `pick <session id>` (a UUID is read out); every row's menu button is `more` | `pick ${project} ${date}`; `more for …` |
| N-7 | Home cards `shell/Home.tsx:90-116` | 2.4.6 | screen reader | minor | [read] `Open`, `Replay`, `Copy resume command` once per card, no project in the name; the card is a `div` | `aria-label={`Open ${project}`}` or make the card `role="group" aria-label` |
| N-8 | headings | 1.3.1, 2.4.6 | screen reader | minor | [ran] no `h1` anywhere; a screen's title is `<strong>` (`Screens.tsx:1642`); Settings has three `h3` and nothing above; Home has three `h2`; Sessions, Export, Search have none | title `<h1>` (or `aria-labelledby` from the dialog), Settings' `h3` → `h2` |
| N-9 | `shell/Screens.tsx:808` `<td aria-label="spend">` | 4.1.2 | screen reader | minor | [ran] the label is on a `<td>` and is a test hook (2 tests); [recalled] where a reader honours a label on a cell it *replaces* "today ≈ $…" | `data-testid` instead |
| N-10 | Export `shell/Screens.tsx:1514` | 2.5.3 | voice control | minor | [read] visible "Redact secrets" / "Full outputs", names `redact` / `full` | as N-1 |
| N-11 | status glyphs | 1.1.1 | screen reader | minor | [read] always beside a word in the strip, tests, agents (`✓ done`, `✗ failed`). Alone: to-dos `☑ ◐ ☐` (`panes/todos/index.tsx:37`), `↻` looped and `🔒` kept (`title` only), `⬆` costly turn, and the tests pane's trend (`panes/tests/index.tsx:59-63`: `aria-label="recent runs"` on a span with no role, which is not read, around █ █ █ told apart by colour: [ran] no element with role img and that name) | `role="img" aria-label` on those; for the trend the patch is written and tested but **not applied** (C-2) |
| N-12 | `shell/Strip.tsx:738` 📌 | 4.1.2 | screen reader | minor | [read] the label flips ("pin this tab" / "pinned tab") *and* `aria-pressed` flips: heard as "pinned tab, pressed" then "pin this tab, not pressed" | one fixed label "pin this tab" |
| N-13 | `shell/Strip.tsx:811` | 2.5.3 | voice control | minor | [read] visible "📌 back to demo in 45 s", name "back to the pinned tab" (kept short on purpose so the count is not read each second) | name "back to demo" |
| N-14 | plot `panes/plot/index.tsx:234` | 1.1.1, 2.1.1 | screen reader, keyboard | **serious** for that pane | [read] a uPlot canvas, no text alternative; a turn's value shows on hover only. The tile has the latest value as text | `role="img" aria-label` with series, last value, min, max on `.plot-chart`; a values table is the real fix |
| N-15 | search hits `shell/Search.tsx:189` | 4.1.2 | screen reader | minor | [recalled, not checked against the ARIA spec] `aria-selected` on a row means something only inside a `grid` or `treegrid`; in a plain table it is ignored. Rows are Tab stops (fine) | `aria-current`, after checking |
| N-16 | `lang`, title | 3.1.1, 2.4.2 | — | **ok** / minor | [read] `<html lang="en">`; `<title>ccvista</title>` never changes (session and state would help a tab switcher) | — |

Good as found [read]: every icon-only button already had an `aria-label` (replay ⏮ ⏸ ⏭ ⏩,
page bar ← ⟳ ✕ ⤢ ↗, find ↑ ↓, strip × ⧉ 📌 +, text size − +); iframes have a `title`; the
game is `role="application"` with a label.

### 2.3 Live changes

| # | where | WCAG | who | sev | evidence | smallest fix |
|---|---|---|---|---|---|---|
| L-1 | notices `shell/Strip.tsx:1000` | 4.1.3 | screen reader | **serious** → partly fixed | [ran] before: no element with role status held the notice. Now it does. But the span is mounted *with* its text; a live region is reliable only if it exists before the text changes (VoiceOver/WebKit often skips an inserted `role=status`) [recalled] | an always-mounted, visually hidden `<span role="status">` next to it that mirrors the text (needs a `.visually-hidden` rule: there is none in the CSS). Walk-through V1 tells you whether it is needed |
| L-2 | state `shell/Strip.tsx:957` | 4.1.3 | screen reader | **serious** → fixed | [read] `docs/help/50-notifications.md`: no system notification while the window is in front, so "NEEDS APPROVAL" reached a screen reader by no route. Now `role="status"` on the always-mounted state word; [ran] nothing that ticks is inside a live region | politeness: for `needs_approval` only, `aria-live="assertive"` is defensible; left polite |
| L-3 | connection `shell/Strip.tsx:967` | 4.1.3 | screen reader | **serious** | [read] "disconnected · last update 12 s ago" ticks every second, so it must not be live as it is, and so it is silent | the hidden mirror of L-1 says "disconnected" / "connected again" once per change |
| L-4 | alerts in panes (a dangerous command, a secret) | 4.1.3 | screen reader | **serious** | [read] `edge-alert` is a red edge and a pulse; the errors pane's counter changes; nothing live | same mirror, fed from `useEdge`'s `alert` going true: "Errors: needs attention" |
| L-5 | find count `layout/Board.tsx:288` | 4.1.3 | screen reader | minor | [ran] `.find-count` "41 matches": no role, not live; `aria-label="matches"` on a span is a test hook | `role="status"` (it changes per keystroke: polite is right). Not done only because the label would then *name* the status and some readers say the name instead of the count: needs an ear |
| L-6 | "⏸ paused · filter active, Esc" `Board.tsx:319`; "⏸ paused · catching up in N s" `Strip.tsx:986` | 4.1.3 | screen reader | minor | [read] silent; the second ticks | say "paused" once through the mirror |
| L-7 | notes "saving… / not saved: refused", webhook test (has `role="status"` ✓), "copied" beside the address (✓), export "exporting…" | 4.1.3 | screen reader | minor | [read] the notes line and "exporting…" are silent | `role="status"` on the notes status line (the board-fix agent's folder) |
| L-8 | flooding | — | screen reader | **ok** | [ran]+[read] no live region wraps streaming content, a list, a timer or a countdown | — |
| L-9 | notice lasts 3 s `lib/notice.ts:7` | 2.2.1 (spirit), 4.1.3 | low vision, cognitive | minor | [read] one line, 3 s, at 15 px in the strip, replaced by the next; no history | keep the last notice reachable (a `title` on the strip, or a "last notice" line in Help) |

### 2.4 Colour, contrast, motion

Computed with `contrast()` over `TOKENS` (dark / light). The audit's text pairs are not repeated.

| # | what | ratio | WCAG | sev | note |
|---|---|---|---|---|---|
| C-1 | current hit in Search, moved by ↑ ↓ from the field (`shell.css:1348`: `--panel-2` on `--panel`, nothing else) | 1.08 / 1.13 | 1.4.11, 2.4.7 | **serious** (low vision) | the row is not focused while the arrows move it, so there is no ring either. Fix: the entries' rule (`--selected` + the 3 px accent bar, `shell.css:305`) |
| C-2 | trend █: red against green | 1.61 / **1.01** | 1.4.1 | **serious** in light (colour-blind) | each on the title: 5.35, 8.64 / 4.56, 4.61, fine as text. In the light theme pass and fail are the same lightness and the same glyph, and a screen reader gets "full block" three times or nothing. Not fixed: the file is the rendering agent's and the change needs a 3-line helper. The patch and its test (failing before, passing after, [ran] at the first build of the commits) are in `/private/tmp/claude-501/s/591078920325/scratchpad/a11y-work/trend-not-applied.patch.txt`: `role="img"` and `aria-label="recent runs: passed, failed, not known"`. For the eye: `▁` for a failure, or ✓ ✗ |
| C-3 | timeline segments, closest pair | accent/muted 1.07 dark; input/yours **1.01** light | 1.4.1 | **serious** (colour-blind) | each on the panel ≥ 5.16. Bash vs other (dark) and read vs web (light) cannot be told apart without hue; the legend is 8 px keys in the same colours, and the bar's `title` gives working and waiting time only, not the kinds (`panes/timeline/index.tsx:43-55`, [read]). Fix: a `title` per segment (`bash 12 s`), and a 1 px gap between segments |
| C-4 | side-by-side diff: removed vs added background | 1.15 / 1.07; on the panel 1.14–1.30 | 1.4.1 | **serious** (low vision, colour-blind) | the audit found it; unified has `+`/`−`. Fix: a `−` / `+` gutter in `.sd.del` / `.sd.add` |
| C-5 | progress bar: fill on track | 8.64 / 4.61; the "bad" track on the panel 1.14 / 1.21; fill on bad track 8.20 / 4.32 | 1.4.11 | minor | the fill passes; a bar that is "bad" differs from a normal one only by a 1.14 track. The count beside it is text |
| C-6 | plot: line on the panel | 8.37 / 5.16 | 1.4.11 | **ok** | grid 1.33 / 1.41 (decoration); axis text 7.83 / 7.54 |
| C-7 | focus ring, focused pane's outline, selection bar, field edges | ≥ 3 | 1.4.11, 2.4.7 | **ok** | the audit's numbers hold (accent 4.08–9.06; `--border-control` 3.02–3.53) |
| C-8 | a divider (`shell.css:232`) | nothing drawn; the gap is `--bg` on `--panel` 1.08 / 1.07 | 1.4.11 | minor | the handle is invisible; `Ctrl+Alt+arrows` do the same |
| C-9 | left edge of an entry (running / failed / quiet), `.todo .prio`, git status letters | colour only | 1.4.1 | minor | the audit listed them; each has a word in the row except the edge of `.recap-card` |

**Forced colours (Windows high contrast) and `prefers-contrast`: no rule anywhere** [ran:
`grep forced-colors|prefers-contrast` = 0]. In forced-colours mode the browser drops
backgrounds and `box-shadow` [recalled]. What then vanishes, because a background is the only
sign: the selected entry in every pane (`shell.css:305-320`: background + inset shadow),
the current search hit, the current tab (`.strip-row.current`: background + a border that
turns the same colour as every other), day squares, progress bars, timeline segments,
diff add/del, find matches inside `mark` (those survive: `mark` maps to `Mark`), the flash.
What survives: outlines (focus ring, focused pane, menu item, picked day), borders, text,
the glyph + word states. **Serious for a Windows high-contrast user: the selection is
invisible.** Proposed (in `theme.css`, the board-fix agent's file, so not done):

```css
@media (forced-colors: active) {
  .selected, .strip-row.current, .search-hits tr.selected { outline: 2px solid Highlight; outline-offset: -2px; }
  .bar, .day, .tl-seg, .sd.add, .sd.del { forced-color-adjust: none; }
}
```

**Motion** [read]: one animation (`edge-pulse`, 3 × 0.5 s = 2 Hz, under the three-flashes
limit) and `theme.css:124` turns every animation and transition off under
`prefers-reduced-motion`. No `transition`, no smooth scroll (four `scrollIntoView`, none
with `behavior`). Not covered by the media query, because they are script: lists that
follow the newest entry scroll by themselves (pausable: scroll up, click, any selection:
2.2.2 holds), the elapsed-time counters tick each second, the games' canvases (only while
played). Nothing to add.

**Zoom and reflow** (1.4.4, 1.4.10) [read]: Settings → Text size and `Cmd +` go to 200 %
through `zoom` on `<html>`, so everything scales, fixed px included: 1.4.4 holds. At 200 %
in a small window the strip (`shell.css:6`: `nowrap; overflow: hidden`, 28 px type) cuts
whatever does not fit, mid-letter, with no way to scroll to it: the project and turn at
the right, the "Switch · Stay" buttons. That is loss of content (1.4.10), **serious** for
low vision. Fix: `flex-wrap: wrap` on `.strip` (the strip's owner).

**Target size** (2.5.8, 24 × 24) [computed], beyond the audit's table: tab × and ⧉
(`shell.css:75`: 14 px type, `padding: 0 4px` → about 16 × 20) sit against their tab, so
the spacing exception does not apply: **fails**. `+` about 22 × 24: fails by 2 px. A tab:
14 × 1.45 + 2 + 2 = 24.3 high: passes. "Switch / Stay", "paused", the countdown: 22 high
with nothing within 24 px above or below: pass by spacing. Text buttons in the Sessions
and Keys tables: 21 high in rows 23 apart: the 24 px circles of two rows overlap: fail by
1–3 px. Day squares 10 × 10, 2 apart: fail (see K-1). Native checkboxes: exempt.

### 2.5 Forms

| # | where | WCAG | who | sev | evidence | smallest fix |
|---|---|---|---|---|---|---|
| F-1 | webhook URL `shell/Screens.tsx:831-839` | 3.3.1 | all | **serious** | [ran, fresh render] `ftp://x` then blur: not saved, the field keeps showing `ftp://x`, `aria-invalid` null, `aria-describedby` null, 0 alerts. The user believes it is saved | on a refused value: `aria-invalid`, and a `role="alert"` line "not saved: an http or https address" with `aria-describedby` |
| F-2 | number fields `shell/Screens.tsx:580-587`; pin pop-up seconds `Strip.tsx:870` | 3.3.1 | all | minor | [ran, fresh render] `-3` then blur: put back to 90, `aria-invalid` null, 0 alerts | same line: "must be a whole number, 0 or more" |
| F-3 | labels | 1.3.1, 3.3.2 | — | **ok** / see N-1 | [read] every `input`, `select`, `textarea` has an `aria-label` or a wrapping `<label>`; none is unnamed. Where both exist (`rules.enabled`, the watchers) the `aria-label` (a key) overrides the wrapping label's words | drop the `aria-label` where a `<label>` wraps |
| F-4 | key capture `shell/Screens.tsx:132-193` | 4.1.2, 3.3.1 | screen reader | minor → partly fixed | [ran] the button's text becomes "press a key…" (a focused button's name change is usually spoken [recalled]); the refusal is now `role="alert"` (commit 3). It is still drawn above a 50-row table, out of sight of the row | put the reason in the row; `aria-describedby` on the button |
| F-5 | required / invalid | 3.3.x | — | **ok** | [read] nothing is required; the page pane's address now carries `aria-invalid` | — |
| F-6 | import plan `shell/Screens.tsx:517` | 4.1.3 | screen reader | minor | [read] "This file would change: …" appears in a `role="group"`, silent, focus stays on the file input | `role="alert"` on the group or focus "Import these" |
| F-7 | unredacted export warning `shell/Screens.tsx:1547` | 4.1.3 | screen reader | minor | [read] appears when the box is unticked, silent | `role="status"` |

---

## 3. What I fixed

HEAD detached at `a998b0b`, base `61590c1` (`dev`), branch `a11y-fixes` → same commit. Each
test was run failing first, then passing. `prettier --check`, `tsc --noEmit`, `eslint` on
the touched files: clean. `vitest run` (whole board) at `a998b0b`: **96 files, 624 tests passed**, run
with file parallelism on, no timeouts. `make lint` / `make test` (Rust side) were **not** run:
no Rust or docs changed.

| commit | subject | files (hunks) |
|---|---|---|
| `44d64ad` | A11y: a notice in the strip is a status region | `shell/Strip.tsx` (1 attribute; prettier wrapped the line into 5) |
| `6e1b4cd` | A11y: the session's state in the strip is a status region | `shell/Strip.tsx` (1 attribute) |
| `6799405` | A11y: a refused address and a refused key are alerts | `shell/Screens.tsx` (1 attribute, wrapped), `panes/page/index.tsx` (2 attributes) |
| `482ad9c` | A11y: a pane, the tabs and the news dot have a role and a name | `shell/PaneFrame.tsx` (3 attributes), `shell/Strip.tsx` (1) |
| `a998b0b` | A11y: the focused pane and the tab on the board say so, and a divider says which way it lies | `shell/PaneFrame.tsx` (1), `shell/Strip.tsx` (3), `layout/Board.tsx` (1) |

Tests: `app/src/a11y.test.tsx` (new, 7 tests, role/name queries only).

**In files other agents are editing** (all attribute-level; expect a trivial merge):
`shell/Strip.tsx` (5 attributes at lines 492, 511, 575, 957, 1000 and `role="group"` at 488),
`shell/Screens.tsx` (`role="alert"` at 175), `panes/page/index.tsx` (the rendering agent's
folder: 2 attributes, `aria-invalid` on the address and `role="alert"` on its error line).
Nothing else of theirs is touched: the trend's fix in `panes/tests/index.tsx` was more than
an attribute, so it was taken out of the commits and left as a patch (C-2). `6e1b4cd` is alone so the owner can drop it if the
state spoken at every change is too much.

Each pane being a landmark means a board of 8 panes has 8 regions: that is the point (jump
between panes with the rotor), but if it is noise, drop the `aria-label` hunk of `482ad9c`
and `aria-current` goes with it.

Also made, not asked for: the local branch `a11y-fixes` (so the detached commits have a
name). Delete it with `git branch -D a11y-fixes` once the commits are picked.

---

## 4. Keyboard-only walk-through (20 minutes; unplug the mouse)

Desktop app, a session running, default layout. "Right" is what the code says should happen.

- **K1 (1 min) Focus ring.** Press `Tab` six times from a fresh window. Right: a 2 px
  accent ring on 📌, then 🏠 Home, each tab, ×, +. Wrong: a stop with no ring; the ring
  going somewhere you cannot see.
- **K2 (2 min) Panes.** `Alt+→ ↓ ← ↑`: the accent outline moves pane to pane. `↓ ↓ Enter`:
  an entry opens. `g`: the other panes jump. `z`, then `Alt+→` (next pane zoomed), `Esc`.
  `Ctrl+Alt+→` three times: the pane widens.
- **K3 (2 min) Pane menu.** `Ctrl+p`, type `add`, `Enter`, `↓`, `Enter`, type `plot`,
  `Enter`. Right: a plot pane to the right, focused. `Ctrl+p` → "Move pane…" → `left`.
  `Ctrl+w` closes it. While the menu is open press `Tab` once: **where does the ring go?**
  (expected wrong: behind the menu, B2).
- **K4 (2 min) Tab order against the screen (K-4).** After K3's add and move, press `Tab`
  through the page bar / pane buttons. Note whether the order jumps left-right-left.
- **K5 (3 min) Settings (B2, F-1).** `,`. Press `Tab` once: is the ring inside Settings or
  on 📌 behind/above it? Tab to Theme, change with `↓`. Tab to Webhook URL, type `ftp://x`,
  `Tab`: is anything said? Go on to Keys: Tab to "z", `Enter`, press `q`: the button says
  `q`. `Enter` on it again, press `Tab`: right is the red line "Tab is kept for the board
  itself" and the capture ends (you are not stuck). Scroll: can you reach the bottom of
  Settings with the keyboard alone (Tab does it; `PageDown`?). `Esc`.
- **K6 (3 min) Sessions and delete (B3, K-1).** `s`. Type a project. `Tab` to a row's
  Replay, `Tab` to ⋯, `Enter`: the menu; `↓ ↓`, `Enter` on "Delete…". **Where is the ring
  now?** Right would be on Cancel. Count the `Shift+Tab` presses to reach Cancel; press
  it. Then try to filter by a day in the year grid without the mouse (expected: impossible).
- **K7 (2 min) Filter and find.** `Esc`, focus commands, `/`, type `test`, `Enter`,
  `Shift+Enter`, `Esc`. Right: counter "2 of 7", matches step, Esc clears and the pane's
  keys work again at once.
- **K8 (2 min) Replay.** `s`, `Tab` to Replay, `Enter`. Space pauses, `.` steps, `>` ends.
  `Tab` to "go to", type a turn, `Enter`: the keyboard is the board's again (space pauses).
  `Tab` to "back to live", `Enter`.
- **K9 (3 min) Frames (B4).** Add a "Web page" pane, `Tab` to its address, type
  `example.com`, `Enter`. Now press `Tab` until the ring disappears into the page. Press
  `Ctrl+p`: does the pane menu open? Press `Esc`, `Alt+←`. **Can you get back to the board
  without the mouse**, and how many presses? Repeat in a browser tab (`ccvista serve`), and
  with a user pane if one is installed. If the answer in the app is "no", B4 is a level-A
  failure.
- **K10 (1 min) History and approvals (K-2, K-3).** Files pane: `↓` to a touched file;
  History pane beside it: `Enter` opens the first earlier change. Try to open the second.

## 5. VoiceOver walk-through (20 minutes; `Cmd+F5`, Safari on `ccvista serve`, then the app)

VO = `Ctrl+Option`. Do it in Safari first: WKWebView in the app should behave the same,
but confirm V1 and V2 there too.

- **V1 (2 min) Notices (L-1).** Focus a commands entry, press `y`. Right: "copied 3 lines"
  is spoken once, without you moving. Silent = the inserted `role=status` is not picked
  up: build the always-mounted mirror. Press `b`: "bookmarked: turn N".
- **V2 (3 min) State (L-2).** Let Claude ask for a permission while the board is in
  front. Right: "warning sign, NEEDS APPROVAL" (or similar) once. Then approve: "WORKING".
  Wrong: the elapsed time being read every second (it must not be), or nothing.
  Disconnect the server (quit `ccvista serve`): expected silent (L-3).
- **V3 (2 min) Landmarks.** `VO+U`, arrow to Landmarks. Right: one region per pane, named
  "Commands", "Turns", …; pick one, `VO+→` reads its title, counters, then entries as text.
  `Alt+→`: nothing is spoken (B1); open the rotor again: which region is "current"?
- **V4 (2 min) Tabs.** `VO+U` → Form controls, or Tab: "running sessions, group"; a tab
  reads roughly "check mark YOUR TURN · demo · on the board, current, button" (the exact words are VoiceOver's, not checked); × reads "hide demo,
  button"; 📌 "pin this tab, toggle button".
- **V5 (3 min) Settings names (N-1, N-2).** `,`. Nothing is spoken (B2). `VO+U` → find
  "Settings dialog". Tab through: listen for "notify.approval, checkbox" instead of
  "Notify: needs approval". In Keys: "z, button", "left bracket, button". Change a key to
  one that clashes (`x` for catch up): right now = the reason is spoken as an alert.
- **V6 (2 min) Pane menu (N-3).** `Ctrl+p`: "menu filter, edit text" at best. `↓ ↓`:
  silence. That silence is the finding.
- **V7 (2 min) Sessions (B3, N-4, N-5, N-6).** `s`: "search sessions". Tab to a row:
  "pick 3f2a9c1e-…, checkbox", "Replay, button", "more, button". `Enter` on more: "session
  menu, menu"; `↓`: silence. Choose Delete…: does VO say "delete sessions, alert dialog"
  and where is the VO cursor?
- **V8 (2 min) Unread and the trend (commit 4, C-2).** Unfocus a pane, wait for new data:
  its title reads "new since you last looked, image". A tests pane with a few runs:
  `VO+→` over its head: today "full block, full block" or nothing (not fixed); with the
  patch, "recent runs: passed, failed, passed, image".
- **V9 (2 min) Page pane error (commit 3).** In a web page pane's address type
  `javascript:1`, `Enter`: "not an http or https address…" is spoken; the field reads
  "invalid data".

Windows, when the build is at hand (10 min): turn on a Contrast theme (Settings →
Accessibility → Contrast themes), open the board in WebView2: is the selected entry
visible in any pane? the current tab? the day grid? (section 2.4, forced colours).

---

## 6. What I did not read, and did not do

- **Not read at all:** `panes/context`, `cost`, `git`, `system`, `questions`, `recap`,
  `turns`, `messages`, `diffs`, `web`, `errors` beyond the lines quoted; `lib/find.tsx`,
  `lib/jump.ts`, `lib/follow.ts`, `lib/TurnBar.tsx`, `lib/instruments.tsx` (two
  `role="img"` there, seen in a grep only); `panes/games/runner`, `snake` (canvas colours
  not computed); `shell/Strip.tsx` lines 1-150; `shell/Help.tsx` 1-150 (the markdown
  renderer, the keys table); `userPanes/index.tsx` except greps for key/focus and the
  iframe; `sdk/pane-sdk` except a grep; `app/src-tauri` except a grep for focus; the menu
  bar and tray (native, not in `app/src`); `docs/help` except `30-keys`, the top of `50`,
  and greps.
- **In the task's list and not looked at:** risk levels (caution / danger) and whether
  they differ by more than colour in commands and errors; the files tree's role and how a
  folder or a file is told to a screen reader; the questions pane; the context and cost
  panes' meters beyond a grep.
- **Not done:** no screen reader, no browser, no app, no Windows. No axe. Native controls'
  own contrast and focus look (checkbox, select, number spinner) per engine. Whether
  WebKit announces an inserted `role=status` (V1). Whether the native page webview traps
  the keyboard (K9). `prefers-contrast` beyond noting there is no rule. The Spanish
  strings of phase 7 (`lang` would need switching with them).
- **To disclose:** twice a command's output was too long and the harness saved it under
  `~/.claude/projects/…/tool-results/`; I read those two files back (my own `cat` of the
  visual audit and of three components, nothing else). No session log, archive or app
  data was opened.
- **Deliberately not fixed** (reported with the patch instead): anything that moves the
  focus (B2, B3), adds a key (K-1, K-2, K-3), changes Tab order (K-4, K-7), changes a role
  an input already has (N-3), changes an `aria-label` that ~40 tests query (N-1), or is
  CSS in a file another agent is editing (forced colours, C-1, the strip's wrap).

## 7. If one thing each

1. Screen reader: the hidden live mirror in `Shell` (one element, one rule) fed with
   notice, connection, alert and selection: closes L-1, L-3, L-4, L-6 and most of B1.
2. Keyboard: focus into and back out of screens and the delete question (B2a, B2c, B3):
   about 15 lines in `Screens.tsx` and `OpenMenu.tsx`.
3. Low vision: the forced-colours block and the search row (C-1): 6 lines of CSS.
