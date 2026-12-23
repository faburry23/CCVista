# Notifications

The desktop app tells you, with a system notification, when:

- **Claude needs your approval** for a command;
- **Claude asks a question**;
- **Claude finished** and it is your turn;
- **ccboard found something**: a dangerous command or a secret in the log;
- **Background task finished** (or failed): a command Claude left running in the
  background ended; the tasks pane has it;
- **Claude is waiting for you**, once, when it has been your turn (or waiting for an
  approval or an answer) for longer than you chose (off by default);
- **Context nearly full**, once, when a session's context passes 85 % of the window
  ("85 % of the context · ≈ 3 turns to auto-compact"), before Claude Code compacts it on
  its own at about 92 % (ccboard's assumption); again only after the context fell back (a compaction or `/clear`);
- **Budget passed**, once a day or a week, when today's or this week's spend passes the
  limit you set ([budget](#budget)).

None while the board's window is in front. Each says the state and which pane to look at,
never anything from the session: no command, no file, no text. The title ends with the
name of the folder the session works in ("Claude needs your approval · demo"), so you
can tell two sessions apart; the folder's name only, never its path, and nothing when
ccboard does not know the folder yet (the budget's has none). A click brings the board
forward. `ccboard serve` shows no system notification: a board in a browser tab has the
strip, and [the webhook](#a-webhook) for the rest.

One approval prompt gives one notification. A second comes for the same prompt only to
say the command is dangerous ("Needs approval · a dangerous command"), when ccboard saw
the prompt before it saw the command; never a plain one after that.

## Turn them on or off

Settings ({key:settings}) → Notify: needs approval, a question, finished, a dangerous
command, a secret in the log, a background task ended, a budget passed, context nearly
full. The context warning's share is the setting `notify.compaction_share` (0.85; 0 for
never), in the settings file ([as a file](40-screens.md#settings-and-layouts-as-a-file)). All on by default. "Remind me after Claude waited" sets the minutes for the reminder; 0 (the
default) means never. **Notification sound**, under those switches, is one choice for
every kind: "default" asks for your system's own notification sound (on macOS and
Windows; elsewhere the system decides), "none" shows them silently (the setting
`notify.sound`). macOS asks once whether ccboard may notify.

## Budget

Settings → Daily budget and Weekly budget, in US dollars (0, the default, for none).
ccboard adds up every session's turns from its index: today's, and this week's from
Monday, in your local time. When one passes its limit you get one "Budget passed"
notification ("Today ≈ $12.40 of your $10 limit"), not again that day (or week). The
amounts are an estimate, from Claude Code's own saved costs per turn. Under the two
fields, today's and this week's spend so far. It needs Recording on: with it off nothing
is indexed, and the fields say so.

## Quiet hours

Settings → Quiet hours: from and to, in your local time; the window may cross midnight
(23:00 to 07:00). During it notifications are held, except a dangerous command or a secret,
which always go through. When it ends you get one notification instead for each session
that held any: "While you were away: 2 turns finished, 1 question"; a budget alert held meanwhile comes as one more. Leave either time empty
for none.

## On another device

The surest way to get ccboard's alerts off this Mac is the board itself on another device
over your tailnet: with Tailscale installed and logged in here, the command inside the app
serves the board to your own devices ([with only the desktop app](70-command-line.md#with-only-the-desktop-app)),
and the phone or laptop shows the same strip and states. The webhook below is the other
way.

## A webhook

Settings → Webhook URL (an `https://` or `http://` address; any other is not saved, and
the line under the field says "not saved: a webhook address starts with http:// or
https://"): ccboard posts the same
events to that address as JSON (`event`, `session`, `turn`, `state`, `kind`; `event` is
`approval`, `question`, `finished`, `finding`, `task`, `idle`, `compaction` or `budget`),
from the server, never with the session's
content. Leave it empty for none. **Send a test** posts
`{"event":"test","session":"","turn":0,"state":"test","kind":null}` to the address in the
box (saved or not) and says how it went: "sent (200)" when it arrived, another status when
the address refused it, or the error (the address never shown past its host). A
redirect is not followed: the address it points to gets nothing, and the test says
"sent (302)".

**To your phone with ntfy:** install the ntfy app and subscribe to a topic with a name
nobody would guess (`ccboard-` and random letters: anyone who knows it can read it). Type
`https://ntfy.sh/<that topic>` in Webhook URL, then Send a test: the phone shows the JSON
as the message. The webhook gets every event when it happens, whatever the Notify settings and the
quiet hours (those are for the system notifications), also while the board's window is
in front; it never gets the "While you were away" summary, which would repeat them.

**The app and `ccboard serve` side by side.** Both read the same settings, so both know
the webhook. The one you started first owns the data folder: only it posts to the
webhook (and counts a command you approved by hand), so the webhook gets each event
once; the app still shows its system notifications (`ccboard serve` shows none). When
the first quits, the other takes over within a couple of seconds. A session open only in
the second one's board is neither recorded nor posted while the first runs. `ccboard
serve --no-record` never owns the folder: beside an owner it posts nothing, alone it
posts as before.
