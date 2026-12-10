# The road to v1: the upgrades to the release

> **Live plan**, written 2026-12-07, rewritten 2026-12-10 when the owner defined v1. Status
> lives only in [TODO.md](../../TODO.md) ("Next for Claude, in order: the road to v1");
> this file says how. When a phase is done, delete its section here and its lines there, in
> the same commit.

**v1 (owner, 2026-12-10)** is the whole backlog on the latest crates and packages, with two
or more windows: the release users are given to test. Linux and Windows ship as CI-built,
untested packages. The cost features 9.10 to 9.12 and the Web page pane are in. Updates
stay a Help item that opens the releases page (the app never connects); the signed updater
(note 32) is after v1. The order, in eight phases (TODO.md has the lines):

1. **The upgrades** (§9, §10, §11 below): built first so every later phase is written once,
   on the versions that ship.
2. **Fixes and decisions** that shape what follows: notes 22 (owner's check), 30, 31, 40,
   and Phase 10's re-read (§12).
3. **The board's structure:** Home (§35), the linked board (§38).
4. **Windows:** note 10, then note 17 (§13).
5. **The advanced user's features:** notes 7, 11, 15, 16; steps 9.10 to 9.12; the Web page
   pane back on; notes 1 and 36 (§14).
6. **Release plumbing and the owner's checks** (§15).
7. **The tour and Spanish**, once the screens are settled (notes 27, 28).
8. **The release:** CHANGELOG, README, 1.0.0, the eight-hour run, the tag (§16).

Each phase is one or more commits; each commit is green (`make lint && make test`) and
carries its documents (CLAUDE.md, "Before each commit, the docs checklist"). A phase's
"how" below is written in detail when its turn comes, from the owner's note; the later
sections are pointers until then.

## 0. How to work this plan (read first, every session)

1. `git status` (clean, on `dev`), `git log -3 --oneline`, read `TODO.md` "Next for Claude".
   The first unticked line names the phase; open its section here (FLW-4 and FLW-5 are
   done: [archive/follow.md](../archive/follow.md)). Say in one line which step you start.
   Do that step only.
2. Read every file a step names **before** changing it, whole. The line numbers given here
   are from 2026-12-07 and may have moved: search for the names, not the numbers.
3. Write the test first when the step gives one, see it fail, then make it pass. A step's
   **Done when** is the bar; nothing more.
4. Before every commit: `make lint && make test`, both exit 0. Then the docs checklist:
   tick or edit `TODO.md`; `docs/SPEC.md` if behaviour it describes changed; one line in
   `docs/DECISIONS.md` if you chose something the plan did not say; `docs/help/` if the user
   sees or presses something new (SPEC 13, rule 13: keys as `{key:<id>}`); `CHANGELOG.md`
   under "Unreleased" if a user would notice.
5. Commit subjects: `Follow: FLW-4a <what>`, `Notes: 6 <what>`, `Deps: notify 9 <what>`. Body:
   what was done, what the tests cover, what was left out and why. End with the
   attribution line the session's reminder gives.
6. **Commit after each green step; push only when the owner says so**, and then push and
   open the pull request from `dev` to `main` together (CLAUDE.md, "Work on `dev`"). Never
   push to `main`; merge only when the owner says so (a merge commit, never a squash).
7. **Stop and write to the owner** (in your reply, not in a file) when: a Done-when item
   cannot be met after a real try; a test fails sometimes; a real log differs from
   `docs/LOG_FORMAT.md`; a step says "owner decides"; you would need to read anything under
   `~/.claude/projects`, `~/.claude/sessions` or the app's data folder (never do that; the
   opt-in `CCBOARD_REAL_LOGS=1 cargo test -p ccboard-core --test real_logs -- --nocapture`
   prints keys and types only and is the one allowed look). Report the exact command and
   the exact output.
8. Do not redesign, do not refactor around a step, do not add dependencies outside
   `docs/SPEC.md` section 4 (a Decisions line if you must). Small, boring code; functions
   under 50 lines; comments say why.

## 9. notify 7 → 9 (the file watcher)

Read TODO.md "Major upgrades waiting", the `notify` line. Where: `crates/core/Cargo.toml`
`notify = "7"`; `crates/core/src/follow/watch.rs` (`recommended_watcher`, `Watcher::watch`,
`RecursiveMode::NonRecursive`, the `Event` callback); `crates/core/src/protocol/hub.rs` ~80
and ~498 hold a `RecommendedWatcher`.
1. Read notify's changelog for 8.0 and 9.0 (`https://github.com/notify-rs/notify/blob/main/CHANGELOG.md`;
   if the network is not available, `cargo doc -p notify --open` after the bump and read the
   `Watcher` trait and `Event`). Write the breaking changes that touch these three uses in
   the commit body.
2. `Cargo.toml`: `notify = "9"`; `cargo update -p notify`; fix what no longer compiles.
   If notify 9 pulls a crate the core must not have (`make lint`'s network check and `cargo
   deny` tell), stop and report.
3. Behaviour to keep: a folder that does not exist yet is not watched and `watching` is
   false (poll fallback, `POLL_FALLBACK`); a watcher dropped stops; macOS FSEvents and Linux
   inotify both deliver on a file written in a watched folder.
4. Tests that prove it: `crates/core/tests/follower.rs`
   `file_system_notifications_report_a_growing_log`, `status_is_read_once_a_second_unless_woken`,
   and the hub tests; CI's three systems on the next pull request (opened when the owner
   asks; watch `gh pr checks`). Windows is the one to watch: ReadDirectoryChanges quirks.
- Done when: `make lint && make test` green here, CI green on the three systems, a
  Decisions line (the version and what changed). Tick the line in TODO.md.

## 10. React 18 → 19, react-markdown 9 → 10

Read the TODO line. Where: `app/package.json` (`react`, `react-dom` ^18.3.1,
`react-markdown` ^9, `@types/react`, `@types/react-dom` ^18.3; `@testing-library/react` ^16
already supports 19). The SDK (`sdk/pane-sdk`) has no React.
1. Read React 19's upgrade guide (`https://react.dev/blog/2024/04/25/react-19-upgrade-guide`)
   and react-markdown 10's release notes. The board's exposure, checked 2026-12-07:
   `ReactDOM.createRoot` already (main.tsx); no `forwardRef`, `defaultProps`, `propTypes`,
   `react-dom/test-utils`, or `useRef<T>()` without an argument; `act` comes from
   `@testing-library/react` everywhere. **Six uses of the global `JSX` namespace**, which
   `@types/react` 19 removes: `app/src/shell/Search.tsx:51`, `app/src/panes/recap/index.tsx:88`,
   `app/src/panes/diffs/index.tsx:115, 134, 179, 180`. Replace `JSX.Element` with
   `React.JSX.Element` (or `ReactElement` from "react").
2. `pnpm -C app up react@19 react-dom@19 @types/react@19 @types/react-dom@19 react-markdown@10`.
   `pnpm -C app install`. `make lint` (tsc and eslint first), then `make test`.
3. Expect: type errors from the `JSX` namespace (step 1), possibly from `ref` typing and
   from react-markdown's `components` prop types. Fix each at its line; no `any`.
   `console.error` noise about `act(...)` in tests is a sign of a real change in React 19's
   scheduling: read it, do not silence it.
4. Keep `@vitejs/plugin-react` 4, `eslint-plugin-react-hooks` 5, `vitest` 4 and `jsdom` 25
   in this phase; they are separate TODO lines, after this one.
- Done when: `make lint && make test` green, CI green on the three systems, `pnpm -C app
  build` warns of nothing new, a Decisions line. **Then stop and ask the owner to check
  the board by hand** (every pane once, the games, a replay, the settings screen): that is
  part of the TODO line's Done-when and only the owner can do it. Tick the line when the
  owner says so.

## 11. The other upgrades

After React 19, one commit each (TODO.md "Major upgrades waiting" has the notes from
Dependabot's run): eslint-plugin-react-hooks 7 (work through the React Compiler warnings,
no rule turned off without a Decisions line); Vite 7 with @vitejs/plugin-react 5; vitest 5
with jsdom 31 in `app` and `sdk/pane-sdk` together; tokio-tungstenite 0.29 (on the
tungstenite axum uses), similar 3, getrandom 0.4; TypeScript 7 only if typescript-eslint
supports it that day (else report and leave the line open). Last, `.github/dependabot.yml`
stops skipping majors. Done when: `make lint && make test` green, CI green on the three
systems, a Decisions line per upgrade that changed behaviour.

## 12. Fixes and decisions (phase 2)

- **Note 30:** ask the advisor which fix (A, one shared follower; B, the board subscribes by
  id from the start), then build it with a hub test that the log is read once at start.
- **Note 31:** ask the owner: remove the webhook, or keep it Tailscale-only with the help's
  steps. Then do that, with SECURITY.md and the help.
- **Note 40:** `NSDesktopFolderUsageDescription`, Documents and Downloads in the app's
  Info.plist (Tauri's `bundle.macOS.infoPlist`), a help line in 90-troubleshooting.
- **Phase 10's re-read:** every ticked step in `docs/archive/phases.md` against the code,
  one commit per mismatch found, or one line here saying none was.

## 35. Home

Detail: [owner-notes.md](owner-notes.md) 35 (decided 2026-12-09). **Before any code,
restate the decided design to the owner in one paragraph and wait for the yes.** Then
build it in steps, one commit each, and **stop when Home is first visible** for the
owner's test. Use the advisor before the first step.

## 38. The linked board

Detail and steps: [owner-notes.md](owner-notes.md) 38 (decided 2026-12-09, "soon"). The
open questions listed there are the owner's at build time: ask them first. Ask the owner
before rewriting SPEC 3.3 (it says the per-pane behaviour is kept); the Decisions line
goes in that commit.

## 13. Windows (phase 4)

Detail: [owner-notes.md](owner-notes.md) 10 and 17. Note 10 first: windows `main`,
`main-2`, … from the same board address with the window's name in it, a layout and a
follow target per window, the tray shows the last focused one; a board test that two
windows' layouts stay apart, and the owner's check on two monitors. Note 17 after it: the
store kept per subscription (`sub`, always `"main"` today) and each pane bound to one;
a phase of its own. Both after Home and the linked board: a window holds tabs and one
paused state.

## 14. The advanced user's features (phase 5)

Detail: [owner-notes.md](owner-notes.md) 7, 11, 15, 16, 1, 36 and [steps.md](steps.md)
9.10 to 9.12, 4.3 and B.15. Note 11 and the Web page pane each start with a question to the
owner (the `.diff` file or `code --diff`; why YouTube no longer plays embedded, and what
to do if it cannot).

## 15. Release plumbing and the owner's checks (phase 6)

`release.yml`'s `tauri-action` v1 inputs checked against its README; version 0.2.0; a
pre-release tag; the `.dmg` opened on a fresh user account by the README's steps. Then the
owner's checks in TODO.md ("Waiting on the owner", "Owner checks"), each ticked or moved
to after v1 by the owner. Note 26 last.

## 16. The release (phase 8)

CHANGELOG's Unreleased becomes 1.0.0 with the date; README's status line and the install
steps for the packages; version 1.0.0 in `tauri.conf.json` and the workspace; the
eight-hour run (4.5) with its numbers in docs/MEASURE.md; tag `v1.0.0`. After v1: the
signed updater (note 32) and whatever the owner adds.
