# Phase 1: the upgrades

> **Live plan** (2026-12-10). Rules and the step template: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). Every step here is one commit, subject `Deps: <what>`. The
> notes Dependabot gave are in TODO.md "Major upgrades waiting".

**Why first:** every later phase changes panes, the store and the shell. Built on React 19
and the new tooling, that work is written once and checked once by the owner.

**General procedure for every npm step** (do not vary it):
1. `pnpm -C app outdated` (or `pnpm -C sdk/pane-sdk outdated`) to see the versions offered.
2. Read the package's changelog or release notes for the majors crossed (the file in
   `app/node_modules/<pkg>/CHANGELOG.md` when it has one; else the GitHub releases page).
   Write the breaking changes that touch this repository in the commit body.
3. `pnpm -C app up <pkg>@<major> ...` for the packages the step names, nothing else.
   `pnpm -C app install`. Then `make lint` (tsc, eslint, prettier run first) and `make test`.
4. Fix each error at its line, by what the changelog says. No `any`, no `// @ts-ignore`,
   no `eslint-disable` without the step allowing it. `console.error` noise in tests is a
   real change in behaviour: read it; do not silence it.
5. `pnpm -C app build` must print no new warning (compare with the build before the step:
   run it once before `pnpm up` and keep the output in your reply).
6. Done when the step says; then TODO.md ticked and the Decisions line the step gives.

**General procedure for every cargo step:** `Cargo.toml` of the crate named; `cargo update
-p <crate>`; `cargo build --workspace`; `make lint && make test`; and for the core
`cargo deny --manifest-path crates/core/Cargo.toml check bans` (it is part of `make lint`,
but say in the commit that it passed).

## 1.1 notify 7 → 9 — done 2026-12-10 (e3c45b0)

No code change; Decisions line written. CI on Linux and Windows runs with the next pull
request; phase 1's last step asks the owner about that pull request.

## 1.2 React 18 → 19, react-markdown 9 → 10, @types/react 19

- **Read first:** `app/package.json`; `app/src/main.tsx`; `app/src/shell/Search.tsx`,
  `app/src/panes/recap/index.tsx`, `app/src/panes/diffs/index.tsx` (the six uses of the
  global `JSX` namespace, checked 2026-12-07: `Search.tsx:51`, `recap/index.tsx:88`,
  `diffs/index.tsx:115, 134, 179, 180`; search for `JSX.Element`); every file that imports
  `react-markdown` (`grep -rl "react-markdown" app/src`); `app/src/shell/Help.tsx` (it
  passes `components` to Markdown).
- **Read the guides:** React 19's upgrade guide
  (`https://react.dev/blog/2024/04/25/react-19-upgrade-guide`) and react-markdown 10's
  release notes (`https://github.com/remarkjs/react-markdown/releases`). The board's known
  exposure, checked 2026-12-07: `ReactDOM.createRoot` already; no `forwardRef`,
  `defaultProps`, `propTypes`, `react-dom/test-utils`, or `useRef<T>()` without an
  argument; `act` comes from `@testing-library/react` everywhere (which supports 19 at
  ^16). react-markdown 10: verify first whether the `components` prop's types or the
  default export changed; its changelog says.
- **Change:**
  1. `pnpm -C app up react@19 react-dom@19 @types/react@19 @types/react-dom@19 react-markdown@10`.
  2. `JSX.Element` → `React.JSX.Element` (import `type React from "react"` or use
     `ReactElement` from "react") at the six places and any new one `tsc` finds.
  3. `ref` typing: React 19 passes `ref` as a prop and removes `forwardRef`'s need; the
     board has no `forwardRef`, so expect nothing, but fix what `tsc` names.
  4. Markdown's `components` prop: fix the types as the changelog says; keep the rendering
     the same (`Help.test.tsx` and `messages.test.tsx` check it).
- **Test:** the existing suite (`make test`), and `app/src/App.test.tsx` renders the whole
  board, so a React 19 scheduling difference shows there. Add no test unless something
  broke: then a test for that.
- **Done when:** `make lint && make test` green; `pnpm -C app build` warns of nothing new;
  the `JSX` namespace is gone from `app/src` (`grep -rn "JSX\." app/src` finds only
  `React.JSX`); TODO.md's line is left **unticked** with "built 2026-12-xx; the owner's
  check of the board is left" until the owner checks the board by hand (every pane once, the
  games, a replay, the settings screen, the help) and says so; then tick it.
- **Docs:** `docs/DECISIONS.md` line, verbatim with the date filled in:
  `- <date> · upgrade · React 19, react-markdown 10, @types/react 19: <one sentence on the
  code that changed, e.g. "the six `JSX.Element` types became `React.JSX.Element`; nothing
  else"> ; the board checked by hand by the owner on <date>.` Add the hand-check date when
  the owner gives it (a second commit, docs only).
- **Commit:** `Deps: React 19, react-markdown 10, @types/react 19`.
- **Ask:** the owner, after the commit: "React 19 is in; please check the board by hand
  (every pane once, the games, a replay, Settings, Help) in `make dev` or a build, and say
  what you see." Do not wait idle: go on to 1.3 (lint only) and 1.4 to 1.6 (tooling) while
  the owner checks; they do not change what the user sees.

## 1.3 eslint-plugin-react-hooks 5 → 7

- **Read first:** `app/eslint.config.js` (how the plugin is registered; v7 changes the
  recommended config's name: verify first in its README under `app/node_modules`).
- **Change:** `pnpm -C app up eslint-plugin-react-hooks@7`; the config as the README
  says (`reactHooks.configs['recommended-latest']` or `recommended`; take the one the README
  names for flat config). Run `pnpm -C app lint`. v7 adds the React Compiler rules: expect
  warnings such as `react-hooks/set-state-in-effect`, `react-hooks/refs`,
  `react-hooks/immutability`. For each: fix the code when the fix is local and keeps the
  behaviour (the test suite proves it); when a rule flags a pattern the board relies on
  (the follow state's `setState` in effects is one), **do not turn the rule off and do not
  rewrite the pattern**: list every remaining warning with file and line in your reply and
  **ask the advisor** which to fix and which to allow with a one-line `// eslint-disable-
  next-line <rule> -- <why>` comment. The advisor's answer goes in the commit body.
- **Test:** `make lint` is the test; `make test` must stay green after each code fix.
- **Done when:** `make lint` exits 0 with no warning left unexplained; TODO.md ticked.
- **Docs:** Decisions line: `- <date> · upgrade · eslint-plugin-react-hooks 7 (the React
  Compiler rules): <N> warnings fixed in the code, <M> allowed in place with a reason
  (<rule names>), none turned off globally.`
- **Commit:** `Deps: eslint-plugin-react-hooks 7, the React Compiler rules`.

## 1.4 Vite 6 → 7 with @vitejs/plugin-react 4 → 5

- **Read first:** `app/vite.config.ts` (the `woff2Only` plugin, `server.fs.allow`, the
  `test` block), `app/package.json`, `app/tsconfig*.json`. Vite 7 raised Node's minimum to
  20.19 or 22.12 (verify first in Vite's migration guide,
  `https://vite.dev/guide/migration`); the owner has Node 22 and CI uses 22 (`ci.yml`,
  `release.yml`: check the exact minor pinned there, `node-version: 22` takes the latest).
  Vite 7's default browser target changed to "baseline-widely-available" (verify first):
  the app's WebKit (macOS 10.13 minimum in `tauri.conf.json`!) is older than that. **Ask the
  advisor** before changing anything whether `build.target` must be set explicitly (e.g.
  `safari13`) for the Tauri webview on the minimum macOS, and what value; put the answer in
  the config as a comment and in the Decisions line.
- **Change:** `pnpm -C app up vite@7 @vitejs/plugin-react@5`; `/// <reference
  types="vitest/config" />` stays until 1.5; fix the config as the migration guide says.
- **Test:** `make test`; `pnpm -C app build`; `make dev` starts (the Tauri dev command uses
  Vite's dev server on port 1420: run `pnpm -C app dev` for ten seconds and see it listen).
- **Done when:** `make lint && make test` green; `pnpm -C app build` warns of nothing new
  and the output's main chunk size is noted in the commit body (phase 5's bundle step
  compares against it).
- **Docs:** Decisions line: `- <date> · upgrade · Vite 7, @vitejs/plugin-react 5: build
  target <value, or "default kept"> (<why>); nothing else changed.`
- **Commit:** `Deps: Vite 7, @vitejs/plugin-react 5`.

## 1.5 vitest 4 → 5 and jsdom 25 → 31 (app and SDK together)

- **Read first:** `app/vite.config.ts` `test` block, `app/src/test-setup.ts`,
  `sdk/pane-sdk/package.json` and its vitest config, `app/package.json`. vitest 5's
  changelog (`https://github.com/vitest-dev/vitest/releases`); jsdom's releases for 26 to
  31 (`https://github.com/jsdom/jsdom/releases`).
- **Change:** `pnpm -C app up vitest@5 jsdom@31` and `pnpm -C sdk/pane-sdk up vitest@5
  jsdom@31` (the SDK has jsdom only if its package.json lists it: check). Fix the config
  keys the changelog renamed. Expect jsdom differences in `scrollTo`, `ResizeObserver`,
  `matchMedia` shims (test-setup.ts has them): a test that fails names the API; add the shim
  there, nothing in the board's code.
- **Test:** `make test` (it runs both packages' vitest). The timing tests
  (`VirtualList.*.test.tsx`, `follow.test.tsx`, `Strip.test.tsx` with its countdown) use fake
  timers: a vitest 5 change in `vi.useFakeTimers` defaults shows there; fix by the changelog.
- **Done when:** `make lint && make test` green in both packages; the number of tests is
  the same as before the step (873 at 2026-12-10, minus none).
- **Docs:** Decisions line: `- <date> · upgrade · vitest 5, jsdom 31 (app and SDK): <what
  changed in the test setup, or "nothing in the tests changed">.`
- **Commit:** `Deps: vitest 5, jsdom 31`.

## 1.6 The small Rust ones: tokio-tungstenite 0.29, similar 3, getrandom 0.4

- **Read first:** `crates/serve/Cargo.toml` (tokio-tungstenite, getrandom), `crates/core/
  Cargo.toml` (similar), the two files that use each (`grep -rn "tungstenite\|getrandom::\|
  similar::" crates`). `cargo tree -p ccboard-serve -i tungstenite` shows which tungstenite
  axum pulls: **tokio-tungstenite must stay on the tungstenite version axum uses** (TODO's
  note); if 0.29 does not match axum's, leave tokio-tungstenite where it is and say so in
  the commit body: no change is the right outcome then.
- **Change:** one `Cargo.toml` line each; `cargo update -p <crate>`; fix compile errors by
  the crate's changelog (`getrandom` 0.4 renamed `getrandom::getrandom` to
  `getrandom::fill`, verify first; `similar` 3's changelog for the diff API used in
  `crates/core/src/state/diff.rs` or wherever `similar::` appears).
- **Test:** `make test`; `cargo deny --manifest-path crates/core/Cargo.toml check bans`.
- **Done when:** green; the three TODO lines ticked (or one left with "kept on 0.27: axum
  uses tungstenite 0.x").
- **Docs:** Decisions line: `- <date> · upgrade · similar 3, getrandom 0.4, tokio-tungstenite
  <0.29 or "kept at 0.27 because axum uses tungstenite 0.xx">: <code changed, one sentence>.`
- **Commit:** `Deps: similar 3, getrandom 0.4, tokio-tungstenite 0.29`.

## 1.7 TypeScript 5.9 → 7, only if typescript-eslint supports it

- **Read first:** `https://github.com/typescript-eslint/typescript-eslint/releases` (the
  newest release's supported TypeScript range) and TypeScript 7's release notes (the native
  compiler: `tsc` becomes the Go port; verify first how it is installed: the `typescript`
  package at 7, or `@typescript/native-preview`; the release notes say).
- **Decision rule (no judgement needed):** if typescript-eslint's newest release states
  support for TypeScript 7.x, do the upgrade in both `app` and `sdk/pane-sdk`
  (`pnpm -C app up typescript@7 typescript-eslint@latest`, same for the SDK); else write in
  your reply "typescript-eslint <version> supports TypeScript <range>: TypeScript 7 waits",
  leave the TODO line unticked with that sentence and the date, and go on.
- **Test / Done when:** `make lint && make test` green; `pnpm -C app build` and
  `pnpm -C sdk/pane-sdk build` (if the SDK has a build script) pass.
- **Docs:** Decisions line only when upgraded: `- <date> · upgrade · TypeScript 7 (app and
  SDK), typescript-eslint <version>: <what changed>.`
- **Commit:** `Deps: TypeScript 7, typescript-eslint <version>`.

## 1.8 Dependabot offers majors again

- **Read first:** `.github/dependabot.yml`.
- **Change:** delete the three `ignore:` blocks (cargo, app, SDK) that skip
  `version-update:semver-major`; keep the groups and the monthly schedule; change the
  header comment to: "Monthly; minor and patch updates come as one PR per ecosystem and
  folder; majors come as their own PRs (since v1 the project stays on current majors)."
  Keep the `@types/node` exception if one is expressible: TODO says "Not wanted: @types/node
  22 → 26 in the SDK: the types follow the Node it runs on". Add, in the SDK block:
  `ignore: [{dependency-name: "@types/node", update-types: ["version-update:semver-major"]}]`.
- **Test:** none runs; `make lint` passes (YAML is not linted; check it parses with
  `python3 -c "import yaml,sys; yaml.safe_load(open('.github/dependabot.yml'))"` if PyYAML
  is present, else by eye, indentation two spaces).
- **Done when:** the file has the one `ignore` (SDK's `@types/node`) and no other.
- **Docs:** TODO.md: the "Major upgrades waiting" section is deleted (its lines are done or
  moved); Decisions line: `- <date> · upgrade · Dependabot offers major versions again (the
  skip of 2026-12-03 is gone); @types/node in the SDK stays on the Node it runs on.`
- **Commit:** `Deps: Dependabot offers majors again`.

## 1.9 Ask the owner: a pull request after the upgrades?

- **Ask the owner**, in your reply, this exact question and nothing else of this step:
  "Phase 1 is done on `dev`. Linux and Windows cannot be tested here; a pull request now
  would run CI on the three systems with notify 9, React 19 and Vite 7 before the later
  phases build on them. Your rule is that the next push and CI is v1. Push and open the
  pull request now (recommended), or wait?" If yes: `git push origin dev` and
  `gh pr create --base main --head dev --title "Deps: the v1 upgrades (notify 9, React 19,
  Vite 7, vitest 5, …)" --body "<the list of the steps with their Decisions lines>"`; then
  `gh pr checks <n> --watch`; a red check is reported with its log's failing lines, and
  fixed as its own step (`Deps: fix <what> on <system>`). **Merge only when the owner says
  so.** If no: go on to phase 2.
