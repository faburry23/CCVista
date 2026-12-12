# Phase 8: the release

> **Live plan** (2026-12-10). Rules: [next.md](next.md) §0. Status: [TODO.md](../../TODO.md).
> Mechanical; expand with the advisor only if a step is unclear.

## 8.1 CHANGELOG, README, version

1. `CHANGELOG.md`: the "Unreleased" heading becomes `## 1.0.0 · <date>`; a new empty
   `## Unreleased` above it. Read every line once: a line that says "done <date>" or names
   a note number is rewritten as what the user gets (the notes are internal); a line about
   something since removed or renamed (the lock, "Follow all") is deleted. No new facts.
2. `README.md`: "Status: in development, macOS first. There is no installer yet: build it
   from source." becomes "Status: 1.0, for testers. Packages for macOS (Apple silicon),
   Linux and Windows are on the releases page; macOS is the one tested by hand; the other
   two are built by CI and untested (tell us)." The "Getting started" keeps the build from
   source as the second way. "Opening a downloaded build" stays.
3. Version `1.0.0` in `Cargo.toml` (workspace), `app/src-tauri/tauri.conf.json`,
   `app/package.json`; `sdk/pane-sdk` keeps its own version. `cargo build` updates
   `Cargo.lock`.
4. Commit: `Release: 1.0.0`.

## 8.2 The eight-hour run (4.5) as acceptance

**Ask the owner** to run it on a working day: `make measure MEASURE_ARGS="--find --seconds
28800 --interval 30 --log ~/Desktop/measure.csv"` with the app open on the side monitor,
the `twelve` layout, Claude working as usual; and to note Activity Monitor's number for the
WebKit helper at the start and the end. Then the owner gives the CSV's last table (the
command prints it) and the two numbers; the session writes them in `docs/MEASURE.md` under
a dated heading as the earlier results are written (date, commit, machine, layout, what
Claude did), compares with the budgets (RSS growth under 20 %; idle CPU under 0.5 %), and
ticks 4.5. If growth is over 20 %: **stop, ask the advisor** with the table; the leak is
found before the tag (SPEC 15 says so).

## 8.3 The tag

1. The owner pushes `dev` and opens the pull request (or says to): `git push origin dev
   && gh pr create --base main --head dev --title "v1.0.0" --body "<the CHANGELOG's 1.0.0
   section>"`; CI green on the three systems (`gh pr checks --watch`); a red check is a
   `Fix:` step first.
2. The owner merges (a merge commit). Then the owner tags: `git fetch origin && git tag
   v1.0.0 origin/main && git push origin v1.0.0`. `release.yml` builds the draft release.
3. The owner opens the draft release on GitHub, checks the four packages are attached,
   pastes the CHANGELOG section as the release notes, and publishes it. README's releases
   link then works.
4. The session records in TODO.md: "v1.0.0 released <date>", moves `docs/plans/phase-*.md`
   that are done to `docs/archive/` with the archive header, deletes their paragraphs in
   `next.md`, and asks the owner what comes next (the signed updater, note 32, is the one
   item already named).
