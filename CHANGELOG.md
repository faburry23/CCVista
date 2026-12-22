# Changelog

## Unreleased

### Core and command line
- A redacted export and the secrets watcher now find a password given on a command line
  (`--password=…`, `--password …`), `curl -u user:password`, an `Authorization: Basic …`
  or `X-Api-Key: …` header, and `aws_secret_access_key = …`. A flag's help text, a
  placeholder and a `$VARIABLE` are left alone.
- A redacted export keeps an SSH remote readable (`git@github.com:org/repo` came out as
  `[email]:org/repo`), and a tool call's line no longer repeats a value given under a
  secret's name (`api_key`) that was already replaced in its input.
- Security, macOS and Linux: a new archive log, its `meta.json`, the copies of tool
  results and task outputs and a new database are created for your user only (0600; they
  were 0644). Files already there keep the mode they have.
- `bash <(curl …)` is flagged as `curl … | bash` is (a download run by a shell unread).
- `ccboard init` and the app's Install hook… refuse a `settings.json` in which one of the
  hook's events holds something that is not a list, instead of replacing it.
- `ccboard config import` and Settings → Import… refuse a file that sets a risk rule
  that does not exist, and import nothing of it.
- A paced replay no longer stalls after a line whose tool input holds a `"timestamp"`
  far in the future.
- Search no longer loses a line after a write to the archive was cut short (a full
  disk). The rows a failed write to the search index kept are written at the next poll,
  also when the session has ended and its log no longer grows.
- The context gauge and its forecast keep their value after an answer with no usage
  numbers (one Claude Code makes up itself); it emptied the gauge. Token counts near the
  largest number stop there. A `local_command` line with no known tag no longer starts a
  turn. The "log format" count keeps at most 64 kinds by name, the rest as "other".
- A session whose reading could not be started is tried again (it was never followed).
- A session whose command was cut off (Claude Code killed, then resumed) no longer reads
  "working" for ever once Claude answers. A session open in two Claude Code processes
  shows the state of the one that changed last, and one process ending no longer hides
  the other. A session's row on Home agrees with its tab when Claude Code writes a
  status word this version does not know.
- A redacted JSON export always parses (a replacement could cut an escaped character
  in half). A secret set as `NAME="two words"` or holding a `#` is replaced whole.
- A heredoc written with `cat` or `tee` is flagged again when its body holds `$(…)` or
  backticks under an unquoted end word (the shell runs those while writing the file).
- "While you were away" also comes for a session the tab left during quiet hours (it was
  lost when a newer session took the tab).
- A dangerous command on a `~/…` path is flagged also when the home folder is under a
  temporary folder.
- Search and `ccboard query` see every tool call of a long session (the `calls` table
  kept only the newest 5,000 of each pass).
- A background task whose output file is in a folder with a space in its name has its
  output again. A named pipe in the project folder no longer hangs the files pane.
- Security: a delete request naming the session `.` emptied the whole archive; such a
  name is refused everywhere. The files pane never previews a file under Claude Code's
  folder or ccboard's data folder (a session started in the home folder could).
- `ccboard serve` and `ccboard panes dev` stopped right after starting (Ctrl+C, `ccboard ps
  --kill`) no longer leave `server.json` behind.
- Windows: `ccboard ps` lists `ccboard.exe` and `ccboard-app.exe`; a session id with a
  colon is refused where an archived session is named.
- While the app is busy with a long catch-up, a board that connects or a user pane that loads no longer stops the rest of the board from answering.
- A redacted export no longer loses everything between a quoted "BEGIN … PRIVATE KEY"
  line and an "END" line far after it (whole turns went, and a JSON export could stop
  parsing); a real key is still replaced whole. Markers less than 8,000 characters
  apart are still read as one key.
- A redacted export and the secrets watcher now find a secret set inside a command line
  (`cd app && DB_PASSWORD=… npm run x`, `docker run -e POSTGRES_PASSWORD=…`), not only
  at the start of a line.
- The risk rules no longer flag a script that is only written with a heredoc
  (`cat > x.sh <<EOF … rm -rf … EOF`); one a shell may run still is, and your own rules
  still read the whole command. `rm -rf ../..` and
  `rm -rf ./*` are danger, as `..` and `*` are.
- Coming back to a session whose permission prompt or question is still open no longer
  notifies (and calls the webhook) a second time.
- A write to the search index that fails (the database busy during a delete's cleanup or
  a `reindex`) no longer drops those prompts, commands and findings from search: they
  are written at the next one.
- A status word in Claude Code's live file that ccboard does not know no longer reads as
  "your turn" (and "finished" was sent while Claude worked): the log decides.
- `ccboard init` reads Claude Code's `settings.json` again after you answer `y`, so what
  was saved while its question was open is kept; and it refuses a settings file that is
  not an object, or whose `hooks` is not one, instead of replacing it.
- The desktop app, when stopped from outside (`kill`, a tool that closes the port's
  owner), says so in the debug log ("stopped from outside", with the signal) and quits as
  Quit does, the windows saved. The next start's "an earlier run ended without quitting"
  now gives `last_seen`, the time of that run's last log line.
- The debug log names the command run (`grep`, `query`) and no longer its first argument,
  so what you searched for is not in `debug-logs/` nor in the zip of `debug send`.
- A background task's output is read only from a `.output` file, and the board can ask
  the app to open only `rules.toml`: a crafted log line or frame can no longer name
  another file.
- The dangerous-command rules see more: a command followed by `2>&1` or `2>/dev/null`
  (`git checkout -- . 2>&1` was missed), commands inside `for … do`, `if … then`, `( … )`,
  `$( … )` and backticks, `bash -c "$(curl …)"`, `git clean --force`, `git branch --delete
  --force`, `git -C dir checkout .`. Two false alarms are gone: `kill -1 <pid>` and `git
  restore --staged .`.
- A session on a 1M-context model no longer gets "Context nearly full" at 170k tokens: the
  context window is read from the model the log names (`[1m]`), and the cost pane's gauge
  and forecast use it.
- The hook writes a session pointer only for a `SessionStart`; a history row's change is
  read without holding up the other boards.
- A risk rule turned off in Settings → Advanced (or a watcher switched off) stays off after
  Claude Code truncates or replaces the session's log.
- An HTML export shows an image's address as text instead of loading the image when opened.
- `ccboard clean --archive-days 0` (or `--archive-max-mb 0`) means no limit, as the settings
  do; it removed every session older than a day.
- Reads Claude Code's session logs as they grow: prompts, answers, tool calls and their
  results, to-dos, background tasks, context, usage and cost; counts what it does not
  understand instead of failing.
- Finds the live session for a folder (hook pointer files, Claude Code's live status, the
  newest log) and Claude's state: working, your turn, needs approval, needs input.
- Watchers for dangerous commands, secrets in output and unverified claims; your own
  risk rules in `rules.toml`.
- An archive of every session and a SQLite index: search, statistics, file history,
  approvals, notes, bookmarks, layouts, settings; retention by age and size, applied once an
  hour; `reindex` rebuilds the index from the archive.
- Exports as Markdown, HTML, JSON and a review, with secrets redacted by default from the board and the HTTP API (`ccboard export --redact` on the command line).
- `ccboard`: `status`, `sessions`, `grep`, `stats`, `history`, `approvals`, `export`,
  `clean`, `reindex`, `query` (read-only SQL), `ps`, `hook`, `init`, `audit`,
  `import-ccview`, `panes`, `measure`, `serve`, `config` (settings and layouts to a
  file and back).
- `CCBOARD_DEBUG=1` writes a debug log in the data folder.

### Server and board
- While Home is open the panes behind it take no key (`z`, the arrows, Enter, `/` and
  Ctrl+w acted on panes nobody saw); `h` leaves Home also when a files pane has the
  focus. `End` no longer makes a pane behind Home or a screen catch up.
- Home's "Ended today" lists the sessions that ended today. It listed those that
  started today, so one begun before midnight was missing.
- Search: Enter on "more" loads the next fifty (it opened the marked hit).
- The files pane: Enter no longer opens a marked file that `t` or the filter took out of
  the list. Two files panes on one session each show their own file (one stayed on
  "reading…").
- A background task whose id holds a quote no longer replaces the tasks pane with an
  error.
- Settings → Import… lists what the file would change and asks before applying it (it
  applied at once, a webhook address and the archive's limits included).
- With a session started in your home folder, the files pane never previews a file in
  one of its hidden folders (`~/.ssh`, `~/.aws`, `~/.config`).
- Documents corrected: the hook registers four events (SessionEnd too); the webhook gets
  the budget and context notifications as well; SECURITY lists git on the project folder
  and every program ccboard runs; the schema's finding kinds include `loop`.
- Security: Export never saves the answer to an earlier click (an unredacted file could
  be saved by a click that asked for a redacted one). The page pane checks an address
  from a saved or imported layout as it checks a typed one.
- A notes pane on a leaf showing another session reads that session's notes first; it
  no longer replaces them with what was typed into an empty box.
- A layout or a setting saved while the board was disconnected is sent when the
  connection is back, not lost.
- A pane added or moved after a click on a turn no longer pauses the board. Escape
  closes a filter box that lost the keyboard's focus. A game no longer keeps the keys
  after Alt+arrow moved to another pane. The tests pane goes back to a turn's run when
  the turn is selected again.
- The timeline counts a command that was still running when a queued prompt started the
  next turn as the command's time, not the model's. ⏮ on a replay sends the session once.
- An old turn's events that arrive after the tab moved to another session are no longer
  shown as that session's turn.
- To-dos sorted "by number" are in number order (they were in the order received).
- Settings → "Copy the board's address with its token": the address a browser on this
  Mac opens the board with. Anyone with it can read your sessions.
- The files pane opens on the list of files with none open: click one, or move with ↓ and
  ↑ and press Enter. It used to open the last file Claude touched.
- The files pane draws its list of files (in the app the list stayed empty and only the
  opened file showed).
- Two copies of one user pane on the board each get the answers to their own `query`
  requests (both got the first answer, one of them for the wrong question).
- Enter and Space on a button reached with Tab (a Home card, a tab, "Esc · close") press
  it; and while a screen is open (Settings, Sessions, Help…) keys no longer act on the
  panes behind it (Ctrl+w closed one, `z` zoomed). A button left focused behind an open
  screen is not pressed by Enter or Space.
- An installed pane whose frame goes to another page is cut off from the board (nothing
  sent, nothing taken, "failed · reload"): a pane without network permission could
  leave its sandbox that way and keep receiving the session.
- A pane's own replay of the session the strip is replaying no longer starts the strip's
  replay over, and pausing or stepping one no longer moves the other.
- Notes: what you typed in the last second is saved when the editor goes away (leaving
  its zoom, swapping the pane); before, it was lost.
- Ctrl+O's "diff of this turn" and "diff of the session" no longer refuse a file changed
  through shell commands ("the file could not be rebuilt from the log"): the diff then
  shows each change as the log has it, and says so on its first line. A file changed
  outside Claude between two edits is rebuilt again from the next edit on.
- Copy resume command for an archived session: in its row's menu on the Sessions screen
  and on the replay bar ("⧉ resume").
- A session that ends keeps a card on Home under "Ended today" (ENDED, Open, Copy resume
  command), also when its tab had been closed with ×; before, its card just went.
- ⌘N after closing the last window brings that window back with its layout, instead of
  opening a new one beside the hidden one (which showed the default layout, and left one
  more hidden window connected each time).
- Home's card of a session whose cost Claude Code has not saved yet shows no cost instead
  of "$0.00".
- A background agent in the agents pane says "running in the background" while it runs,
  not Claude Code's launch notice ("Async agent launched successfully…").
- `Escape` on a pane's filter keeps the pane on the entry of the match you were on instead
  of jumping to an early turn, and the same word typed again starts at its first match
  instead of after the old place. Catching up (`f`) no longer leaves the turns pane
  highlighting the turn a scroll had reached.
- A layout whose pane is named `constructor` or `toString` (an imported settings file)
  shows "unknown pane" instead of a blank board.
- The messages pane shows an image in a prompt or an answer as its address instead of
  loading it: showing a message no longer contacts the site an image names.
- A replay opened from Home no longer arrives finished with its buttons greyed: it waits at
  its first turn, paused, with everything read; step through it, pick a speed, or resume to
  see the rest at once. A replay's tab comes back at the speed it was opened with, and ⏮ at
  full speed starts paused too.
- The help names what it left out: Keys… in the pane menu, Save layout as… in the File
  menu, a click (board) and a right-click (menu) on the menu bar icon, a double-click to
  open an entry, costly turns marked only once five turns have a cost, and the one-turn
  export's file name (`<id8>-turn-<N>`).
- A new layout preset, `ten`: three columns (to-dos, tasks, notes, errors; turns,
  messages, system; diffs, commands, context), in View → Layouts and the pane menu.
- With no session yet, the app's board says to start Claude Code and points at Help → Install
  hook…, not at the `ccboard init` command; the README starts from the app and has a section
  for testers.
- Copy resume command quotes the folder so that no folder name can run a command when the line
  is pasted into Terminal.
- Ctrl+O's turn diff and session diff are two files, so opening one no longer rewrites the
  other in your editor.
- A setting changed in one window shows in the other window's Settings screen at once.
- Your own panes follow the board's pause like the built-in ones (a manifest with
  `"timeline": false` opts out), and the SDK tells every listener when the session changes.
- Open in editor builds a Windows path the editors accept (`vscode://file/C:/…`).
- Small pane fixes: a click in agents pauses the board; Enter in tasks opens the task a
  selection landed on; `y` in turns copies the prompt; the files pane lists the project once
  per burst of new files instead of once per file; the tests pane reads its own session's
  output when shown beside another.
- A connection the server accepts and closes at once backs off like any other instead of
  retrying every second.
- × on the pinned session's tab unpins it, so the return to the pin no longer brings the
  hidden tab back.
- Following keeps the end in view when the last entry grows (a running command's output), and
  dragging a pane's scrollbar pauses the board like a wheel scroll does.
- Home, the sessions screen and the pane menu each keep their own list of archived
  sessions: a search typed in one no longer changes the others.
- A refused replay (an archived session that is gone) says so and goes back to the live
  session instead of leaving a dead ▶ tab; "Edit rules…", "Delete" in Sessions and Ctrl+O's
  diff each act only on their own answer.
- "New window" (on a new session) and Settings → Advanced → Edit rules… work in the app again:
  the server's shell wrapper did not pass the two on to the app.
- Help → Open the board in your browser: the same board as a browser tab on this Mac.
- The help screen loads when first opened, as a file of its own.
- The Web page pane is back in the pane menu.
- Costly turns: a turn that cost far more than the session's usual one is marked ⬆ in the
  turns, recap and cost panes (Settings → Mark costly turns).
- A "Context nearly full" notification when a session's context passes 85 % of the window,
  once until it falls back; the cost pane's context bar marks the point.
- Budget alerts: a daily and a weekly limit in US dollars, with one notification when
  passed; today's and this week's spend in Settings, and today's share in the cost pane.
- Sessions: keep a session (or a whole project's) from the archive's retention, delete
  sessions you no longer want (their notes too if you say so), pick several with the
  checkboxes; the archive's and the index's sizes under the table.
- Replay controls: start again, pause, the next turn (`.`), the end (`>`), the speed while
  it plays, and "turn N of M" with a field to go to a later turn.
- Ctrl+O on a change in the diffs pane offers three things: the file at the changed line,
  the diff of that turn's changes to it, or the session's whole diff of it, opened in your
  editor as a `.diff` file. In the files pane it offers the file or the session's diff.
- Settings → Advanced: turn a risk rule off or down, or stop it notifying; your own rules in
  rules.toml get a notify switch. The secrets, claims and loops watchers can each be turned
  off there too.
- Two sessions side by side: Show another session here… in a pane's menu puts a running or
  archived session in that pane; the strip and the tabs stay the main one's.
- The board has one place in time: scroll up in one pane and every reading pane goes to
  that turn and pauses with it; the turns pane's highlight follows your scroll; catching up
  brings them all back together. The strip says '⏸ paused · f to catch up' instead of
  counting panes.
- A Home tab: every session as a card (running, ended today, older by search); a click
  shows it on the board; + goes there; `h` opens it.
- × on a running session's tab hides it until Home opens it again.
- A replay is a tab in the strip (▶) instead of taking the board over; the live session is
  a click away.
- Copy resume command on an ended session: the `cd … && claude --resume <id>` line, ready to
  paste.
- A local server (token, origin check, optional Tailscale with a login gate) sends the
  session to the board over one WebSocket.
- The board: a strip with the state, a layout of panes you split, move, close and save
  (`Ctrl+p`, dividers, `Ctrl+Alt+arrows`), zoom, a selection every pane follows,
  following and pausing, filters, bookmarks, copy, history on demand, replays of archived
  sessions, settings with a keys editor, export, two themes.
- Panes: commands, messages, diffs, turns, to-dos, recap, errors, questions, files, cost,
  tests, tasks (with live output), web, git, timeline, context, system, notes, history,
  plot, agents, approvals, a web page, and two games.
- Settings, layouts, notes and bookmarks are kept with recording off too.

### Desktop app (macOS)
- Help → Turn on Claude Code's to-do tools…: shows the one line it adds to Claude Code's
  settings, asks, and adds it, so the To-dos pane has a list to show on every model; the
  same item takes it out again. A value you set yourself is left alone.
- Install hook… leaves Claude Code's settings alone, and says so, when the file or its
  `hooks` is not the shape it expects (it used to replace that part).
- A saved window that cannot be opened no longer stops the app from starting; a failed save
  after the file dialog is said; `ccboard ps --kill` waits up to 5 s for a clean exit.
- The macOS app needs macOS 10.15 or newer.
- More than one window: File → New Window (⌘N), and 'New window' when a session starts;
  each window keeps its own layout and pinned session.
- At start the app reads a session's log once, not twice for half a minute; the debug log
  no longer says another follower records it.
- The help puts the board over Tailscale before the webhook as the way to get alerts on
  another device.
- When macOS asks whether ccboard may read your Desktop, Documents or Downloads, the
  question now says why (the project's files and git); the help explains it.
- Menu bar icon in the state's colour; notifications for approval, a question, the end of
  a turn and a dangerous command or secret (state and pane name only, never the
  session's content); links and saving through the system; launch at login; a webhook.
- Help → Install hook… (Update…, Remove…) registers the `ccboard` command bundled in the
  app as Claude Code's hook, after asking; Help → Debug log turns the debug log on from
  the next start, and Help → Open debug log shows it.

### Phase 9: attention, looking back, seeing the work
- A menu bar in the app (the screens, layouts, theme, density, help) and a help screen.
- Attention: a reminder after N idle minutes with the window hidden, a notice when a
  background task ends, quiet hours with one summary after, a loop detector (a command
  that fails again and again, a file edited over and over with nothing run, tests that
  never pass), and a quick glance in the tray's menu.
- Looking back: a search screen over prompts, commands, files, answers and notes (the
  prompt library), the approvals pane with the rules to add, a day view in the sessions
  screen, and exporting one turn.
- Seeing the work: the agents pane, opening a changed file in your editor at its line,
  side-by-side diffs (`v`), and copying the whole board as text (`Ctrl+y`).
- Health: what the parser could not read, by shape (never values); `ccboard config` for
  settings and layouts.
- The hook from the app (Help → Install hook…), a lighter first page for long sessions,
  panes that show what fits their size, and find in a pane (marks, a counter, `Enter` and
  `Shift+Enter` to step).
- Several running sessions as rows in the strip, a click follows one; ↑ and ↓ select the
  next and previous entry; `c` clears what errors and tasks show, `d` shows it again.
- Following: a strip row puts its session on the board, which stays there when it ends
  and comes back after a restart while it runs; rows show whenever a running session is
  not the one on the board; `F` (View → Follow newest session) shows the newest. When
  the session on the board ends, the strip says so and offers the one running now. In
  Sessions, a running session opens live (Follow); Replay is there for every row. Two
  settings, When a new session starts and When the session on the board ends (switch, ask
  or stay; both ask), and `/clear` or `claude` again in the same folder are followed at once.
- Install hook… from a copy of the app outside Applications asks first (Install anyway or
  Cancel): the hook would point into a folder that can change.
- A line of code such as `tokens: bool,` is no longer reported (or redacted) as a secret;
  `API_TOKEN=…` and the like still are.
- Closing a resumed copy of a session no longer hides the original, still running in
  another terminal.
- The panes' "Follow all" is now **Catch up** (View → Catch up (every pane), `f`; the
  marker says "catching up in N s"), so "follow" means only which session the board
  shows. A changed key for it is kept. Your own panes: `props.following` is now
  `props.atLatest` (`@ccboard/pane-sdk` 0.2.0).
- The help says how to run `ccboard serve` (and `--tailscale`) from the command inside the
  desktop app.
- Help → Check for updates… opens the releases page in the browser (ccboard asks nothing
  itself).
- Turning on Help → Debug log offers to restart ccboard now, so the log starts at once.
- Settings → Webhook URL has a Send a test button: it posts a test message to the address
  typed and says how it went ("sent (200)", or the error); the help has the ntfy steps.
- The debug log has a heartbeat once a minute (windows, sessions followed, memory, how far
  each session's log is read).
- The debug log keeps one file per run, deleting runs older than 7 days and beyond 50 MB
  (Settings → Keep debug logs); `ccboard debug on | off | send` turns it on and gathers it
  into a zip on the Desktop when the app does not open (without macOS's `._` files).
- Help → Save debug logs… saves the same zip where you choose.
- The debug log starts with the build (version and commit) and the machine, records a
  crash's backtrace, and says when an earlier run ended without quitting.
- The debug log says why the window followed a session, asked, or let go, and lists the
  running sessions as they change (ids and yes/no only).
- The app no longer opens on an empty board at some starts.
- `claude --resume` no longer leaves empty ENDED tabs behind, and a session is asked about
  and gets its tab once it has a first prompt.
- "Stay" on an ended session is remembered: going back to its tab no longer asks again.
- A session that ends keeps its tab, marked ENDED, until you close it with ×, so its
  conversation stays a click away.
- A pinned tab (📌): look at another session, and after a minute without touching the
  board the window comes back to the pinned one; the strip counts down, and a click on the
  count opens its options (on or off, the seconds, Go back now). `F` shows the newest running session and
  unpins; back to live returns to where you were; a restart reopens on the pinned session
  (or the one shown last). The rows run oldest on the left.
- A new session in another folder now asks (or switches, as set) also right after the app
  starts or reconnects; the first list of running sessions was being lost.
- A new Claude Code session followed before its first prompt (by a strip row, Follow,
  Switch, or after `/clear`) now fills the board once it starts, instead of staying empty.
- A background agent launched without `run_in_background` (newer Claude Code) shows as
  running in the agents pane until it ends, not as done at once.
- A tool the API runs itself (the advisor) shows in messages as "used advisor", and no
  longer counts as an unknown log shape.
- The Web page pane is turned off (YouTube no longer plays embedded, and a site does not
  fit a pane); a layout that has it shows a notice there.
- A tester kit (`make tester`): the app with a guide, for someone trying it on their Mac.

### Your own panes
- Security: a pane's `select` message could carry any request to the server (change a
  setting, write notes, open an address) whatever its permissions. It now carries a
  turn, a line, a call and a file, and nothing else.
- A pane's settings limit (64 KB) is counted in bytes on the board as on the server: a
  large value in a non-Latin script was reported saved and then lost.
- Install a folder as a sandboxed pane (`ccboard panes install`), with the `@ccboard/pane-sdk`
  package, a dev loop (`ccboard pane dev`) and four examples.
