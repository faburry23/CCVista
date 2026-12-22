# Issues

> **Live detail.** Status is in [TODO.md](../../TODO.md) (Known issues); this file keeps what
> was seen, found and fixed. An issue closes only when the owner confirms it gone.

Problems seen while using ccboard, kept here until the owner confirms them gone. A fix
in the code does not close an issue: the owner's check does.

Closed ones: [archive/issues.md](../archive/issues.md).

## 4 to 19. Found in the owner's test of e390165 (2026-12-15)

Seen by the owner in the app; not looked at in the code yet unless said. Each becomes an
issue of its own when worked on.

- **4. Home: this session's card shows $0.** The card of a long session (this
  conversation, title "pnpm not found") shows a cost of 0 while a new session's shows
  15 ¢. The `live` frame carries `cost_usd` only for a session the hub follows (PROTOCOL
  `live`); whether 0 means "not followed" shown as a cost is to find out.
- **5. Home: a session that ends while its tab is closed disappears.** On Home, with the
  second session's tab closed with ×, `/exit` in it: no message, and its card goes. With
  its tab open the same end shows ENDED and the resume command. The owner expects the
  card to stay and behave the same way (ENDED, Copy resume command).
- **6. Linked board: the turns highlight stays behind after `f`.** Scroll the messages
  pane (small): the board pauses and the other panes follow; after a little scrolling
  messages loses the focus; `f` brings every pane to the end, but turns keeps the turn it
  was moved to highlighted until messages is clicked again. Maybe cosmetic.
- **7. Filter: Esc jumps to an unrelated turn.** (Seen again 2026-12-16: Esc closes the box
  and the pane loses the line the find was on.) `/` "help was missing" in messages goes to
  turn 15, scrolling works; Esc to close the filter moves messages to turn 3, and the
  linked panes do not move with it.
- **8. Files opens on the last touched file.** The files pane opens on TODO.md; the owner
  wants the list of files first, to pick one and open it. A wish as much as an issue.
- **9. To-dos stays empty.** The owner's understanding: Claude Code writes its to-do list
  only with `CLAUDE_CODE_ENABLE_TODO_TOOLS=true`. To find out (LOG_FORMAT, the made-up
  fixtures, never a real log): which tool the current Claude Code uses for its list; then
  read that tool, or offer the variable. Setting it means writing Claude Code's
  `settings.json` `env`, which only `ccboard init` / Install hook… may do, after asking
  (CLAUDE.md: read-only toward Claude Code).
  Seen the same day: this repository's Claude session (Opus 5.5, Claude Code of
  2026-12-15) has no to-do tool at all (none among its tools or its deferred ones), so it
  cannot write a to-do list for the pane to show: the pane is right to stay empty, and the
  question is only whether Claude Code is asked to turn its to-do tool on.
  - **Decided by the owner (2026-12-15):** ccboard never starts `claude` (CLAUDE.md:
    read-only toward Claude Code). Instead, an item of its own, separate from Install
    hook… and optional, that writes only the to-do setting into Claude Code's
    `~/.claude/settings.json` `env`, after showing the change and asking, and an item that
    takes it out again (the same exception as `ccboard init`: a write under `~/.claude`
    with the user's permission; a DECISIONS line with it). Not to be built until the owner
    says so.
  - **Verified in Claude Code's documentation (2026-12-15):** the variable is
    `CLAUDE_CODE_ENABLE_TODO_TOOLS`, value `1` (not `true`); it turns the task tools on for
    every model (by default only some models have them); Claude Code v2.1.233 or later
    (code.claude.com/docs/en/env-vars.md). `CLAUDE_CODE_ENABLE_TASKS=0` goes back to the
    old `TodoWrite`. Settings files take an `env` block ("An `env` block inside a settings
    file is an ordinary key", code.claude.com/docs/en/settings.md), so
    `{"env": {"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"}}` in `~/.claude/settings.json` applies to
    every session however `claude` starts. The tools are `TaskCreate`, `TaskUpdate`,
    `TaskGet`, `TaskList` (tools-reference.md); ccboard already reads `TaskCreate` and
    `TaskUpdate`, and `TodoWrite` (`adapter/claude/todo.rs`, LOG_FORMAT §7), so the pane
    needs no change: only the setting. The docs call the transcript's format internal.
- **10. Help's filter finds nothing for "help with mis".** The owner thinks it searches the
  first word only. The phrase may simply not be in the help; to retry with a phrase that
  is (for example "Save debug logs").
  **Closed 2026-12-16 by the owner's retry:** "save debug log" in the help's filter finds
  "The menu bar (desktop app)" with "Save debug logs…" in it: a phrase of several words
  is found. "help with mis" was not in the help.
- **11. View → Copy board as text copied a resume command.** The clipboard held
  `cd '…/gestion_ventas' && claude --resume 3fb0dc75…`, the Copy resume command of a
  moment before: the copy of the board did not happen, or failed silently. (Edit → Undo
  and Redo are the system's, for text fields; not an issue.)
  2026-12-16: `Ctrl+y` copies the board as text as SPEC 3.6 wants (the state line, the
  last commands, files changed, cost and context, findings), so the copy itself works;
  left: the menu item (View → Copy board as text), the way it failed, to retry.
  **Closed 2026-12-16:** the menu item copies the same board text; the resume command of
  the day before is not seen again (most likely the copy of the moment before was still on
  the clipboard).
- **12. Ctrl+O 2 and 3: "the file could not be rebuilt from the log".** On the last two
  changes in diffs (TODO.md, edited by a `python3` heredoc through Bash: "via bash"),
  option 2 fails; on an older change it opens. Option 3 fails on every change of this
  session.
- **13. Open the board in your browser: the token is not visible.** The page redirects and
  the address ends in `=any`, so the owner cannot copy it for another device on the
  network (by design the tab is for this Mac; other devices use `serve --tailscale`; the
  owner's wish is to see it). Also seen: after closing the tab, the Ports app still showed
  the listener. That listener is the app's own server (the window uses it too), so it
  stays while the app runs: by design.
- **14. The app closed by itself (about 15:23 local).** The owner closed the server's
  listener from the Ports app; the app kept working normally, then closed on its own a
  little later. The measurement's last sample of the app (pid 8466) is 15:23:31, the next
  (15:24:01) has none; the next start's debug log says "an earlier run ended without
  quitting (a crash, a kill, or the Mac shut down) pid=8466". Why is not known: the end of
  pid 8466's own debug log (a panic and its backtrace, or the last lines) is the first
  thing to read, from the owner. Whether closing the listener caused it is to find out
  (does the app exit when its server's accept loop ends?).
  - **Read 2026-12-15:** pid 8466's debug log ends at 18:23:41 UTC (15:23:41 local) with
    `client gone … client=2` (the browser tab opened at 15:23:37 and closed): no panic, no
    backtrace, no line after it. macOS's log: "Process death … pid: 8466" at
    15:23:52.899, nothing from the app between, no `ReportCrash` and no report in
    `~/Library/Logs/DiagnosticReports`, so not a crash signal (a segfault or an abort leave
    one). The app's own Quit writes the quit mark, which the next start did not find. What
    is left: a kill from outside (the Ports app's close of the listener ends the process
    that owns the port, here the app itself, since the server is a thread of it), or an
    exit that skips the quit mark. The server's loop ending does not end the app
    (`crates/serve/src/lib.rs:164`: its thread returns). To try: open the board in the
    browser, close the tab, close the listener in Ports: if the app goes at once, it is
    Ports, and this closes.
  - **Closed by the owner's test, 2026-12-15 15:37:** closing port 58561 in Ports while
    watching the app ended the app (pid 35049) at once, again with no crash report. Not a
    ccboard bug: Ports ends the process that owns the port.
  - **Proposed (for the owner to decide whether it is worth it):** a kill from outside
    leaves only "an earlier run ended without quitting" at the next start. (a) The app
    catches SIGTERM, SIGINT and SIGHUP, writes "stopped from outside (TERM)" in its debug
    log and then quits as ⌘Q does (the windows saved, the quit mark written); `ccboard
    serve` already stops cleanly on Ctrl+C and SIGTERM (DECISIONS, review SYS-21). SIGKILL
    cannot be caught by any program. (b) The next start's warning names the last sign of
    life, the time of the previous run's last debug-log line ("ended without quitting;
    last seen 15:23:41"), which covers SIGKILL too. With (a), repeating the Ports test
    shows which signal Ports sends.
- **15. A session run by two processes at once: the archived copy may miss messages.** The
  owner opened the same session twice in the same folder (both live; closing one kept the
  other live, as note 29 wants). In Sessions the session shows, but the owner is not sure
  its archived copy kept every message of both. To check: open its replay and compare its
  turns with what the two live tabs showed. One recorder per session id, with the
  archive's lock (F-19), copying a log two processes append to is where to look.
- **16. A second window comes back without its layout.** Two windows: `main` on `ten`,
  the second on `twelve`. ⌘W on the second, then ⌘N: the window that comes back (the
  lowest free label, so `w2` again, `windows.rs` `next_label`) shows `ten`, `main`'s
  layout, not its own `twelve` (SPEC 12: another window's layout is `last:<label>`; 4.8's
  check: "a layout change survives ⌘W then ⌘N"). Also seen: after quitting with the
  windows open and reopening, a window came with a layout the owner did not expect; to
  tell which window and which layout. Later the same day: a new session started, then
  ⌘N, ⌘W, ⌘N: both windows show the `default` preset (six panes, `layout/tree.ts:211`),
  what a window shows when it finds no saved layout; `main` lost its own `ten` too (the
  owner). Then, one session left and one window: set to `ten`, Cmd+W, Cmd+N: the window
  comes back with `default`.
  - **Where to look (read in the code, not confirmed):** the layout is saved 500 ms
    after a change (`Shell.tsx:421-428`, `layout_put` of `scoped("last")`, `last:<label>`
    for a window other than `main`, `lib/window.ts:11`) and read once per connection
    (`:340-356`, `:389-400`). With one window on screen, Cmd+W only hides `main`
    (`windows.rs` `close_action`) and Cmd+N then opens a new window (`w2`, `next_label`),
    which reads `last:w2`, not `main`'s: what comes back may be another window, with
    `main` still hidden in the tray. Whether `main` really lost `ten`, or a `w2` showed
    `default` while `main` stayed hidden, is the first thing to tell.
  - **The owner's debug log (19:14 to 19:19 UTC) settles the mechanism:** Cmd+N opened
    `w2` (19:16:29, closed at 19:16:36: client 2 gone), `w2` again (19:17:07), then `w3`
    (19:17:11), `w4` (19:17:30), `w5` (19:18:25); the heartbeat at 19:18:30 says
    `clients=5`. A closed `w2` would have been reused (`next_label`): the windows were
    hidden, not closed, because each Cmd+W hit the last window on screen (`main` hidden
    earlier), and each Cmd+N made a new label with no saved layout, so `default`. The
    layouts are likely not lost (`main` keeps `ten`, hidden). Two problems: (a) Cmd+N
    opens a new window while hidden ones exist, instead of showing one again; (b) a
    hidden window stays connected (its client, its WebKit process, its memory) for as
    long as the app runs. To decide: what Cmd+N does when windows are hidden (show the
    lowest hidden one, or `main`), and whether a hidden non-`main` window closes.
  - **After Cmd+Q and a new start (the owner, same day):** `main` came back with
    `twelve`, not the `ten` it had (so its saved layout was changed, perhaps by another
    window's save); and Cmd+W, Cmd+N after that start open several windows that show
    the same thing. Not understood yet: the next start's debug log, and which windows
    `windows.open` brought back, are the first things to read.
- **17. No way to get the resume command of an archived session (2026-12-16).** To restart
  a session in Claude Code, the owner found it in Sessions and opened its replay: the
  replay's tab and bar offer no Copy resume command, and on Home no card showed for it, so
  its id could not be copied. Today the command is only on an ENDED tab's ⧉ and an ended
  card (3.6). Wanted: Copy resume command wherever an archived session is shown (its row in
  Sessions, its replay tab or bar, its Home card). Not to be built until the owner says so.
  The owner resumed it in the end with Claude Code's own picker (`claude --resume`), not
  through ccboard.
- **18. The find box remembers its place per word, so Enter seems to skip (2026-12-16).**
  In zoomed commands, `/` "python" and Enter: "6/42". At 9, Esc, `/` "python" again and
  Enter: 10/42; at 16 the same gives 17/42.
  - **Read in the code** (`app/src/lib/find.tsx:255-283`, `useFind`): the place is kept
    as the word, the entry's key and the match's number in it, in the pane's state; Esc
    clears the filter but not that place. Typing a new word shows "N matches" with no
    current one, and the first Enter goes to the first match. Typing the same word again
    brings the old place back ("9 of 42"), and Enter, always "next", goes to 10. The
    first "6/42" fits a place left at 5 by an earlier "python" in that pane.
  - **To decide:** keep it; or forget the place when Esc clears the filter (a new search
    starts at the first match); or make the first Enter after typing stay where typing
    left it. A check first: Cmd+F in Safari or VS Code, to compare what a type and a
    Return do there. Possibly linked to issue 7 (Esc moves the pane): the place outlives
    the filter; not read yet.
- **19. A background agent shows Claude Code's launch notice as its output (2026-12-16).**
  In another session, a running background agent showed "◐ running Read method books
  group A · turn 2 · background" and under it the whole launch result: "Async agent
  launched successfully. (This tool result is internal metadata — never quote …)", the
  agent's id, its output file's path. That text is Claude Code's message to the model
  (LOG_FORMAT §Agent: the launch's `tool_result`), not the agent's work; the pane could
  say "running in the background" and keep it out.
  - **To watch when it ends:** what the pane shows then. In this repository's own session
    (2026-12-15 and 16), a finished agent's `<task-notification>` carried no report in
    its `<result>`, only "This agent's report was delivered to you as a message from …
    Read it there", and the report came as a message of its own. LOG_FORMAT §4 does not
    describe that: if the pane shows that sentence instead of the agent's last lines, it
    is a log-format change (CLAUDE.md: stop and report), to confirm with the opt-in
    `real_logs` test or the errors pane's log-format line (9.5), never by reading a log.

## 3. "Context nearly full" at 88 % on a 1M session at 20 % (2026-12-15)

- **The window part fixed in code 2026-12-22** (the owner's go-ahead the same day): the cost
  slice reads the window from the `model` attachment (`known_window`; the tests listed under
  "Tests" below, and one more: a context larger than the id's window is read as the larger
  one, DECISIONS). Left: the owner's check (a `[1m]` session at about 180k: no notification,
  the cost pane says "/ 1.0M … · 1M window"); the threshold part ("Verify first" (a) and
  (b)); the `PreCompact` / `PostCompact` hook.

- **Seen (owner, the eight-hour test of e390165):** a notification "88 % of the context · 0
  turns to auto-compact" for a session on `claude-opus-5-5[1m]`. Claude Code's `/context`
  at about the same time: 204.1k / 1m tokens (20 %), "Autocompact buffer: 33k tokens
  (3.3 %)", "Auto-compact window: 1m tokens". The context pane showed the model as
  "Opus 5.5 (1M context) (claude-opus-5-5[1m])".
- **Why (read in the code):** the cost slice guesses the window from the context's size
  (`crates/core/src/state/cost.rs:17` `CONTEXT_WINDOWS`, `:153-157`): 200k until the
  context passes 200k, then 1M. About 176k on a 1M session reads as 88 % of 200k, so every
  1M session gets a false warning at 85 % of 200k (170k), and the forecast's "0 turns" is
  measured against 92 % of 200k. Past 200k the gauge is right again, by luck.
- **The log does say the window:** the `model` attachment's `identity.modelId` (LOG_FORMAT
  §`attachment` `model`) is what the context pane shows (`adapter/claude/context.rs:56`,
  `state/context.rs` `model_id`); the cost slice does not read it. Its comment "the log
  does not say which one is in use" is wrong for sessions that write this attachment.
- **Second finding, the threshold:** `AUTOCOMPACT_SHARE` 0.92 (`cost.rs:19`, "unverified
  guess") does not match `/context`: a 33k buffer on 1M compacts at about 96.7 %. If the
  buffer is 33k on a 200k window too (not seen yet; check `/context` in a 200k session),
  compaction comes at about 83.5 %, before the 85 % warning.
- **Fix (proposed; the owner decides whether it blocks v1).** A false warning on every 1M
  session is something every user of a 1M model sees.
  - **Verify first** (the owner, with `/context`; never from a real log by Claude): (a) the
    autocompact buffer on a **200k** window (`/context` in a session on a 200k model);
    (b) whether the buffer is a fixed 33k or a share of the window: one screen is not a
    formula; (c) whether a `model` attachment can come after the first usage, or again on
    `/model` in the middle of a session (LOG_FORMAT does not say). Until (a) and (b) are
    known, the threshold part waits and only the window part is built.
  - **The window (core):** `Cost` handles `EventBody::ContextInfo` with `kind ==
    ContextKind::Model` itself (slices apply events independently; it cannot read the
    `context` slice's `model_id`): it keeps a `known_window: Option<u64>`, 1M when the
    model id ends with `[1m]`, 200k for any other id, and calls `recompute`. `recompute`
    uses `known_window` when set and today's guess from the context's size when not (a
    session without the attachment, an older Claude Code). Each ordering: the attachment
    first: the window is right from the first usage; after a usage: the share and the
    forecast are recomputed at once; a later `/model` to another id: the new window from
    then on. The usage line's own `message.model` is not used (the made-up fixtures have
    no `[1m]` there; whether real ones do is not known).
  - **Tests** (`crates/core/tests/state/cost.rs`, made-up lines in the shape of
    `tests/state/context.rs`'s `model` attachment, never copied from a real log): a
    `[1m]` id with 176k of context gives window 1M and a share of 0.176; the same context
    without `[1m]` gives 200k; no attachment keeps today's guess (the existing tests stay
    green); the attachment after the usage recomputes; a second attachment changes the
    window. The 9.11 notifier's test of the warning gets a 1M case that stays silent at
    176k.
  - **The threshold, once verified:** `AUTOCOMPACT_SHARE` (`cost.rs:19`) becomes the window
    minus the buffer, and `notify.compaction_share`'s default is checked against it (it
    must stay below the compaction point on both windows).
  - **Other routes, from Claude Code's documentation (survey of 2026-12-15, not decided):**
    (1) hook events `PreCompact` / `PostCompact` (with `trigger`: manual or auto) give the
    exact moment of a compaction (hooks.md); ccboard already has the hook, so it means
    registering two more events in what Install hook… writes (the owner's yes, a
    DECISIONS line). (2) The status line command receives `context_window.context_window_size`
    and `used_percentage` (statusline.md), the only documented source of the window's
    size; it would make ccboard the user's status line command (another write to
    `settings.json`, called many times a minute): an option with a higher cost than the
    `model` attachment. (3) The compaction point is a setting: `autoCompactEnabled`,
    `autoCompactWindow` (tokens, or "auto"), per model under `modelSettings`
    (settings-reference.md, model-config.md): no fixed share can be right for every
    user, which favours (1) for the moment and the `model` attachment for the window.
  - **Decided by the owner (2026-12-15):** the window from the `model` attachment (no write,
    no permission); the compaction moment from route (1), `PreCompact` / `PostCompact` added
    to what Install hook… registers (with a DECISIONS line when built). Route (2), the status
    line, is dropped for issue 3 (kept in owner's note 41 only as a possible limits pane).
    The hook tells the moment as it happens, not before: the warning still needs the point in
    advance, estimated as the window minus Claude Code's buffer (33k seen on 1M; to verify on
    200k), and each `PreCompact` confirms or corrects it. Not to be built until the owner
    says so.
  - **Docs with it:** the comment at `cost.rs:16` ("the log does not say which one is in
    use"); SPEC 12's `notify.compaction_share` row; the help's 50-notifications ("at about
    92 %") and the cost pane's "assuming a 1M window" line (`cost/index.tsx:110`, which
    then says "1M window" when known); FEATURES F-17 and F-67 (F-67 already records the
    other half: a 200k session past 200k is read as 1M); LOG_FORMAT's `attachment` `model`
    row gains the `[1m]` suffix, seen in the owner's context pane on 2026-12-15;
    CHANGELOG.

## 2. A replay from Home opens already finished, its controls greyed (2026-12-12)

- **Fixed in code 2026-12-22** (the owner's choice the same day: full speed, then paused at
  turn 1): `replay` takes `paused: true`, and the hub then stops at the first turn's prompt,
  paused, with the rest to come. Home's Replay asks for it; a ▶ tab comes back at the speed
  it was opened with, paused at turn 1 when that is full speed; ⏮ at full speed too. Left as
  they were: a search hit (full speed, to reach its turn) and the pane menu's replay (a
  pane's own subscription has no replay bar). Left: the owner's check (Home → Replay: the
  bar says "⏸ replay paused … turn 1 of N", ⏭ steps, ▶ shows the rest).
- **Seen (owner, testing the build of pull request #28):** Sessions (`s`) → a row opens a
  replay whose controls work. Home → Replay on a card opens one that shows "replay done":
  pause, next turn and end greyed, as if it had finished.
- **Why (read in the code, not yet confirmed in the app):** Home's Replay starts at speed
  0, "at once" (`app/src/shell/Home.tsx` `ArchivedCard`, `startReplay(r.id, 0, …)`), as
  phase 3's step 3.3 asked, before the replay controls existed (note 15, phase 5). At speed
  0 the hub hands out every line at once, so the replay is done on arrival, and the bar
  greys what a done replay cannot do (`Screens.tsx` `ReplayBar`, `disabled={done}`). The
  Sessions screen passes the speed picked in its menu.
- **Same speed 0 elsewhere:** a click on a ▶ tab to come back to it (`Strip.tsx`, the tab
  keeps the speed it was opened at but the click ignores it: a 10× replay from Sessions
  comes back done); a search hit (`Search.tsx` `openHit`: at once on purpose, to reach the
  hit's turn); the pane menu's "Replay an archived session…" (`PaneMenu.tsx`).
- **Workaround, to try:** in the bar, pick a speed in its menu (still enabled), then ⏮
  start again: the replay should restart at that speed.
- **To decide (the owner):** which speed these entry points use: the Sessions screen's
  last choice, a fixed one (1× or 10×), or full speed then paused at turn 1. Search could
  now replay paced and jump to its hit with `replay_seek` (note 15) instead of full speed.

