# Phase 6: release plumbing and the owner's checks

> **Live plan** (2026-12-10), architecture level. Rules: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). 6.1 and 6.2 expanded into steps of the template with the
> advisor on 2026-12-21. **6.3 was never expanded and is built** (2026-12-22): its parts
> 1 to 3 from the "Decided" list below and the owner's answers of that day, part 4 has
> nothing to build. What is built, its tests and what is not verified:
> [issues.md](issues.md) 39, "Plan 6.3". Left: the owner's checks (TODO).

## 6.1 The release workflow and a pre-release tag

**What exists:** `.github/workflows/release.yml` runs on a tag `v*`, builds the four
packages with `tauri-apps/tauri-action@v1` (a signed step when six Apple secrets exist,
else the unsigned one; `--config src-tauri/tauri.sidecar.json`), as a draft release. No
tag has ever been pushed (checked 2026-12-10: `git ls-remote --tags origin` is empty; the
"0.2 tag of 2026-12-04" in TODO was a test tag since deleted). Version `0.2.0` (since 2026-12-22, step 6.1b; the five `tests/fixtures/frames/*.json` were
regenerated with it, since their welcome frame holds the real version and
`the_boards_frame_fixtures_are_current` compares it: 6.1b's "Not changed" list was wrong
about them) in
`Cargo.toml` (workspace), `app/src-tauri/tauri.conf.json`, `app/package.json`.

### 6.1a `tauri-action` v1's inputs (done with this expansion, 2026-12-21)

Read on 2026-12-21 through `gh api` from `tauri-apps/tauri-action` at the commit
`release.yml` pins: the tag `v1.0.0` is an annotated tag whose object is `1deb371…`, the
sha in the file, so the pin is v1.0.0.
- `action.yml` at that commit has all six inputs the file uses, under the same names:
  `projectPath`, `tauriScript`, `args`, `tagName`, `releaseName`, `releaseDraft`. Nothing to
  rename.
- The README's example job has `permissions: contents: write`; `release.yml`'s job has it.
- The README: "Relative paths provided via the `--config` flag will be resolved relative to
  [`projectPath`]", so `--config src-tauri/tauri.sidecar.json` with `projectPath: app` is
  `app/src-tauri/tauri.sidecar.json`, the file `make build` merges.
- `uploadUpdaterJson` defaults to `true`, "only relevant if the updater is configured";
  `tauri.conf.json` has no `updater`, so no `latest.json` is made (the updater is after v1,
  note 32).
- v1.0.1 exists (2026-12-17): `retryAttempts` now covers creating or fetching the release
  too, and `latest.json` uploads no longer overwrite each other. Moving the pin is not part
  of this step; it is the owner's choice (or Dependabot's pull request).

`release.yml` is not changed.

### 6.1b Version 0.2.0

- *Read first:* `Cargo.toml` (workspace `[workspace.package]`), `app/src-tauri/tauri.conf.json`,
  `app/package.json`; `docs/FEATURES.md` lines naming `tauri.conf.json`'s version (search
  `version 0.1.0` and `0.2.0 in three files`).
- *Change:* `version = "0.2.0"` in `Cargo.toml`; `"version": "0.2.0"` in `tauri.conf.json`
  and `app/package.json`. `Cargo.lock` follows (the build rewrites the workspace crates'
  four `version = "0.1.0"` lines; nothing builds with `--locked`). Not changed: the
  `"0.1.0"` in test frames and fixtures (`crates/core/tests/frames.rs`, `crates/core/src/diag.rs`,
  `app/src/store/apply.test.ts`, `tests/fixtures/frames/*.json`) and in SPEC 8's and PROTOCOL's
  welcome example, which are sample data and compare nothing with the real version;
  `sdk/pane-sdk` (0.2.1, its own line of versions); `docs/DECISIONS.md` and `docs/archive/`
  (history).
- *Test:* none new; `make lint && make test` green. `ccvista --version` (from `make build`
  or `cargo run -p ccvista -- --version`) prints 0.2.0.
- *Done when:* the three files say 0.2.0; `Cargo.lock` agrees; lint and tests pass.
- *Docs:* FEATURES.md's two lines (the `tauri.conf.json` entry's "version 0.1.0" becomes
  0.2.0; the "Nice to have" line's "while TODO 127 plans 0.2.0" is dropped, the lint idea
  kept); this file's "What exists" sentence on the version; TODO.md's 6.1 line says 0.2.0
  is in. `CHANGELOG.md` stays "Unreleased" until phase 8; no DECISIONS line (nothing is
  chosen).
- *Commit:* `Release: 0.2.0`.
- *Ask:* none.

### 6.1c The pre-release tag (the owner)

- *Ask the owner,* in the reply: push `dev`, open the pull request, and after the merge tag
  `main` (the release is built from `main`). `v0.2.0-rc.1` and `v0.2.0-rc.2` are tagged;
  the next is `v0.2.0-rc.3`: `git fetch origin && git tag v0.2.0-rc.3 origin/main && git
  push origin v0.2.0-rc.3`. When the workflow is done, the notes go in and the draft is
  published: `gh release edit v0.2.0-rc.3 --notes-file docs/release-notes/0.2.0-rc.3.md`,
  a look at the draft, `gh release edit v0.2.0-rc.3 --draft=false`. Claude never tags,
  merges or publishes.
- *Done when:* the draft release holds `.dmg`, `.AppImage`, `.deb`, `.msi`; the owner opens
  the `.dmg` on a fresh macOS user account following README "Opening a downloaded build"
  and the app runs.
- *Docs:* TODO.md's 6.1 line: the result, ticked or what failed, the day the owner reports
  it.

## 6.2 The owner's checks

TODO.md "Waiting on the owner" and "Owner checks" list them (9.1 to 9.9, B.17, FLW-5, 22,
39, 9.13, 4.4, 4.5, 7.2, 7.3, 8.2, 3.7, 5.1). The executing session's job: give the owner
one list in the reply, grouped by the screen or feature, each with its one-line check and
what "pass" looks like, and record each answer in TODO.md the day it comes (tick, or the
failure as a new TODO line under the phase it belongs to, with the owner's words). Nothing
to build unless a check fails; a failure is a bug step: write it with the template, **ask the
advisor** for the expansion, fix, commit `Fix: <what the owner saw>`.

### 6.2a The list (given 2026-12-21)

- *Read first:* TODO.md "Next for Claude" (the "left:" part of each phase line), "Waiting on
  the owner", "Owner checks"; each check's "Done when" where TODO points to one
  (steps.md, archive/phases.md, the phase files).
- *Change:* none in the code. The list goes in the reply to the owner, grouped by screen
  or feature, one line per check with what "pass" looks like; checks that load the app
  heavily (the games, the Web page pane, the longest session, several windows) marked as
  not during an eight-hour measurement (the partial run of 2026-12-15 grew with active
  testing).
- *Done when:* the owner has the list; TODO.md is unchanged until answers come.
- *Docs:* none until answers; then TODO.md the same day (6.2 above).
- *Commit:* with this expansion (docs).
- *Ask:* none; the answers come when the owner tests.

## 6.3 Note 26: better notifications

**What exists:** notifications are built in `protocol/notify.rs` (`Notice { title, body,
kind, turn, finding }`), shown by `AppShell::notify` through `tauri-plugin-notification`; a
dangerous command behind a prompt gives "CCVista found something · Needs approval · a
dangerous command" and then a plain "Claude needs your approval" (the duplicate the owner
noted).

**Decided (2026-12-10):**
1. **The duplicate goes.** Built 2026-12-22 by another rule (owner, 2026-12-22): **one
   approval notice for one open prompt**, told by the state's `statusUpdatedAt`; a second
   for the same prompt only when it adds "a dangerous command", none after one that said
   it; without that time, once per call as before. The rule first written here, a skip by
   the call id of the last Danger finding notified, was not built: it matched neither real
   case (a prompt seen before its call's line; a second call's line while the prompt is
   open). Tests: `tests/hub.rs`
   `a_prompt_seen_before_its_calls_line_is_one_notice_unless_the_call_is_dangerous` and
   `another_calls_line_while_a_prompt_is_open_brings_no_second_notice`; `notify.rs`
   `one_open_prompt_is_one_approval_notice_unless_a_later_one_adds_the_danger`.
2. **Text** (built 2026-12-22): each kind's title names the project folder when known
   ("Claude needs your approval · demo"); the body as today; never session content.
3. **Sound** (built 2026-12-22 as one switch, the owner's answer): *verify first* that `tauri-plugin-notification`'s builder takes `.sound(name)`;
   a setting `notify.sound` (`"default" | "none"`, default `"default"`) and per kind nothing
   more (the owner said "different sounds"; **ask the owner** when expanding whether one
   system sound per kind is wanted, with the names macOS offers, or one switch; recommended:
   one switch).
4. **Colours:** macOS notifications take no colour; nothing to do; say so in the Decisions
   line.

**Files:** `protocol/notify.rs`, `hub.rs` (`send_status`), `app/src-tauri/src/shell.rs`,
`Screens.tsx` (Settings), SPEC 12 and 3.7, help 50-notifications, CHANGELOG.
