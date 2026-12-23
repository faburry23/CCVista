> A read-through of 2026-12-23 for what is likely wrong on Windows and Linux, at `dev` 3911d77. Everything was read, nothing run on those systems. A record and a checklist, never a status.

# ccboard on Windows and Linux: a read-through for platform assumptions

Read on 2026-12-23 at `dev` = 3911d77. **Everything here was read, not run**: no Windows or
Linux build was opened, no source file was changed. Library facts marked "source" were read
in the crate versions `Cargo.lock` names (muda 0.22.1, tray-icon 0.27.0, sysinfo 0.37.2,
wry 0.58.2, tauri 2.13.0, directories 6.0.0, tauri-plugin-autostart 2.7.0). What Claude Code
itself does on Windows (which shell runs hooks, tool names, how it spells paths) cannot be
established from this repository: those are written as checks, never as facts.

Confidence words: **certain** = follows from the code alone; **likely** = follows from the
code plus a platform behaviour I know but did not run; **check** = could go either way.

## The most important single question: will the Windows app be refused by the origin/Host check?

**No (read, not run; certain from the code).** The window never loads a Tauri page:
`tauri.conf.json` has `"windows": []`, and `app/src-tauri/src/windows.rs:92-100` builds every
window with `WebviewUrl::External("http://127.0.0.1:<port>/?token=…")`
(`app/src-tauri/src/lib.rs:28-30`). So the page's origin is `http://127.0.0.1:<port>` on
every system; `http://tauri.localhost` (Windows) and `tauri://localhost` (macOS) are never
sent. The board builds its WebSocket address from `location.host`
(`app/src/transport/ws.ts:257-260`), so `Origin` = `http://127.0.0.1:<port>` and `Host` =
`127.0.0.1:<port>`: `origin_ok` (`crates/serve/src/access.rs:17-30`, netloc equals Host) and
`host_ok` (`access.rs:37-56`, `127.0.0.1` + the server's port) both pass. The gate in front of every request (`crates/serve/src/routes.rs:96-131`, read whole) checks only `host_ok` and `refuse` (proxy login headers, which a local webview does not send); the WebSocket upgrade (`routes.rs:321-326`) checks only `origin_ok`. No other header is looked at. SPEC 4.1 says the same design (one server on `127.0.0.1`, the window opened on that URL, no Tauri IPC). The check to do on
the machine anyway is step 1 of the walk-through: the board shows sessions, not "not connected".
The one thing that could still interfere is a system proxy that does not bypass loopback
(Linux with `http_proxy` set and no `no_proxy`): check.

---

## 1. The ten things most likely to be broken on Windows

1. **W1. Menu accelerators take the board's Ctrl chords** (likely). `menu.rs` builds
   predefined items with no accelerator given, so muda's defaults apply (source,
   `muda-0.22.1/src/items/predefined.rs:635-685`): Redo = `CmdOrCtrl+Y`, Close Window =
   `CmdOrCtrl+W`, Minimize = `CmdOrCtrl+M`, Quit = `CmdOrCtrl+Q`; and New Window is given
   `CmdOrCtrl+N` explicitly. On macOS these are Cmd chords; on Windows and Linux they are
   Ctrl chords, the same space as the board's `Ctrl+w` (close pane), `Ctrl+y` (copy board),
   `Ctrl+n` (notes: new entry) (`app/src/lib/keys.ts`). If the menu wins, `Ctrl+w` hides the
   window to the tray instead of closing a pane, `Ctrl+q` quits, `Ctrl+m` minimizes.
2. **W2. A console window flashes each time the app runs `git`** (likely). The app is a
   GUI-subsystem program (`app/src-tauri/src/main.rs:2`) and spawns console programs with no
   `CREATE_NO_WINDOW`: `crates/core/src/state/git.rs:98` (every git refresh),
   the Files pane's list through the same builder (`git.rs:163`), `crates/core/src/export/redact.rs:1091`
   (`hostname`, at export). No `creation_flags` anywhere in the repository (grep: 0 hits).
3. **W3. The hook command line** (check; likely broken for a path without spaces under Git
   Bash). `crates/core/src/hook_setup.rs:32-40`: on Windows a path with a space is put in
   double quotes, a path without one is written bare: `C:\dev\ccboard\ccboard.exe hook`. If
   Claude Code runs hooks through Git Bash, bare backslashes are eaten (`C:devccboard…`); if
   through PowerShell, the quoted form `"C:\Program Files\ccboard\ccboard.exe" hook` is a
   parse error (needs `&`). The MSI's default folder has a space, so that case is quoted: fine
   in bash and cmd, not in PowerShell. The only quoting test is Unix-only
   (`crates/core/tests/hook_setup.rs:149`).
4. **W4. AltGr: `[` and `]` (previous/next turn) do nothing on layouts that type them with
   AltGr** (likely; Spanish, German, French…). `app/src/lib/keys.ts:469` lets a printable
   key with Alt alone be its character (the macOS Option case), but requires `!e.ctrlKey`;
   Windows reports AltGr as Ctrl+Alt, so the name becomes `Ctrl+Alt+[` and matches nothing.
   Typing in fields is not harmed (`Shell.tsx:191-197` finds no action for it).
5. **W5. Shell commands: only the tool named `Bash` counts, the rules are POSIX only**
   (certain for the code; the effect depends on Claude Code). Commands, risk, secrets, test
   runs, files touched all test `c.name == "Bash"` (`state/calls.rs:153`,
   `watch/secrets.rs:148`, `state/tests.rs:77`, `state/files.rs:116`, `follower.rs:429`,
   …). A call from any other shell tool (a PowerShell tool) is not a command to ccboard. There
   is no rule for `Remove-Item -Recurse -Force`, `del /s /q`, `rd /s /q`, `iwr … | iex`,
   `format` (grep of `crates/core/src/watch`: 0 hits). Under Git Bash the tokenizer is right,
   but paths are not: `rm -rf C:/Users/me` or `"C:\Users\me"` does not start with `/` or `~`,
   so `Simple::path` (`risk.rs:164-172`) joins it to the cwd and `outside` (`:288-292`) returns "cannot say": read as inside the project:
   **not flagged**; and `rm -rf /c/Users/me/proj/build` starts with `/`, is never under the
   cwd `C:/Users/me/proj`: **flagged as outside the project** (false alarm). `~` is expanded
   from `$HOME` only (`risk.rs:278`), unset on Windows outside Git Bash.
6. **W6. One folder, several spellings** (check). Paths are compared as text after `slash()`
   only (`crates/core/src/paths.rs:108-118`): `locator.rs:331,402,463` compare a pointer's or
   a log's `cwd` with the followed folder case-sensitively. `c:\Users\me\p` (VS Code's
   terminal lower-cases the drive) vs `C:\Users\me\p`, `/c/Users/me/p` (Git Bash), a mapped
   drive that `canonical()` (`paths.rs:124-135`, `locator.rs:161`) turns into `//server/share`:
   each is a different text, so `ccboard serve` in a folder may find no session, the Files/Git
   panes may show "outside the project", "touched" marks may miss. The desktop app follows
   "any" and is less exposed.
7. **W7. An anonymized export can keep the user's name** (likely). `export/redact.rs:1087-1090`
   takes home from `HOME`, else `USERPROFILE` (`C:\Users\ana`); `anonymize` (`:1311-1356`)
   replaces that exact text and `/(Users|home)/<user>`. Not replaced: `C:/Users/ana` (the
   form the core itself sends, `adapter/claude/mod.rs:187`), `C:\\Users\\ana` (inside JSON),
   `c:\users\ana`, and for a name under 5 letters nothing else catches it (`:1349`). If the
   app was started from Git Bash, `HOME` is `/c/Users/ana` and the `C:\` form is missed too.
8. **W8. "Copy resume command" is a POSIX line** (certain). `app/src/lib/resume.ts:11-14`
   gives `cd 'C:/Users/me/p' && claude --resume <id>`: wrong in cmd (single quotes are not
   quotes), a parse error in Windows PowerShell 5.1 (`&&`); right in Git Bash and PowerShell 7.
9. **W9. Nothing stops a ccboard process cleanly from outside** (certain). `ccboard ps --kill`
   sends `Signal::Term` (`crates/cli/src/ps.rs:142`); sysinfo on Windows has only
   `taskkill /F` (source, `sysinfo-0.37.2/src/windows/process.rs:365-374`), so at best the 5 s wait
   passes and the hard kill follows (at worst the first call already is one): `server.json` stays, `windows.open` is not saved. The
   app watches no stop request on Windows (`app/src-tauri/src/lib.rs:91` is `cfg(unix)`); a
   logoff or shutdown is the common case. Related: `ccboard pane dev` opens the page with
   `xdg-open` on Windows (`crates/cli/src/panes.rs:108-113`): it never opens (silently).
10. **W10. Where the data is, and who can read it** (certain for the code). The data folder is
    `%APPDATA%\ccboard\data` (Roaming: source, `directories-6.0.0/src/win.rs:12,77`; the
    archive and SQLite database roam with a domain profile). README and the help name only
    the macOS path (README.md:26, 187-190, 217; `docs/help/90-troubleshooting.md:68`). The
    0700/0600 work is `cfg(unix)` (`paths.rs:73`, `archive.rs:468,482,522`,
    `serve/src/lib.rs:294-303`): on Windows files get the folder's inherited ACL (fine in
    `%APPDATA%`, **not** fine in the `%TEMP%\ccboard-<user>` fallback or a `CCBOARD_DIR`
    elsewhere). Uninstalling removes none of the app's data (nothing in the repository asks it to). Expected
    leftovers, from memory of Tauri's defaults and **not read in source (check)**: the data
    folder, `%APPDATA%\com.felipeburry.ccboard` (window state) and
    `%LOCALAPPDATA%\com.felipeburry.ccboard\EBWebView` (WebView2's profile: the Web page pane's
    cookies). None is documented.

## 2. The ten things most likely to be broken on Linux

1. **L1. From the AppImage, Install hook… writes a path that dies when the app quits**
   (likely). `menu.rs:402-410` takes `ccboard` from next to `current_exe()`; inside an
   AppImage that is `/tmp/.mount_ccboar…/usr/bin/ccboard`, a new folder at every start.
   `hook_menu.rs:105-115` refuses only macOS App Translocation; the "not in Applications"
   warning is macOS-only (`:236`). Effect: the hook works until quit, then Claude Code runs a
   missing program at every event, and each start says "Update hook…" (`moved()`, `:57-60`).
2. **L2. The menu: Quit, Close Window, Minimize, Maximize, Fullscreen are "GTK 3:
   Unsupported"** (source, muda predefined.rs doc comments; Tauri builds muda with `gtk3`).
   So Quit exists only in the tray menu. (On Windows only Window → Fullscreen is listed as unsupported: a dead item there.) And the Ctrl accelerators of W1 (`Ctrl+N`, maybe
   `Ctrl+Y/W/Q`) apply here too (check which fire).
3. **L3. No tray, no way back** (likely on stock GNOME). Closing the last window hides it
   (`lib.rs:128-137`); the tray needs an AppIndicator host, which GNOME has only with an
   extension. Then the app is running, invisible, and cannot be quit from its own UI (L2).
   Starting it again does show the window (single instance, `lib.rs:113-115`). If the
   AppIndicator library is missing at run time, `tray::create(...)?` (`lib.rs:79`) fails the
   whole start. Also: a left click on the tray icon does nothing and there is no tooltip on
   Linux (source, tray-icon lib.rs:226,233,442,774): only the menu's "Open board".
4. **L4. The Web page pane's native webview** (check; the weakest Tauri area on Linux).
   `shell.rs:255-262` uses `Window::add_child` (the `unstable` feature) with a position and
   size inside a window that already has the board's webview. On GTK child webviews have had
   wrong positions/sizes and stacking, worse on Wayland.
5. **L5. Copy** (check). The only copy path is `navigator.clipboard.writeText`
   (`app/src/lib/notice.ts:38-50`), and `windows::build` does not call
   `enable_clipboard_access()`, which is what turns on WebKitGTK's
   `javascript-can-access-clipboard` (source, `wry-0.58.2/src/webkitgtk/mod.rs:450-452`). A
   key press is a user action and may pass; a copy started from the menu bar (View → Copy
   board as text, sent as a `location.hash` change by `tray::show`) has none: "not copied".
6. **L6. Fixed keys the desktop takes first** (likely on GNOME, KDE differs).
   `Ctrl+Alt+arrows` (resize pane) and `Alt+arrows` (focus) are `fixed: true`
   (`keys.ts`, cannot be rebound). GNOME uses `Ctrl+Alt+←/→` (older: `↑/↓`) for workspaces;
   the board never sees them.
7. **L7. WebKitGTK itself** (check). The packages are built on ubuntu-22.04
   (`release.yml:43`): the `.deb` needs `libwebkit2gtk-4.1-0` (Ubuntu 22.04+, Debian 12+),
   the AppImage carries 22.04's libraries onto newer systems (blank or crashing window on
   Wayland with Nvidia is the known failure; `WEBKIT_DISABLE_DMABUF_RENDERER=1` is the
   known workaround). The board's own CSS/JS is conservative (section 5); `color-mix()`
   (`shell.css:1022,1034,1216,1486`, no fallback) needs a WebKitGTK of 2023 or later (2.40, from memory: check).
8. **L8. Wayland** (check). Window positions cannot be restored (the window-state plugin can
   only restore size there); `set_focus()` after `show()` (`tray.rs` `show`, `windows.rs:126`)
   may not raise the window; `board_in_front` (`shell.rs:36-43`) trusts `is_focused()`, and
   if that is wrong a notification is shown while the board is in front, or never.
9. **L9. Notifications** (check). Needs a notification daemon; the sound setting does nothing
   (`shell.rs:54-55`: "the notification server decides", documented in help 50); a click on
   one does nothing (the code comment says macOS only). Under the AppImage the icon/app name
   may be generic.
10. **L10. The data folder and the command** (certain for the code). Data is
    `~/.local/share/ccboard` (or `$XDG_DATA_HOME/ccboard`; `directories`), window state
    probably under `~/.config/com.felipeburry.ccboard` (from memory: check): neither is in
    README or the help. The `.deb`
    installs the sidecar as `/usr/bin/ccboard` (so the command is on PATH, and the hook path
    is stable: good); the AppImage gives no command at all, and README does not say so.

---

## 3. The full ranked list

Ranked by (chance it is wrong) × (how much a user loses). W = Windows, L = Linux, B = both.
Items already detailed above are one line here.

### A. Breaks a main path

| # | Where | What happens (read, not run) | Sure? | The check |
|---|---|---|---|---|
| W1/L2 | `app/src-tauri/src/menu.rs` (New Window `CmdOrCtrl+N`; predefined close_window, redo, minimize, quit) | Ctrl+W/Y/N/Q/M are menu accelerators | likely (W), check (L) | Two panes on the board; press Ctrl+w. Right: a pane closes. Wrong: the window disappears. Then Ctrl+y (right: "board copied"), Ctrl+n in a Notes pane (right: a new entry, no new window), Ctrl+q and Ctrl+m (right: nothing). |
| W2 | `state/git.rs:98,163`, `export/redact.rs:1091` | console window flashes | likely | Open a session whose folder is a git repository with a Git pane on the board; watch for 30 s; then export anonymized. Right: no black window ever appears. |
| W3 | `hook_setup.rs:32-40`; `init.rs:26-31`; `menu.rs:402-410` | hook line wrong for the shell Claude Code uses | check | Help → Install hook…; read the command in the dialog and in `%USERPROFILE%\.claude\settings.json`; start `claude`; right: within a second the board shows the session as live and `%APPDATA%\ccboard\data\sessions\<id>.json` exists; Claude Code prints no hook error. Repeat with `ccboard.exe init` copied to a folder **without** spaces (`C:\tools\ccboard.exe`). |
| L1 | `hook_menu.rs:105-115,236`; `menu.rs:402-410` | AppImage hook path is the mount folder | likely | Run the AppImage, Help → Install hook…: read the path. Right: not under `/tmp/.mount_`. Quit, start `claude`: right: no "command not found" hook error. |
| L3 | `lib.rs:79,128-137`; `tray.rs` | no tray on GNOME: hidden app, no Quit | likely | On stock GNOME: close the window. Right: some way to see and quit the app. Then `ccboard-app` again: the window returns. On a system without `libayatana-appindicator3`: does the app start at all? |
| W4 | `app/src/lib/keys.ts:469` | AltGr characters are not keys | likely | Spanish (or German) layout: press `[` and `]` on the board. Right: the selected turn moves. Also type `@`, `[`, `{` in the filter box (`/`): right: they are typed. |
| W5 | `c.name == "Bash"` sites; `watch/risk.rs:164-300`; `watch/shell.rs` | commands of other shell tools unseen; drive-letter paths misjudged | certain (code) / check (effect) | In a real session ask Claude to run a harmless PowerShell command and a Bash one: do both appear in Commands? Ask it to run `rm -rf C:/Users/<you>/ccboard-test-dir` (a made-up empty folder): right: a risk finding. `rm -rf /c/Users/<you>/<project>/tmp-x`: right: no "outside the project". |
| W6 | `locator.rs:161,327-332,398-402,449-465`; `paths.rs:108-135`; `state/turns.rs:224-240` (`normalize`: a `C:/…` path is not "absolute" for `..`) | spellings of one folder do not match | check | `ccboard serve` inside a project from cmd, from Git Bash and from VS Code's terminal: each must find the running session. Files pane: "touched" marks on files Claude edited; Git pane lists dirty files with project-relative names. Repeat on a mapped drive and under `\\wsl$`. |
| L4 | `shell.rs:236-262` | web page pane misplaced or over everything | check | Add a Web page pane, load a site, resize the pane, zoom another pane, open Settings: right: the page stays inside its pane and hides when covered. X11 and Wayland. Same check on Windows (WebView2), where it is less risky. |
| L5/B | `lib/notice.ts:38-50`; `windows.rs:92-100` | copy refused | check | Press `y` on an entry, paste in a text editor. Then View → Copy board as text from the menu bar, paste. Right: both paste; wrong: "not copied". Do it on Windows too (the key press is expected to work; the menu-bar copy is unknown there as well). |

### B. Wrong, with a way round

| # | Where | What happens | Sure? | The check |
|---|---|---|---|---|
| W7 | `export/redact.rs:1087-1090,1311-1356` | name left in an anonymized export | likely | Export a session anonymized (md, html, jsonl); search the files for your Windows user name and `Users`. Right: no hit. |
| W8 | `app/src/lib/resume.ts:11-14` | resume line fails in cmd / PS 5.1 | certain | Home → an ended session → Copy resume command; paste in cmd, Windows PowerShell, PowerShell 7, Git Bash. |
| W9 | `cli/src/ps.rs:140-166`; `serve/src/lib.rs:117-172`; `lib.rs:91` | hard kill only | certain | `ccboard serve` in one terminal, `ccboard ps --kill` in another: time it (5 s?), then look for `server.json` in the data folder (right: gone). Log off Windows with the app open, log on, start it with the debug log on: is the last run reported as "ended without quitting", are the extra windows back? |
| W11 | `follow/watch.rs` (notify's ReadDirectoryChangesW), `paths.rs:253-270` (mtime) | NTFS updates a file's size/mtime in the directory lazily while a writer keeps it open: change events and "recent" judgments can lag until the writer flushes or closes | check (low: the hub ticks at least once a second whatever the watcher says, `protocol/hub.rs:671-678`, so the worst case from a silent watcher is about 1 s; a stale size or mtime is the part that could cost more) | Watch a long Claude answer with tool calls: do entries arrive as they happen (under 2 s) or in bursts? Strip state changes on time? |
| W12 | `Shell.tsx:606-640`; fixed `Alt+arrows` in `keys.ts` | WebView2's own keys: Alt+← / Alt+→ are history back/forward, Ctrl+P print, Ctrl+F find, Ctrl+G, F5/Ctrl+R reload, Ctrl+wheel zoom. The board calls `preventDefault` only when it acts; `Alt+←` with nothing on the left, or behind a screen (`covered`, returns without it), may go "back" through the hash changes the menu made | check | With one pane, press Alt+← several times after using a menu item (Settings…). Right: nothing. Press Ctrl+p (right: the pane menu, no print dialog), F5 and Ctrl+r (right: board still connected afterwards: the token must survive a reload), Ctrl+= twice (right: text 110 %, 120 %, not doubled by the webview's own zoom). |
| L6 | `keys.ts` fixed chords | desktop takes Ctrl+Alt+arrows | likely (GNOME) | Press Ctrl+Alt+→ with two panes: right: the pane widens. |
| B13 | `crates/cli/src/init.rs:103-123`; `hook_menu.rs:72-84` | `settings.json` saved with a UTF-8 BOM (Windows editors, PowerShell 5 `Out-File`) is "not valid JSON": the hook is refused (safe, but stuck). CRLF inside is fine (serde); the rewrite is LF with 2-space pretty print: the user's formatting goes | likely (BOM) | Save `settings.json` from Notepad as "UTF-8 with BOM", then Help → Install hook…: read the message. |
| W14 | `tray.rs:17-27` (44 px PNGs), `tray.rs` click handler | tray icon drawn at 16 px from a 44 px image made for the macOS menu bar: may be unreadable or invisible on a dark/light taskbar; Windows hides new tray icons in the overflow, so "closed the window" looks like "quit" | check | Look at the icon in all five states on a dark and a light taskbar; left click (right: board shows), right click (menu). Close the window: is it clear the app still runs? |
| W15 | `shell.rs:44-55,68-84` | notifications: `Default` sound name, app identity from the installer | check | Trigger "your turn" with the board minimized: a toast titled ccboard, with sound; with `notify.sound` none: silent. Run uninstalled (`tauri dev`) is expected to show a wrong app name. |
| W16 | `diag.rs:286` (`ditto` only on macOS), `menu.rs:312-360` | Save debug logs… gives a folder, not a zip (documented in help 90) | certain, by design | Help → Save debug logs…: a folder appears with `debug-logs/`. |
| B17 | `panes/context/index.tsx:42`, `panes/recap/index.tsx:73`, `Screens.tsx:704` | home shown as `~` only for `/Users/…` and `/home/…` (Windows: full `C:/Users/…`); the Settings text says "Cmd+ and Cmd-" on every system; paths are shown with `/` on Windows | certain (cosmetic) | Look at Context and Recap panes; Settings → text size line. |
| W18 | `crates/core/src/panes.rs:407-419` | `same_file` is `false` off Unix: a hard link to `install.json` inside a pane's folder is not recognised as the record (case, 8.3 names, trailing dots and `::$DATA` are caught by `canonicalize` equality, I believe: check) | check (low) | Install a test pane, then ask `http://127.0.0.1:<port>/panes/<id>/INSTALL.JSON`, `/install.json.`, `/INSTAL~1.JSO`, `/install.json::$DATA` with the token: right: 404 each. |
| W31 | `store/archive.rs:876-893, 970-979, 985-996` | Deleting a session (Sessions screen, retention, `ccboard clean`) removes the index rows first, then the files with every error discarded (`let _ = remove_file`), and reports success. On Windows a `.jsonl` or `.meta.json` held by a program that does not share deletes (antivirus, an editor, a backup tool) stays on disk: **the session is gone from ccboard and its content is still in the archive folder**, with nothing said. The `.lock` file is deleted while this process holds it locked: relies on Windows 10's POSIX delete (Rust's `remove_file`); on an older system or a FAT/exFAT data folder it stays. | check (the code path is certain; how often a file is held is not) | Open an archived `<id>.jsonl` in a program that locks it (Word, or `powershell` holding a `[IO.File]::Open(path,'Open','Read','None')`), delete that session in the Sessions screen, then look in `archive\`: right: the user is told the file could not be removed. Also delete one normally and list the folder: nothing of that id left, the `.lock` too. |
| W19 | `panes.rs:325-326` | re-install = `remove_dir_all` then `rename`: fails on Windows if any file of the pane is open (an editor, antivirus) | check | Install a pane twice while its `index.html` is open in an editor. |
| W20 | WSL | Claude Code run inside WSL writes `~/.claude` in the Linux home with `/home/…` cwds and Linux pids: the Windows app sees none of it unless `CLAUDE_CONFIG_DIR=\\wsl$\…`, and then file events do not cross the 9P share (poll fallback only if `watch` fails, `watch.rs:36-40`), pids never match (`status.rs:320-327`), cwds never match Windows folders | certain (code) | If you use WSL: decide what is promised; with `CLAUDE_CONFIG_DIR` set to the WSL path, does a session show and update live? |
| L21 | `tray.rs` `set_tray` → `set_icon` | on AppIndicator every icon change writes a PNG to a temp folder; frequent state changes may flicker or leave files | check | Watch the tray during a busy session; `ls $XDG_RUNTIME_DIR/tray-icon` after an hour. |
| L22 | `export/redact.rs:1091` | `hostname` program missing (minimal installs): host not redacted, silently | check (low) | `which hostname`; export anonymized; search for the host name. |
| B23 | `tauri.conf.json` `"csp": null`, window on `http://127.0.0.1` | nothing platform-specific found; listed because WebView2 and WebKitGTK were never run against the server's own headers | check | Open the devtools-free app: every pane renders, fonts load (woff2 only, `vite.config.ts:8-24`), the Help screen's images show. |

### C. Guarantees whose only tests are Unix-only (nobody knows on Windows)

`grep -rn "cfg(unix)\|cfg(windows)\|cfg(target_os" crates app/src-tauri` = 73 lines. The
Windows side of each of these is untested:

| Tests (all `cfg(unix)`) | The guarantee | Windows behaviour nobody tests |
|---|---|---|
| `crates/core/tests/state/git.rs:186-406` (8 tests), `project.rs:254` | a git refresh runs no program the repository names (fsmonitor, hooks, filters, diff/textconv, pager, signature, lazy fetch) | The same `-c` overrides are passed (`git.rs:80-93`), but with Git for Windows: `core.hooksPath=/dev/null`, `core.fsmonitor=false` vs the built-in fsmonitor daemon, `.exe`/`.cmd` lookup, `sh` wrappers. **A security promise with no Windows evidence**: worth a planted-repository check by hand (walk-through W, step 9). |
| `store.rs:339`, `paths.rs:304`, `serve/tests/server.rs:715` | data folder 0700, files 0600 | no-op: inherited ACLs (W10) |
| `store.rs:1394,1435` | atomic write keeps a link and the mode, never follows a planted temp link | `settings.json` behind a symlink/junction; `rename` over a file another program holds without delete sharing (an editor, antivirus) fails: the error is reported and nothing is lost, but untested |
| `cli.rs:450,599`, `serve/tests/stop_signals.rs`, `slow_hub.rs` | clean stop on SIGTERM | none exists (W9); Ctrl+C in `serve` is watched only from the wait (`lib.rs:163-170`) |
| `cli.rs:1517` | `ps --kill` stops only ccboard's processes | runs, hard kill only |
| `cli.rs:501-599`, `serve/src/tailscale.rs:102-167` | `tailscale serve` child is asked to stop, then killed | Windows: killed at once (`tailscale.rs:118-121`); `tailscale.exe` lookup |
| `cli.rs:1186` | `init` changes nothing when settings cannot be read | uses Unix modes to make it unreadable; a locked file on Windows is the real case |
| `cli.rs:963`, `1679`, `1991` | hook without carry-over reads no log; import skips links; pane dev says what it allowed | untested, low risk |
| `hook_setup.rs:149` | shell characters are single-quoted and read back | Windows quoting has one test (`menu.rs` `the_hook_runs_the_command_next_to_the_app`), for spaces only (W3) |
| `hub_slow_*.rs`, `hub.rs:4997`, `project.rs:690`, `tray.rs:232` | a slow archive/git/pipe never blocks the hub or the tray | built on named pipes (`mkfifo`); the Windows equivalents (a file on a dead network share) untested |
| `project.rs:456,594,733` | symlinks out of the project / into `~/.ssh` are not previewed | Windows symlinks and junctions untested; the name rules run on every system |

Board tests that use macOS key names: `app/src/App.test.tsx:206,220,227,228,230` (the text-size test presses `=`, `-`, `0` with `metaKey` only: the Ctrl path that Windows and Linux use, `Shell.tsx:606`, has no test); `app/src/lib/keys.test.ts:57-58` (`Cmd+q`, `Cmd+w` as fixed keys: the list has `ctrl+q` but not `ctrl+w`, `alt+f4`), `:99,104` (`Cmd++`); `app/src/panes/notes/notes.test.tsx:173` (a comment only). None simulates AltGr
(`ctrlKey && altKey` with a printable key) or a Windows drive path in the Files/Diffs panes
beyond `editor.ts`'s own drive handling.

### D. Installers and release

| # | Where | What | Sure? | The check |
|---|---|---|---|---|
| W24 | `release.yml:45` (`msi` only), `tauri.conf.json` `downloadBootstrapper` | MSI (per-machine with an admin prompt, I believe: check), unsigned: SmartScreen "More info → Run anyway" (README.md:106-108 says so); WebView2 fetched at install needs a network | check | Install on a clean Windows 10 without Edge WebView2 and offline: what does the installer say? |
| W25 | sidecar `binaries/ccboard` | `ccboard.exe` sits next to `ccboard-app.exe` in `C:\Program Files\ccboard\`, **not on PATH**; README's command-line sections assume `ccboard` is a command | likely | After install: `ccboard --version` in a new terminal. Decide what README should say. |
| W26 | `ps.rs:26-45` | expects the programs to be named `ccboard-app.exe` / `ccboard.exe` | check | `ccboard ps` with the app open lists "app". |
| L27 | `release.yml:43-44` | amd64 only; built on 22.04 | certain | Install the `.deb` on Ubuntu 24.04 and Debian 12; run the AppImage on Fedora (Wayland). |
| L28 | deb sidecar | `/usr/bin/ccboard` and `/usr/bin/ccboard-app` | check | `dpkg -L ccboard`; `ccboard --version`; Install hook… writes `/usr/bin/ccboard hook`. |
| B29 | `tray.rs` `set_launch_at_login`, autostart plugin | Windows: a `Run` registry value; Linux: `~/.config/autostart/*.desktop`, using `$APPIMAGE` when set (source, plugin lib.rs:258-267): moving the AppImage breaks it | check | Tick Launch at login, log out and in: the app starts once (and shows its window: no hidden start exists). Untick: the entry is gone. Uninstall with it ticked: is the entry left? |
| B30 | README.md:26,187-190,217; help 90:68 | data and leftovers documented for macOS only | certain | Help → Open data folder: note the real path on each system for the docs. |

---

## 4. Walk-through checklists

Use made-up or throwaway sessions. Write down for each step: right / wrong / what was seen.

### Windows (about 50 minutes)

Setup: Windows 10 or 11, Git for Windows, Claude Code installed natively, a keyboard layout
that needs AltGr for `[` (Spanish), the `.msi` from the release.

1. **Install and first start (5 min).** Run the MSI (note SmartScreen, the admin prompt, the
   WebView2 step). Start ccboard. Right: a window with the board, a menu bar (ccboard, File,
   Edit, View, Window, Help), a tray icon. **The board is connected** (no "not connected";
   Home lists sessions or says none): this is the origin/Host question.
2. **Where things are (3 min).** Help → Open data folder: note the path (expected
   `%APPDATA%\ccboard\data`). Right: `ccboard.sqlite` and `server.json` are both there while the app runs (the app's server writes it too; `crates/serve/src/lib.rs:74-93` removes it at a clean stop), and `server.json` is gone after Quit from the tray.
   In a terminal: `ccboard --version` (W25).
3. **A live session (7 min).** In cmd, `cd` to a git project, run `claude`, ask for a small
   edit and a shell command. Right: the session appears within ~2 s, entries arrive as they
   happen (W11), the tray icon changes with the state, **no console window flashes** (W2),
   the strip shows the project's name (not the whole path), Files shows touched marks and
   project-relative paths, Git lists the dirty file, Diffs shows the edit (W6).
4. **Keys (8 min).** With two panes: `Ctrl+w` (W1), `Ctrl+y`, `Ctrl+p`, `Ctrl+n` in Notes,
   `Ctrl+g` after a filter, `Ctrl+o` on a file with VS Code chosen in Settings (opens
   `vscode://file/C:/…`), `Alt+←/→/↑/↓`, `Ctrl+Alt+arrows` (some Intel drivers rotate the
   screen), `Alt+←` with nothing to the left (W12), `F5`, `Ctrl+=`/`Ctrl+-`/`Ctrl+0`, `[`
   and `]` on the AltGr layout (W4), typing `@ [ { \` in the filter box, CapsLock + `f`.
   Alt alone: does the menu bar take the focus and swallow the next key?
5. **Copy (2 min).** `y` on an entry, paste in Notepad. View → Copy board as text, paste.
   Home → Copy resume command, paste into cmd, Windows PowerShell, Git Bash (W8).
6. **The hook (6 min).** Help → Install hook…: read the command line shown; say yes; open
   `%USERPROFILE%\.claude\settings.json` (valid JSON, your other settings intact). Start a new
   `claude`: no hook error in Claude Code, the session is followed at once, and
   `sessions\<id>.json` appears in the data folder. End the session: an `.ended` mark. Then
   Remove hook…. Repeat install with `ccboard.exe init` from a path without spaces (W3), and
   once with a `settings.json` saved "UTF-8 with BOM" (B13).
7. **Window, tray, notifications (5 min).** Close the window (hidden; tray still there, maybe
   in the overflow: W14); left click the tray icon; start ccboard again from the Start menu
   (the same window comes back, no second process: `ccboard ps`). File → New Window; quit
   from the tray; start: both windows return where they were (try with a second monitor and a
   different scaling). Minimize the board and let Claude finish a turn: a toast, with sound.
8. **Risk and commands (5 min).** W5's three commands, in a throwaway folder. Note which tool
   name Claude Code used for each (the Commands pane, or the turn's tool list).
9. **Git safety, by hand (5 min).** In a throwaway repository: `git config core.fsmonitor
   "cmd /c echo ran> %TEMP%\ccboard-planted.txt"` and a `.gitattributes` `* filter=x` with
   `git config filter.x.clean "cmd /c echo ran> %TEMP%\ccboard-planted2.txt"`; edit a file;
   open a session there with the Git and Files panes. Right: neither file in `%TEMP%` appears.
10. **Export and privacy (3 min).** Export anonymized as Markdown and JSONL; search both for
    your user name (W7). Files pane: try to preview something under `%USERPROFILE%\.ssh` and
    `AppData\Roaming` from a session started in the home folder: "not read".
11. **Stopping and leaving (4 min).** `ccboard serve` then Ctrl+C: `server.json` gone.
    `ccboard ps --kill` (W9). Web page pane: load a page, resize, cover it with Settings
    (L4's check). Uninstall from Settings → Apps; note what is left in `%APPDATA%`,
    `%LOCALAPPDATA%`, the Run key, `settings.json` (the hook, if still installed: it now
    points to a missing program).

### Linux (about 45 minutes)

Setup: Ubuntu 24.04 GNOME (Wayland session, then once under X11), Claude Code installed;
both the `.deb` and the AppImage.

1. **Install and first start (5 min).** `sudo apt install ./ccboard_*.deb` (dependencies
   resolved?), start from the launcher. Right: window with a menu bar inside it, the board
   connected, sharp on a HiDPI screen. Then the AppImage on its own (`chmod +x`, run): the
   same; a blank or crashed window is L7 (try `WEBKIT_DISABLE_DMABUF_RENDERER=1`).
2. **Tray and closing (5 min).** Is there a tray icon (stock GNOME: probably not)? Close the
   window. Is the app still findable? Run it again: the window returns. With the AppIndicator
   extension on: the menu's lines (state, Open board, Sessions…, Recording, Launch at login,
   Quit) work; the icon follows the state without flicker (L21). Menu bar: ccboard → Quit and
   File → Close Window: do they do anything (L2)?
3. **A live session (5 min).** As Windows step 3: appears within ~2 s, updates live, strip,
   Files, Git, Diffs. `ls -ld ~/.local/share/ccboard` is `drwx------`; the database and
   archive files `-rw-------`.
4. **Keys (7 min).** `Ctrl+w`, `Ctrl+y`, `Ctrl+n` in Notes, `Ctrl+q` (W1/L2);
   `Alt+arrows`; `Ctrl+Alt+arrows` (L6); `Ctrl+p`, `Ctrl+g`, `Ctrl+o`; `Ctrl+=`/`-`/`0`;
   `[` `]` with AltGr on a Spanish layout (expected fine here); Edit → Undo/Redo in the notes
   editor.
5. **Copy (2 min).** `y`, then paste elsewhere; View → Copy board as text, paste (L5).
6. **The hook (5 min).** From the `.deb`: Help → Install hook… shows `/usr/bin/ccboard hook`;
   a new `claude` is followed at once. From the AppImage: read the path (L1); quit ccboard;
   start `claude`: any hook error?
7. **Web page pane (4 min).** Add one, load a page, resize, zoom another pane, open a screen,
   close the pane (L4). Under Wayland and X11.
8. **Windows and notifications (5 min).** File → New Window; move both; quit from the tray;
   start: both back (Wayland: size only is expected). Minimize, let a turn finish: a
   notification appears; none while the board is in front (L8, L9).
9. **Launch at login (3 min).** Tick it; `cat ~/.config/autostart/*.desktop`; log out and in.
   From the AppImage: the `Exec` line names the AppImage file, not `/tmp/.mount_…`.
10. **Export, logs, stop (4 min).** Anonymized export: search for your user and host name.
    Help → Save debug logs… (a folder). `ccboard serve` + `kill -TERM`: `server.json` gone.
    `sudo apt remove ccboard`: what is left in `~/.local/share`, `~/.config`, autostart.

---

## 5. Looked fine (read, not run)

- **Origin and Host** on every system (top of this file); the WS address comes from
  `location.host`; no Tauri IPC is used, no `asset:` protocol, so CSP/protocol differences
  between WebView2 and WKWebView do not apply.
- **The menu bar reaches existing windows**: `setup` builds the main window before
  `menu::create`, and `App::set_menu` sets the menu on windows that have none (source,
  tauri-2.13.0 `app.rs:1078-1083`). Every board action in the menu is a hash change, so all
  are reachable on Windows/Linux through the in-window menu bar.
- **Claude Code's folder**: `CLAUDE_CONFIG_DIR`, else `<home>\.claude` via `directories`
  (`paths.rs:7-17`). Home on Windows is the profile folder.
- **`\\?\` prefixes**: stripped by `paths::canonical` and `slash` (`paths.rs:108-135`, with
  UNC handled); `project.rs` compares canonical with canonical, so the prefix cancels out.
- **Project folder name** (`locator.rs:108-119`): every character outside `[A-Za-z0-9-]`
  becomes `-`, so `C:\Users\me\p` → `C--Users-me-p`; the look-up is case-insensitive on NTFS,
  and a miss falls back to the folders' recorded `cwd` (`:449-465`; that fallback is the
  case-sensitive compare of W6).
- **`safe_id`** refuses `:`, `\`, `/`, `..`, a leading dot (`paths.rs:233-238`).
- **Tailing a log Claude Code has open**: `File::open` shares read, write and delete on
  Windows; a replaced file is told by its file index (`tailer.rs:385-399`), not by creation
  time (the comment explains NTFS tunnelling).
- **Archive locks** are on separate `.lock` files (`archive.rs:203-239`, `:693`, `:741`, `removal_lock` at `:896-912`; read), so Windows'
  mandatory locks block no reader of a `.jsonl`; `clean` deletes by identity
  (`is_at`, volume serial + file index on Windows, `:715-727`).
- **Atomic writes**: temp file next to the target, `rename` over it; Rust's `rename`
  replaces on Windows; the temp handle is open with delete sharing.
- **Git output parsing** uses `-z` records (`git.rs:131,295`), so CRLF does not matter;
  `log.lines()` strips `\r\n`. JSONL lines with CRLF parse (serde ignores trailing `\r`).
- **Pane file serving**: `good_path` refuses `\`, leading `/`, dot parts (`panes.rs:197-204`);
  a `C:x` path replaces the base on `join` and then fails `strip_prefix(root)`; the install
  record is refused by name in any case and by canonical equality (W18 is the remainder).
- **Preview rules**: `~/AppData` (outside `Local/Temp`) and dot folders of home are refused
  by name on every system, any letter case (`project.rs:187-234`); device names fall outside
  the root after `canonicalize`.
- **Process detection** (`status.rs:320-327`, `ps.rs:26-45`): sysinfo by pid; `.exe` names
  handled.
- **Editor links** handle a drive letter (`app/src/lib/editor.ts:27-36`).
- **Launch at login under an AppImage** uses `$APPIMAGE` (source).
- **Notification sound names** per platform are the ones the plugin's back ends take
  (`shell.rs:44-55`, as its comment records).
- **The board's CSS and JS**: no `:has`, container queries, nesting, `@layer`,
  `structuredClone`, `.at()`, `findLast`, `toSorted`, `replaceAll`, regex lookbehind, `dvh`,
  `<dialog>`, popover, view transitions (grep: 0 each); build target `safari15`; fonts are
  bundled woff2. Only `color-mix()` (4 uses, no fallback) and `inset:` need a WebKit from 2023.
- **Server bind**: `127.0.0.1` only, so no Windows Firewall prompt.
- **`ccboard what`** prints paths with `\` on Windows (`cli/src/audit.rs:26-30`).
- **CI** runs `make lint` and `make test` on ubuntu, macos and windows runners with bash as
  the shell (`ci.yml:28-34,103-107`): everything not `cfg(unix)` does run on Windows.

## 6. Not read, not run

- **Not run:** anything. `x86_64-pc-windows-msvc` is an installed target, but CI already
  compiles and tests on Windows, so `cargo check --target` was skipped.
- **Read only by grep, not line by line:** `crates/core/src/protocol/hub.rs` (3094 lines),
  `protocol/requests.rs`, `protocol/notify.rs`, `store/db.rs`, `store/search.rs`,
  `store/archive.rs` outside lines 200-240, 455-535, 596-612, 690-745 and 876-996 (the
  recorder's copy loop was not read), `watch/risk/families.rs`,
  `watch/shell.rs` (escape handling only), `watch/risk.rs` outside lines 160-300, `export/html.rs`, `export/markdown.rs`,
  `crates/cli/src/{queries,import,measure,status,debug,config,frames,follow,serve}.rs`,
  `crates/cli/src/hook.rs` beyond lines 55-120, `crates/serve/src/{routes,webhook,tailscale}.rs`
  beyond the access checks, `app/src-tauri/src/todo_menu.rs`.
- **The board:** `keys.ts`, `resume.ts`, `editor.ts`, `notice.ts`, `ws.ts` (address only) and
  the key handler in `Shell.tsx` were read; the panes' own `.tsx` files, `shell.css`
  (1556 lines) and the pane SDK were only grepped for features and path handling. HiDPI and
  font rendering cannot be read from code.
- **Docs:** `docs/SPEC.md`: section 4 and 4.1 read; the rest grepped for platform words (lines 37,
  975, 1385). SPEC line 975 says "Document video as a limitation on Linux": neither README
  nor `docs/help/` says it (grep for video/codec: only help 20:224 and 90:112, both about
  the Web page pane in general): a small documentation gap. `docs/LOG_FORMAT.md` only for the encoding rule (line 26).
  `Makefile`, `scripts/`, `bench.yml` not read.
- **Not knowable from this repository:** which shell Claude Code uses for hooks and for its
  Bash tool on Windows, its tool names there, how it spells `cwd` and `transcript_path`
  (drive-letter case, separators), how it names a project folder for a path over ~200
  characters or with non-ASCII characters, and whether its session files carry the same
  fields. Each is a step in the Windows walk-through; if a real log differs from
  `docs/LOG_FORMAT.md`, CLAUDE.md says to stop and tell the owner.
- **Not checked in library source:** whether muda registers the accelerators of items it
  calls unsupported on GTK 3; whether WebView2 delivers menu accelerators while the page has
  the focus; WebKit's rule for `clipboard.writeText` without a user action; Tauri's MSI
  layout and binary names; child-webview behaviour on GTK. All are "check" above.
