# A pane built from the documents alone, 2026-12-22 (agent trial; seen in headless Chrome, not in the desktop app)

Kept from the session of 2026-12-22 for the owner to triage (never a status).


Trial of 2026-12-22. Binary used: a copy of `target/release/ccvista` (built 19:35, repo
HEAD `0d1b580`), kept at `sdk-trial/bin/ccvista`. SDK used: the existing
`sdk/pane-sdk/dist/index.js` and `index.d.ts` (built 12 Dec; `src/index.ts` is of 11 Dec, so
the build is newer than the source). Nothing in the repository was changed or built.

Short version: the pane was built, installed, and seen working through the real bridge in
a headless Chrome on `ccvista panes dev` and on `ccvista serve` (not the desktop app):
live numbers, select, settings, query, filter counter, tile and full view. Copy was seen
to reach the board's clipboard call, not the system clipboard. The documentation was
enough for the SDK's calls; it was not enough for the data (slice and event shapes) or
for getting a session onto the dev board.

Folder (`/private/tmp/claude-501/s/591078920325/scratchpad/sdk-trial/`):

| path | what |
|---|---|
| `session-pulse/` | the installable pane: `manifest.json`, `index.html`, `main.js` (built), `pane-sdk.js` (the SDK copy) |
| `src/main.ts`, `src/pane-sdk.js`, `src/pane-sdk.d.ts` | the source, and the SDK with its types beside it |
| `tsconfig.json`, `build.sh` | `sh build.sh` builds `src/main.ts` into `session-pulse/main.js` |
| `test/fake-board.mjs` | a fake board written from USER_PANES "The bridge"; `node test/fake-board.mjs` |
| `test/cdp.mjs` | the small DevTools client used to drive headless Chrome |
| `shot*.png` | screenshots of what was seen |
| `appdata/`, `claude/`, `demo/` | the trial's data folder, fixture logs, and the folder the servers ran from. `claude/` is not pristine: both copies of `mixed.jsonl` have two lines appended (a fourth turn), and there is a second project folder `-private-tmp-…-sdk-trial-demo/` |

## 1. Install into a CCVista whose data folder is `<dir>`

The pane is already built; nothing needs compiling.

```
export CCVISTA_DIR=<dir>
ccvista panes install /private/tmp/claude-501/s/591078920325/scratchpad/sdk-trial/session-pulse --yes
ccvista panes list
```

Expected output (seen against an empty folder):

```
installed session-pulse 1.0.0 (Session pulse) · database: yes · network: none
add it to the board with Ctrl+p → Change pane to… → Session pulse
session-pulse	1.0.0	Session pulse	database: yes	network: none
```

Then on the board: focus a pane, `Ctrl+p` → Change pane to… → type `pulse` → Enter.

- `--yes` is needed when there is no terminal: without it the install succeeds with the
  database refused, and the pane's last section reads "query: this pane may not query the
  database (permissions.query)" (seen on `ccvista serve` with such an install).
- A board that is already open does not pick up a reinstall: reload the board.
- The "recorded in the database" section has rows only when the session is indexed
  (recording on).
- To remove: `ccvista panes remove session-pulse`.
- To rebuild after changing `src/main.ts`: `sh build.sh` (it uses the `tsc` in
  `sdk/pane-sdk/node_modules`; set `TSC=` for another).

## 2. Log of what was done

All `ccvista` runs had `CCVISTA_DIR=…/sdk-trial/appdata` and
`CLAUDE_CONFIG_DIR=…/sdk-trial/claude`; `ccvista audit` showed every path under
`sdk-trial/`.

**Reading.** `docs/USER_PANES.md`, `docs/PANES.md`, `docs/help/60-user-panes.md`,
`examples/panes/README.md` and three examples, `sdk/pane-sdk/package.json`,
`ccvista panes --help` and each subcommand's. `sdk/pane-sdk/README.md` does not exist.
Beyond the allowed list, each because the documents did not answer:

| read | looking for |
|---|---|
| `sdk/pane-sdk/dist/index.d.ts` | the types USER_PANES:246 says are exported (it ships with the package, so arguably allowed) |
| `docs/PROTOCOL.md` | the slice names USER_PANES:156 sends you there for (it has none) |
| `docs/SPEC.md` 7.3 and Appendix A | what a slice holds and what fields an event has |
| `docs/SCHEMA.md` | the tables for the query (USER_PANES:160 points there; fine) |
| `diff examples/panes/plot/pane-sdk.js sdk/pane-sdk/dist/index.js` | which SDK copy to take; it showed about ten lines of built SDK code |
| `grep examples Makefile`, `docs/help/30-keys.md`, `10-start.md`, `20-panes.md` | what `make examples` does; the filter key |

`sdk/pane-sdk/src`, its tests, and the bridge's source were never opened.

**Build.**
1. Copied `dist/index.js` to `src/pane-sdk.js` and `dist/index.d.ts` to
   `src/pane-sdk.d.ts`, instead of tutorial step 1 (`pnpm -C sdk/pane-sdk install &&
   build` writes into the repository).
2. Wrote `manifest.json`, `index.html`, `src/main.ts`; `sh build.sh` compiled first time.
3. `node test/fake-board.mjs`: "fake board: all checks passed; 9 messages sent: hello
   settings.get query select copy settings.set found".

**Command line.**
- `ccvista query "SELECT …"` on the empty folder: `ccvista: no database yet at …/appdata/ccvista.sqlite`, exit 1. After `ccvista sessions` (which created it): 0 rows.
- `ccvista panes install ./session-pulse </dev/null`: `not a terminal: nothing the pane asked for is allowed (use --yes)`, then `installed … database: no`, exit 0.
- `ccvista panes install ./session-pulse --yes`: `database: yes`. The copy has the four files plus `ccvista-install.json` (`{"query": true, "network": []}`).
- Bad manifests, each with `--yes`:

| manifest | result |
|---|---|
| no `permissions` | installed |
| no `tileThreshold` | installed |
| `"tile": false` | installed |
| `"slices": ["nonsense"]` | installed, no warning |
| `"id": "commands"` (a built-in's) | installed, "add it to the board with…" |
| `"id": "Bad_ID"` | `manifest.json: id "Bad_ID": use lowercase letters, digits and -` |
| `"entry": "../x.html"` | `manifest.json: entry "../x.html" is not a file in the folder` |
| `"entry": "nope.html"` | the same message |
| `"kind": "weird"` | `manifest.json: kind "weird" is not passive or active` |
| network `https://example.com/x` | `manifest.json: network origin "https://example.com/x": write https://host` |
| `{oops` | `manifest.json: key must be a string at line 1 column 2` |
| no `title`, no `version` | see below |
| folder missing | `manifest.json: No such file or directory (os error 2)` |

  Every refusal was printed with a `ccvista: ` prefix and exit 1. The one for the missing
  title, exactly:

  ```
  ccvista: manifest.json: missing field `title` at line 1 column 91
  ```

- A `ccvista-install.json` planted in the source folder saying `query: true` was replaced by the real answer (`false`): good.
- `ccvista panes remove zzz`: `no installed pane named "zzz"`, exit 1.
- `ccvista pane dev --help` (singular, as the docs write it) exits 0 with `panes dev`'s help: a hidden alias.

**Dev board.** `ccvista panes dev ./session-pulse --no-open --port 47831` printed the
address and "serving session-pulse from … · it reloads when a file changes".
- `curl` of `/panes/session-pulse/index.html`, `main.js`, `manifest.json`: 200, no token needed, with
  `content-security-policy: default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors 'self'`.
  `/panes/session-pulse/` and `/ccvista-install.json`: 404.
- The Claude-in-Chrome extension was not connected, so I started headless Chrome
  (`--headless=new --remote-debugging-port=47832`, its own profile folder) and drove it
  with `test/cdp.mjs`.
- First run, from `sdk-trial/`: the pane loaded and drew, the board said "No Claude Code
  session found in a project yet" (`shot1.png`). The pane had no data.
- Ticking a checkbox saved the setting: `ccvista query "SELECT key, value FROM settings"`
  showed `pane:session-pulse  {"show":["turns","tools","last"]}`, and it was still
  unticked after a board reload.
- Second run, from `sdk-trial/demo/` after copying `mixed.jsonl` into
  `claude/projects/-private-tmp-…-sdk-trial-demo/`: the session showed. The pane read "3
  turns · 10 tool calls · Bash 6 · Edit 1 · … · $ sed -i '' 's/hello/hi/' hello.py", three
  turn rows, and the query's five rows (`shot2.png`).
- Clicking turn 2's row: the board sent back `props.selection =
  {"src":"session-pulse","turn":2,"origin":"leaf:"}` and the row was marked (`shot3.png`).
- Appending a prompt and a Bash call to the log: within a second the pane got `events`
  (2), `slice` turns, `status`, asked the query again, and read "4 turns · 11 tool calls ·
  $ wc -l hello.py".
- Window at 300 × 800: `props.mode` became `tile` (size 300 × 666) and the tile drew
  (`shot-tile.png`); back at 1200 × 800 it was `full` again.
- `/` on the board and typing `read`: `props.filter` arrived letter by letter, the pane
  kept one row, the filter box read "1 of 1" (`shot-filter.png`).
- Saving `index.html`: `dev.log` got "reloaded session-pulse" and the frame was a new page
  within half a second; the selection came back with `init`.
- Copy: with `navigator.clipboard.writeText` on the board page replaced by a recorder,
  the click delivered the five-line summary to it.
- Raw bridge messages from the frame:

| sent | reply |
|---|---|
| `history` turn 1 | the turn's events |
| `history` turn 99 | `[]` |
| `query` `DELETE FROM settings` | error `only read-only statements (SELECT, WITH ... SELECT) are allowed` |
| `query` with `params: [2, "mixed"]` | the row (a number parameter works) |
| `query` `SELEC nope` | error `near "SELEC": syntax error in SELEC nope at offset 0` |
| `query` `PRAGMA table_info(calls)` | error `near "(": syntax error in SELECT * FROM (PRAGMA table_info(calls)) LIMIT 50 at offset 32` |
| `query` two statements | error `Multiple statements provided` |
| `query` `SELECT key, value FROM settings` | every setting, other panes' included |
| `settings.get` a missing key | a reply with no `value` |
| `settings.set` 70,000 characters | error `a pane's settings hold 64 KB at most` |
| a type the board does not know | no reply at all |

**Full board.** `ccvista serve --port 47833` from `demo/`, with the pane installed.
- `Ctrl+p` → Change pane to… → typing `pulse` listed "Session pulse · your pane
  (session-pulse)"; Enter put it in place of To-dos (`shot-serve3.png`).
- Clicking turn 2 in the pane moved Commands and Messages to turn 2 (their turn 2
  entries marked) and paused the board (`shot-serve4.png`). The query worked in the installed pane.
- Reinstalling while the board was open changed nothing on screen until the board was
  reloaded.
- Pane menu → Show another session here… → Replay an archived session… → the one
  archived session: the pane's title became "Session pulse · demo" and the frame was a
  new page (a global I had set in it was gone). This is one observation, of a replay of
  the same session; my read-back failed for that reason, so what the pane drew and
  whether it asked the query again after the switch was not captured (the screenshot
  `shot-serve6.png` shows it drawn, with four turns).
- An install without `--yes` (database refused), served the same way: the pane's last
  section read "query: this pane may not query the database (permissions.query)".
- Keys after a click inside the pane, with a `keydown` recorder on the board and in the
  frame: `/` and `a` typed after a click on the pane's title reached the board; after a
  click inside the pane, `Escape` and `Ctrl+p` reached the frame only. The filter box
  still held "a" and the pane menu did not open.

**End.** Killed by pid: the dev server (twice), the serve process, headless Chrome. No
listener left on 47831–47833. A fresh empty data folder took the section 1 commands as
written; `panes remove` left only an empty `panes/`. `git status` in the repository shows
only `docs/plans/handover-patches/`, which is not mine.

## 3. Documentation gaps, most blocking first

1. **What a slice holds is nowhere an outsider can find it.** USER_PANES.md:156-157
   says "Any slice name of `docs/PROTOCOL.md` (`turns`, `calls`, `diffs`, `cost`...)".
   PROTOCOL.md lists no slice names and no fields. SPEC.md:529-545 names them in prose
   only ("totals, per model, context size…"). I took `turns.entries[].cost_usd` and
   `cost.per_turn` from `examples/panes/plot/main.js`, guessed `cost.total_usd`, and
   learned the real shapes only by dumping `init` in the browser. A page with one real
   example of each slice would have removed most of the guessing.
2. **Event fields are two links away and in Rust.** USER_PANES names one event
   (`AssistantText`, line 27). The route is PROTOCOL.md:4-5 → SPEC.md:946-969, written as
   Rust types (`caller: Option<String>`, `error_kind: ExitCode|Denied|…`) with no wire
   example. Events on the wire also carry `uuid`, which SPEC.md:948 does not list.
3. **Getting the SDK needs the whole source tree, and nothing says so.**
   USER_PANES.md:19-24 and 215 assume a clone, pnpm and a build. `package.json` is named
   `@ccvista/pane-sdk` as if published, with no word on whether it is.
   `sdk/pane-sdk/README.md` does not exist. `dist/` is ignored by git. help/60:13-14 says
   the tutorial is "in the source" with no address. Nothing mentions `index.d.ts`: a
   TypeScript pane needs it copied beside `pane-sdk.js` under the same name.
4. **`pane dev` with no session shows an empty pane, and the docs do not say which
   session it shows.** USER_PANES.md:118: "The board opens with your pane alone". It
   follows the session of the folder you run it from; `dev` has no `--project` (serve
   has). An author who runs it from the pane's folder gets "No Claude Code session
   found" and a pane with nothing to draw. There is no sample session to develop against.
5. **Keyboard focus inside the pane is not mentioned** (see bug 1). After a click in the
   pane, `Escape` did not reach the board.
6. **A session change reloads the page; the docs say it does not.** USER_PANES.md:210-212
   ("with nothing to change in the pane") and :272 ("`init` … again when the board shows
   another session"). With Show another session here… the frame was a new page (seen
   once, on a replay of the same session). PANES.md:81-82 says "A session switch mounts
   every pane afresh", which is what I saw: the two documents disagree, at least for a
   reader who does not know that one is about built-in panes.
7. **No word on how to debug.** PANES.md:87-92 covers built-in panes. For a user pane:
   where do its console errors go, and does a thrown error show "failed · reload"? In
   practice `pane dev` in a browser with its devtools is the only way; say so.
8. **Which manifest fields are required.** USER_PANES.md:136-163 does not say. Seen:
   `title` required; `permissions` and `tileThreshold` optional. `"tile": false`
   (PANES.md:24) installs, with no word on whether a user pane may use it. `timeline`
   appears only inside the bridge table (:273), not in the manifest section.
9. **`permissions.query` reads everything, and needs recording.** USER_PANES.md:160 and
   :236 say "read-only SQL on the database". I read the `settings` table from the pane (the board's own
   settings and this pane's); by SCHEMA.md the same goes for every session, the notes and
   the approved commands, which I did not read. That the tables are empty unless
   recording is on is said only in examples/panes/README.md:8. The default and largest
   `limit` (50 and 1,000 in `ccvista query --help`) are not given for a pane.
10. **Install without a terminal.** USER_PANES.md:168 says install "asks". Without a
    terminal it refuses everything and still exits 0.
11. **Reinstall needs a board reload**; not said (USER_PANES.md:165-181).
12. **`pane dev` versus `panes dev`.** The docs write `ccvista pane dev`
    (USER_PANES.md:115, help/60:8, help/70:21, examples/README:23). `ccvista --help` lists
    only `panes`. The singular works as a hidden alias. `--no-open` and `--port` are in
    no document.
13. **`tileThreshold`: "below this size"** (USER_PANES.md:158). Width alone below it
    gave the tile (300 × 666 against 320 × 200); height alone was not tried. Say which.
14. **The filter counter.** USER_PANES.md:262 says a user pane's counter reads "3
    matches". With `found({index: 0, total: 1})` it read "1 of 1".
15. **Colours and scrollbars.** USER_PANES.md:189 says only that the page paints its own
    background. The frame's scrollbar is light on the dark board unless the page sets
    `color-scheme: dark` (`shot-serve4.png` against `shot-serve5.png`). The pane is told
    nothing of the board's theme; the tutorial hard-codes colours.
16. **Settings.** USER_PANES.md:237, :265-266. Not said: they are per pane id, not per
    place on the board; a missing key gives `undefined`; what the error text is.
17. **`copy` and `select` return nothing.** A pane cannot tell whether a copy worked.
18. **`pane.query`'s `params` is typed `string[]`** (USER_PANES.md:236, `index.d.ts`:111);
    numbers work.
19. **PANES.md** is titled "Writing a pane" and is about built-in React panes. An
    outsider opens it first. A first line pointing to USER_PANES.md would save the read.
    Line 32 has a stray code fence that swallows the next paragraph.
20. **examples/panes/README.md:22** says to pick the pane by its id; the menu lists the
    title (USER_PANES.md:122 has it right).
21. **Where the accepted permissions live.** USER_PANES.md:179 "kept next to the copy":
    it is `ccvista-install.json` inside the copy.
22. **There is no check command.** `panes dev` and `install` are the only validation, and
    neither warns about an unknown slice.

## 4. Suspected bugs

1. **Board keys stop after a click inside a user pane.** With the filter box open, I
   clicked in the pane and pressed `Escape` and `Ctrl+p`: the filter stayed, the pane menu
   did not open, `document.activeElement` on the board was the `IFRAME`. A `keydown`
   recorder showed both keys arriving in the frame and neither on the board. After a
   click on the pane's title, `Escape` cleared the filter. Seen with DevTools key events
   in headless Chrome; not tried in the desktop app. If it holds there, the board's keys
   are dead until the user clicks outside the pane. The SDK could forward keys, or the
   documents should say so.
2. **An unknown slice name installs silently** (`"slices": ["nonsense"]`). The pane
   would wait for data that never comes.
3. **A built-in's id installs** (`"id": "commands"`) with exit 0 and "add it to the
   board with Ctrl+p…", though USER_PANES.md:151 says the board refuses it. Install
   should refuse or warn.
4. **Install without a terminal exits 0 with the database refused.** A script or CI
   gets a pane that half works. A non-zero exit, or refusing to install, would be safer.
5. **`pane dev` records.** It created `appdata/archive/mixed.jsonl`, `.meta.json`, `.lock`
   and indexed the session. `serve` has `--no-record`; `dev` has not. An author trying a
   pane archives whatever session is in that folder.
6. **A bridge message of an unknown type gets no reply.** A misspelt request waits
   forever, unless the SDK has a timeout (not checked: source not read).
7. **Session change remounts the frame** (gap 6): either the behaviour or the document
   is wrong.
8. **The local example SDK copies are stale.** All four
   `examples/panes/*/pane-sdk.js` differ from `dist/index.js` (`cmp`); plot's is of 5 Dec
   and still says `following` where the build of 12 Dec says `atLatest`. They are
   ignored by git, so only this machine has them; `make examples` refreshes them.
9. **Pane files are served without the token.** `curl` with no token got 200 for
   `/panes/session-pulse/main.js`. Probably by design (the frame cannot carry it), and
   they are the pane's own static files; noted for whoever owns SECURITY.md.
10. **Which log was followed is unclear.** Run from `sdk-trial/` no session was found,
    though `claude/projects/-Users-dev-demo/` held two logs. Run from `demo/` with a
    copy under the matching project name, `init.session.path` named the
    `-Users-dev-demo` copy, not the matching one. Both had the same file name. Not the
    SDK's, but confusing.

## 5. Not tried, and why

- **The desktop app**: not allowed. So the Tauri webview's handling of the sandbox, the
  CSP and focus is unseen.
- **The real clipboard**: the copy was seen to reach the board's
  `navigator.clipboard.writeText` only. One earlier unrecorded click did not land in the
  system clipboard (headless Chrome).
- **The install prompt**: no terminal, so I never saw what it asks or how it words the
  database permission.
- **`pane.history()` through the SDK**: the pane does not use it; only the raw message
  was tried.
- **A second session**: only one session was archived, so `init` for a different
  session was exercised only in the fake board. `tasks.jsonl` never became selectable.
- **Network permission, an `active` pane's unload, zoom, `visible: false`, a light
  theme, `selection.soft`**: the pane does not use them.
- **Building the SDK** (`pnpm build`) and `make examples`: they write into the
  repository.
- **Windows and Linux**, and Safari or Firefox.
- **The pane after a real session change**: see the log; one remount was seen, nothing
  after it was read back.
