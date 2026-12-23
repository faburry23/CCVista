# The panes

One section per pane, in the order the pane menu adds them. Keys listed here work while
the pane has the focus. Every pane also takes the board's keys ([keys](30-keys.md)).
The filter ({key:filter}) keeps the entries with the text and marks every place it is
drawn. In commands, diffs, messages, errors and turns its box counts the matches and steps
through them; in tasks, to-dos, files, recap, web and tests it counts them. Questions,
cost, git, timeline, context, system, notes, history, web page, the games, plot,
approvals and agents have no filter: {key:filter} there opens nothing and the strip says
so ([find in a pane](10-start.md#find-in-a-pane)).
In commands, diffs, messages, errors, turns and files {key:next_entry} and {key:prev_entry}
move one entry at a time. {key:sync} shows the selected entry in the other panes (in
commands, diffs, messages, errors, web, agents and files), as a click does. {key:copy} and
{key:copy_more} copy from the selected entry; each pane's section says what. The strip
says "copied…" when the clipboard took the text, "not copied" when the browser refused it.

## Commands (`commands`)

Every command Claude ran, with the first lines of the command and the last lines of the
output (all of a short one), its status (✓, ✗, ~ for a harmless non-zero exit), its duration and a mark when it
was risky (⚠ caution, ☠ danger), and ↻ on the call that closed a loop (see errors). Other tools are one line each. A rule per turn shows the
prompt; a click on it selects the turn, and while a long turn scrolls by its rule stays
at the top of the pane. {key:expand} (or a double-click) opens an entry (the full output of an old one is read
from the log). An output longer than 1,000 lines opens on its last 1,000 ("… N lines
above · Enter to show all"); {key:expand} again shows all of it, and once more closes
it. A filter with a match further up shows the whole output. {key:failures_only} shows failures only. {key:copy} copies the command (another tool's
line), {key:copy_more} its output. On a file edit {key:open_editor} opens the file in your
editor at the first changed line ([open in editor](40-screens.md#open-in-editor)); on
anything else it says "not a file edit". Progress notes are in the messages pane, not here.

## Questions (`questions`)

What Claude is waiting on you for: an open question with its options, the permission
prompt and what it asks for, and your last answers.

## Diffs (`diffs`)

Every file change as a diff, coloured by line, with a mark when you edited the change
yourself before accepting it. {key:expand} opens or closes a change; a file of more
than 1,000 lines opens on its first 1,000, {key:expand} again shows all of it, and once
more closes it. With a filter, the change's header says how many matches it has while
lines are left out. {key:copy_more} still copies all of it. {key:open_editor}
opens the file in your editor at the first changed line, or this turn's or the session's
diff of it ([open in editor](40-screens.md#open-in-editor)). {key:diff_side} shows the changes
side by side (old on the left, new on the right) and back; the pane keeps the choice with
the layout, and its title says "side by side". {key:copy} copies the change's file path
(every path, one per line, when it has several), {key:copy_more} the diff itself (a new
file's whole text).

## Turns (`turns`)

One line per turn: the prompt, the time, how many commands and files. Bookmarked turns
have a star. A click selects the turn everywhere. {key:copy} copies the selected turn's
prompt (the newest turn's when none is selected).
A turn that cost far more than the session's usual one (3× its median turn and at least
$0.25, once five turns have a cost) is marked ⬆ with its cost; Settings → Mark costly
turns turns the mark off.

## To-dos (`todos`)

Claude's to-do list as it keeps it. {key:toggle_done} shows finished items,
{key:todo_sort} sorts by priority or by number.

Claude Code keeps a to-do list only when its to-do tools are on, and by default only some
models have them. In the desktop app, Help → Turn on Claude Code's to-do tools… shows the
one line it would add to Claude Code's settings (`"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"`
under `env`), asks, and adds it; new sessions then have the tools (Claude Code 2.1.233 or
later). The same item, then named Turn off…, takes the line out. A value you set there
yourself is never changed.

## Recap (`recap`)

One card per turn: time, commands, files changed, tests, cost and anything flagged.
A turn that cost far more than the session's usual one (3× its median turn and at least
$0.25, once five turns have a cost) is marked ⬆ with its cost; Settings → Mark costly
turns turns the mark off.

## Errors (`errors`)

Everything that needed you: failed commands, denied ones, tool errors, API errors
(Claude's request failed: a login that expired, an overloaded server), interruptions,
compactions (the conversation was summarized to make room), findings (a dangerous
command, a secret in the output, a claim of success with nothing to show for it (a
claim is backed only by a passing run that started after the last file change; a change
to a Markdown file after the run does not unback it, any other file does), a loop)
and, when the log has lines ccboard does not understand, one "log format" entry. A
secret's finding names what it is and where, never the value: a key or a token of a
known service, a private key, a password in a URL, a secret assignment, and also a password on
a command line (`--password …`), a password given to curl (`curl -u user:password`), a
basic authorization or an API key header, an AWS secret key, a secret in a settings line
(`password: …`), a password given to a command (`mysql -p…`), a key or token in a
header, a secret in an address's parameter. A flag's help text, a
placeholder and a `$VARIABLE` raise nothing. Your
own risk rules live in `rules.toml` in the data folder (Help → Open data folder), one
`[[rule]]` each: a `name`, a `level` (`danger`, the default, or `caution`), an optional
`reason`, and either a `pattern` (a regular expression on the command) or a `command`
with `flags` (every one present, as in `command = "npm"`, `flags = ["publish"]`), and
`notify = false` to mark without notifying (Settings → Advanced does the same for the
built-in rules, and turns one off or changes its level). A finding that does not notify is
still marked here, as any other. They
are read again when the file changes. When it has a mistake, a "⚠ your rules" line at
the top says what: your rules are off until it is fixed, the built-in ones still run. Grouped by kind, the worst first (danger, secrets, failures, denials…), each line
with its turn. {key:ack} clears what is on screen: the pane empties, and from then on
anything it shows is new, so a glance at a second monitor means something. {key:toggle_done}
shows the cleared entries again; the title counts only the new ones. {key:expand} opens
or closes an entry; {key:copy} copies its title and detail. A **loop** (↻, amber) is Claude going round in circles within a turn: the same
command failing three times in a row, one file edited five times without running
anything, or the same tests run four times without passing once. It never notifies.

## Tests (`tests`)

Test runs found in the commands: passed and failed counts per run and the names of the
failing tests. A run is a command whose program is a test runner (cargo, pytest,
unittest, jest, vitest, go, a package manager's test script, make or just with a test
target, mocha, rspec, dotnet, maven, gradle, phpunit, deno, swift, ctest, tox, nox,
playwright), not one that only names it. A run sent to the background is listed when it
ends. Test runs are also seen when captured (`OUT=$(cargo test)`), in a container
(`docker compose exec app pytest`), over `ssh`, and behind `caffeinate`, `time`, `nix
develop -c`, `mise exec` and `direnv exec`; `mvn -DskipTests` and `gradle -x test` are
no test run.

A run counts as passed when its summary says so, or, with no summary, when the
command's exit status is the runner's own: the runner ends the line, or only `&&`
follows it. A run that ended in an error is never shown as passed: after printing good
counts it reads "stopped: exit N · 5 passed before it stopped". Output that says the
build broke (`error: could not compile`, with cargo or make) is a failed run, whatever
the command's status says. A runner whose summary is not read is listed by its exit
status: "passed (no counts read)" or "failed (exit N)". When that status is not the
runner's (after `;`, `||`, `&` or a pipe, as in `cargo test | tail -5` or `cargo test;
echo done`, or inside `if` or `!`) and no summary was read, the run reads "ran; result
not known (exit status hidden)" and backs no "tests pass" claim; start the command with
`set -o pipefail` to make the status count through a pipe, with `set -e` to make it
count before `;`. A run whose summary counts no test (every test filtered out or
skipped) reads "ran no test; result not known".
The head ("last: …", "N runs, G green"), the trend and the title's counter describe the
last run, whatever its kind; a run nobody knows the result of is dim in the trend.

## Cost (`cost`)

What `/cost` shows, live: total cost, tokens per model, the context's use with a forecast,
API and wall time, lines added and removed. The context's window is the one Claude Code's
log names for the model (200k, or 1M for a model with "[1m]" in its id); when the log does
not say, ccboard assumes 200k until the context grows past it, and says "assuming a 1M
window".
With a daily budget set (Settings), the title row also shows today's share of it ("62 %
of today"). A costly turn's row in the turns table is marked ⬆. The context bar has two
ticks: where ccboard warns you (85 %) and where Claude
Code compacts (about 92 %, ccboard's assumption); past the first, the "≈ N turns to auto-compact" line turns amber.
"+ ?" after the total means some tokens are of a model Claude Code has not priced yet;
they are added at its next saved total.

## Web (`web`)

Every web fetch and search Claude made, with its address. {key:expand} opens or closes
an entry; {key:copy} copies its address (a search's words), {key:copy_more} a search's
results, one title and address per line.

## Tasks (`tasks`)

Background commands, monitors and agents, with their status. Open one ({key:expand}, or a
click) to see its last lines of output while it runs. {key:toggle_done} shows finished ones, {key:failures_only} failed
ones only. {key:ack} clears the finished and failed tasks on screen (running ones stay);
the title counts the running tasks and the failures you have not cleared.

## Git (`git`)

The branch, the uncommitted files (those Claude changed are marked) and the commits made
during this session. Read-only: ccboard never runs a git command that changes anything.
A submodule's own uncommitted changes are not listed. On a git older than 2.26 the pane
says so ("git 2.25 is too old for the git pane (2.26 needed)") and shows nothing.

## Timeline (`timeline`)

One bar per turn: thinking, time in tools by kind, and the time Claude waited for you.
Calls of one kind that ran side by side count once.

## Context (`context`)

The model, the mode, the MCP servers, the skills used and the memory files loaded.

## System (`system`)

CPU and memory of the whole machine, and Claude Code's own processes: their CPU as a share
of the whole machine too (the same unit as the gauge above), and their memory.

## Notes (`notes`)

Your notes for the session, kept with it. {key:new_entry} starts a new timestamped entry
(in the editor too when the key is a chord; a plain key is typed there).
The editor's head says *saving…* from your last keystroke until the server has answered,
then *saved*. With no connection it says *not saved yet: disconnected*: what you typed is
kept, also when you leave the editor, and is sent when the board is connected to that
session again. If the server could not save them, the head says *not saved:* and why;
if no answer comes within 5 seconds on an open connection it says *not saved: no
answer*. Either way what you typed stays in the editor and the next keystroke sends
it again; after *no answer*, so does a connection that comes back.
Bookmarks are listed here too. On a pane showing another session the box says "loading…"
and takes no typing until that session's notes have come. When they cannot be read
(ccboard has no database to keep them in), it says "notes cannot be read".

## Files (`files`)

The project's files, marked with what Claude read and changed. The pane opens on the
list: click a file to read it, or move with {key:next_entry} and {key:prev_entry} and
open it with {key:expand} (only while the list shows the marked file: when
{key:files_touched} or a filter hides it, {key:expand} does nothing and the mark is back
when the file is).
{key:files_touched} shows touched files only, {key:files_view} switches between the file
and its changes, {key:files_history} lists its versions in this session. {key:open_editor}
opens the file in your editor, or the session's diff of it ([open in editor](40-screens.md#open-in-editor)).
{key:copy} copies the file as `@<path from the project folder>`, ready to paste into a
prompt for Claude Code; {key:copy_more} copies its full path. The pane says "path copied".
{key:copy}, {key:copy_more}, {key:sync} and {key:open_editor} act on the marked file only
while the list shows it: when {key:files_touched} or a filter hides it they act on the
open file, or do nothing when none is open.

The pane reads files of the session's folder only, and never Claude Code's or ccboard's
own, whichever path leads to them (on macOS and Linux a folder is known by what it is,
so `/System/Volumes/Data/Users/…` is your home folder too). Wherever the session was started, it does not read a hidden file of your home
folder (`~/.netrc`, `~/.npmrc`) nor anything in a hidden folder of it (`~/.ssh`,
`~/.aws`, `~/.config`): the name is listed, and in place of the text the pane says "a
hidden file or folder of your home folder: not read". The same goes for an application
data folder of your home folder (macOS: `~/Library/Application Support`, `Keychains`,
`Cookies`, `Mail`, `Messages`, `Containers`, `Group Containers`; Windows: `~/AppData`,
except its temp folder): "an application data folder of your home folder: not read". So
a session started in `~/.config/nvim` previews nothing. A project's own hidden files
(`.env`, `.github`) are read.

## History (`history`)

The earlier sessions that changed the file selected in the files pane. A row shows that
change's diff; {key:expand} shows the newest one's.

## Messages (`messages`)

Your prompts and Claude's answers, as Markdown. {key:notes_toggle} shows Claude's progress
notes between the answers. {key:expand} opens or folds the selected message; {key:copy}
copies its text. A long session opens on its newest part ("older entries not
shown"); {key:prev_turn} and {key:next_turn}, or a click in the turns pane, bring an older
turn back. An image in a message is shown as its address ("[image: … · https://…]"),
never loaded: the board asks no other site for anything.

## Web page (`page`)

A web page inside the board, for documentation or a video: type an address in its bar;
back, reload, open in your browser, ⤢ to zoom it and ⤡ back, ✕ to close the page. The
page is unloaded while the pane is hidden and never sees your session. In the desktop app
it is a real browser view placed over the pane, so sites that refuse to be framed still
load; in a browser tab it is a framed page (some sites refuse that). A YouTube embed
address opens as its watch page. A pane too small for the page shows its address and
**open ⤢**, which zooms the pane to show it.

## Runner (`runner`)

A small game for while Claude works. It runs only while the pane is focused or zoomed, and
stops when Claude needs you.

## Snake (`snake`)

The same, as a snake.

## Plot (`plot`)

One series per turn, as a chart: tokens, cost, duration or context use.

## Approvals (`approvals`)

The commands you approved by hand in the last 30 days, most often first, each with the
allow rule to paste into Claude Code's `settings.json` so it stops asking
(`Bash(npm test:*)`). {key:copy} copies the selected rule, {key:copy_more} every rule as a
ready `"permissions"` block. Only sessions ccboard was watching are counted, and only
while recording is on.

## Agents (`agents`)

The subagents Claude started (its Agent and Task tools): what each was asked, whether it is
running, done or failed, how long it took, and the first and last lines of what it
reported; {key:expand} shows the rest. A click selects the call in every pane. The counter
says how many are running and done. An agent Claude started in the background stays
running until Claude Code says it finished or failed, and also shows in the Tasks pane;
while it runs it says "running in the background", and when it ends, the summary Claude
Code wrote for it.
Claude Code's log has no per-agent cost or commands;
when its subagent lines do appear, each agent says how many calls ran inside it.
