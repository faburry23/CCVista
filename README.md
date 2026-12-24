# CCVista

A desktop monitor for Claude Code sessions. Many live panes at once, like a control
room: commands, file changes, messages, to-dos, tests, cost, questions and findings,
with a state strip that says from across the room whether Claude is working or
waiting for you. It reads the session log Claude Code already writes, and it does not
control Claude Code: it never runs `claude` and never types into a session (the one
exception, off unless you say yes, is under "What it does on your machine"). Built with
Rust and Tauri; the same board also opens in a browser tab.

It was called `ccboard` until 0.2.0-rc.2, and is not the other project of that name.
[Coming from ccboard](docs/help/90-troubleshooting.md#coming-from-ccboard) says what
moves by itself.

Status: a pre-release, 0.2.0-rc.2, for testers. The packages are on the
[releases](https://github.com/faburry23/ccvista/releases) page. Only the macOS build for
Apple silicon was tested by hand. The Linux and Windows packages are built by CI and
untested. There is no package for Intel Macs: build from source. None of the packages is
signed, so each system objects once: see
[Opening a downloaded build](#opening-a-downloaded-build).

<!-- A screenshot of the board goes here once there is one. -->

## What it does on your machine

- **It reads** Claude Code's session logs under `~/.claude/projects` and its live status
  files under `~/.claude/sessions`. It reads your project folder for the git state and,
  while a files pane is open, for the file you select.
- **It keeps its own copy of every session it follows.** Recording is on by default. The
  copies and a search index are in CCVista's data folder (`~/Library/Application
  Support/ccvista` on macOS; Help → Open data folder shows it on any system). They hold
  what the logs hold: prompts, answers, commands and their output. Copies are kept for 90
  days or until they pass 2,000 MB together, whichever comes first; both limits are in
  the settings. To turn recording off: the settings (`,`) → Recording, or Recording in the
  menu bar icon's menu. What was already copied stays until you delete it in the sessions
  screen (`s`).
- **It listens** on `127.0.0.1` only, on a random port, behind a token that changes at
  each start. Whoever has the token has CCVista's own data: reading sessions, deleting
  archived ones, changing settings.
- **It sends nothing by itself.** There are no accounts, no telemetry and no update
  check. Four things reach the network, each only when you set it up:
  - a webhook address you put in the settings gets the state ("needs approval"), never
    the session's content;
  - a pane of your own that you install can ask the network origins you accepted at
    install;
  - the Web page pane loads the address you type into it;
  - `ccvista serve --tailscale` puts the board on your own tailnet.
- **Outside its data folder it writes** only this: the window's position and the web
  view's cache, in the system's own folders for the app; the files you ask for (an
  export, the debug logs as a zip); the login item, while Launch at login is on (off
  unless you turn it on); and Claude Code's `~/.claude/settings.json`, only when you say
  yes to Help → Install hook… or Help → Turn on Claude Code's to-do tools…, after it
  shows the change. It never writes to Claude Code's logs.
- **The one thing it can put into a session** is the to-do carry-over. When you install
  the hook, a second question asks whether to carry open to-dos into a new session. If
  you say yes, then at a session's start or after `/clear` the hook prints the previous
  session's open to-dos in that folder, with one line asking Claude to recreate them,
  and Claude Code adds that text to Claude's context. Say no and CCVista hands Claude
  nothing.

[docs/SECURITY.md](docs/SECURITY.md) has the whole list, path by path; `ccvista audit`
prints it with the real paths on your machine.

## Getting started

1. **Get the app.** Download the package for your system and open it
   ([Opening a downloaded build](#opening-a-downloaded-build)), or
   [build it from source](#building-from-source-macos).
2. **Open it.** CCVista lives in the menu bar (the small icon at the top right); closing
   its window keeps it running there, and the icon brings the window back. macOS may ask
   once whether CCVista may read your Desktop, Documents or Downloads: it reads the
   project folder Claude Code works in, to show its files and git state.
3. **Optional: Help → Install hook…** With the hook, a new session shows on the board at
   once, and the open to-dos of a session can be carried into the next one after `/clear`.
   Without it, CCVista finds the newest session by itself a second or two later. It shows
   the one change it makes to Claude Code's `~/.claude/settings.json` and asks first;
   **Help → Remove hook…** takes it out again.
4. **Start `claude` in a project.** The strip says whether Claude is working or waiting for
   you, and the panes fill.

On the board: `h` opens Home (every session at a glance), `Ctrl+p` the pane menu (add,
change, move, close panes; layouts), `z` zooms the focused pane, `,` opens the settings
(keys included), `s` the past sessions, `e` export, `?` the help.

## Opening a downloaded build

The packages on the [releases](https://github.com/faburry23/ccvista/releases) page are
built from the tag by [the release workflow](.github/workflows/release.yml), on GitHub's
machines. They are not signed: there is no paid developer certificate yet. If you would
rather not run an unsigned build, build from source.

0.2.0-rc.1 has no checksums; the releases after it carry `SHA256SUMS.txt`. To check a
download, get `SHA256SUMS.txt` from the same release, put it beside the file and run
`shasum -a 256 --ignore-missing -c SHA256SUMS.txt` (Linux: `sha256sum --ignore-missing -c
SHA256SUMS.txt`; Windows PowerShell: `Get-FileHash <file> -Algorithm SHA256`, and compare
with the file's line). `OK` means the file is complete and unchanged. The sums are not a
signature: they come from the same page as the files.

- **macOS, Apple silicon** (`CCVista_0.2.0_aarch64.dmg`; macOS 10.15 or newer). Open the
  `.dmg` and drag CCVista to Applications. Opening it then says:

  > "CCVista.app" is damaged and can't be opened. You should move it to the Trash.

  It is not damaged. macOS says this about a downloaded app that has no Apple developer
  signature. Take the download mark off it in Terminal, once, then open it:
  ```
  xattr -dr com.apple.quarantine /Applications/CCVista.app
  open /Applications/CCVista.app
  ```
- **Windows** (`CCVista_0.2.0_x64_en-US.msi`; untested). SmartScreen says the publisher is
  unknown: **More info → Run anyway**. The installer fetches Microsoft's WebView2 when the
  machine does not have it.
- **Linux** (`CCVista_0.2.0_amd64.AppImage`, `CCVista_0.2.0_amd64.deb`; untested).
  `chmod +x CCVista_*.AppImage` and run it, or `sudo apt install ./CCVista_*.deb`. It
  needs WebKitGTK 4.1 and libayatana-appindicator.

## Building from source (macOS)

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
   git clone https://github.com/faburry23/ccvista
   cd ccvista
   pnpm -C app install
   make build
   ```
2. **Copy the app to Applications and open it.**
   ```
   cp -R target/release/bundle/macos/CCVista.app /Applications/
   open /Applications/CCVista.app
   ```

### Updating a build from source

Quit CCVista from its menu bar icon, then:

```
git pull
pnpm -C app install
make build
rm -rf /Applications/CCVista.app
cp -R target/release/bundle/macos/CCVista.app /Applications/
```

The hook, your settings and layouts stay as they were.

## For testers

Thank you for trying it. Use it as you normally use Claude Code: a few hours of ordinary
work tell more than an hour of poking, but please poke too. Worth a look: Home (`h`), a
second window (⌘N), another session in one pane (`Ctrl+p` → Show another session here…),
replaying a past session (`s`), the risk rules (`,` → Advanced), and the help (`?`).

**Reporting.** Open an [issue](https://github.com/faburry23/ccvista/issues) with what you
did, what you expected and what happened, and:

- a screenshot, when it is something you can see;
- the version and your system. The version is in CCVista → About CCVista on macOS, or
  from `/Applications/CCVista.app/Contents/MacOS/ccvista --version`. The pre-release calls
  itself 0.2.0, so name the file you downloaded too. If you built from source, the commit
  (`git rev-parse --short HEAD`);
- the debug logs: turn them on with **Help → Debug log (from the next start)** and answer **Restart now**, make the
  problem happen again, then **Help → Save debug logs…** and attach the zip.

The debug logs hold ids, file paths, counts and error messages, never what you or Claude
wrote. The paths do show your user name and your project folders' names: if those are
private, say so in the issue instead of attaching the zip, and we will find another way.

A freeze, a pane that stays empty while Claude works, a wrong state in the strip, a
notification that did not arrive, a key that did nothing: all worth an issue. So is
anything you expected to find and did not.

**Known limits.** macOS on Apple silicon is the only system tested by hand. English only
for now. The known issues of this pre-release are in its
[release notes](docs/release-notes/0.2.0-rc.1.md).

**Removing CCVista.** Help → Remove hook… (if you installed it), turn Launch at login
off (if you turned it on), quit from the menu bar icon, then delete `/Applications/CCVista.app` and the data folder
`~/Library/Application Support/ccvista` (your archive of sessions, settings and notes).
What the system kept for the app goes with two more folders:
`~/Library/Application Support/com.felipeburry.ccvista` (the window's position) and
`~/Library/WebKit/com.felipeburry.ccvista` (the web view's cache).

## Without the desktop app

The board also opens in a browser tab, served by the `ccvista` command, which carries the
board inside it (so the board is built first):

```
pnpm -C app install && pnpm -C app build
cargo install --path crates/cli
ccvista init     # optional: the same hook as the app's Help → Install hook…
ccvista serve    # in your project folder; open the address it prints
```

`ccvista serve` follows that folder's session. Use one hook, the app's or the command's:
the app offers **Update hook…** when the registered hook points to another copy.

With the app and `ccvista serve` running on the same data folder, the one started first
records, applies the retention, deletes sessions and posts to the webhook; the other
shows the sessions and takes over when the first quits. A session open only in the
second one's board is not recorded while the first runs.

The server answers only requests that name this machine (`127.0.0.1`, `localhost`,
`[::1]`, at any port). Behind a reverse proxy or a tunnel of your own, or from a
container, add the name it is asked under: `ccvista serve --allow-host NAME` (or
`NAME:PORT`).

## More

- `ccvista --help` lists every user command: status, search (`grep`), statistics, export,
  read-only SQL (`query`), cleaning the archive, your own panes (`panes`). (`hook`, which
  Claude Code runs, and `measure`, a developer's tool, work and are not listed.)
- [docs/SECURITY.md](docs/SECURITY.md): everything CCVista reads, writes, deletes and
  listens on, and what it never does. `ccvista audit` prints it with your real paths.
- [docs/USER_PANES.md](docs/USER_PANES.md): write your own pane.
- The debug log from a terminal: start CCVista with `CCVISTA_DEBUG=1` in the environment;
  the files are in `debug-logs` in its data folder (`~/Library/Application
  Support/ccvista` on macOS).
- User panes and the Web page pane are experimental: they may change or go, and they are
  the parts that reach outside CCVista. Install only a pane whose files you have read.
- Licence: MIT, see [LICENSE](LICENSE).
- A security problem: report it privately, through the repository's Security tab →
  Report a vulnerability, not in a public issue.
