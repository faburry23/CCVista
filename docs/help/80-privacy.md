# Privacy

- **It reads** Claude Code's session logs and its live status files, the large outputs
  Claude Code spilled to disk, your project's files only while the files pane is open, its git state (branch, changed
  files, last commits), and a background task's last lines only while you look at it.
- **It writes** in its own data folder: a copy of each session it follows (the archive;
  recording is on unless you turn it off in the settings), a database, its settings and
  your panes. Outside that folder: the window's position and the web view's cache, in the
  system's own folders for the app; the files you ask for (an export, the debug logs as a
  zip); the login item while Launch at login is on. Claude Code's `settings.json` only
  when you say yes to Help → Install hook… (or Update, or Remove) or run `ccvista init`:
  the hook's four entries, after showing the change and asking. And one line in its `env`
  when you say yes to Help → Turn on Claude Code's to-do tools… (Turn off… takes it out).
- **It deletes** old archived sessions past the limits you set, never Claude Code's own
  logs.
- **It listens** on `127.0.0.1` only, behind a random token that changes at each start,
  unless you add `--tailscale`. The token gives full control of CCVista's own data, not
  only reading: whoever has it can read your sessions, delete archived ones and change
  the settings.
- **It sends** nothing by itself. Three things reach the network, each only when you set
  it up: the webhook you set, which carries the state and never the session's content;
  the Web page pane, which loads the address you type into it; and a pane of your own,
  which can ask the network addresses you accepted when you installed it.
- **It never** sends input to Claude, runs `claude`, or reads your credentials. The one
  exception is yours to turn on: the hook can carry the open to-dos of the previous
  session into a new one ([the hook](10-start.md#the-hook-optional)).

`ccvista audit` prints the same list with the real paths on your machine.
