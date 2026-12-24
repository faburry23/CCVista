# Issues

> **Live detail.** Status is in [TODO.md](../../TODO.md) (Known issues); this file keeps what
> was seen, found and fixed. An issue closes only when the owner confirms it gone.

Problems seen while using CCVista, kept here until the owner confirms them gone. A fix
in the code does not close an issue: the owner's check does.

Closed ones: [archive/issues.md](../archive/issues.md).

## 4 to 19. Found in the owner's test of e390165 (2026-12-15)

Seen by the owner in the app; not looked at in the code yet unless said. Each becomes an
issue of its own when worked on.

- **4. Home: this session's card shows $0.** (The false $0: fixed in code 2026-12-22, the card shows no cost until a `cost-state` line is read. Still to find out with the owner: why that long session had none; its cost pane tells.) The card of a long session (this
  conversation, title "pnpm not found") shows a cost of 0 while a new session's shows
  15 ¢. The `live` frame carries `cost_usd` only for a session the hub follows (PROTOCOL
  `live`); whether 0 means "not followed" shown as a cost is to find out.
  - **Read in the code 2026-12-22 (the review):** the hub always sends a number for a
    session it follows (`hub.rs` `fill_followed`: `cost_usd = Some(cost.total_usd)`), and
    `total_usd` is 0 until a `cost-state` line was read (`state/cost.rs` `recompute`;
    LOG_FORMAT: `cost-state` is written "maybe"). The card prints 0 as "$0.00"
    (`Home.tsx`, `money`). So a session whose log has no `cost-state` yet shows $0. Not
    known: why that long session had none (or one that said 0): its cost pane tells (it
    hides the total without a `cost-state`). Proposed: send `cost_usd` only when
    `cost.saved` is set, so the card shows no cost, never a false $0.
- **5. Home: a session that ends while its tab is closed disappears.** (Fixed in code 2026-12-22: the card stays under "Ended today"; no message is shown for a hidden tab's end, as before. Left: the owner's check.) On Home, with the
  second session's tab closed with ×, `/exit` in it: no message, and its card goes. With
  its tab open the same end shows ENDED and the resume command. The owner expects the
  card to stay and behave the same way (ENDED, Copy resume command).
  - **Read in the code 2026-12-22 (the review):** Home's "Running" cards are the `live`
    list only (`Home.tsx`), and "Ended today" is the `sessions` reply asked for once on
    mount, so a session that leaves `live` loses its card until Home is opened again; with
    its tab open the strip's ENDED tab (`apply.ts` `keptTabs`) is what the owner saw, and
    a hidden tab is dropped there on purpose ("hidden stays hidden", `Strip.test.tsx`).
    Asking `sessions` again is not enough (the index holds only recorded sessions).
    Proposed: the store keeps the sessions that left `live` (`endedSeen`), hidden or not,
    and Home draws them under "Ended today" with ENDED, Open and Copy resume command.
- **6. Linked board: the turns highlight stays behind after `f`.** (Fixed in code 2026-12-22; left: the owner's check.) Scroll the messages
  pane (small): the board pauses and the other panes follow; after a little scrolling
  messages loses the focus; `f` brings every pane to the end, but turns keeps the turn it
  was moved to highlighted until messages is clicked again. Maybe cosmetic.
  - **Read in the code 2026-12-22 (the review):** a scroll makes a soft selection
    (`lib/jump.ts` `userTop` → `Board.tsx` `place`), which turns highlights; `f`
    (`followSub`, `lib/follow.ts`) and the 20 s catch-up clear `paused` but not that
    selection, and the catch-up's own scroll is not a user scroll. Proposed: `followSub`
    clears a soft selection (a click's stays).
- **7. Filter: Esc jumps to an unrelated turn.** (Fixed in code 2026-12-22 for a filter with a match stepped to; a filter cleared before any Enter, or emptied letter by letter, still keeps the list's offset. Left: the owner's check.) (Seen again 2026-12-16: Esc closes the box
  and the pane loses the line the find was on.) `/` "help was missing" in messages goes to
  turn 15, scrolling works; Esc to close the filter moves messages to turn 3, and the
  linked panes do not move with it.
  - **Read in the code 2026-12-22 (the review):** when the filter clears, the list goes
    from the matching rows to all rows and nothing anchors it: `find.reveal` is null once
    the word is empty, so `VirtualList` keeps its pixel offset (an early turn of the full
    list), or, not paused, goes to the end. It is not a user scroll, so the linked panes
    stay. Proposed: on clearing, `useFind` gives the entry the find was on as the reveal
    once (and the pane places its turn), then forgets the place (issue 18's choice).
- **8. Files opens on the last touched file.** The files pane opens on TODO.md; the owner
  wants the list of files first, to pick one and open it. A wish as much as an issue.
  Fixed in code 2026-12-22 (the owner chose "list first"): the full view opens with no
  file open; a click opens one, ↓/↑ move a mark over the files and Enter opens the marked
  one. Test: `files.test.tsx` › "full: opens on the list, no file open; the arrows and
  Enter open one (issue 8)" (failed before). Left: the owner's check.
  Seen in the app the same day (the built bundle on fixtures), and probably what this
  issue was from the start: **the list of files was never drawn in a real window.** The
  tree was a plain block, the list inside it as high as its rows, and its rows are drawn
  only once it has a height, so it stayed empty and only the opened file showed. The
  tree is now a column that gives the list its height (`shell.css` `.files-tree`). No
  test can prove it (the test DOM has no layout and draws every row); seen in the app
  after the change: the two touched files listed, ↓ ↓ marks the second, Enter opens it.
  Issue 13's button was tried there too: it copied `http://127.0.0.1:<port>/?token=…&follow=any`.
- **9. To-dos stays empty.** The owner's understanding: Claude Code writes its to-do list
  only with `CLAUDE_CODE_ENABLE_TODO_TOOLS=true`. To find out (LOG_FORMAT, the made-up
  fixtures, never a real log): which tool the current Claude Code uses for its list; then
  read that tool, or offer the variable. Setting it means writing Claude Code's
  `settings.json` `env`, which only `ccvista init` / Install hook… may do, after asking
  (CLAUDE.md: read-only toward Claude Code).
  Seen the same day: this repository's Claude session (Opus 5.5, Claude Code of
  2026-12-15) has no to-do tool at all (none among its tools or its deferred ones), so it
  cannot write a to-do list for the pane to show: the pane is right to stay empty, and the
  question is only whether Claude Code is asked to turn its to-do tool on.
  - **Decided by the owner (2026-12-15):** CCVista never starts `claude` (CLAUDE.md:
    read-only toward Claude Code). Instead, an item of its own, separate from Install
    hook… and optional, that writes only the to-do setting into Claude Code's
    `~/.claude/settings.json` `env`, after showing the change and asking, and an item that
    takes it out again (the same exception as `ccvista init`: a write under `~/.claude`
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
    `TaskGet`, `TaskList` (tools-reference.md); CCVista already reads `TaskCreate` and
    `TaskUpdate`, and `TodoWrite` (`adapter/claude/todo.rs`, LOG_FORMAT §7), so the pane
    needs no change: only the setting. The docs call the transcript's format internal.
  - **Looked at with fixtures 2026-12-22:** the pane does fill from both tool families:
    `tests/state/todos.rs` (`tasks.jsonl`: `TaskCreate` / `TaskUpdate`; `todowrite.jsonl`:
    `TodoWrite`), and in the built app on the `mixed` fixture the To-dos pane showed
    "to-do 0/1 done · Shipping it". Nothing to fix in the pane.
  - **Built 2026-12-22** (the owner: next to Install hook…, app only, a value already set
    is the user's): Help → "Turn on Claude Code's to-do tools…", one item whose name
    follows the file ("Turn off…" when the line is there). `todo_menu.rs`,
    `hook_setup.rs` `set_todo_tools`; six tests, on files in a temp folder. The pane's
    hint now names the item and says `=1`. **Left: the owner's check** in the built app
    (the dialog, the yes, the line in the real file, a new session with a to-do list):
    it was not clicked here, since it writes the owner's real settings.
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
- **12. Ctrl+O 2 and 3: "the file could not be rebuilt from the log".** (In code 2026-12-22: both proposals below, (1) and (2); left: the owner's check on that TODO.md. Why its Bash hunks did not fit, or whether it was only never seeded, is not known.) On the last two
  changes in diffs (TODO.md, edited by a `python3` heredoc through Bash: "via bash"),
  option 2 fails; on an older change it opens. Option 3 fails on every change of this
  session.
  - **Read in the code 2026-12-22 (the review):** the message is `NoDiff::CannotRebuild`
    (`export/review.rs`): the first `before` or the last `after` of the scope is unknown.
    `state/versions.rs` seeds a file's text only at its first change, from a `create` or
    that call's `originalFile`; a Bash result carries neither, so a file whose first change
    in the scope is a Bash edit is never seeded (option 2 on a "via bash" change). Any
    change the log has no patch for (a formatter, the owner's own edit, `git checkout`, a
    Bash hunk that does not fit) makes the next patch misfit, and the text stays unknown to
    the end; the session scope needs the very first and very last, so one break anywhere
    fails option 3. Proposed: (1) anchor again at every Edit or Write that carries its
    `originalFile`, not only the first; (2) when still unknown, show the scope's own hunks
    as a diff instead of refusing. Related, same read: a Bash diff entry takes its turn
    from the result, the versions from the call (a queued prompt between them gives "no
    change to that file there"); an insertion hunk into an empty file may be refused if
    Claude Code's patches count as jsdiff does (not seen in a fixture).
- **13. Open the board in your browser: the token is not visible.** The page redirects and
  the address ends in `=any`, so the owner cannot copy it for another device on the
  network (by design the tab is for this Mac; other devices use `serve --tailscale`; the
  owner's wish is to see it). Also seen: after closing the tab, the Ports app still showed
  the listener. That listener is the app's own server (the window uses it too), so it
  stays while the app runs: by design.
  Fixed in code 2026-12-22 (the owner chose a button): Settings → "This board in a
  browser" → "Copy the board's address with its token", beside a line saying anyone with
  it can read the sessions and that it works on this Mac only. Tests: `Screens.test.tsx`,
  the two "(issue 13)" tests (failed before). Left: the owner's check.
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
    CCVista bug: Ports ends the process that owns the port.
  - **The owner took the proposal 2026-12-22; in code the same day** ((a) and (b) below; the app's part was not run: only the signal watcher and the log's last line have tests). Left: the owner repeats the Ports test and reads the log.
  - **Proposed (for the owner to decide whether it is worth it):** a kill from outside
    leaves only "an earlier run ended without quitting" at the next start. (a) The app
    catches SIGTERM, SIGINT and SIGHUP, writes "stopped from outside (TERM)" in its debug
    log and then quits as ⌘Q does (the windows saved, the quit mark written); `ccvista
    serve` already stops cleanly on Ctrl+C and SIGTERM (DECISIONS, review SYS-21). SIGKILL
    cannot be caught by any program. (b) The next start's warning names the last sign of
    life, the time of the previous run's last debug-log line ("ended without quitting;
    last seen 15:23:41"), which covers SIGKILL too. With (a), repeating the Ports test
    shows which signal Ports sends.
  Run in the app 2026-12-22 (built bundle, fixtures): TERM quits it within a second and the debug log says `stopped from outside: quitting signal="TERM"`.
- **15. A session run by two processes at once: the archived copy may miss messages.** The
  owner opened the same session twice in the same folder (both live; closing one kept the
  other live, as note 29 wants). In Sessions the session shows, but the owner is not sure
  its archived copy kept every message of both. To check: open its replay and compare its
  turns with what the two live tabs showed. One recorder per session id, with the
  archive's lock (F-19), copying a log two processes append to is where to look.
  - **Read in the code 2026-12-22 (the review):** the tailer and the recorder copy whole
    lines in file order whatever number of processes append; nothing is skipped or read
    twice (two writes interleaved inside one line would be one or two `bad-json` skips).
    One recorder holds the archive's lock per id. The one way lines go missing: once the
    log is shorter than the archive or no longer starts with it, recording stops for good
    (`store/archive.rs`, "recording stopped"), at every later start too. To check in the
    owner's debug log: an "archive: recording stopped" line for that session. Also found:
    the status reader keeps the first process's live file while its pid lives, so with two
    processes the board can say "your turn" while the other works (issue 26).
  - **Tried with made-up logs 2026-12-22 (the owner: "investigate with fixtures"):**
    `tests/store.rs::a_log_two_processes_append_to_is_archived_whole`: two writers on one
    log, 80 whole lines, the recorder looking while one of them has written half a line.
    It passed without any change: the archive is the log byte for byte, each prompt
    indexed once. So the loss is not reproduced; what remains is the "recording stopped"
    path above (`only_one_recorder_records_and_a_replaced_log_stops_it` covers it), to be
    looked for in the owner's debug log. Not tried, and not possible with a fixture: two
    writes landing inside one line.
- **16. A second window comes back without its layout.** (Fixed in code 2026-12-22, the owner's choice: ⌘N shows a hidden window before it makes one; only the choosing of the window has a test, the showing needs the app. Left: the owner's check, and the browser tab's `main` label below.) Two windows: `main` on `ten`,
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
  - **Decided by the owner 2026-12-22:** ⌘N shows a hidden window again (the lowest, `main`
    first) and makes a new one only when none is hidden; hidden windows stay connected.
  - **`main` came back with `twelve` (a lead, the review of 2026-12-22):** every browser
    tab is labelled `main` too (`lib/window.ts`), so a tab opened with "Open the board in
    your browser" (used that day, issue 13) saves its layout over the app's `main`.
  Run in the app 2026-12-22 (built bundle, fixtures): Close All, then New Window shows `main` again, no `w2`.
- **17. No way to get the resume command of an archived session (2026-12-16).** (The owner said go, 2026-12-22. In code the same day: the Sessions row's menu and the replay bar; Home's ended cards have it with issue 5. Left: the owner's check.) To restart
  a session in Claude Code, the owner found it in Sessions and opened its replay: the
  replay's tab and bar offer no Copy resume command, and on Home no card showed for it, so
  its id could not be copied. Today the command is only on an ENDED tab's ⧉ and an ended
  card (3.6). Wanted: Copy resume command wherever an archived session is shown (its row in
  Sessions, its replay tab or bar, its Home card). Not to be built until the owner says so.
  The owner resumed it in the end with Claude Code's own picker (`claude --resume`), not
  through CCVista.
- **18. The find box remembers its place per word, so Enter seems to skip (2026-12-16).** (The owner chose 2026-12-22: Esc forgets the place. Fixed in code the same day; left: the owner's check.)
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
- **19. A background agent shows Claude Code's launch notice as its output (2026-12-16).** (The launch notice: fixed in code 2026-12-22, left: the owner's check. "To watch when it ends" below stays open.)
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

  - **Read in the code 2026-12-22 (the review):** the launch `tool_result` is kept as the
    Agent call's output (`state/calls.rs`), and the agents pane draws the call's output
    whether or not the agent has a background task (`panes/agents/index.tsx`). Proposed:
    for an agent with a task, the pane says "running in the background" while it runs and
    shows the task's summary after, never the call's output.
## 20 onward. Found by the code review of 2026-12-22

A read of the whole codebase by seven reviewers (one per area), asked for by the owner.
Each entry says how far it was checked: **proved** (a failing test), **read** (the lines
were read again after the reviewer's report), **reported** (the reviewer's reading only:
check before fixing). Nothing here was seen in the app. The smaller ones are at the end.

- **20. Dangerous commands the rules miss (proved; fixed in code 2026-12-22, its last
  sentence too: `tests/watchers.rs::heredoc_bodies_and_climbing_deletes_are_classified`).** `watch/risk.rs` `split`: a file
  descriptor before a redirect stays as an argument (`git checkout -- . 2>&1`,
  `pkill -f . 2>/dev/null`, `cp x /etc/y 2>&1` find nothing; Claude Code adds `2>&1`
  often); a command after `do`, `then`, `{`, `!`, or inside `( … )`, `$( … )` or
  backticks is never looked at (`for d in a b; do rm -rf ~/$d; done`,
  `bash -c "$(curl … install.sh)"`); a run of punctuation such as `);` or `)|` hides the
  command's end (`(cd /x); rm -rf ~`). Also `git clean --force`, `git branch --delete
  --force`, `git -C sub checkout .`; and two false alarms: `kill -1 1234` (a SIGHUP to
  one process) and `git restore --staged .`. Test:
  `tests/watchers.rs::commands_behind_redirects_keywords_and_groups_are_classified`.
  Not in it (reported): `rm -rf ../..` and `rm -rf ./*` are weaker than `rm -rf ..` and
  `*`; a heredoc's body is read as commands (a script written with `cat <<EOF` that
  holds `rm -rf` is flagged though nothing runs).
- **21. The messages pane loads images named in the log (proved; fixed in code
  2026-12-22: an image is drawn as "[image: alt · address]").** `panes/messages/index.tsx`
  draws Markdown with only links overridden, and the board has no content security policy
  (changes.md B13), so `![x](https://host/p?d=…)` in a prompt or an answer makes the board
  request that host when the row is drawn: a beacon, and a way out for text an injected
  answer puts in the address. SECURITY.md says only the webhook sends anything; DECISIONS
  closed the same hole in the HTML export. Proposed: an image is drawn as its address in
  text.
- **22. A user pane without network permission can leave by navigating its frame
  (read: the bridge; the navigation itself is browser behaviour, not run. In code
  2026-12-22: the bridge closes at a frame's second load; proved in the test DOM only.
  A foreign page got the bridge between its commit and its `load` event, and for good if
  it never finished loading: in code the same day for the desktop app only, the owner's
  choice, below; not run in a webview. To check in the app: an installed pane still works
  after the board's panes are moved, swapped and zoomed, since a frame the browser
  reloads by itself would now show "failed · reload"; and a pane that sets `location` to
  another site does not get there).** The iframe is
  `sandbox="allow-scripts"`, the pane's policy does not limit navigation, and the bridge
  checks only the frame's window and posts to `"*"` (`userPanes/index.tsx`). A pane can
  set `location` to another site with data in the address; the page that loads keeps
  receiving every slice and event and can ask for `copy`, `settings.set`, `query`.
  USER_PANES.md ("with none, every request fails") and SECURITY.md do not hold. Proposed:
  a second load of the frame that the board did not ask for stops the bridge and shows
  "failed"; the app's page gets `frame-src 'self'`.
  The policy, in code 2026-12-22 (owner, 2026-12-22: "yes to 22 app only"): the desktop
  app starts its server with `ServeConfig.frames_own_only`, and the board's page asked
  for with `app=1` in its address (every app window's) is then served with
  `Content-Security-Policy: frame-src 'self'` (`crates/serve/src/routes.rs`
  `FRAMES_OWN_ONLY`, `app_page`, `board_file`): a frame of that page loads only the
  server's own pages. `ccvista serve` and `panes dev` pass false. The header goes only
  with `app=1` because the Help menu opens the same server's page in a browser tab,
  where the web page pane frames other sites; `/panes/<id>/…` keeps its own policy.
  Tests in `crates/serve/tests/server.rs`:
  `the_apps_page_lets_its_frames_load_only_the_boards_own_pages` (failed before the
  header was sent: no policy on `/?app=1`); `ccvista_serve_sends_its_page_with_no_policy`
  and `a_user_panes_file_keeps_its_own_policy_on_the_apps_server` are guards that passed
  before and after. **Open:** it is closed in the app only if the app's webview applies
  `frame-src 'self'` to a frame's own navigation, which is the browser's behaviour and
  was not run; in a browser tab (`ccvista serve`, `panes dev`, Help → Open the board in
  your browser) it is open by choice. Left: the owner's two checks (TODO, "Owner
  checks").
- **23. Two subscriptions of one client on the same archived session share one replay
  (proved; fixed in code 2026-12-22: the subscription is in the key).** The hub's key is `replay:<client>:<session>` (`hub.rs` `replay`, `prepare`):
  a pane's own replay of the session the strip replays starts the strip's over, and
  pause, speed and seek from either move both. Proposed: the subscription in the key.
- **24. `task_output` reads any path a log line names (proved; fixed in code 2026-12-22).** The recorder takes only
  `.output` files ("a log line can name any path", `store/archive.rs`); the hub's
  `TaskOutput` tails whatever `<output-file>` a task notification named
  (`state/background.rs` adopts it) and sends the last lines to the client, a tailnet
  viewer included. Needs a crafted line in a followed log. Proposed: the same `.output`
  rule.
- **25. `shell open_path` opens any file under CCVista's folder (proved; fixed in code 2026-12-22).** `in_app_dir`
  (`requests.rs`) accepts every file there, and installed panes are copied there with
  their modes: a `run.command` inside a pane would be started by one frame from any
  token holder. The only caller sends `rules.toml`. Proposed: only `rules.toml` (and the
  `.diff` files Ctrl+O writes, if they go through it).
- **26. Claude's state can be wrong (the first four: proved, fixed in code 2026-12-22; left: the owner's check, and the reused pid, the owner's call).** An unknown
  or missing `status` in the live file reads as "your turn", not inferred
  (`follow/status.rs`): a new Claude Code status value would say "your turn" and send
  "finished" while Claude works. A call that never gets a result (Claude Code killed
  during a command, then resumed in the same file) stays pending for good: without a
  live file the state stays "working", and rereads start from that old turn. The status
  reader keeps the first live file while its pid lives (two processes on one session).
  A crashed session's pid taken by another program makes it "running" again when there
  is no ended mark.
  Fixed 2026-12-22, each test seen failing first: the running list's row takes the
  followed session's state when the status word is unknown (`hub.rs` `fill_followed`;
  `tests/hub.rs::a_status_word_this_build_does_not_know_is_read_from_the_log_in_the_running_list_too`;
  a session nobody follows still reads "your turn"); the main thread's answer
  (`end_turn` or `stop_sequence`) forgets its calls without a result, a subagent's stay
  (`adapter/claude/assistant.rs`; `tests/adapter.rs::an_answer_forgets_the_calls_that_never_got_a_result`);
  the status reader looks at every live file on each read and counts a process whose
  run ended as dead (`follow/status.rs` `scan`; `tests/follower.rs`
  `a_second_process_on_the_session_is_seen_while_the_first_one_lives`,
  `a_process_that_ended_does_not_hide_one_that_runs`). Later the same day (the review of
  the day's commits, 4): of the files of processes that run, the reader took the one
  that changed last, so a process that went idle hid one still working. `scan` and
  `live_sessions` now rank a session's files by state first (`rank`: waiting for an
  approval or an answer, then working, then idle or a status word this build does not
  know), then by time; `tests/follower.rs`
  `of_two_processes_the_one_that_works_or_waits_is_shown_before_an_idle_one` failed
  before, for the reader and then for `live_sessions`. **Open, the owner's call:** the
  reused pid (a crashed session with no ended mark whose pid another program took reads
  as running: telling them apart needs the process's name or start time).
- **27. Notifications can repeat or be lost (the repeat: proved, fixed in code 2026-12-22; reported: the lost "While you were away").** After a session's entry is
  closed for idleness (30 s without a subscriber) its notifier goes, so coming back to a
  session with an open prompt posts "needs your approval" again, and the webhook too. A
  notifier holding notices for quiet hours whose entry switched to a newer session never
  posts its "While you were away".
  The lost summary: **proved, fixed in code 2026-12-22** (`hub.rs` `release_held`, on
  every tick: a notifier that holds notices and that no entry follows is asked once the
  quiet hours end, under the old session's id; `tests/hub.rs`
  `notices_held_for_quiet_hours_are_summed_up_after_the_entry_left_their_session`,
  failed with that one call switched off). The quiet hours are judged by a minute the
  test sets (`Hub::set_minute_for_test`, doc-hidden, DECISIONS). Not exercised: the
  entry closed for idleness while holding (the same code path, by reading).
- **28. Secrets that an export keeps (both proved; fixed in code 2026-12-22; the private-key rule bounded at 8,000 characters and the assignment's false alarms kept: the owner's choice, 2026-12-22).** `export/redact.rs`: a secret
  assignment not at the start of a line (`cd app && DB_PASSWORD=hunter22 npm run x`,
  `docker run -e POSTGRES_PASSWORD=…`) matches no rule: it stays in a redacted export and
  raises no finding. The private-key rule, run over the whole document, replaces
  everything between a stray BEGIN line and a later END line: turns gone from a Markdown
  export, a JSON export that no longer parses.
- **29. The debug log keeps the first two words of the command line (proved; fixed in code 2026-12-22).**
  `paths.rs` logs `args().skip(1).take(2)`, so `ccvista grep <words>` or `ccvista query
  <sql>` puts the words in `debug-logs/` and in the zip of `debug send`. SECURITY.md says
  ids, paths, counts and errors. Proposed: the subcommand only.
- **30. `ccvista init` writes a copy of `settings.json` read before its question (proved; fixed in code 2026-12-22 for the command line, and for the app's Install hook… the same day: it refuses a root or a `hooks` that is not an object and says so; test `hook_menu.rs::a_settings_file_whose_hooks_is_not_an_object_is_left_as_it_is`, failed before).**
  What Claude Code or the user saved while the question was open is overwritten.
  Reported with it: `hook_setup::merge` replaces a root or a `hooks` that is not an
  object without a word. Proposed: read again after the "y"; refuse those shapes.
- **31. The index can lose rows (all three: proved, fixed in code 2026-12-22).** `store/index.rs` `flush` empties its
  pending rows before writing: a failed write (the database busy for more than 5 s, as
  during the `VACUUM` after a delete, or a `reindex` from the command line) drops that
  chunk's prompts, commands and findings from search until the next takeover. The `calls`
  table keeps only the newest 5,000 calls per flush (it reads ids back from the capped
  state). A write to the archive cut short (disk full) leaves a half line: one line lost,
  and if it was a prompt, later turn numbers in the index are one low.
  The `calls` table: **proved, fixed 2026-12-22** (`store.rs`
  `every_call_of_a_long_session_is_indexed` gave 5,000 for 5,001 calls): the indexer
  keeps a copy of each changed call until its flush (DECISIONS). The half line after a
  write cut short: **proved, fixed 2026-12-22** (`store/archive.rs`: the recorder
  remembers in `noted` how far it noted the archive, the end of a whole line; a takeover
  notes up to the last newline, and a copy notes from `noted` on, so half a line is read
  with its rest and not as two broken lines). Tests in `tests/store.rs`, both failed
  before: `a_write_to_the_archive_cut_short_loses_no_line` (prompts 3, not 5) and
  `a_takeover_of_an_archive_that_ends_in_half_a_line_loses_no_line` (prompts 4, not 5).
  Nothing of this issue shows in the app. The rows a failed flush kept, when the log
  does not grow again: issue 39 below.
- **32. The server's two async workers still wait on the hub's lock (read).**
  `routes.rs`: `hub.connect()`, `hub.disconnect()` and `dev_pane()` (on every `/panes/`
  request) run on them; while the hub is held (changes.md B7's slow paths) two such calls
  stall health, static files and every other socket. Reported with it: a client that
  stops reading keeps its socket task and two threads for ever (`socket.send` has no
  timeout); a panic inside a tick leaves a hub that still answers pings but never ticks
  again, with its database handle gone.
  Tried 2026-12-22, not reproduced, and still standing as read: `connect`, `disconnect`
  and `dev_pane` take the hub's mutex on an async worker. `crates/serve/tests/slow_hub.rs`
  with three more connections and three `/panes/` requests during the hung `git` answered
  health 20 times before any change, because `git` runs on its own thread (`ccvista-git`)
  and holds no lock: **that test no longer holds the hub at all**, so it proves less than
  its name says. A proof needs one of changes.md B7's paths held from a test (a
  `sessions` frame over a large archive, `clean_now`, the recorder's poll on a large
  log). Nothing changed in the code.
  Fixed in code 2026-12-22 (the owner chose the test hook): `Hub::hold_for_test`
  (doc-hidden, called by no product code) keeps the hub busy from a test;
  `crates/serve/tests/held_hub.rs::a_held_hub_leaves_the_server_answering_new_sockets_and_pane_files`
  failed before (the second new socket's handshake never finished) and passes now that
  `connect`, `disconnect` and the whole of a pane file's answer run on blocking threads.
  Left: the two things reported with it (a client that stops reading; a panic inside a
  tick), untouched.
- **33. A layout leaf named like an Object property blanks the board (proved; fixed in code 2026-12-22).**
  `panes/registry.ts`: `PANES` is `{}`, so `PANES["constructor"]` is truthy and the board
  throws outside any boundary. Reachable from an imported settings file, `ccvista config
  import`, `?pane=constructor`; once in `last`, every start is blank.
- **34. Board keys (all four: proved, fixed in code 2026-12-22; left: the owner's check).** Enter and Space on a focused button or link (a Home
  card, a strip tab, "Esc · close") are taken by the board and the button does nothing;
  with a screen open, `Ctrl+w`, `j`, `k`, `z` act on the panes behind it. Esc cannot close
  a filter box that lost focus. A game keeps the keyboard after Alt+arrow moved the
  board's focus away.
  2026-12-22, later: with a screen open, Enter and Space on any button or link outside
  it are taken, however it got the focus (`keys34.test.tsx`, failed before for a button
  focused by a click). In the Mac app this fix is **proved by the test only, not
  re-driven**: on two later runs (the second on a bundle with this change) Tab sent to
  the window did not move the focus to Home (Enter after three Tabs went to the pane),
  and why was not found; the first run, which found the bug, was while the owner was
  away from the Mac. Tried instead: click Home, Settings from the menu, Space, Esc: Home
  stayed as it was, which says only that a click did not leave the focus on the button
  there. That a click focuses a button on Windows and Linux is what browsers of those
  systems do in general; it was not checked in this app there.
- **35. Things lost or crossed on the board (the notes pane's typing, the two leaves' `query` replies, a pane drawn after a click pausing the board, a layout or setting saved while disconnected: proved, fixed in code 2026-12-22; reported: the rest).** The
  notes pane's last second of typing is lost when its full view unmounts (zoom, type,
  Esc within a second). A layout or setting changed while disconnected is dropped and
  the server's older one replaces it on reconnect. A pane added or changed after a click
  on a turn pauses the board by itself. Two leaves of one user pane get each other's
  `query` replies (each numbers its requests from 1). `useOldOutputs` never asks again
  after an empty answer, and asks once per call instead of once per turn. The transport
  never notices a dead connection (pings are sent, pongs not tracked).
  `useOldOutputs`, read again 2026-12-22 (an agent, read only): both halves are as
  reported in the code (`commands/data.ts:106-120`: the id goes into `asked` before the
  answer and is never taken out; the guard is per call, the request per turn), but
  neither is against what is written: every comment and the review that made the hook
  say "once per call", and nothing says when to ask again. An empty answer comes when
  the board is not connected (the request is dropped, the 10 s wait ends with nothing).
  Asking again needs a rule (on reopen, after a reconnect, or after a timeout only) and
  "once per turn" is a cost change: **the owner's call**, nothing changed.
- **36. Tests bound to the clock or the machine (the first: proved with `TZ=Asia/Tokyo`, fixed 2026-12-22, its "now" is built from local time; the rest, and fourteen findings of the tests' own review: fixed the same day, below; left: six of that review).** `Home.test.tsx` builds
  "today" from a UTC time: it fails between UTC+9 and UTC+9:30. `tests/watchers.rs`
  `classify_cases` reads `$HOME` (a home under `/tmp` changes its results).
  `query.rs::a_query_that_never_ends_is_stopped_after_five_seconds` and
  `cli.rs::carry_over_of_a_20_mb_log_is_fast` assert wall-clock bounds inside `make
  test`. `a_new_session_in_the_project_is_sent_as_a_switch` depends on a file's birth
  time being later than a clock read (coarse timestamps on Linux).
  The rest, 2026-12-22 (an agent ran the suites in a copy with `HOME=/tmp/h`: watchers
  and six hub tests failed there before, pass after; here the watchers were run so
  after the change): a path written with `~` is never a temporary one (`risk.rs`
  `outside`; a product change, DECISIONS), so `$HOME` under `/tmp` no longer changes a
  result (a home inside the test's own project folder still would); the never-ending
  query asserts "not before the limit" and no upper bound; the 20 MB carry-over asserts
  its 50 ms only in a release build (nothing runs it there: **the owner's call** whether
  it joins `make bench`); the two hub tests of a newer session write the hook's pointer
  with a set time (`Setup::newer`), the bare log's switch stays covered by
  `locator.rs` with set birth times. The Linux failure itself was never seen.
  **The tests' own review** ([handover-tests-report.md](handover-tests-report.md), 21
  findings, read only), 2026-12-22: fourteen fixed, in tests only (the product code is as
  it was); each line says what was seen failing, and how.
  - *2, the replay's pace* (`tests/hub.rs`
    `an_archived_session_replays_at_its_pace_times_the_speed`): started at 100x, the
    whole of `mixed.jsonl` was due 263 ms after the replay was made, and a machine that
    stalled that long gave first == all. It starts at 1x, checks the first batch, and
    `replay_speed` 100 brings the rest. Seen failing with the replay started at speed 0
    and with the speed left at 1.
  - *10, the pause* (`a_replay_pauses_and_resumes`): the pace reads the clock itself, so
    a tick five seconds on proved nothing. While paused the test sets the speed to 0 and
    ticks: only the pause holds the lines back. Seen failing with the pause's early
    return in `Pace::due` taken out.
  - *16* (`history_and_state_on_demand`): the turn's answer is asserted not empty. Seen
    failing when the test asked for a turn that does not exist.
  - *6, the two big-read tests*
    (`catching_up_on_a_big_log_never_holds_the_other_clients`,
    `re_reading_a_big_archive_never_holds_the_other_clients`): they asked for 2,000 pongs
    while the work ran, a count that depends on the machine. They take when each pong
    came and ask that the longest silence is under half of the work's run (measured in a
    debug build: 4 to 5 s of work, 2 to 140 ms of silence). Both seen failing with the
    work put back under the hub's lock. `pongs_until` and `MANY_PONGS` are gone.
  - *5* (`a_heavy_pane_query_never_holds_the_other_clients`): a silence under 3 s is
    asked for, not under 1 s, while the 5 s query runs. Seen failing with the query run
    under the hub's lock (a silence of 5.0 s).
  - *3 and 12, `hub_slow_history.rs`'s release*: `Release::drop` opened the pipe's
    writer end once, without waiting, and a release that came before the reread's own
    open was lost: the first test timed out, and
    `a_history_answer_that_comes_after_the_subscription_moved_on_is_dropped` passed
    without its reread. The writer end is opened and closed until that succeeds and then
    until it fails again, 10 s at most. One success is not enough on macOS (24 of 3,000
    tries in a script left the reader waiting). The second test seen failing with the
    hub sending the late answer anyway.
  - *13, `hub_slow_listing.rs`*
    (`a_hung_project_listing_does_not_delay_another_sessions_frames`): three ticks were
    not a wait. It ticks until each session's git slice came and `hub.git_pending()` is
    false. Seen: after the three ticks `git_pending()` was still true, five runs of five.
  - *7, the 3 s waits*: "session b's frame" in `hub_slow_history`, `hub_slow_export`,
    `hub_slow_listing` and `hub_slow_git`, and the health answer in the server's
    `slow_hub` and `held_hub`. They have 10 s where the test itself holds the hub, and
    7 s in `hub_slow_git` and `slow_hub`: a hung git is killed after 10 s
    (`GIT_TIMEOUT`), so 10 s there could no longer fail (DECISIONS). Seen failing with
    the work put back under the hub's lock: `hub_slow_export`, `hub_slow_listing`,
    `hub_slow_git`. **Not seen failing:** `hub_slow_history`, `slow_hub`, `held_hub`.
  - *4, the server's socket tests* (`crates/serve/tests/server.rs`): `HELLO` is 10 s,
    as the server's own; `a_socket_that_never_says_hello_is_closed_with_4408` alone
    starts its server with 1 s. That test seen failing with a server that waits 30 s.
  - *18, the two SIGTERM tests* (`cli.rs` `serve_stops_cleanly_on_sigterm`,
    `panes_dev_stops_cleanly_on_sigterm`): the child is held by a guard whose `Drop`
    kills it and waits. Seen: with an assertion made to fail, `ccvista serve` was left
    running without the guard and nothing was left with it.
  - *21, four temp folders named by the pid only* (`paths.rs`
    `the_flag_file_turns_the_debug_log_on`, `a_files_two_times_come_from_one_read`;
    `hook_menu.rs` `install_is_refused_without_the_command_or_from_a_translocated_app`,
    `moved_when_the_program_is_gone`): each removes its folder before making it. **Not
    seen failing** (a left folder needs a pid met twice).
  - *17, "local, not UTC"* (`format.test.ts`, `notes.test.tsx`): CI's machines are on
    UTC, where the two are the same. `app/vite.config.ts` sets `TZ` to `Etc/GMT+3`
    (three hours behind UTC, no summer time) for the board's tests, and the two files
    say the zone they expect (DECISIONS). Seen: with the product code reading the UTC
    day and hour the three tests fail; before, started with `TZ=UTC`, they passed. **Not
    seen on Windows.**
  - *19* (`Screens.test.tsx`): `vi.useRealTimers()` is in the file's `afterEach`. Seen:
    with the day view's test made to fail, a test after it found the set date without
    the line and the real date with it.
  **Left of that review, still only reported:** 8 (`chmod 000` does not stop root), 9
  (two ticks across local midnight; the report says nothing is needed), 11 (the 50 ms
  of the 20 MB carry-over runs nowhere: the owner's call), 14 (`bench.yml`'s paths), 15
  (`memory_owners.rs` is run by nothing), 20 (the tray test changes `PATH` for its whole
  binary). The report's own head still says "Everything else is open": this entry is
  the status.
- **37. Windows only (reported, none run there).** A failed open of the log on one poll
  restarts the whole log (`tailer.rs` `file_id` None); an export id such as `C:x` leaves
  the archive (`safe_id` refuses `/`, `\` and `..`, not `:`); the hook command is written
  unquoted when its path has no space (wrong under Git Bash); `ccvista ps` does not know
  `ccvista.exe`; AltGr characters (`[`, `]` on German or Spanish keyboards) are not board
  keys.
  Fixed in code 2026-12-22, the two parts a test on any system can prove: an id with a
  colon is refused (`hub.rs` `safe_id`; test
  `protocol::hub::tests::an_id_that_could_leave_the_archive_folder_is_refused`) and
  `ccvista ps` knows `ccvista.exe` and `ccvista-app.exe` (`ps.rs` `what`; test
  `ps::tests::a_windows_program_name_is_known_too`); both failed before. Left, needing a
  Windows machine to see: the failed open that restarts the log, the hook command's
  quoting under Git Bash, the AltGr keys.
- **38. Smaller (reported).** A paced replay stalls on a nested `"timestamp"` far in the
  future (`tailer.rs` `line_ms`); `has_log` lacks the locator's folder fallback (no tab
  for a session whose folder has another name); a file without newlines is read whole in
  one poll; `statusUpdatedAt` read as an integer in one place and a float in another; an
  output path with a space is cut (`background.rs`); `project::preview` blocks on a FIFO;
  a late `history` answer goes to whatever session the subscription shows by then; a
  worker that fails to start leaves `building` set; `notify.idle_minutes` near 2^63 fires
  at once; each extra entry on a recorded session opens the database every 2 s; a hand
  approval is credited to the newest pending call; ⏮ greets twice; any command that
  mentions a test runner counts as a test run (`pip install pytest`); a plain-word search
  matches whole words only (`zebr` does not find "zebras"; the help does not say);
  `config import` skips the checks `settings_put` makes; a queued prompt drops a running
  call's timing; `settings.set` from a pane counts characters where the server counts
  bytes; the tests pane lacks `revealKey`; to-dos "by number" does not sort; the page
  panes' webviews are inside the capability's `windows` (no `remote` block is what
  protects); a minimized window may count as closed; `release.yml` keeps the write token
  in the checkout and builds a tag that never passed CI; `serve --tailscale` ended by
  SIGHUP or a kill leaves `tailscale serve` on the old port; the webhook's alert path
  logs ureq's error unredacted; no `Host` allowlist and a 64 MiB message limit before
  hello.
  Fixed in code 2026-12-22, three of them, each with a test that failed before:
  to-dos "by number" sorts by number (it showed the order received; `todos.test.tsx`,
  "number order on o", whose old expectation was the bug); `notify.idle_minutes` past
  2^63 never fires (`notify.rs`
  `an_idle_reminder_set_absurdly_far_never_fires_at_once`); `statusUpdatedAt` is read as
  a decimal in both places (`follower.rs`
  `of_two_live_files_the_newer_wins_whether_its_time_is_whole_or_not`). A fourth the same day: a pane's `settings.set` counts its 64 KB in bytes, as the server
  does (`userPanes.test.tsx`, "the 64 KB of a pane's settings are bytes", failed before).
  Two more the same day: a `history` answer that comes after the subscription moved to
  another session is dropped by the hub (`hub_slow_history.rs`
  `a_history_answer_that_comes_after_the_subscription_moved_on_is_dropped`, failed
  before; DECISIONS); the help now says plain words match whole words only (read in
  `search.rs` `fts_query`: each word quoted, no prefix). Not said in the help, and the
  owner's call: the board's search is case-sensitive, `ccvista grep -i` is not.
  The rest stands as reported.
  Two more, **proved, fixed 2026-12-22**: a background task's output path with a space
  in a folder's name gave no path at all (`background.rs` unit test); the file preview
  waited for ever on a named pipe, and the hub with it (`project.rs` unit
  `a_named_pipe_is_not_opened`, timed out before).
  Three more the same day, redone from this file's lines (the agents' patches were gone
  with the session that ended):
  a replay's line time, **proved, fixed**: `tailer.rs` `line_ms` takes `"timestamp"`
  only in the line's outermost object and steps over strings whole (DECISIONS); unit
  tests `line_time_tests::a_line_s_time_is_its_own_timestamp_not_one_nested_in_it` (the
  nested 2099 time was returned before) and
  `::a_replay_does_not_wait_for_a_nested_time_far_ahead` (the lines were due at
  [0, 2275394400000, 2275394400000] ms, not [0, 1000, 2000]).
  A settings import, **proved, fixed**: `config::plan` refuses a `rules.<name>.…`
  setting for no built-in rule with the hub's words ("no built-in rule has that name")
  and nothing of the file is written; the check is `watch::risk::unknown_rule` now, and
  the hub uses the same (`tests/store.rs`
  `an_import_refuses_a_setting_for_a_rule_that_does_not_exist`; `plan` returned Ok
  before). Only that check moved: an import still does not make `settings_put`'s other
  check (a pane's 64 KB). The test calls `config::plan` and `config::import`, the two
  `ccvista config import` calls (`crates/cli/src/config.rs`, by reading; the command
  itself is not run). Settings → Import… does not go through them: the board sends
  `settings_put` and `layout_put` frames (`Screens.tsx` `ConfigFile`), where the hub
  already refused such a setting; nothing changed there.
  A worker that cannot start, **fixed by reading, under no test**: `hub.rs`
  `spawn_build` clears the entry's `building`, so the next look for the session tries
  again (a failed thread spawn cannot be made to happen without a hook in the code;
  `tests/hub.rs` passes as before).
  A file without newlines read whole: needs a rule for a line that is too long (**the
  owner's call**: stop following past 256 MiB as the recorder does, or skip the line).
- **39. The second sweep (2026-12-22, four read-only agents; each line says what was seen).**
  **Hand-over, 2026-12-22 (read this first; brought up to date the same evening).**
  Everything the agents committed is on `dev` and their worktrees are removed. Nothing
  was pushed (PR 39 is merged, so a push needs a new pull request).
  **Applied since the first note:** the four fixes whose patches were gone with the
  ended session, redone from the lines of issues 31 and 38 above (the half line of
  issue 31, `line_ms`'s nested timestamp, `config import`'s rule check, `spawn_build`
  clearing `building`), and issue 26's three. **Fixed since, each on its line below:**
  `bash <(curl …)`, the failed flush's retry, the per-event hooks value, the board's
  smaller ones (but the notes on a session switch), the redaction's smaller ones, the
  file modes, the call line that repeated a secret, and four of the log-parsing
  sweep's seven.
  **Reviews acted on since, each with its own part below:** the tests' own
  ([handover-tests-report.md](handover-tests-report.md): fifteen of 21 fixed, issue 36
  above), the third sweep ([handover-sweep3-report.md](handover-sweep3-report.md): the
  shell, the SDK, the adapter and the server; fifteen findings, nine fixed in code, four
  counted in the owner's logs, two still only reported), the fourth sweep
  ([handover-sweep4-report.md](handover-sweep4-report.md): the CLI, the store, the
  board's state and the hub; sixteen findings, twelve fixed in code, four the owner's
  call: two of those built since, two left by the owner's word), the review of the day's
  commits ([handover-review-today-report.md](handover-review-today-report.md): seventeen
  findings, ten fixed in code, two the owner's call, of which one is left by the owner's
  word, five still only reported; the hidden files of the home folder, 2 (b), built
  since), the pane
  SDK review ([handover-sdk-report.md](handover-sdk-report.md)) and the trial of a pane
  built from the documents alone
  ([handover-sdk-trial-report.md](handover-sdk-trial-report.md): 22 gaps in the
  documents, 10 suspected defects). The reports are as they were written, read only and
  never a status: what is fixed is said here.
  **Reviews that came back and are not acted on:** the features map
  (`docs/plans/handover-features-report.md`), the
  planning files (TODO's Backlog contradicts its ticked lines; owner checks missing
  for about 17 fixes, issues 22, 34 and 15 in no TODO section; step ids used in two
  senses; `phase-2-fixes.md` all done), and the user-facing docs (corrected the same evening: the hook's four
  events, the webhook's events, SCHEMA's `loop`, SECURITY's programs and its git row,
  SPEC's updater line; "Ended today" on Home is fixed in code, below; still open: the
  pane marker "paused · filter active", PROTOCOL's optional marks, one "While you were
  away" per session, `y` in the files pane missing from the help).
  **Two patches were kept, not applied; the first is applied since, the second stays**
  ([item4-timing.patch](handover-patches/item4-timing.patch)). The commit that kept them
  says both change snapshot fixtures and that the agent that wrote them stopped there;
  the fixture changes were not in the patches.
  - *item3, where a finding sits:* **built (owner, 2026-12-22).** The follower added a
    chunk's findings after the chunk's last event, so a first turn's finding came after
    the turns that followed it, and that turn's kept events had none. The watchers are
    now fed in `Follower::feed`, per line: a finding comes right after the events of the
    line that caused it, as the archive and the index make them. The patch applied
    cleanly and is deleted (`handover-patches/item3-findings-order.patch`).
    `tests/follower.rs::a_finding_sits_right_after_the_event_that_caused_it` (the batch,
    the ring, turn 1's kept events, a start at the log's end; it failed first on the
    batch, the finding last). `tests/fixtures/frames/claims.json` was regenerated: the
    two claim findings sit next to their lines, `tail_seq` 6 → 12, the errors slice's
    first two entries swap; no other frames fixture changed.
  - *item4, whose time the wait for a task notification is:* **left by the owner's word
    (2026-12-22): dropped until it has a design** that says where the idle time goes.
    Today a background task's notification that comes long after the answer moves the
    turn's end, and the wait counts as the model's. The patch counts it as nobody's when
    no call is running (`state/timing.rs`, a hidden `idle` taken out of "model"). Its
    test: `tests/state/timing.rs::the_wait_for_a_task_notification_is_not_the_models_time`
    (a notification 600 s after a 5 s answer: model 5 s, and 10 s once Claude answers
    it, not 610). By reading the patch, a turn's kinds would then sum to less than the
    turn lasted: the idle time is in no kind. Not applied, not run again.
  **The log-parsing sweep's seven findings:** four fixed in code 2026-12-22, each with
  a test that failed before. *A zero-usage assistant line empties the context gauge*:
  the cost slice takes the context size only from a main-chain line whose input and
  cache counts are not all zero (`state/cost.rs` `usage`; the output count is not
  looked at); `tests/state/cost.rs::an_answer_with_no_usage_numbers_leaves_the_context_gauge`
  (context 0, not 176000, before; the test also holds the share and the forecast; that
  the 0 re-armed "Context nearly full" is the commit's reading, not asserted).
  *A `system` line with no known tag becomes a prompt*: a `system` / `local_command`
  line whose text has none of LOG_FORMAT §4's tags emits nothing, its reminders and
  tagged notices are kept (`adapter/claude/user.rs` `classify_command`);
  `tests/adapter.rs::a_local_command_line_without_a_known_tag_starts_no_turn` (the
  line's text was a `UserPrompt` of turn 1 before). *Token counts near the largest
  number overflow*: the sums saturate (`TokenSums::add`, the context size, the per-turn
  tokens in `cost.rs`, a turn's output tokens in `turns.rs`) and the forecast adds its
  growth as floats; `tests/state/cost.rs::token_counts_near_the_largest_number_stop_there`
  (it panicked before, "attempt to add with overflow"; a release build wrapped, by the
  commit's reading). *`Skipped` unbounded per `type`*: the first 64 kinds (`KINDS_MAX`)
  are counted under their own name, every later one under "other" (`OTHER_KIND`), the
  total loses nothing (`adapter/mod.rs`);
  `tests/adapter.rs::the_kinds_of_unknown_shapes_are_bounded` (1000 kinds where 65 are
  allowed, before). Two are the patches above: findings appended after the whole chunk
  (built since), a late task notification counted as model time (the patch stays, not
  applied). One is still reported only: a
  background agent stopped with `TaskStop` stays running.
  **The third sweep's four guesses, counted in the owner's logs 2026-12-22** (the opt-in
  test, `tests/real_logs.rs::the_shapes_the_third_sweep_asks_about`, numbers only; the
  counts are in [LOG_FORMAT.md](../LOG_FORMAT.md#counts-from-real-logs-2026-12-22)). The
  counter skips sidechain lines; "the next prompt" is the next user line with no result
  that is not meta; "a command tag" is `<command-name>` or `<local-command` at the
  text's start, no other tag. Within that:
  - *Finding 9* (text beside a `tool_result` dropped without a count): **not seen in
    real logs**, 0 of 13661 user lines with a result hold a text block too. Nothing to
    build.
  - *Finding 11* (usage counted on every line of a message without `apiBlockIndex`):
    **not seen in real logs**. 27694 assistant lines carry it, 21 do not, and no message
    id written on several lines is without it. Nothing to build.
  - *Finding 5* (a typed prompt that starts with one of Claude Code's tags is no
    prompt): of the user lines without a result, 1385 have the origin human, 304 none,
    154 another; the 241 that start with a command tag all have none. Command lines
    carry no origin, so "origin human means a prompt" is **safe to build**. Not built.
  - *Finding 10* (a text line with `stop_reason` null counts as the final answer): 7
    text lines have no stop reason (of 4300: `end_turn` 1469, `tool_use` 2803,
    `stop_sequence` 21), and all 7 were the last text before the next prompt or the
    log's end. The report's tightening of `is_final` would lose them: **do not build
    it.**
  Found while running the checks, and fixed the same day: `ccvista serve` and `panes dev`
  listened for SIGTERM and Ctrl+C only after `server.json` was written, so a signal in
  between ended the process with the file left (`panes_dev_stops_cleanly_on_sigterm`
  failed once on a busy machine; now `ccvista_serve::Stop`, watched before the start;
  `stop_signals.rs`). And a test of this file's issue 4 expected the running list on one
  exact tick (failed once on a busy machine; it now waits for it).
  The agents' findings, **reported, not proved here unless a line says so**:
  - *A user pane with no permissions could send any client frame* (`settings_put` with
    a webhook address, `notes_set`, `shell` `open_url`, `layout_put`): **proved, fixed
    2026-12-22**: the test saw a `settings_put` frame go out; a pane's `select` now
    carries a turn, a line, a call and a file only (`paneSelection`).
  - *`sessions_delete` with the id `.` emptied the archive folder*: **proved, fixed
    2026-12-22** (`store.rs` `deleting_a_name_that_is_not_a_sessions_id_removes_nothing`
    failed: the folder was emptied): no id starts with a dot, in the hub, the store and
    the HTTP export (which also got issue 37's colon).
  - *`file_read` returned any file under the session's folder*: **proved for Claude
    Code's and CCVista's own folders, fixed 2026-12-22** (the unit test read a made-up
    `.claude/.credentials.json` back): those two are never previewed. **Decided by the
    owner, 2026-12-22, built the same day** (`project.rs` `home_hidden`; unit test
    `the_home_folders_hidden_folders_are_never_previewed`, failed before; the hub's
    passing of the home folder is not under a test): when the session's folder is the home folder,
    the hidden folders directly under it (`.ssh`, `.aws`, `.config` and the like) are
    never previewed; a project's own hidden files (`.env`, `.github`) still are. Not
    taken: refusing everything hidden everywhere; leaving it. Widened the same day to a
    session's folder above the home folder, and `~/.claude.json` is never previewed;
    then to the hidden files directly in the home folder (the review of the day's
    commits, 2, below).
  - *Export saves the previous answer*: **proved, fixed 2026-12-22** (the test saw
    `unredacted.md` saved by a later click): the store's answer is cleared as the screen
    opens and as the button asks. A late answer to a first click that landed after a
    second click was still saved (the `export` frame named no request): fixed the same
    day, the frame takes a `req` (the review of the day's commits, 1, below).
  - *A notes pane on a leaf showing another session starts empty and overwrites that
    session's notes*: **proved, fixed 2026-12-22** (the test saw a `notes_set` go to the
    other session): every subscription asks for its notes and bookmarks once its
    session is known; the editor is read-only ("loading…") until they come. With no
    database the pane stayed on "loading…" (its saves were dropped before too): it now
    says "notes cannot be read" (the review of the day's commits, 7, below).
  - *The page pane frames a layout's `args.url` without the `pageUrl` check*: **proved,
    fixed 2026-12-22** (the test saw an iframe on the board's own origin): a layout's
    address goes through `pageUrl` as a typed one does; a refused one is no address.
  - *A redacted JSON export can stop parsing*: **proved, fixed 2026-12-22**
    (`export.rs::a_redacted_json_export_always_parses`): the second pass runs over the
    document's strings and keys before it is made text. Found on the way: a tool
    call's `summary` repeats a secret input value (`vault · login abcd1234efgh`) and
    that stayed in a redacted export. **Proved, fixed 2026-12-22**
    (`export.rs::a_value_under_a_secret_s_name_is_not_repeated_in_the_call_s_line`, over
    Markdown, HTML and JSON; it failed before on Markdown): in the export
    (`export/mod.rs` `secrets_out`) a call's input strings directly under a key that
    names a secret are replaced as the `secret-field` rule does (`redact_fields`), and
    the call's line is made again from the cleaned input. The board's own line is
    unchanged (DECISIONS).
  - *`secret-assignment` replaces part of a quoted value with spaces, or of one with
    `#`*: **proved, fixed 2026-12-22** (`redact.rs` unit
    `an_assignment_s_value_is_taken_whole`).
  - *Settings → Import… applies a file at once* (`archive_days`, `webhook_url`), where
    `ccvista config import` lists and asks; the exported file holds `webhook_url`.
    **Decided by the owner, 2026-12-22, built the same day** (`Screens.tsx`
    `ConfigFile`; two tests in `Screens.test.tsx`, failed before): the screen lists what would
    change and asks, as `ccvista config import` does. Not taken: applying at once
    without `webhook_url` and the archive limits; leaving it.
  - *A heredoc body left out by the reader can still run commands*: **proved, fixed
    2026-12-22** (`watchers.rs::a_heredoc_body_with_a_command_substitution_is_read`):
    under an end word with no quotes, a body holding `$(` or a backtick is read.
  - *`bash <(curl …)` is not flagged*: **proved, fixed 2026-12-22**
    (`watchers.rs::a_shell_fed_a_download_by_process_substitution_is_flagged`, failed
    before): `risk.rs` `split` gives the command before a `<( … )` the group's last
    command as what is piped into it, so the existing `pipe-to-shell` rule finds
    `bash <(curl …)`, `sh <(wget …)` and `bash < <(curl …)`; no new rule. As with a
    pipe, only a shell and only a download: `diff <(curl …) <(curl …)` and
    `bash <(cat install.sh)` raise nothing.
  - *Rows kept after a failed index flush are retried only when the log grows again*:
    **proved, fixed 2026-12-22** (`store.rs`
    `rows_a_failed_flush_kept_are_written_at_the_next_poll_without_new_lines`: prompts
    3, not 4, before): the recorder remembers that its last flush failed
    (`archive.rs` `flush_failed`) and tries again at every poll that copies nothing; the
    warning is logged once until a write goes through. Not changed, no failing test: a
    recorder closed before the retry. The commit says its rows come back with the next
    `index::ensure` or takeover because the session's row still holds the old size,
    seen passing in a test that was not kept.
  - *`merge` replaces a per-event hooks value that is not a list* (issue 30, one level
    down): **proved, fixed 2026-12-22**: `hook_setup::unmergeable` names it ("an event
    in its "hooks" is not a list"), so `ccvista init` and the app's Install hook…
    refuse the file and leave it as it is. Only the four events CCVista registers; what
    another event holds is never looked at. Tests, each failed before:
    `hook_setup.rs::an_event_whose_hooks_are_not_a_list_is_not_merged_over`, and the
    shape `{"hooks": {"Stop": {…}}}` added to
    `cli.rs::init_refuses_settings_that_are_not_an_object_or_whose_hooks_are_not` and
    `hook_menu.rs::a_settings_file_whose_hooks_is_not_an_object_is_left_as_it_is`.
  - Board, smaller. **Fixed in code 2026-12-22, each test seen failing first; left: the
    owner's check of the first five** (TODO, "Owner checks"):
    - *Keys act on panes hidden behind Home, End behind any screen*: on Home only `h`,
      Escape and the keys that open a screen act (`Shell.tsx`; the focused pane's own
      keys are not read there, so `h` leaves Home also over a files pane, where `h` is
      the file's versions); End behind a screen or Home is left to the browser.
      `shell/keys39.test.tsx`: "behind Home the panes take no key; h, Escape and the
      screens' keys still work", "on Home h leaves it even when the focused pane has
      its own h", "with a screen open End is the screen's, not the pane's behind it"
      (the fourth is the test's own check that the keys reach a pane with nothing over
      it).
    - *Home's "Ended today" listed the sessions that started today* (the user-facing
      docs' review): a row is today's by `last_update`, the time of its last line; a row
      without it goes by its start (`Home.tsx` `isToday`). `shell/home39.test.tsx`, "a
      session that started yesterday and ended today is under Ended today". That such
      a row stood under "Older" after a search is the commit's reading, not in the test.
    - *Enter on Search's "more" opens the hit*: Enter on a button of the search screen
      is left to the button (`Search.tsx` `onKey`). `shell/search39.test.tsx`, 'Enter on
      "more" loads more and opens no hit': no replay is sent and the key is not taken;
      that the key then becomes the click is the browser's, and the test clicks.
    - *The files pane's Enter opens a marked file no longer listed*: Enter acts only on
      a mark that has a row; the mark is kept (`panes/files/index.tsx`).
      `panes/files/files39.test.tsx`, "Enter does not open a marked file the list no
      longer shows".
    - *Two files panes on one session, one stays on "reading…"*: a preview keeps the
      last answer for its own file; the store still holds only the newest (`Preview`).
      `files39.test.tsx`, "two files panes on one session each keep their own file's
      preview".
    - *A query answer nobody waits for stays in the store*: the bridge keeps the numbers
      of the queries a frame still waits for; an answer under any other number is
      dropped as it arrives (`userPanes/index.tsx` `waiting`).
      `userPanes/query39.test.tsx`, "the answer to a query of a pane closed meanwhile
      is not kept" and "the answer to a query asked before the frame's reload is not
      kept". Nothing to see in the app.
    - *A task id with a quote breaks the tasks pane's selector*: the id is escaped
      (`CSS.escape`, `panes/tasks/index.tsx`). `panes/tasks/tasks39.test.tsx`, "a
      selection landing on a task whose id holds a quote scrolls to it". Needs a
      crafted log to see.
    - *Notes are not reset on a session switch*: not among these fixes. The features
      map names `store/apply.test.ts` › "a switch forgets the old session's notes until
      the new one's come (issue 39)", not seen failing.
  - Redaction, smaller. **Proved, fixed in code 2026-12-22:**
    - *Formats no rule matches*: five rules in `export/redact.rs`, which the secrets
      watcher names too: `aws-secret-key` (`aws_secret_access_key = …`),
      `password-flag` (`--password=…`, `--password …`), `curl-user`
      (`curl -u user:pass`, `--user`), `basic-auth` (`Authorization: Basic …`),
      `api-key-header` (`X-Api-Key: …`). Each is narrow, and the gaps are kept on
      purpose (DECISIONS says what each needs): a flag's help text, a sentence, a
      placeholder and a `$VARIABLE` stay. Narrowed the same day after `--password
      2>/dev/null`, `curl -u <user>:<token>` and `aws_secret_access_key=awsSecretAccessKey,`
      were taken for credentials. Tests: `redact.rs` units
      `credentials_given_to_a_command_or_a_header_are_found` (14 cases; no rule matched
      any before) and `help_texts_prose_and_variables_are_no_credentials` (what must
      stay; the five lines of the narrowing failed before it);
      `watchers.rs::a_password_given_to_curl_is_named_and_a_flag_s_help_is_not` (no
      finding before).
    - *Anonymizing turns `git@github.com:org/repo` into `[email]:org/repo`*: the user
      `git` on a host stays when a path follows the colon or `://` stands before it;
      any other user is still replaced (`redact.rs` `ssh_remote`).
      `export.rs::an_ssh_remote_is_no_email_address`.
  - *The archive and the database take the default file mode (0644)* (reported for
    Linux; the same on macOS): **proved, fixed 2026-12-22, Unix only**: a new archive
    log, its `meta.json`, the copies of tool results and task outputs and a new
    database are created 0600 (SQLite gives its `-wal` and `-shm` the database's mode);
    a file already there keeps the mode it has. `store.rs`
    `the_archive_and_the_database_are_made_for_their_user_only` (all six files were 644
    before; the copy of a task output is not among the six, it is made by the same
    function as a tool result's). Not changed: the folders, the `.lock` and `.keep`
    files, and files made before this build.
  **Later the same day: the third sweep, the fourth sweep, the review of the day's
  commits, and plan 6.3.** Each line: what was found, what is fixed in code, the test,
  what is left. A fix in code closes nothing: left for each that shows in the app is the
  owner's check (TODO, "Owner checks").
  - **The third sweep** ([handover-sweep3-report.md](handover-sweep3-report.md)), by
    its numbers:
    - *1, a user pane with no permissions can flood the board and the server*:
      **proved, fixed in code**, in two halves. The board's bridge
      (`userPanes/index.tsx`): one frame has four `history` requests open at most and
      four `query` requests (`OPEN_MAX`); a further one is answered at once with the
      error "too many history requests at once (4 at most)" or "too many queries at
      once (4 at most)". A query the server has not answered for 30 s no longer counts
      (`QUERY_WAIT_MS`; one sent while the board was disconnected is never answered).
      Ten `settings.set` a second (`SETTINGS_SET_PER_SECOND`; a further one: "too many
      settings.set in one second (10 at most)") and two `hello` a second
      (`HELLO_PER_SECOND`; a further one is left out, it has no `req` to answer). A frame
      remade starts its own count. Tests in `userPanes.test.tsx`, each failed before on
      its first count: "a frame has four history requests open at most; a further one
      is refused at once (issue 39)", "a frame has four queries open at most; one the
      server never answered stops counting after 30 s (issue 39)", "settings.set is
      taken ten times a second, hello twice; a new frame starts its own count (issue
      39)". The server (`hub.rs`): a pane's SQL ran inside `Hub::receive`, and one
      client's frames are handled in order, so N slow queries held that window's
      subscribe, history, settings and shell frames for N × 5 s. It runs on a
      "ccvista-query" thread, and the next tick, which the worker wakes, sends the
      answer; answers may come in another order than the questions (DECISIONS).
      `tests/hub.rs::a_heavy_pane_query_never_holds_its_own_windows_other_frames` failed
      before (the frames came as ["query", "panes"], after 5 s); the three older tests
      of pane queries keep their assertions and now tick until the answer is there.
      Seen by reading: the comment on `OPEN_MAX` still says a query "holds the window's
      other frames", which the worker ended.
    - *2, a command that ended well and printed "Exit code N" lost that line and took
      its number*: **proved, fixed in code**: the prefix is read only from a result with
      `is_error` true (`adapter/claude/result.rs`; LOG_FORMAT §5 already says it is
      written on errors only). `tests/adapter.rs`
      `a_successful_command_that_prints_exit_code_keeps_its_first_line` (the content was
      "the rest" before).
    - *3, ⌘W on `main` while another window is on screen closed it for the run*:
      **proved on the function, fixed in code**: `next_label` gives `main` back when no
      window has that label, before any `wN` (`app/src-tauri/src/windows.rs`; new cases
      in `the_next_window_takes_the_lowest_free_label`, which gave "w3" for ["w2"]
      before). The app was not started. Left: the owner's check.
    - *4, a `history` answer that comes after the pane's frame was remade went to the
      new frame under the old number*: **proved, fixed in code**: the bridge remembers
      the frame that asked and drops the answer when it is no longer the pane's frame.
      `userPanes.test.tsx`, "a history answer that comes after the frame was remade is
      dropped, not given to the new frame (issue 39)" (the new frame got
      `{type: reply, req: 2, value: []}` before). The same fault for `query`, found
      while the limits above were built: an active pane hidden and shown got a new
      frame that counted the old frame's open queries and got its answers. Each open
      query remembers its frame. `userPanes.test.tsx`, "an active pane hidden and
      shown: the new frame's queries are its own, the old frame's answers are dropped
      (issue 39)" (the new frame's first query was answered "too many queries at once
      (4 at most)" before).
    - *6, three pane messages the bridge left without an answer*: **proved, fixed in
      code**: `settings.get` with a name on `Object.prototype` (`constructor`,
      `toString`) gives `undefined` (only the pane's own key is read); `settings.set`
      with a value JSON cannot hold (a BigInt, a cycle) is answered with the error
      "settings.set needs a value JSON can hold" and nothing is stored or sent; a
      `query` limit is at most `Number.MAX_SAFE_INTEGER` (1e300 went out as it was and
      the server could not read the frame). `userPanes.test.tsx`, "three messages that
      got no answer are answered: an inherited settings key, a value JSON cannot hold,
      a limit that is no whole number (issue 39)". And the SDK's calls had no time
      limit: a call now rejects with "no answer from the board after 30 s" (`ASK_MS`,
      30,000); `connect(channel, { timeout })` sets another time in ms; an answer in
      time clears the timer, one after it is ignored. `sdk/pane-sdk/test/sdk.test.ts`,
      "a call the board never answers is rejected after 30 s, or after the time connect
      was given (issue 39)" (fake timers; nothing was rejected at 30 s before).
    - *8, a pane whose entry is not `.html`, or that uses `.wasm`, showed nothing*:
      **proved, fixed in code**: `.htm`, `.jpg`/`.jpeg`, `.gif`, `.webp`, `.wasm`,
      `.txt` and `.map` are served as what they are (`crates/serve/src/routes.rs`
      `mime`); `server.rs::a_user_panes_files_are_served_as_what_they_are` (`index.htm`
      came as `application/octet-stream` before).
    - *12, a background task's output path was cut at the first ".output" of the line*
      (also the review of the day's commits, 17): **proved, fixed in code**: the path
      ends at the first ".output" followed by the line's end, a space, ". " or a last
      "." (`adapter/claude/background.rs`; new cases in `output_files_and_exit_codes`,
      which gave `/tmp/my.output` for `/tmp/my.outputs/bg1.output` before).
    - *13, the board says "copied" whether or not the clipboard took the text*:
      **proved, fixed in code**: the board's `copy` gives the clipboard's answer
      (`lib/notice.ts` `toClipboard`: false on a refusal or with no clipboard) and
      `whenCopied` says the caller's words on success and "not copied" on a refusal. A
      copy that gives nothing (the tests' stand-ins) counts as taken. Callers: a pane's
      copy (`layout/Board.tsx`), the resume command (`lib/resume.ts`), the board's
      address in Settings, Ctrl+y ("copied board (N lines)") and `y` on a search hit
      ("copied the line"). Tests in `app/src/lib/copy.test.tsx`, each failed before: "a
      pane's copy says copied when the clipboard took the text, not copied when it
      refused (issue 39)", "the board's own copy asks the clipboard: a refusal, or no
      clipboard at all, is not copied (issue 39)", "the resume command is said to be
      copied only when it was (issue 39)", "the board as text and a search hit's line
      are said to be copied only when they were (issue 39)". Left, by reading: the
      files pane writes its own " · path copied" beside the file at once, also when the
      notice says "not copied" (`panes/files/index.tsx` `setCopied`); a user pane's
      `copy` gets no answer, so the pane itself never learns of a refusal. Left: the
      owner's check.
    - *15, a pane's page opened by itself ran outside the sandbox* (hardening):
      **proved, fixed in code**: a pane's files are served with `sandbox allow-scripts`
      in their policy, what the iframe says (`crates/core/src/panes.rs` `csp`). A new
      assertion in `tests/panes.rs::the_csp_allows_the_accepted_origins_only` and in
      `server.rs::user_pane_files_are_served_under_their_csp`, both failed before.
    - *5, 9, 10, 11*: counted in the owner's logs, above (5 safe to build, not built;
      10 do not build; 9 and 11 nothing to build). **Still only reported:** 7 (a string
      or list `toolUseResult` is kept whole) and 14 (the task tools' list has no bound,
      and the hook's quick read builds one pattern from every call id).
  - **The fourth sweep** ([handover-sweep4-report.md](handover-sweep4-report.md):
    sixteen findings, read only), by its numbers:
    - *2, a pane's `query` has no size limit*: **proved, fixed in code**
      (`store/query.rs`): the values' bytes are counted while the rows are collected (a
      text its length, anything else 8); past 8 MiB (`MAX_BYTES`) the query fails with
      `QueryError::TooLarge`, "the answer is larger than 8 MB: ask for fewer rows or
      shorter values"; a text longer than 1 MiB (`MAX_VALUE_BYTES`) is cut there, before
      it is copied and never inside a character. For `ccvista query` too.
      `tests/query.rs::an_answer_has_a_size_limit_and_a_long_value_is_cut` (the 2 MiB
      value came whole, and 20 rows of 1 MiB came back, before).
    - *3, a pane closed while it shows another session leaves that subscription
      followed*: **proved, fixed in code**: when its layout changes the board
      unsubscribes and forgets every name in `subTargets` that no leaf carries
      (`lib/subs.ts` `dropUnshown`). `layout/subs39.test.tsx`: "a pane closed while it
      shows another session gives that subscription up", "a preset that drops the
      leaf…" and "a loaded layout without the leaf…" failed before (no unsubscribe was
      sent); "a subscription another leaf still shows stays…" is a control that passed
      before and after.
    - *5, `serve --tailscale` never looks at `tailscale serve` again*: **proved, fixed
      in code for the start**: `Proxy::ended_within` waits up to 2 s (`START_WAIT`);
      when the proxy has ended, `serve` stops with "tailscale serve ended at once (…):
      the board is not on your tailnet" and exit code 1 before the address with the
      token is printed. `cli.rs::serve_stops_when_tailscale_serve_ends_at_once` (a
      made-up `tailscale` first on `PATH`; the address was printed before);
      `serve_prints_the_tailnet_address_while_tailscale_serve_runs` passed before and
      after; `tailscale.rs`
      `a_proxy_that_ends_at_once_is_seen_and_one_that_runs_is_not` is new with the
      function. Not changed: a proxy that ends later than 2 s after its start is still
      not looked at.
    - *6, every reading command re-indexes a session a recorder is writing*: **proved,
      fixed in code** (`store/index.rs`): `index_file` skips a session whose archive
      lock is held, `reindex` keeps such a session's rows, and the file is fed in chunks
      of whole lines (`archive::CHUNK`) with a write per chunk; the file's size is
      stored only with the last one. `tests/store.rs`
      `a_session_a_recorder_holds_is_left_to_its_recorder` (ensure indexed 1, not 0,
      before) and `an_archive_is_indexed_a_chunk_at_a_time`.
    - *7, the retention removes an archived session while it is replayed*: **proved,
      fixed in code**: the hub passes its `running_ids()` (followed, replayed, and the
      live list: the ones the user's own delete refuses) to `clean_archive_except`,
      which skips them by age and by size. `tests/hub.rs`
      `the_retention_leaves_a_session_that_is_being_replayed` (2 removed for 1 before);
      `tests/store.rs::retention_never_removes_a_session_in_use` was written with the
      fix, not seen failing. `ccvista clean` calls `clean_archive` as before, with
      nothing in use.
    - *8, an empty entry subscribed again can be closed while its session is read*:
      **proved, fixed in code**: `prepare` clears `empty_since` on the entry it returns
      a build for. A unit test in `hub.rs`,
      `an_empty_entry_subscribed_again_is_not_closed_while_its_session_is_read` (0
      entries for 1 after a tick 31 s later, before).
    - *9, a lock file is unlinked while it is the lock*: **proved on Unix, fixed in
      code** (`store/archive.rs`): after `try_lock`, `take_lock` checks that the open
      file is the file at the path (device and inode on Unix; volume serial number and
      file index on Windows, **not compiled here**) and tries again later when it is
      not; `remove_free_lock` unlinks only the file it locked; the retention takes each
      session's lock before its files, removes the lock file last, and leaves out of
      its answer a session whose lock a recorder took since the list was made. Unit
      tests (Unix only), each seen failing on the same code split into the functions
      they call, before the check was added:
      `a_lock_file_unlinked_before_it_is_locked_makes_no_owner`,
      `a_lock_file_made_since_this_one_was_opened_is_not_removed`,
      `the_retention_takes_a_sessions_lock_before_its_files`.
    - *10, the carry-over hook reads the whole previous log, and carried notes gain a
      line each time*: **proved, fixed in code** (`crates/cli/src/hook.rs`): the log is
      read from its end in blocks (1 MiB, then doubling) and the reading stops at a
      whole list (`TodoWrite`'s, or a carried one); a task-tools list is read back to
      the log's start, or to a cap of 64 MiB (`TODO_TAIL`: a list made further back is
      carried without the items made there, or not at all). Notes that were themselves
      carried over lose their own first line before the new one is added. Tests:
      `hook.rs` `a_whole_list_is_found_from_the_end_of_the_log` and
      `no_more_than_the_cap_is_read` (seen failing on the read moved behind a reader),
      `cli.rs::carried_notes_start_with_one_carried_over_line` (two lines before);
      `the_task_tools_list_is_read_back_to_its_first_line` and
      `a_log_shorter_than_a_block_and_an_empty_one` passed before and after.
    - *11, `ps --kill`'s hard kill goes to a pid*: **proved on two pure functions,
      fixed in code** (`crates/cli/src/ps.rs`): each listed process keeps its start
      time; a pid that names a process started at another time is taken as ended and
      not killed; the hard-killed are counted as stopped. Exit codes are as they were.
      `only_the_process_that_was_listed_counts_as_still_running` and
      `a_process_killed_hard_counts_as_stopped`, both failed against the old logic
      moved into those functions. That a refresh replaces a reused pid's entry is read
      in sysinfo 0.37.2's source for macOS and Linux; its Windows refresh was not seen
      to do so.
    - *12, a leaf's own replay that the server refuses stays an empty pane*: **proved,
      fixed in code** (`store/apply.ts`): an `error` frame with the code `no_archive`
      that names a subscription other than `main` which is replaying clears its
      `replaying` and sets `replayError`, which the shell shows as "replay refused: …".
      `lib/replay39.test.tsx`, "a leaf's replay the server refuses stops replaying and
      the strip says why" (failed before); "another error for the leaf's subscription
      leaves its replay as it is" is a control.
    - *15, `import-ccview` follows links in a session's folder*: **proved, fixed in
      code**: links are skipped, and a session's folder that is itself a link is not
      copied (`crates/cli/src/import.rs`).
      `cli.rs::import_ccview_skips_links_in_a_sessions_folder` (Unix only; failed
      before).
    - *16, the hook accepts a session id with a colon or a leading dot*: **proved,
      fixed in code**: `safe_id` is `ccvista_core::paths::safe_id`, one function for
      the hub and the hook. `cli.rs::the_hook_refuses_an_id_with_a_colon_or_a_leading_dot`
      (`.x.json`, `C:x.json`, `a:b.json` and their `.ended` files were written before).
    - *1, the app and `ccvista serve` on one data folder recorded each hand approval
      twice and posted each webhook notice twice*: **built (owner, 2026-12-22)**
      (`hub.rs` `speaks_for`, `speaks_for_all`; `archive::any_held` is new). A hub posts
      a session's notices to the webhook when one of its recorders holds that session's
      archive lock, or when nobody holds it (recording off everywhere, or no recorder
      got the lock: as before). It counts a hand approval under the same rule, and only
      with Recording on, as before. So a process with Recording off beside one that
      records the session posts and counts nothing. The budget alert is no session's:
      it is posted by a hub that holds at least one session's lock, or by each while no
      lock in the archive is held. System notifications are unchanged, one per process.
      `tests/hub.rs`, hubs on one data folder, both failed before:
      `of_two_processes_on_one_data_folder_the_one_that_records_counts_and_posts` (three
      hubs, the third with Recording off: each shows the notification; the webhook gets
      one post, from the hub that records; one row in `approvals`) and
      `of_two_processes_on_one_data_folder_the_one_that_records_posts_the_budget_alert`
      (both show "Budget passed", the recorder alone posts it; a hub alone, following
      nothing, posts it as before). **Still open:** the budget alert still goes twice
      when each process holds a different session's lock, or when neither holds any;
      Recording turned off in one process leaves the other recording (a hub's
      `recording` is read at its start and changed only by its own `settings_put` or
      tray; reading it from the database on each tick is not built); and, by reading,
      nothing is posted or counted during the moments a recorder that takes a session
      over reads its archive again on its worker (under no test).
    - *4, `import-ccview` brought in sessions the retention removed at the next sweep*:
      **built (owner, 2026-12-22)** (`crates/cli/src/import.rs` `retention_days`,
      `older_than`). The sessions it brings in that are older than the retention's days
      are marked to keep, and it says so before its question, also with `--yes` and when
      the answer is no: "N of them are older than D days: they are marked to keep, so
      the retention leaves them." (for one: "is", "it"). Counted: only sessions
      CCVista's archive has no log of yet; the days are the stored `archive_days`, 90
      when it is not set, no limit when it is 0 or less (nothing said, nothing marked);
      the age is the retention's own (the meta's `last_update`, else the log's time).
      The setting is read only from a database that exists: a refused import still
      makes none. Tests, each failed before on its assertions: `cli.rs`
      `import_ccview_marks_the_sessions_older_than_the_retention_to_keep` (the sentence
      before the question; no database after "n"; the keep markers of the two old
      sessions, none for the young one; `clean_archive` at a made-up `now` removes
      nothing, and removes one once its marker is taken away) and
      `import_ccview_counts_by_the_retention_setting_and_only_what_it_brings_in`
      (`archive_days` 0: nothing said or marked; 30: said for one; a session already in
      the archive is neither counted nor marked); `import.rs`
      `a_session_is_old_when_its_last_update_is_more_than_the_days_ago` (`older_than`
      with a `now` that is given; it failed against a stub that returned none).
    - **Left as they are by the owner's word (2026-12-22), not built:** *13*, exit codes
      differ between commands (declining a question, "nothing found"): one rule at a
      version boundary, after v1. *14*, a pane with the database permission reads the
      `settings` table too, the webhook address with it (also the pane SDK review, A2):
      hiding it is after v1; the install question says what the permission reaches.
  - **The review of the day's commits**
    ([handover-review-today-report.md](handover-review-today-report.md): seventeen
    findings, read only), by its numbers:
    - *1, Export still saves an earlier click's answer that comes after the later
      click*: **proved, fixed in code**: the `export` frame takes an optional `req`,
      which the answer and any error for it carry (PROTOCOL has it). The board sends
      `export-<n>`, keeps the last one sent (a module variable of `Screens.tsx`, so a
      screen closed and opened again still knows it), and saves only the answer that
      carries it; an answer with no id is not saved. `tests/hub.rs`
      `an_export_answer_carries_the_requests_id` (the answer's `req` was null before)
      and `Screens.test.tsx`, "export: the first click's answer that comes after the
      second click is not saved" (`unredacted.md` was saved before). Left: the owner's
      check.
    - *2, the home folder's secrets are still previewed*: **(a) and (c) proved, fixed
      in code** (`project.rs`): `home_hidden` holds whenever the home folder is the
      project folder or under it (a session started in `/Users` or `/`) and judges the
      path from the home folder; Claude Code's `~/.claude.json` joins what the hub never
      previews (`project::never_previewed`). Unit tests, both failed before:
      `a_project_folder_above_the_home_folder_hides_its_hidden_folders_too`,
      `claude_codes_own_file_in_the_home_folder_is_never_previewed`. **(b) built (owner,
      2026-12-22, the second choice of that day):** a hidden file directly in the home
      folder (`~/.netrc`, `~/.git-credentials`, `~/.npmrc`, `~/.pgpass`,
      `~/.zsh_history`) is not previewed either, when the session's folder is the home
      folder or one above it. One note for a hidden file and for a file in a hidden
      folder: "a hidden file or folder of your home folder: not read". A project's own
      hidden files and folders, further down, are still read. No new test: the
      assertions of three changed, their names kept, and each failed before on a hidden
      file that was read: `the_home_folders_hidden_folders_are_never_previewed`
      (`.netrc`, also through `src/..`, refused; `code/.env` read),
      `a_project_folder_above_the_home_folder_hides_its_hidden_folders_too`
      (`home/.profile` refused) and
      `claude_codes_own_file_in_the_home_folder_is_never_previewed` (`.profile`
      refused, with the note). `footprint.rs`'s row and SECURITY's table say so. Left:
      the owner's check (TODO, "Owner checks").
    - *3, a JSON export keeps part or all of a value under a secret's key*: **proved,
      fixed in code** (`export/redact.rs` `redact_field`): the key alone decides (the
      rule's own name part, `SECRET_KEY`); a value of four characters or more that is
      not already `[REDACTED…` is replaced whole. The rule for text is the pattern it
      was; no expected export file changed.
      `export.rs::a_value_under_a_secret_s_name_is_replaced_whole` (before:
      `"password": "[REDACTED:secret-field] horse battery"`, and `p&ss w0rd` whole).
    - *4, an idle process updated later hides a working one*: fixed, issue 26 above.
    - *5, frames held while disconnected grow without end*: **proved, fixed in code**
      (`transport/ws.ts`): a held `layout_put` replaces the one held for the same name,
      a `settings_put` is merged into the one held (the newer value of a key wins), and
      a refused connection (4403) empties what is held; nothing is held after it or
      after `close()`. `ws.test.ts`, "held while disconnected: one layout per name, the
      newest; the settings as one frame" and "a refused connection drops what was held
      and holds nothing more" (both failed before).
    - *7, a notes pane stays on "loading…" with no database*: **proved, fixed in
      code**: while the notes have not come and a `no_store` error is among the board's
      newest errors, the editor's head says "notes cannot be read"; it stays read-only.
      The error names no subscription and no request, so any `no_store` counts
      (DECISIONS). `notes.test.tsx`, "with no database the editor says the notes cannot
      be read, not loading…". Not checkable by hand in the app (it always has a
      database).
    - *8, a call whose result never comes counted as tool time up to the turn's end*:
      **proved, fixed in code** (`state/timing.rs`): at the next prompt the calls are
      only kept; when a result comes for a call of the turn before, that turn gets the
      call's time up to its end (and is sent again) and the current turn the time since
      its prompt. The same numbers as before for a call that does end, nothing for one
      that does not. `tests/state/timing.rs`
      `a_call_whose_result_never_comes_adds_no_tool_time` (56 s of tools and no model
      time in a 50 s turn, before); issue 38's
      `a_call_running_when_a_queued_prompt_starts_the_next_turn_keeps_its_time` still
      passes.
    - *10, `release_held` reads every setting on every tick*: **proved, fixed in
      code**: while a session no entry follows holds notices, the hub keeps the
      settings it read and reads them again a minute of the ticks' own time later
      (`HELD_SETTINGS_EVERY`); the quiet hours are still judged on every tick, by the
      minute. A setting changed meanwhile reaches these notifiers up to a minute late.
      `tests/hub.rs`
      `the_settings_are_read_once_a_minute_while_a_left_session_holds_notices` (the
      quiet hours' end written to the database is not seen 1 s and 59 s after the
      read, and is 61 s after).
    - *16, a pane's selection: `call` and `file` of any length*: **proved, fixed in
      code**: one over 4,096 characters (`SELECT_TEXT_MAX`) is left out, as a value of
      the wrong kind is; the turn still selects. `userPanes/selection39.test.tsx`, "a
      pane's selection leaves out a call or a file over 4,096 characters".
    - *17*: the third sweep's 12, above.
    - **Open, the owner's call, not built:** *11*, on Home the board's own keys that
      are not screens are silent (theme, density, layout, follow newest, copy board,
      the pane menu, the replay keys); the same rule now also holds for the menu bar's
      and the tray's items, below, so the choice covers both.
    - **Left as it is by the owner's word (2026-12-22):** *12*, with a screen open,
      Enter and Space on a strip button do nothing (a click works). Issue 34's test in
      `keys34.test.tsx`, "a button behind an open screen that still has the keyboard's
      focus is not pressed (issue 34)", is the one that holds.
    - **Still only reported:** 6 (a result that comes after the main thread's answer
      forgot its call is counted as an orphan: two processes on one session), 9 (the
      status reader's scan is paid per followed running session; not measured), 13 (a
      session id of blanks and dots on Windows; a guess), 14 (Ctrl+C while `ccvista
      serve` starts, if the start hangs), 15 (the indexer's copies of calls; the report
      says no fix is needed).
  - **The pane SDK review and the trial**
    ([handover-sdk-report.md](handover-sdk-report.md), read only;
    [handover-sdk-trial-report.md](handover-sdk-trial-report.md), a pane built from the
    documents alone, seen in headless Chrome, not in the desktop app). Most of both is
    about the documents: [USER_PANES.md](../USER_PANES.md) was rewritten from the code
    and the SDK got a README (`sdk/pane-sdk/README.md`) the same day. Matched by the
    commits and by those two files' text:
    - *The review, fixed in code:* B2 (a `query` sent while the board is disconnected:
      the SDK's call rejects after 30 s; the bridge still drops the query), B3, B4, B5
      (the three messages without an answer, the third sweep's 6 above), B8 (answers
      reaching a remade frame, the third sweep's 4 above), C8 (a pane's slow queries
      held its own board: the worker and the four open queries), D3 (the file types, the
      third sweep's 8; any other ending is still `application/octet-stream`). In part:
      A4 (`copy`: the board's notice now says "not copied"; no size limit and no
      user-action rule were added), A5 and D4 (the policy's `sandbox allow-scripts`;
      the navigation half is issue 22).
    - *The review, fixed in code later the same day* (the thirteen commits e04cf2c to
      711b243; each test named failed before its fix unless said):
      - D2: a manifest with a slice name that is not one (`session` and `system` too),
        or a `tileThreshold` that is not `{w, h}` numbers, is refused by name
        (`crates/core/tests/panes.rs`
        `an_unknown_slice_and_a_bad_tile_threshold_are_refused_by_name`); an origin's
        port is optional and the refusal says so
        (`an_origin_may_leave_the_port_out_and_the_refusal_says_so`). The check is made
        on installed panes too: one installed earlier with an unknown slice or a bad
        threshold is no longer listed or shown, `panes remove` answers "no installed
        pane named", and a corrected install under the same id replaces it (by reading
        `get`; no test). Left of D2: `version` is free text, a linked `manifest.json`.
      - D1: a built-in pane's id is refused at install and by `panes dev`
        (`a_built_in_panes_id_is_refused_at_install`; `app/src/panes/builtin.test.ts`,
        "the core's list of built-in pane ids is the registry's").
      - A9: a path with a `\` is refused (`a_path_with_a_backslash_is_refused`). Not
        run on Windows.
      - A7's two weak spots: `panes remove` deletes `pane:<id>`, and `--yes` prints what
        it accepts before the copy (`crates/cli/tests/cli.rs`
        `panes_remove_deletes_the_panes_settings_and_yes_says_what_it_accepts`;
        `panes_remove_makes_no_database_where_there_is_none`, of which the commit does
        not say that it failed). Nothing shows what changed since the last install.
      - A2 (the fourth sweep's 14 above), the words: the install question says what the
        database holds (`crates/cli/src/panes.rs`
        `the_database_question_says_what_the_database_holds`). What is allowed is the
        whole database, as before. Whether a pane's query should reach the
        `settings` table at all is left until after v1 (the owner, 2026-12-22).
      - A3, the words: `panes dev` prints "allowed without asking: …"
        (`panes_dev_says_what_it_allowed_without_asking`, Unix only). It still allows
        everything unasked.
      - C2, the `panes dev` half: the board asks `panes` again at each `pane_reload`
        (`app/src/userPanes/manifest39.test.tsx`, "a pane_reload asks for the panes
        again, and a changed manifest takes effect at once": new slices, entry, title
        and the database permission). The install half is words: install's last line
        says to reload an open board
        (`panes_install_ends_by_saying_to_reload_an_open_board`).
      - C6: `render` draws once per burst, and `stop()` cancels a waiting draw
        (`sdk/pane-sdk/test/sdk.test.ts`, "render draws the view for the mode, again
        after a change, once per burst", with fake timers).
      - B1: `connect()` outside the board rejects at once ("connect outside the board
        is rejected at once, with what to do (issue 39)").
      - B9: one request counter for the page ("two connects in one page do not share
        request numbers: a reply settles one call (issue 39)").
      - C7: `letter-count-sql` asks for 1,000 rows (`test/examples.test.ts`,
        "letter-count-sql asks the database for this session and draws the rows").
      - Table E, three rows of seven: `onSlice`'s handler gets `T | null`, `select`
        takes `Selected`, a `query` parameter may be a number
        (`sdk/pane-sdk/test/types.ts`, checked by the lint, not a test that runs).
      - The report's section 3, item 3: `make examples` installs the SDK's packages
        first (no test; run once). Section 2's two SECURITY rows: only the command
        installs and removes a pane (`crates/core/tests/footprint.rs`
        `only_the_command_installs_and_removes_a_pane`).
      - Not run anywhere: a real browser or the Mac app for the SDK's changes (jsdom
        and fake timers only); Windows for the backslash.
    - *The review, said in the documents, the code as it was:* A1 (`slices` is a list
      of what the pane is sent, not a limit on what it reads), A6 (`'self'` is the whole
      server), C1 (`pane.status` and `pane.session` are as they were at `init`), C3 (an
      active pane is destroyed, not told `visible: false`), C4, C5, D5.
    - *The review, still only reported:* B6 (`settings.set` resolves before the server
      answers), B7, C9, the other four rows of table E. Left of the fixes above:
      `good_origin` still takes text such as `https://a:b`; a pane removed from the
      command line stays registered on an open board until it is reloaded; nothing
      tells an open board of an install or a remove.
    - *The trial's 22 gaps:* answered in USER_PANES or the README: 1, 3 to 17, 19 to
      21; 18 is now in the type too (`params` is `(string | number)[]`, bound as text).
      In part: 2 (the events' kinds and one example; the fields are still a link to
      SPEC Appendix A). Still only reported: 22 (no command checks a pane's folder).
    - *The trial's 10 suspected defects:* fixed in code: 2 (an unknown slice name is
      refused) and 3 (a built-in's id is refused), above. In part: 6 (a message
      of an unknown type still gets no reply from the bridge; the SDK's own calls now
      reject after 30 s). Said in the documents, the code as it was: 1 (the board's keys
      stop after a click inside a pane), 4 (install without a terminal exits 0
      with the database refused), 5 (`panes dev` records), 7 (a session change remakes
      the frame), 10 (which log `panes dev` follows). Still only reported: 8 (the
      examples' local SDK copies are stale; not checked), 9 (a pane's files are served
      without the token).
  - **Found the same day beside the reports, fixed in code:**
    - *A board key from the menu bar or the tray acted behind a screen or Home*: the
      app's `#key/…` actions went past the rule a pressed key is held to: Zoom pane,
      Pane menu…, Catch up, Follow newest, Home and Copy board acted on the panes
      behind a screen or Home. One rule (`Shell.tsx` `covered`) now serves both: behind
      a screen only Escape's "back" and the keys that open a screen act; behind Home
      those and Home's own. `shell/hash39.test.tsx`: "behind a screen the menu bar's
      keys are silent; the ones that open a screen act" and "behind Home the menu bar's
      keys are silent; Home's own and the screens' act" failed before; "with nothing
      over the board the menu bar's keys act" is a control. `hash.test.ts`'s "the
      actions do what their keys do" asserted the old behaviour (Pane menu… behind the
      export screen): its key now runs before its screen. Left: the owner's check.
    - *In the files pane `y`, `Y`, `g` and Ctrl+o acted on a marked file the list no
      longer shows*: as Enter already does, they take the mark only while the list
      shows it; otherwise the open file, else nothing. Ctrl+o also needs its file's row
      in the list. `panes/files/files39.test.tsx`: "y, Y, g and Ctrl+o leave a marked
      file the list no longer shows alone" and "with a file open and the mark hidden, y
      and Y copy the open file", both failed before. Left: the owner's check.
    - *An Ended today card on Home printed when the session started*: it prints the
      time of the last line (`last_update`); a row without it, and an Older card, the
      start (`Home.tsx` `ArchivedCard`). `home39.test.tsx`, "an Ended today card prints
      when the session ended, not when it started (issue 39)" (failed before); "an
      Older card still prints when the session started" is a control. Left: the owner's
      check.
    - *Home's search test gave the answer where Home does not read it*: a test fix
      only (`Home.test.tsx`, "ended today lists today's row; older lists the other
      after a search": it set `sessions`, Home reads `homeSessions`). It passed before
      and passes after; no failure was found in Home.
  - **Plan 6.3, better notifications**
    ([phase-6-plumbing.md](phase-6-plumbing.md), 6.3; owner's note 26). Parts 1, 2 and
    3 built (part 1 by another rule than the plan's), 4 has nothing to build:
    - *Part 2, the title names the project*: every kind a session sends gets the name
      of the folder the session works in after its title ("Claude needs your approval ·
      demo"), the name the tray shows (`hub.rs` `project_name`, from the log's cwd;
      `notify.rs` `Notice::named`). The folder's name only, never its path. Nothing is
      added when the folder is not known: a log that has not said its cwd, the budget
      alert, a summary released for a session no entry follows any more. The body and
      the webhook are as they were. `notify.rs`
      `a_title_names_the_project_folder_when_known`; three tests of `tests/hub.rs` now
      expect "… · demo".
    - *Part 3, the sound*: one switch (owner, 2026-12-22: "one switch for sound"), the
      setting `notify.sound`, "default" (also when unset or any other value) or "none";
      Settings has the row "Notification sound". `Shell::notify` takes `sound: bool`.
      The app gives the notification the system's own sound: on macOS the literal
      `NSUserNotificationDefaultSoundName`, on Windows `Default`, elsewhere no name
      (read in the sources of the versions in `Cargo.lock`). By that source
      notifications were silent on macOS until now. **Not heard on a real
      notification: no test shows one.** Tests: `notify.rs`
      `the_sound_is_on_unless_the_setting_says_none`; `tests/hub.rs`
      `a_notification_sounds_unless_the_sound_setting_is_none`; `Screens.test.tsx`,
      "settings: the notification sound is default until none is chosen, and is saved
      (step 6.3)"; `app/src-tauri/src/shell.rs`
      `a_silent_notification_names_no_sound` (new with the function, never seen
      failing). Left: the owner's check.
    - *Part 4, colours*: a system notification takes no colour; nothing built
      (DECISIONS).
    - *Part 1, the duplicate approval notice*: **built (owner, 2026-12-22), as one
      notice per open prompt** (`notify.rs` `Notifier::status`, the field `prompt`).
      The plan's skip by call id matched neither real case found: a prompt seen before
      its call's line is in the log, and a second call's line logged while the
      dangerous prompt is open. The rule built: one open prompt is one wait, told by
      the state's `statusUpdatedAt` (the notifier's `since`). For one prompt, one plain
      approval notice; a second only when it adds "a dangerous command"; none after one
      that said it. So a prompt seen before its dangerous call's line still gives two,
      the plain one and then the dangerous one. Without a `since` the old rule stays,
      once per call. A call passed over is not marked as posted and its held finding
      stays held: a prompt of its own later, or its result, still says it. The webhook
      gets what the notifier gives. `tests/hub.rs`, both failed before:
      `a_prompt_seen_before_its_calls_line_is_one_notice_unless_the_call_is_dangerous`
      (two plain notices before) and
      `another_calls_line_while_a_prompt_is_open_brings_no_second_notice` (the
      dangerous notice, then a plain one for the other call, before); both also hold
      what the webhook got. `notify.rs`
      `one_open_prompt_is_one_approval_notice_unless_a_later_one_adds_the_danger` was
      written with the change and **not seen failing**. **Not verified:** that Claude
      Code moves `statusUpdatedAt` for every new prompt (if two prompts shared one, the
      second would get no notice). **Suspected by reading, not tested:** with a second
      call's line logged while a prompt is open, the hub's `entry.asked` becomes the
      newer call, so the first call's hand approval is probably not counted (issue 38's
      "a hand approval is credited to the newest pending call", above; not new with
      this change). Left: the owner's check (TODO, "Owner checks").
  **The six harsh reviews of 2026-12-23, the architecture review and the visual audit.**
  Six read-only reviewers told not to agree
  ([handover-reviews-2026-12-23.md](handover-reviews-2026-12-23.md); the core's whole in
  [handover-review-core-report.md](handover-review-core-report.md)), an architecture
  review ([handover-architecture-review.md](handover-architecture-review.md)), a visual
  audit ([handover-visual-audit.md](handover-visual-audit.md)) and what the day's
  writers and fixers found beside
  ([handover-followups-2026-12-23.md](handover-followups-2026-12-23.md)). Those files
  hold the findings; here is only what is fixed in code since, by the commit's subject
  in a few words and its test, and what is open. The rule of each fix is in DECISIONS
  (2026-12-23); the code and tests per feature in FEATURES. A fix in code closes
  nothing: what shows in the app is the owner's check (TODO, "Owner checks"). Each
  batch ran its own tests in its worktree; the full `make lint && make test` on the
  merged `dev` had not been run when this was written
  ([handover-2026-12-23.md](handover-2026-12-23.md) says where that stands). Nothing
  here ran on Windows or Linux, and nothing was seen in a window.
  - **Fixed in code, review 1 (the breaker: the fixes of 2026-12-22):**
    - *1, an import makes the retention remove the user's own sessions*: "sessions kept
      do not count toward the archive's size limit" (`9039a8c`);
      `cli.rs::an_import_marked_to_keep_does_not_make_the_retention_remove_the_users_own_sessions`.
    - *2 and 8, a redacted export keeps passwords, and the rules replace ordinary
      text*: eight commits, "a password given to curl is redacted however -u is written"
      (`9dbe216`) to "a short password flag counts only on its program's own command"
      (`5bac59d`); the ten tests of `crates/core/tests/redact.rs`. What it still keeps
      is under "Open" below.
    - *3, a prompt's webhook post lost while the recorder takes the archive over*: "a
      hub whose recorder is taking the archive over on a worker posts … once the worker
      holds the lock" (`9f3111c`);
      `hub.rs::a_prompt_while_this_hubs_recorder_takes_the_archive_over_is_posted` and
      `::a_process_trying_for_a_lock_another_holds_posts_nothing`.
    - *4, a file `..jsonl` empties the archive*: "a file in the archive whose name is
      not a session's id is no session" (`c68f590`);
      `store.rs::the_retention_never_empties_the_archive_for_a_file_named_dot_dot_jsonl`,
      `cli.rs::import_ccview_skips_a_log_whose_name_is_not_a_sessions_id`.
    - *5, the preview reads key files under the home folder*: "a file in a hidden folder
      of the home folder is never previewed, also when the session runs in that folder"
      (`84717e8`), "a file in an application data folder … is never previewed"
      (`6fc1b99`); `project.rs`
      `a_project_in_a_hidden_folder_of_home_is_listed_and_never_previewed`,
      `the_home_folders_application_data_is_never_previewed`.
    - *6, a pane writes the clipboard without limit; no rate limits*: "a pane's copy is
      taken three times a second…" (`e0fb7a6`), "settings.get … twenty times a second,
      select and found … fifty" (`ba7958c`), "what one frame may ask is one table
      (LIMITS)" (`66d1497`); five tests of `userPanes.test.tsx` (FEATURES F-56). The
      constants the third sweep's finding 1 names above (`OPEN_MAX`, `QUERY_WAIT_MS`,
      `SETTINGS_SET_PER_SECOND`, `HELLO_PER_SECOND`) are fields of `LIMITS` now.
    - *7, a pane's statement builds hundreds of MB*: "a pane's query builds no value
      over 16 MiB, its answer is counted as JSON, and eight run at once" (`26a7ece`);
      `query.rs::a_statement_that_builds_a_400_mb_value_is_refused`,
      `::an_answer_inside_the_size_limit_is_not_a_frame_six_times_the_limit`,
      `hub_query_cap.rs::a_panes_queries_past_the_cap_are_answered_busy_and_a_slot_comes_free`.
    - *By reading, `delete_session` deletes without the lock*: "the user's delete of a
      session takes its lock first" (`77dba26`);
      `store.rs::deleting_a_session_holds_its_lock_until_its_files_are_gone`.
  - **Fixed in code, review 2 (the core):**
    - *The tests pane shows runs that did not pass as passed*: six commits, "a test
      command that ended in an error is never shown as passed" (`6a17162`) to "go test
      counts tests only, and a pytest summary in colour is read" (`27fc17e`); then "a
      test run whose exit status a pipe or '|| true' hides … is neither passed nor
      failed" (`34d01d8`), "the tests pane says in words how a run ended" (`eba0006`),
      "the review export says of a test run what the tests pane says" (`df4c0a6`).
      Tests: `tests/state/tests.rs` and `tests/watchers.rs`, the `tests_…` ones;
      `tests.test.tsx`; `export.rs::the_review_says_of_a_test_run_what_the_tests_pane_says`.
    - *Claims missed, non-claims flagged, an edit after the run ignored*: "a claim is
      backed only by a run after the last file change, and more claims are read as
      claims" (`5118e0b`); `watchers.rs::claims_phrases`,
      `::claims_an_edit_after_the_passing_run_unbacks_the_claim`,
      `::claims_a_run_after_the_last_change_backs_the_claim`. On the review's lists: 12
      of 14 claims missed → 0, 8 of 12 non-claims flagged → 0 (the rules were fitted to
      them); on phrases they were not written against: 5 of 16 missed, 0 of 14 flagged.
    - *Risk: 70 of 78 dangerous commands unflagged*: six commits, "a substitution is
      read where it stands" (`a570f15`) to "a cd inside a group ends with it"
      (`7443030`), 22 rules added; `crates/core/tests/risk.rs`. By the batch's count: 4
      of 78 unflagged, 5 of 49 harmless ones marked (27 before); the two lists are
      printed by a test, not asserted.
    - *Parallel calls counted twice in tool time*: "tool time counts the time calls ran
      side by side once" (`4cd480b`);
      `timing.rs::timing_parallel_calls_are_not_counted_twice`,
      `::timing_overlapping_calls_do_not_pass_the_turns_length`.
    - *Cost $0.00 for a model the saved total does not know*: "a turn with tokens of a
      model the saved total has no price for has no cost" (`37af099`);
      `cost.rs::cost_of_a_model_the_saved_total_does_not_know_is_not_zero`, `cost.test.tsx`
      "tokens of a model with no price yet are named, not counted as $0".
    - *A session id that leaves the archive*: "the recorder refuses a session id that
      names a file outside the archive" (`c09c596`);
      `store.rs::the_recorder_refuses_a_session_id_that_leaves_the_archive`,
      `locator.rs::an_id_that_names_no_file_of_its_folder_is_not_a_sessions`.
    - *The cost slice sent whole per API message; a turn's end going back*: "an API
      message sends its turn's tokens and the cost totals, not every turn" (`875c6cb`),
      "a saved total sends the turns again only when a model's price moved by half a
      percent" (`2dbe31a`), "a turn's end never moves back in time" (`cd5a810`);
      `cost.rs::an_api_message_sends_its_turn_and_the_totals_not_every_turn`,
      `turns.rs::turn_end_never_goes_back_in_time`. This is also review 4's measured
      finding (state building quadratic in turns).
  - **Fixed in code, review 3 (the board), by its numbers:**
    - *1, the strip clips its buttons*: "the strip's 'what Claude is doing' shrinks and
      ends in an ellipsis" (`c08ef77`); a `Strip.test.tsx` test on the CSS text.
    - *2, a paused board catches up while the user reads downward*: `410a1a7`;
      `following.test.tsx` "a paused board does not catch up while the user scrolls
      down through what they read".
    - *3, a text field swallows every board key*: "Escape always leaves a text field…"
      (`c3f5de5`), narrowed by the owner the same day: "in the notes editor … only
      Escape is the board's" (`2e1987a`); `keys-fields.test.tsx`.
    - *5, `/` opens a filter box in panes with no filter*: `efa1625`;
      `filter-panes.test.tsx`.
    - *7, a click on a replayed session's own tab*: `967e85b`; `Strip.test.tsx`.
    - *8, "saved" and "bookmarked" before the server answered; offline notes dropped*:
      "notes and bookmarks saved with no connection are held…" (`6f9191f`), "the notes
      editor says 'saved' and b says 'bookmarked' once the server has answered"
      (`3ed9fad`), "notes sent and not answered yet outlive the editor" (`9468876`);
      `ws.test.ts`, `notes.test.tsx`.
    - *9, focus and zoom after a reconnect*: `4c3c65b`; two tests of `App.test.tsx`.
    - *10, keys act behind the open pane menu*: `b68226d`; `keys39.test.tsx`,
      `hash39.test.tsx`.
    - *11 and 12, the "default" button's clash; the notes editor's new-entry key*:
      `f99986f`; `Screens.test.tsx`, `notes.test.tsx`, `keys.test.ts`.
    - *13, with no database the app's window never subscribes*: `ae42c30`;
      `following.test.tsx`.
    - *18 (the first half), CapsLock turns `f` into `F`*: `9161a88`; `keys.test.ts`,
      `keys39.test.tsx`.
  - **Fixed in code, review 4 (the senior engineer):** five of the nine surviving
    mutations have a test now: `store.rs::a_log_rewritten_with_other_content_stops_the_recorder_and_the_archive_stays`,
    `store.rs::a_turns_failed_test_count_is_written_for_a_failing_run_only`,
    `hub.rs::system_off_stops_the_samples_of_the_client_that_sent_it_only`,
    `hub.rs::an_unchanged_status_is_sent_again_after_five_seconds_and_not_a_millisecond_before`,
    `apply.history.test.ts` "a history answer between live events leaves the live events
    as they were"; the cost ones by "the cost arithmetic is pinned by tests with exact
    values" (`72e6d0b`). *A panic in the tick freezes the board*: "a tick that panics
    ends alone…" (`d1d8353`), "a hub whose ticks keep panicking drops its clients…"
    (`baca1db`); `tests/hub_tick_panic.rs`. *The release workflow*: seven "Release:"
    commits (`1ff4363` to `0e3941a`): the tag tied to the version, `--locked`, the
    compiler read from `rust-toolchain.toml`, write permission only where a job
    uploads, `SHA256SUMS.txt`, a pre-release for a tag with a suffix. **The workflow was
    not run.**
  - **Fixed in code, review 5 (the attacker), by its numbers:**
    - *1, a repository's git config makes CCVista run a program*: `a3ea517`; six tests
      of `tests/state/git.rs`.
    - *4, redaction misses common shapes*: "a secret in an address's parameter, a Slack
      webhook, an npm token and an Azure key" (`50d390f`);
      `redact.rs::a_secret_in_an_address_or_of_a_known_shape_is_gone`.
    - *5 (in part), the webhook follows redirects*: `6e18997`;
      `webhook.rs::a_redirect_is_not_followed_and_is_reported_as_its_status`.
    - *6, one pane query took 821 MB*: `26a7ece`, above.
    - *7 (three of five)*: the install record by letter case (`5797074`;
      `server.rs::a_panes_install_record_is_not_served_under_another_spelling`), no
      `Host` check (`7bdc04a`; three tests of `server.rs`), the data folder 0755
      (`ef2f2a0`; `server.rs::the_data_folder_and_the_servers_file_are_their_users_only`).
  - **Fixed, review 6 (the stranger) and the follow-ups' section 1:** documents, by the
    "Docs:" commits `88b004e` to `7ae8c11` (the README, the help's privacy and
    troubleshooting pages, the release notes for 0.2.0-rc.1, SPEC, PROTOCOL, EXPORT;
    the SDK package marked private); the tracked settings no longer allow `gh pr merge`
    (`85cabc6`); the command line: `hook` and `measure` hidden, examples in every
    `--help`, `init --yes`, `y` or `yes`, unknown values an error (`9d3cf4b` to
    `5750911`; `cli.rs`, five tests).
  - **Fixed, the visual audit:** seven commits (`ffeabec` to `1679997`) and the delete
    confirmation's edge (`95af9cf`); `theme.css.test.ts`. Its part 2 says what each
    fixed and what was left; of its ten proposals the owner took the third only.
  - **Fixed in code, the architecture review's changes 1 and 2** (they landed on `dev`
    while this part was written; each batch ran its own tests only):
    - *1, every boundary checks its version*: "a data folder written by a newer CCVista
      is refused by every opener" (`b1ad628`), "a session's index rows say which
      indexer wrote them" (`23005de`), "the protocol version in hello and welcome is
      read on both sides" (`9b39dff`), "a delta op, a slice or a frame type the board
      does not know is ignored with one warning" (`636a78a`), "the strip says why the
      server has no database" (`f644133`); `crates/core/tests/versions.rs`,
      `crates/cli/tests/versions.rs`, `crates/serve/tests/versions.rs`,
      `transport/versions.test.ts`, `shell/versions.test.tsx`, `store/unknown.test.ts`.
      Open, the owner's: a user of the app alone never re-indexes; the released 0.2.0
      has no check, and its board retries for ever on the close code 4426.
    - *2, ids for layout leaves* (the board review's 4: a pane added, closed or moved
      remounted the others): five "Layout:" commits (`3c63ba6` to `5dddbb3`);
      `layout/tree.test.ts`, `layout/keep.test.tsx`, `layout/follows.test.tsx`,
      `store/ui.test.ts`, `userPanes/keep.test.tsx`, `panes/page/move.test.tsx`. Left:
      an id can be used again after its leaf is gone; nothing was seen in a window.
  - **Fixed in code, the last leftovers** (landed on `dev` the same night; its own
    tests only): *a line with a lone surrogate dropped* (the core's 9): `fd66de5`; five
    tests of `tests/adapter.rs`. *Lint, build and type-check claims backed by a command
    that only names the tool*: `6a7ab50`; `watchers.rs`, two `claims_…` tests. *The
    summary and the tests pane's head saying only runs with counts*: `e9689c7`;
    `tests.test.tsx`, `summary.test.ts`. *The recorder making the data folder open to
    others when it is first*: `5f72084`; a test in `store/archive.rs`. Three comments
    (`ce7e420`).
  - **Landed since** (it was in flight when this list was written): one owner per data
    folder (the architecture review's change 4): see "The second reviews of 2026-12-23
    and what was fixed from them" below.
  - **Open: findings not fixed, by review:**
    - *The archive:* `archive_bytes` and `index::ensure` still take `..jsonl` for a
      session (in no batch of the night); `todo.rs` and `locator.rs` still drop a line
      with a lone surrogate.
    - *The breaker, by reading:* an approval notice dropped because a board window is
      in front is never repeated; `index_file` does not hold the lock while it indexes;
      the retention's "in use" is this process's only; `held()` takes a free lock for
      an instant; the build worker holds a lock while no recorder is in the entry, and
      the instant between its lock and its flag.
    - *The core:* a task notification long after the answer makes the turn that long
      (3; the kept patch, dropped until it has a design); output tokens perhaps
      undercounted on a message of several lines (5, by reading: to settle with a
      counts-only test on real logs); search does not cover command output or file
      contents (8; the help says so now); "your turn" for ever with no live file and no
      hook (10, a gap in SPEC 7.2, undecided); indexed findings differ from live ones
      (12, by reading); a log rewritten in place at the same length is not noticed
      until it grows (13).
    - *The tests pane and claims, after their fixes:* `store/search.rs` reads a NULL
      `tests_ok` as "no test ran" (closed since: `store/db.rs`'s notes on `tests.ok` and
      `turns.tests_ok`, by the second documents pass; `cargo test && true`, `; echo` and
      `$( )`, by "a test run is passed only when its summary or the runner's own exit
      status says so" and "a test run that is captured or started through a wrapper is a
      test run again": the part on the second reviews below); a background run's end gives the turn no tests label;
      five claim phrases still missed (FEATURES F-11).
    - *Redaction, still kept by an export:* a flag's bare value with no digit
      (`--token abcdefgh`), the first field of `-d "password=VALUE"`,
      `API_TOKEN=12345678`, a numeric value in JSON text, keys named `tokens`, a short
      URL parameter, a password in a sentence, an unlabelled secret. False alarms kept:
      `page_token` parameters, code that builds JSON, `password = password12` in code.
    - *The board:* 6 (elapsed time only while working), 14 (search's `y` needs a
      focused row), 15 (a click on an ended Home card), 16 (arrows in panes without a
      list), 17 (`[`, `]`, `b` act on the strip's session), 18's second half (keys die
      after a click in an iframe), 19 (an opened diff draws every line; Markdown per
      frame), 20 (a dead server thread shows only "disconnected"); Cmd+c, v, a can be
      given to a board action; a failed notes write leaves "saving…" for good (it needs
      a request id: the architecture review's change 5).
    - *The senior engineer, by reading:* no test runs the real webview; a hidden
      window's 20 s ping against the 60 s silence limit; file and database work under
      the hub's one lock; a hung tick thread is not detected (only a panic);
      recording stops for good when a log shrinks; the sessions folder scanned every
      second per follower; slow requests on the socket's reader; one thread per query;
      hub tests on two clocks; one Mac architecture; constants defined in Rust and
      TypeScript with no test tying them; dead code (`parse_with_watchers`,
      `COMMAND_LINES`, `Options.tail`, `tailSeq`, `turns.tests_failed` with no reader).
    - *The attacker:* a pane with "network: none" navigating its own frame in a browser
      tab (2); the token as a program argument (3); what a token holder can do, a POST
      to a private address through the webhook test included (5); forwarded headers
      trusted from loopback and `/panes/<id>/` without a token (7); no git version
      check; the SDK does not retry on "busy"; the `Host` check behind a real
      `tailscale serve` unverified.
    - *The stranger:* the unsigned build and no provenance (checksums only); the
      `.dmg` is Apple silicon only; the help reads as a specification; first run says
      the same whether Claude Code is missing or idle; what it would cut or hide before
      v1 (the owner's).
    - *The architecture review:* changes 3 (pane permissions for data), 5 (a request
      id on every request), 6 (a contract file, one clock, one browser test), 7's
      second half (the store off the hub's lock), 8 (a bounded pool, after v1).
    - *The command line:* exit codes and flags that differ between commands (the
      follow-ups' section 2; left by the owner's word until a version boundary).
    - *The visual audit:* its part 2's "left as they are" and nine proposals.

  **The second reviews of 2026-12-23 and what was fixed from them.** After the batches
  above were merged, five more reads of `dev` were made, each kept whole:
  the Rust side ([handover-review2-core.md](handover-review2-core.md)), the defences
  ([handover-review2-security.md](handover-review2-security.md)), the board and the SDK
  ([handover-review2-board.md](handover-review2-board.md)), accessibility
  ([handover-a11y-review.md](handover-a11y-review.md)) and a read-through for Windows
  and Linux ([handover-platform-readthrough.md](handover-platform-readthrough.md)).
  Each fix below ran its own tests in its own worktree; the full `make lint && make
  test` on the merged branch is the hand-over's first step. Nothing was seen in a
  window, heard in a screen reader, or run on Windows or Linux. The rules are in
  DECISIONS (2026-12-23), the code and tests per feature in FEATURES. This part also
  closes items the list above still calls open: one owner per data folder (landed), a
  request id for a failed notes write (landed for the requests that save), the opened
  diff that drew every line and Markdown per frame (board 19), a contract between Rust
  and TypeScript, the dead code but `Options.tail` and `turns.tests_failed`, `cargo
  test && true` read as masked.
  - **Landed before the second reviews, from the architecture review and the owner's
    yes:**
    - *Dead code and SDK 0.4.0:* "the board's tailSeq is gone", "index::parse_with_watchers
      is gone", "state::calls::COMMAND_LINES is gone", "SDK: 0.4.0: copy() returns a
      promise that can reject". Kept, the owner's call: `follow::Options.tail`,
      `turns.tests_failed`.
    - *Change 6, the contract:* "Contract: the wire names, settings, limits and pane
      messages of both sides are pinned to each other" and three after it;
      `app/src/contract.test.ts`, `crates/core/tests/contract.rs`,
      `tests/fixtures/contract.json`. Left: the fields of each frame and of slice
      entries other than a test run; settings bounds; CI's path filter skips a change
      to `docs/USER_PANES.md` alone; one generated source for both sides.
    - *Rendering at scale* (the board review's 19): "a message's Markdown runs once per
      text", "an opened diff draws at most 1,000 lines of each file", "an opened command
      draws the last 1,000 lines of its output", "an open diff that leaves lines out
      says how many matches the filter has"; `app/src/panes/scale.test.tsx`; numbers in
      [handover-render-measure.md](handover-render-measure.md). The on-screen change is
      the owner's to confirm. Left: every list row redraws on any pane render; the
      history pane, slash-command output, long prompts and other panes' opened outputs
      are not capped.
    - *Change 4, one owner per data folder:* six "Owner:" commits ("the first
      long-running CCVista on a data folder holds owner.lock and says so" to "a session
      found while a guest is recorded once the hub owns the folder");
      `crates/core/tests/owner.rs` (thirteen tests), `cli.rs::
      clean_by_hand_leaves_a_running_session_and_says_when_a_ccvista_owns_the_folder`,
      `::serve_says_when_another_ccvista_owns_the_data_folder`. The trade-off, for the
      owner to confirm: a session only a guest's board follows is not recorded while an
      owner runs. Left: the owner's sweep or delete can remove a session a guest is
      replaying; a guest overwrites `server.json`; the owner's re-index at start is not
      built (`index_file` holds no lock), so a user of the app alone still never
      re-indexes; an older CCVista does not know `owner.lock`;
      `hub.rs::a_process_trying_for_a_lock_another_holds_posts_nothing` no longer
      exercises what its name says.
    - *Change 5, request ids, for the requests that save:* three "Protocol:" commits ("a
      request that saves and carries a req is answered once, with its answer or an error
      carrying that req"; "the board's notes and bookmarks carry a req");
      `crates/core/tests/requests_ack.rs` (seven tests), `notes.test.tsx`,
      `App.test.tsx`, `ws.test.ts`. Left: after a failed bookmark the star stays drawn;
      the `read_failed` paths have no test; read requests carry no `req`.
  - **Fixed from the second board review** (its numbers):
    - *1, chords from a one-line field act on the board:* not changed: it is the owner's
      decision of 2026-12-23; "a test holds the web page pane's address bar to the
      one-line field rule". Open with it: after Option+arrow from the filter box the box
      stays open on the pane that was left (R1b).
    - *2, notes left unanswered pin the editor to stale text, "saving…" for ever:* "the
      answer to the notes sent ends their wait whether the editor is shown or not",
      "notes sent and not answered within 5 s on an open connection say not saved: no
      answer"; three tests of `notes.test.tsx`; then the request ids above.
    - *3, Escape that cancels an input-method composition leaves the editor and the
      zoom:* "a key pressed while an input method composes is the input method's, Escape
      and Enter included"; three tests of `keys-fields.test.tsx`. No real input method
      was tried.
    - *4, the head still says "8 passed" in green after a failed run with no counts:*
      fixed by the last leftovers (`e9689c7`); then "a test run whose summary counts no
      test reads 'ran no test; result not known'"; `panes/tests/data.test.ts`.
    - *5, CapsLock with Shift on Windows and Linux:* "a letter with Shift is its capital
      whichever case the platform sends with CapsLock on"; `keys.test.ts` › "Shift held
      makes a letter its capital…". Stated from how those platforms type, not checked on
      one.
    - *6, the strip's "doing" text cut with no title:* "what Claude is doing in the
      strip, cut with an ellipsis, has its whole text as the title"; `Strip.test.tsx`.
    - *7, `b` says nothing when the hub does not answer:* "b with no answer from the
      server within 5 s says not saved: no answer, and each of two quick b presses gets
      its own notice"; `App.test.tsx`.
    - *8, smaller:* "a game's focus ring is 2 px as every other; the click area of a
      button above a list stops at the row's margin; the comment on the dim text says
      where it reaches 4.5:1" (`theme.css.test.ts`, two tests); "saved or imported keys
      that clash are not used and Settings says which action lost its key; a key's
      default button takes the action on that key back to its default too" and "a key
      changed in Settings replaces saved keys that clashed" (`keys.test.ts`,
      `Screens.test.tsx`); the SDK's version is 0.4.0. Not changed: a cost upsert on a
      slice with no snapshot (no user path found).
  - **Fixed from the second core review** (its numbers):
    - *1, a run that did not pass still shown as passed (`cargo test; echo done`):* "a
      test run is passed only when its summary or the runner's own exit status says so";
      `watchers.rs::tests_a_run_that_did_not_compile_or_ran_no_test_is_not_passed`, the
      table of `testruns.rs::tests::the_exit_status_speaks_for_a_runner_that_ends_its_pipeline`.
    - *2, 3, 10 (redaction) and the security review's 8:* "a curl or mysql password
      after an argument with \" in it is redacted", "a secret under a name in the plural
      or about a secret is redacted; a count, a path, a version are not", "the nearest
      way of writing a secret a rule already knew is redacted too", "GitLab, Slack app
      and DigitalOcean tokens, cookies, .netrc, .npmrc, name=value inside a line and
      YAML name/value pairs are redacted", "the .netrc and .npmrc rules leave sentences
      and code alone"; four tests of `crates/core/tests/redact.rs` (FEATURES F-25 names them).
      Kept on purpose: a `Cookie:` header replaced whole, `LINT_PASS=skipped`-style
      names replaced, `;token=…` in an address taken. Still in an export: a password in
      a sentence, a flag's bare value with no digit, an unlabelled secret; a JSON value
      with an escaped quote inside it and one cut short were not re-checked here.
    - *4, a run captured or behind a wrapper is no test run:* "a test run that is
      captured or started through a wrapper is a test run again";
      `watchers.rs::claims_a_passing_run_in_a_container_or_captured_backs_the_claim`.
    - *5 and 11, one long pipeline ends the process; two watchers slower by orders of
      magnitude:* "a Bash command that is one pipeline of thousands of commands no
      longer ends the process", "a command of many heredocs is read in time that grows
      with its length, not its square", "a line that sets thousands of mktemp folders is
      read in linear time", "finding and redacting secrets takes time in proportion to
      the text"; `risk.rs::a_pipeline_of_any_length_is_read_on_a_small_stack`,
      `::what_a_long_command_costs_is_bounded`,
      `redact.rs::many_hits_are_found_once_each_in_order_and_reported_on_their_lines`,
      `::a_private_key_is_found_between_its_nearest_markers`; two measurements kept as
      ignored tests. Left: past 10,000 simple commands nothing is judged and no finding
      says so.
    - *6, a project inside a hidden folder of home is never previewed:* not changed: it
      is the rule of the preview batch; an open decision for the owner (keep,
      allow-list, or deny-list only).
    - *7 and the security review's 7, "never previewed" by the path's spelling:* "on
      macOS a file never previewed is not read by /System/Volumes/Data either", "the
      preview's refusals go by what a folder is (device and inode), not only by its
      path"; three tests in `project.rs`. Unix only.
    - *8 and the security review's 2, the `Host` check cuts off a forwarded port:* "this
      machine's own names are the server at any port, and ccvista serve --allow-host
      adds a name", "X-Forwarded-Host makes an Origin the board's only when it is a name
      the server was started under"; `server.rs::a_local_name_is_this_server_at_any_port`,
      `::a_name_given_with_allow_host_is_this_server_too`,
      `::a_forwarded_host_makes_no_foreign_origin_the_boards`. Not run behind a real
      proxy, tunnel or `tailscale serve`.
    - *9 and 10 (risk):* "a word after -- or between single quotes clears no command and
      runs none", "the risk rules cover the variants the second review found, and four
      of its false alarms end"; `risk.rs::the_variants_the_second_review_found`, cases
      in `::text_a_command_carries_and_dry_runs_are_not_flagged`,
      `watch/shell.rs::tests::a_word_says_what_it_substitutes`. Each of the review's
      rows was not re-run one by one for this record: its probe files are the list.
    - *12, a tick that panics skips the followers after it:* "a panic in one follower's
      turn of a tick leaves the other followers their tick";
      `hub_tick_panic.rs::a_panic_in_one_followers_turn_leaves_the_others_their_tick`.
      Left: a panic inside `Follower::poll` loses the rest of that chunk; five failed
      ticks in a row still drop every client of every session.
    - *13, fixes no test notices:* "each of git's overrides is written out in the test
      that holds it" (`git.rs::tests::every_command_is_built_with_the_overrides_and_its_own_flags`),
      "a hard link to a pane's install record is not served"
      (`panes.rs::a_second_name_of_the_install_record_is_not_served`). Left: the six
      lines a second guard stands in for.
    - *14, smaller:* old git: "the git pane says when git is too old for it"
      (`git.rs::tests::a_git_too_old_to_read_the_config_is_named_in_the_pane`);
      `safe_id`: "a session id that ends in a blank or a dot is refused"; a `.md` edit
      after the run: "a Markdown file changed after a passing run leaves the claim
      backed" (`watchers.rs::a_markdown_file_changed_after_the_pass_leaves_the_claim_backed`;
      the agent's choice, the owner may drop it). Left: local LFS filters are overridden
      (a changed LFS file may show as modified); a stored value over 16 MiB fails a
      pane's query (over 1 MiB since `4b59e04`: finding 5 of the second security
      review, below).
  - **From the second security review:** git (1) holds, with the gap that git 2.26 to
    2.30 ignore the config override, so a repository's filters would run there (open:
    the owner decides on a minimum of 2.31, which loses Debian 11's git pane); the nine
    marker scenarios (12 s) are not in the suite. The webhook (3), the install record
    (4) and archive ids (9) hold. The data folder (6): "a data folder in the temp folder
    that is a link or another user's is not used"
    (`paths.rs::tests::a_fallback_folder_that_is_a_link_or_another_users_is_not_used`);
    left: files written into an old 0755 folder keep their own modes. Pane queries (5,
    "does not hold": time, starvation, memory): **fixed in code**, seven commits on
    `dev` (`39a7829` to `58cdb56`; the sixth, `c5409e7`, is their documents); the
    test names below were read in each commit's diff, the tests were not run again and
    no measured time was taken again:
    - *5a, time:* "a query's time limit is asked at every loop of SQLite's program, not
      every 10,000 steps" (`39a7829`;
      `tests/query.rs::a_query_of_few_long_steps_is_stopped_at_the_time_limit`), for
      `ccvista query` and a pane alike. "a user pane's statement has limits of its own:
      1 MiB a value, 64 columns, 16 KiB, ten short LIKE or GLOB, nothing attached"
      (`4b59e04`;
      `a_panes_statement_builds_no_value_over_one_mebibyte_and_ccvista_query_keeps_its_own`,
      `a_panes_row_has_64_columns_at_most_so_64_mib_before_it_is_read`,
      `a_panes_like_and_glob_are_short_and_few`,
      `a_panes_statement_is_8_kib_at_most_and_attaches_nothing` (named `…16_kib…` until
      `b0ec58d`),
      `a_pane_reads_every_table_and_a_stored_text_up_to_one_mebibyte`). "a pane's
      statement is 8 KiB and a program of 680 steps at most, so one row holds few calls"
      (`b0ec58d`; `a_panes_statement_is_a_program_of_680_steps_at_most`). "a pane's
      instr, replace and trim take time in proportion to their arguments, not to their
      product" (`58cdb56`, which turns on rusqlite's `functions` feature and can be
      dropped alone; `a_panes_instr_replace_and_trim_answer_as_sqlites_own`,
      `a_panes_instr_replace_and_trim_say_what_they_do_not_take`,
      `a_panes_long_instr_replace_and_trim_end_inside_the_time_limit`).
    - *5b, starvation:* "one pane runs four of the eight pane queries at most, so a pane
      that fills its places leaves four to the others" (`3b8dca6`;
      `tests/hub_query_cap.rs::a_panes_queries_past_its_four_are_answered_busy_and_a_slot_comes_free`,
      `one_pane_that_fills_its_places_does_not_refuse_another_pane`; the contract pins
      `max_queries_per_pane`, 4).
    - *5c, memory:* "a query's answer is counted while each row is read, and nothing
      past the 8 MiB is copied" (`ebede31`; the unit test
      `store/query.rs::tests::a_row_past_the_size_limit_is_not_copied_to_its_end`), with
      the 1 MiB, 64 columns and 680 steps above.
    - **Open:** the time limit is 5 s plus one row that nothing interrupts (neither the
      time check nor `sqlite3_interrupt` is asked inside the calls of one row; the
      longest row the batch's agent measured, ten `LIKE` in a release build, took about
      1.3 s); one row can still hold about 130 MiB inside SQLite (131 MiB measured by
      the agent) before it is counted; two bad panes can still fill all eight places
      (four each), and the others are answered "busy" until one ends. The owner's
      (hand-over, section 7): a stored text over 1 MiB cannot be read by a pane at all,
      where it was cut at 1 MiB; whether to keep `58cdb56`, without which `instr`,
      `replace` and `trim` on long texts are not bounded; four of eight for one pane.
      The rule and the numbers: [DECISIONS.md](../DECISIONS.md), the two lines of
      2026-12-23 that begin "A user pane's SQL has limits of its own" and "rusqlite's
      `functions` feature is on".
  - **Fixed from the accessibility review:** five commits of attributes ("a notice in
    the strip is a status region" to "the focused pane and the tab on the board say so,
    and a divider says which way it lies") and eleven for the blockers B2 and B3 and
    part of B1 ("a screen and the pane menu take the focus as they open, keep Tab
    inside, and give the focus back as they close"; "the delete question takes the focus
    on Cancel, Escape closes it alone"; "the pane the keys go to and the entry selected
    are said in one live region"; "a lost connection is said once"; "a webhook address
    that is not saved says so"; Settings controls, key buttons, the tests trend and the
    plot named); `app/src/a11y.test.tsx` (19 tests), `plot.test.tsx` (FEATURES F-82).
    Open: B4 (whether the keyboard comes back from a framed page) is to verify by hand;
    a pane's entries are still not a list a screen reader can walk (B1's rest); whether
    `aria-modal` hides the live region while a screen is open; the review's report-only
    options (Tab order by id, the day view as a grid, Enter in history, menus,
    forced-colors, contrast pairs, the strip at 200 %, key relay out of frames). The
    keyboard-only and the VoiceOver walk-throughs in the review are the owner's.
  - **Fixed from the platform read-through** (its ids; all from macOS, none run on
    Windows or Linux):
    - *W4, AltGr:* "a character typed with AltGr is that character, also where AltGr is
      reported as Ctrl+Alt"; `keys.test.ts`.
    - *W2, a console window at each git command:* "the core starts every program through
      one helper, which opens no console window on Windows"; no test (compiled for macOS
      only: CI is the first Windows compile).
    - *W31, a delete that reports success with files left:* "deleting a session whose
      files cannot be removed says so, and its index rows stay", "a refused delete stops
      at the first file that stays"; two tests of `crates/core/tests/store.rs`.
    - *L1, the hook from an AppImage:* "Install hook… from an AppImage is refused, as
      from a translocated app, and says to use the .deb";
      `hook_menu.rs::install_is_refused_from_an_appimage_whose_folder_goes_when_it_quits`.
      The owner may prefer `$APPIMAGE`.
    - *W5 and W6 in part, drive-letter paths:* "the risk rules read C:/…, C:\… and Git
      Bash's /c/… as one folder when comparing with the project";
      `risk.rs::a_folder_is_the_same_folder_spelled_with_a_drive_letter_or_as_git_bash_spells_it`.
      A Windows temp folder is not "temporary" for the rules.
    - *W7, the user's name in an anonymized export:* "an anonymized export takes a
      Windows home and user out however the path is spelled";
      `redact.rs::a_windows_home_is_taken_out_however_its_path_is_spelled`.
    - *Skipped:* W3, the hook command's quoting on Windows (no form is certain in bash,
      PowerShell and cmd: which shell Claude Code runs hooks through is a question for
      the owner); L3, a guard for a desktop with no tray (a missing library panics
      inside `libappindicator-sys`; a tray with no host cannot be detected).
    - *Open, every other row of the read-through* (W1, W8 to W20, L2, L4 to L10, L21,
      L22, B13, B17, B23, the installers' rows W24 to B30), and its section C, the
      guarantees whose only tests are Unix-only. Its two walk-throughs (Windows about 50
      minutes, Linux about 45) are the first run on either system; the steps with
      something new to confirm are Windows 3, 4, 6, 8, 10 and the W31 delete check, and
      Linux 2 and 6.

## 3. "Context nearly full" at 88 % on a 1M session at 20 % (2026-12-15)

- **The window part fixed in code 2026-12-22** (the owner's go-ahead the same day): the cost
  slice reads the window from the `model` attachment (`known_window`; the tests listed under
  "Tests" below, and one more: a context larger than the id's window is read as the larger
  one, DECISIONS). Left: the owner's check (a `[1m]` session at about 180k: no notification,
  the cost pane says "/ 1.0M … · 1M window"); the threshold part ("Verify first" (a) and
  (b)); the `PreCompact` / `PostCompact` hook.

- **The threshold part, 2026-12-22 (the owner: "investigate with fixtures"):** nothing a
  made-up log can show. When Claude Code compacts is a fact about Claude Code, and the
  fixtures' `compact_boundary` lines carry whatever numbers they were written with.
  `AUTOCOMPACT_SHARE` is unchanged; "Verify first" (a) and (b) are still the owner's,
  from `/context` on a 200k session.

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
    exact moment of a compaction (hooks.md); CCVista already has the hook, so it means
    registering two more events in what Install hook… writes (the owner's yes, a
    DECISIONS line). (2) The status line command receives `context_window.context_window_size`
    and `used_percentage` (statusline.md), the only documented source of the window's
    size; it would make CCVista the user's status line command (another write to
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

