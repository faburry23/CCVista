> Second security review (2026-12-23) of that night's defensive fixes, at `aece309`: per fix, holds or not, with evidence. A record, never a status; its probe tests are in `handover-patches/review2-security.tests.patch`.

# Second security review: the defences of 2026-12-23, checked

Branch `dev` at aece309 (110 commits past def721c), detached in a worktree. No source file
changed. Tests are in five new files, not committed; the patch is
`/private/tmp/claude-501/s/591078920325/scratchpad/review2-security.tests.patch`
(apply with `git apply`). How to run them, and what to expect:

| Command | Time | Result |
|---|---|---|
| `cargo test -p ccvista-core --test review2_sec_git -- --test-threads=1` | 20 s | 9 pass |
| `cargo test -p ccvista-core --test review2_sec_files` | 1 s | 4 pass, 3 fail |
| `cargo test --release -p ccvista-core --test review2_sec_query` | 50 s after the build; takes 1.5 GB of memory for 4 s and 9 cores | 3 fail |
| `cargo test --release -p ccvista-core --test review2_sec_redact -- --test-threads=1` | 8 minutes after a 7-minute release build. Never in a debug build: I stopped that after 10 minutes. `REVIEW2_BYTES=200000` makes the timing test 17 s | 1 pass, 2 fail |
| `cargo test -p ccvista-serve --test review2_sec_serve` (needs `app/dist`) | 2 s | 4 pass, 1 fail |

Everything ran against made-up repositories, temp folders and 127.0.0.1 listeners.

Each line says RAN (I ran it and saw the result) or READ (from the code only).

| Fix | Verdict |
|---|---|
| 1. Git | holds on both gits of this Mac; on git older than about 2.31 the filters would run, older than about 2.45 a partial clone fetches (READ; versions from release notes, not run) |
| 2. Host check | holds; one neighbour left: the Origin check still trusts `X-Forwarded-Host` |
| 3. Webhook redirects | holds |
| 4. Pane install record | holds |
| 5. Pane queries | does not hold: the 5 s limit and the memory limit are both passed, and eight long queries refuse every pane |
| 6. Data folder mode | holds for a new folder; a folder made before the fix stays 0755 with 0644 files in it; the temp fallback takes a link |
| 7. Preview refusals | holds for case, links, `..`; does not hold for the data volume's second name on macOS |
| 8. Redaction | no panic; `glpat-` still leaks, and eight more shapes with a clean rule; one rule takes 39 s for 1 MiB (2.7 s for 200 KB) |
| 9. Archive ids | holds (READ) |

## 1. Git (a3ea517): holds; gap on older git

RAN `crates/core/tests/review2_sec_git.rs`, 9 tests, all pass, with git 2.98 (Homebrew, the
PATH's) and again with `/usr/bin/git` 2.54 (Apple Git-157, what an app started from the
Finder finds). Each scenario plants a marker script in the repository's own config and
runs `GitRead::read` (rev-parse, config, status, log) and `project::files` (ls-files). Each
read must also have read: the refresh has `ok`, a branch and at least one changed file,
and the file list holds a tracked file of a dot-folder (the fallback walk would not), so
"no marker" is never "no git command ran". A control runs the same three commands with
plain git and prints whether the marker fires: with git 2.98, 25 of 29 fire (the four
that do not: two filter names an attribute cannot carry, the diff drivers under
`--shortstat`, the aliases and pagers); with Apple's 2.54 the hooks control does not fire
either. `core.fsmonitor = true` has no control (plain git would start the daemon). None
fires through CCVista. Covered:

- `core.fsmonitor`: a script, with hook version 2, in an `include.path` file, in an
  `includeIf gitdir:` and an `includeIf onbranch:` file, and `= true` (no daemon started).
- Hooks in `core.hooksPath` and in `.git/hooks`; aliases for the five commands; `core.pager`,
  `pager.<cmd>`, `core.editor`, `core.askPass`, `credential.helper`, `core.sshCommand`,
  `core.gitProxy`, `core.alternateRefsCommand`, `diff.external`, `status.submoduleSummary`.
- Filters: clean, smudge, `required`, process; names `a=b`, `with.dot`, `ünï`; in an included
  file, an includeIf file, `config.worktree`; attributes from `.gitattributes`,
  `.git/info/attributes`, `core.attributesFile`; `merge=` and `diff=` drivers.
- A linked worktree's own config, a folder below its top, a folder inside a hostile
  repository (discovery walking up).
- `diff.<driver>.command`/`textconv` under `log --shortstat` (does not fire with plain git
  either); a commit with a `gpgsig` header under `log.showSignature` with `gpg.format`
  openpgp, ssh and x509.
- A submodule with a changed file, its own fsmonitor and filter, `submodule.sub.ignore=none`.
- A bare repository's folder inside a repository, with `core.worktree`, as the session's
  folder and a folder inside it (`safe.bareRepository` is not set by CCVista; the overrides
  cover it).
- A partial clone whose remote is `ext::<script>` with `remote.origin.uploadpack` set.
- `GIT_TEST_ASSUME_DIFFERENT_OWNER=1`: git itself refuses the repository (CCVista passes
  no `safe.directory`).

READ `grep -rn 'Command::new("git")' crates`: three places. `state/git.rs:98` is the
builder; `project.rs:261` is inside a test; `cli/build.rs:6` runs at build time in
CCVista's own checkout. No bypass.

READ, the gap: nothing checks git's version, and nothing here ran on an older git. What
the fix needs, from git's release notes (fetched; they describe the features, not always
by name): 2.26.0 "git config learned to show in which scope … each config setting comes
from" (`--show-scope`); 2.31.0 "two new ways to feed configuration variable-value pairs
via environment variables" (`GIT_CONFIG_COUNT`); 2.45.0 "git --no-lazy-fetch cmd" (the
notes do not name `GIT_NO_LAZY_FETCH`, and 2.44.0's do not mention lazy fetching; whether
maintenance releases carry it I did not check). So, not run:
- Older than 2.26: `filters()` gets exit 129, returns `None`, no git command runs. Fails
  closed.
- 2.26 to 2.30: the filters are listed, `GIT_CONFIG_COUNT` is ignored, `git status` runs
  them. Fails open.
- Older than 2.45: a partial clone's `log --shortstat` fetches; `core.sshCommand=false` and
  `protocol.ext.allow=never` still apply, `remote.<name>.uploadpack` on a local path does not.
Smallest correction: probe once, not a version number: run
`GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=ccvista.probe GIT_CONFIG_VALUE_0=1 git config --get ccvista.probe`
and `git --no-lazy-fetch version`; when either fails, run only `rev-parse` and say in the
git pane that a newer git is needed.

READ, small: `project.rs:55` runs `ls-files` with `.output()` and no time limit, where
`state/git.rs` kills after 10 s. `docs/SECURITY.md` "What never happens" still names only
`core.fsmonitor` and `core.hooksPath`.

## 2. Host check (7bdc04a): holds

RAN `review2_sec_serve.rs::only_the_servers_own_names_are_answered` (passes): 29 Host
values on four routes (health, page, a pane's file, the upgrade). Answered:
`127.0.0.1:<port>`, `localhost:<port>`, `LOCALHOST:<port>`, `[::1]:<port>`. Refused 403:
trailing dot (`localhost.`, `127.0.0.1.`), `127.1`, `0.0.0.0`, `2130706433`,
`[::ffff:127.0.0.1]`, `[::ffff:7f00:1]`, port omitted, `:0<port>`, `:+<port>`, userinfo
before or after (I read the printed table: every such row is 403; a Host padded with a
blank is trimmed by the HTTP parser and answers 200), `…:<port>.evil.example`, comma lists, a tab, two Host headers in either
order, HTTP/1.0 and HTTP/1.1 with no Host, `X-Forwarded-Host`/`Forwarded` alone, an
absolute-form target with a foreign Host.
RAN `behind_tailscale_only_the_tailnet_name_is_added` (passes): the name, upper case and
`:443` answered; trailing dot, `:80`, `:<port>`, a suffix, a subdomain, the short name, a
tailnet IP refused.

Observed, not failures:
- `GET http://evil.example/api/health` with `Host: 127.0.0.1:<port>` answers 200. No
  browser sends that form to an origin server.
- The tailnet name with no proxy headers answers 200 with no login: a local request.

Gap, RAN `a_forwarded_host_does_not_make_a_foreign_origin_the_boards` (FAILS): the upgrade
with `Origin: https://evil.example` and `X-Forwarded-Host: evil.example` gets 101, on a
server with no proxy. `access.rs:21` (`origin_ok`) takes `x-forwarded-host` before `host`
from anyone; the fix's own comment says of `host_ok` "the headers a proxy adds prove
nothing here". A browser page cannot add that header to a WebSocket and the token is
still needed, so this is the first review's "forwarded headers trusted from loopback",
still open, not a new hole. Smallest correction: `origin_ok` takes the forwarded host only
when `tailnet_name` is set and the forwarded host equals it.

Legitimate uses now refused (READ): the app's window (`http://127.0.0.1:<port>`),
`panes dev` and `ccvista serve --port` name the server and pass. Refused: the board
through `ssh -L 8080:127.0.0.1:<port>` (Host `localhost:8080`) or any reverse proxy other
than `tailscale serve`. No document promises those.

Not checked: which `Host` `tailscale serve` really forwards. The fix assumes the tailnet
name with no port or `:443`; if it sends `127.0.0.1:<port>` the board still works, if it
sends anything else `--tailscale` is broken. Needs one run on a tailnet.

## 3. Webhook (6e18997): holds

RAN `neither_post_follows_a_redirect_of_any_kind` (passes): for 301, 302, 303, 307, 308 and
300 with a `Location` to a second loopback listener, `test_post` returns `Ok(<status>)`
and the alert's post on `WebhookShell`'s thread asks once; the second listener gets no
connection. The 3xx body (HTML) is not read.
RAN: `test_post` refuses `file:`, `ftp:`, `javascript:`, `//host`, a leading blank,
`HTTP://` and the empty string before any connection.
READ: the diff changes only the agent. The alert's post has no scheme check of its own
(ureq takes http and https only). Posting straight to a loopback or private address is as
before: a token holder still makes the server POST the fixed body anywhere.

## 4. Pane install record (5797074): holds

RAN `review2_sec_files.rs::the_install_record_is_served_under_no_spelling_and_no_link`
(passes) on APFS: 23 paths through `panes::file`, none served: upper and mixed case, the
long s (`ccvista-inſtall.json`, which APFS folds to the record), trailing dot, blank and
slash, `lib/../`, `./`, a hard link and two symlinks to the record added after install, a
symlink to a file outside, a symlink to the folder above, a symlink to a hidden file and
to a hidden folder, `.hidden`, `%2ehidden`, `::$DATA`, a NUL.
RAN `a_panes_own_file_under_the_records_name_gives_it_nothing` (passes): a source folder
carrying `CCVISTA-INSTALL.JSON` or `ccvista-inſtall.json` with `"query": true` installs
with nothing accepted.
RAN over HTTP in `what_held_before_still_holds` (passes): the same with `%2e`, `%2E`,
`%252e`, `%2D`, `%00`, `%20`, `%C5%BF`, `..%2f`, `..%5c`.
READ, Windows: `canonicalize` returns the name as stored, so case, trailing dots and
blanks and 8.3 names reach `is_install_record`. `good_path` lets `:` through; whether
`canonicalize("ccvista-install.json::$DATA")` returns the name without the stream I could
not run. `same_file` is always false there. Smallest correction: `good_path` refuses `:`.

## 5. Pane queries (26a7ece): does not hold

RAN `crates/core/tests/review2_sec_query.rs`, 3 tests, all FAIL, in a debug and in a
release build. The figures below are the release build's.

a. The time limit. `SELECT instr(hex(zeroblob(n)), hex(zeroblob(n/2)) || '1')`, alone:
   n = 100,000 → 1.1 s, 200,000 → 4.5 s, 400,000 → 19.6 s, each answered `Ok([[0]])`
   (debug: 2.0, 9.0, 35.1 s). The limit is 5 s. It is a progress handler SQLite asks
   between the steps of its program; one `instr` is one step, and it compares about n²/2
   bytes. `one_function_call_does_not_outlast_the_time_limit` (n = 400,000, beside the
   two other tests): "a query ran 47.2 s (the limit is 5s) and answered Ok". The 16 MiB
   limit allows n = 8,000,000: 400 times the 400,000 case by the same square, about two
   hours (not run). `replace` reads the same way (not run). `LIKE` is not such a case:
   three `%` over 2,000 zeros took 3 ms.
b. Starvation. `eight_long_queries_do_not_refuse_every_other_pane_past_the_time_limit`:
   pane `heavy` sends eight such queries; 7 s later pane `light` asks `SELECT 1 + 1` and is
   answered "busy: too many queries are running"; 0 of the eight were over; they ended
   after 47 s. With (a) at full size the places stay taken for hours. One pane fills all
   eight: the board's limit is four open per frame (`LIMITS.query.open`), an open query
   stops counting after 30 s (`waitMs`), so one frame has eight running after 30 s; two
   leaves of one pane, or two windows, have eight at once (READ, `useBridge` keeps `asked`
   per leaf).
c. Memory. `one_row_of_many_built_values_does_not_take_hundreds_of_megabytes`: one row of
   32 columns of `hex(zeroblob(8000000))` made the process 1,501 MiB larger in 3.7 s
   (debug, alone: 1,164 MiB in 8.0 s) and was then answered "larger than 8 MB". The limit is per value; a row holds every column
   at once and SQLite allows 2,000. The first review's 821 MB is still reachable.

READ: the slot is a drop guard owned by the worker's closure: given back when the query
ends, panics (the workspace does not set `panic = "abort"`) or the thread cannot start. A
client that disconnects does not free it: the worker runs to its end. `json_len` matches
serde_json's escapes. The `LIMIT_LENGTH` is restored after the query.

Smallest corrections:
- `SQLITE_LIMIT_COLUMN` to about 100 and `SQLITE_LIMIT_LENGTH` lower. The trade-off of
  the second: the limit also refuses a stored value longer than it, where today a long
  text is cut at 1 MiB and answered; at 2 MiB (c) is bounded at 200 MiB a query and (a)
  is 64 times shorter, about two minutes. I did not check how long the stored texts are.
- For (a) itself: refuse `instr` and `replace` on the pane's connection with an
  authorizer, or accept minutes and make the cap per pane (at most 4 of the 8 for one
  pane id), so a pane starves only itself.

The board's `LIMITS` (READ `app/src/userPanes/index.tsx`, not run):
- Counts are per frame element; a pane cannot make a new one. Its own navigation is the
  second load: the frame is marked failed and nothing is taken from it. `hello` resets
  nothing. A nested frame's messages are dropped (`e.source` is not the pane's window).
- Two leaves of one pane each have full limits: twice of everything.
- The `copy` gate passes when the pane is the board's focused pane or the frame is
  `document.activeElement`. Open question, not run and not something jsdom can show:
  whether a script in a sandboxed frame that calls `focus()` on one of its own elements,
  with no click, makes the frame the board's active element in the app's webview and in
  a browser. If it does, the gate is only the 3-a-second limit.

## 6. Data folder mode (ef2f2a0): holds for a new folder

RAN, 28 runs of the `ccvista` binary, each with `CCVISTA_DIR` naming a folder two levels
below one that did not exist, umask 022. Fifteen made the folder, all 0700: `sessions`,
`grep`, `stats`, `history`, `approvals`, `export`, `serve`, `reindex`, `config export`,
`config import`, `debug on`, `clean --archive-days`, `hook` (a SessionStart payload), and
`status` and `sessions` with `CCVISTA_DEBUG=1`. Ten ran and made nothing: `status`,
`clean`, `query`, `ps`, `init`, `audit`, `import-ccview` (nothing to import), `panes
list`, `debug send`, `follow` (no session). Three did not exercise their writer: `panes
dev` (my folder had no manifest), `dump-frames` and `serve --record` (my usage errors).
`server.json` left by that `serve` is 0600 (seen with `stat`). No session was recorded in
these runs, so the archive's creators are READ only.
READ: creators that skip `make_app_dir` (`archive.rs:196`, `362`, `543`;
`cli/import.rs:23`, `124`) run after the database is opened, which calls it. The umask can
only narrow 0700. The folders above are made as any folder.

Gaps:
- RAN `a_data_folder_made_before_the_fix_keeps_its_files_from_other_users` (FAILS): "the
  data folder stays 755 and a diff written into it is 644". Every install older than the
  fix, the owner's included, keeps a 0755 folder, and `write_atomic` (`private = false`)
  makes `diffs/*.diff` (session content), the hook's `sessions/*.json`, debug logs and
  pane files by the umask. The archive, the database and `server.json` are 0600 by
  themselves. Smallest correction: when the folder is CCVista's default one (not
  `$CCVISTA_DIR`), `make_app_dir` sets 0700 on it once; or the diffs are written private.
- RAN `a_data_folder_somebody_else_made_is_not_taken` (FAILS): "make_app_dir took a link
  to a folder open to all (777) as the data folder: Ok(())". Only the temp fallback
  (`ccvista-<user>` in a shared `/tmp`, no home folder; not macOS, whose temp folder is the
  user's own). There another user who makes the name first reads everything written, and
  `write_private` follows a link named `server.json` and truncates its target (READ). The
  code's comment says the owner is not checked. Smallest correction: in the fallback only,
  refuse a folder that is a link, is not the user's, or is open to others.

## 7. Preview refusals (84717e8, 6fc1b99, 5850b45): one bypass

RAN `spellings_links_and_dots_do_not_reach_a_secret_of_the_home_folder` (passes): seven
made-up secrets (`.ssh/id`, `.claude/.credentials.json`, `.claude.json`, `.netrc`,
`Library/Application Support/ccvista/server.json`, `…/Claude/config.json`,
`Library/Keychains/…`), with the session in the home folder and in the folder above it:
as they are, upper case, through `..`, with a long s, the home folder's own name in upper
case, a symlink in the project, a linked folder, a home folder given as a link. None
shown. macOS's `realpath` returns the stored spelling, which is why case does not pass.

RAN `the_data_volumes_other_name_does_not_reach_a_secret_of_the_home_folder` (FAILS, 21
lines): `/System/Volumes/Data/<path>` is the same file as `/<path>` and `canonicalize`
leaves it as asked. For a session in `/`, or in the home folder or the folder above it
named that way, all seven are shown, `.claude/.credentials.json` among them ("a session
in /: .claude/.credentials.json showed "MADE-UP-CREDENTIALS""). Both the home rules and
the older `never` list compare path text. It needs such a session and a client that sends
that path (a token holder; the listing of `/` could also offer it). The `never` half was
so before the fix too. Smallest correction: compare by file identity: walk the real
path's ancestors and treat one whose device and inode are the home folder's (or a `never`
folder's) as that folder. RAN `stat -f '%d:%i'` on both names of one folder: the same
pair.

RAN, printed: a hard link in the project to `~/.ssh/id` is shown. A hard link is the
file; only the same user can make one; git cannot carry one. No clean rule.
READ: not in the lists: `~/Library/Preferences`, `HTTPStorages`, `Accounts`, `Safari`;
Linux `~/snap/<app>/` (not hidden, holds application data).

## 8. Redaction (50d390f and the five before it)

RAN in a release build, `crates/core/tests/review2_sec_redact.rs`.

No panic: 20,000 texts joined at random from 65 pieces (secret starts, other scripts,
quotes, the user's name) through `find`, `redact`, `redact_secrets`, `redact_document`.

Shapes (`common_shapes_are_redacted` FAILS: 20 of 31 keep their secret; the export's
default, `redact` with the random-token rule). Those common in real use with a clean
rule:
- `glpat-…` (GitLab): the first review named it and no rule was added.
  `\bglpat-[A-Za-z0-9_\-]{20,}`.
- `xapp-…` (Slack app token; the Slack rule has `xox[abposr]`) and `dop_v1_<64 hex>`
  (DigitalOcean; hex is exempt from the random-token rule): a prefix rule each.
- `_authToken=<uuid>` in `.npmrc` (older npm tokens): the name is not upper case and the
  line starts with `//`.
- Kubernetes and compose YAML: `- name: DB_PASSWORD` then `value: …` on the next line.
- `Cookie:` and `Set-Cookie:` headers: the value up to `;` or the quote.
- `password=` inside a line in lower or mixed case: `…;Password=x;…` (ADO.NET),
  `host=db password=x` (libpq), `export api_key=x`, `db_password=x ./run.sh`. The
  assignment rule wants an upper-case name; `secret-setting` wants the line's start.
- `.netrc`: `login ana password x`.
Left out as not clean or not common enough: a form body's first field, a hex key named
only in prose, `-passin pass:`, `htpasswd -b`, `SSHPASS=`, `auth=('user', 'pw')`.
Redacted already (mostly by the random-token rule): Hugging Face `hf_` and Vault `hvs.`
with values of real length and mix (my first, less random values leaked), PyPI, Docker,
Google client secret, SendGrid, Telegram, Discord, a token as a URL's user, the AWS
secret, a PGP private key block.

Time (`no_text_takes_long` FAILS), 1 MiB each, release:

| Text | find | redact |
|---|---|---|
| plain prose | 0.01 s | 0.015 s |
| `-----BEGIN PRIVATE KEY-----` and a newline, repeated | 39.2 s | 18.7 s |
| the same on one line | 46.0 s | 82.1 s |
| `AKIA…` ids, blank between | 4.0 s | 7.3 s |
| `AKIA…` ids, a line each | 4.4 s | 42.6 s |
| `DB_PASSWORD=…` lines | 2.7 s | 23.8 s |
| `password: …` lines | 3.0 s | 38.6 s |
| `"token": "…"` fields | 2.9 s | 8.2 s |
| long random tokens | 0.2 s | 6.0 s |
| the `curl`/`mysql`/`docker login`/`redis-cli` gap rules, headers, flags, e-mails | under 0.2 s | under 0.2 s |

- The private-key rule (`.{0,8000}?` between the markers) costs 8,000 states a byte.
  `find` is what the secrets watcher runs for every prompt, Bash command and written
  file (no size limit; READ) and for the first 200,000 characters of a tool result. RAN
  at 200,000 bytes: find 2.7 s, redact 2.7 s (6.4 s on one line); every other case under
  1 s there. A file of key markers that Claude reads or writes holds whichever thread
  runs the watcher that long (I did not trace which, nor run it through the hub). Correction: find `BEGIN … PRIVATE KEY-----` with a plain search and
  look for the END in the next 8,000 bytes.
- Many hits: `Report::add` counts the newlines from the text's start for every hit and
  `find` compares every span with every earlier one. Correction: count lines once, in
  order; keep spans sorted.

## 9. Archive ids: holds (READ, not run)

Every id that becomes a path, by source:
- Hook payload: `cli/hook.rs:97` `safe_id`. Pointer file: `locator.rs:59`. Claude's live
  file: `locator.rs:366`. A log's file name: its stem, which has no separator; a stem
  that starts with a dot is refused by `Recorder::new` (`archive.rs:107`) and by the hub (`hub.rs:1331`,
  `1415`).
- Client frames: delete `requests.rs:207`, keep `:241`, export `:717`, `:842`; the HTTP
  export `routes.rs:274` (RAN: `..%2f`, `.`, `C:x`, `..%5c` answer 400).
- The archive's listing `archive.rs:765`; removal `:867`; import `cli/import.rs:58`.
- A task's output file: only its file name is joined, and only `.output` (`hub.rs:1147`,
  `archive.rs:405`). The diff file's name has `/ \ :` replaced (`requests.rs:671`).
Unchecked and read-only: `follow/status.rs:21`, `29`, `375` join an id from Claude's live
file to `<app>/sessions/` for an exists-or-read. `remove_diffs` deletes by the prefix
`<id>-`, so an id that is another's prefix plus `-` would lose its diffs; real ids are
UUIDs of one length. `cli/queries.rs:339`, `360`, `454` join ids from the database's
rows and the archive's listing, or the user's own argument (READ).

## Anything a fix broke

Nothing found. RAN `what_held_before_still_holds` (passes): 32 traversal and spelling
targets on static and pane files leak nothing; the export answers 401 without the token,
with a wrong one, with it in the query, as Basic, as lower-case `bearer`, and 200 with it;
the upgrade is refused for five foreign Origins. RAN the project's own suites the fixes
touched, all pass: core `query` (7, `writes_are_refused` among them: pane SQL is still
read-only), `hub_query_cap` (1), `panes` (7), `state` (98, the git tests in it); serve
`server` (21, with the Host and data-folder tests) and `webhook` (6).

## What I did not check

- Windows and Linux: nothing ran there. The Windows notes in 4 and 7 are from reading.
- git older than 2.54: nothing ran; the version floors are from release notes.
- `tailscale serve`'s real `Host`; nothing ran on a tailnet.
- The board's `LIMITS` and the `copy` gate: read, no test written, no browser run.
- The app's webview (Tauri): not started.
- Query temp files on disk; FTS and JSON functions as other long single steps.
- The secrets watcher's stall end to end through the hub (only `find` was timed).
- `make lint`, `make test`: not run; of the project's tests only the six suites named above.
- First-review findings with no fix in my list (pane frame navigation, the token as a
  program argument, `/panes/<id>/` without a token) were not re-examined.
