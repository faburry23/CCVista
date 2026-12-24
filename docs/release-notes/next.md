# CCVista: since 0.2.0-rc.1

> For testers of the next pre-release. [0.2.0-rc.1.md](0.2.0-rc.1.md) stays as the record
> of that release; [CHANGELOG.md](../../CHANGELOG.md) ("Unreleased") has every line.

## Do this once

- **ccboard is CCVista now.** Quit ccboard, then open CCVista: your data moves over by
  itself (copy the data folder first if you want to be sure). Then Help → Update hook…,
  turn Launch at login on again if you used it, and delete the old app. The command is
  `ccvista`, the variables begin with `CCVISTA_`.
- **Your own panes** need `@ccvista/pane-sdk` 0.5.0: the messages carry the new name, so
  a pane built before does not connect. Build, copy and install it again.

- **Linux: an existing data folder keeps its old permissions.** CCVista now makes its
  data folder for your user only, but leaves one that is already there as it is:
  `chmod 700` the folder `ccvista audit` prints (usually `~/.local/share/ccvista`).
- **Archived sessions keep their old test results** until a command that searches or
  lists indexes them again: run `ccvista sessions` once (it can take a while), or
  `ccvista reindex`.
- **A reverse proxy, a tunnel or a container in front of `ccvista serve`**: start it
  with `--allow-host NAME` (the name the browser asks for). This machine's own names
  (`127.0.0.1`, `localhost`) and a forwarded port need nothing.
- **Your own panes that call `pane.copy()`**: it returns a promise now (SDK 0.4.0).
  Catch it (`pane.copy(text).catch(() => {})`), then build, copy and install the pane
  again.
- **Do not go back to 0.2.0-rc.1 on the same data folder**: it has no check and would
  run on a folder this version wrote. This version refuses a folder a newer one wrote.

## What changed

**Safer**

- A repository's git config can no longer make CCVista run a program.
- The server answers only requests addressed to it, so a web page on another name that
  points at your machine gets nothing. `ccvista serve --allow-host NAME` adds a name
  (a proxy, a tunnel, a container).
- The webhook's post follows no redirect.
- The files pane never shows a file from a hidden folder or an application data folder
  of your home folder (`~/.ssh`, `~/.config`, `~/Library/Application Support`…),
  wherever the session runs and whichever path leads there (`/System/Volumes/Data/…`
  on macOS).
- Redacted exports catch many more forms of a secret (passwords given to a flag, keys in
  headers, settings lines, addresses' parameters, cookies, `.netrc` and `.npmrc`
  credentials, GitLab, Slack app and DigitalOcean tokens).
- One of your own panes can no longer flood the board or the clipboard, and its queries
  are limited in size and number.
- **For pane authors, a query's limits** (they are tighter than `ccvista query`'s): no
  value over 1 MiB built or read, so a stored text longer than that cannot be read from
  a pane any more (it was cut at 1 MiB); a statement of 8 KiB and 680 steps at most, 64
  columns, ten `LIKE` or `GLOB` with patterns of 100 bytes at most; one pane runs four
  queries at once, a fifth is answered "busy: too many queries are running, ask again
  in a moment"; `instr`, `replace` and `trim` take no real number and no text that is
  not UTF-8. The list: [USER_PANES.md](../USER_PANES.md).

**Tests pane and claims**

- A run that ended in an error, a test file that failed to load and a run in the
  background are no longer shown as passed.
- Thirteen more runners are seen (make, mocha, rspec, dotnet, maven, gradle, phpunit,
  deno, swift, ctest, tox, nox, playwright).
- When a pipe hides the runner's exit status (`cargo test | tail -5`) the run reads
  "ran; result not known", not passed. Start the command with `set -o pipefail`. The
  same goes for a run followed by `;`, `||` or `&` (`cargo test; echo done`): only a
  runner that ends the line, or that only `&&` follows, speaks by its exit status.
- A run whose summary counts no test reads "ran no test; result not known". Runs are
  seen inside `$( )`, containers, `ssh` and wrappers such as `caffeinate` and `time`.
- "All tests pass" after a later edit is flagged; a lint or build claim needs a command
  that ran the tool.

**The board**

- Notes and bookmarks made while disconnected are kept and sent later; "saved" and
  "bookmarked" are said only once the server has answered. When the server cannot save
  them the board says "not saved:" and why; with no answer in 5 s, "not saved: no
  answer".
- Two CCVistas on one data folder (the app and `ccvista serve`): the first started
  records, cleans up, deletes and posts to the webhook; the other shows the sessions and
  takes over when the first quits.
- A long diff opens on its first 1,000 lines, a long output on its last 1,000; Enter
  again shows all.
- Screens and the pane menu take the keyboard focus and give it back, and the board
  announces the focused pane, the selected entry, notices and connection loss to a
  screen reader.
- Keys: Escape and Enter during an input-method composition are the input method's;
  Shift+letter with CapsLock on works on every system; a key's "default" button undoes
  a swap; clashing saved keys are named, not used silently.
- One very long pipeline in a Bash command no longer ends the app.
- A long session opens much faster.
- `Escape` always leaves a text field. In the notes editor every other key is the
  editor's.
- A paused board no longer catches up while you read on downward.
- Splitting, closing or moving a pane no longer resets the other panes.
- A browser tab left open across an update says "reload"; the strip says when the
  server has no database, and why.
- A fault in the server's update loop no longer freezes the board.
- 22 more risk rules (Settings → Advanced), and far fewer harmless commands marked.
- Clearer keyboard focus, field edges and disabled controls.

**Command line and releases**

- `ccvista init --yes`; examples in every `--help`; an unknown option value is an error.
- Each release carries `SHA256SUMS.txt` (the README says how to check a download).

## Known issues

- The Linux and Windows packages are built by CI only: nobody has run them. The rules
  for Windows's `AppData` and for a board opened over `tailscale serve` were not run on
  the real thing either, nor were this round's fixes for them: AltGr, no console window
  for git on Windows, Windows paths in the risk rules and in anonymized exports, the
  AppImage's refusal.
- Linux: Help → Install hook… from an AppImage is refused; use the .deb package for the
  hook. On a desktop with no tray host, a closed window may have no way back.
- Windows: whether the hook's command runs when CCVista is installed in a folder with a
  blank in its name is not known.
- Screen readers: nothing was heard in one yet. A notice that comes while Settings or
  another screen is open may not be read out.
- Two CCVistas on one data folder: a session open only in the second one's board is
  neither recorded nor posted to the webhook while the first runs. The second cannot
  delete sessions ("not deleted: another CCVista owns this data folder").
- With only the desktop app (no `ccvista` command ever run), archived sessions are not
  indexed again after an update: their test results stay as they were.
- Git older than 2.26: the git pane shows only "git … is too old for the git pane".
  With git 2.26 to 2.30 a repository's own content filters are not turned off.
- A project in a hidden folder of your home folder (`~/.dotfiles`) previews no file.
- The cost is an estimate until Claude Code saves a total for the session; a turn's
  cost can lag by up to half a percent.
- A very long session (thousands of turns) opens much faster now, but the board itself
  was not measured with one: it may still be slow.
- Redaction is best-effort: read an export before you share it. It still misses a
  password written in a sentence, a flag's value with no digit in it (`--token
  abcdefgh`), and a secret with no label.
- Tests pane: with no summary read, a run followed by `;` or `||` reads "result not
  known" also when it passed; start the command with `set -e`, or end the line with the
  runner.
- Long entries are capped in the commands and diffs panes only: the history pane, a
  slash command's output and a long prompt are still drawn whole.
  - Claims: some wordings are not read as a claim ("I ran the tests and they all pass",
  "The linter is happy").
- Bookmarks: after one the server could not save, the turn's star stays drawn.
- A server whose update loop hangs, rather than fails, is not noticed; five failed
  updates in a row disconnect every board, whichever session failed.
- Your own panes: a pane built with the new SDK on a 0.2.0-rc.1 board has `copy()`
  reject after 30 s although the text was copied. After a click inside one of your own
  panes, the board's keys do not reach the board.
- English only.

## Reporting

As for 0.2.0-rc.1: an [issue](https://github.com/faburry23/ccvista/issues) with what you
did, what you expected and what happened, your system, and the debug logs (Help → Debug
log (from the next start), make it happen again, then Help → Save debug logs…). A
security problem: privately, through the repository's Security tab → Report a
vulnerability.
