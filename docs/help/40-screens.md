# Screens

## Settings

{key:settings}: theme (system, dark, light), density, the fonts for text and for code (the
bundled ones, the system's, or any font installed on your Mac by its name), how long a
paused board waits before
catching up, what the window does when a new session starts or the one on the board
ends (switch, ask, stay: [which session](10-start.md)), which notifications you get and whether they sound ([notifications](50-notifications.md)), a
webhook, launch at login (off unless you turn it on; desktop app only; it acts at once and the tray's item follows), recording (it acts at once, the tray's Recording follows, and
`ccboard serve` starts with it), how long the archive is kept (days and MB, 0 for no
limit), a daily and a weekly budget with today's and this week's spend under them
([budget](50-notifications.md#budget)), and the keys. A webhook address that does not
start with `http://` or `https://` is not saved, and the line under the field says so.

**Two ccboards at once** (the app and `ccboard serve` on one data folder): the one you
started first records and cleans up. The other shows your sessions, says so here under
Recording ("another ccboard owns this data folder: this one only shows the session and
records nothing of it"), and cannot delete sessions: delete them in the first. Quit the
first and the other takes over in a couple of seconds. A session open only in the
second one's board is not recorded while the first runs.

**Advanced: risk rules.** The switch turns every risk rule off or on. Below it, each
built-in rule with what it catches: its level (its own by default; off, caution or danger)
and whether it notifies (off: the command is still marked ☠ or ⚠ in the panes, nothing
pops up). `pipe-to-shell`, a download run by a shell unread, covers `curl … | bash` and
also `bash <(curl …)`. The rules come in families: deleting (`rm -r`, `find -delete`,
`rsync --delete`), git (a forced push, a rewritten history, a remote branch deleted,
`--no-verify`), secrets leaving the machine, databases, containers and clusters,
infrastructure and cloud, publishing, disks and the system. A command is judged by what
it runs, not by the words it carries: a commit message or an `echo` that names `rm -rf`
is not marked, nor is a dry run (`--dry-run`). Publishing (`npm publish`) is a caution:
marked ⚠, not notified. `--help` or `--version` clears a command only before `--`, and
never for `rm`. Text between single quotes runs nothing; backticks and `$( )` between
double quotes do. What `find -exec` runs, what a shell reads from a here-string or from
`echo` or `printf`, and a download piped into `( … )` are judged as commands. Of one
Bash command the first 10,000 simple commands are read, and each looks 64 commands back
along a pipe; what lies beyond is not judged, and the debug log says so. A path written
`C:/…`, `C:\…` or `/c/…` is read as one folder when compared with the project. Under the table, your own rules in `rules.toml` and **Edit rules…**, which
creates the file (every built-in rule named in its comments, and two examples) if it is
not there and opens it; in a browser tab it shows where the file is.

**Advanced: the other watchers.** Secrets, claims and loops, each on or off (all on by
default). One that is off marks nothing in what is read from then on.

### This board in a browser

"Copy the board's address with its token" copies the address a browser on this Mac can
open the board with. Anyone with that address can read your sessions, so paste it only
where you trust. It works on this Mac only (for your other devices, see
`ccboard serve --tailscale`), and the token changes each time ccboard starts.

### Settings and layouts as a file

Settings → Export… saves your settings and saved layouts as one file
(`ccboard-settings.json`); Import… on another machine, or after a fresh start, merges it
back: it lists what the file would change and asks ("Import these" or "Cancel"), then
each setting is replaced, each layout by name. Your own panes' settings and the games'
best scores stay where they are. From a terminal: `ccboard config export <file>` and
`ccboard config import <file>` (it shows what will change and asks first).

## Open in editor

Settings → Open in editor picks your editor; then {key:open_editor} on a file (files pane),
a change (diffs pane) or a file edit (commands pane) opens it at the right line. What each
needs:

- **VS Code**: nothing; it registers `vscode://` when installed.
- **Cursor** and **Zed**: nothing; they register `cursor://` and `zed://`.
- **JetBrains** IDEs: JetBrains Toolbox, which handles `jetbrains://`; the project must be
  open under the same folder name.
- **custom**: your own address with `{path}`, `{line}` and `{project}`; only these
  editors' schemes are opened.

In a browser tab the browser asks once whether it may open the editor.

In the diffs pane {key:open_editor} asks first, in a small menu at the change: **1** opens
the file at the changed line; **2** the diff of this turn's changes to the file; **3** the
diff of the whole session's changes to it, from before the first to after the last. Enter
picks the highlighted line, Escape closes. A diff is written to a `.diff` file in
ccboard's data folder (`diffs/`) and opened in the editor; it goes when the archive's
retention removes the session. When the log does not have what is needed to rebuild the
file before and after (a file changed only through shell commands, or changed outside
Claude between two edits), the `.diff` starts with a line saying so and shows each change
as the log has it, one after another, each with the line numbers the file had at that
change. With no editor set, the menu says so. In the files pane
the menu has two lines: **1** the file, **2** the session's diff of it.

## Sessions and replay

{key:sessions}: every session ccboard recorded, newest first, with a search box. A session
still running (marked ●) opens live: **Follow** keeps the window on it, as a strip row
does. **Replay** shows any session again on the board at a speed you choose; {key:replay_pause} pauses and resumes; the
bar's "back to live" returns to the live session. A replay opens as a tab (▶) in the
strip's row; your live session's tab is a click away and back; coming back to the replay
starts it over at the speed it had; × closes it. A replay at full speed (Home's **Replay**,
a tab opened at full speed, ⏮ at full speed) waits at its first turn, paused: ⏭ goes turn
by turn, {key:replay_pause} or ▶ shows the rest at once, or pick a speed first.

**Keep and delete.** A right-click on a row, or its ⋯ button, opens its menu: **Keep**
(the retention never removes it; 🔒 marks it), **Keep this project's sessions** (every
session of that folder, now and later; kept sessions and kept folders do not count toward
the archive's size limit), **Copy resume command** (one session that is not
running: the line that resumes it in a Terminal, `cd` to its folder and `claude --resume`
with its id; ccboard only copies it, and Claude Code resumes a session only while it
still keeps that session's log), and **Delete…**, which asks first, with "their
notes and bookmarks too" unticked by default. Tick rows in the first column (Shift+click
ticks a range) and the menu acts on all of them. A session still running, or on a board,
is never deleted; you are told which. The question opens with the focus on Cancel, and
Escape closes the question, not the screen. When a file of a session cannot be removed,
the strip says "not deleted: could not be removed: …" with the file, and the session
stays listed. Beside another ccboard that owns the data folder it says "not deleted:
another ccboard owns this data folder: delete it there". Under the table: the archive's size and the
index's; a delete gives the space back.

The replay bar's buttons: ⏮ starts the replay again, ⏸ and ▶ pause and resume, ⏭
({key:replay_step}) goes to the next turn, ⏩ ({key:replay_end}) to the end. The speed menu
changes the speed from where the replay is. "turn N of M" says where it is; type a later
turn in the field and press Enter to go there. After Enter the keyboard is the board's
again ({key:replay_pause} pauses). A replay only goes forward: to see an
earlier turn, start it again. A paused replay stays paused after a jump, at the turn's
prompt. "⧉ resume" copies the replayed session's resume command, as the Sessions menu does.

## The day view

At the top of the sessions screen: a year of squares, one per day in your local time,
Monday at the top and this week last. The colour says how much happened that day: working
time by default, or cost, turns or the test pass rate (the "colour by" menu). Hover a
square for the day's sessions, working time and cost; click it to show only that day's
sessions in the table, and click it again (or "every day") for all of them.

## Search

{key:search}: search every session ccboard recorded: your prompts, the text of the commands Claude ran,
the paths of the files it changed, Claude's final answers and your notes; not the commands'
output, nor what is in the files. Type words (or a regular expression) and pick a kind if
you want only one. A search with any of `. ^ $ * + ? { } [ ] \ | ( )` in it is a regular
expression when it is a valid one, so `main.rs` also finds `mainXrs`; put `\` before such
a character to search for it as itself (`main\.rs`). Text that is no valid regular
expression, or that repeats a repetition (`C++`, `a**`), is searched as typed. Plain words
match whole words only: `zebr` does not find "zebras"; search `zebr.*` (a regular
expression) for the start of a word. Enter or a click on a hit opens that session as a replay with the hit's
turn selected, so every pane shows it; the replay bar's "back to live" returns. `y` on a
hit copies its line ("not copied" when the browser refused the clipboard); "more" shows the next fifty (a click, or Enter with the keyboard's
focus on it).

**The prompt library** is this screen with the kind "prompts" and no words: your newest
prompts first, from every session, ready to copy.

## Export

{key:export}: the session as Markdown, HTML, JSON or a review, with secrets redacted
(on by default) and full outputs if you want them. With a turn selected, "Only turn N"
(ticked) exports just that turn: its prompt, commands, diffs and answer, in a file named
`<id8>-turn-<N>` (the session id's first 8 characters). The desktop app asks where to save; a
browser tab downloads the file.

Redaction is a best effort: it replaces secrets written in the forms it knows, and it
can miss one written another way, so read the export before you share it.

## The menu bar (desktop app)

ccboard (About, Settings…, Quit), File (Export…, Sessions…, Search…, Save layout as…, New Window (⌘N): another window on the board, with its own layout and pinned session (when the last window was closed, which only hides it, ⌘N brings that window back as it was), Close Window), Edit, View (Zoom
pane, Pane menu…, Layouts with Saved layouts…, Catch up (every pane), Follow newest session, Home, Copy board as text, Theme, Density), Window and Help (ccboard Help,
Keys, Open the board in your browser, Open data folder, Open debug log, Debug log (from the next start), Save debug logs…,
Install hook…, Turn on Claude Code's to-do tools…,
Check for updates…). Every item does what its key does, and nothing when the key would
do nothing: with a screen or Home over the panes, Zoom pane, Pane menu…, Catch up,
Follow newest session and Copy board as text are silent (Home is, behind a screen).
Check for updates… opens the
releases page in your browser, where the newest version is; ccboard never checks for
updates by itself ([what it sends](80-privacy.md)). Open the board in your browser opens this board as a tab of your browser,
on this Mac only (its address carries this run's key, so keep it to yourself; it changes
at the next start). To see the board on your other devices, see
[with only the desktop app](70-command-line.md#with-only-the-desktop-app).

## The menu bar icon (desktop app)

The icon's colour is Claude's state. A click on it opens the board; a right-click opens
its menu, which starts with a glance at the newest live
session: the state, for how long, the project folder, the turn ("WORKING · 1m20s · demo
· turn 14"), and on a second line what Claude waits for ("Question open · 3 options",
"Approval needed"). The icon's tooltip says the same. Never a command or a question's
text. Below: Open board, Sessions…, Recording, Launch at login, Quit.
