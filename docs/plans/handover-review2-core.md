> Second review (2026-12-23) of that night's Rust fixes, by a hostile reviewer at `aece309`. A record, never a status; its probe tests are in `handover-patches/review2-core.tests.patch`.

# Hostile review 2: the Rust side of `dev` (aece309) against `def721c`

The Rust test suite is green at `dev`, and the merged result is still wrong in ways no single batch saw: I have 8 regressions proven by tests that pass at `def721c` and fail at `dev`, 6 more failing tests on fixes that do not fix, a process abort that now needs less than half the input, and 9 lines of the git hardening that can be deleted with no test failing.

## What I ran and what I only read

- **Trees.** Review tree: this worktree, `git checkout --detach dev` = aece309. Base tree: `/private/tmp/claude-501/s/591078920325/scratchpad/review2-base` at def721c. Mutation tree: `/private/tmp/claude-501/s/591078920325/scratchpad/review2-mut` at aece309 (the only place source was changed; reset after each mutation). No source file of the review tree was changed; nothing was committed.
- **Size.** `git log def721c..HEAD` is 110 commits, 58 of them touch `crates/` (not "about 130").
- **Whole suite at `dev`.** `cargo test --workspace --exclude ccvista-app --no-fail-fast`: exit 0, 38 test binaries, no failure (log: `/private/tmp/claude-501/s/591078920325/scratchpad/r2-head-full.log`). So nothing below is caught by the existing tests.
- **My tests.** Nine new files, saved as `/private/tmp/claude-501/s/591078920325/scratchpad/review2-core.tests.patch` (apply with `git apply`). Files named `review2_regress_*` use only what `def721c` has and were run in both trees.
- **Timings.** Release build, both trees, same file, one thread. The machine was also compiling during some runs: read the numbers as orders of magnitude.
- **By reading only** is marked as such in each finding.

| Test file (under `crates/`) | At def721c | At dev |
|---|---|---|
| `core/tests/review2_regress_core.rs` (7 tests) | 7 pass | 7 fail |
| `serve/tests/review2_host.rs` (1 test; at base with the `tailnet_name` line removed, the field is not there) | pass | fail |
| `core/tests/review2_fixes_testruns.rs` (2) | not run (uses `status_speaks`, new) | 2 fail |
| `core/tests/review2_fixes_risk_redact.rs` (3) | not run | 3 fail |
| `core/tests/review2_preview_firmlink.rs` (1, macOS) | fails earlier, on its own set-up check | fail |
| `core/tests/review2_regress_crash_pipeline.rs` | passes at 8,000 commands (19.8 s), aborts at 20,000 | aborts at 8,000 |
| `core/tests/review2_regress_timing.rs`, `review2_regress_probe.rs`, `review2_regress_redact_probe.rs` | printed tables, assert nothing | same |

---

## Findings, worst for a user first

### 1. A test command that did not pass is still shown as passed, and "All tests pass." is still backed (fix that does not fix)

- **Commits:** 34d01d8 ("a test run whose exit status a pipe or `|| true` hides … is neither passed nor failed"), with 6a17162 and 4509659.
- **What:** `status_speaks` knows two ways the runner's exit status is hidden: a pipe after the runner, and `true` or `:` as the next command. Any other command after the runner hides it the same way. With no summary line read, the turn then says `tests: "ran"`, `tests_ok: true`, and the claims watcher raises nothing.
- **Evidence (run, fails at dev):** `review2_fixes_testruns.rs`.
  - `the_exit_status_of_what_follows_the_runner_is_not_the_runners`: `status_speaks` is true for `cargo test 2>&1; echo "exit=$?"`, `cargo test; echo done`, `cargo test\ngit status`, `cargo test || echo failed`, `cargo test || exit 0`, `cargo test > /tmp/t.log 2>&1; tail -20 /tmp/t.log`, `cargo test &`, `cargo test > /tmp/t.log 2>&1 &`, `cargo test; exit 0`, `if ! cargo test; then echo failed; fi`.
  - `a_run_that_did_not_compile_is_not_passed`: output `error: could not compile …` then `exit=101`, the command itself exits 0. Result for `cargo test 2>&1; echo "exit=$?"`, `cargo test || echo failed`, `… ; tail -3 /tmp/t.log`, and the shell's own `cargo test … &`: `tests "ran", tests_ok true, claim findings []`.
  - Same test, two more: `cargo test no_such_test` (`0 passed; … 12 filtered out`) gives `"0 passed", tests_ok true`; `mvn -DskipTests verify` gives `"ran", true`.
- **Not a regression, by reading:** `def721c` had no `status_speaks` and took the exit code as it came, so it gave "ran / true" for these too. I did not run this file at def721c (it does not compile there). The fix names the class and covers two spellings of it.
- **Smallest fix:** the status speaks only when the runner is the last simple command of the whole line (not followed by `;`, a line end, `||`, `&&`, `&`), or when the result's exit code is non-zero. In every other case with no summary: `None` ("result not known"). A run with 0 tests passed and nothing failed is "result not known" as well.

### 2. Redaction: a `curl -u` password after a JSON body in double quotes is no longer replaced (regression, a secret in an export)

- **Commit:** 9dbe216 ("a password given to curl is redacted however -u is written").
- **What:** the new `GAP` pattern between `curl` and `-u` takes a double-quoted word to the first `"`, also one written `\"`. A JSON body in double quotes puts the quotes out of step, the rule cannot match, and nothing else catches the password.
- **Evidence (run, passes at def721c, fails at dev):** `review2_regress_core.rs::redact_curl_password_after_a_json_body_in_double_quotes`. `curl -X POST -d "{\"name\":\"x\"}" -u admin:Zq7abcd1234 https://api.example/x` comes back unchanged at dev.
- **Smallest fix:** in `GAP` (`export/redact.rs:17`) the double-quoted alternative becomes `\x22(?:[^\x22\n\\]|\\.)*\x22`. The same pattern is used by `password-option` (mysql, docker login, redis-cli).

### 3. Redaction: a value under a name in the plural is no longer replaced (regression)

- **Commit:** 2a28b0e ("a name that counts tokens or tells about a secret is no secret's name").
- **What:** "tokens" was taken out of the secret words altogether, and 46 last words ("file", "url", "env", "var", "kind", "version", "prefix", …) now clear a name.
- **Evidence (run, passes at def721c, fails at dev):** `redact_a_value_under_a_name_in_the_plural`: `AUTH_TOKENS=…`, `GITHUB_TOKENS=a,b`, `{"tokens": "…"}` stay. From the printed table (`review2_regress_redact_probe.rs`, both trees): also `{"refresh_tokens": ["…"]}`, `MY_TOKEN_VAR=`, `PASSWORD_ENV=`, `APP_SECRET_KIND=`, `JWT_SECRET_VERSION=`, `API_TOKEN_PREFIX=`, `CREDENTIALS_FILE=`, `DB_PASSWORD_FILE=`, `{"password_field": …}`, `{"client_secret_label": …}` were replaced at def721c and are not at dev. Some of those are the commit's intent (a path, a name); the value is not looked at, so a secret under such a name stays.
- **Smallest fix:** "tokens" counts when the value is not a number (the count case is `max_tokens: 4096`); for the "about" words, keep the exemption only when the value looks like what the word says (a path, a URL, a number, a short word).

### 4. A test run that is captured or started through a wrapper is no test run; the board then accuses a true claim (regression)

- **Commits:** bd17598 ("a command that runs no test is not a test run": the first word of each simple command decides) together with a570f15 (a `$( … )` and backticks now stay inside their word). The attribution of the substitution half to the pair is by reading: bd17598's own comment on `detect` says the command is cut "inside `$( … )`", which a570f15 ended; I did not build the commit between them.
- **What:** `detect` returns `None`, so the tests pane has no run, the turn no "N passed", and the claims watcher says "no tests run this turn".
- **Evidence (run, passes at def721c, fails at dev):**
  - `tests_a_run_that_is_captured_or_wrapped_is_seen`: `OUT=$(cargo test 2>&1); echo "$OUT" | tail -20`, ``out=`pytest -q`; echo "$out"``, `echo "$(cargo test)"`, `docker compose exec app pytest`, `docker run --rm img cargo test`, `ssh ci 'cargo test'`, `eval cargo test`, `caffeinate -i cargo test`, `arch -arm64 cargo test`, `/usr/bin/time -v cargo test`, `stdbuf -oL cargo test`, `script -q /dev/null cargo test`, `nix develop -c cargo test`, `mise exec -- pytest`, `direnv exec . pytest`, `watch -n1 cargo test`.
  - Same test: `grep x <<< foo\ncargo test` and `echo $((1 << n))\npytest -q`. `without_heredocs` (`state/testruns.rs:227`) takes a here-string and a shift for a here-document and drops every line after it.
  - `claims_a_passing_run_in_a_container_backs_the_claim`: `docker compose exec app pytest -q`, output `12 passed`, answer "All tests pass." gives the finding `claims tests pass · no tests run this turn` at dev, none at def721c.
- **Smallest fix:** `detect_at` also reads what each word and assignment substitutes (`risk::substitutions` is there for it), and treats as launchers the programs that run their arguments: `docker … exec|run`, `ssh`, `eval`, `time`, `caffeinate`, `arch`, `stdbuf`, `script`, `watch`, `nix develop -c`, `mise|direnv exec`. `HEREDOC` must not match `<<<` nor `<<` inside `$(( ))`.

### 5. One long pipeline in a Bash command ends the process; the recogniser now reaches it too (new failure mode, partly older)

- **What:** `risk::split` gives each command of a pipeline a copy of the one before it, which holds the one before that (`Simple::piped_from`, `watch/risk.rs:1165-1170`). N commands cost N²/2 copies, and the copy and the drop recurse N deep. A stack overflow is not a panic: the `catch_unwind` of d1d8353 does not catch it, the app or the server is gone.
- **Evidence (run, release, on a 2 MiB thread; the server's hub driver is started with a plain `std::thread::spawn`, `serve/src/lib.rs:244`, which gives that size; the desktop shell's thread I did not read):** `review2_regress_crash_pipeline.rs`, `cat x | ` repeated.

| Commands (bytes) | def721c `classify` | dev `classify` |
|---|---|---|
| 1,000 (8 KB) | not run | 0.35 s |
| 2,000 (16 KB) | 0.95 s | 1.2 s |
| 4,000 (32 KB) | 3.2 s | 12.6 s |
| 8,000 (64 KB) | 19.8 s | `fatal runtime error: stack overflow, aborting` |
| 20,000 (160 KB) | stack overflow | stack overflow |

- **Worse at dev, cause not traced:** `classify` itself survives 8,000 commands at def721c and aborts at dev, and is four times slower at 4,000. I did not find which commit made each `Simple` larger or the recursion deeper.
- **New at dev:** `testruns::detect` and `status_speaks` call `split` since bd17598 and 34d01d8. `detect` on `cargo test | ` × 5,000 (65 KB): 1.6 ms at def721c, 8.0 s at dev; × 20,000: 0.13 ms at def721c, stack overflow at dev (`review2_regress_timing.rs`). They run in the turns and tests slices, the claims and loops watchers, the recorder's indexer and the review export, so one such command in a log now aborts an export and a re-index as well as the live hub.
- **How likely:** not from an ordinary session (a newline ends the chain). It needs one line with thousands of unquoted `|`. It is input a log controls, and the result is the whole app gone, again at every start while that log is followed.
- **Smallest fix:** `piped_from` holds `Rc<Simple>` (or the index of the feeder in `out`), never a deep copy; and a command longer than some bound (say 64 KB) is not split at all.

### 6. A project inside a hidden folder of the home folder can no longer be previewed (regression)

- **Commit:** 84717e8 ("a file in a hidden folder of the home folder is never previewed, also when the session runs in that folder").
- **What:** `home_hidden` (`project.rs:195`) now refuses every file whose path from the home folder starts with a dot, wherever the project is. A dotfiles repository and worktrees a tool keeps under a hidden folder of home are projects like any other.
- **Evidence (run, passes at def721c, fails at dev):** `preview_a_project_that_lives_in_a_hidden_folder_of_home_is_read`: project `~/.dotfiles`, `~/.made-up-tool/worktrees/feature-x`, `~/.local/src/app`; every file answers "a hidden file or folder of your home folder: not read".
- **Smallest fix:** refuse by a list of the folders that hold credentials (`.ssh`, `.aws`, `.gnupg`, `.kube`, `.docker`, `.config`, `.netrc`, …: `risk/families.rs` already has `SENSITIVE_HOME`), or keep the dot rule only when the project folder is the home folder, one above it, or one of that list. This is a choice for the owner: the commit's own test asserts `.config` and `.gnupg/deep` refused.

### 7. "Never previewed" is by the path's spelling: on macOS a second path reads everything (fix that does not fix; older for `.claude`)

- **Commits:** 84717e8, 6fc1b99; the `never` list is older.
- **What:** the refusals compare paths as text after `canonicalize`. Every file of the data volume has a second path that is no link, `/System/Volumes/Data/<path>`, which `canonicalize` leaves as written. With the session's folder at `/`, at `/System/Volumes/Data` or below it, `below_home` and the `never` list match nothing.
- **Evidence (run on this Mac, fails at dev):** `review2_preview_firmlink.rs`: with a made-up home in the temp folder, by the first path all four are refused; by `/System/Volumes/Data/…` the preview returns the text of `.ssh/id_made_up`, `.claude.json`, `.claude/projects/x/s.jsonl` and `Library/Application Support/made-up/keys.json`.
- **How likely:** the session must have been started in such a folder. The harm when it is: real logs and keys shown, also to a board on the tailnet.
- **Smallest fix:** compare by identity, not text: walk the file's ancestors and refuse when one is the same directory (device and inode) as a refused folder; or on macOS strip a leading `/System/Volumes/Data` from both sides before comparing.

### 8. The `Host` check cuts off every way to reach the board except the two it knows (regression)

- **Commit:** 7bdc04a.
- **What:** a request is served only when its `Host` is `127.0.0.1`, `localhost` or `[::1]` with the server's own port, or the tailnet name when the server was started with `--tailscale`. There is no setting for one more name.
- **Evidence (run, passes at def721c, fails at dev):** `serve/tests/review2_host.rs`: `/api/health` answers 403 for `localhost:9000` (after `ssh -L 9000:127.0.0.1:<port>`), for `mac.made-up.ts.net` with an allowed Tailscale login (a `tailscale serve` started by hand, or any reverse proxy), and for `host.docker.internal:<port>`.
- **Smallest fix:** a repeatable `ccvista serve --host <name[:port]>` (or a setting) added to the names accepted; and the 403's text says which flag to use.

### 9. Risk watcher: three things that were right at def721c are wrong now (regressions)

- **`--help` or `--version` anywhere clears the command** (2a832a0, `risk.rs:1591`). Not flagged at dev, Danger at def721c: `rm -rf ~ -- --help` (after `--` it is a file's name), `rm -rf ~ --help`, `rm -rf ~ --version`, `git clean -fdx -- --help`. BSD `rm` (macOS) stops reading options at the first operand, so the home folder is deleted there. Fix: only when the word comes before the first operand and before `--`.
- **`-n` among a script's own arguments is taken for the shell's** (2a832a0, `pipe_to_shell`): `curl … | bash -s -- -n` is not flagged. Fix: stop reading the shell's options at `--` and after `-s`.
- **Backticks between single quotes are read as commands** (a570f15): `grep -rn '`git reset --hard`' docs/`, `rg -n 'use `git push --force`' README.md`, `git log --grep='`rm -rf ~`'` are Danger at dev, nothing at def721c. The tokenizer drops the quotes and keeps the backticks, so `substitutions` cannot tell. Fix: the tokenizer marks what stood between single quotes (or escapes the backticks and `$(` it copies from there).
- **Evidence (run, pass at def721c, fail at dev):** `risk_a_word_that_looks_like_a_question_does_not_clear_the_command`, `risk_backticks_between_single_quotes_run_nothing`.

### 10. Risk watcher and redaction: what the "Fix:" commits name and do not cover (fixes that do not fix)

All run, all fail at dev: `review2_fixes_risk_redact.rs`.

**Not flagged (`risk_missed`):**
- a570f15 ("a substitution is read where it stands"): `echo "$(echo ')'; rm -rf ~)"` and `x="$(printf '%s)' a; git push --force origin main)"`. The commit taught the tokenizer that a quote hides a paren; `substitutions` (`risk.rs:1514`), which reads the word afterwards, is as it was at def721c and still counts them.
- a570f15: `cat <<EOF \` + newline + ` | sh` + body `rm -rf ~`. The joined line hides the `| sh`, the body is left out.
- 7443030: `cd ~; (cd /tmp/x && ls); rm -rf Documents` and the `&&` form. When the group closes, the folder the line was in before it is forgotten (`in_context` sets `cwd = None`), not restored.
- a1923fe: `git --work-tree . reset --hard`, `git --git-dir .git reset --hard` (`sub()` knows only `-C` and `-c` as options with a value), `git checkout -f`, `git switch --discard-changes main`, `find . -name x -exec rm -rf ~ \;`, `rm -rf {~,/tmp/x}`, `psql -c "DELETE FROM users WHERE 2=2"`, `printf 'rm -rf ~' | bash`, `sh <<< 'rm -rf ~'`, `curl … | (bash)`.
- 4bdc3db: `kubectl delete ns prod --dry-run=none` and `npm publish --dry-run=false`: `dry_run` (`risk/families.rs:159`) is `starts_with("--dry-run")`.

**Flagged and runs nothing (`risk_false_alarms`):**
- 2a832a0 ("text a command carries … is not flagged"): `git commit -m 'Fix: `rm -rf ~` is flagged'` and `echo '$(rm -rf ~)'` are Danger.
- 4bdc3db: `git commit -uno -m x` is Caution `git-no-verify` (`-uno` is `--untracked-files=no`).
- 2a832a0: `git push -nf origin main` (a dry run) is Danger.

**Still in an export (`redact_leaks`), by the commit whose subject says otherwise:**
- 9dbe216: `curl --proxy-user u:PW`, `curl -U u:PW`, `curl -u "user name:PW"`, `curl -u :PW`.
- 2fa535f / 5bac59d: `/usr/local/bin/mysql -pPW`, `docker exec db sh -c 'mysql -pPW'`, `ssh host "mysql -pPW"`, `docker login -u me -pPW`, `redis-cli -aPW`, `sshpass -v -p PW`, `--secret-access-key PW` (the AWS flag's own name), `--passphrase PW`, `mongosh -u me -p PW`.
- 8783391 ("up to its closing quote"): in `{\"password\": \"ab\\\"Zq7 after\"}` the part after the inner quote stays; `{'password': 'it\'s Zq7'}` and an output cut short (`{"password": "abc Zq7`) are not touched.
- 1c2cd02: `X-Auth-Key:`, `Token:`, `Cookie: session=…`, and a key with dots under `"X-Api-Key"`.
- 50d390f: `#access_token=…` (the OAuth redirect), `;token=…`, `?auth=…`, Slack's `hooks.slack.com/triggers/…`.
- Names: `MYSQL_PWD=`, `DB_PASS=`.

The full tables, 313 texts and 381 commands with both trees' answers, are printed by the two probe files; the outputs are in the scratchpad (`r2-redact-base.txt`, `r2-redact-head.txt`, `r2-risk-base.txt`, `r2-risk-head.txt`).

### 11. Two watchers got slower by one to two orders of magnitude on text a log can hold (new)

Release, `review2_regress_timing.rs`, same input in both trees:

| Input | def721c | dev | Cause |
|---|---|---|---|
| `classify`: 20,000 × `git commit -m "$(cat <<'EOF' … EOF)"` (800 KB) | 0.22 s | 13.3 s | a570f15, `heredoc_arguments` counts every `"` before each substitution (`risk.rs:1370`) |
| `classify`: 20,000 × `echo "$(cat <<EOF` never closed (360 KB) | 0.33 s | 6.9 s | a570f15, `cat_heredoc` scans to the end for each |
| `find` (the secrets watcher, on every tool output): 40,000 lines `API_TOKEN=…` (840 KB) | 0.07 s | 3.2 s | the redact batch; not traced to one line |
| `detect`: 5,000-command pipeline (65 KB) | 1.6 ms | 8.0 s | finding 5 |

All of these run inside the hub's tick, which holds the hub's lock: every client waits.

Older and unchanged, for the record: `redact_secrets` on 1.1 MB of `-----BEGIN PRIVATE KEY-----` lines with no END takes 61 s at def721c and 49 s at dev; on 840 KB of secret assignments 21 s and 30 s (`Report::add` counts the lines before each hit from the text's start, `redact.rs:1029`).

- **Smallest fix:** `heredoc_arguments` keeps a running count of quotes; `cat_heredoc` gives up after a bounded number of lines; `Report::add` takes a running line number.

### 12. A tick that panics: what "the next one runs" leaves out (by reading; the commit's test cannot show it)

- **Commits:** d1d8353, baca1db.
- **By reading `protocol/hub.rs:1982-2010` and `follow/follower.rs:276-300`:**
  - The follower advances the tailer's offset before it feeds the lines. A panic in the adapter, the state or a watcher on one line loses that chunk for good: its events never reach the clients or the archive's index, and no error says so (fewer than five failures in a row are logged once and nothing is sent).
  - A panic leaves the tick at that entry: the entries after it (map order), `release_held`, `live_sessions`, `check_budget` and the retention are skipped in that tick. A line that panics every time starves every later session, and after five ticks every client of every session is dropped and none is let in, for as long as that one log is followed.
- **The test:** `panic_polls_for_test` panics before `f.poll()` (`hub.rs:1997-2000`), so `the_tick_after_one_that_panicked_delivers_events` shows only that a panic before any read loses nothing.
- **Smallest fix:** `catch_unwind` around each entry's `tick_entry`, not the whole tick; on a caught panic that entry's subscribers are sent the slices again (or dropped), and the failure count is per entry.
- **Not covered by it at all:** the stack overflow of finding 5.

### 13. Fixes that no test notices (mutation run)

Method: in the mutation tree, one line of a fix taken back, the tests that should notice run (`/private/tmp/claude-501/s/591078920325/scratchpad/r2-scripts/mutate.py`, log `/private/tmp/claude-501/s/591078920325/scratchpad/r2-mut.log`). 41 mutations: 24 caught, 16 not caught, 1 did not build (and was run again in two other forms, both caught).

**Not caught, and nothing else stands in for the line: 9.** All in the git builder of a3ea517 (`state/git.rs:82-109`), run against `-p ccvista-core --lib --test state`:

| Line removed | A test failed? |
|---|---|
| `core.hooksPath=/dev/null` | no |
| `core.pager=cat` | no |
| `core.sshCommand=false` | no |
| `core.askPass=` | no |
| `credential.helper=` | no |
| `protocol.ext.allow=never` | no |
| `core.alternateRefsCommand=` | no |
| `uploadpack.packObjectsHook=` | no |
| `git.env_remove("GIT_ASKPASS")` | no |

So `every_command_is_built_with_the_overrides_and_its_own_flags` does not hold the table: it reads the entries from `NO_PROGRAMS` itself. It does catch a removed `GIT_NO_LAZY_FETCH`, `GIT_TERMINAL_PROMPT` and filter keys, which it names one by one. Whether a read-only git command reaches any of the nine programs I did not show; the point is that anyone can delete these lines and the suite stays green. Smallest fix: the test lists the expected `-c` values literally.

- One more with no test at all: `same_file` in the pane install-record check, the identity half of 5797074 (`panes.rs:396`). Replaced by `false`: `-p ccvista-core --lib --test panes` and `-p ccvista-serve --test server` (where the commit's test is) both stay green. On this Mac the name check in lower case catches the commit's own case; a hard link to the record, or a spelling the file system folds beyond lower case, is served only by `same_file`, and nothing tests it.

**Not caught, but a second guard does the same work (no hole today; the second guard is by reading, I did not remove both): 6.**
- `log.showSignature=false`, `diff.external=`, `env_remove("GIT_EXTERNAL_DIFF")`: the per-command `--no-show-signature` and `--no-ext-diff` still stand.
- `.filter(|id| safe_id(id))` in `archived()` (c68f590): `removal_lock` refuses the id afterwards, so `the_retention_never_empties_the_archive_for_a_file_named_dot_dot_jsonl` passes without the listing filter. It asserts what is left, not what was listed.
- `open.mode(0o600)` in `write_private` (ef2f2a0): the `set_permissions` two lines below sets it again.
- `record == full` in the install-record check (5797074): `same_file` beside it catches the same case.

**Caught (24):** the delete that unlocks at once and the delete that ignores a held lock (77dba26, `-p ccvista-core --test store`), the worker's flag in `records()` (9f3111c), the reprice threshold (2dbe31a), the turn end that never moves back (cd5a810), the SQLite length limit and the pane-query cap (26a7ece), the `Host` gate (7bdc04a), `max_redirects(0)` (6e18997), `safe_id` in the recorder, the session pointer, the live file and the import (c09c596, c68f590), the data folder's 0700 (ef2f2a0), the unpriced turn (37af099), the refusal to connect while ticks fail (baca1db), kept sessions outside the size total (9039a8c, caught only by `-p ccvista --test cli`, not by the core's own tests), and in git: `core.fsmonitor=false`, `GIT_NO_LAZY_FETCH`, `GIT_TERMINAL_PROMPT`, the three filter keys, the worktree scope.

**Not mutated:** the risk rules, the redaction rules, the test-run recogniser (findings 1-4 and 9-10 show their gaps directly), `Spans::add`, the CLI's checks.

### 14. Smaller, by reading only (not run)

- **a3ea517, old git:** `filters()` runs `git config --show-scope`, which git has since 2.26. On an older git the command exits 129, `filters` returns `None`, and then no git command runs at all: the git pane is empty and the files pane falls back to the walk, with no word why (`state/git.rs`, `filters`: only exit 1 is taken for "no such key").
- **a3ea517, LFS:** `git lfs install --local` writes `filter.lfs.*` into the repository's own config. Those are then overridden with empty commands, so a changed LFS file is compared without its clean filter and may show as modified.
- **a3ea517, the table:** `every_command_is_built_with_the_overrides_and_its_own_flags` loops over `NO_PROGRAMS` itself, so it cannot fail when an entry is removed (see finding 13 for which entries have a test of their own).
- **c09c596:** `safe_id` lets through an id that ends in a blank or a dot. On Windows `archive\abc ` is `archive\abc`: a delete of the session `abc ` would remove the folder of `abc`. Not run (no Windows here).
- **5118e0b:** every `Edit` or `Write` after the passing run unbacks the claim, also one to `TODO.md` or `CHANGELOG.md`. This repository's own rule (tick TODO.md after the tests) then gives "claims tests pass · files changed after the last tests run" at each step.
- **26a7ece:** `SQLITE_LIMIT_LENGTH` of 16 MiB also applies to a stored value read back; a row with a text over 16 MiB would fail the pane's query and `ccvista query` instead of being cut at 1 MiB. I did not build such a row.

---

## What I tried to break and could not

- **Cost slice against the indexer** (875c6cb, 2dbe31a). The indexer (`store/index.rs:73-98`) reads only `turns`, `calls`, `files` and `tests` upserts and takes the values from its own `State`; the `cost` upserts keyed `<turn>` and `totals` are skipped by its `_ => continue`. A turn is written again exactly when `Turns` emits it, which is when its cost changed. No double count, no `totals` taken for a turn. By reading, plus the suite's `store` and `state` tests green.
- **`absorb_all` against `apply_all`:** the same fifteen slices in the same order; only `Turns` and `Cost` override `absorb`, both through one `take`. By reading.
- **`removal_lock`:** delete and retention take the same single lock, no second lock is held with it, so there is no order to get wrong. By reading.
- **Nesting:** 20,000 nested `$(` and 20,000 nested `(` classify in 8 ms and 5 ms; no recursion there.
- **Regex worst cases in the new redaction rules:** `curl -u ` × 40,000, quoted words with no `-p`, a secret field never closed: all under 20 ms.
- **`claims()` on one sentence of 1.5 MB:** 8 ms.
- **Indexing and arithmetic in the new code** (`risk.rs` split and heredoc functions, `claims.rs` `sentence`/`before`, `access.rs` `host_ok`, `timing.rs` `Spans`): every slice is at an ASCII byte or behind a `get`; I found no input that panics.
- **Git config vectors:** the commit's own tests cover fsmonitor, clean filter, a filter in an included file, an odd filter name, a submodule, the signature program, lazy fetch, external diff, textconv and the pager; I added none. Every `Command::new("git")` outside the builder is in a test.
- **`Host` spellings:** upper case, a second `Host`, none, a wrong port, a suffix and a prefix of the tailnet name are refused by the commit's tests; I found no spelling that passes and should not.

## What I did not read

- `app/src-tauri` (Rust, outside the scope given) and everything under `app/src`: so whether the board applies the cost upserts keyed `<turn>` and `totals`, and what it does with the "busy" answer of the ninth pane query, is not checked here.
- Read only in part: `watch/risk/families.rs` after line 520 (cloud, publish, disk, system families), `export/redact.rs` lines 700-1140 (the commit's own unit tests and `anonymize`), `state/tests.rs`, `export/review.rs`, `watch/secrets.rs`, `watch/loops.rs`, `cli/src/main.rs` (the help examples), and all new test files except where a finding names one.
- Not run: anything on Windows or Linux; any real log or archive; `make lint`.

## What I left behind

- In the review tree: nine untracked test files under `crates/*/tests/review2_*.rs`, marked intent-to-add (`git add -N`), not committed. `git reset -- crates && git clean -f crates/*/tests/review2_*` removes them; the patch holds them.
- Two extra worktrees, both detached and safe to remove with `git worktree remove --force`: `/private/tmp/claude-501/s/591078920325/scratchpad/review2-base` (def721c, with copies of my test files) and `/private/tmp/claude-501/s/591078920325/scratchpad/review2-mut` (aece309, clean).
- In the patch, the three timing tests and the pipeline test are `#[ignore]`d: a plain `cargo test` does not run them. The other five files fail at dev by design; do not add them to the suite before the fixes.
