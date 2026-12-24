# CCVista: visual audit of the React board

2026-12-23, from `def721c`. **Nothing here was seen rendered.** The app was not started and no
browser was opened: every statement comes from `app/src/lib/theme.css` (86 lines),
`app/src/shell/shell.css` (1,490 lines), the components and arithmetic. Pixel heights are
computed from the style sheet (font size × line height + padding + border) and can be off by
a pixel where a control keeps the browser's own padding.

Scripts (in this folder): `contrast.mjs` (every text colour on every background, read from
theme.css), `real.mjs` (the pairs that occur in the board, before and after), `solve.mjs`
(the smallest lightness move that reaches a threshold).

Part 2's fixes are marked **[fixed]** where they touch a finding. Part 3 is at the end.

---

## 1. Tokens

All styling is in two files; `uplot/dist/uPlot.min.css` is the only third one. There are no
CSS modules and 8 inline `style=` in components (all sizes or `display`, plus the day view's
`color-mix`).

### 1.1 Colours: the palette per theme

| token | dark | light | used (times in shell.css) |
|---|---|---|---|
| `--bg` | `#0E1116` | `#F6F7F9` | 2 |
| `--panel` | `#151A21` | `#FFFFFF` | 6 |
| `--panel-2` | `#1B2129` | `#EEF1F5` | 27 |
| `--selected` | `#2A3646` | `#D9E6F5` | 1 |
| `--border` | `#2A313B` | `#D5DAE1` | 25 |
| `--border-control` **[new]** | `#5C6C82` | `#7C8CA2` | 1 |
| `--fg` | `#E6E9EF` | `#14181E` | 13 |
| `--fg-muted` | `#A7AEBA` | `#4C5563` | 29 |
| `--fg-dim` | `#818996` | `#656D78` | 1 (now 3) |
| `--accent` | `#39C5CF` | `#0D7981` | 29 |
| `--state-working` | `#4C8DFF` | `#1F5FD6` | 10 |
| `--state-yours` | `#3DD68C` | `#177C4A` | 9 |
| `--state-approval` = `--find-danger` | `#FF5C5C` | `#D02B2B` | 5 + 14 |
| `--state-input` = `--find-caution` | `#FFB64C` | `#9B5E00` | 19 + 0 |
| `--state-idle` | `#838892` | `#696E78` | 4 |
| `--find-secret` | `#B388FF` | `#6E3FD6` | 2 |
| `--find-claim` | `#FF8F4C` | `#B24F1A` | 1 |
| `--diff-add` / `--diff-del` | `#16351F` / `#3D1A1E` | `#E3F6E8` / `#FBE4E6` | 2 / 3 |
| `--match` / `--match-current` | `#4D3F00` / `#663000` | `#FFDD66` / `#FFBF75` | 1 / 1 |

Findings:

- **Near-duplicate greys.** `--fg-dim` and `--state-idle` are two points apart in both themes
  (`#818996` / `#838892`; `#656D78` / `#696E78`). `--fg-dim` had exactly one use
  (`.pane-counters .more`) plus the runner game's canvas.
- **Colours not from a variable** (5): `rgb(0 0 0 / 40%)` twice and `/ 30%` once (shadows),
  `rgb(0 0 0 / 25%)` (the menu's backdrop), `#fff` (the page pane's iframe, on purpose: a web
  page's own background). None equals an existing token, so none was replaced.
- **A variable that does not exist:** `.sessions-confirm { border: 1px solid var(--state-error,
  var(--accent)) }`. `--state-error` is defined nowhere, so the delete confirmation's edge is
  always the accent. See proposal 3.
- **Fallbacks in canvas panes that drifted from the token:** `plot/index.tsx:166`
  `token("--border", "#2a2f38")` (token is `#2A313B`), `snake/index.tsx:50`
  `token("--border", "#333")`. Only used if the variable is empty; not changed (not exact).
- **Two copies of the palette:** `theme.css` and `TOKENS` in `theme.ts` (for the contrast test
  and canvases). Nothing compared them. **[fixed]** `theme.css.test.ts` does.
- `--find-caution` is declared and never used.
- Tints are made in place with `color-mix`: accent 30 % (`.flash`), input 25 %
  (`.history-note`), input 15 % (`.home-card.waiting`), bg 60 % (`.game-message`), accent
  20–100 % in five steps (the day view, inline).

### 1.2 Sizes

Variables: `--fs-body` 13 px (12 compact), `--fs-tile` 16 px, `--fs-strip` 28 px.

| in use | where |
|---|---|
| 28 px | strip |
| 22 px (hard-coded) | `.game-message` |
| 1.6em = 20.8 | `.cost-total` |
| 1.4em = 18.2 | `.plot-now` |
| 1.3em = 16.9 | `.help-text h1` |
| 16.8 / 15.4 / 14 / 12.6 px (strip × 0.6, 0.55, 0.5, 0.45) | strip parts, `.pin-pop` |
| 16 px | tile bodies |
| 1.05em = 13.65 | `.help-text h2` |
| 13 px | body |
| 0.9em = 11.7 | `.tl-legend` |
| 0.85em = 11.05 | `.new-divider`, `.message .who` |
| 11 px (hard-coded) | `.pane-tools button` |
| 0.8em = 10.4 (9.6 compact) | `.trend` (the smallest text) |

Near-duplicates: 0.8em, 0.85em, 0.9em and a hard 11 px are four "small" sizes within 1.3 px;
the strip has four fractions (0.45, 0.5, 0.55, 0.6) within 4 px. Proposal 4.

### 1.3 Spacing, radius, layers

- **Spacing** (px, times used): 1 (43), 2 (45), 3 (16), 4 (47), 6 (47), 8 (32), 10 (9), 12
  (18), 16 (5). It is a 2/4/6/8/12 scale with 3 and 10 as strays (`padding: 3px 6px`, `3px 0`,
  `8px 10px` twice, `1px 10px 1px 0`, `margin-bottom: 10px`). `--pad` (8, compact 6) is used
  by two rules only (`.pane-body`, `.pane-title`): SPEC 9.4 says compact "scales paddings by
  0.75", and every other padding is a fixed number that compact does not change.
- **Radius:** 4 px (10 rules), 3 px (10), 2 px (2: `mark.match`, `.day`), 6 px (1: `.pin-pop`).
  Buttons are 4 px in the strip and 3 px everywhere else. Proposal 5.
- **z-index:** 1 (`.divider`, `.user-pane-failed`), 5 (`.sessions-actions .open-menu`), 10
  (`.screen`), 20 (`.menu-backdrop`, `.pin-pop`). Consistent; `.filter-bar` and
  `.paused-marker` have none and rely on coming after the pane in the document.
- **Borders:** 1 px for boxes, 2 px for the coloured left edge of an entry and turn rules, 3 px
  for a pane's left edge and the selection bar.

---

## 2. Contrast, computed

Formula (WCAG 2.x), once: for each channel `c = v / 255`,
`lin = c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ^ 2.4`;
`L = 0.2126 R + 0.7152 G + 0.0722 B`; ratio = `(L_lighter + 0.05) / (L_darker + 0.05)`.
Thresholds: 4.5:1 normal text, 3:1 large text (18.66 px bold or 24 px) and the edge of a
control or a focus ring. Tints are composited first (`color-mix(a p%, transparent)` over the
surface below).

What already held (the existing `theme.test.ts`): all eleven text colours on `--bg`,
`--panel`, `--panel-2` in both themes (worst: light `--state-idle` on `--panel-2` 4.52,
dark `--state-idle` on `--panel-2` 4.55), and `--fg` / `--fg-muted` on the find marks.
What it did not look at: `--selected`, the diff backgrounds, the tints, placeholders,
edges.

218 pairs that occur in the board were resolved; 59 were under their threshold; 42 still
are after the fixes (32 of text, 10 of graphics), listed below as open.
**The worst twenty before the fixes**, then the rest by group:

| # | theme | pair | colours | ratio | needs | after |
|---|---|---|---|---|---|---|
| 1 | dark | a field's fill against the panel (`--panel-2` on `--panel`) | `#1b2129` on `#151a21` | 1.08 | 3 | edge 3.26 **[fixed]** |
| 2 | dark | progress bar's track (`.bar`) on the panel | `#1b2129` on `#151a21` | 1.08 | 3 | open |
| 3 | dark | day view, an empty day on the panel | `#1b2129` on `#151a21` | 1.08 | 3 | open |
| 4 | light | a field's fill against the panel | `#eef1f5` on `#ffffff` | 1.13 | 3 | edge 3.43 **[fixed]** |
| 5 | light | progress bar's track on the panel | `#eef1f5` on `#ffffff` | 1.13 | 3 | open |
| 6 | light | day view, an empty day on the panel | `#eef1f5` on `#ffffff` | 1.13 | 3 | open |
| 7 | dark | a field's edge (`--border`) on its fill `--panel-2` | `#2a313b` on `#1b2129` | 1.24 | 3 | 3.03 **[fixed]** |
| 8 | light | a field's edge on its fill | `#d5dae1` on `#eef1f5` | 1.24 | 3 | 3.02 **[fixed]** |
| 9 | light | day view, level 1 against an empty day | `#c1d9de` on `#eef1f5` | 1.30 | 3 | open |
| 10 | light | a field's edge on `--bg` | `#d5dae1` on `#f6f7f9` | 1.31 | 3 | 3.20 **[fixed]** |
| 11 | dark | a field's edge on `--panel` | `#2a313b` on `#151a21` | 1.33 | 3 | 3.26 **[fixed]** |
| 12 | dark | timeline's waiting segment (dashed `--border`) | `#2a313b` on `#151a21` | 1.33 | 3 | open |
| 13 | light | a field's edge on `--panel` | `#d5dae1` on `#ffffff` | 1.41 | 3 | 3.43 **[fixed]** |
| 14 | light | timeline's waiting segment | `#d5dae1` on `#ffffff` | 1.41 | 3 | open |
| 15 | dark | a field's edge on `--bg` | `#2a313b` on `#0e1116` | 1.44 | 3 | 3.53 **[fixed]** |
| 16 | light | day view, level 1 on the panel | `#c1d9de` on `#ffffff` | 1.47 | 3 | open |
| 17 | dark | day view, level 1 against an empty day | `#21424a` on `#1b2129` | 1.50 | 3 | open |
| 18 | dark | day view, level 1 on the panel | `#21424a` on `#151a21` | 1.62 | 3 | open |
| 19 | light | placeholder, WebKit's `darkgray` on `--panel-2` | `#a9a9a9` on `#eef1f5` | 2.07 | 4.5 | 4.62 **[fixed]** |
| 20 | dark | flash (1.5 s): `--state-working` on accent 30 % over a selected row | `#4c8dff` on `#2f616f` | 2.14 | 4.5 | open |

The rest of the 59:

**Text on a selected row** (`--selected`), all **[fixed]** by moving the text colour there:

| theme | text | before | after |
|---|---|---|---|
| dark | `--state-working` `#4C8DFF` → `#669DFF` | 3.83 | 4.57 |
| dark | `--state-approval` / `--find-danger` `#FF5C5C` → `#FF7070` | 4.05 | 4.55 |
| light | `--accent` `#0D7981` → `#0C7078` | 4.08 | 4.60 |
| light | `--state-approval` / `--find-danger` `#D02B2B` → `#C22828` | 4.08 | 4.57 |
| light | `--state-yours` `#177C4A` → `#167446` | 4.13 | 4.58 |
| light | `--state-input` `#9B5E00` → `#915800` | 4.15 | 4.61 |

(Passing already on `--selected`: dark fg 10.07, muted 5.49, yours 6.53, input 7.03, secret
4.60, accent 5.87; light fg 14.07, muted 5.95, working 4.52, secret 4.96.)

**Placeholder** **[fixed]**: also Chromium's `#757575`: 4.07 light, 3.52 dark → 4.62 / 4.59.

**Open: the flash** (`.flash`, accent 30 % for 1.5 s on the target of a selection made in
another pane): on a panel, dark working 2.91, approval 3.08, muted 4.17, accent 4.46; light
accent 3.37, approval 3.38, working 3.74. On a selected row, dark working 2.14, approval
2.27, muted 3.07, accent 3.29; light accent 2.78, approval 2.79, working 3.09, muted 4.07.
`--fg` passes everywhere. Not changed: see "left as they are" below.

**Open: coloured text inside a find match** (`mark.match { color: inherit }`, "the text
keeping its colour", 9.9a): light on `--match-current` accent 3.19, approval 3.19, yours 3.23,
input 3.24, working 3.54; light on `--match` accent 3.88, approval 3.89, yours 3.93, input
3.95, working 4.31; dark on `--match` working 3.24, approval 3.42; dark on `--match-current`
working 3.30, approval 3.49. `--fg` and `--fg-muted` pass (the existing test).

**Open: Home's waiting card** (`--state-input` 15 % over the panel): the state word in
`--state-approval` 4.24 dark, 4.22 light; in `--state-input` 4.29 light (7.36 dark).

**Passing, for the record:** diff lines (`--fg` and the gutter's `--fg-muted` on `--diff-add`
/ `--diff-del`: the lowest is 6.02), `.history-note` (`--fg` on input 25 %), the search hit's
mark (`--bg` on `--accent`: 9.06 dark, 4.81 light), the game message (22 px bold, large),
`kbd`'s edge (`--fg-muted`), the accent as a focus ring or a focused pane's outline (dark
9.06 / 8.37 / 7.76 / 5.87 on bg / panel / panel-2 / selected; light 4.81 / 5.16 / 4.56 /
4.08), timeline segments (the lowest is 5.16).

**Not text, for the eye:** how far apart the surfaces are. A pane on the board (`--panel` on
`--bg`) 1.08 dark, 1.07 light; a pane's title (`--panel-2` on `--panel`) 1.08 / 1.13; a pane's
3 px edge (`--border` on `--bg`) 1.44 / 1.31; a selected row (`--selected` on `--panel`) 1.43
/ 1.27, with its 3 px accent bar; a button's edge 1.24–1.44 (a button has its label, so no
threshold applies). The board separates things by very small steps of background; the edges
carry most of it.

**Not resolvable from the CSS:** every control without a rule of its own keeps the browser's
colours (Home's search field and its cards' buttons, the page bar's buttons, the find
arrows, the replay controls, the pin pop-up's number field, checkboxes): WKWebView, WebView2
and WebKitGTK each draw them differently. `color-scheme` is set, so they are at least dark
in the dark theme. Proposal 1.

---

## 3. Type

- **Stacks.** `--font-sans: "Inter", system-ui, -apple-system, sans-serif`;
  `--font-mono: "JetBrains Mono", ui-monospace, Menlo, monospace`. Both first names are
  bundled (`@fontsource/inter` 400 and 600, `@fontsource/jetbrains-mono` 400), so they are
  the same on macOS, Windows and Linux. Fallbacks: `ui-monospace` is WebKit only, Menlo
  macOS only; on Windows and Linux the mono fallback is the browser's `monospace`.
- **Weights asked for that are not bundled.** CSS asks for 700 twice (`.strip-state`,
  `.game-message`) and every `<strong>` asks for 700: Inter has 400 and 600 here, so 700 is
  drawn with the 600 file (correct, just not heavier than `.pane-name`'s 600). JetBrains Mono
  has only 400: `.game-score` (600), and any `<strong>` or bold inside monospace text, is
  **synthesised bold** (the browser smears the 400). Bundling
  `@fontsource/jetbrains-mono/600.css` is the same package, not a new dependency; not done
  (it changes how bold monospace looks). In proposal 4.
- **Glyphs outside both fonts.** The state icons and controls (`◐ ✓ ⚠ ▣ ○ ● ★ ✎ ✗ ⏮ ⏭ ⏩ ⏸ ⟳ ⤢ ⤡
  ↗ ✕ 📌`) come from whatever the system has. On Windows `⏮ ⏭ ⏩ ⏸ ⚠` are usually drawn as
  colour emoji, at a different size and baseline from the text; `⤢ ⤡` need Segoe UI Symbol.
  Worth a look on the Windows build.
- **Sizes.** Section 1.2. Smallest: `.trend` 10.4 px (9.6 px compact); then `.pane-tools
  button` 11 px (fixed: it does not follow compact or a tile's 16 px); `.who`, `.new-divider`
  11.05 px.
- **Line height.** One: 1.45 on `body`. `.turn-head` fixes `height` and `line-height` at 1.5em.
  The strip (28 px) and tiles (16 px) inherit 1.45. Buttons with `font: inherit` take it too,
  which is what makes a text button 13 × 1.45 + 2 = 21 px high.
- **Letter-spacing.** One: `.trend` 1 px (between sparkline characters).
- **Long text cut without a way to read it.** `.turn-line`, `.turn-head`, `.tl-p`, `.git-row`
  end in an ellipsis and had no `title` **[fixed]**. `.git-row` also cuts a commit's subject at
  90 characters in code. `.files-file` / `.file-version` are `nowrap` without ellipsis but
  their list scrolls sideways, and the file row's `title` is an instruction ("double-click
  copies the full path"), left alone. `.strip` is `nowrap; overflow: hidden` with no ellipsis:
  whatever does not fit is cut mid-letter, including buttons at the right (`.strip-where`,
  `.strip-notice`, the question's buttons). Reported only: the strip is another change's.
- **Tabular figures.** None were asked for anywhere; Inter's digits are proportional by
  default. Columns in monospace were fine (cost tables, git, diffs, the strip's time). In
  Inter: the sessions, search, history and approvals tables, the timeline's `.tl-n` (3ch) and
  `.tl-d` (7ch), turn lines, and the ticking counters **[fixed]**.
- **Alignment by spaces in a proportional font.** `.turn-line` is `white-space: pre` in Inter
  and its turn number is `padStart(3)`: a space is narrower than a digit, so turn 9 and turn
  10 do not line up on the right (tabular figures make the digits equal, not the space).
  A fix is `font-family: var(--font-mono)` on the number or a fixed-width right-aligned
  span as the timeline has; it changes the look, so it is noted here, not done.

---

## 4. Layout and density

- **Spacing scale.** Section 1.3.
- **Numbers.** Right-aligned where they are columns: `.tl-n`, `.tl-d`, the cost tables.
  The sessions, history and search tables are `text-align: left` for every cell including
  counts, costs and durations: figures of different lengths do not line up on their units.
  Taste (proposal 8).
- **Hit targets** (computed; 24 × 24 is WCAG 2.5.8):

  | control | size | |
  |---|---|---|
  | `.pane-tools button` | 18 px high | **[fixed]** area |
  | `.find-step` ↑ ↓ | ≈ 19–21 high, ≈ 22 wide | **[fixed]** area |
  | `.page-bar button` (← ⟳ ✕ ⤢ ↗) | ≈ 23 high, ✕ ≈ 22 wide | **[fixed]** area |
  | `.screen-close` | 21 px high | **[fixed]** area |
  | `.replay-controls button` | ≈ 21 high | **[fixed]** area |
  | every text button in a screen or on Home | 21 px high (20 compact) | open: in table rows the area would reach into the next row, itself a target |
  | `.strip-close` × | ≈ 16 wide (padding 0 4px at 14 px) | open: the strip's |
  | `.strip-paused`, `.strip-return` | 14 × 1.45 + 2 ≈ 22 high | open: the strip's |
  | `.day` | 10 × 10, 2 px apart | open: a year of days cannot be 24 px each |
  | `.divider` | 8 px wide (2 px seen + 3 each side) | by design (comment in the CSS) |
  | `.pane-counters .more`, `.unread-dot`, `.notes-mark` | text-sized | hover or click targets of one glyph or a word |

- **Focus.** Before: one `:focus-visible` rule in the whole board (`.game`). Everything else
  showed each browser's default ring in the system's colour, and two rules removed it
  (`.open-menu:focus`, `.game`, both with a replacement). **[fixed]**: one accent ring. Still
  open: Search's result rows are `tr tabIndex=0`; WebKit has not always painted an outline on
  a table row. The focused row is also `.selected` (`onFocus` sets it), so it has a
  background, but check it in the app. Clickable things that the keyboard cannot reach at
  all (no `tabIndex`): the day view's squares, the pane menu's list items (driven by arrows
  from the filter box), `.turn-head`, entries in panes (driven by the board's own keys).
- **Scrollbars.** No rule: the system's, coloured by `color-scheme`. On Windows and Linux
  they are 15–17 px wide and always shown, inside panes that can be 120 px wide; on macOS
  they overlay. `scrollbar-width: thin` would be the one-line change; taste, and it needs
  eyes (proposal 10).
- **At 480 px wide (the window's minimum, `windows.rs:104`):**
  - `.screen` is `inset: 48px 24px 24px` → 432 px. Help: `.help-toc` is `flex: 0 0 220px`
    and the gap 16, padding 24: the text column gets 172 px (about 25 characters). Nothing
    stacks.
  - `.search-bar input { width: 40ch }` ≈ 300 px: fits. `.sessions-table` with
    `.sessions-actions { white-space: nowrap }`: the table grows wider than the screen and
    `.screen-body` scrolls sideways (works, awkward).
  - `.sessions-actions .open-menu { min-width: 260px; right: 0 }`: opens leftwards, fits.
  - `.menu { width: 520px; max-width: 90% }`: fits.
  - `.setting-note { max-width: 70ch }`: fine.
  - `.strip`: clips (above).
  - `.home-card { min-width: 200px }`: two per row at 480; fine.
- **In a small tile (the least is 120 × 80, `Board.tsx`):**
  - `.pane-title` is a flex row, `justify-content: space-between`, with no `nowrap`, no
    `overflow`, no `min-width: 0` on the name: when name and counters do not fit, they wrap
    inside the title and the title grows to two or three lines (it does not clip). `fit.ts`
    drops counters to "…" (9.8c), which covers most of it; the name itself (and
    `.pane-sub`, the other session's name) is never cut.
  - `.filter-bar { top: 24px }` assumes a one-line title (22.85 px; 21.4 compact).
  - `.sys-cores` is `minmax(120px, 1fr)`: a 120 px pane has 97 px inside (120 − 4 of the
    leaf's padding − 3 of the edge − 16 of the body's padding), so the one 120 px track
    overflows by 23 px and `.pane-body` clips it.
  - `.tl-bar { flex: 0 0 40% }` with `.tl-n` 3ch and `.tl-d` 7ch fixed: in a 120 px pane the
    preview gets nothing (it has the ellipsis, and now a title).
  - `.files-tree { flex: 0 0 40% }`: 40 % of a small pane is a 45 px tree.
  - `.paused-marker` ("⏸ paused · filter active, Esc", absolute, bottom right) is about 190 px
    of text: in a pane narrower than that it runs out of the left side of the leaf.
- **`nowrap` without `overflow`:** `.find-count` (short, has `min-width`), `.tl-row` (its
  preview child has the ellipsis), `.sys-row > .dim` (short), `.search-hits td` (table
  grows; body scrolls), `.sessions-actions` (same), `.files-file`, `.file-version` (list
  scrolls). None clips a control. `.strip` does (reported).
- **Three probable slips in shell.css, reported, not touched (the strip's):**
  1. Lines 183–192: the selector list `.strip-question + .strip-notice, .strip-question +
     .strip-where, .strip-notice + /* the window's lock … */ .strip-lock { font: inherit;
     background: none; border: none; … }`. A comment sits in the middle of a selector list,
     which reads as if two rules were merged: the declarations are a button reset meant for
     `.strip-lock`, but as written they apply to a notice or a place that follows the
     question, and to a lock only when it follows a notice. A lock anywhere else is an
     unstyled native button; and the `margin-left` the first two selectors were probably
     meant to reset is gone.
  2. `.strip-where` is declared twice in a row (`margin-left: 12px`, then `margin-left:
     auto`): the first never applies.
  3. `.board`, `.leaf`, `.shell`, `.sessions-actions` are each declared in two places.

---

## 5. Signals

- **Colour as the only signal.**
  - *State* (strip, Home): icon + word + colour (`◐ WORKING`, `✓ YOUR TURN`, `⚠ NEEDS
    APPROVAL`, `▣ NEEDS INPUT`, `○ NOT RUNNING` / `ENDED`). Good.
  - *Pass / fail:* `N ✓`, `N ✗`, "✓ done", "✗ failed". Good.
  - *Added / removed:* counts are `+N` / `−N`; unified diff lines carry `+` after the gutter.
    Side-by-side diffs (`.sd.add` / `.sd.del`) are **colour and position only** (old left,
    new right), and the two backgrounds are 1.07:1 (light) and 1.15:1 (dark) apart in
    lightness: with a red–green deficiency a changed line is told from context only by its
    faint tint (1.13–1.30 from the panel).
  - *Colour only:* the 2 px left edge of an entry (running blue, failed red, quiet amber:
    `.call`, `.diff-block`, `.run-block`, `.task-block`, `.recap-card`, `.error-block`),
    mostly doubled by a word in the row; a pane's edge (`.edge-recent` accent, `.edge-alert`
    red, which also pulses three times); `.todo .prio` (purple); the timeline's segments
    (colour only, with a legend of 8 px keys); the day view (five steps of one hue, with a
    `title` per day); `.git-row` status letters (amber against dim).
- **Red / green for colour-blind eyes.** Dark: `--state-yours` `#3DD68C` against
  `--state-approval` `#FF5C5C` differ 1.61:1 in luminance: the green is clearly lighter,
  which survives a red–green deficiency. **Light: `#177C4A` against `#D02B2B` is 1.01:1**:
  the same lightness, differing only in hue, which is exactly what protanopia and
  deuteranopia lose. Everywhere I found the pair it comes with a glyph or a word (✓ / ✗,
  + / −), except the left edges and `.bar-done` against `.bar-bad`. Proposal 9.
- **Animation.** One: `edge-pulse` (0.5 s × 3 on an alarm). `theme.css` has
  `@media (prefers-reduced-motion: reduce) { * { animation: none !important; transition:
  none !important } }`, which covers it; the red edge stays without the pulse. No
  `transition` anywhere, no smooth scrolling (`scrollIntoView` is called without
  `behavior`). The games' canvases animate when played. Nothing missing.
- **`prefers-color-scheme`.** Read in script (`theme.ts`, `matchMedia`) and followed live while
  the setting is "system". There is no CSS fallback: `:root` is dark until the script has
  run, so a light-theme user gets dark for the first frame. A `@media (prefers-color-scheme:
  light)` copy of the light block would remove it at the price of a third copy of the
  palette; not done.
- **`color-scheme`.** Set: `dark` on `:root`, `light` under `[data-theme="light"]`. Native
  controls and scrollbars follow. Nothing missing. The page pane's iframe has `background:
  #fff` and a user pane's iframe `transparent`: with `color-scheme: dark` on the parent and
  none in the framed page, a transparent iframe is given an opaque white backdrop by the
  browser when the schemes differ; a user pane that expects to see the panel through itself
  may get white. Check in the app with a user pane in the dark theme.

---

## 6. Consistency

- **Sub-headers inside a pane**, five ways: `.turn-bar` (2 px accent rule above, `--panel-2`
  band), `.turn-head` (2 px accent rule below, band), `.error-group` (2 px `--border` rule
  above, band), `.git-sub` / `.sys-sub` / `.ctx-section` (`margin-top: 8px` and a `<strong>`,
  no band), `.todo-head` / `.tests-head` / `.tasks-summary` (margin below only),
  `.home-block h2` (muted, 600). Proposal 6.
- **Empty states:** always `.dim` text, but as a `div`, a `span` or with a hook class
  (`.pane-empty`, `.todo-empty`, `.tasks-empty`: none has a rule). Wording varies ("none",
  "none yet", "nothing loaded yet", "no … yet", "no problems so far"). Position: top left in
  every pane. Consistent enough; the wording is the owner's.
- **Counts and timestamps:** timestamps are `.dim` everywhere. Counts are plain in titles,
  `(N)` inside `<strong>` in git, `N ✓` coloured in tests.
- **Buttons, four looks:** strip (4 px radius, transparent, `--border`); `.screen` and
  `.pane-tools` (3 px, `--panel-2` fill, `--border`); `.history-note` (no edge, amber tint,
  full width); and **native, unstyled** (Home's cards' actions, page bar, find arrows, replay
  controls, `.pane-failed`'s button, `.sessions-actions` outside a screen). Proposal 1.
- **Inputs, three looks:** `.screen input` / `.menu-filter` / `.page-bar input` (`--panel-2`,
  3 px radius); `.filter-box` (`--panel-2`, accent edge, no radius, no padding);
  native (Home's search, `.pin-pop`, `.replay-turn`). `.plot-full select` has no radius,
  `.pane-zoom-pick` has 3 px.
- **Tables:** `.cost-full`, `.history-table`: `padding: 0 8px 0 0`; `.sessions-table`,
  `.keys-editor`: `1px 8px 1px 0`; `.help-keys`: `2px 8px 2px 0`; `.search-hits`:
  `1px 10px 1px 0`. Header cells are muted in cost, history and screens; `.help-keys th` is
  not. Row hover exists only on `.sessions-table`.
- **Selected, three ways:** entries in panes (`--selected` + 3 px accent bar); `.menu-items
  li.selected` (`--panel-2` + 1 px accent outline); `.search-hits tr.selected` (`--panel-2`
  only, 1.08–1.13 from the panel: the weakest in the board); `.agent.selected` has both
  the shared bar and its own 2 px accent left edge; `.files-file.at` (1 px accent outline);
  `.day.picked` (2 px `--fg` outline).
- **Links:** `a { color: var(--accent) }`, underlined by default; `.page-bar a` and
  `.help-toc a` remove the underline (the help's are `--fg`: links that look like text).
- **Separation:** panes by a 3 px left edge on a slightly lighter panel; screens and menus
  by a 1 px edge and a shadow; fields by fill and edge; rows by nothing. The shadows are
  `rgb(0 0 0 / 40%)` in both themes (heavy on the light one: a guess without seeing it).
- **The accent means six things** (29 uses): links, focus, selection bar, a pane touched
  recently, the turn rules, `.web-block`'s edge, `.message.slash`'s edge, the unread dot,
  notices in the strip, the new-messages divider, command counts (`.c-cmd`), the timeline's
  bash segments, the search hit's mark, the filter box's edge, the sparkline's stroke.
  Proposal 7.

---

# Part 2: what was fixed (seven commits on the worktree's branch, on top of `def721c`)

| commit | what is true now | numbers |
|---|---|---|
| `7ef8989` | coloured text on a selected row and the hint in an empty field reach 4.5:1 | six pairs 3.83–4.15 → 4.55–4.61; placeholder 2.07 / 4.07 (light), 3.52 (dark, Chromium) → 4.62 / 4.59 |
| `f881e63` | the edge of a field reaches 3:1 on every surface | `--border-control`: dark 1.44 / 1.33 / 1.24 → 3.53 / 3.26 / 3.03; light 1.31 / 1.41 / 1.24 → 3.20 / 3.43 / 3.02 (bg / panel / panel-2) |
| `c076ea2` | keyboard focus is a 2 px accent ring on every control | accent: dark 9.06 / 8.37 / 7.76 / 5.87; light 4.81 / 5.16 / 4.56 / 4.08 (bg / panel / panel-2 / selected) |
| `2699ea1` | a disabled control in a screen looks disabled | was identical to a live one (13.32 / 15.72); now `--fg-dim` 4.59 / 4.62 |
| `55d9e73` | five kinds of small button take clicks on ≥ 24 × 24 px | 18–23 px → 24 px area; boxes unchanged |
| `b6a67ee` | columns of figures and ticking counters use tabular figures | 9 selectors; Inter's `tnum` verified in the bundled file |
| `544e0ad` | a line cut with an ellipsis has the whole of it as its title | 4 rows: `.turn-line`, `.turn-head`, `.tl-p`, `.git-row` |

Checks: `app/src/lib/theme.css.test.ts` (new; reads both style sheets as text; 9 tests),
`app/src/lib/TurnBar.test.tsx` (new), and one test added to each of `turns.test.tsx`,
`timeline.test.tsx`, `git.test.tsx`. Already right, nothing to fix: `color-scheme`, the
`prefers-reduced-motion` guard, hard-coded colours equal to a token (there are none).

## Left as they are, and why

1. **The flash (2.14–4.46).** It lasts 1.5 s and marks where a selection landed; `--fg`
   passes on it throughout. Bringing coloured text to 4.5 means a tint of about 10 %
   (computed: dark working 4.58, light approval 4.52 on a panel), which is a different,
   much quieter flash: the owner's call (proposal 2).
2. **Coloured text inside a find match (3.19–4.31).** 9.9a chose "the text keeping its
   colour". No yellow reaches 4.5 against both the dark theme's blue and red, or the light
   theme's four mid-tones; the fix is `mark.match { color: var(--fg) }`, which reverses that
   choice (proposal 2).
3. **Home's waiting card (4.22–4.29).** A tint of 10 % instead of 15 % passes (dark approval
   4.74; light approval 4.52, input 4.60) but the card "stands out" less (1.36 → 1.22 from
   the panel in the dark theme): the owner's call (proposal 2).
4. **Day view squares, the progress bar's track, the timeline's waiting segment
   (1.08–1.62).** Graphics, not controls; the fix is a different fill (`--border` instead of
   `--panel-2`), which changes how three panes look (proposal 9).
5. **`--selected` itself.** Moving it until the old text colours passed would have left it
   1.01:1 from `--panel-2` (light) and 1.12:1 (dark); the owner already found the selection
   hard to see (shell.css, the comment of 2026-12-01).
6. **Buttons' edges (1.24–1.44).** A button has a label; WCAG asks nothing of its edge.
7. **Text buttons 21 px high in table rows; the strip's × and buttons; the day squares.**
   Section 4.
8. **Everything under `.strip`.** Another change owns it.

---

# Part 3: ten proposals for the owner (not built)

Each is yes or no on its own. Numbers are computed; looks are not seen.

1. **One look for every control.** Give the native ones the rule the screens already have.
   Before: `.home-block input`, `.home-actions button`, `.page-bar button`, `.find-step`,
   `.replay-controls button, select, input`, `.pin-pop input`, `.pane-failed button` have
   `font: inherit` at most. After: add them to `.screen button, .screen select, .screen
   input { background: var(--panel-2); color: var(--fg); border: 1px solid var(--border);
   border-radius: 3px }` (fields with `--border-control`), and give `.filter-box`
   `border-radius: 3px; padding: 1px 6px` like `.page-bar input`.
2. **Tints that keep coloured text readable.** `.flash`: `color-mix(… var(--accent) 30% …)` →
   `10%` plus the existing 1 px accent outline (which then carries the signal).
   `.home-card.waiting`: `15%` → `10%`. `mark.match`: `color: inherit` → `color: var(--fg)`
   (the underline in `--state-input` stays). Removes all 32 remaining text failures (15 flash, 14 find match, 3 waiting card).
3. **The delete confirmation is the danger colour.** `.sessions-confirm { border: 1px solid
   var(--state-error, var(--accent)) }` → `var(--find-danger)`. (`--state-error` never
   existed.)
4. **A tighter type scale.** Small text: `0.8em`, `0.85em`, `0.9em`, `11px` → one
   `--fs-small: 0.85em` (11 px; 10.2 compact), used by `.trend`, `.who`, `.new-divider`,
   `.tl-legend`, `.pane-tools button`. Strip: `0.45`, `0.5`, `0.55`, `0.6` → `0.5` and `0.6`.
   Headings: `1.3em` / `1.05em` / `1.4em` / `1.6em` / `22px` → `1.25em` and `1.6em`. And
   bundle `@fontsource/jetbrains-mono/600.css` so bold monospace is a real weight.
5. **One radius.** `2px`, `3px`, `4px`, `6px` → `--radius: 4px` for controls, cards and
   pop-ups (the strip already uses 4), `2px` kept for `mark` and `.day`.
6. **One sub-header inside panes.** `.turn-bar`, `.turn-head`, `.error-group`, `.git-sub`,
   `.sys-sub`, `.ctx-section > strong`, `.todo-head`, `.tests-head`, `.tasks-summary`: all
   `padding: 2px 6px; background: var(--panel-2); border-top: 1px solid var(--border)`, the
   text in `--fg-muted` with the number in `--fg`. Before: five different treatments, two
   with a 2 px accent rule.
7. **The accent only for "here" and "press this".** Keep: links, focus ring, selection bar,
   focused pane, unread dot, find's current match. Change: `.turn-bar` / `.turn-head` rule
   `2px solid var(--accent)` → `1px solid var(--border-control)` and their `strong` →
   `var(--fg)`; `.web-block` and `.message.slash` left edge → `var(--border)`;
   `.pane.edge-recent` stays (it is "here, something changed"). 29 uses → about 18.
8. **Figures on the right.** `.sessions-table`, `.history-table`, `.search-hits`: `td` holding
   a count, a cost or a duration `text-align: right` (they are tabular now, so they would
   line up digit under digit); header cells the same. Needs a class on those cells.
9. **Empty tracks and red/green in the light theme.** `.bar`, `.day`, `.tl-wait`: `background:
   var(--panel-2)` → `var(--border)` (1.08 / 1.13 → 1.33 / 1.41 against the panel: still
   quiet, now visible). And make the light theme's green lighter than its red, so the pair
   survives red–green colour blindness: `--state-yours` light `#177C4A` → about `#1A8552`
   is not possible at 4.5:1 on `--panel-2` (it is already at 4.61), so instead darken the
   red: `--state-approval` light `#D02B2B` → `#B81F1F` (6.45:1 on white, 5.70 on `--panel-2`; 1.23:1 from the
   green instead of 1.01).
10. **Thin scrollbars and one grey fewer.** `.vlist, .screen-body, .menu-items, .help-toc,
    .help-text, .home { scrollbar-width: thin; scrollbar-color: var(--border-control)
    transparent }` (matters most on Windows and Linux, where a 17 px bar sits in a 120 px
    pane). And `--state-idle: var(--fg-dim)` (`#838892` → `#818996`; `#696E78` → `#656D78`):
    two points of difference nobody can see, one token fewer to keep at 4.5:1.

**Which first, if I could see the screen:** 1, because unstyled native controls next to the
tokened ones are the most visible inconsistency in a dark webview and it is all existing
rules; then 6 and 7 together, since the five kinds of sub-header and the accent's many jobs
are what makes a dense board feel noisy; then 2, which closes every remaining contrast
failure in text.
