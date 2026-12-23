# Phase 7: the tour and Spanish

> **Live plan** (2026-12-10), architecture level. Rules: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). Notes: [owner-notes.md](owner-notes.md) 27 and 28. Built last,
> once the screens are settled (the owner, 2026-12-08: "once the screens settle, around
> v1"). **First step: ask the advisor to expand this file into steps of the template**,
> commit the expansion, then start. The tour comes before Spanish (the owner).

## 7.1 A tour on first launch (note 27)

**Decided (2026-12-10):**
1. **A board-level overlay**, `app/src/shell/Tour.tsx`: the board darkened except one
   element (four dark `div`s around the target's bounding box, recomputed on resize; no
   library), a card next to it with a title, two sentences, "Next", "Back", "Skip the
   tour", and "3 of 8". The steps are a list in `app/src/shell/tour-steps.ts`: `{ target:
   string (a CSS selector), title, text }`; a step whose target is not on screen is
   skipped. Steps: the strip's state word; the tabs row and Home; a pane's title row
   (focus, zoom by double-click); the selection (click an entry); the paused words in the
   strip (the linked board); the pane menu (`Ctrl+p`); Settings (`,`) and Help (`?`); the
   menu bar icon (text only, no target: "in the menu bar, the dot is Claude's state").
2. **When:** at the first start after install: the setting `tour.done` (bool) is absent and
   the board has drawn its layout (`layoutWait` false) and a session or Home is shown;
   never in a browser tab opened by `ccboard pane dev`. Skip or the last step sets
   `tour.done: true`. **Help → Tour** (menu item sending `#screen/tour`? no: `#key/tour`,
   a board key without a default binding; *verify first* that `DEFAULT_KEYS` allows
   `key: ""`; else `#tour` added to `hash.ts`'s grammar as a kind of its own) starts it
   again.
3. **Keys during the tour:** Escape skips, Enter and → next, ← back. The board's own keys
   are off while the overlay shows (the overlay's `keydown` stops propagation).
4. **Text** is written in `tour-steps.ts` in English; 7.2 moves it through `t()`.

**Files:** `Tour.tsx`, `tour-steps.ts`, `Tour.test.tsx`, `Board.tsx` or `Shell.tsx`
(mount), `ui.ts` (`tour: number | null`, the step), `Screens.tsx` (nothing), `hash.ts`,
`menu-actions.json`, `menu.rs` (Help → Tour), SPEC 3.1 (first run: step 1 gains "and a
short tour, skippable, again from Help → Tour"), 12 (`tour.done`), help 40-screens (the
menu) and 10-start (one sentence), CHANGELOG ("A short tour at the first start; Help →
Tour shows it again").

**Tests:** `Tour.test.tsx`: with `tour.done` absent and the layout drawn the overlay shows
step 1; Next reaches the last and sets the setting; Skip sets it; a step whose target is
missing is skipped; `#key/tour` (or `#tour`) shows it with the setting set.

## 7.2 Spanish, and everything ready for other languages (note 28)

**Where the user-visible text is (2026-12-10):** the board's JSX (`app/src/shell/*.tsx`,
`app/src/panes/*/*.tsx`, `app/src/layout/*.tsx`, `app/src/lib/*.tsx`), `aria-label` and
`title` attributes, `notify(...)` toasts, the pane manifests' `title`, `DEFAULT_KEYS`'s
`what`, the help (`docs/help/*.md`, bundled by `Help.tsx` with `import.meta.glob`), the
desktop menu (`app/src-tauri/src/menu.rs`, `tray.rs`, `hook_menu.rs` dialogs), the
notifications (`crates/core/src/protocol/notify.rs`: about 15 strings), the tray words
(`tray.rs` `word`, `glance`). The CLI stays English (not in the owner's list).

**Decided (2026-12-10):**
1. **One setting** `language`: `"system" | "en" | "es"` (default `system`: the browser's
   `navigator.language` on the board; the app reads the setting from SQLite for its menu
   and the core's notifications, else the system locale through `sys-locale`? **No new
   crate:** the app passes the webview's language? Simplest: the hub reads `language` from
   the settings; `system` means English in Rust (the menu and notifications), and the
   board's language follows the browser; **ask the owner** when expanding whether that
   asymmetry is acceptable for v1 or the app must read the macOS locale (which needs
   `sys-locale` or an `NSLocale` call through Tauri; a Decisions line either way).
2. **The board:** `app/src/i18n/index.ts` with `t(key: string, vars?: Record<string, string
   | number>): string` over `en.ts` and `es.ts` (flat objects, keys as `strip.paused`,
   `home.running`; `{name}` placeholders); `useT()` re-renders on the setting; plural by
   two keys (`.one`, `.other`). Every JSX string, `aria-label`, `title`, toast, key `what`
   and manifest title goes through `t`. **A test** `i18n.test.ts`: every key of `en` is in
   `es` and the reverse; no `{var}` missing on either side; and a scan test that greps the
   source files for JSX text nodes with letters outside `t(` calls (allow-list for `ccboard`,
   `×`, `📌` and symbols) so a new English string fails the test.
3. **The help:** `docs/help/es/*.md`, the same file names; `Help.tsx` globs both and picks
   the language's, falling back page by page to English with a line "(this page is in
   English until translated)". `scripts/check-links.mjs` checks the Spanish pages too (it
   walks every `.md`). The `{key:<id>}` and `{keys-table}` placeholders work the same.
4. **Rust:** `crates/core/src/i18n.rs`: `pub fn t(lang: Lang, key: Key) -> &'static str`
   with `enum Lang { En, Es }` and an `enum Key` per notification string (compile-time
   completeness: a `match` per language, so a missing translation does not compile); the
   notifier takes `Lang` from the hub (the `language` setting, read on each `SettingsPut`
   and at start). The app: `menu.rs` builds labels through the same `t` (the core's, since
   the app depends on the core) and **rebuilds the menu** when the setting changes
   (`Shell::language(&self, lang)` callback like `recording`); `tray.rs` words and the
   glance the same.
5. **Spanish text** is written by the executing session from the English, plain and short;
   the owner reads Spanish and checks it (TODO "Owner checks": "the Spanish board, every
   screen once").
6. **SPEC** 12 (`language`), 3.6 Settings ("language"), 9.4? no; a new short section or a
   paragraph in 9.1 "Every string the user sees goes through `t()`; the help has one folder
   per language"; help 40-screens Settings; CHANGELOG ("ccboard speaks Spanish: Settings →
   Language; the help too"); DECISIONS (the design above, dated).

**Files:** `app/src/i18n/*`, every `.tsx` with text (the scan test lists them), `Help.tsx`,
`docs/help/es/*.md` (nine files), `crates/core/src/i18n.rs`, `protocol/notify.rs`,
`hub.rs`, `shell.rs`, `app/src-tauri/src/menu.rs`, `tray.rs`, `hook_menu.rs`,
`Screens.tsx` (Settings → Language), SPEC, CHANGELOG, DECISIONS.

**Order of commits (to expand):** (a) `i18n` module with `en` only and the scan test, the
board's strings moved (several commits by folder: shell, panes, lib and layout); (b) the
core's `i18n.rs` and the notifier; (c) the app's menu and tray; (d) `es` for the board; (e)
`es` for the core and the app; (f) the help in Spanish; (g) Settings → Language and the
`system` default. The owner's check after (g).
