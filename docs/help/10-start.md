# Getting started

CCVista shows what Claude Code is doing in the current session, as a board of panes
you arrange yourself. It reads the session log Claude Code already writes and sends nothing
back to Claude, except, when you turn it on, the previous session's open to-dos
([the hook](#the-hook-optional)).

## The strip

The line at the top says Claude's state in a word you can read from across the room:
**WORKING**, **YOUR TURN**, **NEEDS APPROVAL**, **NEEDS INPUT** or **NOT RUNNING** (no
session running), with how long it has been so. When the server has no database the
strip says "no database: …" and why; nothing is recorded or saved then. Next to it: the project, the turn, and whether the board is paused ([catching up](#catching-up)).

A row of tabs under it: **🏠 Home** first, then one tab per running session (and the ended
ones you kept), and **+** at the end, which goes to Home. Home shows every session as a
card: the running ones with their state, turn and cost, the ones that ended today (by
the time of their last line, so one that started yesterday and ended today is there; a
session that ends while the board is open stays there for the rest of that day as ENDED,
with Open and Copy resume command, whether or not its tab was hidden; its card prints when it ended, an older one's when it started), and a search over older ones; a click on a card shows that session on the board. {key:home}
opens Home (except in a focused files pane, where {key:files_history} is the file's
versions); press it again, or Escape, to go back. While Home is open the panes behind it
take no key: {key:home}, Escape and the keys that open a screen (settings, sessions,
search, export, help) are the ones that act, and `End` does nothing to a pane. The
desktop app's menu-bar items that are board keys (Zoom pane, Pane menu…, Catch up,
Follow newest session, Copy board as text) do nothing then either, nor while a screen
is open. The open pane menu covers the panes the same way: only Escape and
{key:pane_menu} act. A session's tab shows its state, how long
a working one has worked, and its project; click it to put that session on the board (see
"Which session the board shows" below).

## Panes, tiles and full views

Each pane shows one thing: commands, diffs, cost, to-dos, and so on
([the panes](20-panes.md)). A small pane that holds a state (cost, git, system, a game)
shows a short **tile**; a list pane shows its full view at any size. The focused pane has
a ring; {key:focus_left} {key:focus_right} {key:focus_up} {key:focus_down} move the focus,
and a click in a pane focuses it. At an edge of the board the focus goes on to the next
pane in reading order, around the board, so one arrow held down visits every pane.

A state pane shows what fits, most important first, and more as it grows: zoomed, the cost
pane shows every table and the system pane's sparklines fill the board. When something is
left out, the pane's title row ends with "…": a bigger pane shows more.

## Zoom

{key:zoom} zooms the focused pane to fill the board, and again brings every pane back. A
double-click on a pane's title row does the same. While zoomed, the panes are numbered in
reading order (top left to bottom right): {key:focus_right} and {key:focus_down} zoom the
next one, {key:focus_left} and {key:focus_up} the previous, around from the last to the
first; the numbered list in the title row jumps to any of them.

Text size: in the desktop app Cmd+ and Cmd- scale the whole board and Cmd+0 resets it; the
size is kept in Settings ("Text size", with − and + for a browser tab, which otherwise has
its own zoom). Settings has a compact density as well, and the fonts.

## Selection

A click on an entry selects it, and every pane lands on its part of it: the command, its
diff, the turn, the message. {key:prev_turn} and {key:next_turn} move the selection a turn
back or forward; {key:next_entry} and {key:prev_entry} (the plain arrows) move it one entry
at a time within the focused pane (the next command, the next change), keeping it in view; {key:sync} is the keyboard's click:
it sends the entry the focused pane is on to the other panes, exactly (a click does the
same with the mouse). A turn the pane has nothing of lands on the last entry before it.

## Catching up

The board has one place in time. Scroll up in messages (or any reading pane) and the whole
board pauses: the other panes go to the turn you are reading and follow your scroll; the
turns pane's highlight shows where you are. The strip says "⏸ paused · catching up in
20 s"; {key:catch_up} catches up (View → Catch up), so does a click on those words,
or scrolling the pane you read back to its bottom. `End`
(with no screen and no Home over the panes) catches up too, but takes only the focused
pane to its newest entry. After a while without a key or a scroll
the board catches up by itself (Settings → Catch up after). While the board is paused,
scrolling on down without reaching the bottom starts the 20 s over. A filter in a pane does not
pause the board: that pane shows "⏸ paused · filter active, Esc" in its bottom corner,
which says only that its own list is held on the filter (it shows what matches, and
catching up does not move it); the board is not paused and the other panes go on.
`Escape` clears the filter and the marker. Notifications, the strip's state and the menu bar icon stay live while you read.
"Follow" is the word for the
session the board shows ([which session](#which-session-the-board-shows)).

## Which session the board shows

At start the window shows the session it showed last, while that one still runs; else the
running one most recently active. A click on a strip row, or **Follow** in Sessions
({key:sessions}), puts that session on the board. A session gets its row once you typed its
first prompt (so `claude --resume`'s list of sessions leaves nothing behind). The rows run
oldest on the left, a new
session added on the right. When a session ends its row stays, marked **ENDED**, until you
close it with **×**: a click on it shows its conversation; closing the one on the board
puts the newest running session there. × on a running session's tab hides the tab; Home
still lists the session and a click there brings it back. **Copy resume command** on an
ended session's tab (⧉) or card puts `cd '<folder>' && claude --resume <id>` in your
clipboard; paste it in any Terminal (`--resume` finds a session only from its own folder).
CCVista never runs it. After a replay, "back to live"
returns to the session you were on. During a replay, a click on a session's tab (also the
replayed session's own) leaves the replay for that session.

**The pinned tab** is the session you keep watching. **📌** before the project's name pins
the session on the board (its tab shows 📌 too); click it again to unpin. Look at another
tab, and after a minute with no click, key or scroll on the board (Settings → Back to the
pinned tab after), the window comes back to the pinned one; not during a replay, nor while
a screen or the pane menu is open. Meanwhile the strip counts down, "📌 back to <project>
in 45 s", starting again at each click, key or scroll; a click on it opens a small window
under the strip: **Come back to the pinned tab** (untick it and the window never comes
back by itself; tick it again in Settings), the seconds, and **Go back now**. One tab is pinned at a time; pinning another moves it.
At the next start the app opens on the pinned session while it still runs. Closing the
pinned tab with × unpins. {key:follow_newest} (View → Follow newest session in the desktop
app) puts the running session started last on the board, and unpins. Whether the window
moves by itself on a new session or an end is the two settings below, pinned or not.

Two settings say what the window does by itself (Settings, each **switch**, **ask** or
**stay**; both **ask** unless you change them):

- **When a new session starts** (in another folder, while the window shows one): *ask* puts
  "New session in <project> · Switch · Stay · New window" in the strip: Switch shows it,
  New window opens it in a window of its own and leaves this one where it is;
  *switch* moves the window there; *stay* leaves only its row.
- **When the session on the board ends** while another runs: *ask* says "This session
  ended · go to <project> · stay" (the running session most recently active); *switch* moves there and the strip says "<old> ended, now <new>" for a moment;
  *stay* keeps the ended conversation on the board, to read and scroll, with "This session
  ended". Once you answered **stay** for a session, its tab says ENDED and it is not asked
  again. With nothing else running, every setting stays.

A session that carries on the one on the board is followed at once, whatever the settings:
after `/clear` (the same Claude Code, a new session), or `claude` started again in the same
folder after `/exit`. A pin moves with it.

## Find in a pane

{key:filter} opens the filter box in the focused pane: only the entries with the text stay,
and every place the text appears in them is marked. A long entry that is folded shows the
first line with a match in place of its last line, after "…", and its first line says how
many matches it has ("· 3 matches"); {key:expand} opens it. `Escape` clears the filter and
the marks; the pane stays on the entry of the match you were on (in messages and commands
the other panes come to its turn), and the same word typed again starts at its first match.

The box counts the matches ("12 matches", then "3 of 12"). `Enter` in the box goes to the
next one and `Shift+Enter` to the previous, as the ↓ and ↑ beside it do; with the focus in
the pane, {key:find_next} and {key:find_prev} do the same. The list scrolls to it, a folded
entry opens on it, and it is the entry {key:sync}, {key:expand} and {key:copy} act on. In
commands, diffs, messages, errors and turns; tasks, to-dos, files, recap, web and tests
count only. The other panes have no filter: {key:filter} there says so.

## The pane menu

{key:pane_menu}, or a right-click on a pane's title, opens the pane menu: add a pane on a
side, change what a pane shows, move it, close it ({key:close_pane}), zoom, show another
session in it and back to the main one ([two sessions side by side](#two-sessions-side-by-side)),
save, load or reset layouts, and open the keys (Keys…). Splitting, closing or moving a
pane leaves the others as they were: their open entries, their scroll, a loaded web
page; a filter, the focus and the zoom stay with their pane. Drag a divider, or use {key:resize_left} {key:resize_right}
{key:resize_up} {key:resize_down}, to resize.

## Two sessions side by side

**Show another session here…** in a pane's menu ({key:pane_menu}) puts another session in
that pane: one running now, or, through **Replay an archived session…**, one from the
archive, replayed from its start. The pane's title names that session's project, dimmed.
When the server refuses the replay (it has no archive of that session), the pane stops
replaying and the strip says "replay refused: …".
The other panes, the strip and its tabs stay on the main session. **Back to the main
session** in the same menu puts the pane back. The choice is saved with the layout.

## Layouts

The layout you leave is kept as `last` and comes back next time. The menu's Load layout
lists the presets (one, two, four, eight, ten, twelve, default) and the layouts you saved; saving
under a name already taken asks a second time before replacing it. The
desktop app's View menu has the presets too.

## Copy and bookmarks

{key:copy} copies the selected entry, {key:copy_more} its output or diff. The strip
says "copied…" once the clipboard took the text, and "not copied" when the browser
refused it (the window was not in front, for one). {key:mark}
bookmarks the selected turn with a label, {key:next_mark} jumps to the next bookmark.
The strip says "bookmarked" once the server has answered; with no connection it says
"not saved yet: disconnected", and the bookmark is sent when the board is connected to
that session again. If the server could not save it, the strip says "… · not saved:"
and why; with no answer within 5 seconds, "… · not saved: no answer".

{key:copy_board} (and View → Copy board as text in the desktop app) copies the whole board
as plain text, ready to paste in a chat: the state, what Claude waits for, the last five
commands, the files changed, the tests (the last run, in the Tests pane's words), the
cost and the findings. 40 lines at most.

## The hook (optional)

The board works without it: it finds the newest session by itself and reads Claude Code's
live status. The hook adds three things: a new session shows on the board at once; your
notes of the previous session in the same folder are copied into a new one (a fresh start
or `/clear`), when the new one has none yet; and the
open to-dos of the previous session can be carried into a new one (after `/clear`), which
is the one thing CCVista ever hands to Claude. In the desktop app, Help → Install hook…
shows what Claude Code will run, asks, then asks about the to-dos; the same item says
Update hook… when the hook points to another copy of the app, and Remove hook… once it is
in. Run from outside Applications (a build folder, Downloads), it first says the hook would
point into a folder that can change, and offers Install anyway or Cancel: move CCVista to
Applications and install from there. On Linux, the app run from an AppImage refuses:
"An AppImage has no CCVista command that stays after it quits: install the .deb package
to use the hook" (not run on Linux). From a terminal, `ccvista init` does the same. Nothing asks you about it otherwise.

## Help

{key:help} opens this help; the filter box above hides what does not match.
