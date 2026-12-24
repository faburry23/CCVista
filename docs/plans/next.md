# The road to v1: the index

> **Live plan**, written 2026-12-07, rewritten 2026-12-10 when the owner defined v1 and
> asked for a plan a session can execute without deciding anything. Status lives only in
> [TODO.md](../../TODO.md) ("Next for Claude, in order: the road to v1"); this file is the
> index and the rules; each phase has its own file, `docs/plans/phase-N-*.md`. When a phase
> is done, its file moves to `docs/archive/` with the archive header, its paragraph here is
> deleted and its lines in TODO.md go, in the same commit.

**v1 (owner, 2026-12-10)** is the whole backlog on the latest crates and packages, with two
or more windows: the release users are given to test. Linux and Windows ship as CI-built,
untested packages. The cost features 9.10 to 9.12 and the Web page pane are in. Updates
stay a Help item that opens the releases page (the app never connects); the signed updater
(note 32) is after v1.

**Before the phases, since 2026-12-23:** TODO.md's "Next for Claude" begins with what the
session of 2026-12-23 left (the full check on the merged `dev`, the batches in worktrees,
the push); [handover-2026-12-23.md](handover-2026-12-23.md) says how to do each. The
phases below follow it.

## 0. How to work this plan (read first, every session, every time)

1. **You execute; you do not decide.** The plan files were written by a session that read
   the code (2026-12-10). Where a step says what to do, do that. Where the code differs
   from what a step says (a function moved, a field renamed), search for the name, and if
   the difference changes what the step means, stop and ask the advisor with the step's
   text and the exact lines pasted in. Where a step says **Ask the advisor** or **Ask the
   owner**, stop there and ask, and do nothing of that step until answered. Where you find
   yourself choosing between two ways and the plan does not say which: that is a decision,
   and you do not make it; ask the advisor (with both ways written out), and if the advisor
   cannot settle it from the plan, the owner. Never fill a gap with a guess, and never
   report something done, checked or passing that you did not do, check or see pass.
2. **Facts marked "verify first"** were written from memory, not read from a document. Before
   the first line of code that depends on one, confirm it (`cargo doc -p <crate> --open`,
   the crate's README in `~/.cargo/registry`, the Tauri docs at tauri.app, the package's
   README in `app/node_modules`). If it is not so, ask the advisor; do not work around it.
3. Session start: `git status` (clean, on `dev`), `git log -3 --oneline`, read TODO.md
   "Next for Claude". The first unticked line names the step; open its phase file and that
   step. Say in one line which step you start. Do that step only.
4. Read every file a step names **before** changing it, whole. Line numbers in the plan are
   from 2026-12-10 and move: search for the names.
5. Write the test first when the step gives one, see it fail, then make it pass. A step's
   **Done when** is the bar: nothing more, nothing less.
6. Before every commit: `make lint && make test`, both exit 0 (the full output is in
   `target/test.log`). Then the docs checklist (CLAUDE.md): TODO.md ticked; `docs/SPEC.md`
   if behaviour it describes changed; the `docs/DECISIONS.md` line the step gives, verbatim
   (never one of your own without the step saying so); `docs/help/` if the user sees or
   presses something new (SPEC 13, rule 13: keys as `{key:<id>}`); `CHANGELOG.md` under
   "Unreleased" with the sentence the step gives.
7. Commit subjects as the step gives them. Body: what was done, what the tests cover, what
   was left out and why. End with the attribution line the session's reminder gives.
8. **Commit after each green step; push only when the owner says so**, and then push and
   open the pull request from `dev` to `main` together (CLAUDE.md). Never push to `main`;
   merge only when the owner says so (a merge commit, never a squash). The owner's wish
   (2026-12-10): the next push and CI is v1, with one exception the owner agreed to the
   same day: a pull request after phase 1 (step 1.9), so Linux and Windows CI see the
   upgrades early, pushed only when the owner says so (owner, 2026-12-10).
9. **Stop and write to the owner** (in your reply, not in a file) when: a Done-when item
   cannot be met after a real try; a test fails sometimes; a real log differs from
   `docs/LOG_FORMAT.md`; a step says "Ask the owner"; you would need to read anything under
   `~/.claude/projects`, `~/.claude/sessions` or the app's data folder (never do that; the
   opt-in `CCVISTA_REAL_LOGS=1 cargo test -p ccvista-core --test real_logs -- --nocapture`
   prints keys and types only and is the one allowed look). Report the exact command and
   the exact output.
10. Do not redesign, do not refactor around a step, do not add dependencies outside
    `docs/SPEC.md` section 4 (a step says so when one is allowed). Small, boring code;
    functions under 50 lines; comments say why. No `any` in TypeScript; no `unwrap()` on
    user data in Rust.
11. **Checkboxes (`- [ ]`) only in TODO.md** (`make lint` fails otherwise). Plan files use
    numbered steps.
12. **The step template.** Every step in the phase files has the same parts; do them in
    this order: *Read first* (files, whole) · *Change* (file by file) · *Test* (file, test
    name, what it asserts; write it first) · *Done when* · *Docs* (the exact sentences) ·
    *Commit* (the subject) · *Ask* (where to stop and who to ask). A step without an *Ask*
    part has none: do not invent a question, do not stop.

## The phases, in order

1. **[Phase 1, the upgrades](phase-1-upgrades.md).** notify 9 (done), React 19 with
   react-markdown 10, eslint-plugin-react-hooks 7, eslint 10, Vite 8, vitest 5 with jsdom 31, the
   small Rust ones, TypeScript 7 if possible, Dependabot offers majors again. Built first
   so every later phase is written once, on the versions that ship.
2. **[Phase 2, fixes and decisions](phase-2-fixes.md).** Note 22 (owner's check), note 30
   (the board subscribes by id from the start; checked 2026-12-15), note 31 (the webhook; owner's
   choice), note 40 (macOS's file-access reason), Phase 10's re-read of every archived step.
3. **[Phase 3, the board's structure](phase-3-home-linked-board.md).** Home (note 35) and
   the linked board (note 38).
4. **[Phase 4, windows](phase-4-windows.md).** More than one window (note 10), then a
   session per window and split views (note 17).
5. **[Phase 5, the advanced user's features](phase-5-features.md).** Risk rules in Settings
   (7), Ctrl+O diffs (11), replay controls (15), sessions delete and keep (16), the cost
   features 9.10 to 9.12, the Web page pane back on, the bundle (1), note 36.
6. **[Phase 6, release plumbing and the owner's checks](phase-6-plumbing.md).** The
   pre-release tag, the owner's checks, note 26.
7. **[Phase 7, the tour and Spanish](phase-7-tour-spanish.md).** Once the screens are
   settled.
8. **[Phase 8, the release](phase-8-release.md).** CHANGELOG, README, 1.0.0, the eight-hour
   run, the tag.

Each phase is one or more commits; each commit is green and carries its documents. Phases 1
to 3 are written step by step. Phases 4 to 8 give the architecture, the decisions already
made (dated, so they are not asked again), the open questions and the files; **the first
thing to do in each of those phases is to ask the advisor to expand its file into steps of
the template against the code as it is then**, commit that expansion as a docs commit, and
only then start.
