# Phase 6: release plumbing and the owner's checks

> **Live plan** (2026-12-10), architecture level. Rules: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). 6.1 and 6.2 expanded into steps of the template with the
> advisor on 2026-12-21; **6.3 is not expanded yet**: ask the advisor to expand it (its
> *verify first* on the notification plugin and its question to the owner come with that)
> before starting it.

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
- *Test:* none new; `make lint && make test` green. `ccboard --version` (from `make build`
  or `cargo run -p ccboard -- --version`) prints 0.2.0.
- *Done when:* the three files say 0.2.0; `Cargo.lock` agrees; lint and tests pass.
- *Docs:* FEATURES.md's two lines (the `tauri.conf.json` entry's "version 0.1.0" becomes
  0.2.0; the "Nice to have" line's "while TODO 127 plans 0.2.0" is dropped, the lint idea
  kept); this file's "What exists" sentence on the version; TODO.md's 6.1 line says 0.2.0
  is in. `CHANGELOG.md` stays "Unreleased" until phase 8; no DECISIONS line (nothing is
  chosen).
- *Commit:* `Release: 0.2.0`.
- *Ask:* none.

### 6.1c The pre-release tag (the owner)

- *Ask the owner,* in the reply (not before 6.1b is committed): push `dev` and open the pull
  request now, or wait to merge phases 1 to 6 together; after the merge, tag on `main`:
  `git tag v0.2.0-rc.1 main && git push origin v0.2.0-rc.1` (a tag on `dev` would build
  too; the release should be from `main`). No tag exists on the remote yet (checked
  2026-12-21: `git ls-remote --tags origin` is empty). Claude never tags or pushes.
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
dangerous command behind a prompt gives "ccboard found something · Needs approval · a
dangerous command" and then a plain "Claude needs your approval" (the duplicate the owner
noted).

**Decided (2026-12-10):**
1. **The duplicate goes:** the notifier remembers the call id of the last Danger finding it
   notified; the approval notice for that same call (the hub passes `call` to
   `Notifier::status`) is skipped. Test in `notify.rs`: a danger for call X then approval for
   X gives one notice; approval for Y gives its own.
2. **Text:** each kind's title names the project folder when known ("Claude needs your
   approval · demo"); the body as today; never session content.
3. **Sound:** *verify first* that `tauri-plugin-notification`'s builder takes `.sound(name)`;
   a setting `notify.sound` (`"default" | "none"`, default `"default"`) and per kind nothing
   more (the owner said "different sounds"; **ask the owner** when expanding whether one
   system sound per kind is wanted, with the names macOS offers, or one switch; recommended:
   one switch).
4. **Colours:** macOS notifications take no colour; nothing to do; say so in the Decisions
   line.

**Files:** `protocol/notify.rs`, `hub.rs` (`send_status`), `app/src-tauri/src/shell.rs`,
`Screens.tsx` (Settings), SPEC 12 and 3.7, help 50-notifications, CHANGELOG.
