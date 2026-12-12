# ccboard

A desktop monitor for Claude Code sessions. Many live panes at once, like a control
room: commands, file changes, messages, to-dos, tests, cost, questions and findings,
with a state strip that says from across the room whether Claude is working or
waiting for you. It reads the session log Claude Code already writes and never sends
anything back. Built with Rust and Tauri; the same board also opens in a browser tab.

Status: in development and open to testers, macOS first. There is no installer yet: you
build the app from source, which takes a few commands (below).

## Getting started (macOS)

You need the Xcode command line tools, Rust, and Node 22 with pnpm 9. If you do not have
them yet:

```
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then Node 22 from [nodejs.org](https://nodejs.org) (or `nvm install 22`), and pnpm 9 with:

```
corepack enable && corepack prepare pnpm@9 --activate
```

1. **Get the code and build the app.** The first build takes several minutes.
   ```
   git clone https://github.com/faburry23/ccboard
   cd ccboard
   pnpm -C app install
   make build
   ```
2. **Copy the app to Applications and open it.**
   ```
   cp -R target/release/bundle/macos/ccboard.app /Applications/
   open /Applications/ccboard.app
   ```
   ccboard lives in the menu bar (the small icon at the top right); closing its window
   keeps it running there, and the icon brings the window back. macOS may ask once whether
   ccboard may read your Desktop, Documents or Downloads: it reads the project folder
   Claude Code works in, to show its files and git state.
3. **Optional: Help → Install hook…** With the hook, a new session shows on the board at
   once, and the open to-dos of a session can be carried into the next one after `/clear`.
   Without it, ccboard finds the newest session by itself a second or two later. It shows
   the one change it makes to Claude Code's `~/.claude/settings.json` and asks first;
   **Help → Remove hook…** takes it out again.
4. **Start `claude` in a project.** The strip says whether Claude is working or waiting for
   you, and the panes fill.

On the board: `h` opens Home (every session at a glance), `Ctrl+p` the pane menu (add,
change, move, close panes; layouts), `z` zooms the focused pane, `,` opens the settings
(keys included), `s` the past sessions, `e` export, `?` the help.

### Updating

Quit ccboard from its menu bar icon, then:

```
git pull
pnpm -C app install
make build
rm -rf /Applications/ccboard.app
cp -R target/release/bundle/macos/ccboard.app /Applications/
```

The hook, your settings and layouts stay as they were.

## For testers

Thank you for trying it. Use it as you normally use Claude Code: a few hours of ordinary
work tell more than an hour of poking, but please poke too. Worth a look: Home (`h`), a
second window (⌘N), another session in one pane (`Ctrl+p` → Show another session here…),
replaying a past session (`s`), the risk rules (`,` → Advanced), and the help (`?`).

**Reporting.** Open an [issue](https://github.com/faburry23/ccboard/issues) with what you
did, what you expected and what happened, and:

- a screenshot, when it is something you can see;
- the commit you built (`git rev-parse --short HEAD`) and your macOS version;
- the debug logs: turn them on with **Help → Debug log (from the next start)** and answer **Restart now**, make the
  problem happen again, then **Help → Save debug logs…** and attach the zip.

The debug logs hold ids, file paths, counts and error messages, never what you or Claude
wrote. The paths do show your user name and your project folders' names: if those are
private, say so in the issue instead of attaching the zip, and we will find another way.

A freeze, a pane that stays empty while Claude works, a wrong state in the strip, a
notification that did not arrive, a key that did nothing: all worth an issue. So is
anything you expected to find and did not.

**Known limits.** macOS is the only system tested by hand; the Linux and Windows builds
are made by CI and untested. English only for now.

**Removing ccboard.** Help → Remove hook… (if you installed it), quit from the menu bar
icon, then delete `/Applications/ccboard.app` and the data folder
`~/Library/Application Support/ccboard` (your archive of sessions, settings and notes).

## Without the desktop app

The board also opens in a browser tab, served by the `ccboard` command, which carries the
board inside it (so the board is built first):

```
pnpm -C app install && pnpm -C app build
cargo install --path crates/cli
ccboard init     # optional: the same hook as the app's Help → Install hook…
ccboard serve    # in your project folder; open the address it prints
```

`ccboard serve` follows that folder's session. Use one hook, the app's or the command's:
the app offers **Update hook…** when the registered hook points to another copy.

## Opening a downloaded build

For when packages are published on the
[releases](https://github.com/faburry23/ccboard/releases) page. They are not signed yet,
so each system objects once:

- **macOS** 10.15 or newer: drag `ccboard.app` to `/Applications`, right-click it,
  **Open**, then **Open** in the dialog. If macOS only offers "Move to Trash": **System
  Settings → Privacy & Security**, scroll down, **Open Anyway**, then open the app again. If the app later says
  the command inside it "cannot be opened because the developer cannot be verified":
  `xattr -dr com.apple.quarantine /Applications/ccboard.app`, once.
- **Linux**: `chmod +x ccboard_*.AppImage` and run it, or `sudo apt install ./ccboard_*.deb`.
  It needs WebKitGTK 4.1 and libayatana-appindicator, which the `.deb` pulls in.
- **Windows**: SmartScreen says the publisher is unknown: **More info → Run anyway**. The
  installer fetches WebView2 when the machine does not have it.

## More

- `ccboard --help` lists every command: status, search (`grep`), statistics, export,
  read-only SQL (`query`), cleaning the archive, your own panes (`panes`).
- [docs/SECURITY.md](docs/SECURITY.md): everything ccboard reads, writes, deletes and
  listens on, and what it never does. `ccboard audit` prints it with your real paths.
- [docs/USER_PANES.md](docs/USER_PANES.md): write your own pane.
- The debug log from a terminal: start ccboard with `CCBOARD_DEBUG=1` in the environment;
  the files are in `debug-logs` in its data folder (`~/Library/Application
  Support/ccboard` on macOS).
