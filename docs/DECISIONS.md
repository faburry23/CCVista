# Decisions log

> **Live, append-only.** PLAN.md section 18 until 2026-12-07. One line per decision the spec
> did not make: date, step, decision, why. Add at the end; never rewrite an old line (a later
> line overrides it). "Decisions 1.5" in code and docs means the line(s) for step 1.5.


One line per decision the plan did not make: date, step, decision, why.

- 2026-11-26 · plan · Rust + Tauri + React chosen. One board for the window, a browser
  tab and other devices; the core compiles into the shell; 10–15 MB installed. Not to
  be reopened.
- 2026-11-26 · plan · One transport only (WebSocket to a local server), also inside the
  desktop app. The board is the same page everywhere and can be debugged in Chrome.
- 2026-11-26 · plan · The terminal is never embedded. The app attaches to a session by
  reading files.
- 2026-11-28 · plan · User panes are in scope (phase 8), as sandboxed iframes over a
  `postMessage` bridge, with read-only SQL (`ccboard query`, step 1.11) as the data path
  for scripts and panes alike. An MCP server over the same read-only queries is "later".
- 2026-11-28 · 0.1 · `cargo deny` runs with the core as the only root (`--manifest-path
  crates/core/Cargo.toml`): a workspace-wide ban on `axum` would also forbid it in `ccboard-serve`.
- 2026-11-28 · 0.1 · `app/src-tauri` (`ccboard-app`) is a workspace member: one lockfile, one
  `target/`, and `make lint` covers it.
- 2026-11-28 · 0.1 · Board dev tools beyond section 4: `jsdom` (DOM for vitest and Testing
  Library), `typescript-eslint`, `@eslint/js`, `eslint-plugin-react-hooks` (eslint for TS and
  React). The template's `@tauri-apps/api` and opener plugin are removed: no Tauri IPC in the board.
- 2026-11-28 · 0.1 · Bundle id `com.felipeburry.ccboard` (pattern of section 17.1). `make
  measure` prints a placeholder until `ccboard measure` exists.
- 2026-11-28 · 0.3 · The markdown link check is `scripts/check-links.mjs` (Node, no new
  dependency): relative links and `#anchors` only; external links are not fetched, so lint
  stays offline.
- 2026-11-28 · 1.1 · A variant's own `kind` field (`Notice`, `ContextInfo`, `BackgroundStart`,
  `Finding`) is written `<variant>_kind` on the wire (`notice_kind`, ...): the event's `kind` is
  the variant name. Fields the reference has beyond Appendix A are kept; `FindingLevel` adds
  `Info`, which the reference's claims watcher uses. Timestamps stay strings (no date crate).
- 2026-11-28 · 1.2 · A `system`/`turn_duration` line becomes `Notice{kind:"turn_duration",
  text:"<ms>"}` (Appendix A has no event for it). Notice kinds keep the reference's names
  (`command`, `command_output`, `interrupt`, `compact_summary`, ...). An adapter panic is caught
  per line and counted as `adapter-error`. `serde_json` uses `preserve_order` so tool inputs
  keep the log's key order.
- 2026-11-28 · 1.3 · A `toolUseResult` that is a string or a list is kept whole in
  `ToolResult.data["value"]` (`data` is a map). Timestamps are parsed by a small ISO-8601
  function in the adapter (`time.rs`) instead of a date crate. `error_kind` is `ExitCode` for an
  `Exit code N` prefix, `Denied` for the two denial phrases, `BadCall` for `<tool_use_error>`,
  else `Other`.
- 2026-11-28 · 1.4 · The hook's carry-over text is recognised by "Open to-dos carried over by
  ccboard" (what step 1.10's hook will print) and by the previous tool's wording, for imported
  archives. `ContextInfo.text` holds the model id for `Model`; the names are in `items`.
- 2026-11-28 · 1.5 · Pointer files are `<app dir>/sessions/<id>.json` (`transcript_path`, `cwd`,
  `session_id`, `time`); `any` follows the newest pointer, else the newest log. A live file whose
  pid is dead means `not_running`; inference (7.2) applies only when no live file names the
  session. Replaced files are told apart by inode on Unix only. The follower is polled; callers
  wait on `follow::watch::Watch` (notify on the log folder, Claude's sessions folder and the app
  folder; 1 s polling when a folder cannot be watched). `ccboard measure` (section 15) and a
  hidden `ccboard follow` that prints counts arrive here because this step's measurement needs
  them; `measure --find` matches processes by program name, so `sh -c` wrappers and `cargo`
  are not counted. New dependencies from section 4: `notify` 7, `sysinfo` 0.37, `directories`,
  `clap`, `anyhow`.
- 2026-11-28 · 1.6 · Deltas are generic: `{slice, op: upsert|remove|set, key?, value}` (an
  entry by key, or the whole slice for small ones), so the board applies every slice the same
  way. The capped list slices (calls, diffs, findings, errors) keep the newest 5,000
  entries; tests, web, background, files, turns and timing are not capped (one entry per
  test run, fetch, task, file or turn; review STA-18). The calls slice keeps the first 3 and last 5
  output lines (the full output stays in the events). Versions are counts in the files slice;
  their content is rebuilt on demand by `state::versions` (the reference's way). The git slice
  runs only `rev-parse`, `status` (also for ahead/behind, instead of `rev-list`) and `log`, when
  the caller asks (`Git::refresh`). The follower applies the state and puts the deltas in its
  batches. New dependencies: `similar` 2, `regex` (not in section 4: the test-run and risk rules
  are regular expressions ported verbatim), `insta` (tests).
- 2026-11-28 · 1.7 · Watchers return `Finding` events (with turn, seq and time of the event they
  are about) instead of bare findings. `Finding.call_id` also holds a prompt's or an answer's
  uuid, as the reference's `ref` did. The `shlex` crate does not split `;|&<>()` the way the
  reference's `shlex.shlex(punctuation_chars=True)` does, so `watch/shell.rs` is a small port of
  that tokenizer instead (no dependency added). The secret rules live in `export/redact.rs`
  already, as in the reference; Rust's regex has no look-around, so the long-token rule is a
  hand-written scan.
- 2026-11-28 · 1.8 · Search covers commands, changed file paths, prompts, answers and notes (the
  five FTS tables of 7.5); tool output is not indexed (the reference's grep left it out by
  default too). Approvals are a table in the database instead of the reference's jsonl file.
  Statistics group by the UTC day: the standard library has no time zones and the plan lists
  no date crate. The recorder takes a per-session lock file with the standard library's
  `File::try_lock` (no `filelock`-style crate), re-indexes the archive when it takes over, and
  writes rows after every poll that archived lines. `rusqlite` 0.37 with `bundled` (FTS5 is
  compiled in; there is no separate `fts5` feature).
- 2026-11-28 · 1.9 · Export times are UTC (no time-zone crate); the reference's output was
  made with `TZ=UTC` for the comparison. The HTML export renders Markdown with `pulldown-cmark`
  (new dependency: the reference used markdown-it; raw HTML is shown as text) and has no
  syntax colours (the reference used Pygments). The JSON export uses this app's event model.
  The differences are listed in `docs/EXPORT.md`.
- 2026-11-28 · 1.10 · `status` uses the live file, else PLAN 7.2's inference from the last 64 KB,
  and says so (`inferred` in `--json`). The hook copies the previous session's notes to the new
  one in the database on a fresh start or `/clear` (the reference copied a notes file); only
  `--carry-over` prints anything. `init` registers the absolute path of the running binary
  (hooks may not have the user's PATH) and keeps every existing setting and hook. `grep --in`
  takes commands, files, prompts, answers, notes. `import-ccview` reads `<claude dir>/ccview/`
  only after the user says yes (or `--yes`), copies without overwriting, and skips the previous
  tool's run-state layout files (`<time>-<pid>.json`).
- 2026-11-28 · 1.11 · The statement as written must itself be read-only (checked before it is
  wrapped), the connection is opened with SQLite's read-only flag, and the 5 s stop uses
  rusqlite's progress handler (feature `hooks`). `--params` values are bound as text.
  `docs/SCHEMA.md` is rewritten by `CCBOARD_UPDATE_EXPECTED=1 cargo test -p ccboard-core --test
  query`; the test also fails when a column has no comment.
- 2026-11-28 · 2.1 · Appendix B's "replies" got these fields: `notes{sub,text}`,
  `marks{sub,turns}`, `layouts{names}`, `layout{name,tree}`, `settings{values}`,
  `sessions{rows}`, `search{hits}`, `stats{rows}`, `export{session,format,name,content}`.
  `state.delta` is the slice's `{op, key?, value?}` from step 1.6. Both frame enums end in an
  `Unknown` variant so an unknown type is ignored, not an error.
- 2026-11-28 · 2.2 · The hub has no network: `connect()` gives a client id and a bounded queue of
  JSON text, `receive()` takes a frame, `tick()` polls; the server (2.3) moves text between
  sockets and queues. A new follower catches up before the first greeting, so a subscription
  always gets `session`, `snapshot` chunks, a snapshot of every slice, then live frames. Deltas
  of one tick are coalesced to the newest per (slice, key). A turn no longer in memory is read
  again from the log, from the offset where it starts (the follower remembers each turn's
  offset and line count since review B.7; before that, from line 1). `replay` answers "not yet" until step 3.6. The
  hub runs the recorder for each followed session when recording is on, and calls
  `Shell::set_tray` when a status changes. A client silent for 60 s is dropped by the
  hub. New dependency: `notify` is used directly for one shared wake channel (already in
  section 4).
- 2026-11-28 · 2.3 · The embedded board lives in `crates/serve/board/` (a placeholder page until
  phase 3 builds the board there). The token is 32 random bytes from `getrandom` (new
  dependency: the standard library has no random source). The server writes
  `<app dir>/server.json` (port, pid) while it runs so `ccboard audit` can name the port. The
  identity gate covers every route, health included, so a proxied request without a login
  learns nothing. Server tests use `tokio-tungstenite` and `futures-util` as dev-dependencies
  of `ccboard-serve` only.
- 2026-11-28 · 3.1 · The server embeds `app/dist` when the board was built, else the placeholder
  (`crates/serve/build.rs`, rust-embed's `interpolate-folder-path`). The board keeps keyed slices
  as `{byKey, order, rest}` using a table of where each Rust snapshot holds its entries
  (`app/src/store/slices.ts`); the errors slice now sends `set` (its counts change with every
  entry). `ccboard dump-frames` is hidden; a CLI test fails when `tests/fixtures/frames/mixed.json`
  is stale.
- 2026-11-28 · 3.2 · Pane-scope keys clash only within the panes that handle them (rule 1 reads
  "same scope" per pane); a key event is named like `Ctrl+n`, `Alt+ArrowLeft`, `Y`. The board's
  own UI state (layout, focus, zoom, filters, keys, theme) is a second small Zustand store
  (`store/ui.ts`). Fonts are bundled with `@fontsource/inter` and `@fontsource/jetbrains-mono`
  (new dependencies, OFL). Appendix C's colours do not all reach 4.5:1 (see TODO.md); the test
  lists the ones below and fails if that list changes.
- 2026-11-28 · 3.3 · Following lives in the leaf (`useFollowState`: the paused marker and the
  countdown), the divider in the pane (`useNewDivider`). Keys reach the focused pane as an event
  on its leaf (`usePaneKey`); `follow` goes to every leaf. A frame's counters are a small
  component (`Counters`) so they stay live. `VirtualList` draws every row when the list has no
  measured height (tests, hidden leaves). New dependency from section 4: `@tanstack/react-virtual`.
- 2026-11-28 · audit (3.2) · A leaf's edge is "recent" for 5 s after a delta or live events for
  the slices in its pane's manifest (snapshots and replay do not count), "alert" while the pane's
  optional `alert(state)` is true (commands: an approval prompt or a dangerous command running;
  questions: approval, input or an open question). The unread dot means data arrived since the
  pane was last focused or zoomed. A close with 4403 stops reconnecting (the token is stale).
- 2026-11-28 · audit (3.3) · A selection from another pane scrolls a full view to the turn's
  first entry (`useReveal`); the turn the pane selected itself does not move it. `[` and `]`
  send `select` like a click.
- 2026-11-28 · 3.4 · The to-dos sort (Appendix D "sort") gets the pane key `todo_sort`, default
  `o`: the reference's `s` is the board's `sessions` key here (rule 2 of 3.4).
- 2026-11-28 · audit (2.2) · The hub reads git for a session when its follower starts and after
  a batch with a tool result, at most every 2 s, never during replay or while nothing happens
  (the reference polled every 5 s; this keeps an idle board at 0 % CPU). A commit the user makes
  while Claude is idle shows after Claude's next tool result.
- 2026-11-28 · 3.5 · The notes pane saves through the shell's `BoardApi.send` (`notes_set`), the
  same object the shell gives every pane for copy and history; it never sees the transport. The
  shell asks for the notes and bookmarks when a session arrives. Ctrl+n works inside the editor
  (the board's keys skip text fields).
- 2026-11-28 · 3.5 · (Replaced by the owner's decision below.) The files pane first listed only
  the files Claude touched, without a preview.
- 2026-11-28 · 3.5 · New frames `file_history {sub, path, limit?}` → `file_history {sub, path,
  rows}` (store::search::history, the session's own changes left out) for the history pane, which
  asks through the shell's BoardApi like notes. A row does not open the diff yet: that needs the
  archived session (replay, step 3.6).
- 2026-11-28 · 3.6 · `replay {sub?, session, speed}` points the client's subscription (default
  `main`) at `<app dir>/archive/<session>.jsonl` through its own entry, so each client keeps its
  own pace; the tailer gives out the archived lines at their log times divided by `speed` (0 = at
  once); a replay is never recorded again. Subscribing again returns to the live session.
- 2026-11-28 · 3.7 · Parity (docs/PARITY.md): `all` is replaced by layout presets; `g` by a
  click; `c` (clear) is dropped (panes keep bounded histories); `q` is the desktop app's tray menu;
  `play` and its keys come with phase 5. End follows the focused pane, `f` every pane.
- 2026-11-28 · 3.5 · Owner: the files pane may read the project folder. New frames
  `project_files {sub}` → `project_files {sub, root, paths, truncated}` and `file_read {sub, path}`
  → `file {sub, path, content, note}` (core `project.rs`, port of the reference's `files.py`):
  read-only, inside the session's folder only (links followed and checked), 20,000 files and
  512 KB at most, no binaries. Section 11 and docs/SECURITY.md list it. This replaces the
  earlier "touched files only" line.
- 2026-11-28 · 3.2 · Owner: the text colours below 4.5:1 move to the nearest shade of the same
  hue that reaches it on every surface (Appendix C updated); the contrast test now requires all.
- 2026-11-28 · 3.2 · Owner: layouts follow 9.3's rule (`size` is the first child's share); nothing
  is imported from the previous tool's layouts, so they need no conversion.
- 2026-11-28 · 1.10 · Owner: a session may be named by the start of its id (the 8 characters
  `ccboard sessions` shows) wherever a command takes a session, when exactly one log starts so.
- 2026-11-28 · 4.1 · The desktop app has no project folder, so its window opens
  `/?token=<token>&follow=any`: the board subscribes with `any: true` (the newest live session);
  a browser tab from `ccboard serve` still follows the server's folder. The tray's Sessions item
  shows the window and sets `#sessions`, which opens that screen (no IPC). Recording switches at
  once through `Hub::set_recording` and is saved as the `recording` setting, which the app reads
  at start. Tray icons are coloured dots drawn by `scripts/tray-icons.py` (a ring when not
  running). The window-state and autostart plugins' files are listed in section 11 and
  docs/SECURITY.md.
- 2026-11-29 · owner · additions.md settles what the plan named without saying how
  (selection, zoom, notifications, history on demand, following, bookmarks, tiles, tasks'
  output); it binds like this plan. A click never zooms (3.2 "tap a tile" withdrawn). Other
  devices (7.1) are set aside.
- 2026-11-29 · 4.2 · Notifications are decided in the hub (`protocol/notify.rs`) and shown by
  the app's Shell; `ccboard serve` shows none. A notification is never sent for what the log
  held before the app started, nor during a replay. A danger finding about a call with no
  result yet is held: a permission prompt for that call sends the one approval notification
  ("· a dangerous command"); a call that runs without a prompt sends the finding when its
  result arrives. `notify.finding` covers danger and secret findings (additions.md 2.2's list);
  unverified claims send none (owner, additions.md 9.5). The app skips a notification
  while its window is visible, focused and not minimised. A click brings the app to the front
  (macOS); the Dock's reopen shows a window hidden in the tray. The window's address carries
  `app=1`: links (web pane, Markdown in messages) and exports then go through the `shell` frame
  to the system browser and a save dialog, since the webview opens neither. The save dialog is
  not waited for (the hub's thread must not wait on the main thread), so the board shows
  "saving <name>: choose where", not where it was saved. Markdown links in messages now open
  outside the board in a browser tab too (before, a click replaced the board).
- 2026-11-29 · additions 6 · Owner: the reference's pane menu (`ctrl+p`) and close pane
  (`ctrl+w`) come back; the line in additions.md that dropped them was written without asking.
  Built as `shell/PaneMenu.tsx` over the board with the reference's actions and texts; the
  tree operations are in `layout/tree.ts`. The last pane cannot be closed (the board has no
  quit); a notice points to the menu. Saved layouts load through `layout_get` and are applied
  when the frame arrives (`ui.pendingLayout`); presets apply at once. Before this, no control
  on the board reached the presets or the saved layouts, although PARITY.md said they replaced
  `all`; corrected there. Keyboard resize (`ctrl+alt+arrows`) is left for the owner.

---
- 2026-11-29 · additions 9.1 · Owner: list panes (commands, diffs, messages, turns, errors,
  tests, web, recap, timeline, tasks, todos, files, history) show their full view at every
  size and have no tile (`tile: false` in the manifest); in a 4 × 3 layout every leaf was a
  tile and no keys or scrolling worked. State panes keep their tile. `lib/tileTurn.tsx` and the
  list panes' tiles are gone; additions 1.4 now applies to no pane.
- 2026-11-29 · additions 9.2 · The `calls` and `diffs` slices keep the newest 5,000 entries
  (`MAX_ENTRIES`), and the list panes show all of them; history on demand stays in messages
  only, where the event ring is much smaller. Their snapshot and `remove` deltas carry
  `dropped`; commands and diffs then say "N older entries not shown (the export has
  everything)", and a jump to an older turn says so and leaves the pane where it is. A
  session needs more than 5,000 commands or file changes to lose any.
- 2026-11-29 · additions 9.3 · `Ctrl+Alt+arrows` resize the focused pane by 5 % (the
  reference's `action_resize`): the nearest split above it on that axis moves, kept between
  0.1 and 0.9 and, since review B.5, never below the 120 × 80 px a divider drag keeps; Right and Down grow it, Left and Up shrink it.
  Ignored while zoomed. Fixed keys, like `Alt+arrows`.
- 2026-11-29 · additions 9.5 · Owner: unverified claims do not notify and there is no
  `notify.claim` setting: claims are frequent and not urgent; a banner each time would drown
  the useful ones. They stay in the errors pane and colour its edge.
- 2026-11-30 · 4.3 · The web pane's view id is `page` ("Web page"): `web` is already the
  WebFetch/WebSearch pane. In the desktop app the page is a child webview (Tauri feature
  `unstable`, `Window::add_child`) driven through the `shell` frame's `page` action (show with
  the leaf's rectangle, hide under a menu or screen, close when hidden or gone, back, reload,
  close_all on every new connection), so the board still uses no Tauri IPC; its label is
  `page-<id>`, no capability names it and its pages are remote, so it gets no IPC. In a browser
  tab the page is an iframe (`allow-scripts allow-same-origin`, which is safe only because the
  board's own origin is refused as an address; with `allow-popups` for a page's links that
  open a new tab, `allow-forms` for its search boxes and forms, `allow-presentation` for
  its video in full screen; and no top navigation, so it cannot replace the board; review
  DOC-18). The address is kept in the leaf's `args`
  (PaneProps gained `args` and `setArgs`), so it is saved with the layout. Back in a browser
  tab steps through the addresses typed (a framed page's history is out of reach).
- 2026-11-30 · 5.1 · The games are two panes, `runner` and `snake` (`panes/games/`), with
  their rules in pure `engine.ts` files and drawing on a canvas. The runner keeps the
  reference's 15 steps a second (positions in cells, the same constants); the loop runs on
  `requestAnimationFrame` through `useActiveLoop` and steps the rules at that fixed rate. While
  a game has the focus every key stays in it except Escape, Tab and anything with Ctrl, Alt or
  Cmd (focus moves, the pane menu). Best scores: settings `games.runner.best`,
  `games.snake.best` (the database is open with recording off too, review B.2).
- 2026-11-30 · 5.2 · The plot pane's series: output tokens per turn (`cost.per_turn`), cost and
  duration per turn (`turns`), and context size, which the slices keep only as the current
  value, so the pane samples it per turn while the board is open and says so. The pick is kept
  in the leaf's args. Checked in Chrome on the mixed fixture: the chart draws with axes and the
  hover legend; the runner game held 60 fps (worst frame 18 ms) in the same board.
- 2026-11-30 · 6.1 · Owner: the `toml` crate (1.x, no network) reads `<app dir>/rules.toml`.
  `[[rule]]` tables: `name`, `level` (danger by default, or caution), `reason` (optional), and
  either `pattern` (a regex on the raw command) or `command` + `flags` (the program, every flag
  among its arguments); unknown fields are refused. Followers share one copy, re-read when the
  file's time or size changes (a stat per batch with a command). At the same level a built-in
  rule wins. A file that cannot be used gives no user rules and one message: the errors slice's
  `rules` field (shown like the drift entry) and a warning on stderr from `ccboard serve`. The
  archive's indexer keeps the built-in rules only.
- 2026-11-30 · 6.2 · Owner: ureq 3 with rustls (no default features), in `ccboard-serve` only.
  The hub reads the `webhook_url` setting (http or https; set in the settings screen) and hands
  each notification event to the Shell's new `alert` method, before the `notify.*` settings
  (those turn off the system notifications only). The server wraps the host's Shell in
  `WebhookShell`, which posts from one background thread (5 s each, 64 queued at most, a full
  queue drops) so the hub never waits on the network. `state` is the state the event means
  (needs_approval, needs_input, your_turn), and for a finding Claude's current state; `kind` is
  `danger` or `secret` for a finding, else null.
- 2026-11-30 · 8.1 · User panes: `core/panes.rs` installs a folder as a copy under
  `<app dir>/panes/<id>/` (20 MB at most, no hidden files or links) and keeps what the user
  accepted in `ccboard-install.json` beside it (only what the manifest asked for). The server
  serves `/panes/<id>/<path>` with `default-src 'none'; script-src 'self' 'unsafe-inline';
  style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src
  <accepted or 'none'>; form-action 'none'; base-uri 'none'; frame-ancestors 'self'`. One
  iframe per pane for both sizes (told its `mode`), `sandbox="allow-scripts"`. The bridge
  (docs/USER_PANES.md) sends a slice's whole current value whenever it changes rather than
  snapshot-then-deltas: simpler for a pane author, and slices are small apart from the
  capped lists. `query` goes to a new `query` frame the hub answers only for a pane whose
  install accepted the database (checked on the board too). A pane's settings are one value
  under `pane:<id>`, 64 KB at most (checked on the board and the server). Checked in Chrome:
  a test pane installed with `ccboard panes install` showed live counts in full and tile mode
  (the iframe kept across the switch), and its `fetch` to example.com was blocked.
- 2026-11-30 · 8.2 · `sdk/pane-sdk` is its own pnpm package (its own lockfile; `make test` and
  `make lint` run it), plain TypeScript with no runtime dependencies, built by `tsc` into one
  ES module a pane copies into its folder (a pane may load only its own files). `render(pane,
  {tile, full}, root)` is plain DOM; React users render from those functions. `ccboard pane
  dev <folder>` (alias of `ccboard panes dev`) starts the server, serves that folder as the
  pane (what it asks for allowed), opens the board with `?pane=<id>` (that pane alone; the
  saved layout is neither read nor overwritten), and polls the folder every 0.4 s: a change
  sends `pane_reload` to every board. Pane files carry `Access-Control-Allow-Origin: *`: a
  sandboxed page has an opaque origin, so its module scripts are cross-origin requests and
  load only with it (the files are the pane's own code). The tutorial's three files are the
  SDK's test files; a test checks the document holds them word for word and runs them.
  Checked in Chrome: `ccboard pane dev` on the tutorial showed the bars per turn, and
  changing the letter in main.js reloaded the pane with the new counts.
- 2026-11-30 · 8.3 · `examples/panes/`: letter-count (the tutorial's files; a test keeps them
  equal), letter-count-sql (the same count with `query` on the `answers` table), clock (an
  active pane that logs its lifecycle and runs its timer only while visible) and plot (id
  `plot-user`: `plot` is the built-in's), drawn as SVG since a pane loads only its own files.
  The SDK is not committed into them: `make examples` builds it and copies it in
  (`pane-sdk.js`, ignored by git). `render` now returns its stop function with `.redraw()`
  for data a pane gets itself (a `query` answer, a timer). The SDK's tests run all four
  against a fake board. Checked in Chrome: all four installed with `ccboard panes install`
  showed live data; the clock zoomed showed mode, visibility and focus changing.

- 2026-11-30 · review · The lead's review (`review.md`) comes before the next plan step while
  its section B has unticked items; `CLAUDE.md` says so. A test never depends on the clock or
  on a file's mtime (a retention test read a copied fixture's mtime and failed a day later).
- 2026-11-30 · phase 9 · Owner: phase 9, "the owner's features", added after using the built
  app: menu bar and help screen, attention (idle reminder, task finished, tray glance, quiet
  hours, loop detector), looking back (search that opens a replay at the turn, the prompt
  library as a search kind, approvals pane, the day heatmap, one-turn export), seeing the work
  (agents pane, open in editor, side-by-side diffs, copy board as text), health (drift shapes,
  config file). Budget alerts, the compaction warning and cost outliers are deferred: the
  owner is on a plan, cost is not a constraint. Rule 13 (help is part of the step) added.
- 2026-11-30 · phase 9 · `chrono` (default features: the machine's own offset through the OS,
  no time-zone database) is added to the core for two things the standard library cannot do:
  the user's local day (the heatmap; the stats stay as the CLI prints them, UTC, until someone
  asks) and the quiet-hours wall clock. Never `chrono-tz`: ccboard runs where the user sits
  and only ever needs that one zone. Every function that uses it takes the offset or the time
  as a parameter, so tests pass an explicit one and never read the machine's zone.
- 2026-11-30 · 9.1 · The menu bar acts through `location.hash` like the tray (no Tauri IPC in
  the board, section 4.1); the hash grammar is `#screen/x`, `#key/id`, `#layout/preset`,
  `#theme/x`, `#density/x`, and since 2026-12-01 `#menu/save_layout` and `#menu/load_layout`,
  which open the pane menu at that step: the saved layouts live in the database and the menu
  is built once, so the menu bar's "Saved layouts…" and "Save layout as…" go through the
  board's own list (owner, 2026-12-01). Alt+arrows at an edge of the board go on in reading
  order, around the board, so one arrow visits every pane; saving a layout under a taken
  name asks twice. Help is Markdown bundled at build time from `docs/help/`, so
  it works offline and the link checker covers it.
- 2026-11-30 · review B.1 · The debug log: `paths::debug_log` installs a `tracing` subscriber
  writing to `<app dir>/debug.log` (appended, no colours, debug level) when `CCBOARD_DEBUG=1`,
  first thing in `ccboard` and the desktop app. `ccboard hook` never opens it (it must stay
  silent and under 50 ms, and runs on every Claude Code event). A pane's error stays in the
  browser's console: sending error text from the board to the server would be a new path for
  session content. Log lines carry ids, paths, counts and error messages, never a frame's
  content, a command or a webhook URL past its host.
- 2026-11-30 · review B.3 · The errors slice is a keyed list capped at 5,000 like calls and
  findings (replaces the 3.1 line "the errors slice now sends `set`"): an entry is keyed by
  its number in the session (entries can share a log line), a new one is one `upsert`, and
  the slice no longer carries `counts` (they could not follow upserts; the board counts the
  entries it holds). `drift` and `rules` still change by `set`.
- 2026-11-30 · review B.4 · Retention runs in the hub: two minutes after its first tick, then
  every hour, while recording is on, `clean_archive` with the `archive_days` and
  `archive_max_mb` settings (PLAN 12's defaults when unset; 0 or less: no limit for that one).
  `Hub::clean_now` does the same at once; no frame yet. With recording off the archive is
  left alone.
- 2026-11-30 · owner · Progress notes (non-final `AssistantText`) belong in the messages pane
  only: the commands pane shows commands, nothing else (Appendix D's commands row amended;
  the reference showed them in both). Additions 1.3's link stays: selecting a command still
  reveals the note before it in messages. Review B.18.
- 2026-11-30 · 9.4 · `shell open_url` accepts an allow-list of editor schemes (`vscode`,
  `vscode-insiders`, `cursor`, `zed`, `jetbrains`) next to `http` and `https`, for "open in
  editor"; nothing else, ever.
- 2026-11-30 · review B.8 · The carry-over hook does not read only the last 1 MB, as the review
  suggested: the task tools (`TaskCreate`, `TaskUpdate`) build the list from every create and
  update, so a tail would lose items. `todo::last_in_log` finds, with two regex scans, the to-do
  tools' calls, the results for those call ids, whole lists (`newTodos`), carried-over text and
  the last line with a time, and feeds only those to an adapter, in log order. Same answer as
  a full reading (tested on every fixture); 6 ms for 20 MB.
- 2026-11-30 · review B.10 · The `shell` frame's `notify` action is gone (Appendix B and
  PROTOCOL.md amended): the board never sent it, and it let any client show any text as a
  notification, against the rule that notifications carry the state and the pane name only.
  Notifications are the hub's alone (`protocol/notify.rs`); `open_url`, `save` and `page` stay.
- 2026-11-30 · review B.15c · The web page pane keeps its webview across the tile/full switch:
  its id lives in the leaf's `args.page`, the tile hides the webview instead of closing it,
  and a close waits one tick so a view of the same leaf mounting in between keeps it. It is
  still closed when the leaf is hidden or gone (PLAN 3.5). `show` is sent at most once per
  animation frame and only when the rectangle moved. The app logs each page op (name, wait
  and time on the main thread) to the debug log, never the address.
- 2026-11-30 · review B.15d · The web page pane opens a YouTube `/embed/<id>` address as its
  watch page (`/watch?v=<id>`, `start` kept as `t`): since 2025 YouTube refuses an embedded
  player opened without a Referer naming the embedding site (error 153), and the pane opens
  pages on their own. 4.3's done-when is now "a YouTube page plays".
- 2026-11-30 · 9.1 · The hash grammar has one more form than the plan lists:
  `#screen/help/<section>` opens help at a heading's anchor, for the Help menu's "Keys"
  item (`#screen/help/keys`). The menu's hashes are listed once, in
  `app/src/shell/menu-actions.json`, read by the Rust test (every item is in it) and the
  TypeScript test (the grammar accepts all of it). Menu items carry no accelerators: the
  board's keys are the user's to change, so the menu shows none.
- 2026-11-30 · 9.3b · Hand approvals were never recorded: `store::settings::record_approval`
  existed (with its table and `ccboard approvals`) but nothing called it. The hub now
  records one when a permission prompt asked about a Bash call and that call's result came
  without a denial, while recording is on and never for a replay. The command is the
  call's own (the index already holds it); the project is the log's `cwd`.
- 2026-11-30 · 9.4a · The agents pane counts subagent calls by when they ran, not by
  `agent_id`: events carry `sidechain` but no agent id, so a sidechain call is counted under
  the agent call whose run (call to result) contains it. Nothing is shown per agent until
  such lines exist (`docs/LOG_FORMAT.md`: not seen in real logs).
- 2026-12-01 · 4.1 · `make build` bundles the .app only (`--bundles app`): the .dmg step's
  `hdiutil detach` fails with "Resource busy" on macOS 27 after the .app is already built,
  and the .dmg belongs to the release build (4.4, release.yml).
- 2026-12-01 · owner · While zoomed, `Alt+arrows` step through the panes in reading order,
  numbered 1 to n and around (right and down forward, left and up back): zoomed there is no
  geometry on screen, and a geometric step skipped panes in the owner's layout. The zoomed
  pane's title row holds the numbered list and zooms the one picked. Un-zoomed, the arrows
  stay geometric, going on in reading order only at an edge. The pane menu's list scrolls inside its box (it spilled over on a
  small screen). Text size: the board handles Cmd+, Cmd- and Cmd+0 itself in the app and
  keeps it as the `ui_scale` setting (CSS `zoom` on the root); the webview's own zoom hotkeys
  are a script that needs Tauri IPC, which the board does not use, so they did nothing. The
  plain ↑ and ↓ (fixed) select the previous and next entry in the focused pane; `j`/`k` were
  the first choice and lasted a day.
- 2026-12-01 · owner · List panes: the turn rule is no longer `position: sticky` inside a
  virtual row (it held for one row and the output ran over it); instead the pane shows a
  turn head above the list for the first row on screen when that row is not the first of its
  turn (commands, diffs, messages). ↑ / ↓ (`next_entry`, `prev_entry`, entries scope; the
  line above: `j` / `k` lasted a day) select the next or previous entry in the focused
  pane like a click. A selection of a turn
  the pane has nothing of lands on the last entry before it; the diffs notice stays. `f` and
  `End` scroll every list to the newest even when the pane already followed. The errors pane
  drops its turn bars: each line says its turn, in log order (sorted by `seq`).
- 2026-12-01 · owner · Errors and tasks can be cleared: `c` (`ack`, pane scope) marks what is
  on screen as seen and hides it; `d` shows the seen ones again; the titles count only what is
  new. Seen ids live in the settings as `ack:<pane>:<session>` (kept across restarts, left
  out of the settings file). The errors pane groups by kind, worst first, log order inside.
  A step with ↑/↓ scrolls just enough to keep the entry in view; a jump from another pane
  still puts it at the top.
- 2026-12-02 · 9.9a · The marking lives in `lib/find.tsx` (a component needs JSX; its test
  is `find.test.tsx`). The leaf hands its filter text to the rows through a context
  (`Needle`), so no pane passes it down by hand. Messages mark inside the Markdown with a
  small rehype plugin of our own (`rehypeMark`; no new dependency). One text marks at most
  1,000 matches (`MARK_CAP`): one letter typed on an expanded 10,000-line output would
  otherwise build tens of thousands of elements per keystroke. A collapsed entry swaps in
  its first matching line and shows "· N matches" only when nothing it shows has a match;
  in diffs that is per file (the file's shown lines), the count on the block's first file.
- 2026-12-02 · 9.9b · `Ctrl+g` for `find_next` because `n` is taken (notes) and F3 needs
  fn on a Mac keyboard; `keyName` now keeps Shift in a letter's chord with Ctrl or Cmd
  ("Ctrl+Shift+g"), as `find_prev` needs (a capital alone and a symbol's Shift are as
  before). The stepping is per pane (a filter is per pane). The match stepped to is the
  n-th mark of its entry's element once drawn, found after render, not a `current` number
  passed through every row's fields: a row marks several fields and its collapsed form
  draws fewer, so only the drawn marks agree with what is seen; an entry that draws fewer
  than n is opened, and when it still has fewer (a field the row never shows) the last
  one is current. Before the first step the box says "12 matches". User panes count
  (`found` in the bridge and the SDK), they do not step. The count-only panes are tasks,
  to-dos, files, recap and web.
- 2026-12-02 · 9.6a · A hook is "ours" when its command ends in ` hook` or ` hook
  --carry-over` **and** the program's file name is `ccboard` (or `ccboard.exe`), so Remove
  never takes out someone else's `… hook` command; `command_for(program)` builds the
  quoted command for `init` and the app alike. `Hook.command` holds the program's path.
- 2026-12-02 · 9.6b · The sidecar is named in `app/src-tauri/tauri.sidecar.json`, merged
  by `make build` (`tauri build --config`) instead of in `tauri.conf.json`: `tauri-build`
  checks that every `externalBin` file exists on every compile, so with it in the main
  config `cargo clippy --workspace`, `cargo test` and `make dev` would fail until a release
  `ccboard` had been built and copied. The app's own executable is `ccboard-app`, so the
  bundled `Contents/MacOS/ccboard` does not collide with it.
- 2026-12-02 · 9.7b · `before` is an optional field, present on the last snapshot chunk
  only (0 when nothing was left out), so older clients and the other chunks are unchanged;
  the recorded frame fixtures gain `"before": 0`. Only the messages pane reads it: the
  commands, diffs and other list panes list from slices, which are sent whole and are not
  cut by the first page, so their "older entries" line stays the slices' own `dropped`;
  the help sentence is under messages only.
- 2026-12-02 · 9.8 · `size` is the leaf's size with its title row (fit takes off
  `TITLE_ROW`, 24 px); block heights are estimates in px per pane (a line, a table row, a
  sparkline's height), not measured from the DOM, so the choice is the same in tests and
  never loops. `fit` stops at the first block that does not fit (a prefix of the priority
  list). A tile always shows "…" (the full view has more); the "…" reaches the frame
  through a context (`ShowsMore`), so `Counters` stays without props. The context pane
  picks its blocks by priority but draws them in its usual order; "skills available"
  comes last. Questions: what waits, the permission detail, past answers.
- 2026-12-02 · 3.2 · Several sessions: the hub reads `<claude dir>/sessions/*.json` once a
  second (as the locator does) and sends a board-wide `live` frame when the list changes, and
  after `welcome` when it is not empty, so the recorded frames and a board with one session
  are unchanged. A row shows a state, a time and a folder name, never what Claude runs. A
  click re-subscribes `main` to that session id (an explicit, sticky subscription); a
  reconnect goes back to the page's live subscription.
- 2026-12-02 · review · A `history` answer in several chunks (a turn with over 1 MB of
  events) lost its later chunks: the board resolved on the first one. `events` frames of
  a history answer carry `more: true` on every chunk but the last (absent otherwise, so
  live events and old boards are unchanged) and the board gathers them. The strip's
  pinned session (3.2) goes back to live when it ends or is the only one left.
- 2026-12-02 · review · Reading the whole codebase for the tester build. `any` (the newest
  session anywhere) followed the newest hook pointer whatever its age; a pointer outlives
  its session (the hook removed, a log deleted), so a log written after both the pointer
  and its transcript wins now. A search pattern with regex characters that is not a valid
  regex ("C++") is searched as the words typed instead of finding nothing. The tailer
  says `more: false` when its log is gone (the follower read on while `more` was set). An
  exported answer's Markdown link keeps only http, https, mailto, relative and anchor
  destinations (`javascript:` became `#`). The history and approvals tables show the
  local day, as the sessions screen does.
- 2026-12-02 · 9.13 · The debug log's switch is a flag file in the app folder, not a
  settings row: the log starts before the database opens, and the `ccboard` command
  shares the folder. The tester's scripts are `.command` files (a double-click opens
  Terminal) in `scripts/tester/`, zipped with the .app by `make tester`; no installer and
  no signing yet (4.4), so TESTER.md says how to open an unsigned app once.
- 2026-12-02 · review ADP-1 · The release profile unwinds on panic (the default; it
  aborted since 0.1), so 1.2's per-line `catch_unwind` holds in the shipped app too: an
  adapter bug costs one line, counted as `adapter-error`. A test keeps `abort` out.
- 2026-12-02 · review FOL-1 · `any` is sticky like a project: the first look takes the
  newest pointer unless a log was born after it and written after its session (else,
  with no pointer, the newest log); after that only a pointer written or a log born
  after the pick takes over. Reworks 6fcd455, whose stale-pointer case still holds.
  The locator takes a test-only `with_birth`: a file's birth cannot be set everywhere.
- 2026-12-02 · review FOL-4 · Pointers whose log is gone and that are a day old are swept by
  the locator, at most hourly, not by the hub's retention clean (that one runs only while
  recording). A pointer to a log not yet written (a new session, `/clear`) stays.
- 2026-12-03 · review STA-3 · The risk watcher's tokenizer departs from ccview's shlex
  (risk.py:197): a newline outside quotes ends a command (none after `|`, `&&`), `#` is a
  comment only at a word's start and only to its line's end, and a backslash-newline joins
  lines. In ccview the first comment hid every later line and a URL's `#v2` cut a pipe.
  The newline is handled in the tokenizer, not by splitting the text first, so a quoted
  multi-line string stays one word.
- 2026-12-03 · review STA-4 · Beyond ccview (risk.py:211-215): `sudo`/`doas`, `env`,
  `nice`, `timeout <n>`, `xargs`, `command`, `exec`, `nohup` and `time` are prefixes whose
  options with a value are skipped with it (`sudo -u root rm` is `rm`); a shell's `-c`
  command and `eval`'s words are classified again, two levels deep at most; `$HOME` and
  `${HOME}` count as `~` for `rm` and writes outside the project.
- 2026-12-03 · review STO-13 · The day view and a day's sessions list use one UTC offset,
  the machine's now, for every day of the year: a session at 23:30 local in the other
  half of a daylight-saving year can land on the day before or after. Kept so a clicked
  day and its list (`sessions` with `day`, PRO-8) always agree; an offset per timestamp
  would have to change both together. The day view takes the sessions that started in
  its window (not the ones updated in it).
- 2026-12-03 · review SYS-21 · `ccboard-serve` turns on tokio's `signal` feature (tokio is
  already in section 4; the feature adds `signal-hook-registry`), so `ccboard serve` stops
  cleanly on Ctrl+C or SIGTERM: `tailscale serve` is stopped and server.json removed. The
  core is unchanged and still has no network or signal code.
- 2026-12-03 · 9.7 · The two programs (`ccboard`, `ccboard-app`) run on mimalloc, with
  its defaults, and the first-subscription budget is 250 MB above idle, not 150. Measured
  on the 228 MB log after the three fixes of the day (the `calls` slice cuts its lines,
  the catch-up streams the log, the greeting serializes as it goes): the live heap peaks
  at 112 MB, and with the system allocator RSS still grows by 337 MB, because macOS's
  malloc keeps what 30,000 parsed lines used and fragments it; mimalloc, back to back on
  the same machine, grows by 187 MB and is not slower (first page 1.83 s against 1.91,
  replay 1.79 against 1.91). 250 leaves room for the 30 MB the runs vary by; 150 would
  need a smaller ring or the first page cut further, which lose data. A `#[global_allocator]`
  is a program's choice, so the core, a library, has none; the bench test declares the
  same one so it measures what the programs see. An earlier comparison of mimalloc
  against a figure from the morning (a different machine state) wrongly read it as 70 %
  slower; only back-to-back runs count.
- 2026-12-03 · deps · `rusqlite` 0.43 (was 0.37, section 4 says 0.3x): the bundled SQLite
  before `libsqlite3-sys` 0.39 has RUSTSEC-2026-0459. Feature `fallible_uint` keeps `u64`
  binding as 0.37 had it (an error above `i64::MAX`); `query_readonly` takes `&mut
  Connection` because the progress handler now needs it.
- 2026-12-03 · 7.3 · The core keeps, compares and sends paths with `/` on every system:
  `paths::slash` turns `\` into `/` and drops `\\?\` on Windows only (elsewhere `\` can be
  in a name), applied where paths come in: `normalize` (files, diffs, git), the project's
  file list and the session's `cwd`. The board strips `cwd + "/"`, and a log's `C:\...`
  never matched git's `C:/...` before. The tailer tells a replaced log on Windows by its
  file index through `winapi-util` (Windows only; already in the tree via notify, walkdir,
  same-file); creation time cannot, NTFS hands it to a file made under a just-freed name.
  `make test` runs with `--no-fail-fast` so one CI run lists every Windows failure.
  `paths::canonical` is `canonicalize` without Windows' `\\?\`: the locator resolved the
  project to `\\?\C:\...`, which never matches the log folder Claude Code names from
  `C:\...` (the tests hid it by using `\\?\` folders too).
- 2026-12-04 · 9.9a · Review BRD-5: `occurrences` no longer counts overlapping matches
  ("aaaa" holds "aa" twice, not three times). The marks never overlapped, so the counter
  said more than it showed and a step could land twice on the same mark.
- 2026-12-04 · 9.9b · Review BRD-16: since 9.9b a key's name includes Shift with Ctrl
  ("Ctrl+Shift+y"); before, Ctrl+Shift+Y was named "Ctrl+y". A key captured that way in
  the keys editor no longer fires and has to be captured again. It is not converted on
  load: a saved "Ctrl+y" may as well be Ctrl+y itself.
- 2026-12-04 · 12 · Review BRD-25, DOC-11: `max_entries` (2,000 per pane) is withdrawn:
  nothing read it. A list pane shows what its slice keeps (5,000 entries, additions 9.2)
  and the board's first page is 2,000 events (9.7b); `maxEntries` left the pane manifest.
  Section 12 lists the settings the code has: the fonts, `ui_scale`, the games' scores,
  `ack:*` and `pane:*`.
- 2026-12-04 · 9 · The board's fonts (e46566d) are two settings, `font_sans` and
  `font_mono`: CSS font-family lists set as `--font-sans` and `--font-mono`, empty for the
  bundled Inter and JetBrains Mono. A bare name (a font installed on the Mac) is quoted
  and the bundled font follows it, so a name that is not installed falls back; they travel
  in the settings file.
- 2026-12-04 · 3.6 · At startup the board draws no pane until the saved layout ("last")
  has come or the server said there is none; with no answer, the default after 2 s
  (`LAYOUT_WAIT_MS`). Before, the default layout's panes subscribed and drew for nothing,
  then gave way to the saved one (the owner, 2026-12-03). The wait is the app's
  (main.tsx sets `layoutWait`); a dev pane does not wait.
- 2026-12-04 · 4 · Review DOC-12: `highlight.js` (section 4, code colours for commands
  and file previews) was never added. Commands, outputs and previews are plain text, and
  diff lines are coloured by kind (added, removed, context), not by syntax. A later step
  may add it; until then nothing loads it.
- 2026-12-04 · additions 5 · Review DOC-15: the `marks` frames carry a bookmark's log
  line as `line` (`[{turn, line, label}]`, `MarkWire` in frames.rs, PROTOCOL.md), not
  `seq` as additions.md 5 writes it: the same number (Appendix A's `seq` is the log line),
  named as the store keeps it. Plain turn numbers are still accepted.
- 2026-12-04 · 9.2b · Review DOC-17: 9.2b's test runs `mixed.jsonl` (two tasks that
  completed) and `web.jsonl` (one that failed) through the notifier
  (`a_background_task_that_ends_notifies_once`), not `tasks.jsonl` as the step says: those
  two hold a finished and a failed task. The step's text is left as written, this line
  says what the test uses.
- 2026-12-04 · 0.2 · Work happens on a `dev` branch; `main` changes only through a pull
  request from it (the owner: a three-system run on every push was too many). `ci.yml`
  and `bench.yml` run on pull requests to `main`, not on push (a push to `main` is a
  merged pull request, already checked); a commit that only changes documents (outside
  docs/help/) or `.claude/` starts no run. 0.2's "a push is green on three OSes" is met by
  the pull requests' runs (#18, #19).
- 2026-12-04 · 0.2 · Done: CI green on the three systems on the pull requests from `dev`;
  the test tags `v0.1.0-test1` and `-test2` (draft releases, deleted after) built the four
  packages with `tauri-action` v1: the `.dmg` for Apple silicon only (`macos-latest` is
  arm64; an Intel build would add an `x86_64` runner to the matrix), `.AppImage` and
  `.deb` on ubuntu-22.04, `.msi` on Windows. The first tag's macOS build failed because the
  workflow set the Apple signing variables to "" when the secrets are absent, and Tauri
  signs whenever `APPLE_CERTIFICATE` is set: the signing step is now gated on the secrets.
- 2026-12-05 · additions 5 · Review PAN-27: `marks_set` carries `session`, the session the
  bookmarks were made in, as `notes_set` does since PAN-1; unless `sub` follows it, the
  reply is `error` `wrong_session` and nothing is saved (the list replaces every bookmark,
  so a stale one would wipe the session's own). The board empties its bookmarks on a
  session switch and `b` waits for the new session's `marks` answer ("bookmarks are still
  loading"), for the same reason. No compatibility default: the board and the server ship
  together.
- 2026-12-05 · 6 · Review STO-18: the `secret-assignment` rule (a port of the reference's
  `redact.py`) also matches after a single `+` or `-` and spaces at a line's start, so an
  assignment on a rendered diff's added or removed line is redacted by the whole-text pass
  too. The secrets watcher shares the rule: it now also names a secret on such a line in a
  command's output (`git diff`). A difference from the reference, which kept the plain
  line-start anchor.
- 2026-12-05 · 4.4 · Smaller packages (owner): the board ships its fonts as woff2 only
  (a Vite plugin drops Fontsource's `.woff` fallbacks, which no engine the board runs in
  reads), and Tauri's `frontendDist` is the server's one-page placeholder
  (`crates/serve/board`): the window loads the board from the local server, so the copy
  Tauri embedded was never shown. Measured on release builds: `ccboard` 9.94 → 9.64 MB,
  `ccboard-app` 15.69 → 14.68 MB. Not done: `rust-embed`'s compression (17 more crates,
  `zstd-sys` among them, and it needs a relative folder where build.rs picks one). Also
  measured, for one binary instead of two: the app binary starts in 10.5 ms, `ccboard`
  in 8.6 ms and the hook's own work is 0.6 ms, so the hook from the app binary would take
  about 11 ms of its 50 ms budget.
- 2026-12-05 · follow FLW-1 · The hook is registered for `SessionEnd` too, which writes
  `sessions/<id>.ended` (the time), never inside the pointer. Notification and Stop write
  a pointer marked `"late": true` only when the session has none, and never rewrite one:
  a pointer's mtime is read as its session's start. `registered()` names the events that
  have none of ours, so an install from before is offered Update hook….
- 2026-12-05 · follow FLW-3 · Replaces review FOL-1's "after that" when Claude Code writes
  live files (`<claude dir>/sessions/` was seen with at least one): `any`'s first look
  takes the running session most recently active (a live pid and no ended mark newer than
  its start; its log's last write or its status change, whichever is later; its log from
  its pointer when it has one, else its folder's `<id>.jsonl`), and after that `any`
  stays on its pick: moving to another session is the window's choice (FLW-4, FLW-5).
  With none running, FOL-1's first look, an ended session only when nothing else is
  there. Without live files ever seen, FOL-1's rule after the pick holds unchanged, a
  `late` pointer counting from its log's birth. 4.1's "the newest live session" now means
  the running one.
- 2026-12-05 · 4.4 · `make build` builds the board once (owner's note 2): tauri.sidecar.json,
  which only `make build` and release.yml merge in, empties Tauri's `beforeBuildCommand`;
  both build the board themselves first. A new `.cargo/config.toml` sets
  `MACOSX_DEPLOYMENT_TARGET` to tauri.conf.json's `minimumSystemVersion` (10.13, now
  written there) for every cargo run: Tauri passes it, `cargo build -p ccboard` did not,
  and the C build scripts of ring, libsqlite3-sys, libmimalloc-sys and objc2 rerun when it
  changes, so each of the two cargo runs rebuilt what the other had built. Measured on the
  owner's Mac, no source change: 7 min before, 4 min 50 s after, the rest being the two
  fat-LTO links.
- 2026-12-07 · docs · Owner: the documents reorganised. PLAN.md split into docs/SPEC.md
  (sections 1-17 and the appendices, numbers unchanged), this file (section 18), and the steps
  (done: docs/archive/phases.md; open: docs/plans/steps.md); additions.md became SPEC Appendix
  E, its numbers kept, still winning where they disagree. Status lives in TODO.md only (make
  lint checks it); finished reviews moved to docs/archive/. The reference project was removed,
  so SPEC's `ref:` paths are provenance only. SPEC rules 2 and 4 and section 5 changed with it.
- 2026-12-07 · build · Owner: `make test` prints one line per test binary or file and the
  ignored and failed tests by name (`scripts/test-summary.mjs`, Node, no new dependency); the
  full output goes to `target/test.log`, `make test-verbose` is the old output. vitest's
  results come from its JSON reporter, since it prints per-file lines only to a terminal.
- 2026-12-07 · follow FLW-4a · The window's lock is kept as the setting `follow.lock`, not in
  `localStorage` as follow.md and next.md said: the app's server takes a free port at each
  start, so the page's origin and its storage are new every time and the lock would never
  come back. A setting lives in the database; `ccboard config` carries it, and on another
  machine it names no running session, so it is forgotten there. "Follow newest" is a
  board key (`F`) so the menu item can reach it through `#key/`, the grammar it has.
- 2026-12-07 · follow FLW-5b · The board compares each `live` list with the one before it
  (apply.ts `liveChange`); the first list of a connection is only what runs, so a reconnect
  never looks like sessions starting (a `/clear` made while disconnected is not followed).
  A continuation during a replay moves only the lock: back to live finds it.
- 2026-12-07 · follow FLW-5c · A new session during a replay, or with no session on the
  board, does nothing whatever `follow.on_new_session` says (as with a lock): a replay is
  not cut short, and an empty board is the hub's `any` to fill. Several new sessions in one
  list: the newest is the one asked about.
- 2026-12-08 · owner · The Web page pane (step 4.3) is turned off, not removed:
  `PAGE_PANE = false` in `app/src/panes/page/index.tsx`. YouTube no longer plays in an
  embedded webview and a whole site in a small pane is not usable. Off, the menu does not
  offer it (manifest `off`), a saved leaf shows a notice and asks for no webview; the
  pane's tests still run on it. Tauri's `unstable` feature and the shell's page code stay.
- 2026-12-08 · owner's note 8 · `secret-assignment` (export redaction and the secrets
  watcher) matches the name case-sensitively, as an environment variable: upper case,
  digits, `_` (`API_TOKEN=`, `export DB_PASSWORD=`, `SECRET_KEY:`). The reference's
  `redact.py` matched in any case, so a declaration in code (`tokens: bool,`) read as a
  secret whose value was its type. A mixed-case name (`export Api_Key=…`) is no longer
  this rule's; lower-case `key: value` stays with `secret-field` and the random-token rule.
- 2026-12-08 · owner · A lock means "do not move me by yourself", not "do not tell me":
  a locked window asks about a new session (with `ask`, and instead of moving with
  `switch`); `stay` keeps only the row. Replaces FLW-5c's "with a lock, nothing", under
  which one click on a row silenced every later new session. The lock shows as 🔒 (the
  strip and its row; a click lets go), and the rows run oldest first, like tabs.
- 2026-12-08 · owner's note 29 · The `.ended` mark names the processes above the hook
  (up to 4, from `sysinfo`), not only the time: a mark is the session id's, and a session
  resumed in a second process, that copy closed, hid the first process still running. A
  live process counts as ended only when the mark names it; the hook reads nothing of
  Claude Code's to know which (its ancestors include the Claude Code process, with or
  without a shell between). A mark with only a time keeps FLW-2's rule.
- 2026-12-09 · owner · Following is decided on the board, not by the hub's `any`: `F`, back
  to live and the restart pick the session themselves (the running one started last; the
  one shown before the replay; the one shown last, saved as `follow.last`). FLW-3 made
  `any` pick once and stay, and FLW-4 still asked it for "the newest", so `F` went back
  to that first pick, even ended (the owner's debug log). The lock is a toggle the user
  sets (🔓/🔒), never moves the window, and a pick no longer locks: replaces FLW-4 items 1
  and 5. `any` is left for the very first pick at start.
- 2026-12-09 · owner's note 20 · The debug log's header names the build's git commit, read
  by build scripts in the two programs that write the log (`crates/cli`, `app/src-tauri`),
  not in the core: a commit would otherwise recompile the core and everything above it.
  "Ended without quitting" is one mark per process under `<app dir>/debug-runs/`, so the
  app and `ccboard serve` running together never take each other's.
- 2026-12-09 · owner · No Apple code signing (it needs the paid developer account; macOS
  asks once, "Open Anyway", as the README says) and no updater for v1: an app that checks
  GitHub by itself would break SECURITY.md's "it sends nothing you did not set up" (the
  webhook is the one thing sent, and only when set). Chosen for v1 instead: a Help item,
  "Check for updates…", that opens the releases page in the system browser, so ccboard
  itself makes no request (not built yet). An opt-in, signed updater (off by default,
  like the webhook) is backlog note 32.
- 2026-12-09 · owner's note 33 · At every start the board follows its session by id (the
  last shown while it runs, else the hub's pick), even when the hub picked that session
  already: the owner's board stayed empty at starts on the hub's pick and showed at once
  when followed by id. One more load at start; the cause is not confirmed, and a
  `board: shows` debug line records what the board held.
- 2026-12-09 · owner · The lock (FLW-4, then the 🔓/🔒 toggle of d019c32) becomes a pinned
  tab: by "lock a window onto a session" (note 12) the owner meant "the tab I keep
  watching", and the plan read "freeze the window"; with both settings on `ask` the window
  never moves by itself anyway, so the toggle only duplicated them. One tab is pinned
  (`follow.pin`; `follow.lock` is ignored); after `follow.return_seconds` (60) elsewhere
  with no click, key or scroll on the board the window goes back to it, not during a
  replay or with a screen open; a pick never unpins; `F` and × on it do. A pin whose
  session no longer runs is forgotten at a restart (its ENDED tab does not outlive the
  app; chosen here, the owner's decision being silent on it).
- 2026-12-09 · owner · The pin's countdown keeps the seconds left in the UI store, one tick
  a second only while it counts, so the strip shows the very count the return fires on;
  the pop-up, a screen or the pane menu open freezes it. Measured: about 0.03 ms of work
  a tick and no memory growth over an hour of ticks (jsdom, the whole board rendered).
  `follow.return` turns the return off without unpinning; it is turned back on in Settings.
- 2026-12-09 · owner's note 20 · The debug log is one file per run of the app or `serve`
  under `<app dir>/debug-logs/`, and the short commands share `commands.log` (cut to 1 MB),
  so a `ccboard status` never pushes a run out. Retention by age and size, not by count
  (the owner and the advisor: a count says nothing of how much is kept): runs older than 7
  days, then the oldest beyond 50 MB, at each start, never the current run; both in
  Settings, stated in the help and SECURITY. `ccboard debug send` copies what is there and
  zips it with macOS's own `ditto` (no zip library; a folder elsewhere). The archive's
  "another follower records this session" is said once per session (note 30).
- 2026-12-09 · owner's note 20 · The debug log's heartbeat (once a minute, only while the
  log is on): the hub's clients, followed sessions, its own memory, and per followed
  session its log's size, how far it is read and the events held; no CPU (`make measure`
  sees it better from outside). About 290 KB a day, well within the 7-day / 50 MB policy.
- 2026-12-09 · owner's note 25 · "Follow" is the sessions' word only (which session the
  board shows). The panes' "back to the latest" is Catch up: key id `catch_up` (a saved
  `follow` key change is moved at read time), View → Catch up (every pane), the pane state
  prop `atLatest` (board and SDK 0.2.0, no alias: no pane outside the owner's exists).
  Renamed before v1; the settings `follow.*` and `follow=any` keep their names.
- 2026-12-09 · owner's note 31 · The webhook test is a frame pair (`webhook_test` both
  ways): the hub hands it to the shell on a thread of its own (the hub never waits), the
  server posts the alerts' shape with `event`/`state` "test", 5 s at most, and answers the
  status (a refusal is an answer) or the error with the scheme and host only.
- 2026-12-09 · owner's note 21 · Restart now is Tauri's `request_restart`: the normal quit
  (server stopped, run marked clean, single-instance lock released), then `open -n` of the
  bundle; turning the log off only notifies (nothing to start).
- 2026-12-10 · owner's note 39 · Help → Save debug logs… saves what `debug send` gathers
  (the gathering moved to `ccboard_core::diag`): a zip on macOS, made in a folder of the
  app's own under the temporary folder (never beside the chosen file, where a folder of
  the user's of that name would be filled, then deleted); a folder off macOS, as the
  command, the dialog suggesting a name without `.zip` there (no zip tool assumed).
- 2026-12-10 · owner · v1 defined: the whole backlog on the latest crates and packages (the
  upgrades first, so later work is built once on the versions that ship), two or more
  windows, the cost features 9.10 to 9.12 and the Web page pane back in; Linux and Windows
  as CI-built packages untested by hand; updates stay the Help item that opens the releases
  page (the app never connects; the signed updater is after v1). It is the release given
  to users to test. Order and status: TODO.md "the road to v1", docs/plans/next.md.
- 2026-12-10 · upgrade · notify 7 → 9 (the core's file watcher) with no code change: the
  three uses (`recommended_watcher`, `Watcher::watch` with `RecursiveMode::NonRecursive`,
  the `Event` callback) kept their shape; 8.0 raised the MSRV and fixed Windows alignment,
  9.0 (2026-11-21) removed `paths_mut`, made `Config` non-`Copy` and `ErrorKind`
  non-exhaustive, none of which the core touches. Default event kinds exclude access
  events, as before. The subtree lost `fsevent-sys`, `filetime`, `instant` and gained
  `objc2-core-services`, `xxhash-rust`; `cargo deny` on the core still passes.
- 2026-12-10 · upgrade · React 19.3, react-dom 19.3, @types/react 19.3, react-markdown 10.1:
  the six `JSX.Element` types (the global namespace @types/react 19 removed) became
  `ReactElement`, and five `RefObject<T>` types became `RefObject<T | null>` (`useRef<T>(null)`
  now says so); react-markdown 10 only removed the `className` prop, which the board never
  passed. No behaviour change; 873 tests pass with no React warning; the main chunk grew
  from 549 kB to 630 kB (React 19 is larger). The board checked by hand by the owner on
  <date to fill when the owner checks>.
- 2026-12-10 · upgrade · eslint-plugin-react-hooks 7 (flat recommended): react-hooks/refs (59 hits) and set-state-in-effect (26) are off, the React Compiler's contract for a board that does not use it; four others fixed or allowed at their line (purity: a lazy Date.now; immutability; incompatible-library for tanstack-virtual; globals in a test). rules-of-hooks and exhaustive-deps on.
- 2026-12-10 · upgrade · eslint 10, @eslint/js 10: nothing in the config changed (already flat; no `eslint-env` comment); the three rules eslint 10 adds to recommended (no-unassigned-vars, no-useless-assignment, preserve-caught-error) find nothing.
- 2026-12-10 · upgrade · Vite 8, @vitejs/plugin-react 6: the board's build target is safari15 and the app's minimum macOS 10.15, the pair the owner chose on 2026-12-10 (Tauri 2's own default is 10.13, per tauri-utils and its docs; 10.15's last Safari is 15); they disagreed before: 10.13 and Vite's default.
- 2026-12-10 · upgrade · similar 3, getrandom 0.4, tokio-tungstenite 0.29: no code changed (the code already called `getrandom::fill`; the similar API the diffs use is unchanged in 3; tokio-tungstenite 0.29 is the one axum 0.8.9 uses).
- 2026-12-10 · upgrade · Dependabot offers major versions again (the skip of 2026-12-03 is gone); @types/node in the SDK stays on the Node it runs on.
- 2026-12-10 · upgrade · vitest 5, jsdom 31 (app and SDK): nothing in the tests changed.
- 2026-12-10 · owner's note 30 · The app's window subscribes nothing until the hub's first list of running sessions and the settings have arrived, then once, by id (the pin, else the last shown, else the newest started), and `any` only when nothing runs; the hub sends `live` on every connect for that (an empty list included, computed on the spot when the hub has not looked yet). So one follower per session at start, and the archive's "another follower" line is gone. The other fix (one follower shared by two entries) was not taken: it changed the hub for a case the board no longer causes.
- 2026-12-10 · owner's note 31 · The webhook stays as built (Send a test, the ntfy steps); the help recommends the board over Tailscale first, which worked for the owner where ntfy did not.
- 2026-12-10 · owner's note 40 · The macOS file-access question carries a reason (usage strings in Info.plist) and the help explains why it comes back after each install of an unsigned build; nothing can be automated on the app's side.
- 2026-12-10 · reread 1.10 · The hook's bench asserts SPEC 7.8's 50 ms, not 500 (never recorded); measured 6 to 16 ms a call with process start on the owner's Mac; budget() scales it for CI (CCBOARD_BENCH_SLACK 1.5 in bench.yml). The advisor settled it at the owner's word.
- 2026-12-10 · owner's note 35 · Home is a board-level view (`useUi.home`), not a screen: it is a tab, lives under the strip like the sessions, and Escape or any tab leaves it; the leaves stay mounted and hidden while Home shows, as the other panes do under a zoom. Home's "Older" rows offer Replay only: an id is resolved through Claude Code's own log folder, which may no longer hold an old session's log.
- 2026-12-10 · owner's note 35 · A replay tab that is left and returned to starts over at once: the hub restarts a replay on each request and the board holds one session at a time until note 17's per-subscription store; the owner accepted this in the restatement of 2026-12-10.
- 2026-12-10 · owner's note 38 · The linked board: one paused state and one place in time (a turn) for the reading panes, set by the pane the user scrolls (user input only, so a reveal never loops), kept on the board as a soft selection never sent to the server; filters pause nothing; the per-pane markers are gone, the strip is the one marker. SPEC 3.3 rewritten: the owner chose this over the reference's per-pane pausing on 2026-12-09.
- 2026-12-10 · owner's note 10 · More than one window: labels main, w2, w3… (the lowest free; a closed window's label and keys come back); every window but main keeps its layout and follow keys under suffixed names; the board never opens a window itself (the shell frame's new_window; a browser tab opens its own address); menu items and the tray act on the window focused last; the last visible window hides to the tray, the others close; the windows open at quit come back at start.
- 2026-12-11 · owner's note 17 · One store per subscription (subs.main and s2, s3…), every pane reading its leaf's; a leaf names its subscription in the layout; the pane menu puts a running or archived session in a pane; the strip, tabs, Home and screens stay main's; following and the place in time are per subscription; the hub needed nothing new (it kept subs per client already).
- 2026-12-11 · owner's note 7 · A user can now silence a safety warning: Settings → Advanced turns a built-in risk rule off, changes its level, or stops it notifying (the finding still marks the command), and the whole set can be turned off; the owner's call of 2026-12-05 ("do not limit them"). A structural rule's level is its check's per command, so the rules reply gives it as null ("per command").
- 2026-12-11 · owner's note 11 · The diff Ctrl+O opens is the review export's code (`file_diff` beside `unified` in `export/review.rs`), with `a/` and `b/` before the path on its two header lines through `unified_named`; `unified` calls it with one name twice, so the review export is unchanged (the advisor, 5.2).
- 2026-12-11 · owner's note 11 · `file_diff` reads the session's log again after the hub's lock is dropped, as `export` does (not under it, as `file_change` does): only the log's path and the session's id are taken under the lock; a subscription with no session gets no answer, as `task_output`; a scope other than `turn` with a turn or `session` is `bad_frame`; the `.diff`'s name has `/`, `\` and `:` as `_`, never cut, and a name the disk refuses is the answer's note (the advisor, 5.2).
- 2026-12-11 · owner's note 11 · Ctrl+O's menu sits inside the selected entry and takes its keys itself (digits, arrows, Enter, Escape) while focused, closing when focus leaves it; "Diff of this change" is that turn's diff of the file (`scope: "turn"`), as the plan has it; the pane that asked opens the answer, the answer is then cleared; the commands pane's full view keeps opening the file, without the menu (the plan names diffs and files only; the advisor, 5.2).
- 2026-12-11 · owner's note 15 · A replay's clock is kept as the log time reached (`from_ms`) at an instant (`started`), not as `started` moved back by the log time: moving an `Instant` back by hours can fail on a machine started less long ago. A speed change and the end of a seek's rush set both from where the replay is; the methods take `now`, so the tests set every instant (the advisor, 5.3).
- 2026-12-11 · owner's note 15 · A replay's turn count comes from the archive's meta.json (`turns`), not from a scan of the raw lines: only the adapter knows which `user` line is a prompt (LOG_FORMAT §4); none, the bar shows "turn N" alone. A seek rushes the lines through the adapter and stops after the turn's prompt; it only goes forward (the bar refuses an earlier turn, ⏮ restarts: `replay` again, which the hub already builds fresh); a paused replay stays paused after a jump (the advisor, 5.3).
- 2026-12-11 · owner's note 16 · Keep is a `<id>.keep` file beside the archived log and a project's default the setting `archive.keep_projects` (no schema change; `reindex` keeps both); the retention skips both, a delete does not (keep stops the retention, not the user). A delete refuses a session a hub entry follows, the live list names or a recorder holds (`session_running`), and an id that is no session id (`bad_frame`); the three requests carry the table's query and day, so the answer keeps its filter; `kept` marks are added to the rows from the files, not the database (the advisor, 5.4).
- 2026-12-11 · owner's note 16 · After a delete the database is vacuumed on a thread with a connection of its own, which SQLite allows in WAL mode while the hub's connection stays open (checked 2026-12-11, 3.55 and the bundled build); a hub write meanwhile waits up to its 5 s busy timeout (the advisor, 5.4).
- 2026-12-11 · phase 9.10b · The budget is checked by one hub-wide notifier once a minute on the hub's tick (not on a session's status heartbeat: the spend is every session's), over the whole local day and week (a turn written a moment ago counts); `Notifier::budget` returns a list, since both limits can pass at once; a budget notice has no session (the webhook's `session` is "" and its `state` `budget`); held during quiet hours and counted in the summary as a budget alert.
- 2026-12-11 · phase 9.11 · The context warning's share has no field in Settings, only its switch (`notify.compaction`); the share (`notify.compaction_share`, 0.85) is set in the settings file. The hub reads the threshold only when a batch changed the cost slice; never for the first read of a log (the notifier's rule).
- 2026-12-11 · owner, 2026-12-10 · The Web page pane is back in the pane menu for v1 (phase 5.6, 4.3a); the 2026-12-08 line turned it off. The off switch (`PAGE_PANE`, the manifest's `off`, its notice) is removed: no other pane used it. Why YouTube does not play is asked of the owner first; the user agent is the first fix tried after that answer.
- 2026-12-11 · owner's note 1 · Only the help screen loads on demand (React.lazy, its pages with it): main file 614.03 kB from 658.17 kB, the help 44.92 kB. The build's 500 kB warning is left as it is, no limit raised (owner: not worth solving). Measured and not split: the games and the plot (13 kB), the Markdown renderer (118 kB, needed on the first paint by the messages pane: only the warning would move).
- 2026-12-11 · owner's note 36 · Help → Open the board in your browser opens the server's address with its token but without `app=1` (`browser_url`), not the window's (`board_url`): with `app=1` the tab would send its links, saved files and Web page panes to the app instead of handling them as a browser tab does.
- 2026-12-11 · changes.md A2 · A retention limit of 0 or less means no limit inside `clean_archive`, for every caller: the hub mapped 0 to None, `ccboard clean --archive-days 0` passed `Some(0.0)` through and removed every session older than a day, against SECURITY's "0 for no limit".
- 2026-12-11 · changes.md A3 · The HTML export shows an image as text (`[image <address>: <alt>]`), never as `<img>`: the file is self-contained and must load nothing when opened (EXPORT.md); an image address in an answer or a note was the one thing that still reached the network.
- 2026-12-11 · changes.md A4 · `.cargo/config.toml` sets `MACOSX_DEPLOYMENT_TARGET` to 10.15, the same as `tauri.conf.json` since phase 1.4 (the 2026-12-05 · 4.4 line said 10.13 for both). Cargo's `[env]` does not override a variable already set, and Tauri sets it, so the two had drifted apart: the C crates rebuilt between `cargo build -p ccboard` and the app's build, and the sidecar was built for 10.13.
- 2026-12-11 · changes.md B5 · Four requests carry an optional `req` the hub echoes on the answer and on every `error` they cause (`replay`, `rules_init`, `file_diff`, `sessions_delete`; PROTOCOL.md "Request ids"): the board paired an answer with its ask by "an error newer than the one I saw", which could not tell whose it was (a delete's `askedDelete` never reset, a refused replay had no error path at all, Edit rules… opened on any `rules` reply). The server does nothing with the id.
- 2026-12-11 · changes.md B10 · The agents pane is a reading pane (its manifest no longer says `timeline: false`): it lists agent calls in log order with a selection jump, like commands, so a click pauses the board and a selection elsewhere pauses it; tasks and files stay panes of one current state.

- 2026-12-11 · changes.md B12 · A notification click brings the window focused last to the front and does not switch it to the notification's session: the promise in SPEC 3.7 and E.2.2 was stronger than the code, and switching a window the user may have put on another session was not wanted. A session's notifier is dropped with its last hub entry (unless it holds quiet-hours notices); `settings_put` is sent to every other client too, so a second window's Settings screen follows.
- 2026-12-11 · changes.md B17 · The `.diff` Ctrl+O writes is named by its scope too (`<session>-<path>-turn<N>.diff`, `…-session.diff`): the turn's and the session's diffs were one file, and the second pick rewrote the one the editor had open. A browser tab's "New window" puts the page's token back into the address it opens and drops the opener's `window` label.
- 2026-12-12 · CodeQL (high, pull request 28) · Copy resume command puts the folder in single quotes, a `'` written `'\''`, and the session id only when it is letters, digits and `-` (else `claude --resume` alone, which asks): in double quotes with only `"` escaped, a folder named with `$(…)` or a backtick ran a command when the copied line was pasted into a shell. Windows `cmd` does not read single quotes; the line is for a POSIX shell (macOS, Linux).
- 2026-12-12 · upgrade · Dependabot's pull requests #29, #30, #32 and #34 (opened when #28 brought step 1.8's settings to `main`) are applied on `dev` one commit each, checked there, and reach `main` with the next pull request from `dev`, which keeps "main changes only through dev"; Dependabot closes its own pull requests once `main` has the versions. #31 (sysinfo 0.40) is declined for v1 by the owner on the advisor's advice (2026-12-12): creating a `System` now returns a `Result`, so the eight places that make one need code and a decided fallback on an error, among them the check of whether a Claude Code process is alive, which the owner is about to test by hand; the release brings nothing a user would notice and is not a security update. `.github/dependabot.yml` ignores its major updates until after v1 (changes.md C7); Dependabot closes #31 once that is on `main`; #33 (tokio-tungstenite 0.30) is declined by the owner (2026-12-12): axum 0.8.9, the newest, still uses 0.29, the version the tests were matched to in phase 1.6, so `.github/dependabot.yml` ignores its major updates with the reason ("follows axum") until axum moves; Dependabot closes #33 once that setting is on `main`.
- 2026-12-12 · upgrade · ureq 3.6 (Dependabot #30, a minor update) changed its `rustls` feature's crypto provider from `ring` to `aws-lc-rs` (its changelog: "Default to aws-lc-rs for rustls for hybrid post-quantum key exchange", #1248): `ring` leaves the tree and `aws-lc-rs`, `aws-lc-sys` (C, built with `cc`/`cmake`), `cmake` and `jobserver` come in, only under `ccboard-serve` (the webhook's HTTPS); the core is unaffected. Kept as upstream chose; the builds pass on macOS, Linux and Windows. The tests post to a local `http://` endpoint, so a real `https://` webhook with the new provider is checked by hand (Settings → Send a test).
- 2026-12-12 · upgrade · Updates Dependabot's next monthly run would open are applied on `dev` ahead of it, the owner's choice (2026-12-12), one commit each and checked like its own pull requests: chrono, similar and tokio patch and minor; rusqlite 0.43 → 0.44; the board's minor and patch updates; the SDK's TypeScript 5.9 → 6.0 by hand (Dependabot offers it only 7), so the SDK passes 6's new errors as the board did with #34 and step 1.7 is then 6 → 7 in both folders. Dependabot opens nothing for a version `main` already has.
- 2026-12-12 · upgrade · The SDK on TypeScript 6.0 needs two lines in its tsconfig, both TypeScript 6.0's changed defaults (its release notes, "`rootDir` now defaults to `.`" and "`types` now defaults to `[]`"): `tsconfig.build.json` sets `"rootDir": "src"`, the folder 5.9 inferred, so `dist/index.js` and `dist/index.d.ts` stay where `package.json` points (the build is byte for byte the one 5.9 made); `tsconfig.json` sets `"types": ["node"]`, the only `@types` package the SDK has and the one 5.9 loaded by itself, which the tests' `node:fs` and `node:url` imports need. The board needed neither: its type check passed on 6.0 with no change (#34), and `tsc` writes nothing there (`noEmit`; Vite builds it).
- 2026-12-13 · CI · `cargo deny check advisories` runs in CI on the whole workspace, Linux only (the lockfile is one for every OS), not in `make lint` (it needs the network); the owner's choice (2026-12-13) after Dependabot, which raises security alerts only, missed an unmaintained crate and two yanked ones. Yanked stays a warning, so an upstream yank does not fail a pull request; RUSTSEC-2026-0543 (chrono unmaintained, not vulnerable) is ignored in `deny.toml` until the owner picks its replacement (`docs/plans/changes.md` C8).
- 2026-12-13 · lint · `make lint` runs `cargo deny check licenses` on the whole workspace (the owner's choice, 2026-12-13), not as its own CI step: CI runs `make lint`, and it needs no network. `deny.toml` allows eleven licenses, each the only license of some crate today: MIT, Apache-2.0 (and WITH LLVM-exception), BSD-3-Clause, ISC, Zlib, Unicode-3.0, BSL-1.0, CDLA-Permissive-2.0 (webpki-roots), MPL-2.0 and CC0-1.0 (notify). MPL-2.0 is allowed for any crate, not per crate: its copyleft is per file and ccboard uses cssparser, selectors and option-ext unchanged. The npm packages are not checked (`pnpm -C app licenses list` would be the start).
- 2026-12-13 · CI · Every action in `ci.yml`, `bench.yml` and `release.yml` is pinned to a full commit SHA with its version in a comment (`@<sha> # v7.0.1`), so a moved tag cannot change what runs; Dependabot's `github-actions` entry updates SHA and comment together. `dtolnay/rust-toolchain` is pinned to a commit of its `master` branch (the one its `v1` tag points at, hence `# v1`) with `toolchain: stable` as an input (its README: a SHA pin must be in `master`'s history, and an explicit toolchain goes with `@master`). cargo-deny is not pinned apart: `taiki-e/install-action`'s README says pinning the action pins the tool. `release.yml` restores no cache, neither `rust-cache` nor setup-node's pnpm store: a tag build starts from scratch, slower, and releases are rare. The owner's choice (2026-12-13), the advisor's review of an outside suggestion.
- 2026-12-22 · issue 3 · The cost slice takes the context window from the `model` attachment's id (1M when it ends in `[1m]`, 200k otherwise; the owner's decision of 2026-12-15, built on the owner's word of 2026-12-22), kept as `known_window` and sent only when known. One thing the issue's text did not say: when the context is already larger than the window the id suggests (an id without `[1m]` at 300k), the size wins and the window is the larger one, shown as "assuming a 1M window", so a model on 1M under a name without the suffix gets no 150 % gauge and no false warning. The auto-compact point (`AUTOCOMPACT_SHARE` 0.92) and the `PreCompact` hook are not part of this: they wait for the owner's `/context` on a 200k session.
- 2026-12-22 · issue 2 · A replay asked for at full speed from Home, from a ▶ tab opened at full speed, or with ⏮ at full speed starts paused at its first turn's prompt (`replay` with `paused: true`; the hub seeks to turn 1 before anyone is greeted), the owner's choice of 2026-12-22 ("full speed, then paused at turn 1"). A ▶ tab opened at another speed comes back at that speed, not at full speed. Two entry points keep full speed, done on arrival: a search hit (it must reach the hit's turn; a paced replay with `replay_seek` was not asked for) and the pane menu's "Replay an archived session…" (a pane's own subscription has no replay bar, so a paused replay there could not be resumed). The Sessions screen keeps its speed menu: full speed chosen there is done on arrival, as chosen.
- 2026-12-22 · issue 20 · The risk splitter (`watch/risk.rs`) now cuts a run of punctuation into its operators, ends a command at `(`, `)` and backticks, drops an all-digit word before a redirect (a descriptor: `2>&1`; `echo 5 > f` loses its `5`, which no rule reads), strips `if then else elif while until do { !` before a command, and classifies what a quoted word's `$( … )` runs, two levels deep like `sh -c`. Chosen where the reference was silent: a `$( … )` inside single quotes is classified too (the tokenizer does not keep the kind of quote; the watcher flags, it never blocks); `git checkout <anything> .` is a danger whatever comes before the dot; `git restore --staged .` without `--worktree` and `kill -1 <pid>` are no longer findings. Left as they are: a heredoc's body read as commands, `rm -rf ../..`.
- 2026-12-22 · issues 6, 7, 18 · Clearing a pane's filter forgets the find's place (the owner's choice for issue 18: a new search after Esc starts at the first match) and, when a match had been stepped to, gives its entry to the list once as the reveal; messages and commands also pause the board and place that entry's turn, so the linked panes come along (diffs, errors and turns only keep their own list there: not asked for). Catching up (`f`, End, the countdown) clears a selection made by scrolling, never one made by a click.
- 2026-12-22 · issue 16 · New Window shows a hidden board window again before it makes one (the owner's choice: `main` first, then the lowest `wN`; hidden windows stay connected, as before). Only with no session: the `new_window` frame with a session (the new-session question's "New window") still makes a window on that session, since a hidden window shown again would not open it.
- 2026-12-22 · issue 5 · Home keeps a card for every session seen to leave the running list since the board loaded (`endedSeen` in the store: hidden tab or not, gone when it runs again or the board reloads), drawn first under "Ended today" unless the archive's row for it is listed. The strip is unchanged: a hidden tab that ends still leaves no ENDED tab (note 35).
- 2026-12-22 · issue 17 · Copy resume command is in a Sessions row's menu (one session, with a project, not running) and on the replay bar (once the replayed session's folder is known), for any age of session: the board cannot tell whether Claude Code still keeps the log, so help says so and nothing is checked (no read under `~/.claude/projects` for it). Home's older cards are unchanged.
- 2026-12-22 · issue 14 · The owner took the proposal: the desktop app watches SIGTERM, SIGINT and SIGHUP (`ccboard_serve::StopSignals`, tokio's signals, no new dependency), logs "stopped from outside" and calls the app's exit, the same path as Quit; if that quit has not ended the process in 5 s it exits anyway, since the signals stay caught. `ccboard serve` is unchanged (`until_stopped`: SIGTERM and Ctrl+C only), so `nohup ccboard serve` still survives its terminal. The next start's warning carries `last_seen`, the time at the head of the last timed line among the last 4 KB of that run's debug log.
- 2026-12-22 · issue 5 · An `endedSeen` entry's `since` is the time the board saw the session leave the running list, and Home lists it under "Ended today" on that local day only: the app stays open for days, and the list had no date.
- 2026-12-22 · issue 12 · `versions` anchors the text again at any later change whose `originalFile` is a text (or whose result is a `create`); a null original after the first change is no anchor, and the change before keeps the `after` it had (still "unknown, never wrong"). `file_diff`, when the first `before` or the last `after` of the scope is unknown, writes the scope's changes as logged instead of refusing: a first `# ` line saying it was not rebuilt, then each change with `# turn N · kind`, its own `---`/`+++` headers and its result's hunks, in log order (one header for all would read as a single patch, and each change's line numbers are of the file at that change); `CannotRebuild` stays for a scope with no hunk at all. The review export still reads one original per file (STA-16), unchanged.
- 2026-12-22 · issue 30 · `ccboard init` reads `settings.json` a second time after the "y" and merges into that; a root or a `hooks` that is not an object is refused there with "nothing changed" (`hook_setup::unmergeable`). `merge` itself is unchanged (its tests say such a file "becomes one"), so the app's Install hook… still replaces such a `hooks`: recorded under issue 30.
- 2026-12-22 · issue 12, correcting the line above · "The review export … unchanged" was too strong: its one original per file is the first log line that has an `originalFile`, a later Edit's when the file's first change was through Bash, and `versions` now anchors there. The export's output is the same (the first `before` is still unknown, so it prints its changes one by one), tested. In `file_diff`'s fallback a change without hunks is named ("the log has no hunks for this change") instead of left out, and a `create` shows the call's content as added lines; a scope where no change has hunks is still `CannotRebuild`.
- 2026-12-22 · issue 7 · The entry a cleared filter stays on is the find's place only when that place belongs to the word that was in the box just before the clear (Esc clears in one go). A place kept from an earlier word, or a box emptied letter by letter, reveals nothing: the list keeps its offset as before.
- 2026-12-22 · issue 23 · A replay's entry is keyed by client, subscription and session (`replay:<client>:<sub>:<session>`): each subscription's replay has its own pace, pause and place. Asking again on the same subscription still starts that replay over.
- 2026-12-22 · issue 22 · A user pane's bridge closes at the second `load` of one frame element (a load the board did not ask for): nothing is posted, messages are ignored, "failed · reload" makes a new frame. Not `frame-src 'self'` on the board's page: the page pane frames other sites in a browser tab, and the board has no policy yet (changes.md B13, the owner's call). What is left open is in issues.md 22: the time between a foreign page's commit and its `load` event, and a page that never finishes loading.
- 2026-12-22 · issue 26 · A live file whose `status` is not `busy`, `idle` or `waiting` is read with the log's facts (SPEC 7.2's rules), marked inferred, keeping the file's pid and time; when the log says nothing, a live process stays "your turn". The running-sessions list (`live_sessions`) has no log facts and is unchanged.
- 2026-12-22 · issue 34 · Enter and Space go to a button or link that has the keyboard's focus ring (`:focus-visible`), not to the board; one focused by a click keeps the board's keys, so Enter after a click in a pane is still the pane's. While a screen is open only Escape and the keys that open a screen (settings, sessions, export, help, search) are the board's: every other key is left to the screen.
- 2026-12-22 · issue 27 · A session's notifier is kept, after its last entry closes, for as long as the session is in the running list, and removed when the list changes without it (changes.md B12 removed it with the entry, which forgot what had been posted).
- 2026-12-22 · issue 20 · A heredoc's body is left out of what the risk rules read unless a command on the heredoc's line is a shell (the body is then run); a `<<` whose end word never comes is not a heredoc and nothing is left out. User rules read the same text. `rm -r` on a path made only of `..` parts is danger, and a leading `./` is ignored.
- 2026-12-22 · issue 20 · Correcting the heredoc line above: a body is left out only when its reader is `cat` or `tee` and no shell, `eval`, `source`, `.` or `xargs` appears anywhere else in the command; in every other case it is read as before (the first rule missed `sudo -u root bash <<EOF`, `. /dev/stdin <<EOF`, `{ cat <<EOF … } | sh`). And user rules do not read the same text: they match the command as written, bodies included.
- 2026-12-22 · issue 27 · Adding to the line above: when a session's last entry closes its kept notifier forgets the state it last saw, and keeps only what it posted, so a turn that ends while nobody follows posts no "Claude finished" on coming back (as before the change).
- 2026-12-22 · issue 28 · `secret-assignment` also matches inside a line, but only `NAME=value` right after a blank (upper-case name, no space around `=`), as a shell takes it; `NAME: value` and `NAME = value` stay start-of-line only, so prose and code that name a token are not read as one.
- 2026-12-22 · issue 28 · The `private-key` rule matches between its markers only what a key holds (base64, blanks, PEM header lines, a written-out `\n`, and the line prefixes of a quote, a diff or a JSON list), not any text. A key whose lines carry other characters is no longer taken whole by this rule; its long lines are still the random-token rule's.
- 2026-12-22 · issue 35 · The board sends a user pane's `query` under a number of its own (one counter for the whole board) and gives the answer back under the number the frame chose, to the frame that asked; the pane's protocol (USER_PANES.md) is unchanged. An answer that arrives after its frame is gone or loaded again stays in the store until the board reloads.
- 2026-12-22 · issue 28 · Correcting the `private-key` line above: between its markers the rule accepts lines that, after at most 40 characters of anything (a tool's line number, `path:3:`, a quote's `> `, a PEM header), are base64 or a written-out `\n`; a fixed set of characters missed a key shown by a tool with a `→` before each line, and the export runs no random-token rule to catch its lines. Text between two quoted markers is still taken when every line of it is 40 characters or shorter. `secret-assignment` inside a line also matches after a quote (`-e "POSTGRES_PASSWORD=…"`).
- 2026-12-22 · issue 20 · Adding to the heredoc line above: the body is also kept whenever the command has a pipe (`cat <<EOF | psql`, `| ssh host`).
- 2026-12-22 · issue 35 · Correcting the line above: a frame's open questions are forgotten when the board reloads the frame, not when a page loads in it (a pane asks before its `load` event).
- 2026-12-22 · issue 28 · Replacing both `private-key` lines above: the rule is a bounded span, at most 8,000 characters between a BEGIN and an END marker, whatever they are. Two rules on what a key's lines look like each left a real key in an export (a `→` before each line; a path longer than 40 characters before each line), and a key left is worse than text lost. Text between two quoted markers less than 8,000 characters apart is still taken; the owner may choose otherwise.
- 2026-12-22 · issue 20 · Replacing the two heredoc lines above: a body is left out only when its reader is `cat` or `tee` and every other command in what is left is one known to run nothing (`cat`, `tee`, `echo`, `printf`, `chmod`, `mkdir`, `cd`, `ls`, `pwd`, `touch`, `true`, `:`), without `sudo` and with no `$` or backtick in it. A list of what might run the body (shells, `eval`, a pipe) missed `./x.sh`, `python3 x.py`, `make`, `psql -f`.
- 2026-12-22 · issue 28 · Owner: the `private-key` rule keeps its 8,000-character cap, and `secret-assignment` stays as widened (its false alarms inside a line, `MAX_TOKENS=4096 cmd` and `-e API_KEY=$API_KEY`, are accepted as they are at the start of a line).
- 2026-12-22 · issue 34 · Adding to the line above: while a screen is open, Enter and Space on a focused button outside that screen are taken and do nothing (the focus can stay on a button behind the screen when the screen is opened from the menu bar).
- 2026-12-22 · issue 32 · The core has one doc-hidden method for tests, `Hub::hold_for_test`, which keeps the hub busy until its value is dropped (the owner's choice, 2026-12-22: without it no test could hold the hub, and the fix could not be seen failing first). No product code calls it.
- 2026-12-22 · issue 13 · Settings has "Copy the board's address with its token" (the owner's choice): the token still never shows in the address bar; it reaches the clipboard only on that click, beside a line that anyone with the address can read the sessions.
- 2026-12-22 · issue 38 · A `history` answer read on a worker for a session the subscription no longer shows is dropped by the hub (same session = same session id). Not a protocol change (a session or a request number in the answer): the board's old request ends by its own timeout, and the panes that asked are gone with the old session.
- 2026-12-22 · issue 9 · The app has Help → "Turn on Claude Code's to-do tools…" (the owner, 2026-12-15 and 2026-12-22): after showing the line and a yes it writes `"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"` into the `env` of `~/.claude/settings.json`, the second write under `~/.claude` after the hook's, with the same rules (asked, atomic, read again after the yes). One item whose name follows the file ("Turn off…" takes the line out), as the hook's, not two items. A value that is not `"1"` is the user's: said, never replaced, either way (not taken: asking to overwrite). App only, no `ccboard init --todos` (the owner).
- 2026-12-22 · issue 39 · The file preview (`file_read`) never reads under Claude Code's folder or ccboard's data folder, whatever the session's folder is (SECURITY.md already said the credentials file is never read; a session started in the home folder made it readable). Not taken: refusing every hidden file or folder (a project's `.gitignore` and `.github/` would go with them); that wider rule is left to the owner.
- 2026-12-22 · issue 39 · A session id never starts with a dot (the hub's `safe_id`, the store's `delete_session`, the HTTP export): `.` named the archive folder itself. A user pane's `select` carries `turn`, `seq`, `call`, `file` only, as docs/USER_PANES.md always said.
- 2026-12-22 · issue 31 · The indexer keeps a copy of each changed call until its flush, so the `calls` table holds every call of a session, not the newest 5,000 the state keeps. Not taken: smaller flushes, which bound the memory but can still miss a call whose result came late.
- 2026-12-22 · issue 38 · A background task's output path runs to the first `.output` on its line, spaces included. The file preview opens only regular files: a pipe, socket or device gets the existing note "cannot read it".
- 2026-12-22 · issue 27 · A second doc-hidden method for tests, `Hub::set_minute_for_test`: the local minute of the day the quiet hours are judged by, in place of the machine's clock (a test never depends on the clock). Not taken: a `HubConfig` field (31 construction sites) or a parameter of `tick_at` (`notify` is reached outside ticks). Notices held for a session no entry follows any more are summed up under that session's id when the quiet hours end; the webhook gets nothing then (it got each notice when it happened).
- 2026-12-22 · issue 36 · A path written with `~` is never judged a temporary one by the risk rules, wherever the home folder is (a home under `/tmp` made `rm -rf ~/Documents` pass unflagged). Not taken: passing a home through `classify` (every check's signature). The never-ending query's test asserts no upper time bound, and the 20 MB carry-over's 50 ms only in a release build: `make test` does not depend on the machine's speed.
- 2026-12-22 · issue 38 · A replay asked for again on the subscription that already shows it is greeted once, with `switched: true`, so the board starts afresh as it did after the two greetings. Not taken: the plain greeting alone, which keeps the board's selection on a turn the restarted replay has not reached. Timing splits a call that runs across a prompt: its time up to the old turn's last event is the old turn's, from the prompt to its result the new turn's; not the whole call credited to the turn of its result, which makes that turn's tools longer than the turn.
- 2026-12-22 · issue 39 · Export: the store's answer is cleared when the Export screen opens and when the button asks, so no click saves an answer it did not ask for. Not built: request matching on the `export` frame (a late first answer after a second click is still saved). Notes: a `notesLoaded` flag per subscription, as `marksLoaded`; the editor takes and saves nothing before that subscription's notes came (what is typed before is not kept, in place of a merge); a subscription other than main asks `marks_get` and `notes_get` when its session frame arrives, since the server answers nothing before. Page pane: `pageUrl`'s returned address is used, so a saved `example.com` loads `https://example.com/`; a refused address stays in the layout untouched.
- 2026-12-22 · issue 39 · A redacted JSON export's second pass runs over the document's decoded strings and keys, never over the JSON text (Markdown, HTML and review keep the text pass); a string under a key that names a secret is the `secret-field` rule's, no second name list. `secret-assignment`: a quoted value runs to its closing quote on the line, `#` starts a comment only as the value's first character. A heredoc body under an unquoted end word is read when a line of it holds `$(` or a backtick; a bare `$VAR` does not count.
- 2026-12-22 · issues 34, 35 · A game gives the keys up when its pane loses the board's focus (it kept the browser's). Escape closes an open filter box wherever the keyboard's focus is. A leaf remembers which selection it has answered, so only a selection made after it was drawn pauses the board. Of the frames sent while disconnected only `layout_put` and `settings_put` are held (the last of each) and sent as the connection opens; the rest is still dropped, since it asks for answers the new connection asks for again.
- 2026-12-22 · issue 26 · The main thread's answer (stop reason `end_turn` or `stop_sequence`, with text, not an API error) forgets the main thread's calls that have no result: Claude answers only when none of its own calls runs, so such a call was cut off (Claude Code killed, then resumed in the same file). A line with no stop reason and a subagent's answer forget nothing, and a subagent's calls stay. A result that still came for a forgotten call would be shown without its call's name; not seen in any fixture. The status reader reads every live file of the folder on each read (once a second per followed session) in place of keeping the first it found.
- 2026-12-22 · issue 39 · The owner's two choices, to be built: (1) a session whose folder is the home folder never has the hidden folders directly under it previewed (`~/.ssh`, `~/.aws`, `~/.config`, …), while a project's own hidden files stay readable; not taken: everything hidden refused everywhere, or nothing. (2) Settings → Import… lists what the file would change and asks before applying, as `ccboard config import` does; not taken: applying at once but leaving `webhook_url` and the archive limits out, or nothing.
- 2026-12-22 · issue 39 · The two choices as built. Home folder: only a hidden *folder* directly under the home folder is refused, and only when the session's folder is the home folder itself; a hidden file there (`~/.netrc`, `~/.npmrc`, which can hold tokens) is still previewed, as the owner's choice named folders. The file list is unchanged: the names show, the text does not. Import: the board lists the settings whose value differs and every layout of the file (a layout's tree is not compared), in the Settings screen itself, no system dialog; a file that changes nothing says so and asks nothing.
- 2026-12-22 · issue 31 · A write to the archive cut short: the recorder remembers how far it noted the archive, always the end of a whole line (`Recorder.noted`); half a line is noted with its rest when that is copied, and a takeover notes up to the last newline. The archive itself is not cut: it stays a copy of the log.
- 2026-12-22 · issue 38 · A line's time (`tailer.rs` `line_ms`, the paced replay) is only the `"timestamp"` of the line's outermost object; one nested deeper (a tool's input, a snapshot) is another thing's time, and a line with none of its own has no time. Still a byte scan that steps over strings, not a JSON parse: the adapter parses the line once, later.
- 2026-12-22 · issue 38 · An import whose file sets `rules.<name>.…` for a name that is no built-in rule is refused whole (`config::plan`, so `ccboard config import`), with the hub's words, and nothing is written. Settings → Import… is not this path: the board sends `settings_put` and `layout_put` frames, and the hub already refused such a setting there. The rest of the file is not imported either. Only a setting whose value differs from the stored one is checked. The check lives in `watch::risk::unknown_rule`, shared with `settings_put`; `settings_put`'s other check (a pane's 64 KB) is still not made by `ccboard config import`.
- 2026-12-22 · issue 38 · A worker that cannot be started (`hub.rs` `spawn_build`) clears its entry's `building`, so the next look for the session tries again. Under no test: a thread spawn cannot be made to fail without a hook in the code, and none was added for it.
- 2026-12-22 · issue 39 · On Home the panes take no key. What still acts there: `h` (it leaves Home), Escape, and the keys that open a screen (settings, sessions, export, help, search), the same set as over a screen (issue 34). Read before that check and unchanged: Enter and Space on a button focused with the keyboard (a Home card), typing in a text box, and the app's Cmd + / − / 0. The focused pane's own keys are not read on Home, so `h` is Home's also over a files pane. Every other key is left to the browser, not taken.
- 2026-12-22 · issue 39 · End behind a screen or Home is the browser's: not handled and not prevented, so the screen scrolls to its end. The pane behind is not told to catch up.
- 2026-12-22 · issue 39 · On the search screen Enter on a button is the button's ("more" loads the next fifty); the screen's own Enter, which opens the marked hit, is for everything else in it. Any button of the screen, not "more" by name.
- 2026-12-22 · issue 39 · The files pane keeps a mark whose file the list no longer shows (`t`, the filter): Enter does nothing while it has no row, and the mark is back when the file is listed again.
- 2026-12-22 · issue 39 · Two files panes on one session: each preview keeps the last `file_read` answer for its own file; the store still holds only the newest answer.
- 2026-12-22 · issue 39 · An answer to a user pane's `query` that no frame waits for (the pane closed, its frame reloaded) is dropped in the bridge as it arrives (`userPanes/index.tsx`: the numbers still waited for, and a subscription to the store), not in the store's `apply`, which does not know who asked.
- 2026-12-22 · issue 39 · Home's "Ended today" goes by `last_update`, the time of a session's last line (SCHEMA); a row without it goes by its start, as all did before. "Older" after a search is the answer minus those rows.
- 2026-12-22 · issue 39 · A `system` / `local_command` line whose text has none of the tags of LOG_FORMAT §4 emits nothing: no prompt, no turn, no notice, no drift count. Its reminders and tagged notices are kept. It was read as a prompt.
- 2026-12-22 · issue 39 · `Skipped` counts at most 64 kinds of unknown shape under their own name (`KINDS_MAX`), the first 64 it meets; every later kind is counted under `other`, shapes included, so the total loses nothing. A kind's name can come from the log, and the counters grew without end.
- 2026-12-22 · issue 39 · `bash <(curl …)` is flagged under the existing `pipe-to-shell` rule, no new rule or name: the splitter gives the command before a `<( … )` the group's last command as what is piped into it. A reader that is also at the end of a pipe keeps the pipe's command unless the group's is `curl` or `wget`. As with a pipe, only a shell that reads a download is flagged.
- 2026-12-22 · issue 39 · Rows a failed index flush kept are tried again at every poll that copies no new line (the recorder's `flush_failed`), and the warning is logged once until a write goes through. Not built: a recorder closed before the retry (its rows come back with the next `index::ensure` or takeover; seen passing in a test that was not kept).
- 2026-12-22 · issue 39 · A `settings.json` in which one of the four events ccboard registers holds something that is not a list is refused by `ccboard init` and the app's Install hook…, and left as it is (`hook_setup::unmergeable`, as issue 30's two shapes). Another event's value is never looked at.
- 2026-12-22 · issue 39 · Token sums saturate at the largest number (the totals, the context size, the per-turn tokens, a turn's output tokens); the forecast adds its growth as floats. A line with absurd counts is still read.
- 2026-12-22 · issue 39 · A main-chain assistant line whose input, cache-read and cache-create counts are all zero says nothing of the context: the gauge, the share and the forecast keep the last size. Its tokens are still added to the sums (its output count is not looked at for this).
- 2026-12-22 · issue 39 · Five redaction rules, each narrow on purpose: the secrets watcher reads command output with them, and a gap is better than prose replaced. `aws-secret-key`: the name `aws_secret_access_key` in lower case, `=` or `:`, a value of letters, digits, `/` and `+` holding a digit with twelve such characters before or after it (in upper case it is `secret-assignment`'s; a name in code has no digit). `password-flag`: `--password=` or `--password `, then a quoted value of four characters or more, or a bare one of four or more with a digit in it that ends at a blank, a quote or the shell's `< > | & ;`; gaps kept: a bare password without a digit, `-p`, `--password-stdin`, a `$VARIABLE`. `curl-user`: `-u` or `--user` with `user:password` on curl's own command; gaps kept: `-u user` alone, a variable, `<user>:<token>`, another program's `-u`. `basic-auth`: `Authorization` then `Basic` and a base64 value with a capital, a digit, `+` or `/` after its first character; gap kept: a value all in lower-case letters ("Basic authentication"). `api-key-header`: `X-Api-Key` then a value holding a digit with eight characters before or after it; gap kept: a key with no digit (a variable's name). The last two match in any case and as a JSON or dict field. All five stand before `secret-assignment` in the list. The watcher's names: AWS secret key, password on a command line, password given to curl, basic authorization, API key header.
- 2026-12-22 · issue 39 · Anonymizing leaves only the user `git` on a host (`git@github.com:org/repo`, `ssh://git@github.com/org/repo`): when a path follows the colon, or `://` stands before it. Any other user (`alice@host:/srv`) and `git@example.com` in a sentence are still `[email]`.
- 2026-12-22 · issue 39 · A redacted export replaces a call's input strings that stand directly under a key naming a secret, as the `secret-field` rule does, and makes the call's line again from the cleaned input (Markdown, HTML, JSON). In the export only: the line the board shows and the stored summary are unchanged.
- 2026-12-22 · issue 39 · On Unix a new archive log, its `meta.json`, the copies of tool results and task outputs and a new database are created 0600 (SQLite gives `-wal` and `-shm` the database's mode). The mode is given at creation only: a file already there keeps the mode it has, also one made 0644 by an earlier build. Windows: nothing changes. Not changed: the folders, the `.lock` and `.keep` files.
- 2026-12-22 · issue 36 · The tests' own review, its choices. A slow-hub test waits 10 s for "session b's frame" or the health answer where the test itself holds the hub (a pipe, a gate, `hold_for_test`), and 7 s where a hung git holds it (`hub_slow_git`, the server's `slow_hub`): git is killed after 10 s (`GIT_TIMEOUT`), so 10 s there could no longer fail. The two big-read tests ask that the longest silence between pongs is under half of the work's own run, a bound relative to the machine, not a count of pongs; the heavy pane query's test allows a silence of 3 s (the query holds 5 s). The server's socket tests wait 10 s for hello, as the server does; only the 4408 test starts its server with 1 s. The board's tests run with `TZ=Etc/GMT+3` (three hours behind UTC, no summer time; `app/vite.config.ts`), so "local, not UTC" can fail on CI's machines too; the tests that depend on it say the zone they expect. Not seen on Windows.
- 2026-12-22 · issue 39 · One frame of a user pane may have four `history` requests and four `query` requests open (`OPEN_MAX`); a further one is answered at once with "too many history requests at once (4 at most)" or "too many queries at once (4 at most)". A query the server has not answered for 30 s no longer counts (`QUERY_WAIT_MS`), or four sent while disconnected would refuse the pane until it is reloaded. Ten `settings.set` a second ("too many settings.set in one second (10 at most)"); two `hello` a second, a further one left out since it has no `req` to answer. Per frame: a frame remade starts its own count.
- 2026-12-22 · issue 39 · An answer to `history` or `query` belongs to the frame that asked. A frame remade since (a reload, an active pane hidden and shown) numbers its requests from 1 again, so the answer is dropped, not given to the new frame; the old frame's open queries do not count against the new one.
- 2026-12-22 · issue 39 · Three pane messages are answered where they were not: `settings.get` reads only the pane's own key, so a name every object inherits (`constructor`, `toString`) gives `undefined`; `settings.set` with a value JSON cannot hold is refused with "settings.set needs a value JSON can hold" and nothing is stored; a `query` limit is sent as `Number.MAX_SAFE_INTEGER` at most (the server gives 1,000 rows whatever is asked).
- 2026-12-22 · issue 39 · The SDK rejects a call (`history`, `query`, `settings`) the board has not answered after 30 s, with "no answer from the board after 30 s" (`ASK_MS`, exported); `connect(channel, { timeout })` gives another time in ms for that pane's calls. An answer in time clears the timer; one after it is ignored. `connect()` itself has no limit: outside the board it still never resolves.
- 2026-12-22 · issue 39 · The board says "copied…" only once the clipboard took the text, and "not copied" when the browser refused or there is no clipboard (`BoardApi.copy` gives the answer; `whenCopied` in `lib/notice.ts`). A copy that gives nothing (a test's stand-in) counts as taken. Not changed: the files pane writes its own " · path copied" beside the file at once; a user pane's `copy` gets no answer, so the pane is not told.
- 2026-12-22 · issue 39 · A user pane's files are served with `sandbox allow-scripts` in their Content-Security-Policy, what the board's iframe says (no `allow-same-origin`): the page opened by itself, as a tab, does not run in the server's origin either.
- 2026-12-22 · issue 39 · A user pane's `.htm` is served as HTML, `.jpg`/`.jpeg`, `.gif` and `.webp` as images, `.wasm` as `application/wasm`, `.txt` as plain text, `.map` as JSON. Any other ending stays `application/octet-stream` with `nosniff`. Serving `.wasm` so does not let a pane compile it: the policy has no `'wasm-unsafe-eval'`.
- 2026-12-22 · issue 39 · `next_label` gives `main` back when no window has that label (it was closed while another was on screen), before any `wN`: the next new window is `main` again, with its layout. Proved on the function; the app was not started.
- 2026-12-22 · issue 39 · A user pane's query runs on a thread of its own ("ccboard-query"), as a turn read again does; only its permission is checked under the hub's lock. The next tick, which the worker wakes, sends the answer, so one window's answers may arrive in another order than its questions (each carries its `req`), and a client gone meanwhile gets nothing. A worker that cannot be started logs a warning and no answer is sent (by reading; under no test).
- 2026-12-22 · issue 39 · A query's answer (a pane's and `ccboard query`'s) holds at most 8 MiB of values (`MAX_BYTES`; a text counts its bytes, any other value 8): past it the query fails with "the answer is larger than 8 MB: ask for fewer rows or shorter values". One text value is cut at 1 MiB (`MAX_VALUE_BYTES`), before it is copied, never inside a character, and nothing in the answer says it was cut. No new dependency.
- 2026-12-22 · issue 39 · The hub's retention never removes a session it follows or replays, nor one in the live list (`running_ids()`, the ones the user's own delete refuses), by age or by size (`clean_archive_except`): a replay has no recorder to hold its session. `ccboard clean` is as it was (`clean_archive`, nothing in use).
- 2026-12-22 · issue 39 · `ccboard ps --kill` kills hard only a process that still has the start time it was listed with: a pid that names a process started at another time is taken as ended (sysinfo 0.37.2 replaces a reused pid's entry on a refresh on macOS and Linux, read in its source; its Windows refresh was not seen to do so). A process killed hard counts as stopped. Exit codes are as they were.
- 2026-12-22 · issue 39 · `safe_id` is one function, `ccboard_core::paths::safe_id`, for the hub and the hook: the hook too refuses a session id with a colon or a leading dot.
- 2026-12-22 · issue 39 · The indexer (`index_file`, behind every reading command of the CLI) leaves a session whose archive lock is held to its recorder, and `reindex` keeps such a session's rows (the recorder writes them). An archive is fed in chunks of whole lines (`archive::CHUNK`) with a write per chunk; the file's size is stored only with the last one, so a run cut short is not taken as current.
- 2026-12-22 · issue 39 · A lock is held only on the file at the lock's path: after `try_lock` the recorder checks that the open file is still the one there (device and inode on Unix; volume serial number and file index on Windows, not compiled here; elsewhere taken as the same) and tries again later when it is not. `remove_free_lock` unlinks only the file it locked. The retention takes a session's lock before its files, removes the lock file last, and leaves a session whose lock a recorder took meanwhile.
- 2026-12-22 · issue 39 · The carry-over hook reads the previous log from its end in blocks (1 MiB, then doubling) and stops at a whole list (`TodoWrite`'s, or one carried over). A task-tools list is built from every create and update, so for it the reading goes back to the log's start, or to a cap of 64 MiB (`TODO_TAIL`): a list made further back than the cap is carried without the items made there, or not at all. Notes that were themselves carried over lose their own "carried over" line before the new one is added.
- 2026-12-22 · issue 39 · `ccboard serve --tailscale` watches `tailscale serve` for 2 s after its start (`START_WAIT`): when it has ended, `serve` stops with "tailscale serve ended at once (…): the board is not on your tailnet" and exit code 1, before the address with the token is printed. A proxy that ends later is still not looked at.
- 2026-12-22 · issue 39 · The home folder's hidden folders are never previewed also when the session's folder is above the home folder (`/Users`, `/`): `home_hidden` holds whenever the home folder is the project folder or under it. Claude Code's `~/.claude.json` joins what is never previewed (`project::never_previewed`): it can hold MCP servers' keys. A hidden file directly in the home folder is otherwise still previewed, as the owner chose on 2026-12-22 (the line of that day above).
- 2026-12-22 · issue 39 · In a JSON export and in a call's inputs, a value under a key that names a secret (the `secret-field` rule's own name part, `SECRET_KEY`) is replaced whole, whatever it holds: the key alone decides, for a value of four characters or more that is not already `[REDACTED…`. The rule's value stops at a blank, a quote, `&` or a backslash, so part of the value stayed. The rule for text is the pattern it was.
- 2026-12-22 · issue 39, after issue 26's line above · Of two live processes on one session, the one shown is ranked by state first (waiting for an approval or an answer, then working, then idle or a status word this build does not know), then by the time it changed; for the status reader and the running list alike. By the time alone, a process that went idle hid one still working.
- 2026-12-22 · issue 39, after issue 38's line on a queued prompt · A call still running when a queued prompt starts the next turn gets its time only when its result comes: the turn that made it the time up to its end (that turn is sent again), the current turn the time since its prompt. A call whose result never comes adds no tool time: it was given the time up to its turn's end at the prompt, so the tools' sum passed the turn's length.
- 2026-12-22 · issue 39 · While a session no entry follows holds notices (quiet hours), the hub reads the settings once a minute of the ticks' own time (`HELD_SETTINGS_EVERY`), not on every tick; the quiet hours are still judged on every tick, by the minute. A setting changed meanwhile reaches these notifiers up to a minute late.
- 2026-12-22 · issue 39, after issue 35's line · What the board holds while disconnected is one `layout_put` per name, the newest, and one `settings_put`, merged (the newer value of a key wins). A refused connection (4403) drops what is held; nothing is held after it or after `close()`.
- 2026-12-22 · issue 39 · A notes pane whose notes have not come says "notes cannot be read" while a `no_store` error is among the board's newest errors. The error names no subscription and no request, so any `no_store` counts, also one another request caused; only the pane changed.
- 2026-12-22 · issue 39 · The `export` frame takes an optional `req`, which its answer and any `error` for it carry. The board sends `export-<n>`, keeps the last one in a module variable (not the screen's state: the screen closed and opened again must still know it), and saves only the answer that carries it; an answer with no id is not saved.
- 2026-12-22 · issue 39 · A user pane's selection leaves out a `call` or a `file` over 4,096 characters (`SELECT_TEXT_MAX`), as it does a value of the wrong kind; the turn still selects.
- 2026-12-22 · issue 39 · `import-ccview` never follows a link: a link in a session's folder is skipped, and a session's folder that is itself a link is not copied.
- 2026-12-22 · issue 39 · An "Exit code N" first line is read as the exit code only from a result with `is_error` true (LOG_FORMAT §5: written on errors only). A background task's output path ends at the first ".output" followed by the line's end, a space, ". " or a last ".": a folder may be named `my.outputs`.
- 2026-12-22 · issue 39 · One rule (`covered`) for a board key, however it came: pressed, or from the app's menu bar or tray (`#key/…`). Behind a screen only Escape's "back" and the keys that open a screen act; behind Home those and Home's own. So Zoom pane, Pane menu…, Catch up, Follow newest and Copy board from the menu bar do nothing while a screen or Home is open. Whether the board's own keys that are not screens should act on Home is open (issues.md 39).
- 2026-12-22 · issue 39 · In the files pane `y`, `Y`, `g` and Ctrl+o take the marked file only while the list shows it, as Enter does; otherwise the open file, else nothing. Ctrl+o also needs its file's row in the list, where its menu is drawn. An Ended today card on Home prints the time of the session's last line; a row without it, and an Older card, the start.
- 2026-12-22 · issue 39 · The board gives up a subscription no leaf shows any more when its layout changes (`dropUnshown`): on the layout alone, since a session shown in a pane is followed a moment before its leaf carries its name. A leaf's own replay that the server refuses (`no_archive`, a subscription other than `main` that is replaying) stops replaying and the strip says "replay refused: …"; any other error leaves the replay as it is.
- 2026-12-22 · 6.3 · A notification's title names the project folder after the title ("Claude needs your approval · demo"), for every kind a session sends: the folder's name the tray shows, from the log's cwd, never its path and nothing from the session. Nothing is added when the folder is not known (a log that has not said its cwd, the budget alert, a summary released for a session no entry follows). The body and the webhook are as they were.
- 2026-12-22 · 6.3 · The sound is one switch (owner, 2026-12-22: "one switch for sound"): the setting `notify.sound`, `"default"` or `"none"`; unset or any other value is the default. `Shell::notify` takes `sound: bool`. The desktop app names the system's own sound: on macOS the literal `NSUserNotificationDefaultSoundName`, on Windows `Default`, elsewhere no name (read in the sources of the versions in `Cargo.lock`: tauri-plugin-notification 2.8.1, notify-rust 4.19, mac-notification-sys 0.6.15). By that source notifications were silent on macOS before; with the default they now sound. Not heard on a real notification. Not taken: a sound per kind. Colours: a system notification takes none; nothing built. The webhook is untouched.
- 2026-12-22 · 6.3 · The duplicate approval notice (the plan's part 1) is not built. The planned skip by call id matches neither real case found: a prompt seen before its call's line is in the log, and a second call logged while the dangerous prompt is open. It waits for a new rule.
- 2026-12-22 · issue 22 · The frame rule is the desktop app's only (owner, 2026-12-22: "yes to 22 app only"): the app starts its server with `frames_own_only`, and the board's page asked for with `app=1` is served with `Content-Security-Policy: frame-src 'self'`, that one directive and no other. Only with `app=1`, because the Help menu opens the same server's page in a browser tab, where the web page pane frames other sites; `ccboard serve` and `panes dev` never send it. In a browser tab a pane's navigation is open by choice. Closed in the app only if its webview applies the directive to a frame's own navigation: not run.
- 2026-12-22 · 6.1b · Version 0.2.0: the five `tests/fixtures/frames/*.json` were regenerated too (one line each, the welcome frame's `version`). The plan listed them as sample data that "compare nothing with the real version"; `dump-frames` writes the real version and `the_boards_frame_fixtures_are_current` compares it, so the test failed until they were regenerated as its message says. Not taken: a fixed version in `dump-frames`.
- 2026-12-22 · issue 39 · A finding sits right after the events of the line that caused it (owner, 2026-12-22): the watchers are fed in `Follower::feed`, per line, not once per chunk, as the archive and the index already make them. Added after a whole chunk, a turn's finding sat after the turns that followed it, in the batch and in the ring, and that turn's kept events had none. `tests/fixtures/frames/claims.json` was regenerated: the two claim findings sit next to their lines, `tail_seq` 6 → 12, the errors slice's first two entries swap; no other frames fixture changed. This was the kept patch `item3-findings-order.patch`, applied and deleted.
- 2026-12-22 · issue 39 · A hidden file directly in the home folder is not previewed either (owner, 2026-12-22), when the session's folder is the home folder or one above it: `~/.netrc`, `~/.git-credentials`, `~/.npmrc`, `~/.pgpass`, `~/.zsh_history` can hold tokens. `home_hidden` now judges the first part of the path under the home folder alone, a file or a folder. One note for both: "a hidden file or folder of your home folder: not read". A project's own hidden files and folders, further down, are still read; the file list is unchanged. This replaces the two earlier lines of the same day that left such a file readable ("The two choices as built" and the one on a session's folder above the home folder).
- 2026-12-22 · issue 39 · `import-ccview` marks to keep the sessions it brings in that are older than the retention's days (owner, 2026-12-22), and says so before its question, also with `--yes`: "N of them are older than D days: they are marked to keep, so the retention leaves them." (for one: "1 of them is older … it is marked to keep, so the retention leaves it."). Without the marker the next sweep removed them and nothing said so. Counted: only sessions ccboard's archive has no log of yet; the days are the stored `archive_days`, 90 when it is not set, no limit (nothing said, nothing marked) when it is 0 or less; the age is the retention's own (the meta's `last_update`, else the log's time). The setting is read only from a database that exists, so a refused import still makes none. Each marker is written with its session's files, not after them all.
- 2026-12-22 · 6.3 · One approval notice for one open prompt (owner, 2026-12-22); this replaces the line above that said part 1 is not built. A prompt is one wait, told by the state's `statusUpdatedAt` (the notifier's `since`). While it is the same, a second approval notice goes out only when it adds "a dangerous command" (the prompt was seen before its dangerous call's line: a plain notice, then the dangerous one), and none after one that said it. A call passed over is not marked as posted and its held finding stays held: a prompt of its own later, or its result, still says it. Without a `since` the rule is the old one, once per call. The webhook gets what the notifier gives. Not checked: that Claude Code moves `statusUpdatedAt` for every new prompt. Not taken: the plan's skip by call id, which matched neither real case.
- 2026-12-22 · issue 39 · Of two ccboard processes on one data folder (the desktop app and `ccboard serve`), one counts a session's hand approval and posts its notices to the webhook (owner, 2026-12-22): the one whose recorder holds that session's archive lock (`speaks_for`). When nobody holds the lock every process posts, as before; an approval is counted only with Recording on, as before, so a process with Recording off beside one that records the session posts and counts nothing. The budget alert is no session's (`speaks_for_all`, `archive::any_held`): it is posted by a process that holds some session's lock, or by each while no lock in the archive is held, so it still goes twice when each process holds a different session's lock, or neither holds any. System notifications are unchanged: each process shows its own. Not built: reading `recording` from the database on each tick, so Recording turned off in one process leaves the other recording.
- 2026-12-22 · issue 39 · Left as they are by the owner (2026-12-22): Enter and Space on a strip button do nothing while a screen is open (a click works; issue 34's test holds); the second kept patch, `item4-timing.patch` (a late task notification's wait), is dropped until it has a design that says where the idle time goes; exit codes get one rule at a version boundary, after v1; hiding the `settings` table from a pane with the database permission is after v1.
- 2026-12-22 · issue 39 · A user pane's `slices` may hold the core's slice names (`state::SLICES`, fifteen) and the two the board adds for a pane, `events` and `status` (`panes::slice_names`); any other name is refused and the refusal lists them. `session` and `system`, which a built-in pane may list, are refused too. A `tileThreshold`, when there, is an object whose `w` and `h` are numbers.
- 2026-12-22 · issue 39 · Those two checks are in `read_manifest`, which also reads an installed pane (`get`, so `list`, `remove`, the hub's list and the query permission). So a pane installed earlier with an unknown slice or a bad threshold is no longer listed by `panes list` or shown by the board, and `panes remove` answers "no installed pane named"; its copy and its `pane:<id>` settings stay until a corrected folder is installed under the same id, which replaces the copy. Read from the code: no test installs such a pane.
- 2026-12-22 · issue 39 · A built-in pane's id is refused by `read_new` (install, `panes dev`, and the command before it asks anything), from the list `panes::BUILT_IN` in the core, 25 ids. Not in `read_manifest`, so a pane installed under such an id before is still listed and can be removed; the board leaves it out as before. The ids are written twice (the board's registry is the other): `app/src/panes/builtin.test.ts` reads the declaration from the Rust source and compares, so the declaration keeps its shape.
- 2026-12-22 · issue 39 · A pane path with a `\` is refused by `good_path` on every system (the manifest's `entry` and a served file): on Windows `sub\.env` passed the hidden-part rule as one part and was then read as a path. Not run on Windows.
- 2026-12-22 · issue 39 · An origin's port is optional for `https://` and `http://` alike: the code already took both, and the doc comment and the refusal now say so ("write https://host or http://host, with :port when it needs one, and no path"). `good_origin` is otherwise as it was: text such as `https://a:b` still passes.
- 2026-12-22 · issue 39 · `ccboard panes remove <id>` deletes the pane's settings (`pane:<id>`), in the command, not in the core's `panes::remove`: only when the database file exists, so it makes none. The key's prefix is the core's `PANE_SETTINGS`, now exported from `protocol`. It prints "removed <id> and its settings" either way. A pane that is not installed loses nothing.
- 2026-12-22 · issue 39 · `panes install --yes` prints "<id>: accepting without asking (--yes): the database, https://…" before the copy, and only when the manifest asks for something, so an update that asks for more shows it. Nothing compares with the earlier install.
- 2026-12-22 · issue 39 · The install question for `permissions.query` names what the database holds: "<id> asks to read ccboard's database: every recorded session, your notes, bookmarks, approvals and ccboard's settings (read-only SQL). Allow?". Words only: what is allowed is the whole database, as before.
- 2026-12-22 · issue 39 · `panes dev` prints "allowed without asking: …" (what the manifest asks for, or "nothing") after its serving line; it still asks nothing. Install's last line is "reload the board if it is open, then add the pane with Ctrl+p → Change pane to… → <title>".
- 2026-12-22 · issue 39 · The board sends `panes` again at each `pane_reload`, whichever pane it names; the server reads the dev folder's manifest for each answer, and a changed entry in the list registers the pane again with a new view. No watcher on the installed panes' folder and no frame to open boards at an install or a remove: from the command line both still need the board reloaded, and a removed pane stays registered until then.
- 2026-12-22 · issue 39 · The SDK's `render` queues its redraw as a task (`setTimeout(draw, 0)`), not a microtask: each message of the board is a task of its own and microtasks run after every one. `stop()` clears a draw that waits. Shown with fake timers under jsdom, not in a browser.
- 2026-12-22 · issue 39 · `Channel.outside` (optional) says there is no board on the other end; `windowChannel` sets it when the page is its own parent, and `connect()` then rejects at once with what to do. A channel without the field connects as before; inside a frame `connect()` still has no time limit.
- 2026-12-22 · issue 39 · The SDK's request counter is the module's, one for the page (for one copy of the SDK in it): two `connect()` calls hear the same replies, so they must not both send a request 1.
- 2026-12-22 · issue 39 · SDK types only: `onSlice`'s handler takes `T | null`; `select` takes `Selected`, the four fields the board passes on (`turn`, `seq`, `call`, `file`); `query`'s `params` is `(string | number)[]`, each still bound as text. Checked by `sdk/pane-sdk/test/types.ts` under the lint (tsc), not by a test that runs.
- 2026-12-22 · issue 39 · `@ccboard/pane-sdk` is 0.3.0 for the day's changes in its behaviour, the 30 s rejection of an unanswered call included (built earlier the same day under 0.2.1), with `render` in a task, `connect()` outside the board, the page's one request counter and the three types. `letter-count-sql` asks for 1,000 rows, the most a query gives. `make examples` runs `pnpm -C sdk/pane-sdk install --frozen-lockfile` first; that line has no test.
- 2026-12-23 · issue 39 · What a test command's result says is one function, `state::testruns::outcome`, read by the tests slice, the turn's label, the claims watcher and the review export: a result that ended in an error is never passed, whatever counts a part of the run printed. The meaning of `tests_ok` in the archive changes with it; an archive indexed before keeps its old values until `ccboard reindex`.
- 2026-12-23 · issue 39 · A command is a test run by the program of each of its simple commands, read behind launchers and a shell's `-c` string (`testruns.rs` `runner`), never by a runner's name somewhere in it (`grep "cargo test"` is none); a build, list or help flag makes it no run. A runner whose summary is not read is listed by its exit status. `go test` counts tests, not packages. A command sent to the background has not passed until its end is known.
- 2026-12-23 · issue 39 · The exit status speaks for a test run only when the runner is the last command of its pipeline, or the command starts with `set -o pipefail`, and the command after it is not `true` or `:` (`testruns.rs` `status_speaks`). With no summary read and a status that cannot speak, the run is neither passed nor failed: `ok` is null, the third state, and it backs no claim. Read from the risk watcher's split of the command (pipes kept, `&&`, `;` and `||` not told apart), so `cargo test && true` reads as masked and `; echo`, `; exit 0`, `$( )` and `if …; then` are not covered. The loops watcher still goes by the exit status.
- 2026-12-23 · issue 39 · A claim is backed only by a passing run with no file-changing call after it; "All checks pass", "All green" and "Everything passes" are claims; a phrase is judged within its own sentence (a "not" in the sentence before says nothing about it). The rules were fitted to the review's lists; on phrases they were not written against some claims are still missed (issues.md 39 has the numbers).
- 2026-12-23 · issue 39 · Sessions the user keeps (the keep marker, or a project in `archive.keep_projects`) do not count toward `archive_max_mb`: removing others never brings a kept archive under the limit. `import-ccview` says before its question when what it brings in is larger than the limit.
- 2026-12-23 · issue 39 · A `.jsonl` in the archive whose name `paths::safe_id` refuses is no session: the retention does not list it, `import-ccview` skips and counts it, the recorder refuses such an id ("not a session id"), the locator takes none from a live file and uses the log's name for a pointer that has one.
- 2026-12-23 · issue 39 · A hub counts as recording a session while its recorder is out on a worker only once that worker holds the archive lock (a flag set as the lock is taken, `hub.rs` `records`), not for any take-over under way: a hub beside another process that holds the lock tries for it every two seconds and would post beside the recorder (`a_process_trying_for_a_lock_another_holds_posts_nothing`).
- 2026-12-23 · issue 39 · `delete_session` takes the session's archive lock itself and holds it until the files are gone, the lock file last, as the retention does; when no lock file can be made (no archive folder) none is held and it goes on.
- 2026-12-23 · issue 39 · Git commands are run with the repository's own config unable to name a program (fsmonitor, hooks, the signature checker, external diff, text converters, the pager, the filters the repository's config and its included files define), `status` with `--ignore-submodules=dirty` and every command with `GIT_NO_LAZY_FETCH=1`: a submodule's uncommitted changes are not listed, and a partial clone's missing objects are not fetched (its commits are still listed). The user's own global and system filters (git-lfs) still run; no git version is checked.
- 2026-12-23 · issue 39 · The server checks `Host` on every route: the three local names with its port and, behind `tailscale serve`, the tailnet name read before the start (`ServeConfig::tailnet_name`); forwarded headers are not trusted for this. Not seen with a real `tailscale serve`: the owner's check.
- 2026-12-23 · issue 39 · rusqlite's `limits` feature is on (the same crate, no new dependency): during a pane's query `SQLITE_LIMIT_LENGTH` is 16 MiB (`MAX_BUILT_BYTES`), and the answer's 8 MiB is counted as the JSON that is sent. At most 8 pane queries run at once over every pane and client (`MAX_PANE_QUERIES`; the board lets one frame have 4 open); one more is answered "busy".
- 2026-12-23 · issue 39 · The data folder is made for its user only (0700 on Unix) and `server.json` 0600; a folder already there keeps its mode (the owner, the same day: leave it, say so in the release notes). With no home folder the data folder is `ccboard-<user>` in the system's temp folder; its owner is not checked (that needs libc). The webhook's post follows no redirect: a 3xx is reported as its status. A pane's install record is not served under another spelling of its name.
- 2026-12-23 · issue 39 · Redaction: where a rule's syntax matches, the value is replaced even when it looks like no secret (`wget --password sha256sum.txt`, `x-api-key: version…`). One function, `names_secret`, reads a name by its words for the assignment rule, the field rule and a call's input: one word must end in a secret's word, the last must not say what is told about it (`token_type`, `secret_name`). `true`, `false` and `null` are no secret; digits under a name whose only secret word is "token" are a count (`MAX_TOKENS=4096`), while `DB_PASSWORD=48291537` is still replaced (the owner, the same day: keep the digits rule). New rules `password-option`, `secret-setting` (a lower-case `password: value` line), `url-parameter`, `slack-webhook`, `npm-token`, `azure-key`; one span is found by one rule. Kept gaps: a flag's bare value with no digit, `mysql -p VALUE` with a blank, a password in a sentence, an unlabelled hex string.
- 2026-12-23 · issue 39 · A pane's manifest opts in to the filter with `filter: true` (`panes/types.ts`); the filter key opens the box only there, and elsewhere the strip says the pane has no filter. While the pane menu is open only Escape and the menu's own key act; the menu bar's keys are silent behind it.
- 2026-12-23 · issue 39 · Escape always leaves a text field and then does what Escape does (under a screen or the pane menu the field goes with it); the filter box keeps its own Escape. From a field only a chord with Ctrl or Alt that is a board-scope action acts, never one with Cmd, never Ctrl+a, c, v, x or z, never a pane's own key. (Narrowed the same day to one-line fields: the owner's line below supersedes "from a field".)
- 2026-12-23 · issue 39 · A scroll down restarts the pause's 20 s only while the board is paused and the scroll stops short of the bottom; a list that follows is not paused by a scroll down. With CapsLock on and no Shift a letter is read as the small one (`f` stays catch up); with Shift it is as typed. During a replay no session tab is marked "on the board", so a click on the replayed session's own tab leaves the replay. A `no_store` answer to `settings_get` counts as the settings having come, empty (`transport/connect.ts`), so the app's window subscribes with no database. Settings → Keys' "default" refuses a clash as an edit does.
- 2026-12-23 · owner · In a multi-line editor (a textarea or an editable element: the notes editor) only Escape is the board's; every other key is the editor's, and the notes editor reads its own new-entry key. Alt+arrows and the board's Ctrl chords act from one-line fields (`input`, `select`) only. This supersedes the line above's "from a field": on a Mac Option+arrows move the caret by a word, and Ctrl+p, Ctrl+y, Ctrl+w are the typist's (`Shell.tsx`, the key handler and `actsFromField`).
- 2026-12-23 · issue 39 · Theme: coloured text on a selected row takes colours re-declared under `.selected` in each theme; a field's edge is `--border-control` (dark `#5c6c82`, light `#7c8ca2`); keyboard focus is `:focus-visible`, a 2 px accent outline offset -1 px, on every control; the small buttons take clicks on 24 by 24 px through `::after`, without growing. `theme.css.test.ts` computes the contrasts from the style sheets and fails on any `var(--name)` neither theme defines.
- 2026-12-23 · owner · Of the visual audit's ten proposals only the third is built: the delete confirmation's edge (`.sessions-confirm`) is `var(--find-danger)` (`--state-error` was defined nowhere, so it showed the accent). The other nine wait.
- 2026-12-23 · issue 39 · The `cost` slice sends no `set`: an API message sends an `upsert` keyed by its turn number (that turn's entry of `per_turn`) and one keyed `totals` (every other field); any other change sends `totals` alone. The hub's coalescing drops earlier deltas at a `set`, and the whole slice per message made state building quadratic in turns. A follower that catches up builds no deltas (`State::absorb_all`).
- 2026-12-23 · issue 39 · Turns are costed at one price table, replaced when a model's price moves by half a percent (`REPRICE_SHARE`) or a model gains or loses a price: an estimate can lag the saved total by up to 0.5 % (the owner, the same day: keep it). Tokens of a model the saved total has no price for get no estimate: the turn's cost is absent, not $0.00, and the slice carries `unpriced_tokens`.
- 2026-12-23 · issue 39 · A tool kind's time is the time at least one call of that kind ran (calls side by side count once), so kinds can add up to more than the turn; the model's time is the turn's length less the time any tool ran. A turn's end is its latest timestamp: it never moves back.
- 2026-12-23 · issue 39 · A panic in the hub's tick is caught per tick (not per entry) in `Hub::tick_at`, under the lock, and logged once per run of failures. After 5 failed ticks in a row (`TICK_FAILURES_MAX`) every client gets the error `tick_failing` and is dropped, and a new connection gets a closed queue with no welcome until one tick runs to its end. No new frame type. The tick no longer takes the database out of the hub. A hung or dead tick thread is not detected, only a panic. Test seam: `Hub::panic_polls_for_test`.
- 2026-12-23 · issue 39 · `notes_set` and `marks_set` sent with no connection are held by the transport, one per kind, subscription and session (the newest), and sent when the server's `session` frame says the subscription follows that session again; the last writer wins; they are dropped on a refused token. "saved" and "bookmarked" mean the server's `notes` or `marks` answer came back with what was sent. No frame added: a write that fails answers nothing, so the editor stays on "saving…" (a request id and an error would be a protocol change).
- 2026-12-23 · issue 39 · The preview's home rule goes by the file's place under the home folder, not by the project's root: a hidden file or folder of home is never previewed, also when the session runs inside it (a session in `~/.config/nvim` previews nothing), and a project's own hidden files are. Of `~/Library` only `Application Support`, `Keychains`, `Cookies`, `Mail`, `Messages`, `Containers` and `Group Containers` are closed, since `Developer`, `Mobile Documents` and `CloudStorage` hold projects; on Windows `~/AppData` but `AppData\Local\Temp`, read because the hub's tests run with the real home and the temp folder. Names are listed; the text is not read. Not run on Windows.
- 2026-12-23 · issue 39 · The risk rule tables are no longer the reference's verbatim: `watch/risk.rs` and `watch/risk/families.rs` are the list, `tests/risk.rs` the cases. 22 built-in rules added (`families.rs`); a rule is judged by what the command runs (text it carries, dry runs and questions are not flagged); the SQL rules read only what may run SQL; a `$( )` stays in its word; `publish` is a caution, marked and not announced. No built-in rule is named `terraform-destroy` or `npm-publish`, the names the rules file's examples use; a user who silenced their own `terraform-destroy` rule is now told by `infra-destroy`.
- 2026-12-23 · issue 39 · What one user pane's frame may ask is one table, `LIMITS` (`userPanes/index.tsx`): copy 3 a second and 1,048,576 characters, taken only from the focused pane or a frame with the keyboard focus; `settings.get` 20 a second; `select` and `found` 50 a second each, a further one left out; 20 errors a second. A refusal for a limit names it and the SDK rejects with a `LimitError`. `copy()` now returns a promise; the SDK's version is not bumped (the owner's: 0.4.0 suggested). A new SDK on the released 0.2.0 board: `copy()` rejects after 30 s although the text was copied.
- 2026-12-23 · issue 39 · `release.yml`: `scripts/check-version.mjs` is the first job (the tag must be the version in `Cargo.toml`, `tauri.conf.json` and `package.json`, a suffix as `-rc.1` aside; `make lint` runs it without a tag); the build is `--locked`; the compiler is the channel `rust-toolchain.toml` names, read from that file; `contents: read` but for the jobs that upload, the checkout keeps no token; a `checksums` job adds `SHA256SUMS.txt` to the draft with `gh`; a tag with a `-` makes a pre-release. The sums say a download is complete and unchanged; they are not a signature. The workflow was not run: the next tag is its first run, and a test tag as `v0.0.0-test` now fails.
- 2026-12-23 · issue 39 · Command line: `hook` and `measure` are hidden from `--help` and work as before; every command's `--help` ends with examples, each parsed by a test; `init --yes` adds the hook without asking (`init --print --yes` is a usage error); every `[y/N]` takes `y`, `Y` or `yes` through `answer::is_yes`.
- 2026-12-23 · owner · An unknown value for `stats --format`, `grep --in` or `export --only` is an error that names the known ones. Exit codes stay as they are (one rule at a version boundary, after v1).
- 2026-12-23 · owner · Push `dev` and open the pull request once the full check passes; never merge. A test that fails only under load does not stop the push: it is named at the top of the pull request.
- 2026-12-23 · owner · Go ahead with the last leftovers batch, and with two of the architecture review's changes, each in its own commits: one owner per data folder (change 4) and ids for layout leaves (change 2).
- 2026-12-23 · owner · Kept as built: the digits rule of the redaction, at most 8 pane queries at once, the cost estimate's lag of up to 0.5 %. No compiler pin for now. An existing data folder's permissions are left as they are and the release notes say so.
- 2026-12-23 · owner · CHANGELOG gets a `0.2.0-rc.1` heading and keeps Unreleased above it. `gh pr merge` is removed from the tracked `.claude/settings.json`. The three policy sentences of the wiki's builder pages stay.
- 2026-12-23 · owner · The wiki waits: its pages are updated for these fixes, the owner creates the first page and says the word before anything is pushed there.
- 2026-12-23 · issue 39 · Version checks (the architecture review's change 1). The schema is version 2 (`sessions.indexer`). A database whose schema is newer than `SCHEMA_VERSION` is refused, not opened read-only: every command says "this data folder was written by a newer ccboard (schema N; this one knows M): …" and exits 1, `ccboard serve` does not start, the hook does nothing and exits 0, and the app starts without a store, records nothing and says why on the strip. The released 0.2.0 has no such check, so a downgrade to it still runs.
- 2026-12-23 · issue 39 · Each session's index row says which indexer wrote it (`index::INDEXER`, 1); a row from an older indexer is rebuilt from its archive the next time the index is brought up to date, a newer one's is left alone: stale means older, not different. The app does not re-index at start; the command line's query commands and a recorder's take-over do, so a user of the app alone never re-indexes (open, the owner's: it needs one owner per data folder first).
- 2026-12-23 · issue 39 · `hello.v` and `welcome.v` are the protocol version, still 1, read on both sides: the server closes a hello of another version, or of none, with 4426 after the token check; the board then stops, does not reconnect and says the page is from another version of ccboard: reload. A delta op, a slice or a frame type the board does not know is ignored with one warning, never written. The released 0.2.0 board retries for ever on 4426.
- 2026-12-23 · issue 39 · Every layout leaf has an `id` (`l1`, `l2`, …; 1 to 32 letters, digits, `-` or `_`), given when the layout is read (`layout/tree.ts`): a new leaf takes one more than the highest number in use; an id is kept through a split, a close, a move and a resize and saved with the layout; a layout saved without ids, or with one missing, malformed or repeated, gets them when it is loaded, the same ones each time. Change pane to… makes a new leaf with a new id. The server stores the tree as given and does not read it; an older board ignores `id` and saves the layout without it (the architecture review's change 2).
- 2026-12-23 · issue 39 · The board draws the leaves as one flat list keyed by leaf id, each placed by its rectangle, so a split, a close or a move mounts no other pane again. The focus, the zoom and a pane's filter are kept by leaf id; the guess that put them back by view or by place is gone. A filter stays while the same leaf shows the same view: it no longer follows its view across a layout load. Tab order after a split is by id, not by position. Left: an id can be used again after its leaf is gone; a tree written by hand without ids is known by its paths. Nothing was seen in a window (jsdom).
- 2026-12-23 · issue 39 · A lint, build or type-check claim is backed by a run of the tool, found as test runs are (`testruns::programs`: the program of each simple command, behind launchers and a shell's `-c` string), not by a command that names it; a help or version flag backs nothing. Of package scripts only `npm run build`, `pnpm build` and `yarn build` count as a build (`pnpm run build`, `yarn run build` and `bun build` back nothing, as before); any `make` counts; `cargo clippy` is lint.
- 2026-12-23 · issue 39 · The tests pane's head, trend and the title's counter describe the last run of any kind, and "N runs, G green" counts every run; a run nobody knows the result of is dim in the trend. The board's text summary says the last run in the pane's words: the wording is one module, `panes/tests/data.ts`, shared with `lib/summary.ts`.
- 2026-12-23 · issue 39 · A log line refused only for a lone surrogate escape (an emoji cut in half) is read again with each lone escape replaced by U+FFFD (`adapter/claude/surrogates.rs`); a valid pair and an escaped backslash are left. Made-up lines only: none was seen in a real log. `adapter/claude/todo.rs` and `follow/locator.rs` parse lines themselves and still drop such a line. The recorder makes the data folder for its user only when it is the first to write there; `import-ccview` needs no change (the database's open makes the folder first: by reading).
- 2026-12-23 · issue 39 · `@ccboard/pane-sdk` is 0.4.0: `copy()` returns a promise that resolves when the board took the text and rejects when it refused it (a `LimitError` for the copy limit, a plain error for a pane the user is not in). The package is private and nothing was published; a pane keeps the SDK copy it was installed with. On a board from 0.2.0, which never answers a copy, the promise rejects after 30 s although the text was copied.
- 2026-12-23 · issue 39 · Dead code removed: the board's `tailSeq` (written at each frame, read by one assertion), `index::parse_with_watchers` (no caller since `index_file` feeds a chunk at a time), `state::calls::COMMAND_LINES` (the commands pane has its own in `panes/commands/Full.tsx`). Kept: `follow::Options.tail` (three follower tests exercise it and its removal touches the hub and the command line: the owner's call) and the column `turns.tests_failed` (it is schema, and a pane's SQL can read it).
- 2026-12-23 · issue 39 · The contract between Rust and the board is tests, not generated code (the architecture review's change 6): `crates/core/tests/contract.rs` keeps `tests/fixtures/contract.json` equal to the core's own enums, constants and functions, and `app/src/contract.test.ts` reads that file, the Rust sources as text, the SDK and `docs/USER_PANES.md`. Four facts are pinned as relations, not as equal numbers: the board pings at least twice within the server's silence limit; the board keeps at least the server's first page of events; the SDK's `ASK_MS` equals the board's query wait; that wait is no shorter than the server's query time limit. One generated source for both sides is left for later. CI's path filter skips `docs/**` and `*.md`, so a change to USER_PANES alone does not run the board test that reads it.
- 2026-12-23 · issue 39 · An opened entry draws at most 1,000 lines (`OPEN_LINES`, one constant in `panes/diffs/index.tsx` and one in `panes/commands/Full.tsx`): a diff the first 1,000 of each file, a command the last 1,000 of its output; Enter again shows all, once more closes; copy takes all; a filter with a match in the part left out says so (diffs: the header counts the matches) or shows the whole (commands). A cap, not a nested virtual list: find marks the n-th `<mark>` in the entry's DOM, and `VirtualList` is its own scroll container. A message's Markdown is parsed once per text. Nothing was seen in a window: the on-screen change is the owner's to confirm, and each of the four commits can be reverted alone.
- 2026-12-23 · issue 39 · One owner per data folder (the architecture review's change 4): of the long-running ccboards on a data folder the first holds an advisory lock on `<app dir>/owner.lock` (`store/owner.rs`, the recorder's primitive: the system lets it go when the process ends, the file stays and is never removed) and is the owner. Only the owner records, applies the retention, deletes sessions, counts hand approvals and posts to the webhook. Any other is a guest: it follows and shows, notifies, and writes notes, bookmarks, settings and layouts. A guest keeps its Recording setting (it is not `forced_off`) and tries for the lock every 2 s (`archive::RETRY_LOCK`, in `Hub::try_own`), so ownership moves without a restart.
- 2026-12-23 · issue 39 · A hub that never records (`ccboard serve --no-record`) does not take `owner.lock`; alone on the folder it deletes and posts as before (it takes the lock for the length of a delete, `Hub::own_for_now`), beside an owner it leaves both to it. A guest's `sessions_delete` is refused with the error `not_owner` ("another ccboard owns this data folder: delete it there"), not run under the session's lock. No field was added to `welcome`: the `recorder` frame's `stopped` says a guest records nothing. `ccboard clean --archive-days` beside an owner prints a note and proceeds, leaving sessions that run or are being recorded; a refusal without `--force` is the owner's decision. When the lock file cannot be opened, the hub acts as the folder's only ccboard.
- 2026-12-23 · issue 39 · The trade-off of one owner, for the owner to confirm: a hub records only the sessions its own boards follow, and a guest records nothing, so a session open only in a guest's board is neither recorded nor posted to the webhook while an owner runs (before, the guest would have recorded it). Making the owner record what it does not follow is a redesign and is not built. Not built either: the owner's re-index at start (`index_file` indexes without the session's lock), a guard for `server.json`, which a guest still overwrites.
- 2026-12-23 · issue 39 · The board waits 5 s (`ANSWER_WAIT_MS` in `lib/req.ts`, as long as Export waits) for the answer to the notes or the bookmarks it sent on an open connection, then says "not saved: no answer"; nothing is sent again on a timer: the next keystroke, or a connection that comes back, sends. A `notes` frame is the answer to what was sent only when its text equals it (or, since the request ids below, when it carries the request's `req`), whether the editor is shown or not.
- 2026-12-23 · issue 39 · In Settings → Keys a key's "default" button no longer refuses when another action has taken that key: that action goes back to its default too, and a line names it, so a swap can be undone (this supersedes the refusal of the line of the same day, commit `f99986f`). Keys from the saved settings or an imported file are checked as an edit is (`keys.ts` `checkedKeys`): one that clashes is not used, its action is on its default, and Settings says which and why; nothing is written back on load.
- 2026-12-23 · issue 39 · A keydown with `isComposing` or key code 229 is never a board key (`keys.ts`): while an input method composes, every key is its own, Escape and Enter included, in the board, the filter box, the pane menu and Search. With Shift held a letter is its capital whichever case the platform sends with CapsLock on (this supersedes "with Shift it is as typed" of the same day's line); CapsLock alone still folds to the small letter. A game's focus ring is 2 px as every other.
- 2026-12-23 · issue 39 · Request ids on requests that save (the architecture review's change 5): `notes_set`, `marks_set`, `layout_put`, `layout_delete` and `settings_put` take an optional `req` and are then answered exactly once, with their usual answer or an `error`, both carrying the `req`; without one they behave as in 0.2.0. The protocol version stays 1. New error codes `write_failed` and `read_failed`; their messages never carry the database's words (those stay in the debug log). The board's `req` is the page's one counter (`lib/req.ts`); it sends one with notes and bookmarks and says "not saved:" with the server's message at once. This supersedes "a failed write answers nothing, so the editor stays on saving…" of the same day's line for a server that knows `req`; a server that sends none back is waited on for the 5 s above.
- 2026-12-23 · issue 39 · Accessibility: `inert` is not used (the webview of macOS 10.15 lacks it): a screen and the pane menu take the focus as they open, keep Tab inside and give the focus back as they close by `lib/dialog.ts`, and the strip stays clickable above a screen. `.screen`, `.menu` and `.sessions-table` take the focus by program and show no ring. The focused pane, the selected entry, every notice and the connection lost or back are said through one always-mounted polite live region (`shell/Announcer.tsx`, `lib/announce.ts`; 150 ms after the last change, after a key or a click only), not by moving the DOM focus. A control in Settings is named by the words beside it and carries its settings key as `name`. Nothing was heard in a screen reader.
- 2026-12-23 · issue 39 · Platform fixes made from macOS, none run on Windows or Linux: every program the core starts is made by `ccboard_core::process::command`, which opens no console window on Windows. Install hook… from an AppImage is refused ("install the .deb package to use the hook"), as from a translocated app: the AppImage file starts the app, not the `ccboard` command, so `$APPIMAGE` is not used (the owner may prefer otherwise). A character typed with AltGr is that character, also where AltGr is reported as Ctrl+Alt. The hook command's quoting on Windows is not changed until the shell Claude Code runs hooks through is known, and there is no guard for a Linux desktop without a tray.
- 2026-12-23 · issue 39 · A session's delete removes its files before its index rows are final (the rows go in a transaction that commits only once the files are gone) and stops at the first file that stays: the answer is the error `delete_failed` naming the file, the session keeps its rows, meta and keep marker and can be deleted again, and the retention does not count it removed (`archive::Refused::Left`). The risk rules read `C:/…`, `C:\…` and Git Bash's `/c/…` as one folder when comparing with the project (`risk.rs` `drive`); a Windows temp folder is not "temporary", so `rm -rf C:/Users/me/AppData/Local/Temp/x` is a danger. An anonymized export takes a Windows home and user name out in the `/`, `\` and JSON `\\` spellings.
- 2026-12-23 · issue 39 · The risk reader's bounds: of one Bash command the first 10,000 simple commands are read (`risk::SEGMENTS`), a command looks 64 commands back along a pipe (`FEEDERS`), and 64 variables set to a `mktemp` folder are followed (`TEMPS`); a pipeline is read in a loop, not by recursion. What lies past a bound is not judged and no finding says so: a debug-log line does. A word after `--` or between single quotes clears no command and runs none; `--help` and `--version` never clear `rm`.
- 2026-12-23 · issue 39 · When the exit status speaks for a test run (`testruns.rs` `status_speaks`, now read from the commands' own joiners): the runner ends its pipeline (or the command starts with `set -o pipefail`), only `&&` joins what follows it (after `;`, a line's end or `||` the next command's status is the line's, unless the command starts with `set -e`), it is not sent to the background, and it is not negated or a condition (`!`, `if`, `while`); a `-c` string, `eval` and `ssh`'s line are read the same way, and a run captured alone in an assignment (`OUT=$(cargo test)`) speaks. This supersedes the same day's line where it says the split does not tell `&&`, `;` and `||` apart: `cargo test && true` speaks, `cargo test; echo done` does not. Output that says the build broke (`error: could not compile`; a compiler error code when no summary was read) is a failed run for cargo and make whatever the status says.
- 2026-12-23 · issue 39 · A summary that counts no test (every test filtered out or skipped) gives `ok` null, the third state already there, not a new one: the pane and the board's text say "ran no test; result not known" (`panes/tests/data.ts`), the review export "result not known (no test ran)". `mvn -DskipTests` and `gradle -x test` are no test run. Test runs are also seen captured in `$( )`, in a container, over `ssh` and behind wrappers (`caffeinate`, `time`, `nix develop -c`, `mise exec`, `direnv exec`). A command whose non-zero exit the log marks as accepted still backs a claim.
- 2026-12-23 · issue 39 · A change to a `.md` file after a passing run does not unback a claim (`claims.rs`: the to-do list and the changelog are not what a check ran on); any other file does. The agent's choice in its own commit: the owner may drop it.
- 2026-12-23 · issue 39 · A panic in one follower's turn of a tick is caught by itself and the rest of the tick runs; the tick still ends as failed and counts toward the five in a row (per tick, not per follower: this keeps the same day's supervision line). What the panicking follower had read reaches no client as events. A panic inside `Follower::poll` still loses the rest of that chunk, and five failed ticks still drop every client of every session.
- 2026-12-23 · issue 39 · The server's `Host` check: `127.0.0.1`, `localhost` and `[::1]` are this server at any port (the port in `Host` is the one the browser asked for, which differs behind a forwarded port), and `ccboard serve --allow-host` adds a name (`NAME` at any port, `NAME:PORT` at that one only); with `--tailscale` the tailnet name as before. This supersedes "the three local names with its port" of the same day's line. `origin_ok` believes `X-Forwarded-Host` only when it is the tailnet name or an allowed host (`access.rs` `Names::has`), never from anyone else.
- 2026-12-23 · issue 39 · The preview's refusals compare what a folder is (device and inode, `project.rs` `same_place`) on Unix, not only its path, so a second path to a folder never previewed (`/System/Volumes/Data/…` on macOS, a link) is refused too; on Windows the path alone decides. A hard link to a pane's install record is not served (a test; the code was already so).
- 2026-12-23 · issue 39 · Redaction, by name: "tokens" in a name is a secret's word of its own kind, judged by the value (a secret's look and no count); a name about a secret (`…_FILE`, `…_ENV`, `…_VERSION`, `token_type`) is replaced only when the value is a secret by itself; `PASS` and `PWD` count only in a name of two or more words (`DB_PASS`, `MYSQL_PWD`; never `PWD` alone or `PASS:`), and not for a folder, a `$VARIABLE` or a number (`redact.rs` `named`, `Named::holds`). New rules: `gitlab-token`, `digitalocean-token`, a Slack app token, `cookie` (a `Cookie:` header's whole value, a `Set-Cookie:`'s first), `netrc-password`, the `.npmrc` credentials, `name=value` inside a line, a Kubernetes or compose `name:`/`value:` pair. Finding and replacing take time in proportion to the text. Trade-offs kept: a `Cookie:` header is replaced whole, a name like `LINT_PASS=skipped` is replaced, `;token=…` in an address is taken.
- 2026-12-23 · issue 39 · Without a home folder the data folder is `ccboard-<user>` in the temp folder, and now only when that name is not there yet or is this user's own: one that is a link or another user's is not used, the data folder then sinks to `/dev/null/ccboard` (nothing can be made below a file, so nothing is saved) and stderr says so once. This supersedes "its owner is not checked (that needs libc)" of the same day's line: the user id is learned from an empty probe file `.ccboard-owner-<pid>-<n>` made and removed in the temp folder. Unix only.
- 2026-12-23 · issue 39 · `paths::safe_id` also refuses a session id that ends in a blank or a dot (Windows drops them from a name's end). The git pane says "git N.M is too old for the git pane (2.26 needed)" when git cannot answer `git config --show-scope`, and runs no git command then; git 2.26 to 2.30 ignore one of the overrides, so a repository's filters would run there (open: the owner decides whether the minimum becomes 2.31). Each of git's `-c` overrides is held by a literal list in its test (`git.rs`), since no marker file is reachable for one line alone; the security review's nine marker scenarios (12 s) are not in the suite.
- 2026-12-23 · issue 39 · A user pane's SQL has limits of its own (`store/query.rs` `query_pane`), tighter than `ccboard query`'s: the time limit is asked between the steps of SQLite's program and neither it nor `sqlite3_interrupt` stops one function call or the calls of one row (tested), so the size of a step is bounded instead. `SQLITE_LIMIT_LENGTH` is 1 MiB: the cost is that a stored text longer than that cannot be read from a pane at all, where it was cut at 1 MiB (a lower limit would refuse ordinary long prompts). Columns 64, statement 8 KiB and a program of 680 steps (`SQLITE_LIMIT_VDBE_OP` 1000: the calls of one row are not interrupted and their values are held until the row is done; the longest row then measured was 1.3 s and 131 MiB), `LIKE`/`GLOB` pattern 100 bytes and ten of them a statement (an authorizer counts), nothing attached. Measured in a release build: `LIKE` over 1 MiB with a 100-byte pattern 0.2 s, with SQLite's 50,000 bytes 78 s.
- 2026-12-23 · issue 39 · rusqlite's `functions` feature is on (no new crate): on a user pane's connection `instr`, `replace`, `trim`, `ltrim` and `rtrim` are ccboard's own (`store/query.rs` `pane_functions`). SQLite's compare every place of one argument with all of the other inside one call that no time limit or interrupt reaches (release build: `instr` over 1 MiB 21 s, `trim` with a set over 128 KiB 22 s); a length limit low enough for them (about 16 KiB) would refuse ordinary stored prompts, and refusing the functions would break the example pane `letter-count-sql`. Ours answer as SQLite's (a test compares over 2,000 expressions) and differ only in refusing a real number as an argument and text that is not UTF-8 (`instr` takes two blobs that are not, when short). `ccboard query` keeps SQLite's own.
- 2026-12-24 · app icon · The app's icon is the owner's choice of 2026-12-24 ("J2"): a board whose main pane is a face, two C's for eyes and a smirk, with three small panes below, one lit. The drawings are `app/src-tauri/icons/source/` (a simpler one for 32 px and below) and `scripts/app-icons.sh` draws every file from them; the macOS one keeps Apple's margin (824 of 1024). Three web searches found no similar logo; no trademark search was made. The tray's state dots are unchanged.
- 2026-12-24 · name · The app is CCVista (owner, 2026-12-24: "yes go ahead with the rename to CCVista"), because another Claude Code dashboard in Rust is called ccboard (github.com/FlorianBruniaux/ccboard, on crates.io since 2026-02-11). `CCVista` where people read it, `ccvista` for the command, crates, folders and variables; bundle id `com.felipeburry.ccvista`. No package, repository or product of that name was found on 2026-12-24 (a web search, not a trademark check). The lines above, `docs/archive/`, the released changelog sections and the 0.2.0-rc.1 notes keep the old name.
- 2026-12-24 · name · The old data folder is moved, not copied (`crates/core/src/legacy.rs`): a rename is whole or not at all, and the archive can be 2 GB. Only a folder with `ccboard.sqlite` counts, since another program has the name. While old data waits (ccboard runs, or the move failed) the app and the commands that use the data folder stop with the reason and the hook does nothing: a new folder made then would hide the old data. `CCVISTA_DIR` set: nothing is moved. Old names still understood: the hook's command, the settings file's key, the carry-over's first words. Not kept: `CCBOARD_…` variables and the pane messages' `ccboard: 1` (SDK 0.5.0).
- 2026-12-24 · 6.1c · CHANGELOG gets a heading per pre-release that was tagged: `0.2.0-rc.2` holds its text as it was at that tag (the old name included), `0.2.0-rc.3` what came after; Unreleased stays above, empty. A pre-release's notes are `docs/release-notes/<version>.md`, whole pages for a tester who has none of the earlier ones. The release's title says CCVista (`release.yml`).
- 2026-12-24 · owner · Rust is pinned to an exact version, 1.100.1, in `rust-toolchain.toml` (before: `stable`, and "No compiler pin for now" of 2026-12-23): Rust 1.101.0 came out that day and its new lints failed pull request 46 on code that had passed an hour earlier. `ci.yml` and `bench.yml` read the version from that file, as `release.yml` did. A new Rust is taken on purpose, some weeks after its release, sooner for a security fix that concerns this app.
