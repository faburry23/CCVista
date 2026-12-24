# The harsh reviews of 2026-12-23: six reviewers told not to agree

> Six read-only reviewers on the whole app at `def721c` (0.2.0-rc.1), each told to assume
> the work is wrong, to give no praise, and to back every finding with a failing test, a
> measurement or a file and line. Never a status: status lives in [TODO.md](../../TODO.md);
> what is fixed since is in [issues.md](issues.md). The failing tests they wrote are kept
> whole in `handover-patches/review-2026-12-23-*.tests.patch`; the core reviewer's report
> is kept whole in [handover-review-core-report.md](handover-review-core-report.md). The
> other five reports are condensed here from the session.

## 1. The breaker: the fixes of 2026-12-22 (eight findings with failing tests)

1. After `import-ccview`, the retention removes the user's own recent sessions: kept
   sessions count in the archive's size, so a kept import over `archive_max_mb` makes the
   size rule remove every un-kept session older than 24 hours.
2. A redacted export still gives passwords away: `curl -u` after a quoted URL, `-sSu`,
   `-uuser:pass`, `-u "$USER:pass"`, `--password='$…'`, `--db-password=`, JSON text with a
   blank or `&` in the value, JSON inside a shell string; a call's input under a
   secret-named key when it is a number, a list, an object, or the key has a dot. Also seen:
   `Authorization: Token <hex>`, `api-key:`, `PRIVATE-TOKEN:`, `mysql -p…`, `sshpass -p`,
   `docker login -p`, `redis-cli -a`, YAML `password:`.
3. A prompt's webhook post is lost while this hub's own recorder takes the archive over
   (`records` false, `held` true); the hand-approval count and the budget alert likewise.
4. A file `..jsonl` in the archive makes the retention run `remove_dir_all(archive/.)`.
5. The preview reads key files when the session's folder is a hidden folder of home
   (`~/.ssh`, `~/.aws`, `~/.config`), and, with the project at home, anything under
   `~/Library/Application Support` (the desktop app's config holds MCP keys) or `AppData`.
6. A pane with no permission writes the clipboard without limit (1,000 times, 64 MB);
   `settings.get`, `select` and `found` have no rate limit.
7. A pane's statement builds hundreds of MB inside SQLite; an answer inside the 8 MiB limit
   serialises to 48 MiB.
8. The rules of the day replace ordinary text (`--password "the password you chose"`,
   `token_type`, `tokenizer`); the older assignment rule replaces `MAX_TOKENS=4096`.

By reading: an approval notice dropped because any board window is in front is never
repeated (worse since one notice per prompt); `index_file` does not hold the lock while it
indexes; `delete_session` deletes without the lock; the retention's "in use" is this
process's only; `held()` takes a free lock for an instant. Could not break: the notifier's
orders, a lost danger notice, leaked lock files, links, `..` and letter case on the
home-folder rule, the pane history and query caps.

## 2. The core: what the board shows against the truth (28 failing tests)

Whole in [handover-review-core-report.md](handover-review-core-report.md). In short: the
tests pane shows an aborted `cargo test`, a jest or vitest suite that failed to load, and a
run sent to the background as passed, and those back "all tests pass"; `grep "cargo test"`
counts as a run; `make test` and a dozen runners are not seen; claims: 12 of 14 pass claims
missed, 8 of 12 non-claims flagged; risk: 70 of 78 dangerous commands unflagged; parallel
calls counted twice in tool time; a task notification two hours later makes the turn two
hours long; cost $0.00 for a model the saved total does not know; "your turn" for ever with
no live file and no hook; a session id that leaves the archive; search does not cover
command output.

## 3. The board: the help's promises against the code (22 failing tests)

1. The strip clips its own buttons while Claude runs a command with a long first line (by
   reading the CSS). 2. A paused board catches up while the user reads downward. 3. A text
   field swallows every board key, Escape included (notes editor, Home's search, the replay
   bar's go-to field, the pin's seconds). 4. Adding, closing or moving a pane remounts the
   others (expanded entries, scroll, a game, a web page, a user pane). 5. `/` opens a filter
   box in panes with no filter. 6. The strip shows elapsed time only while working. 7. A
   click on a replayed session's own tab does not leave the replay. 8. "saved" and
   "bookmarked" are said before the server answered; notes and marks made offline are
   dropped. 9. After a reconnect the focus jumps to the first pane; a zoom can keep a
   hidden pane focused. 10. With the pane menu open, keys and the menu bar act behind it.
   11. Settings → Keys' "default" can leave two actions on one key. 12. The notes editor's
   new-entry key is always Ctrl+n. 13. With no database the app's window never subscribes.
   14. Search's `y` needs a focused row. 15. A click on an ended Home card does nothing.
   16. Arrows are taken and do nothing in panes without a list. 17. `[`, `]`, `b` act on
   the strip's session. 18. CapsLock turns `f` into `F`; keys die after a click in an
   iframe. 19. An opened diff or command draws every line; messages re-run Markdown per
   frame. 20. A dead server thread or a failed start shows nothing but "disconnected".

## 4. The senior engineer: tests, structure, performance (24 mutations, 9 survived)

Survivors: per-turn cost ×10; no reprice on a cost-state line; sub-agent usage moving the
context gauge; the archive's still-a-prefix check; `tests_failed` written for passing
turns; `system_off` ignored; the status heartbeat's period; history appended to live
events on the board; `tailSeq`. Measured: state building is quadratic in turns (500 turns
0.3 s, 2,000 turns 4.6 s, 4,000 turns 18 s), from the whole cost slice serialised per
Usage event. By reading: no test runs the real webview (the virtualizer is a fake in every
list test); a hidden window's 20 s ping timer against the 60 s silence limit; file and
database work under the hub's one lock (the hourly sweep); a panic in the tick thread
freezes the board while pings still answer; recording stops for good when a log shrinks;
the sessions folder scanned every second per follower; slow requests on the socket's
reader; one thread per query; hub tests on two clocks; the release workflow (no checksums,
no `--locked`, a floating compiler, write permission for the whole job, the tag not tied
to the version); one Mac architecture; constants defined in Rust and TypeScript with no
test tying them; dead code (`parse_with_watchers`, `COMMAND_LINES`, `Options.tail`,
`tailSeq`, `turns.tests_failed`).

Its ten likely first bug reports: the unsigned build ("damaged" on macOS, seen by the
owner the same night); an Intel Mac; reconnects after sleep; cost differing from Claude
Code's; wrong state; "recording stopped"; a slow board on a long session; a pause every
hour with a large archive; Windows and Linux never run by hand; list scrolling.

## 5. The attacker: SECURITY.md's claims against the code

1. Shown: a repository's own git config makes CCVista run a program (`status` ran its
   clean filter, `log` its `gpg.program`). 2. By reading: a pane with "network: none" can
   send the session out by navigating its own frame in a browser tab; a navigation that
   loads no document is not noticed and the frame keeps receiving. 3. By reading: the
   token is a program argument when a browser is opened (other local users). 4. Shown:
   redaction misses common shapes (query parameters, Slack hook addresses, `glpat-`,
   `npm_`, `AccountKey=`). 5. By reading: a token holder deletes sessions, changes
   settings and makes the server POST anywhere through the webhook test (redirects
   followed). 6. Shown: one pane query took 821 MB. 7. Smaller: the install record
   readable by letter case on macOS; no `Host` check; forwarded headers trusted from
   loopback; `/panes/<id>/` needs no token; the data folder is 0755.

Held: path traversal on static and pane files; the WebSocket's origin check; the export
API's token; pane SQL cannot write; a pane's query permission is checked on the server;
install skips links and hidden files; the webhook's body; no raw-HTML sink on the board;
no Tauri command is exposed; `open_url` refuses `file:` and `javascript:`.

## 6. The stranger: would you install it and trust it

README never says CCVista keeps its own copy of every session by default; "never sends
anything back" is false as written (the to-do carry-over; the hook edits Claude Code's
settings); the help's privacy page leaves out the Web page pane and user panes; nothing
answers "why trust an unsigned build" (no checksums, no provenance); the README says
"there is no installer yet" and asks reporters for a git command; the `.dmg` is Apple
silicon only and nothing says so; the CHANGELOG is one 515-line "Unreleased"; "1.0" for
testers with 79 open checks; the tracked `.claude/settings.json` allows `gh pr merge`;
the help reads as a specification; the CLI has no examples and lists internal commands;
first run says the same whether Claude Code is missing or idle; the SDK is not marked
private. To cut or hide before v1, in its view: the Web page pane, `--tailscale` without
`--allow`, the games, the untested Linux and Windows packages. It checked ten help claims
against the code and nine held.
