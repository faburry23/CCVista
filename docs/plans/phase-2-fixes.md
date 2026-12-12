# Phase 2: fixes and decisions that shape what follows

> **Live plan** (2026-12-10). Rules and the step template: [next.md](next.md) §0. Status:
> [TODO.md](../../TODO.md). The notes' detail: [owner-notes.md](owner-notes.md).

## 2.1 Note 22: the owner's check

Nothing to build. **Ask the owner** once, in the reply that starts phase 2: "Note 22 (a new
session asks or switches) was fixed on 2026-12-08 and waits for your check: start `claude` in
another folder while the board shows a session and type a prompt; the strip should ask
'New session in <folder> · Switch · Stay'. Does it?" Tick the line when the owner says yes;
if no, the owner's debug log (`Help → Save debug logs…`) has `board:` lines saying why
(`board: live change`, `board: asked` / `nothing: …`): paste them in your reply and **ask the
advisor** what they mean before touching code.

## 2.2 Note 30: the board subscribes by id from the start (decided 2026-12-10)

**What happens today:** the app's window opens with `follow=any`; the board subscribes
`any` at once (`app/src/transport/live.ts` `liveSubscribe`, called where the connection
opens: `grep -rn "liveSubscribe(" app/src`); the hub makes an `any` entry with its own
follower. When the hub's first `live` list and the settings have arrived, the strip's
restore effect (`app/src/shell/Strip.tsx`, `SessionRows`, the `useEffect` on `known`)
follows a session by id, which makes a second entry, often on the same log. The `any`
entry lingers 30 s (idle followers close then: SPEC 16, "Several sessions at once"), so
the log is read and held twice for 30 s and the archive says "another follower records
this session" once.

**Decided (2026-12-10, the owner asked the advisor to pick; option B of note 30):** the
board holds its first subscribe until it knows what to follow. For that the hub must always
send `live` on connecting, an empty list included (today: "on connecting when there are
any", so the board cannot tell "none" from "not yet").

### 2.2a The hub sends `live` on every connect

- **Read first:** `crates/core/src/protocol/hub.rs`: `connect` (where `Welcome` is sent
  and, after it, `Live` when `!inner.live.is_empty()`: `grep -n "ServerFrame::Live"
  crates/core/src/protocol/hub.rs`), `live_sessions`;
  `docs/PROTOCOL.md` the `live` row; `crates/core/tests/hub.rs` (how a test client
  connects and reads frames: `common/`).
- **Change (rewritten 2026-12-10, the advisor: the hub's list is empty until its first tick,
  up to a second after it starts, so an unconditional send alone would tell a board that
  connects then "none run" while sessions do):** in `connect`, (1) when the hub has never
  looked (`next_live` is none), call `live_sessions` first, before the client is added, so
  the change goes only to the others; (2) add the client and send `Welcome`; (3) send
  `ServerFrame::Live` unconditionally. `ccboard dump-frames` leaves `live` out of the board's
  frame fixtures (the scratch folder's list is always empty; the board's tests send their
  own).
- **Test:** `crates/core/tests/hub.rs`, new test `a_client_gets_the_running_sessions_on_
  connecting_even_when_none_run`: a hub with no live session; a client says hello; the
  frames it receives are `welcome` then `live` with `sessions: []`. And
  `a_client_of_a_hub_that_has_not_looked_yet_gets_the_sessions_that_run`: a session running,
  no tick, a client connects: `welcome` then `live` with it. Write them first; they fail
  (no `live` frame); make them pass.
- **Done when:** the test passes; `make test` green.
- **Docs:** `docs/PROTOCOL.md`, the `live` row: replace "on change, and on connecting when
  there are any" with "on change, and always right after `welcome` (an empty list when none
  runs, so the board can tell none from not yet; computed on the spot when the hub has not
  looked yet; note 30)".
- **Commit:** `Notes: 30a the hub sends the running sessions on every connect`.

### 2.2b The board's first subscribe waits for the list and the settings

- **Read first:** `app/src/transport/live.ts` (whole), the caller of `liveSubscribe`
  (found by the grep above; read that file whole), `app/src/transport/connect.ts`,
  `app/src/shell/Strip.tsx` (`SessionRows`, its restore effect; `follow`, `newestStarted`,
  `pinOf`, `lastOf`, `trace`), `app/src/following.test.tsx` and `app/src/shell/
  Strip.test.tsx` (how they fake a connection: `FakeTransport` in `transport/fake.ts`).
- **Change:**
  1. In `live.ts`: `liveSubscribe` keeps its three shapes but gains a fourth caller: the
     restore effect. The eager call at connection open stays **only for a browser tab**
     (no `follow=any` in the address: the tab follows the server's project folder, and the
     hub's project pick is what it wants). For the app's window (`follow=any`) the eager
     call is removed: nothing is subscribed at open.
  2. In `Strip.tsx`'s restore effect (it already runs once per connection when `liveKnown
     && settingsLoaded`), **only in the app's window** (`follow=any`; made explicit
     2026-12-10, the advisor: a browser tab keeps today's code verbatim, its eager project
     subscribe being what it wants): `target` is the pin running → else the last shown
     running (the `s.session?.id` term is dropped there: on a reconnect it is the last
     connection's session, possibly ended, not a hub pick; a running one is the last
     shown already); when `target` is null and `live.filter(hasLog)` is not empty, take
     `newestStarted(live)`; when the list is empty, send `liveSubscribe(null)` (the `any`
     subscribe: the hub then picks the first session that starts, and the board's `none`
     frame logic stays as today). Every branch calls `trace(api.send, "first subscribe",
     { how: "pin" | "last" | "newest" | "any", id })`. The gate is `followsAny()` in
     `live.ts`; `openingSubscribe()` beside it gives `main.tsx` the frame to send at open
     (`null` in the app's window; `WsOptions.subscribe` takes `null`).
  3. `useFollowPolicy`'s baseline logic is unchanged (the first list is the baseline).
- **Test:** `app/src/following.test.tsx` (or a new `app/src/first-subscribe.test.tsx` if
  that file is already long), three tests with the fake transport, the address
  `?follow=any&app=1`:
  `the_app_window_subscribes_nothing_before_the_list_and_the_settings` (connection open,
  no frames yet: no `subscribe` sent); `the_first_subscribe_is_by_id_when_a_session_runs`
  (`live` with sessions A then B started later, `settings` with `follow.last` = A: exactly
  one `subscribe`, `session: "A"`; without `follow.last`: `session: "B"`);
  `the_first_subscribe_is_any_when_nothing_runs` (`live` `[]`, `settings` `{}`: one
  `subscribe` with `any: true`). And one in `Strip.test.tsx` or `live.test.ts`: a browser
  tab (no `follow=any`) still subscribes its project at open.
- **Done when:** the tests pass; `make test` green; in a `make dev` run with one `claude`
  running, this run's debug log (Help → Open debug log) has one `board: first subscribe`
  line and **no** "another follower records this session" line.
- **Docs:** `docs/DECISIONS.md`: `- <date> · owner's note 30 · The app's window subscribes
  nothing until the hub's first list of running sessions and the settings have arrived, then
  once, by id (the pin, else the last shown, else the newest started), and \`any\` only when
  nothing runs; the hub sends \`live\` on every connect for that (an empty list included,
  computed on the spot when the hub has not looked yet). So
  one follower per session at start, and the archive's "another follower" line is gone. The
  other fix (one follower shared by two entries) was not taken: it changed the hub for a
  case the board no longer causes.` `CHANGELOG.md`: "At start the app reads a session's log
  once, not twice for half a minute; the debug log no longer says another follower records
  it." `docs/SPEC.md` 3.2 "A restart reopens on the session shown last while it runs": add
  ", subscribed once, by id (note 30)".
- **Commit:** `Notes: 30b the app's first subscribe is by id, once`.

## 2.3 Note 31: the webhook, the owner's choice

- **Decided by the owner, 2026-12-10: A.** The webhook stays as built; the help puts
  Tailscale first. Nothing to ask. (B below is kept only as the record of what was offered;
  do not do it.)
- **A:** `docs/help/50-notifications.md`: move the Tailscale paragraph (see
  `70-command-line.md` "With only the desktop app" for the command inside the app) above
  the webhook section, with the sentence "The surest way to get ccboard's alerts off this
  Mac is the board itself on another device over your tailnet." Keep the ntfy steps.
  `CHANGELOG.md`: "The help puts the board over Tailscale before the webhook as the way to
  get alerts on another device." Commit `Notes: 31 the help puts Tailscale first`.
  Decisions line: `- <date> · owner's note 31 · The webhook stays as built (Send a test,
  the ntfy steps); the help recommends the board over Tailscale first, which worked for the
  owner where ntfy did not.`
- **B, not chosen (for the record only):** read first every file `grep -rln "webhook" crates app docs` lists; remove the
  setting `webhook_url` (SPEC 12's table, `Screens.tsx`), the `webhook_test` frames
  (`frames.rs`, PROTOCOL.md), `Shell::alert` and `Shell::webhook_test` (`crates/core/src/
  shell.rs`) and their implementations (`crates/serve/src/webhook.rs`, `lib.rs`), the hub's
  `webhook_test`, the help's webhook section, SECURITY.md's "What it sends" row (the
  webhook was the one thing sent). Tests that test the webhook go; a test that nothing in
  `crates/serve` references `webhook` is not needed (the compiler says). `cargo deny` still
  passes (reqwest or whatever the webhook used may leave `crates/serve`'s Cargo.toml: remove
  the dependency if nothing else uses it). CHANGELOG: "The webhook is gone: the board over
  Tailscale is the way to get alerts on another device." Decisions line: `- <date> · owner's
  note 31 · The webhook was taken out: it never delivered for the owner, Tailscale did, and
  SECURITY.md now says ccboard sends nothing at all.` Commit `Notes: 31 the webhook taken
  out`. **Ask the advisor** before this commit to check the diff for a leftover.

## 2.4 Note 40: why macOS asks for the user's files

- **Verify first:** Tauri 2 merges a file `app/src-tauri/Info.plist` into the bundle's
  `Info.plist` at build (expected; the Tauri docs, "macOS Application Bundle" or the
  `tauri.conf.json` reference under `bundle.macOS`). If instead the config has a key for
  extra plist entries, use that. If neither exists, ask the advisor.
- **Read first:** `app/src-tauri/tauri.conf.json`, `app/src-tauri/tauri.sidecar.json` (the
  release build's overlay), `docs/help/90-troubleshooting.md`, `docs/SECURITY.md` ("What it
  reads").
- **Change:** the three keys with these exact strings:
  `NSDesktopFolderUsageDescription` = "ccboard shows the files and git state of the project
  folder Claude Code works in; your projects are here."; `NSDocumentsFolderUsageDescription`
  and `NSDownloadsFolderUsageDescription` the same sentence. `docs/help/90-troubleshooting.md`,
  new section "## macOS asks about your Desktop, Documents or Downloads": "macOS guards those
  folders per app. ccboard reads the project folder Claude Code works in (the files pane,
  git), so it asks once for each folder your projects are under. Until ccboard is signed
  with an Apple developer identity, every new build is a new app to macOS and it asks again
  after an install. Allow it, or change it later in System Settings → Privacy & Security →
  Files and Folders. ccboard never reads outside the project folders and its own data
  folder (see Privacy)."
- **Test:** `make build` on the owner's Mac produces the bundle; `plutil -p
  target/release/bundle/macos/ccboard.app/Contents/Info.plist | grep UsageDescription`
  prints the three keys. Write the command and its output in the commit body. No automated
  test.
- **Done when:** the three keys are in the built bundle's Info.plist; the help section is
  there.
- **Docs:** CHANGELOG: "When macOS asks whether ccboard may read your Desktop, Documents or
  Downloads, the question now says why (the project's files and git); the help explains
  it." Decisions line: `- <date> · owner's note 40 · The macOS file-access question carries
  a reason (usage strings in Info.plist) and the help explains why it comes back after each
  install of an unsigned build; nothing can be automated on the app's side.`
- **Commit:** `Notes: 40 macOS's file-access question says why`.

## 2.5 Phase 10's second "Done when": every archived step re-read against the code

- **Read first:** `docs/archive/phases.md` (whole: the done steps with their Done-when; 43
  steps, 810 lines), and for each step the files its text names.
- **Change (a docs commit, then fixes one by one):** create `docs/archive/2026-12-<day>-
  reread.md` with the archive header the other archive files use (first lines of
  `docs/archive/review.md` show it) and one line per step: `<id> <name> · OK` or `<id> <name>
  · mismatch: <what the text says> / <what the code does> · <fixed in commit, or "owner
  decides">`. Go step by step in order; for each, open the Done-when, find the test or code
  that proves it (`grep` for the names in it), run the test when one is named
  (`cargo test -p <crate> --test <file> <name>` or `pnpm -C app exec vitest run <file> -t
  "<name>"`). A mismatch that is a bug (the code does less than the text) is fixed in its
  own commit, `Reread: <id> <what>`, with a test. A mismatch that is a design change made
  later on purpose (DECISIONS.md says so) is `OK (changed by Decisions <date>)`. A mismatch
  where fixing would change behaviour the owner may want kept: write `owner decides` and
  **ask the owner** in your reply, all such lines together at the end, not one by one.
- **Test:** the tests the steps name, run; nothing new unless a fix.
- **Done when:** the reread file has all 43 lines, every mismatch is fixed or marked for
  the owner, and the owner has answered the "owner decides" lines (tick after that).
- **Docs:** TODO.md's "Left open by the reviews' fix plans" paragraph on Phase 10 is
  deleted; CHANGELOG only for a fix a user would notice (the fix's own commit says).
- **Commit:** `Docs: the re-read of every archived step against the code` for the file,
  `Reread: <id> <what>` for each fix.
