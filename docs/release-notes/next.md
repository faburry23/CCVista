# ccboard: since 0.2.0-rc.1

> For testers of the next pre-release. [0.2.0-rc.1.md](0.2.0-rc.1.md) stays as the record
> of that release; [CHANGELOG.md](../../CHANGELOG.md) ("Unreleased") has every line.

## Do this once

- **Linux: an existing data folder keeps its old permissions.** ccboard now makes its
  data folder for your user only, but leaves one that is already there as it is:
  `chmod 700` the folder `ccboard audit` prints (usually `~/.local/share/ccboard`).
- **Archived sessions keep their old test results** until you run `ccboard reindex`.

## What changed

**Safer**

- A repository's git config can no longer make ccboard run a program.
- The server answers only requests addressed to it, so a web page on another name that
  points at your machine gets nothing.
- The webhook's post follows no redirect.
- The files pane never shows a file from a hidden folder or an application data folder
  of your home folder (`~/.ssh`, `~/.config`, `~/Library/Application Support`…),
  wherever the session runs.
- Redacted exports catch many more forms of a secret (passwords given to a flag, keys in
  headers, settings lines, addresses' parameters).
- One of your own panes can no longer flood the board or the clipboard, and its queries
  are limited in size and number.

**Tests pane and claims**

- A run that ended in an error, a test file that failed to load and a run in the
  background are no longer shown as passed.
- Thirteen more runners are seen (make, mocha, rspec, dotnet, maven, gradle, phpunit,
  deno, swift, ctest, tox, nox, playwright).
- When a pipe hides the runner's exit status (`cargo test | tail -5`) the run reads
  "ran; result not known", not passed. Start the command with `set -o pipefail`.
- "All tests pass" after a later edit is flagged.

**The board**

- Notes and bookmarks made while disconnected are kept and sent later; "saved" and
  "bookmarked" are said only once the server has answered.
- A long session opens much faster.
- `Escape` always leaves a text field. In the notes editor every other key is the
  editor's.
- A paused board no longer catches up while you read on downward.
- A fault in the server's update loop no longer freezes the board.
- 22 more risk rules (Settings → Advanced), and far fewer harmless commands marked.
- Clearer keyboard focus, field edges and disabled controls.

**Command line and releases**

- `ccboard init --yes`; examples in every `--help`; an unknown option value is an error.
- Each release carries `SHA256SUMS.txt` (the README says how to check a download).

## Known issues

- The Linux and Windows packages are built by CI only: nobody has run them. The rules
  for Windows's `AppData` and for a board opened over `tailscale serve` were not run on
  the real thing either.
- The cost is an estimate until Claude Code saves a total for the session, and can lag
  what Claude Code shows by up to half a percent.
- Redaction is best-effort: read an export before you share it. It still misses a
  password written in a sentence, a flag's value with no digit in it (`--token
  abcdefgh`), and a secret with no label.
- Tests pane: a command whose status another command hides in a way ccboard does not
  read (`make test; echo done`) can still read as passed when no summary is read.
  The pane's head line and trend count only runs that printed a summary.
- Claims: some wordings are not read as a claim ("I ran the tests and they all pass",
  "The linter is happy").
- Notes: when the server cannot save them (not when the board is disconnected), the
  editor stays on "saving…".
- A server whose update loop hangs, rather than fails, is not noticed.
- Your own panes: a pane built with the new SDK on a 0.2.0-rc.1 board has `copy()`
  reject after 30 s although the text was copied. After a click inside one of your own
  panes, the board's keys do not reach the board.
- English only.

## Reporting

As for 0.2.0-rc.1: an [issue](https://github.com/faburry23/ccboard/issues) with what you
did, what you expected and what happened, your system, and the debug logs (Help → Debug
log (from the next start), make it happen again, then Help → Save debug logs…). A
security problem: privately, through the repository's Security tab → Report a
vulnerability.
