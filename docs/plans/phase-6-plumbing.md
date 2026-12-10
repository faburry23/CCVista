# Phase 6: release plumbing and the owner's checks

> **Live plan** (2026-12-10), architecture level. Rules: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). **First step: ask the advisor to expand this file into steps of
> the template**, commit the expansion, then start.

## 6.1 The release workflow and a pre-release tag

**What exists:** `.github/workflows/release.yml` runs on a tag `v*`, builds the four
packages with `tauri-apps/tauri-action@v1` (a signed step when six Apple secrets exist,
else the unsigned one; `--config src-tauri/tauri.sidecar.json`), as a draft release. No
tag has ever been pushed (checked 2026-12-10: `git ls-remote --tags origin` is empty; the
"0.2 tag of 2026-12-04" in TODO was a test tag since deleted). Version `0.1.0` in
`Cargo.toml` (workspace), `app/src-tauri/tauri.conf.json`, `app/package.json`.

**Steps (to expand):**
1. Read `tauri-action` v1's README (`https://github.com/tauri-apps/tauri-action`): the
   inputs used (`projectPath`, `tauriScript`, `args`, `tagName`, `releaseName`,
   `releaseDraft`) still exist under those names, or renamed; fix the file. Note the
   `GITHUB_TOKEN` permission the README asks for (`contents: write`) is in the workflow's
   `permissions:`.
2. Version `0.2.0` in the three files (one commit, `Release: 0.2.0`); `CHANGELOG.md`
   stays "Unreleased" until phase 8.
3. **Ask the owner** to push and tag: the owner pushes `dev` (or says to), the pull
   request is opened, and after merge the owner tags `v0.2.0-rc.1` on `main` (a tag on
   `dev` would build too, but the release should be from `main`). Tell the owner the exact
   commands: `git tag v0.2.0-rc.1 main && git push origin v0.2.0-rc.1`. (The owner's rule:
   the next push and CI is v1; this pre-release is part of it, not a separate push, if the
   owner merges phases 1 to 5 first. **Ask** which: tag now from `dev`'s state merged, or
   only at phase 8.)
4. Done when the draft release holds `.dmg`, `.AppImage`, `.deb`, `.msi`; the owner opens
   the `.dmg` on a fresh macOS user account following README "Opening a downloaded build"
   and the app runs. Record the result in TODO.md.

## 6.2 The owner's checks

TODO.md "Waiting on the owner" and "Owner checks" list them (9.1 to 9.9, B.17, FLW-5, 22,
39, 9.13, 4.4, 4.5, 7.2, 7.3, 8.2, 3.7, 5.1). The executing session's job: give the owner
one list in the reply, grouped by the screen or feature, each with its one-line check and
what "pass" looks like, and record each answer in TODO.md the day it comes (tick, or the
failure as a new TODO line under the phase it belongs to, with the owner's words). Nothing
to build unless a check fails; a failure is a bug step: write it with the template, **ask the
advisor** for the expansion, fix, commit `Fix: <what the owner saw>`.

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
