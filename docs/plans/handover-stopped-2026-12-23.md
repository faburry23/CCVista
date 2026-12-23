# Where the session of 2026-12-23 stopped (usage limit reached)

> Written when the session's usage ran out, for whoever continues. Never a status.

## State of `dev`
Everything below is committed on `dev`, NOT pushed, and **the full `make lint && make test`
has NOT been run on it** (each batch ran only its own tests in its worktree). Run it first.
Two board tests timed out once under heavy load in an agent's run and passed alone
(`Screens.test.tsx` "Import… Cancel", `search39.test.tsx` "more"): watch them.

Merged batches: tests pane and claims; archive, import, webhook; README and release notes;
visual fixes; security; redaction; documents against the code; board keys and focus; cost
and timing; mutation tests; release workflow; preview of key folders; risk rules; pane
limits; tick supervision; command line polish.

## Agents that were still running, each in a worktree under `.claude/worktrees/`
Their commits, if any, are on branches `worktree-agent-<id>` (or a detached HEAD in the
worktree): `git worktree list`, then `git log dev..<branch>`. Cherry-pick onto `dev`.
- offline notes and bookmarks (transport)
- tests-pane leftovers (piped runs, the pane's wording, the review export)
- version checks (database downgrade, indexer version, protocol version, unknown deltas)
- notes-editor keys narrowed to Escape; the delete confirmation's edge colour
- stable pane ids in the layout

## Not started (the owner said yes to each)
- one owner per data folder (architecture review, change 4)
- last leftovers: a line with a lone surrogate dropped; `archive_bytes` and `index::ensure`
  counting `..jsonl`; lint claims backed by a command that only names a linter;
  `make_app_dir` in `store/archive.rs` and `cli/import.rs`
- the documentation for every batch (the notes follow), CHANGELOG with a `0.2.0-rc.1`
  heading, TODO.md, FEATURES.md
- the wiki pages (in `~/Desktop/Development/Rust/ccboard-wiki/`, outside the repository)
  updated for these fixes; pushed only on the owner's word after they create the first page
- then: push `dev`, open the pull request to `main`; never merge

## Command line batch, docs owed
CHANGELOG: every command's `--help` ends with examples; `--help` no longer lists `hook` and
`measure`; `init --yes`; every `[y/N]` takes `y`, `Y` or `yes`; an unknown value for
`stats --format`, `grep --in`, `export --only` is an error naming the known values.
Stale: README near 133 and FEATURES near 3671 ("lists every command"); SECURITY.md:37
(`init --yes`). `init --print --yes` is a usage error (owner may prefer `--print` wins).

## The notes each batch left (documentation sentences, owner checks, what is open)
# Tests pane and claims batch (6a17162..5118e0b), docs owed
- help 20-panes Tests: a run is a command whose program is a test runner (cargo, pytest, unittest, jest, vitest, go, package-manager test script, make with a test target, mocha, rspec, dotnet, maven, gradle, phpunit, deno, swift, ctest, tox, nox, playwright), not one that only names it. A run that ended in an error is never shown as passed. No summary: listed without counts, passed/failed by exit status. Background run listed when it ends.
- help claims: a claim is backed only by a passing run that started after the last file change.
- LOG_FORMAT: Bash result with toolUseResult.backgroundTaskId says nothing about the end; bashEditDiff.files = changed files; background task-notification gives status + "exit code N" (third fact only from made-up tests).
- DECISIONS: error result overrides counts, one fn testruns::outcome; run recognised by each simple command's program behind launchers, build/list/help flags = no run; runners without parser listed by exit status; go counts tests not packages; "All checks pass/All green/Everything passes" are claims; claim backed only if no file-changing call after the run; phrases judged within own sentence.
- CHANGELOG: Fixed crashed/unloaded/background/non-runs shown as passed; Added 13 runners; go counts, coloured pytest; claims after an edit flagged, recall/precision.
- Archive meaning: tests_ok changes; old archives keep old values until re-indexed.
- Left open: board shows "5 passed" green in a bad row for errored run; export/review.rs still prints counts for a stopped run (use testruns::outcome); pipes hide exit status (cargo test | tail); lint evidence still matches names anywhere; claims numbers: review list 12/14 missed -> 0, 8/12 false -> 0 (fitted); held-out 10/16 -> 5/16 missed, 3/14 -> 0 false. Missed still: "I ran the tests and they all pass", "No failures in the test run", "ESLint reports no problems", "The linter is happy", "Tests: green."

# Archive/import/webhook batch (c68f590..3341801), docs owed
- DECISIONS: kept sessions (marker or archive.keep_projects) do not count toward archive_max_mb. | A .jsonl whose name paths::safe_id refuses is no session: retention does not list it, import-ccview skips it; recorder refuses such an id ("not a session id"); locator skips a live file with one, uses the log's name for a pointer with one. | A hub counts as recording while its recorder is on a worker only once that worker holds the lock (Recorder::holds), NOT for any take-over under way (the brief's literal fix brought back the double post; test a_process_trying_for_a_lock_another_holds_posts_nothing). | delete_session takes the lock itself and holds it until files are gone; no lock file possible -> goes on unlocked.
- CHANGELOG Fixed: import no longer makes retention remove own recent sessions, import says when over the limit; ..jsonl no longer empties archive, import skips and counts; webhook post and hand-approval count not lost while Recording is turned on for a large archive; id outside the archive never recorded; delete cannot remove a session that resumed at that moment.
- help: kept sessions and kept folders do not count toward the size limit; import-ccview tells before asking when over the limit and skips non-id files. FEATURES ~1701, ~1734 want "kept do not count" + test names.
- Open: archive_bytes (requests.rs:353) and index::ensure (index.rs:376) still take ..jsonl for a session; build worker's lock window in speaks_for (hub.rs ~815); instant between try_lock and flag; delete test not gated to Unix, Windows unrun; commit message slip in 9f3111c ("was posted nothing").

# QUEUE (owner approved 2026-12-23)
- after cost batch merges: tests-pane leftovers (cargo test | tail counted passed; board "5 passed" green for errored run; export/review.rs use testruns::outcome)
- after security batch merges: tick-thread restart (arch review #7, supervision only)
- after security merges: preview reads key files when project is ~/.ssh ~/.aws ~/.config, ~/Library/Application Support when project is home (breaker 5)
- after security+cost merge: version checks (arch #1: db downgrade refusal, hello/welcome v, indexer version, unknown-op guard)
- after board batch merges: offline notes/marks dropped, "saved" before server answers (transport)
- after documents agent: CLI polish no behaviour change (examples in --help, hide hook/measure, init --yes); NOT exit codes
- README batch (88b004e..61811d7) merged: owes CHANGELOG line. Its make test under load: 2 board timeouts (Screens.test "Import… Cancel", search39 "more") passed alone -> watch in my full check.

# Security batch (6 commits, "Fix: no git command…" .. "Fix: a pane's query builds no value over 16 MiB…"), docs owed
- DECISIONS: rusqlite "limits" feature on (no new dep), SQLITE_LIMIT_LENGTH 16 MiB during a pane query. | Host checked on every route; behind tailscale serve also the tailnet name read before start (ServeConfig::tailnet_name); proxy headers NOT trusted for this. | git status --ignore-submodules=dirty and GIT_NO_LAZY_FETCH=1: submodule's uncommitted changes not listed; partial clone commits without sizes. | at most 8 pane queries at once (board allows a frame 4); one more "busy". | no home: data folder <temp>/ccboard-<user>, owner not checked (needs libc).
- SECURITY.md prose: git bullet -> "Git commands are read-only: rev-parse, status, log, ls-files and a read of the repository's git config… A repository's own config never makes ccboard run a program it names: fsmonitor, hooks, signature checker, external diff, text converters, pager, content filters defined in the repository's config (and included files) are turned off, a submodule's uncommitted changes are not looked for, a partial clone's missing objects are not fetched. What git may still run: filters in your own global/system config (git-lfs); with git older than 2.45 the partial-clone fetch (older than 2.31: the repository's filters too)." | Host sentence after Origin. | token = full control of ccboard's data (read, change settings incl. webhook, delete archived, export). | network: none does not stop a pane in a browser tab navigating its own frame. | answer at most 8 MiB as JSON, text cut 1 MiB, no value over 16 MiB, eight queries at once. | webhook: a redirect is not followed. | install record never served under any spelling.
- CHANGELOG Security: git config cannot run a program (filters, signature checker, submodule filters, partial-clone fetch; submodule dirty not listed); webhook no redirects, test shows 3xx; Host check (DNS rebinding); install record case; new data folder 0700, server.json 0600, existing keeps mode; query limits + busy.
- USER_PANES 545-549: 8 MiB as JSON; no value over 16 MiB ("string or blob too big"); eight queries at once, "busy: too many queries are running, ask again in a moment". help 70 line 19 query limits; webhook help redirect; git pane help submodule.
- OWNER CHECKS: open the board over tailnet once (Host check with real `tailscale serve` unverified); cap 8 vs 4; existing 0755 data folders (chmod 700 on Linux); temp fallback.
- Left: make_app_dir in store/archive.rs and cli/import.rs; no git version check; SDK retry on busy; token in argv; pane frame navigation; tailnet client powers; private addresses for webhook.

# Redaction batch (8 commits), docs owed
- help/export screen: "Redaction is a best effort: it replaces secrets written in the forms it knows, and it can miss one written another way, so read the export before you share it."
- EXPORT.md after "It cannot promise to catch everything…": knows service key formats, password in URL or URL parameter, secret given to a flag (--db-password, curl -u, mysql -p…, sshpass -p, docker login -p, redis-cli -a), key/token in a header, NAME=value or password: value settings line, what stands under a secret-named key; a password in a sentence, a flag's bare value with no digit, an unlabelled secret stay.
- help 20-panes 80-81: secrets watcher list gains settings line, password/token on a command line, password given to a command or curl, key/token in a header, secret in an address's parameter.
- CHANGELOG: redacted exports no longer keep (curl -u joined forms, --db-password/-p flags, JSON values with blanks, Authorization: Token/api-key/PRIVATE-TOKEN headers, password: settings line, number/list under secret key, URL parameter, Slack webhook, npm token, Azure key). MAX_TOKENS=4096 and token_type no longer replaced. Watcher uses the same rules.
- DECISIONS 2026-12-23: syntax wins (wget --password sha256sum.txt, x-api-key: version… replaced); names_secret reads a name by words; digits under token-only name are a count; true/false switch; secret-setting rule for lower-case password: value; new rules password-option, secret-setting, url-parameter, slack-webhook, npm-token, azure-key; find gives one span one rule. Gaps kept: bare flag value with no digit, mysql -p VALUE with blank, prose, unlabelled hex.
- FEATURES ~2298: crates/core/tests/redact.rs ten tests; new lib test a_name_inside_an_address_is_no_assignment_but_a_parameter.
- Still leaks: --token abcdefgh (no digit); -d "password=VALUE" first form field; API_TOKEN=12345678; numeric JSON text value; keys named tokens; short URL param. False positives kept: page_token params, code building JSON loses " + pw + ", password = password12 in code. Owner question: digits-only exemption narrower than asked (DB_PASSWORD=48291537 still replaced).

# Board batch (11 commits), docs owed
- help 10 strip: "The open pane menu covers the panes the same way: only Escape and {key:pane_menu} act." | Find in a pane: "In commands, diffs, messages, errors and turns; tasks, to-dos, files, recap, web and tests count only. The other panes have no filter: {key:filter} there says so." | Catching up: "While the board is paused, scrolling on down without reaching the bottom starts the 20 s over." | Which session: "During a replay, a click on a session's tab (also the replayed session's own) leaves the replay for that session."
- help 20 intro: replace "Timeline and history have no filter" with the list (questions, cost, git, timeline, context, system, notes, history, web page, games, plot, approvals, agents) "have no filter: {key:filter} there opens nothing and the strip says so." | Notes: new-entry key works in the editor when a chord; a plain key is typed there.
- help 30: "In a text field letters type. Escape always leaves the field and then does what Escape does; Alt+arrows and the board's Ctrl chords ({key:pane_menu}, {key:close_pane}, {key:copy_board}, resize) act from a field too, except Ctrl+a, c, v, x and z. With CapsLock on, a letter key is read as without it. The "default" button next to a key is refused, with the reason, when another action has taken that key since."
- help 40 replay bar: "After Enter the keyboard is the board's again ({key:replay_pause} pauses)."
- CHANGELOG Fixed: strip no longer clips buttons; Escape leaves any text field; Alt+arrows/Ctrl chords from a field; pane menu open keys don't act behind; paused board doesn't catch up while scrolling down; / no dead filter box; Keys "default" clash; notes new-entry key; tab click leaves replay; reconnect keeps focus/zoom; CapsLock f; no database window subscribes.
- DECISIONS: manifests opt in filter: true; open pane menu silences all but Escape and its own key; from a field only board-scope Ctrl/Alt chords, never Cmd or Ctrl+a/c/v/x/z; Escape in pin seconds field commits; downward scroll restarts pause only while paused; no_store counts as settings loaded (transport/connect.ts); CapsLock folds only without Shift; during replay no session tab is "on the board". PANES.md/FEATURES: manifest filter?: boolean.
- Existing tests changed: App.test B.14 presses z not Alt+ArrowRight; VirtualList.scroll expects second onScrollUp.
- OWNER CHECKS: strip ellipsis in window; chords from notes editor on Mac (Option+arrows move pane focus not caret by word; Ctrl+p, Ctrl+y, Ctrl+w act on board while typing) — narrowing is one line in actsFromField in Shell.tsx; pin button plain; CapsLock Shift+f on Win/Linux; Escape in zoomed web page address bar; no-database window.
- Not fixed: Cmd+c/v/a can be given to a board action (hostile2 test dropped).
# Visual batch docs owed: see docs/plans/handover-visual-audit.md + CHANGELOG lines (focus ring, field edges, selected-row colours, disabled look, hit areas, tabular figures, titles); DECISIONS 4 lines (selected-row colours re-declared under .selected; --border-control dark #5C6C82 light #7C8CA2; focus ring 2px accent offset -1px; 24px click area by ::after); SPEC Appendix C row --border-control; FEATURES theme.css.test.ts.
# Docs-vs-code batch: left in non-owned files: hub.rs:2753 comment, frames.rs:556 comment, scripts/tester/TESTER.md:4 "never sends anything", SECURITY.md:41 writers (clean, reindex, import-ccview), SPEC 7.8 notes copy.

# Cost/timing batch (6 commits), docs owed
- PROTOCOL Rules after "…the whole slice replaced).": "The `cost` slice sends no `set`: an API message sends an `upsert` keyed by its turn number (that turn's entry of `per_turn`) and an `upsert` keyed `totals` (every other field of the slice); any other change sends `totals` alone." Add cost to slices keyed by turn number.
- USER_PANES cost table row: `unpriced_tokens?` | tokens since the saved total of models it has no price for; in neither since_saved nor total_usd; absent when 0. turns cost_usd: absent before first saved total and while the turn has tokens of an unpriced model.
- SPEC timing: a kind's time is the time at least one call of that kind ran; model's time is the turn's length less the time any tool ran; kinds can add up to more than the turn. SPEC turns: a turn's end is its latest timestamp.
- DECISIONS: cost deltas are upserts (<turn>, totals), never set (hub coalesce drops earlier deltas at a set; 145 KB at 2,000 turns). | Turns costed at one price table, replaced when a model's price moves 0.5% (REPRICE_SHARE) or a model gains/loses a price; estimate can lag by up to 0.5%. | Unpriced model: no estimate (no price table), cost absent, unpriced_tokens. | Follower builds no deltas while catching up (State::absorb_all).
- CHANGELOG: long sessions open much faster (2,000-turn log; ~0.5 KB cost data per API message); tool time no longer counts parallel calls twice; after a model switch cost pane shows "+ ?"; turn length not shortened by out-of-order timestamp.
- help cost pane: "'+ ?' after the total means some tokens are of a model Claude Code has not priced yet; they are added at its next saved total."
- FEATURES: cost/turns/timing new tests; "Cost.per_turn … untested" and "Sidechain usage … untested" now covered.
- Numbers (release, loaded machine, rough): last API message cost delta 153,322 B -> 555 B at 2,000 turns; apply 2,000 turns 15.3 s -> 366 ms; catch-up 117 ms; 4,000 turns 768 ms.

# OWNER DECISIONS 2026-12-23 night (all "go with recommended"): push dev + open PR after full check passes (never merge); load-only flaky -> push and flag at top of PR; last leftovers batch yes; arch items one-owner + leaf ids yes (own commits); narrow field chords: notes editor only Escape passes, one-line fields keep chords; keep digits rule, cap 8, 0.5% cost lag; no compiler pin now; CLI unknown values -> errors yes, exit codes no; existing data folder perms leave + say in release notes; visual proposals: only #3 (.sessions-confirm edge -> var(--find-danger)); CHANGELOG 0.2.0-rc.1 heading + Unreleased; remove gh pr merge from tracked settings; wiki: wait, update pages, owner creates first page + says word; keep the three policy sentences.

# Mutation tests batch: tailSeq dead (store.ts:72,242; apply.ts:50-51,243,268,284,293; apply.test.ts:132; FEATURES 3853,3860,3869,3891,7307) deletion candidate; turns.tests_failed has no built-in reader (documented, reachable by pane SQL); same-length rewrite not noticed until log grows; prefix check compares only last 4096 bytes.
# Release workflow batch docs: CHANGELOG "Each release now carries SHA256SUMS.txt… A release tag must match the version in the app (a -rc.1 suffix aside)… a tag with a suffix is a pre-release. The release build fails if Cargo.lock or pnpm-lock.yaml would change." DECISIONS one line (check-version.mjs first job, --locked, channel read from rust-toolchain.toml, contents: read except build+checksums, checksums job with gh, prerelease on '-'; sums are not a signature). README install: "To check a download, get SHA256SUMS.txt from the same release, put it beside the file and run shasum -a 256 --ignore-missing -c SHA256SUMS.txt (Linux: sha256sum --ignore-missing -c SHA256SUMS.txt; Windows PowerShell: Get-FileHash <file> -Algorithm SHA256, compare). OK means complete and unchanged." Wiki Releases same + maintainers note. OWNER on next tag: version job; Rust channel step on Windows (sed/CRLF); Tauri accepts -- --locked; persist-credentials false; checksums finds draft; pre-release flag; one draft. Workflow NOT run. A test tag like v0.0.0-test now fails.
# Preview batch docs: SECURITY prose files-pane bullet (hidden file/folder of home never previewed wherever the session started; app data: macOS ~/Library/{Application Support,Keychains,Cookies,Mail,Messages,Containers,Group Containers}; Windows ~/AppData except AppData\Local\Temp; names listed, text not read; project's own hidden files previewed). help 20 Files pane same with the two notes ("a hidden file or folder of your home folder: not read", "an application data folder of your home folder: not read"). CHANGELOG line. DECISIONS 3 lines (by file's place under home not project root; list not all of ~/Library since Developer/Mobile Documents/CloudStorage hold projects; AppData/Local/Temp read because hub tests use real home + temp). Consequence: session in ~/.config/nvim or ~/.dotfiles previews nothing. Left out of list: Preferences, Safari, Caches, HTTPStorages, Calendars, Accounts, Logs. Windows unrun.
# Risk batch docs: help 40 Advanced risk rules paragraph (families; judged by what it runs; dry runs; publishing is a caution: marked, not announced). SPEC 7.4 replace "Port the rule tables verbatim…" with "The rule tables began as the reference's and have grown since: watch/risk.rs and risk/families.rs are the list, tests/risk.rs the cases." DECISIONS: no longer verbatim; 23 rules added; SQL rules read only what may run SQL; $( ) stays in its word; no built-in named terraform-destroy or npm-publish. CHANGELOG: many more dangerous flagged, far fewer harmless; 23 new rules in Settings → Advanced. FEATURES risk entry tests/risk.rs; rules.rs template examples now covered by built-ins (consider fly deploy / make release). Numbers: 78 dangerous: unflagged 70 -> 4 (61 Danger, 13 Caution); 49 harmless marked 27 -> 5. Unflagged on purpose: find -name -exec rm, git rebase -i, : > package.json && push, killall -9 node. Commit ba91511 body count slightly off (41 rows). Consequence: user who silenced own terraform-destroy rule gets notified by infra-destroy.
# Pane limits batch docs: USER_PANES limits list (3 copy/s 1,048,576 chars; 20 settings.get/s; 50 select and 50 found/s left out silently; 20 errors/s; LimitError with limit name) ; copy(text) paragraph: returns a promise, resolves when the board took it, rejects on limits or "copy is taken only from the focused pane (click in the pane first)"; bridge table copy req?, reply limit?. sdk README lines 108,112 contradict now: copy is a promise; LimitError. CHANGELOG + DECISIONS one line each. FEATURES 5404-5405 and issues.md 941,944 name removed constants (OPEN_MAX, SETTINGS_MAX, QUERY_WAIT_MS) -> LIMITS. SDK behaviour change: copy() returns Promise (version bump is owner's: suggest 0.4.0); new SDK on released 0.2.0 board: copy() rejects after 30 s though copied.

# Tick supervision batch (2 commits), docs owed
- DECISIONS: "A panic in the hub's tick is caught per tick (not per entry) in Hub::tick_at, under the lock, logged once per run of failures. After 5 failed ticks in a row (TICK_FAILURES_MAX) every client gets error tick_failing and is dropped, and connect gives a closed queue with no welcome until one tick runs to its end. No new frame type. tick_entry no longer takes the database out of the hub. Seam: Hub::panic_polls_for_test."
- PROTOCOL near the silent line (~25): "When the server's ticks keep failing (5 in a row) it sends every client an error with code tick_failing and closes; until a tick succeeds, new sockets are closed (1013) after hello with no welcome. The client reconnects with the same backoff." (check frames test table if error codes are listed)
- CHANGELOG Fixed: "A fault inside the server's update loop no longer freezes the board for good: the loop carries on, notes, settings and other saved data keep working, and if the fault repeats the board says "disconnected" instead of showing stale data as live."
- Troubleshooting: board says disconnected and reconnects again and again while the app runs: the server cannot follow a session and closed its connections on purpose; turn on debug log, restart, send log ("the hub's tick panicked").
- Left: hung/dead tick thread not detected (only panics); board never shows tick_failing text; per-tick not per-entry; debug log opt-in; board behaviour not run.

# Offline notes and bookmarks batch (3 commits), docs owed
- help notes: "The editor's head says *saving…* from your last keystroke until the server has answered, then *saved*. With no connection it says *not saved yet: disconnected*: what you typed is kept, also when you leave the editor, and is sent when the board is connected to that session again. The same goes for a bookmark: `b` says *bookmarked* once the server has answered."
- CHANGELOG Fixed: notes and bookmarks made while disconnected were lost although it said saved/bookmarked; now kept and sent on reconnect; saved/bookmarked only after the server answered.
- DECISIONS: notes_set/marks_set with no connection are held by the transport, one per kind, subscription and session (newest), sent when the server's `session` frame says the subscription follows that session; last writer wins; dropped on a refused token. | saved/bookmarked mean the server's notes/marks answer came back with what was sent; no frame added; a failed write answers nothing so the editor stays on "saving…".
- PROTOCOL notes/marks rows: "sent to the asking client only; no answer when the subscription follows no session or the write failed."
- Left: failed write or wrong_session leaves "saving…" for good (needs req + error: protocol change). Help.test.tsx "? opens the help screen" timed out twice under load 111, passed alone.

# Notes-editor keys and confirm edge batch (2 commits), docs owed
- help 30 (REPLACES the board batch's help-30 sentence about fields): "In a one-line field letters type; Escape always leaves the field; Alt+arrows and the board's Ctrl chords act from a one-line field too, except Ctrl+a, c, v, x and z. In the notes editor only Escape leaves; every other key is the editor's, and its new-entry key (set in Settings) still adds an entry."
- CHANGELOG: do NOT list "Alt+arrows and Ctrl chords work from a field" for the notes editor; one-line fields only. Delete confirmation has the danger colour edge.
- DECISIONS (owner 2026-12-23): multi-line editor only Escape passes; chords from input/select only. | .sessions-confirm takes var(--find-danger); theme.css.test.ts fails on any var(--name) neither theme defines.

# Tests-pane leftovers batch (3 commits), docs owed
- help 20 Tests: "A run that ended in an error after printing good counts reads 'stopped: exit N · 5 passed before it stopped'. A runner whose summary is not read is listed by its exit status: 'passed (no counts read)' or 'failed (exit N)'. When the exit status is not the runner's (`cargo test | tail -5`, `… || true`) and no summary was read, the run reads 'ran; result not known (exit status hidden)' and backs no 'tests pass' claim; start the command with `set -o pipefail` to make the status count."
- DECISIONS: exit status speaks only when the runner is last in its pipeline (or command starts with set -o pipefail) and the next command is not true or `:`; decided from risk::split (keeps pipes, not &&/;/||), so `cargo test && true` reads as masked and `; echo`, `; exit 0`, `$( )`, `if …; then` are not covered. No summary + status cannot speak -> ok null. Loops watch still goes by exit status.
- CHANGELOG Fixed: piped or `|| true` run with no summary no longer passed: "ran; result not known", claim flagged; pane and review say "stopped", "passed (no counts read)", "failed (exit N)".
- USER_PANES tests slice: ok true/false/null; new row exit_code?; turns row tests "result not known", tests_ok null with tests set. SCHEMA: turns.tests_ok and tests.ok empty when not known.
- Open: db.rs:323 column note stale; search.rs:497 reads NULL tests_ok as "no test ran"; app/src/lib/summary.ts prints counts directly; pane head/trend only look at runs with a summary.

# Version checks batch (5 commits), docs owed (SCHEMA.md and PROTOCOL.md already edited by the batch)
- Schema version 1 -> 2 (sessions.indexer); index::INDEXER = 1; protocol version stays 1; close code 4426.
- SPEC store: "The database records its schema version. A ccboard that finds a version above its own refuses the folder: every command says 'this data folder was written by a newer ccboard (schema N; this one knows M): update ccboard, or point CCBOARD_DIR at another folder' and exits 1, `ccboard serve` does not start, the hook does nothing, and the app runs without a store, records nothing, and says so on the strip. Each session's index row records the indexer version that wrote it; a row from an older indexer is rebuilt from its archive the next time the index is brought up to date."
- SPEC protocol: hello.v / welcome.v are the protocol version; server closes another version with 4426; board stops and says "this page is from another version of ccboard: reload"; unknown frame type, slice or delta op ignored, warned once.
- DECISIONS: newer schema refused, not read-only | serve does not start, app starts without a store | stale = older indexer, not different | hello without v refused (4426) | the app does not re-index at start; CLI query commands and recorder take-over do.
- CHANGELOG: older ccboard no longer runs on a newer folder; after an update archived sessions are indexed again at the first `ccboard` query command (once, can take a while); stale browser tab says reload; strip says when the server has no database and why.
- Troubleshooting: the three messages (newer folder; another version: reload; old sessions' test results wrong after update: run `ccboard sessions` or `ccboard reindex`).
- FEATURES ~1806-1862 still says SCHEMA_VERSION = 1.
- OPEN (owner): app-only users never re-index (no hub-side sweep; needs one owner per data folder first); released 0.2.0 has no check so a downgrade to it still runs; 0.2.0 board retries forever on 4426.
