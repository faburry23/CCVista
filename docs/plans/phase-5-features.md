# Phase 5: the advanced user's features

> **Live plan** (2026-12-10), architecture level. Rules: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). The owner's notes: [owner-notes.md](owner-notes.md) 7, 11, 15,
> 16, 1, 36; the steps 9.10 to 9.12 and 4.3 / B.15 are written out in [steps.md](steps.md).
> **First step of this phase: ask the advisor to expand each part below into steps of the
> template against the code as it is then**, commit the expansion, then start. *Verify
> first* marks a fact from memory.

## 5.1 The risk rules in Settings (note 7)

**What exists:** built-in rules compiled in (`crates/core/src/watch/risk.rs` `RULES`, 16
structural checks, and `RAW_RULES`, regexes), each with a name; the user's own rules in
`<app dir>/rules.toml` (`watch/rules.rs`, read by `RiskWatch::feed` once per batch through
`rules::current(path)`, which caches by mtime); findings are `Finding { kind: Danger, level,
text, detail: "<rule> · $ <command>", call_id }`; the notifier turns a Danger finding into
"ccboard found something" under the one setting `notify.finding` (`protocol/notify.rs`,
`Kind::Finding`); the Watchers are built in the follower (`follower.rs`
`Watchers::with_rules(&dirs.app)`); the hub has the settings in SQLite (`setting_u64`,
`put_settings`; the `SettingsPut` frame's arm in `handle`).

**Decided (2026-12-10; the owner's wish of 2026-12-05: "do not limit them"):**
1. **Settings, not the file, for the built-ins:** `rules.enabled` (bool, on),
   `rules.<name>.level` (`"off" | "caution" | "danger"`, absent = the rule's own),
   `rules.<name>.notify` (bool, on). The user's own rules stay in `rules.toml` (add only,
   as today), and gain an optional `notify = false` key per rule.
2. **How the watcher gets them:** a `RuleOverrides` struct (`watch/risk.rs`: `enabled`,
   `levels: HashMap<String, Option<FindingLevel>>` where `None` = off, `quiet: HashSet<
   String>`) kept in `RiskWatch.overrides`; the hub builds it from the settings when a
   follower is installed (`install`) and on every `SettingsPut` that touches a `rules.`
   key, and sets it on every live entry's follower (`follower.watchers_mut().risk.
   set_overrides(o)`: add `watchers_mut` if missing). `classify_with` takes the overrides:
   a rule at `off` is skipped, a changed level replaces the rule's.
3. **A quiet finding:** `Finding` gains `quiet: bool` (`#[serde(default, skip_serializing_
   if = "std::ops::Not::not")]`); the notifier skips quiet findings; the pane shows them as
   today (the ☠ and the red edge stay: the owner asked for "marks the command without
   notifying").
4. **The "finding" switch split:** `notify.danger` and `notify.secret` (both on); `Kind::
   Finding`'s setting key becomes a function of the finding's kind; `notify.finding`, if
   present in an imported config, is read as both (migration in `settings::get_all` or
   where defaults are applied: one line). SPEC 12 table, help 50-notifications.
5. **The Advanced section of Settings** (`Screens.tsx`, after the notifications): a switch
   "Risk rules" (the whole set), a table of the built-in rules (name, what it catches = the
   rule's reason text, a level picker off / caution / danger with the rule's own level
   marked "(default)", a notify switch); below, "Your own rules: `rules.toml`" with the
   file's rules listed (name, level) or its error, and a button **Edit rules…**. The rule
   table's rows come from a new request `rules {}` → `rules { builtin: [{name, reason,
   level}], user: [{name, level, notify}], error?, path }` (the server lists `RULES` and
   `RAW_RULES` and parses the file). Only the built-in names are accepted as settings keys
   (`settings_put` with an unknown `rules.<name>.` key answers `error` `unknown_rule`).
6. **Edit rules…:** request `rules_init {}`: the server creates `rules.toml` if missing
   from a template (a constant in `rules.rs`: a comment header listing every built-in rule
   by name with its level and reason, and the two example rules the module comment has) and
   answers `rules { … path }`; the board then sends `shell { action: "open_path", args: {
   path } }`; `Shell::open_path` (new; the app uses the opener plugin's `open_path`, *verify
   first* the method name; the browser host does nothing and the board shows the path to
   open by hand). The hub refuses `open_path` for any path outside the app folder.
7. **The other watchers** (secrets per kind, the claims heuristic, the loop detector): the
   owner left them open; **ask the owner** when 5.1 is expanded whether to add
   `secrets.enabled`, `claims.enabled`, `loops.enabled` switches (recommended: yes, three
   switches, no per-kind table).

**Files:** `watch/risk.rs`, `watch/rules.rs`, `watch/mod.rs`, `follower.rs`, `protocol/
notify.rs`, `protocol/hub.rs`, `protocol/frames.rs`, `model.rs` (`Finding.quiet`),
`shell.rs` (`open_path`), `app/src-tauri/src/shell.rs`, `Screens.tsx`, `store.ts`
(`rules` reply), `apply.ts`, `docs/PROTOCOL.md`, `docs/SPEC.md` 12, `docs/SECURITY.md`
("What it writes": `rules.toml` created on request; "What it reads" already lists it),
`docs/help/20-panes.md` (errors), `40-screens.md` (Settings → Advanced),
`50-notifications.md`, `docs/DECISIONS.md` (a user can now silence a safety warning: the
owner's call, 2026-12-05 and the expansion's date).

**Tests:** `watchers.rs`: a built-in rule turned off finds nothing; one downgraded gives a
caution; the whole set off gives no finding; a quiet rule's finding carries `quiet`;
`notify.rs`: a quiet finding does not notify; a secret notifies under `notify.secret`
only; `hub.rs`: `rules` lists 16 + the raw rules and the user's; `rules_init` creates the
file once and never overwrites; `settings_put` with `rules.nonsense.level` is refused;
`Screens.test.tsx`: the Advanced table saves a level and a notify switch; Edit rules… sends
`rules_init` then `shell open_path`.

### 5.1, the steps (expanded 2026-12-11 by the advisor, against the code of that day)

Checked first: `RULES` has 16 structural rules `(name, reason, Check)` and `RAW_RULES`
regex rules `(name, level, reason, Regex)`; `classify_with(command, project, user)` takes
the user's rules only; `RiskWatch` has a `rules` path and no overrides; `Watchers` is built
in the follower (`follower.rs`, `Watchers::with_rules(&dirs.app)`) with no `watchers_mut`;
`Kind::Finding` maps to `notify.finding`; `Finding` has no `quiet`;
`tauri-plugin-opener` 2.7.3 has `app.opener().open_path(path, with)` (the menu already uses
it). Decision 7 is asked of the owner before 5.1a; a yes adds step 5.1f.

#### 5.1a A finding may be quiet; danger and secret notify under their own switches

- **Read first:** `model.rs` `Finding`; `protocol/notify.rs` whole (`Kind`, the setting map,
  `finding()`, the quiet-hours partition); `store/settings.rs` `get_all`; `Screens.tsx`'s
  notify switches; the tests in `notify.rs`. *Verify first:* how a finding reaches the
  notifier (the `FindingKind` on the event; whether `Kind::Finding` is one kind for every
  finding kind: grep `Kind::Finding` in `hub.rs`).
- **Change:** `Finding.quiet: bool` with decision 3's serde attributes; the notifier skips a
  quiet finding; `notify.danger` and `notify.secret` replace `notify.finding` (the setting a
  function of the finding's kind; claims and loops notify nothing, as today); the one-line
  migration: `notify.finding` present → both read it (where the defaults apply; say where).
- **Test:** `notify.rs`: a quiet Danger finding notifies nothing; a Secret notifies under
  `notify.secret` only, not `notify.danger`; a config with `notify.finding: false` silences
  both. First.
- **Docs:** SPEC 12's rows; help 50-notifications ("a finding" → the two).
- **Commit:** `Notes: 7a a finding may be quiet; danger and secret notify under their own
  switches`.

#### 5.1b Rule overrides reach the watcher

- **Read first:** `watch/risk.rs` `classify_with`, `classify_depth`, `RiskWatch::feed`, the
  shapes of `RULES` and `RAW_RULES` (*verify first* where a structural rule's level comes
  from: `Check`'s return); `watch/rules.rs` `UserRule`, `parse`; `watch/mod.rs`; the
  follower's `watchers`; `hub.rs` `install` and the `SettingsPut` arm. Read whether a
  follower built on a worker (`building: true`) exists when overrides arrive; if not, apply
  them when the build lands, and write that line here. **Found 2026-12-11:** the worker's
  `Build::run` reads the log to its end (`catch_up`, which runs the watchers) before
  `install`, so applying them at `install` was too late (the test found the finding): the
  overrides travel in the `Build` (read from the settings in `find`) and are set before the
  catch-up, and set again at `install` in case the settings changed meanwhile.
- **Change:** `RuleOverrides` as decision 2; `classify_with(command, project, user,
  &overrides)` (a rule at off is skipped, a changed level replaces its own);
  `RiskWatch.overrides` and `set_overrides`; `Follower::watchers_mut`; the hub builds the
  overrides from the settings on `install` and on a `SettingsPut` touching `rules.`, and
  sets them on every live entry's follower; `UserRule.notify` (default true) from
  `rules.toml`; a finding from a rule whose notify is off is `quiet`.
- **Test:** `watchers.rs`: a built-in rule off finds nothing; one downgraded gives a
  caution; the whole set off gives none; a quiet rule's finding carries `quiet`; `hub.rs`: a
  `settings_put` of `rules.rm-recursive.level: "off"`, then `rm -rf /` in the followed log,
  gives no finding.
- **Commit:** `Notes: 7b rule overrides reach the watcher`.

#### 5.1c The `rules` request and `rules_init`

- **Read first:** `frames.rs` (a request and reply like `approvals`), `requests.rs` (the
  `approvals` and `settings_put` arms), `rules.rs`'s module comment (its two examples, the
  template reuses them), `PROTOCOL.md`.
- **Change:** `rules {}` → `rules { builtin, user, error?, path }`; `rules_init {}` creates
  the file from a template constant when missing, never overwrites, answers `rules`;
  `settings_put` with a `rules.<name>.` key whose name is not built-in → `error
  unknown_rule`.
- **Test:** `hub.rs`: `rules` lists the 16, the raw rules (their count computed, not
  written in) and the user's; `rules_init` twice leaves one file, unchanged; the refusal.
- **Docs:** PROTOCOL rows.
- **Commit:** `Notes: 7c the rules request and rules_init`.

#### 5.1d `Shell::open_path`

- **Read first:** core `shell.rs`, `requests.rs`'s `open_url` arm and `openable`, the app's
  `shell.rs`, `menu.rs`'s `open` helper.
- **Change:** `Shell::open_path(&self, path: &Path)`, a no-op by default; the arm refuses a
  path not under the app dir (both canonicalized; a missing path is refused too);
  `AppShell` opens it with `app.opener().open_path` on the main thread, as the others do.
  The browser host does nothing (the board shows the path, 5.1e).
- **Test:** `hub.rs`: a path under the app dir reaches the recording shell; `../`, an
  absolute path elsewhere and a missing file are `bad_shell`.
- **Commit:** `Notes: 7d Shell::open_path`.

#### 5.1e Settings → Advanced: the risk rules

- **Read first:** `Screens.tsx` Settings (the notifications block, how a switch saves,
  `ConfigFile`), `store.ts`/`apply.ts` (a reply field like `approvals`), `Screens.test.tsx`'s
  settings tests, help 40-screens.
- **Change:** decision 5's section after the notifications; the `rules` reply in the store;
  Edit rules… sends `rules_init` then `shell open_path` with the reply's path, and in a
  browser tab shows the path instead.
- **Test:** `Screens.test.tsx`: the Advanced table saves a level and a notify switch; Edit
  rules… sends `rules_init` then `shell open_path`.
- **Docs:** SPEC 12 (the three `rules.` keys), help 40-screens, 20-panes (errors: a quiet
  finding still marks), CHANGELOG: "Settings → Advanced: turn a risk rule off or down, or
  stop it notifying; your own rules in rules.toml get a notify switch." DECISIONS: a user
  can now silence a safety warning, the owner's call of 2026-12-05.
- **Commit:** `Notes: 7e Settings → Advanced: the risk rules`.
#### 5.1f The other watchers' switches (the owner said yes, 2026-12-11)

- **Read first:** `watch/mod.rs` `Watchers::feed`, the hub's overrides from 5.1b, Settings →
  Advanced from 5.1e.
- **Change:** the settings `secrets.enabled`, `claims.enabled`, `loops.enabled` (bool, on;
  decision 7, no per-kind table); they reach the followers' watchers the way 5.1b's
  overrides do (`Watchers` gains the three flags, `feed` skips a watcher that is off); three
  switches in Settings → Advanced under the risk rules.
- **Test:** `watchers.rs`: each switch off, its watcher finds nothing and the others still
  do; `Screens.test.tsx`: a switch saves its setting.
- **Docs:** SPEC 12 (the three keys), help 40-screens.
- **Commit:** `Notes: 7f switches for the secrets, claims and loops watchers`.

- **Ask the owner** at the end of 5.1 (after 5.1f): turn `rm-recursive` down to caution, run
  an `rm -rf` under a project in a test session, see the ⚠ and no notification; Edit
  rules… opens the file; the claims switch off, no claim marks.

## 5.2 Ctrl+O in diffs: the changes in VS Code (note 11)

**What exists:** Ctrl+O (`open_editor`) on a diffs entry opens the file at its first changed
line through an editor URL (`lib/editor.ts` `openInEditor`, `editorUrl`, the schemes
allowed in `EDITOR_SCHEMES`); the review export builds a file's net diff over the session
(`export/review.rs` `unified`, `state/versions.rs` `versions`, `changes_of`,
`first_originals_from_log`); the board does not hold file contents.

**Decided by the owner, 2026-12-10: A, the `.diff` file.** ccboard writes the diff to a
file in its own data folder and opens that file in the editor; it runs no program (SECURITY
keeps "runs only read-only git"). Nothing to ask.

**The design:**
1. Request `file_diff { sub, path, scope: "turn" | "session", turn? }` → the server
   computes the unified diff (`turn`: that turn's change(s) to the file, old → new;
   `session`: the first original → the last version, as the review export does) and writes
   it to `<app dir>/diffs/<session>-<path with / as _>.diff` (created with the app folder's
   permissions; the folder swept with the archive's retention: `clean_archive` removes a
   session's diffs with its log), answering `file_diff { sub, path, file: <the .diff path>,
   note }`. The board opens it with `openInEditor(api, file, 1)`.
2. **The choice on Ctrl+O** in diffs (and in files, for the session's diff): a small menu
   anchored at the entry with three lines: "Open the file at this line" (today's action),
   "Diff of this change", "Diff of the session's changes to this file"; `Enter` picks, the
   digits 1 to 3 pick, Escape closes. The setting `editor_url` must be set; else the menu
   says so.
3. **SECURITY.md** gains the `diffs/` folder under "What it writes" and the retention under
   "What it deletes". `docs/EXPORT.md` names the shared diff code.

**Files:** `protocol/frames.rs`, `hub.rs` (the request, on a worker like `file_change`),
`export/review.rs` (share `unified`), `store/archive.rs` (`clean_archive` sweeps
`diffs/`), `app/src/panes/diffs/index.tsx`, `panes/files`, `lib/editor.ts`, `lib/
jump.ts`, `apply.ts`, `store.ts`, `docs/PROTOCOL.md`, `docs/SECURITY.md`, `docs/help/
40-screens.md` ("Open in editor"), `30-keys.md` is generated.

**Tests:** `hub.rs` (or `hub_slow_export.rs`): a `file_diff` for a fixture session's file
writes a `.diff` whose first lines are `--- a/<path>` `+++ b/<path>` and the hunk the
fixture has; `scope: "session"` over two changes gives the net diff; a path outside the
session's files is `error` `no_such_file`; `clean_archive` removes the diffs of a removed
session; `diffs.test.tsx`: Ctrl+O opens the menu, `2` sends `file_diff` with `scope:
"turn"`, the reply opens the editor URL with the `.diff` path.

### 5.2, the steps (expanded 2026-12-11 by the advisor, against the code of that day)

Checked first: `file_change` (hub.rs) runs under the hub's lock; `search` and `export`
run after the lock is dropped (`Hub::receive`, `requests::off_lock`), and `file_diff` does
the same: the subscription's follower gives the log's path, the session's id and its cwd
under the lock, the diff is computed after. `review.rs` `unified(old, new, name)` writes
`--- {name}` and `+++ {name}`, the same name twice. `store::archive::write_atomic(path,
data)` keeps an existing file's mode; folders are made with `create_dir_all`.
`commands/Full.tsx` binds `open_editor` on a diff too. The error codes in use include
`no_archive`, `no_slice`, `bad_format`, `bad_shell`; `no_such_file` is new.

Settled by the advisor (one DECISIONS line each): `file_diff` runs after the lock as
`export` does, not under it as `file_change` does; `unified_named(old, new, old_name,
new_name)` is added and `unified` calls it with the name twice, so the review export stays
byte for byte the same; the commands pane's full view keeps opening the file (the plan
names diffs and files only).

#### 5.2a The diff of a file over a turn or the session

- **Read first:** `state/versions.rs` `versions`, `changes_of`, `originals_from_log`;
  `export/review.rs` lines 155 to 190 (the first `before`, the last `after`).
- **Change:** `file_diff(events, log, path, scope) -> Result<Vec<String>, Why>` next to
  `versions`: `turn` takes the versions of that turn, the first `before` to the last
  `after`; `session` the first to the last of all. `Why`: `NoSuchFile` (no change to the
  path), `CannotRebuild` (a `before` or `after` is None, the review's "could not be
  rebuilt"), `NoDifference`. `unified_named` as above.
- **Test:** unit tests on a fixture with two changes to one file in two turns: the turn's
  diff is that turn's hunk, the session's is the net, an unknown path is `NoSuchFile`.
- **Docs:** `docs/EXPORT.md` names the shared code.
- **Commit:** `Notes: 11a the diff of a file over a turn or the session`.

#### 5.2b The `file_diff` request writes the diff under `diffs/`

- **Change:** `ClientFrame::FileDiff {sub, path, scope, turn?}`, `ServerFrame::FileDiff
  {sub, path, file: Option<String>, note}`; the hub answers after the lock (above); writes
  `<app dir>/diffs/<session>-<path with / as _>.diff` with `write_atomic`, the folder made
  as the archive's is. `NoSuchFile` answers the `error` frame with code `no_such_file`;
  the other two answer `file: None` and a note; a write error (a name too long) is the
  note, the name never cut or hashed. `clean_archive` removes the files of `diffs/` whose
  name starts with `<session id>-` with the session's log.
- **Test:** `hub.rs`: a `file_diff` writes a `.diff` whose first lines are `--- a/<path>`
  `+++ b/<path>` and the fixture's hunk; `scope: "session"` gives the net diff; a path
  outside the session's files is `no_such_file`; `clean_archive` removes a removed
  session's diffs. `CLIENT_TYPES`, `SERVER_TYPES` and `tests/frames.rs`.
- **Docs:** PROTOCOL.md; the `diffs/` rows in `footprint.rs` (write, and delete with the
  retention), SECURITY.md regenerated, never edited by hand.
- **Commit:** `Notes: 11b the file_diff request writes the diff under diffs/`.

#### 5.2c Ctrl+O in diffs offers the file or its diff

- **Read first:** the pane menu ("Show another session here…") for a menu to reuse;
  `keys.ts` (the menu takes the digits, Enter and Escape itself while open).
- **Change:** Ctrl+O opens a menu at the entry: "Open the file at this line", "Diff of
  this change", "Diff of the session's changes to this file"; 1 to 3 or Enter pick,
  Escape closes. An empty `editor_url`: the menu says "no editor set: Settings → Open in
  editor" and sends nothing. The reply carries `sub` and lands in the subscription's
  state (`PER_SUB`, `applySub`); the pane opens `openInEditor(api, file, 1, sub)` or
  shows the note, then clears it with `subPatch`.
- **Test:** `diffs.test.tsx`: Ctrl+O opens the menu; `2` sends `file_diff` with `scope:
  "turn"` and the entry's turn; the reply opens the editor URL of the `.diff`; with no
  `editor_url` nothing is sent.
- **Docs:** help 40-screens ("Open in editor"); CHANGELOG.
- **Commit:** `Notes: 11c Ctrl+O in diffs offers the file or its diff`.

#### 5.2d Ctrl+O in files offers the session's diff

- **Change:** the same menu with two lines: open the file, the session's diff of it.
- **Test:** `files.test.tsx`.
- **Docs:** help 40-screens.
- **Commit:** `Notes: 11d Ctrl+O in files offers the session's diff`.

- **Ask the owner** at the end of 5.2: Ctrl+O on a diff, then 2, opens a `.diff` in VS
  Code; 3 on a file changed twice shows the net diff; the archive's retention removes a
  session's diffs with its log.

## 5.3 Replay controls (note 15)

**What exists:** `Tailer::paced(path, speed)` indexes the archive's lines with their time
(`PacedLine`), gives them out as due; `set_paused`; `replay_state()` = (paused, done); the
hub's `replay` entry (`pace: Some(speed)`), `ReplayPause` frame; `ReplayBar` in
`Screens.tsx` shows speed, paused, done, back to live; the speed is chosen before opening
(Sessions); a search hit replays at full speed and selects its turn; the follower knows
turn starts (`turn_start(turn)`, `adapter().meta().turns`).

**Decided (2026-12-10):**
1. New client frames: `replay_speed { sub, speed }` (any of `SPEEDS`), `replay_seek { sub,
   to: "end" | { turn: N } }`, `replay_step { sub }` (to the start of the next turn). Server
   `replay_state` gains `turn` (the adapter's current turn count) and `turns_total`
   (counted once when the tailer indexes the lines: a line is a turn start when it is a
   `user` line that is not a tool result; *verify first* in `docs/LOG_FORMAT.md` how the
   adapter recognises a prompt, and use the same cheap test on the raw bytes as
   `index_lines` does for `timestamp`).
2. **Tailer:** `set_speed(f64)` (keeps the time already elapsed consistent: recompute
   `started` so the next due line stays the same), `release_until(pred)`: gives out lines at
   once until `pred(line_bytes)` says a turn start was crossed, or `release_all()` for the
   end. **Follower:** `seek(to)` loops `tailer.release…` and feeds the adapter until
   `meta().turns >= N` (or the end), then the normal paced flow resumes from there. Large
   logs: the seek runs where the follower polls (the hub's tick, off the lock as the
   build does? no: a seek is a `poll` with more lines; it is the same cost as a speed-0
   replay, which is within budget: the 220 MB replay test).
3. **ReplayBar:** ⏮ (restart: `replay` again at the same speed), ⏸/▶ (today), ⏭ (step a
   turn), ⏩ (to the end), a speed `<select>` (changes while playing), "turn N of M" with a
   number field (Enter seeks). Keys: `replay_pause` exists; add `replay_step` (`.`) and
   `replay_end` (`>`) to `DEFAULT_KEYS`, scope board, active only while replaying. The
   search hit's replay uses `replay_seek` to its turn after `speed: 0`? No: it already
   replays at full speed; unchanged.
4. **The sessions screen** keeps its speed picker (the starting speed).

**Files:** `follow/tailer.rs`, `follow/follower.rs`, `protocol/frames.rs`, `hub.rs`
(three arms, `send_replay_state`), `Screens.tsx` (`ReplayBar`), `lib/keys.ts`, `Shell.tsx`
(`boardKey`), `store.ts` (`replaying.turn`, `.turns_total`), `apply.ts`, `docs/PROTOCOL.md`,
`docs/help/40-screens.md` ("Sessions and replay"), `docs/SPEC.md` 3.6.

**Tests:** `tailer.rs` tests: `set_speed` keeps the next due line; `release_until` stops
after the first turn-start line; `follower.rs`: `seek({turn: 3})` on `mixed.jsonl` leaves
`meta().turns == 3` and the next poll continues paced; `hub.rs`: `replay_seek` to the end
makes `replay_state.done`; `replay_step` advances `turn` by one; `Screens.test.tsx`: the
bar's buttons send the three frames, the speed select sends `replay_speed`.

### 5.3, the steps (expanded 2026-12-11 by the advisor, against the code of that day)

Checked first: the adapter counts a turn only for a `user` line that is a real prompt (not
a tool result, `isMeta`, a slash command, `<task-notification>`, bash mode, `[Request
interrupted…`, a compaction summary, a sidechain prompt, or empty; LOG_FORMAT §4,
`adapter/claude/user.rs`): no cheap scan of the raw bytes matches that. The archive's
`<id>.meta.json` holds `turns` (`store/archive.rs`, written by the recorder). `Pace` reads
`Instant::now()` inside. `prepare` builds a fresh replay entry each time `replay` is asked
for ("a replay starts over each time"), so ⏮ is `replay` again. Paced tailers are tested
in `tests/tailer.rs` with `wait_until`.

Settled by the advisor (DECISIONS lines in 5.3d):
1. `turns_total` comes from the archive's meta.json `turns`, read in `replay_entry` and
   kept on the entry; none (missing, unreadable): null, and the bar shows "turn N" alone.
2. No `release_until(pred)`: the tailer cannot judge a turn, the adapter can. The tailer
   gets a rush (`rush()`: every line due at once, one line per poll, paused or not) and
   `settle()` (the rush ends; the log clock is set to the last line given out, so what
   follows is due at its own time from there). The follower's `seek(to)` sets `seek_to`
   and rushes; `poll_keeping` checks after each line whether `meta().turns` reached it,
   then settles. `to: "end"` is a rush with no target, drained over the ticks as a
   speed-0 replay is.
3. Seeks go forward only: a turn at or before the current one changes nothing (the state
   is sent again); the bar refuses it with "replay only goes forward · ⏮ restarts".
4. `Pace`'s methods take `now: Instant`; `Tailer`'s public ones pass `Instant::now()`.
   Elapsed log time `e = (paused_at or now − started) × speed`; `set_speed(s)` keeps `e`
   (`started = (paused_at or now) − e / s` when `s > 0`); `settle` sets `started` so that
   `e` is the last line's time.

#### 5.3a The tailer changes speed and rushes

- **Change:** the `now` parameters; `Pace.last_ms`; `Tailer::set_speed`, `rush`, `settle`.
- **Test:** `tailer.rs`'s own test module, fixed instants: `set_speed` keeps the next due
  line (1× to 10×, 10× to 1×, and while paused); a rush gives one line per poll whatever
  the time, paused or not; `settle` after the third line makes a fourth line 1 s later not
  due at `now` and due at `now + 1 s`.
- **Commit:** `Notes: 15a the tailer changes speed and rushes`.

#### 5.3b The follower seeks a replay

- **Change:** `Follower::seek(SeekTo)`, `seek_to`, the check per line in `poll_keeping`,
  `set_speed`, `replay_turn()` (the adapter's `meta().turns`).
- **Test:** `follower.rs`: a paced follower of `mixed.jsonl` at 1×, paused; `seek(Turn(3))`,
  poll until `replay_turn() == 3`; the next poll gives nothing (paused); `seek(End)`, poll
  until `replay_state() == Some((true, true))`; a seek to turn 2 after it changes nothing.
- **Commit:** `Notes: 15b the follower seeks a replay to a turn or its end`.

#### 5.3c `replay_speed`, `replay_seek` and `replay_step`

- **Change:** `ClientFrame::ReplaySpeed {sub, speed}`, `ReplaySeek {sub, to}` (`"end"` or
  `{turn: N}`), `ReplayStep {sub}`; `ServerFrame::ReplayState` gains `turn` and
  `turns_total` (null when unknown); the state is sent again when `turn` changes too;
  `replay_speed` sets the entry's pace and the follower's; `replay_step` seeks the current
  turn + 1; meta.json read in `replay_entry`. `CLIENT_TYPES`, `SERVER_TYPES`,
  `tests/frames.rs`, PROTOCOL.md.
- **Test:** `hub.rs`: `replay_seek` to the end gives `done`; `replay_step` adds one to
  `turn`; `replay_speed` changes `speed`; `turns_total` is meta.json's; `replay` again
  starts at turn 0 with a fresh snapshot.
- **Commit:** `Notes: 15c replay_speed, replay_seek and replay_step`.

#### 5.3d The replay bar's controls

- **Change:** `replaying.turn`, `.turns_total` (`store.ts`, `apply.ts`); `ReplayBar`: ⏮ ⏸/▶ ⏭
  ⏩, a speed `<select>` over `SPEEDS`, "turn N of M" with a number field (Enter seeks; a
  turn not after the current one: the notice of point 3); keys `replay_step` (`.`) and
  `replay_end` (`>`) beside `replay_pause`, with its scope and condition; `boardKey`.
- **Test:** `Screens.test.tsx`: each button sends its frame; the select sends
  `replay_speed`; the field sends `replay_seek {turn}` and refuses a lower turn; the keys
  send their frames while replaying and nothing when not.
- **Docs:** help 40-screens ("Sessions and replay"), SPEC 3.6, CHANGELOG, DECISIONS.
- **Commit:** `Notes: 15d the replay bar's controls`.

- **Ask the owner** at the end of 5.3: open an archived session at 1×: the bar opens at
  "turn 1 of M" (the first prompt is read at once); each `.` adds one turn, with that
  turn's prompt on the board; 10× mid-play continues from where it was, and so does 1×
  after full speed; `>` ends it; ⏮ starts it again.

## 5.4 Sessions: delete, keep, a project's default, the database's size (note 16)

**What exists:** the Sessions screen's rows open a replay or Follow; retention
(`clean_archive`: `archive_days`, `archive_max_mb`; never a held session, never one updated
in the last 24 h; notes and bookmarks stay; `db::remove_session`, `settings::drop_acks`);
`archived(dir)` lists `Archived { session_id, updated, size, held }`; `session_size`;
`<id>.meta.json` next to each archived log (its `cwd`); the `sessions` reply rows.

**Decided (2026-12-10):**
1. **Keep** is a marker file `<archive>/<id>.keep` (no schema migration; survives
   `reindex`; `archived()` reports `kept: bool`; `clean_archive` never removes a kept
   session). **A project's default:** the setting `archive.keep_projects` (a JSON array of
   folder paths); `clean_archive` gets `keep_projects: &[String]` and reads a candidate's
   `meta.json` `cwd` before removing it.
2. **Delete:** request `sessions_delete { ids: string[], notes: bool }` → for each id not
   running and not held: the log, `meta.json`, `lock`, `keep`, its folder, `db::remove_
   session`, `drop_acks`, and with `notes: true` the notes and bookmarks rows; the reply is
   the `sessions` frame again (the table refreshes) plus `error` `session_running` for the
   ones skipped. After a batch, `VACUUM` on a worker thread (the hub never waits; the
   `db.rs` connection used by the hub is one writer: *verify first* that a `VACUUM` on a
   second connection is allowed while the hub's connection is open in WAL mode; if not,
   `PRAGMA incremental_vacuum` after turning `auto_vacuum = INCREMENTAL` on in a migration,
   which needs one `VACUUM` at migration time).
3. **Keep toggles:** `sessions_keep { ids, keep: bool }` → the marker files; `sessions_keep_
   project { project, keep: bool }` → the setting. Replies: `sessions`.
4. **The table:** `sessions` rows gain `kept: bool` and `project_kept: bool`; the reply gains
   `total: { archive_bytes, db_bytes }` shown under the table ("archive 1.2 GB · index 180
   MB"). Rows get a checkbox column (Shift+click selects a range); a right-click on a row
   (or a ⋯ button) opens a menu: Keep / Unkeep, Keep this project's sessions / Stop
   keeping, Delete…; with several selected the menu acts on all. Delete… asks in place:
   "Delete N sessions · their notes and bookmarks too [ ] · Delete · Cancel". A kept row
   shows 🔒 (title "kept: retention skips it").
5. **`ccboard clean`** honours keep (it calls `clean_archive`); `ccboard sessions` shows the
   marker as a column.

**Files:** `store/archive.rs`, `store/db.rs`, `store/search.rs` (`sessions`), `protocol/
frames.rs`, `hub.rs`, `crates/cli/src/` (clean, sessions), `Screens.tsx`, `store.ts`,
`apply.ts`, `docs/PROTOCOL.md`, `docs/SECURITY.md` ("What it deletes": on the user's
request, one session's files and index rows; "What it writes": `.keep`), `docs/SCHEMA.md`
(unchanged), `docs/help/40-screens.md`, `docs/SPEC.md` 3.6 and 12.

**Tests:** `store.rs` / `archive` tests: a kept session survives `clean_archive` past its
age; a project in `keep_projects` survives; `sessions_delete` removes the files and rows and
leaves notes when asked; a running (held) session is refused; `hub.rs`: the three frames
answer with `sessions`; `Screens.test.tsx`: the checkbox selection and the menu send the
frames; the total line renders.

### 5.4, the steps (expanded 2026-12-11 by the advisor, against the code of that day)

Checked first: `Archived {session_id, updated, size, held}` (one literal, in `archived`);
`clean_archive` has two callers (the hub's `clean`, the CLI's `clean`); `sessions` reads the
database only and is answered under the hub's lock; `db::open` waits 5 s for a busy
database; notes live in `notes`/`fts_notes`, bookmarks in `bookmarks`, neither in
`SESSION_TABLES`. **Verified:** a `VACUUM` on a second connection succeeds in WAL mode while
the first is open, idle or in a read (SQLite 3.55, 2026-12-11; 5.4b's test confirms it on
the bundled build).

Settled by the advisor (DECISIONS lines in 5.4d):
1. **Running** = a hub entry follows that session (live or replayed: a replay holds the
   file open) or the live list names it; `held` is the recorder's lock. Refused with
   `error` `session_running`.
2. The three requests carry `query?` and `day?` as `sessions` does, and the answer is
   `sessions` with them: one `sessions_reply(query, day)` for the four.
3. `SessionRow` gains `kept` and `project_kept` (default false), set by
   `archive::mark_kept(rows, dir, keep_projects)`, not in `search.rs`; `ccboard sessions`
   uses it for its column.
4. `total`: `archive::archive_bytes(dir)` and the database's size (`ccboard.sqlite` and its
   `-wal`), in the `sessions` answer.
5. `Archived` gains `kept` and `project` (the meta.json's cwd); `clean_archive` takes
   `keep_projects: &[String]` and skips held, kept and kept-project sessions.
6. `db::vacuum(path)` on its own connection, on a thread after a delete that removed
   something; a hub write meanwhile waits the hub's 5 s.
7. Ids from the board pass `safe_id` before any file is touched; else `bad_frame`.
8. Delete removes a kept session too: keep stops the retention, not the user.

#### 5.4a A kept session and a kept project survive the retention

- **Change:** the marker `<archive>/<id>.keep`; `Archived.kept`, `.project`; `clean_archive`
  with `keep_projects`; the setting `archive.keep_projects` (a JSON array, default `[]`);
  `archive::set_kept`, `mark_kept`, `archive_bytes`; both `clean` callers pass the setting;
  `ccboard sessions` prints a kept column.
- **Test:** `store.rs` retention: an old kept session stays; one whose folder is kept stays;
  `mark_kept` sets both fields.
- **Docs:** SPEC 12 (the key), `footprint.rs` (`.keep`), SECURITY regenerated, help
  70-command-line.
- **Commit:** `Notes: 16a a kept session and a kept project survive the retention`.

#### 5.4b Deleting an archived session, and the vacuum after

- **Change:** `archive::delete_session(dir, conn, id, notes)`: refuses a held one; removes the
  log, meta, lock, keep, folder, its `diffs/` files, its index rows, its board marks, and
  with `notes` its notes and bookmarks. `db::vacuum(path)`.
- **Test:** `store.rs`: files and rows gone, notes kept or gone as asked; a held session
  refused; `vacuum` with another connection open in a read; `freelist_count` 0 after.
- **Commit:** `Notes: 16b deleting an archived session, and the vacuum after`.

#### 5.4c `sessions_delete`, `sessions_keep` and `sessions_keep_project`

- **Change:** the three client frames (`ids`/`project`, `notes`/`keep`, `query?`, `day?`);
  `sessions` gains `total {archive_bytes, db_bytes}` and its rows `kept`, `project_kept`;
  the running check; `session_running` per id skipped, then `sessions`; the vacuum thread.
  `CLIENT_TYPES`, `tests/frames.rs`, PROTOCOL.md; `footprint.rs` delete row, SECURITY
  regenerated.
- **Test:** `hub.rs`: an archived session not followed is deleted; the followed one is
  `session_running`; keep sets `kept`; keep project sets `project_kept` and the setting;
  `total` is there; an unsafe id is `bad_frame`.
- **Commit:** `Notes: 16c sessions_delete, sessions_keep and sessions_keep_project`.

#### 5.4d The sessions table: keep, delete, the sizes

- **Change:** `total` in the store; a checkbox column (Shift+click selects a range); a ⋯
  button and a right-click open a menu: Keep / Unkeep, Keep this project's sessions / Stop
  keeping, Delete…; with several selected it acts on all; Delete… asks in place (the notes
  checkbox, Delete, Cancel); 🔒 on a kept row; "archive 1.2 GB · index 180 MB" under the
  table.
- **Test:** `Screens.test.tsx`: range select; each line sends its frame with the table's
  query; Delete… sends nothing until Delete; the total line.
- **Docs:** help 40-screens, SPEC 3.6, CHANGELOG, DECISIONS, TODO.
- **Commit:** `Notes: 16d the sessions table: keep, delete, the sizes`.

- **Ask the owner** at the end of 5.4 (never `ccboard clean --archive-days 0` without
  `--dry-run`: it removes every unkept session older than a day; and 0 days in Settings
  means no limit): keep a session and see "kept" on its row in `ccboard sessions`;
  `ccboard clean --archive-days 0 --dry-run` lists what would go, the kept session (older
  than a day) not in it; Keep this project's sessions, and the dry run lists none of that
  folder's; delete an old session from the table and see the sizes drop; the ● row's
  Delete… comes back as "not deleted: …".

## 5.5 Budget alerts, compaction warning, turn-cost outliers (9.10 to 9.12)

Written out in [steps.md](steps.md), each with Do / Test / Done when / Help. Build them in
that order, one commit each (9.10 in its three lettered commits). Nothing to decide: they
were written on 2026-12-02 against the code; where the code moved, search for the names,
and if a named function no longer exists, ask the advisor with the step's text.

## 5.6 The Web page pane back on (4.3, B.15)

**What exists:** the pane is complete and tested; `PAGE_PANE = false` in
`app/src/panes/page/index.tsx` hides it from the pane menu and shows a notice in a layout
that has it; the owner turned it off on 2026-12-08: YouTube no longer plays (B.15d had
already turned `/embed/<id>` into the watch page), and a site in a small pane is not
usable.

**Decided (2026-12-10):**
1. Turn `PAGE_PANE` on in a commit of its own, with the notice gone (`Notes: 4.3a the Web
   page pane back`), then **ask the owner** to open a YouTube watch address in it with the
   debug log on and say what the page shows (a player that does not start, "video player
   configuration error", "browser not supported", a blank page).
2. **The first thing to try when it fails** (2026-12-10, from memory, *verify first*):
   YouTube refuses an unknown user agent; Tauri's `WebviewBuilder` has `user_agent(&str)`
   (*verify first* in `cargo doc -p tauri`): set Safari's current UA string on the page
   webviews only (`shell.rs` `page_on_main`), not on the board's. If that does not fix it,
   **ask the advisor** with the owner's description and the debug lines (`page op asked` /
   `page op done`); the advisor may ask for the webview's console (Tauri devtools in a
   debug build: `pnpm -C app tauri dev`, right-click → Inspect in the page webview).
3. **"A site in a small pane is not usable":** the pane's tile (below its threshold) shows
   the address and an "open ⤢" button that zooms the pane (the zoom exists); the full view
   is the page. Nothing more.
4. The owner's checks 4.3 and B.15a–c come back under TODO "Owner checks" (their text is in
   steps.md 4.3).

**Files:** `panes/page/index.tsx`, `app/src-tauri/src/shell.rs`, `docs/help/20-panes.md`
(the pane's section), `docs/SPEC.md` 3.5, `CHANGELOG.md` ("The Web page pane is back").

### 5.6, the steps (the advisor, 2026-12-11)

Checked first: `WebviewBuilder::user_agent(&str)` exists in Tauri 2.13 (`webview/mod.rs`),
so point 2's fix has its API; the Tauri side (`unstable`, `page_on_main`) was never turned
off; the manifest's `off` field is used by the page pane and the pane menu only.

#### 4.3a The Web page pane back

- **Change:** `PAGE_PANE = true`; the off notice (`Off`, `offPane`) gone, the header
  comment rewritten; the manifest's `off` field and the pane menu's filter go with it
  (no other pane used them).
- **Test:** the "turned off" case deleted; the tests register the pane as before.
- **Docs:** help 20-panes, SPEC 3.5, CHANGELOG, a DECISIONS line, TODO (the item built;
  4.3 and B.15a–c back under the owner's checks).
- **Commit:** `Notes: 4.3a the Web page pane back`.

#### 4.3b The Web page tile offers to open the page

- **Change:** the tile shows the host and an "open ⤢" button that zooms this leaf (as the
  full view's ⤢ does); no address: the "No page" line as now.
- **Test:** `page.test.tsx` at tile size: the host and the button; a click zooms this leaf.
- **Docs:** help 20-panes.
- **Commit:** `Notes: 4.3b the Web page tile offers to open the page`.

Then **ask the owner** (point 1): a YouTube watch address in the pane with the debug log
on, and what the page shows; with B.15a–c and 4.3's "Done when". The user agent (point 2)
waits for that answer.

## 5.7 The main JavaScript file over 500 kB (note 1)

**Decided (2026-12-10):** measure, then split by dynamic import, no bundler plugin.
1. `pnpm -C app build` prints each chunk's size; write them in the commit body (phase 1.4
   wrote the baseline).
2. `app/src/panes/registry.ts` imports every pane statically. Make the two games and the
   plot pane (uplot) lazy: `definePane` (or the registry) accepts `load: () => import("./
   games/runner")` and the leaf renders a `React.lazy` component inside the existing error
   boundary with a "loading…" fallback; the manifest stays static (the pane menu needs it).
   *Verify first* how `definePane.ts` and `PaneFrame.tsx` resolve `module.Full`.
3. Done when the main chunk is under 500 kB and the games and plot load on first use
   (`games.test.tsx` and `plot.test.tsx` pass with `await screen.findBy…`).
4. CHANGELOG: "The board loads faster: the games and the plot load when first shown."
   DECISIONS: `- <date> · owner's note 1 · The games and the plot pane load on demand
   (dynamic import), main chunk <size> kB from <size> kB; nothing else is split.`

## 5.8 `serve` and Tailscale from the app (note 36)

**Decided by the owner, 2026-12-10: only "Open in browser" for v1.** "Share on my tailnet"
stays the command inside the app (`ccboard serve --tailscale`, help 70); nothing to ask.
"Open in browser" is an app-side menu item (`menu.rs`, no hash) that calls the opener with
`board_url(addr, token)` from the running server (`Server` state in `lib.rs`); the token is
accepted by any client, so the tab works. Help 40-screens the menu list; CHANGELOG.
