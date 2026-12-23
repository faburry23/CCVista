> Second review (2026-12-23) of that night's board fixes, by a hostile reviewer at `aece309`. A record, never a status; its probe tests are in `handover-patches/review2-board.tests.patch`.

# review2: the board and the SDK, def721c..dev (aece309), 2026-12-23

Scope: `git diff def721c..HEAD -- app/src sdk/` (33 commits touch it; 59 files, +2548 −170).
`git log --oneline def721c..HEAD | wc -l` printed **110** (the brief said "about 130"; local
`dev` is `aece309`, "ahead 110" of origin/dev).

Words used below: **ran** = I ran a test and saw the result; **read** = I read the code and
reasoned, nothing was run; **arithmetic** = computed from the CSS, never seen in a window.
No source file was changed. Nothing was started (no app, no browser).

## What was run

- The whole board suite once, on the merged tree, before any review2 file existed:
  `cd app && pnpm exec vitest run --no-file-parallelism` printed
  `Test Files 88 passed (88)`, `Tests 588 passed (588)`, `Duration 467.91s`, exit 0.
  Log: `/private/tmp/claude-501/s/591078920325/scratchpad/review2-fullrun.log`.
  Not run: the SDK's own suite (`pnpm -C sdk/pane-sdk test`), `make lint`, anything in Rust.
- Three probe files (not committed; saved as
  `/private/tmp/claude-501/s/591078920325/scratchpad/review2-board.tests.patch`):
  `app/src/shell/review2-keys.test.tsx`, `app/src/lib/review2-caps.test.ts`,
  `app/src/panes/review2-panes.test.tsx`. Each was run at HEAD and on a `git archive
  def721c` tree (`…/scratchpad/base`). Result per test is in the findings.
- HEAD's 23 changed test files run against def721c's sources (`…/scratchpad/base2`), to
  see which new tests pass there too (section 5).

## Findings, ranked by what a user hits first

### 1. Regression: Option+arrows, Ctrl+w, Ctrl+y typed in a one-line field act on the board (ran)

What: in the filter box (and by the same code path the web page pane's address bar, the
replay bar's go-to field, the pin pop-up's seconds field: every `INPUT`/`SELECT` not under a
screen, Home or the pane menu) Option+Left/Right no longer moves the caret by a word: it
moves the pane focus and `preventDefault`s. Ctrl+w closes the pane the box belongs to.
Ctrl+y (redo on Windows and Linux; `EDITING` lists Ctrl+z but not Ctrl+y) copies the board
over the clipboard. After Option+arrow the filter box stays open on the pane that was left
(`filterOpen: "f"`, `focused: "s"`), with the keyboard still in it. On a `SELECT`
(`.pane-zoom-pick`, the plot's series, the replay speed) Alt+ArrowDown, which opens the
list on Windows and Linux, now moves the focus instead (read).

The owner's reason for narrowing the notes editor (2e1987a: "Option+arrows move the caret
by a word there") holds for every text input; the page pane's address bar is where it
bites most, and it lost its own `stopPropagation` in the same commit (panes/page/index.tsx:322).

Evidence: `review2-keys.test.tsx` R1, R1b, R2, R4 (the filter box) and R5 (the web page
pane's address bar: Option+ArrowLeft moved the focus from "s" to "f"): **pass at def721c,
fail at HEAD**. The go-to field, the pin's seconds field and the `SELECT`s are read: same
branch of Shell.tsx:563-571, no probe.
Commit c3f5de5 did this on purpose ("Alt+arrows and the board's Ctrl chords act from one"),
and `keys-fields.test.tsx:93` asserts it, so this is a decision to confirm, not a slip: but
the help does not say it, and at def721c a field kept every key.

Smallest fix: in `actsFromField` (shell/Shell.tsx:188) let Alt+ArrowLeft/Right and Ctrl+y
stay the field's when the target is a text `INPUT` (keep Alt+Up/Down, Ctrl+p, the resize
chords), never act from a `SELECT`; or go back to "a field keeps every key but Escape".
When the focus does move, clear `filterOpen`.
Introduced by: c3f5de5 (narrowed only for multi-line editors by 2e1987a).

### 2. Regression (N1) and a fix that does not fix (N2): notes left unanswered pin the editor to stale text, "saving…" for ever (ran)

What: `notesSent` is cleared only by a mounted notes editor whose server notes equal the
sent text. Two ways it sticks:

- N1: type, swap the pane or leave the zoom within the second (the edit is sent on
  unmount), the answer comes while no editor is mounted; the notes are then changed
  elsewhere (a second window on the session) and read again here (`notes_get` is asked on
  every connection and switch). Shown again, the editor has the old sent text, not the
  server's, says "saving…", never takes the server's notes again, and the next keystroke
  saves the stale text over the other window's. At def721c it showed the server's notes.
- N2 (not a regression): the frame is sent on an open connection and no answer comes.
  The hub answers nothing when its write fails (requests.rs:81 `.logged()?`); a socket
  that dies between the send and the write gives the same on the next connection, where
  `notes_get` returns the older notes (that part is read, not modelled in the test). The
  editor keeps the text and says "saving…" with nothing in flight and nothing sent again
  (60 s advanced in the test). 3ed9fad's own promise is "saved once the server has
  answered; … not saved yet": the unanswered case on an open connection has no "not
  saved" and no second try. def721c said "saved" at once, which was false: N2 passes
  there only for that reason.

Evidence: `review2-panes.test.tsx` N1: **passes at def721c, fails at HEAD**
(`expected 'mine' to be 'theirs'`). N2 fails at HEAD.
Smallest fix: clear `notesSent` in `applySub` (store/apply.ts, case "notes") when the
frame's text equals it, mounted editor or not (N1). For N2: when a `notes` frame differs
from `notesSent.text`, send `notesSent` again once from the editor's effect
(notes/index.tsx:120), and on a second mismatch clear it and say "not saved".
Introduced by: 9468876 (with 3ed9fad).

### 3. Regression risk: Escape that cancels an input-method composition leaves the notes editor and the zoom (ran in jsdom; not seen in a webview)

What: Escape in a textarea now always blurs and then runs `back`. The handler does not
look at `isComposing`: a Japanese, Chinese or Korean user who presses Escape to drop the
candidates loses the focus and the zoom.
Evidence: R3: pass at def721c, fail at HEAD (keydown `Escape`, `isComposing: true`,
keyCode 229). Whether WKWebView sets `isComposing` on that keydown I did not check; Safari
is known to end the composition before some keydowns.
Smallest fix: Shell.tsx:571: `if (e.isComposing || e.keyCode === 229) return;` first.
Introduced by: c3f5de5.

### 4. Fix that does not fix: the tests pane's head and title still say "8 passed" in green when the newest run failed with no counts; the board's text says "5 passed, 0 failed" of a stopped run (ran)

What: eba0006/34d01d8 changed each run's block, not the other readers.
- `Head` and `Counters` (panes/tests/index.tsx:79, 93) take the last *parsed* run: with a
  newer run that did not compile ("failed (exit 101)" in its block) the head says
  "last: 8 passed" in green and the title row "8 ✓".
- `lib/summary.ts:87` (Ctrl+y, copy the board): the last run of any kind, as
  "N passed, M failed": "5 passed, 0 failed" for a run the pane calls "stopped",
  "0 passed, 0 failed" for one that failed with no counts and for one whose result is not
  known.
Evidence: `review2-panes.test.tsx` T1, T3, T3b fail at HEAD, and with the same assertion
at def721c: the old behaviour, left as it was.
Smallest fix: `Head`/`Counters`: use the newest run, with the block's words when it is not
parsed; summary.ts: the same words (`stopped`, `failed (exit N)`, `result not known`).
Introduced by: not introduced; missed by eba0006 and 34d01d8.

### 5. Fix that does not fix: CapsLock with Shift on Windows and Linux (ran)

What: 9161a88 reads a capital with CapsLock and no Shift as the small letter. With CapsLock
on, Shift+f arrives on Windows and Linux as `key: "f"`, `shiftKey: true` (Shift undoes
CapsLock there: stated from how those platforms type, not checked on one; macOS sends
"F", the only shape `keys.test.ts:133` has). `keyName` gives
"f": Shift+F catches up instead of following the newest, Shift+Y copies the entry, Shift+B
toggles a bookmark instead of going to the next, Shift+S opens Sessions instead of Search.
Evidence: `review2-caps.test.ts` F1, F1b fail at HEAD and at def721c
(`expected ['copy','mark','sessions'] to equal ['copy_more','next_mark','search']`).
Smallest fix: keys.ts:462: when CapsLock is on, the key is a letter and Shift is down with
no other modifier, return the capital.
Introduced by: older; the nearest case 9161a88 misses.

### 6. Cross-batch miss: the strip's "what Claude is doing" is cut with "…" and has no title (read)

1679997 gave every line cut with an ellipsis its whole text as `title`; c08ef77, later,
made `.strip-doing` the one strip part that is cut (shell.css:24), and
shell/Strip.tsx:958 renders `<span className="strip-doing">` with no `title`. Every other
ellipsis selector in shell.css (`.turn-head`, `.turn-line`, `.git-row`, `.tl-p`) has one.
Fix: `title={status.doing}`. Introduced by: c08ef77 against 1679997.

### 7. `b` says nothing when the hub does not answer; two quick `b` lose the first notice (read)

3ed9fad: the notice waits for a `marks` frame equal to the list sent. When the hub answers
nothing (a store error: requests.rs:111 `.logged()?`), `b` is now silent: the star is
drawn (the store was set at once) and no word says it was not saved; the subscription to
the store stays until the next `b`. A second `b` before the first answer drops the first
wait (`answered?.()`), so "bookmarked: turn 3" is never said. Not tested.
Fix: a timeout that says "not saved"; keep one wait per press.

### 8. Smaller (read, but for the keys item, which was run)

- shell.css:1506 says "--fg-dim is 4.5:1 or more on every surface": on `--selected` it is
  3.47 (dark) and 4.13 (light) (arithmetic). No rule puts `--fg-dim` text in a selected row
  today (`.pane-counters .more`, placeholders, disabled controls only), and
  `theme.css.test.ts:85` does not list it: the comment is wrong and the test would not
  catch the first use. `--border-control` on `--selected` is 2.29 / 2.71, also unlisted.
- `.game { outline: none }` (shell.css:1188) and `.open-menu:focus` (1117) come after
  theme.css and win over the global `:focus-visible` (same or higher specificity): the
  games' focusable board has no ring. "every control" in 14e5006 is "every control but
  those"; `.files-file.at` and `.day.picked` keep their own 1 px / `--fg` outlines when
  focused.
- The key's "default" button (f99986f), ran (`review2-caps.test.ts` K1, K2; both fail at
  HEAD and at def721c): after a swap (zoom on e, export on z) neither "default" is
  accepted, each refused for the other; only a third key or "all to defaults" gets out.
  And keys that come from the saved settings or an import never pass `clash`
  (`applySettings`, Screens.tsx:108, runs `migrateKeys` only): with `{zoom: "e"}` imported,
  `e` is zoom and export has no key, with no word in Settings. "all to defaults" after
  such an import is clean (`{}`), as keys.test.ts:126 says.
- Cost in parts: a turn's upsert on a slice with no snapshot yet makes
  `{per_turn: {…}}` with no totals (slices.ts:100). The cost pane drew through it (C1,
  passes) and the core always sends the snapshot first, so no user path found.
- The SDK's `copy` changed from `void` to `Promise<void>` and the package is still 0.3.0;
  an old pane's un-awaited `copy()` refused for focus is an unhandled rejection inside its
  frame. The four examples do not call `copy`.

## Tests that prove nothing new (ran: HEAD's test files on def721c's sources)

66 tests are new in the 23 changed files; 15 pass on def721c's sources too. They are
controls or guards of the narrowed behaviour, not proof of a fix:
- keys-fields.test.tsx: 6 of 11 (among them "Escape in the filter box of a zoomed pane
  clears the filter and stays zoomed", the test of Board.tsx's new `stopPropagation`, and
  the four "in the notes editor every chord is the editor's" tests: they guard 2e1987a
  against c3f5de5, both inside the range).
- VirtualList.scroll.test.tsx "a list that follows is not paused by a scroll down…";
  following.test.tsx "another error is not the settings…"; keys.test.ts "with every key at
  its default nothing clashes"; theme.css.test.ts "the style sheet's colours are the ones
  theme.ts lists" and "a diff line's text…"; TurnBar "an empty head has no title";
  filter-panes "(the test's own check)"; tests.test.tsx "a run whose tests failed keeps its
  passed count green"; ws.test.ts none; apply.history.test.ts (b50ae71, a test-only commit).
The other 51 fail on def721c's sources. theme.css.test.ts asserts on the style sheet's
text (selectors and values), never on a laid-out box: it cannot see overlap or clipping.

## Tried and could not break

- The suite on the merged tree: 588 of 588 (ran).
- The filter flag: the eleven manifests with `filter: true` are the panes that read
  `props.filter`, and the list the help gives (20-panes.md, first paragraph) (read, grep).
- `.strip > * { flex: 0 0 auto }`: `.strip-doing` is a direct child of `.strip`
  (Strip.tsx:949-958), so the rule matches. Before it the children did not shrink either
  (`white-space: nowrap`, `min-width: auto`), and `.strip` keeps `overflow: hidden`: no new
  overflow. `.strip-notice + .strip-where` at 12 px outranks the later `margin-left: auto`
  as meant (arithmetic).
- The 24 px `::after` areas (estimates: glyph widths and the browser's default button
  font and border are not in the CSS, and nothing was seen). None of the five targets
  had `position` or a pseudo-element before. A percentage on the `::after` is of the
  button's padding box, so the area passes the border box by (24 − padding box)/2 − border:
  `.pane-tools button` (11 px × 1.45 = 15.95 high, 1 px border): 3 px above and below;
  `.pane-tools` has `margin-bottom: 2px`, so about **1 px of the first row under it now
  belongs to the button**. `.find-step` (13 px × 1.45 = 18.85 high): about 0.6 px,
  inside `.filter-bar`'s 2 px padding. `.screen-close` (20.85 high with the default 1 px
  padding, 1 px border): 0.6 px, inside the title's 6 px. `.page-bar button` and
  `.replay-controls button` keep the browser's font (no `font: inherit`), about 16-18 px
  high with a 2 px border: 1-2 px, against 2 px and 4 px of bar padding; the replay
  buttons are adjacent in the JSX with no gap, and a glyph button about 21-24 px wide
  overhangs its border by 0 px, so neighbours and the go-to input are not reached. Not
  computed: a disabled button's area (it still covers what is under it).
- `td, th` tabular figures also match Markdown tables in messages and the help: digits
  change width only (read).
- The transport's held notes and bookmarks (6f9191f): order on open, the greeting, a
  refused connection, the same session sent again while one is held (read; ws.test.ts
  passes). A frame held for a session not followed again waits in memory until it is.
- `settingsLoaded` on `no_store`: the hub's code string is the real one
  (requests.rs:47, 567); the only reader is Strip.tsx:427 (read).
- The paused board and a downward scroll (410a1a7): keys in the list count as the user's;
  the arrows call `props.pause()` themselves; a filter still pauses nothing (read).
- The replay tab (967e85b): the strip's tab is the only route that compared with the
  session on the board (read).
- Reconnect (4c3c65b): the layout read back is this window's own last save, so a changed
  layout needs a second writer (read).
- `ok: null`: recap handles it; the trend and "green" count only parsed runs, which always
  have a result; plot and the day view do not read it (read; T2 passes).

## Untested gaps

- Reconnect with a changed layout (4c3c65b): the focus and the zoom are re-checked against
  the new tree; `filterOpen`, `filters` (keyed by path) and the open pane menu are not: a
  path that now holds another view keeps the old pane's filter text, and can hold an open
  box on a pane with no filter (what efa1625 removed). Read; no test.
- The user-pane limits (e0fb7a6, ba7958c, 66d1497): read in the diff only. `found` at 50 a
  second drops the last value of a burst from a pane that sends one per frame at 60 Hz or
  more (the counter stays stale until the next); 20 errors a second are shared by every
  kind of refusal. No probe.
- `docs/help/10-start.md` was read whole against the diff: nothing else it promises
  (Home, zoom, catching up, the pin, find, layouts) was found broken beyond findings 1
  to 3, but only the cases above were run.

## Not read

`app/src/App.test.tsx`, `Strip.test.tsx`, `userPanes.test.tsx`, `ws.test.ts` bodies (names
and results only); `docs/help/40-screens.md` onward; `docs/USER_PANES.md` and `PROTOCOL.md` against LIMITS; `PaneMenu.tsx`;
most of `Strip.tsx` and `Screens.tsx` outside the diff; the plot pane; `sdk/pane-sdk/test`;
the examples' built `pane-sdk.js`. Nothing here was seen in a window.
