# Troubleshooting

## Coming from ccboard

CCVista was called ccboard until 0.2.0-rc.2. Quit ccboard, then open CCVista: your
recordings, notes, bookmarks, layouts and settings move to its folder by themselves. If
ccboard still runs, CCVista says so and changes nothing. If both have data, each keeps
its own.

What to do by hand:

- **The hook**: Help → Update hook…, so Claude Code runs CCVista and not the old app.
- **Launch at login**: turn it off in ccboard before you delete it, and on in CCVista.
- **Your own panes**: build them with `@ccvista/pane-sdk` 0.5.0 and install them again.
- **Scripts**: the command is `ccvista`, and the variables begin with `CCVISTA_`.

## macOS says CCVista.app is damaged

After a download, macOS says: "CCVista.app is damaged and can't be opened. You should
move it to the Trash." It is not damaged. macOS says this about a downloaded app that has
no Apple developer signature, and CCVista has none yet. With CCVista in Applications, take
the download mark off it in Terminal, once, then open it:
```
xattr -dr com.apple.quarantine /Applications/CCVista.app
```
The package is for Macs with Apple silicon. On Windows, SmartScreen says the publisher is
unknown: More info → Run anyway.

## No session found

The board follows the newest Claude Code session in its folder (the desktop app: the
newest anywhere). Start `claude` in a project. To have CCVista know at once which
session is live, install its hook: in the desktop app, Help → Install hook…; with the
command line, `ccvista init`.

## A "log format" entry in errors

Claude Code wrote lines CCVista does not understand, probably after an update. The rest of
the board still works; the entry counts the lines by kind. "shapes" shows what those lines
look like: their keys and the type of each value, never the values themselves. The button
"copy for docs/LOG_FORMAT.md" copies them as a block: paste it into a problem report, so
CCVista can learn the new lines.

## Refused: open the address the server printed

The board needs the token in its address. Open the exact address `ccvista serve`
printed, or the desktop app.

## The board says "disconnected" again and again

When the board says "disconnected" and reconnects again and again while the app runs,
the server could not follow a session and closed its connections on purpose, so the board
does not show old data as live. Notes, settings and other saved data are safe. Turn on
the debug log (below), restart CCVista, make it happen again and send the log: it has a
line "the hub's tick panicked".

## "This data folder was written by a newer CCVista"

A newer CCVista wrote the data folder and this one would misread it. Every command says
so and stops, `ccvista serve` does not start, and the app runs without a database (the
strip says "no database: …"; nothing is recorded). Update CCVista, or point `CCVISTA_DIR`
at another folder.

## "This page is from another version of CCVista: reload"

A browser tab was left open while `ccvista serve` was updated. Reload the tab.

## Old sessions' test results look wrong after an update

Archived sessions are indexed again by the first command that searches or lists:
run `ccvista sessions` once, or `ccvista reindex`.

## "git … is too old for the git pane"

The git pane needs git 2.26 or newer to read a repository safely. Update git; the rest
of the board works without it.

## "not deleted: another CCVista owns this data folder"

Two ccvistas run on one data folder (the app and `ccvista serve`): the one started first
deletes. Delete the session there, or quit it: the other takes over in a couple of
seconds.

## Which port?

`ccvista audit` prints the port in use. `ccvista ps` lists the running CCVista processes.

## The debug log

In the desktop app: Help → Debug log (from the next start); it asks to restart CCVista,
since the log starts with the app: **Restart now** (or Later: from the next start). Help → Open debug log shows this run's file; untick the item to stop writing it from
the next start. From a terminal, `CCVISTA_DEBUG=1` in the environment does the same for that
run. The logs are in `debug-logs` in the data folder (on macOS `~/Library/Application
Support/ccvista/debug-logs`): one file per run of the app or `ccvista serve`, and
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
/Applications/CCVista.app/Contents/MacOS/ccvista debug on
open /Applications/CCVista.app
/Applications/CCVista.app/Contents/MacOS/ccvista debug send
```
The last line puts `ccvista-debug-<time>.zip` on your Desktop: send that file.
`… ccvista debug off` turns the log off again. Each start begins with the version and the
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

macOS guards those folders per app. CCVista reads the project folder Claude Code works in
(the files pane, git), so it asks once for each folder your projects are under. Until
CCVista is signed with an Apple developer identity, every new build is a new app to macOS
and it asks again after an install. Allow it, or change it later in System Settings →
Privacy & Security → Files and Folders. CCVista never reads outside the project folders
and its own data folder (see Privacy).

## The board freezes with a web page open

A web page costs what a browser tab costs; a video on a small Mac can push the system
into memory pressure, and everything slows. Close the page (✕ in its bar) or hide the
pane: its memory is freed.
