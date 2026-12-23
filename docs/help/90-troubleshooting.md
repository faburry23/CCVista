# Troubleshooting

## macOS says ccboard.app is damaged

After a download, macOS says: "ccboard.app is damaged and can't be opened. You should
move it to the Trash." It is not damaged. macOS says this about a downloaded app that has
no Apple developer signature, and ccboard has none yet. With ccboard in Applications, take
the download mark off it in Terminal, once, then open it:
```
xattr -dr com.apple.quarantine /Applications/ccboard.app
```
The package is for Macs with Apple silicon. On Windows, SmartScreen says the publisher is
unknown: More info → Run anyway.

## No session found

The board follows the newest Claude Code session in its folder (the desktop app: the
newest anywhere). Start `claude` in a project. To have ccboard know at once which
session is live, install its hook: in the desktop app, Help → Install hook…; with the
command line, `ccboard init`.

## A "log format" entry in errors

Claude Code wrote lines ccboard does not understand, probably after an update. The rest of
the board still works; the entry counts the lines by kind. "shapes" shows what those lines
look like: their keys and the type of each value, never the values themselves. The button
"copy for docs/LOG_FORMAT.md" copies them as a block: paste it into a problem report, so
ccboard can learn the new lines.

## Refused: open the address the server printed

The board needs the token in its address. Open the exact address `ccboard serve`
printed, or the desktop app.

## The board says "disconnected" again and again

When the board says "disconnected" and reconnects again and again while the app runs,
the server could not follow a session and closed its connections on purpose, so the board
does not show old data as live. Notes, settings and other saved data are safe. Turn on
the debug log (below), restart ccboard, make it happen again and send the log: it has a
line "the hub's tick panicked".

## "This data folder was written by a newer ccboard"

A newer ccboard wrote the data folder and this one would misread it. Every command says
so and stops, `ccboard serve` does not start, and the app runs without a database (the
strip says "no database: …"; nothing is recorded). Update ccboard, or point `CCBOARD_DIR`
at another folder.

## "This page is from another version of ccboard: reload"

A browser tab was left open while `ccboard serve` was updated. Reload the tab.

## Old sessions' test results look wrong after an update

Archived sessions are indexed again by the first command that searches or lists:
run `ccboard sessions` once, or `ccboard reindex`.

## "git … is too old for the git pane"

The git pane needs git 2.26 or newer to read a repository safely. Update git; the rest
of the board works without it.

## "not deleted: another ccboard owns this data folder"

Two ccboards run on one data folder (the app and `ccboard serve`): the one started first
deletes. Delete the session there, or quit it: the other takes over in a couple of
seconds.

## Which port?

`ccboard audit` prints the port in use. `ccboard ps` lists the running ccboard processes.

## The debug log

In the desktop app: Help → Debug log (from the next start); it asks to restart ccboard,
since the log starts with the app: **Restart now** (or Later: from the next start). Help → Open debug log shows this run's file; untick the item to stop writing it from
the next start. From a terminal, `CCBOARD_DEBUG=1` in the environment does the same for that
run. The logs are in `debug-logs` in the data folder (on macOS `~/Library/Application
Support/ccboard/debug-logs`): one file per run of the app or `ccboard serve`, and
`commands.log` for the other commands. They hold ids, paths, counts and errors, never your
session's content, so they are safe to send with a problem report. **Help → Save debug
logs…** asks where to put them and saves them there as one zip (a folder on Linux and
Windows): that is the file to send.

**What is kept:** at each start, runs older than **7 days** are deleted, and then the oldest
until the folder is under **50 MB**; the run that is starting is never deleted.
`commands.log` keeps its last 1 MB. Change both in Settings → Keep debug logs. An active
day writes well under 1 MB. Once a minute a `heartbeat` line says what the app holds: the
windows connected, the sessions followed, its memory, and for each session its log's size,
how much of it is not read yet, and the events held.

**When the app does not even open:** in Terminal, turn the log on, open the app (or try
to), then gather the logs:
```
/Applications/ccboard.app/Contents/MacOS/ccboard debug on
open /Applications/ccboard.app
/Applications/ccboard.app/Contents/MacOS/ccboard debug send
```
The last line puts `ccboard-debug-<time>.zip` on your Desktop: send that file.
`… ccboard debug off` turns the log off again. Each start begins with the version and the
build's commit, and the machine (system, processor, memory); a crash leaves its panic and
backtrace; and a run that never quit (a crash, a kill, the Mac shut down) is named at the
next start: "an earlier run ended without quitting", with `last_seen`, the time of the last
line its log has. An app stopped from outside (`kill`, a tool that ends the process owning
a port, a logout) writes "stopped from outside: quitting" with the signal's name and quits
as Quit does; only a kill that cannot be caught (`kill -9`) leaves no line. Lines starting `board:` say why the window
did what it did: the running sessions it saw, whether a new one counted as a continuation
(same process, same folder: yes or no, never the folder), whether it asked, switched or
stayed, the pin put back or let go.

## macOS asks about your Desktop, Documents or Downloads

macOS guards those folders per app. ccboard reads the project folder Claude Code works in
(the files pane, git), so it asks once for each folder your projects are under. Until
ccboard is signed with an Apple developer identity, every new build is a new app to macOS
and it asks again after an install. Allow it, or change it later in System Settings →
Privacy & Security → Files and Folders. ccboard never reads outside the project folders
and its own data folder (see Privacy).

## The board freezes with a web page open

A web page costs what a browser tab costs; a video on a small Mac can push the system
into memory pressure, and everything slows. Close the page (✕ in its bar) or hide the
pane: its memory is freed.
