# Follow-ups of 2026-12-23: what the wiki writers, the fix agents and the test review found

> Notes from the session of 2026-12-23, kept so nothing lives only in a conversation. Never
> a status: status lives in [TODO.md](../../TODO.md). The reviews themselves are in
> [handover-reviews-2026-12-23.md](handover-reviews-2026-12-23.md) and
> [handover-architecture-review.md](handover-architecture-review.md). Nothing here is
> decided; each list is for the owner to pick from. The items of section 1 in SPEC,
> PROTOCOL, EXPORT, the help and the README were corrected the same day.

## 1. Where a document disagrees with the code (found while writing the wiki)

The wiki (outside the repository, not yet published) follows the code in each case.

1. `README.md` and `docs/help/10-start.md`: "never sends anything back". With
   `--carry-over` the hook prints the previous session's open to-dos into Claude's context
   (`crates/cli/src/hook.rs`).
2. `docs/help/10-start.md`: "The hook adds two things". It also copies the previous
   session's notes into the new one on every fresh start or `/clear` (`hook.rs` near 189).
3. `docs/help/50-notifications.md` and SPEC 13: the app and `ccvista serve` each show a
   system notification. `serve` has a shell whose `notify` is empty and the board has no
   browser notification code: `ccvista serve` shows none.
4. `docs/help/10-start.md`: `End` catches up, beside `f`. `End` catches up the focused
   pane only (`app/src/shell/Shell.tsx` near 538).
5. `docs/help/40-screens.md`: search covers prompts, commands, files, answers and notes.
   True as far as it goes (five tables: prompts, the text of Bash commands, paths of
   changed files, final answers, notes; `crates/core/src/store/search.rs:15`); what it
   left unsaid is that command output and file contents are not searched. (An earlier
   version of this line said prompts and notes were not indexed: wrong.)
6. `docs/help/20-panes.md`: Claude Code compacts at 92 %, as a fact. The code calls it an
   unverified guess (`crates/core/src/state/cost.rs:21`).
7. `docs/help/80-privacy.md`: "writes only in its own data folder". `docs/SECURITY.md`
   lists the window state, the WebKit folder, the LaunchAgents plist, the Desktop zip.
8. `docs/help/80-privacy.md`: "sends nothing, except the webhook". Also the Web page pane
   and a user pane with accepted origins.
9. `README.md`: "There is no installer yet"; right-click → Open first; macOS 10.15 or
   newer. The release builds four packages; the first message is "damaged" and `xattr`
   is the first step; the `.dmg` is Apple silicon only.
10. `README.md` removal: omits the other macOS locations and the to-do-tools `env` line.
11. Comments in `crates/serve/src/webhook.rs:2` and `crates/core/src/shell.rs:42` list six
    webhook events; `protocol/notify.rs` also sends `budget` and `compaction`.
12. `crates/cli/src/main.rs:78`: the hook "prints nothing"; with `--carry-over` it prints.
13. `docs/EXPORT.md:21`: `--redact` "also writes `<FILE>.redact.txt`"; with `-o -` no
    report is written (`crates/cli/src/queries.rs` near 388).
14. SPEC 7.5 "one writer (the recorder thread)": `sessions`, `grep`, `stats`, `history`,
    `approvals`, `export`, the hook, `panes remove` and `config import` write too.
15. SPEC near 611: what the hook's pointer holds (also `session_id`, `source`, a `late`
    pointer); near 622: the registered command is the binary's absolute path.
16. `docs/PROTOCOL.md:12` and SPEC near 637: `"version":"0.1.0"` in the welcome example;
    SPEC's example lacks `pid` and `started`; SPEC near 642 "in chunks under 1 MB" against
    `FIRST_PAGE = 2_000` (PROTOCOL.md has it right); SPEC near 539 lists `Batch`'s fields
    as they once were.
17. SPEC near 371: the debug log "when `CCVISTA_DEBUG=1`"; the `debug-log.on` flag file
    turns it on too. `docs/SECURITY.md:57`: the export's file name uses the id's first 8
    characters. `release.yml:22` speaks of "the signed bundle". `CLAUDE.md` names six
    make targets; the Makefile has more.

No document says, and a user should be told (the wiki now does): `Ctrl` is Control on a
Mac, not Command; `ccvista export` does not redact unless `--redact` is given, the
opposite of the board's default; remove the hook before deleting the app; a `.dmg` user
has no `ccvista` on PATH (`/Applications/CCVista.app/Contents/MacOS/ccvista`); a project's
own `.env` is shown in the Files pane; `xattr` is needed again after each downloaded update.

To decide: the app says 0.2.0, not 0.2.0-rc.1; `CHANGELOG.md` has no 0.2.0 heading;
`CmdOrCtrl+N` (New Window) may take the Notes pane's `Ctrl+n` on Linux and Windows
(untested); policy sentences the wiki's builder pages state for the owner ("below 1.0
nothing is promised", no stability promise for the protocol, "open an issue before a large
change").

## 2. The command line's inconsistencies

- Exit codes: no rows exits 1 on `sessions`, `grep`, `stats`, `history`, `approvals` and 0
  on `query`; `approvals` with nothing prints its heading and exits 1; saying no exits 1 on
  `config import` and 0 on `init` and `import-ccview`; `ps` with nothing exits 1, `ps
  --kill` with nothing 0; `import-ccview` with nothing prints to stdout and exits 1;
  `panes install` with no terminal and no `--yes` installs with nothing allowed and exits
  0; `status` uses 2 for "needs approval", which a parser usage error may also be.
- Flags: `--json` on `status` and `query`, `--format json` on `stats`; `--days` on `stats`
  and `approvals`, `--since DAYS` on `grep`; `--all` on `stats`, `--any` on `status`;
  `--project` is a path on some and a prefix on others; `--limit` defaults differ; `init`
  has no `--yes`; `panes install` takes `yes`, the others only `y`; unknown values are an
  error on `export --format`, silent on `stats --format`, `grep --in`, `export --only`.
- `hook` and `measure` are shown in `--help`; no command has an example; messages mix
  capitals and "(s)" plurals.

## 3. Left open by the fixes of 2026-12-23

Tests pane and claims: `cargo test | tail -5` that fails to compile counts as passed (the
pipe hides the exit status); the board shows "5 passed" in green inside a failed row for a
run that errored; `export/review.rs` still prints the counts of a stopped run (it should
use `testruns::outcome`); lint, build and type-check evidence still match a tool's name
anywhere in the command; a background run's end gives the turn no tests label; claims
still missed: "I ran the tests and they all pass", "No failures in the test run", "ESLint
reports no problems", "The linter is happy", "Tests: green."; on phrases the rules were not
written against: 5 of 16 claims missed, 0 of 14 false alarms. Old archives keep their old
`tests_ok` values until re-indexed.

Archive, import, webhook: `archive_bytes` and `index::ensure` still take `..jsonl` for a
session; the build worker holds a lock while no recorder is in the entry (the same lost
post, by reading); the instant between the worker's lock and its flag; the delete's test
was not run on Windows.

## 4. The reviewers' tests that do not test what they name

Found by a review of `handover-patches/review-2026-12-23-*.tests.patch`; the fixes took
corrected versions, the patches are kept as written. The import test's own session was as
large as the import (red after a right fix); `risk_misses_and_false_alarms` asserts zero
over lists that include debatable cases; `bad_input_lines_keep_their_events` bundles five
inputs and asserts the BOM first; two cost tests assert a snapshot's size and a total the
fix does not move; `status_without_a_live_file_or_a_hook…` needs a `now` the reader does
not take (a spec gap, undecided); the webhook take-over test rested on SQLite's 5 s busy
timeout; the redaction lists ask for opposite things (`x-api-key: version2024-10-22`).
