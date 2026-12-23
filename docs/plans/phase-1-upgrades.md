# Phase 1: the upgrades

> **Live plan** (2026-12-10). Rules and the step template: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). Every step here is one commit, subject `Deps: <what>`.

**Dependabot's notes (its first run, 2026-12-03; the PRs were closed, `.github/dependabot.yml`
skips majors until 1.8):** React 18 → 19 with react-markdown 9 → 10 and @types/react: the
largest one, every pane, then a check of the board by hand. eslint-plugin-react-hooks 5 → 7:
lint only, adds the React Compiler rules. @vitejs/plugin-react 4 → 5 with Vite 6 → 7 (by
2026-12-10 the latest are plugin-react 6 and Vite 8: take the latest). vitest 4 → 5 and
jsdom 25 → 31: test only. TypeScript 5.9 → 7 (the native compiler): wait for
typescript-eslint. tokio-tungstenite 0.27 → 0.29: keep it on the tungstenite axum uses.
similar 2 → 3, getrandom 0.3 → 0.4: small. Not wanted: @types/node 22 → 26 in the SDK (the
types follow the Node it runs on). tauri-action 0 → 1 was merged in PR #4; its inputs are
checked in phase 6. Found on 2026-12-10 besides: eslint 9 → 10 with @eslint/js 9 → 10
(step 1.3b).

**Versions seen on 2026-12-10** (`pnpm -C app outdated`, `pnpm view <pkg> version`): react
19.3.1, @types/react 19.3.3, @types/react-dom 19.3.0, eslint-plugin-react-hooks 7.1.1,
eslint 10.16.0, @eslint/js 10.0.1, @vitejs/plugin-react 6.3.1, vite 8.4.2, vitest 5.1.2,
jsdom 31.1.0, typescript 7.0.2, typescript-eslint 8.75.0. The build before any upgrade:
`index-*.js` 549.44 kB (gzip 177.66), `uPlot.esm-*.js` 52.35 kB, `index-*.css` 34.05 kB,
and Vite's warning that a chunk is over 500 kB (note 1: settled 2026-12-11, DECISIONS).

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
