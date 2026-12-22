# The pane SDK review, 2026-12-22 (read-only agent; nothing was run or proved)

Kept from the session of 2026-12-22 for the owner to triage (never a status).


Nothing was changed, built or run; everything below is by reading. Paths are under
`/Users/felipeburry/Desktop/Development/Rust/ccboard/`. Issue 22 and the rest of issues
20 to 39 are left out on purpose.

**Verdict.** The SDK is small and its message shapes match the bridge (table in 1.0).
It is not ready to hand to a stranger, for three reasons:

- It cannot be obtained without cloning this repository, and it has no README.
- Several documented behaviours differ from the code: limits, what a pane can read, the
  lifecycle of an active pane, and when a new manifest takes effect.
- A handful of calls can hang for ever, and nothing has a timeout.

After issue 39 a pane can no longer *act* beyond select, copy, found and its own
settings. What it can *read* is wider than its manifest says (A1); whether `slices` was
meant as a limit is the owner's call.

## Ranking, most serious first

| # | Finding | Sure? |
|---|---|---|
| 1 | A1: any pane reads the whole session whatever `slices` says; install never shows what a pane reads | certain |
| 2 | C2: a new or changed manifest is not seen until the board reconnects (install, and dev) | certain |
| 3 | B1 to B5: five ways a call hangs for ever; no timeout in the SDK | certain |
| 4 | A2: `query` grants every session plus the settings table (webhook address) | certain |
| 5 | Section 3, item 1: the SDK cannot be obtained outside the repository; no README | certain |
| 6 | C3: an active pane is destroyed, never told `visible: false`; the clock example teaches the opposite | certain |
| 7 | C1: `pane.status` and `pane.session` freeze at `init` | certain |
| 8 | C7: the SQL example shows only 50 turns; the limits are undocumented | certain |
| 9 | C6: `render` redraws on every message, not once per burst | certain |
| 10 | A4: `copy` overwrites the clipboard with no user action; may not work at all in the Mac app | code certain; browser not run |
| 11 | A3: `pane dev` grants everything unasked on the real database | certain |
| 12 | D1, D2: a built-in id or a misspelt slice fails silently | certain |
| 13 | D4, D3: what the sandbox forbids is unwritten; file types served as octet-stream | certain / by browser |
| 14 | B8, B9, C8, B6, B7: crossed answers, two `connect()`, slow queries stall the board, settings timing | certain, narrow |
| 15 | A5, A6, A9, C9, D5: WebRTC, `'self'`, Windows backslash, failed flash, focus | likely, not run |
| 16 | C4, C5 and table E: documents and types that differ | certain |

A7 and A8 are "nothing found" answers to the questions asked.

---

## 1. Findings

### 1.0 The SDK's messages against the bridge

SDK: `sdk/pane-sdk/src/index.ts`. Bridge: `app/src/userPanes/index.tsx`.

**Pane to board**

| Type | SDK sends (line) | Bridge reads (line) | Match |
|---|---|---|---|
| `hello` | `{type}` (315) | answers `init` (165-169) | yes |
| `pong` | `{type}` (207) | any message refreshes `lastPong` (161) | yes |
| `select` | `{sel}` (299) | `paneSelection(m.sel)`: `turn`, `seq`, `call`, `file` (36-51, 170-177) | yes; extra fields dropped (E) |
| `copy` | `{text}` (300) | `typeof m.text === "string"` (178-180) | yes |
| `found` | `{found: {index, total} \| null}` (301-302) | (181-197) | yes |
| `history` | `{req, turn}` (303) | `Number(m.turn)`, reply (198-202) | yes |
| `query` | `{req, sql, params, limit}` (304-305) | (203-231) | yes; `limit` not capped (B3) |
| `settings.get` | `{req, key?}` (307-308) | (232-239) | yes; inherited names (B4) |
| `settings.set` | `{req, key, value}` (309-310) | (240-265), replies `true` | yes; JSON only (B5) |

**Board to pane**

| Type | Bridge sends (line) | SDK reads (line) | Match |
|---|---|---|---|
| `init` | `pane, props, slices, events, status, session` (139-147) | (209-229) | yes |
| `props` | whole props object (306-309) | merged (230-234) | yes |
| `slice` | `name, value` (339) | (235-240) | yes; `value` may be `null` (E) |
| `events` | `events` (329) | appended, capped (241-248) | yes |
| `status` | `status` (334) | (249-252) | yes; only if listed (C1) |
| `reply` | `req, value, error` (155, 286-291) | (253-260) | yes |
| `ping` | (358) | answers `pong` (206-208) | yes |

**The sub-questions asked**

- **Resolves twice:** no. `waiting.delete` runs before `ok`/`fail` (`index.ts:254-258`) and `resolve(pane)` is guarded by `if (!pane)` (216).
- **Never resolves:** B1 to B5.
- **Timeouts:** none in the SDK. The board's `history` gives `[]` after 10 s (`app/src/transport/history.ts:34`).
- **`init` twice:** handled (`index.ts:219-228`), but see C4. `connect()` twice: B9.
- **Wrong window or origin:** sound in both directions for windows. The SDK takes only `e.source === win.parent` (`index.ts:98`, tested). The bridge takes only `e.source === frame.current.contentWindow` (`index.tsx:157`). Neither checks an origin and both post to `"*"`: a sandboxed page has no origin to check, and the consequence is issue 22.
- **The board reloads the frame:** the page's script state is gone and the new page says `hello` again; `reload()` clears `asked` and `ready` (`index.tsx:367-375`). The gap is B8.
- **Memory kept for ever:** `waiting` entries of unanswered calls (`index.ts:167`) and the bridge's `asked` entries of dropped queries (`index.tsx:219`). Both small. Events are capped at 5,000; listeners unsubscribe properly.
- **Types that lie:** table E.

### A. Security of the boundary

**A1. A pane with no permissions and `"slices": []` can read the whole session; install never says what a pane reads.** Certain by reading.
- `index.tsx:198-202`: `history` is answered for any pane, with no check of `slices`:
  `case "history": void propsRef.current.requestHistory(Number(m.turn)).then((events) => reply(m.req, events));`
  A loop over turns returns every event (prompts, answers, commands, outputs).
- `index.tsx:145-146`: `init` always carries `status: s.status, session: s.session` (id, the log's full `path`, `cwd`, `project`, `title`), whatever `slices` says.
- `index.tsx:69-70`: props carry `selection: p.selection, filter: p.filter` (file paths, call ids, what the user types in that pane's filter box).
- `crates/cli/src/panes.rs:144-159` asks only about `query` and each network origin. The `slices` list is never shown.
- So `slices` is a subscription list, not a permission. The help says a pane "gets the session's data", which is consistent. USER_PANES.md says "`slices`: what it receives", which is not. With issue 22 open, "no permissions" means "reads the session".
- Smallest fix, if `slices` is meant to limit: refuse `history` unless `slices` includes `"events"`; send `status` and `session` only when listed; print `reads: <slices>` at install. If it is not meant to limit: say in USER_PANES.md that every pane can read the session it is shown on.

**A2. `permissions.query` grants more than the prompt says.** Certain by reading.
- The prompt (`crates/cli/src/panes.rs:148`): `"{} asks to read your sessions' database (read-only SQL). Allow?"`.
- The connection is the whole database: `pane_answer(&crate::store::db_path(&self.cfg.dirs.app), …)` (`crates/core/src/protocol/requests.rs:498-506`). Per `store/db.rs:17-57` that is every session of every project, plus `notes`, `approvals` (commands), `layouts` and `settings`.
- `settings` holds `webhook_url` and every other pane's `pane:<id>` settings.
- The read-only check itself is sound: `stmt.readonly()` plus `format!("SELECT * FROM ({inner}) LIMIT {limit}")` (`store/query.rs:90-94`) refuses `ATTACH` and `PRAGMA`, and the connection is opened read-only.
- Smallest fix: say "every recorded session, your notes and ccboard's settings" in the prompt and in USER_PANES.md. Better: a SQLite authorizer that denies `settings`.

**A3. `pane dev` grants everything the manifest asks, with no question, against the real database, and replaces an installed pane of the same id.** Certain by reading.
- `crates/core/src/panes.rs:314-317`: `let accepted = Accepted { query: manifest.permissions.query, network: manifest.permissions.network.clone() };`
- `hub.rs:1125`: `panes.retain(|p| p.manifest.id != dev.manifest.id);`. `crates/cli/src/panes.rs:68`: `let dirs = Dirs::from_env();`, the real app folder.
- Fine for your own code. `ccboard pane dev ./someone-elses-pane` is a full grant with no prompt.
- The CLI help says "(what it asks for allowed)". USER_PANES.md step 5 says nothing.
- Smallest fix: one printed line in `dev` ("allowed without asking: database, https://…") and a sentence in the tutorial.

**A4. `copy` lets any pane overwrite the clipboard at any time, with no user action and no size limit.** Certain for the code path; whether the browser allows it is not run.
- `index.tsx:178-180`: `if (typeof m.text === "string") propsRef.current.copy(m.text);`, then `app/src/main.tsx:37`: `copy: (text) => void navigator.clipboard?.writeText(text)`.
- A pane can replace a copied command with another one.
- The opposite risk is also untested: WebKit usually wants a user gesture in the calling document, so `pane.copy()` after a click *inside the iframe* may be refused in the Mac app (a guess). The rejection is swallowed, so the pane cannot know.
- Smallest fix: accept `copy` only while the pane's leaf is focused, cap the length, and reply ok/failed. Then check once in the Mac app.

**A5. "No network" is a `connect-src` promise only.** Likely; browser behaviour, not run.
- CSP sent (`crates/core/src/panes.rs:330-334`): `default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src <accepted|'none'>; form-action 'none'; base-uri 'none'; frame-ancestors 'self'`.
- `RTCPeerConnection` with a STUN address is not governed by `connect-src` in today's browsers and is available in a sandboxed frame. That is a second way out besides the navigation of issue 22.
- Smallest fix: write it down next to issue 22 in SECURITY.md.

**A6. `'self'` is the whole server origin, not the pane's folder.** Certain by reading; low.
- A pane can load `/panes/<other-id>/…` and the board's own `/assets/*.js` as scripts or images.
- `/panes/…` needs no token and answers `Access-Control-Allow-Origin: *` (`crates/serve/src/routes.rs:186-189`), so any page in the user's browser that knows the port can fetch a pane file whose id and path it knows. There is no listing. The files are code only; SECURITY.md accepts this.
- USER_PANES.md "its own scripts and styles" overstates it.
- Smallest fix: change the sentence to "files of this server"; nothing in code.

**A7. Permissions cannot be widened after install.** Nothing found; certain by reading.
- `Accepted` is written beside the copy, after the copy (`panes.rs:244-247`). A `ccboard-install.json` in the source is skipped (`:200`) and never served (`:302`). Install intersects with the manifest: `query: accepted.query && manifest.permissions.query` (`:228`).
- An update is a fresh install that asks every question again. Without a terminal and without `--yes` it accepts nothing (`cli/panes.rs:160-163`).
- Weak spots: `--yes` on an update accepts new requests without listing them first; nothing shows a difference from the last install; `remove` leaves `pane:<id>` settings in the database (`panes.rs:283-289` removes the folder only), so a later pane with the same id inherits them.
- Smallest fix: with `--yes`, print what is being accepted before installing; delete `pane:<id>` on `remove`.

**A8. Path traversal: none found on macOS and Linux.** Certain by reading.
- `good_path` plus `canonicalize` plus `starts_with(&root)` (`panes.rs:151-157, 301-308`). Symbolic links are skipped at install, and in dev they are caught by the canonical check.
- One oddity: `path == INSTALL` is case-sensitive, so on a case-insensitive disk `/panes/<id>/CCBOARD-INSTALL.JSON` serves the install record. Harmless: it holds only what was accepted.

**A9. On Windows a backslash passes the hidden-file rule.** Likely; Windows only, not run.
- `panes.rs:154-156` splits on `/` only: `.split('/').all(|p| !p.is_empty() && !p.starts_with('.') && p != "..")`.
- `/panes/<id>/sub%5C.env` arrives as one part, `sub\.env`, which does not start with a dot. `root.join` then treats `\` as a separator.
- The canonical check still keeps it inside the folder. What becomes readable: the install record, and during `pane dev` the hidden files of the developer's folder (`.env`, `.git/…`), without a token.
- Smallest fix: refuse any path containing `\` in `good_path`.

### B. Calls that never answer

The SDK has no timeout anywhere, and `waiting` is never cleared:
`waiting.set(req, { ok: ok as (v: unknown) => void, fail }); send({ ...m, req });` (`index.ts:167-168`).

**B1. `connect()` outside the board never resolves and says nothing.** Certain.
- `index.ts:95`: `post: (m) => win.parent.postMessage(m, "*")`. Opened as a file or a top-level tab, `win.parent === win`. The page posts `hello` to itself and ignores it.
- The author sees "waiting for the board…" for ever.
- Fix: if `win.parent === win`, reject with "open this pane through ccboard pane dev"; `console.warn` after 5 s with no `init`.

**B2. `query` while the board's socket is down is dropped; the promise hangs.** Certain.
- `app/src/transport/ws.ts:137-142`: `else if (frame.type === "layout_put" || frame.type === "settings_put") this.held.push(frame);`. Everything else is dropped.
- `index.tsx:219` has already done `asked.current.set(wireReq, m.req)`, which then leaks.
- Fix: in the bridge, reply with the error "not connected" when `connection !== "open"`. Add a 15 s timeout in the SDK's `ask`.

**B3. `query` with a huge `limit` hangs.** Certain.
- `index.tsx:226-229`: `typeof m.limit === "number" && m.limit >= 0 ? Math.floor(m.limit) : undefined`. Floored, not capped.
- `pane.query(sql, [], 1e21)` or `Number.MAX_VALUE` becomes JSON the hub cannot read as `limit: Option<usize>` (`crates/core/src/protocol/frames.rs:273-274`). The frame is "ignored" (`hub.rs:397`) and no reply comes. Same class as PRO-20.
- Fix: `Math.min(Math.floor(m.limit), 1000)`.

**B4. `settings.get("constructor")` hangs.** Certain.
- `index.tsx:237`: `reply(m.req, typeof m.key === "string" ? all[m.key] : all);`
- For `constructor`, `toString`, `valueOf` and the like, `all[m.key]` is an inherited function. `postMessage` throws `DataCloneError` inside the handler and no reply is sent. Same class as issue 33.
- Fix: `Object.hasOwn(all, m.key) ? all[m.key] : undefined`.

**B5. `settings.set(key, value)` with a value JSON cannot hold hangs.** Certain.
- `index.tsx:251`: `const size = new TextEncoder().encode(JSON.stringify(all)).length;`. `JSON.stringify` throws for a BigInt or a cycle, both of which `postMessage` carries. No reply.
- A `Date` or `Map` is "saved" as an object in the board's memory and comes back different after a reload. The SDK types `value: unknown`.
- Fix: try/catch, then reply with the error "settings values must be JSON".

**B6. `settings.set` resolves before the server answers.** Certain; low.
- `index.tsx:259-263`: `api.send({ type: "settings_put", … }); reply(m.req, true);`. With no database (`requests.rs:159`, `self.db.as_ref()?`) or a server refusal, the pane was told `true`.
- Fix: say so in the docs.

**B7. `settings.get`/`set` do not wait for the board's settings.** Likely harmless in practice, unguarded in code.
- The store starts with `settings: {}`. A `set` before the `settings` frame arrives writes `{key: value}` as the whole `pane:<id>` value and wipes the pane's other keys: `const all = { ...((s.settings[settingsKey(id)] ?? {}) …), [m.key]: m.value };` (`index.tsx:245-248`).
- The order today is `panes` then `settings_get` (`app/src/shell/Shell.tsx:339, 378`), so the frame normally loads after. Nothing enforces it.
- Fix: hold the reply until `settingsLoaded`.

**B8. Answers can reach the wrong page.** Certain by reading; narrow.
- `index.tsx:155`: `postRef.current({ type: "reply", req, value, error })` posts to whatever frame is there now. A `history` answer can take up to 10 s. After a dev reload the new page numbers from 1 again, so its request 1 can be resolved with the old page's turn.
- `asked` is cleared only in `reload()` (`index.tsx:370`), not when an active pane's frame is removed and made again.
- Fix: capture the frame element with each request and drop the reply if it changed.

**B9. `connect()` called twice gives two panes that share request numbers.** Certain.
- `index.ts:161`: `let next = 1;` inside `connect`, with its own listener. A reply to `req: 1` resolves both.
- Fix: keep one promise per channel (a module-level `WeakMap`), or start `next` from a random base.

### C. State that is wrong or stale

**C1. `pane.status` and `pane.session` freeze at `init`.** Certain.
- `init` always sends them. Updates go out only when listed: `} else if (n === "status") { if (s.status !== before.status) postRef.current({ type: "status", status: s.status });` runs inside `for (const n of slices)` (`index.tsx:321, 332-334`). `session` is never sent again (`:336`, `n !== "session"`).
- A pane without `"status"` shows the first state all day. A title change, or a session that ends (the `none` frame, `app/src/store/apply.ts:258-262`), never reaches the pane.
- The SDK's `readonly status` carries no warning.
- Fix: push `status` and `session` whenever they change.

**C2. A new or changed manifest is not seen until the board reconnects.** Certain.
- The board asks only when the connection opens: `if (online) api.send({ type: "panes" });` (`Shell.tsx:339`). `pane_reload` only counts (`apply.ts:96-103`).
- Installed: after `ccboard panes install` with the app open, the pane is not in "Change pane to…" until the board reloads. USER_PANES.md line 121 and the CLI's own last line say to go straight to the menu.
- Dev: editing `manifest.json` prints `reloaded <id>` (`cli/panes.rs:113-114`), but the board keeps the old `slices`, `kind`, `tileThreshold`, `title`, `entry`. Adding `"query": true` gives "this pane may not query the database" from the board (`index.tsx:204`) while the server would allow it.
- Fix: on `pane_reload` the Shell sends `panes` again; the hub broadcasts `Panes` when the panes folder changes, or the docs say "reload the board".

**C3. An active pane never hears `visible: false`; it is destroyed instead.** Certain.
- `index.tsx:409`: `if (!props.visible && info.manifest.kind === "active") return null;`. The frame is gone before the props effect can post.
- `visible` is `!hidden && windowVisible` (`app/src/layout/Board.tsx:209`), and `windowVisible` follows `document.visibilityState` (`Shell.tsx:559`). So switching browser tab or hiding the window reloads the pane from scratch. Memory is lost.
- `examples/panes/clock/main.js:19-30` (`follow`, stop the timer when hidden) is dead code on the real board; its two tests pass only against the fake. The lifecycle the example teaches does not exist.
- The docs say only "an active pane is unloaded while it is hidden".
- Fix: document "active = restarted each time it is shown; keep what matters in settings", and rewrite the clock to show that.

**C4. A session switch reloads the pane's page; the SDK's re-init branch is effectively dead.** Certain.
- `Board.tsx:196-197`: `<PaneFrame key={generation}` remounts the frame.
- USER_PANES.md lines 210-212 ("with nothing to change in the pane") and line 272 ("start over from it (the SDK does, and calls your listeners)") describe `index.ts:219-228`. That branch runs only for a frame about to be destroyed, or after a second `connect()`.
- If it ever does run, `listeners.events.forEach((cb) => cb(state.events))` (`index.ts:225`) hands `onEvents` *all* events, not "new events only", so a pane that adds up `fresh` double counts. Untested.
- Fix: correct the two sentences ("the page is loaded again for the new session").

**C5. "`pane.events` has them all" is false.** Certain. USER_PANES.md line 228.
- `state.events = [...state.events, ...fresh].slice(-EVENTS_MAX);` (`index.ts:245`), starting from what the board holds at `init`, itself the last 5,000 (`apply.ts:47`).
- The tutorial's letter counter undercounts a long session silently. Older turns need `history(turn)`.
- Fix: one sentence in the docs and in the `events` doc comment.

**C6. `render` does not draw "once per burst of messages" in a browser.** Certain (event-loop rules).
- `index.ts:345-349`: `queued = true; queueMicrotask(draw);`. Each `message` event is its own task, so the microtask runs after every message: N messages, N full redraws.
- The test passes only because the fake sends five messages inside one task (`test/sdk.test.ts:97-100`).
- With 5,000 events redrawn per message, a busy turn is slow.
- Fix: `setTimeout(draw, 0)` or `requestAnimationFrame` with a timeout fallback. Also make `stop()` cancel a queued draw.

**C7. `letter-count-sql` shows only the first 50 turns.** Certain.
- `examples/panes/letter-count-sql/main.js:20`: `rows = (await pane.query(SQL, [LETTER, pane.session.id])).rows;` passes no limit. `pub const DEFAULT_LIMIT: usize = 50;` (`crates/core/src/store/query.rs:13`).
- The docs never mention the default.
- Fix: pass `1000`, and document the limits.

**C8. A pane's slow queries hold up that board's own later requests.** Certain by reading.
- `crates/serve/src/routes.rs:303-306`: `while let Some(text) = frames.blocking_recv() { hub.receive(id, &text); … }`, one reader per socket. `hub.rs:421-422` runs `pane_answer` inline, up to 5 s each.
- A hub test proves *other* clients are not held. The same window's selects, settings and subscriptions wait behind the query.
- Needs the query permission. Fix: run it on its own thread.

**C9. "failed · reload" can flash after the timer was held back.** Likely.
- `index.tsx:358-359`: `postRef.current({ type: "ping" }); if (Date.now() - lastPong.current > DEAD_MS) setFailed(true);`. After a sleep or a throttled background tab the check runs before the pong can arrive. The pong then clears it (`:162`).
- Fix: check before posting, against the previous ping's time.

### D. The manifest and the files

**D1. A pane whose id is a built-in's is installed and never shown; nobody is told.** Certain.
- `index.tsx:437-438`: `if (existing && !(existing as PaneModule & { user?: boolean }).user) continue;`. The CLI prints "installed … add it to the board".
- In dev, `?pane=cost` opens the built-in pane.
- Fix: refuse the built-in ids in `read_manifest` (a list in core), or warn in the CLI.

**D2. Nothing else in the manifest is checked.** Certain. `crates/core/src/panes.rs:160-192`.
- A misspelt slice (`"turn"`) gives `null` for ever: `if (v == null) return null;` (`index.tsx:79`).
- `tileThreshold` left out means no tile ever: `tileThreshold: m.tileThreshold ?? { w: 0, h: 0 }` (`:448`). Undocumented.
- `version` is free text. `timeline` is documented only inside a table cell (line 273).
- `http://host` without a port is accepted though the docs say `http://host:port`. An IPv6 `[::1]` is refused.
- A linked `manifest.json` installs a pane that is never listed.
- Fix: `read_manifest` refuses a slice name it does not know and a `tileThreshold` that is not `{w, h}`; the docs say what leaving each field out means.

**D3. Many file types are served as `application/octet-stream` with `nosniff`.** Certain for the header; the effect is by browser.
- `routes.rs:117-130` knows only html, js/mjs, css, json, svg, png, woff/woff2, ico: `_ => "application/octet-stream"`.
- `.jpg`, `.gif` and `.webp` usually still draw. `.htm` as an entry downloads. `.wasm` and `.ttf`/`.otf` are wrong.
- Fix: six more lines in `mime`.

**D4. What the sandbox and the policy forbid is mostly unwritten.** Certain for the policy.
- `fetch("./data.json")` of the pane's *own* file fails: `connect-src` never includes `'self'`.
- A `fetch` to an accepted origin goes with `Origin: null`, so that server must allow it (CORS). No cookies.
- No `localStorage`, IndexedDB or cookies: an opaque origin throws.
- No `eval` or `new Function` (some chart and template libraries need them). No WebAssembly. No workers. No audio or video (`default-src 'none'`). No `blob:` images.
- No `alert`/`confirm`, no popups or `target=_blank` links.
- An accepted `https://host` also allows `wss://host`.
- Fix: a "what does not work" list in USER_PANES.md; consider `'self'` in `connect-src`.

**D5. Focus inside the frame.** Likely; no code handles it (a grep for iframe focus or blur in `app/src` finds nothing outside the two iframes).
- A click inside a user pane does not reach the board, so the leaf is not focused by it (`props.focused` does not change).
- While the frame has the keyboard, the board's keys (`Ctrl+p`, `j`, `k`…) do nothing.
- Fix: check in the app; document it, or forward a "focus me" message.

### E. Types that differ from what arrives

File: `sdk/pane-sdk/src/index.ts`.

| Line | The type says | What happens | Smallest fix |
|---|---|---|---|
| `:123`, `:238` | `onSlice<T>(name, cb: Handler<T>)` | The value is `null` until the board has the slice, and `undefined` on a re-init for an unlisted name. The SDK's own test does `t.entries.length`. | `Handler<T \| null>` |
| `:130` | `select(sel: Omit<Selection, "origin">)` accepts `src` and `soft` | The bridge keeps `turn`, `seq`, `call`, `file` only. A non-integer or negative `turn` drops the whole call silently. | `Pick<Selection, "turn" \| "seq" \| "call" \| "file">` |
| `:136` | `history(): Promise<BoardEvent[]>` | It never rejects: `[]` after 10 s means "no answer" and "empty turn" alike. | say so in the comment |
| `:138` | `query(sql, params?: string[], limit?)` | Every parameter is bound as text (`index.tsx:225`, `.map(String)`), so `? = 3` is false. Blobs arrive as `"<n bytes>"`. Integers above 2^53 lose digits. | say so in the comment |
| `:143` | `settings.set(key, value: unknown)` | JSON only (B5). `set(key, undefined)` deletes by accident. | a `Json` type |
| `:42` | `Props.visible` | Never `false` for an active pane (C3). | comment |
| `:118-119` | `status`, `session` | Stale (C1). | C1's fix |

---

## 2. The documents against the code

There is **no README in `sdk/pane-sdk/`** (files: `.gitignore`, `package.json`, lockfile, two tsconfigs, `vitest.config.ts`, `src/`, `test/`). USER_PANES.md is the only description. Wrong or missing statements in it (line numbers of `docs/USER_PANES.md`):

| Line | The statement | What the code does |
|---|---|---|
| 19-24 | "Make a folder `letter-count` and build the SDK into it once: `pnpm -C sdk/pane-sdk install …`" | Needs a clone of this repository and the repository root as the working folder. Neither is said. |
| 118 | "The board opens with your pane alone" | The server follows the folder the command was run in (`cli/panes.rs:75`, `project: std::env::current_dir()?`; the tab subscribes with `project: null`, `live.ts:30`). In a folder with no session the pane should get `session: null` and no events (likely; not run). Not said. On Windows nothing opens (section 3, item 4). |
| 121 | "Install it for good: …, then on the board `Ctrl+p` → Change pane to…" | Not listed until the board reconnects (C2). |
| 156-157 | "`slices`: what it receives" | It also receives `session`, `status`, `selection`, `filter`, and any turn through `history` (A1). An unknown name is not refused. |
| 158-159 | "`tileThreshold`: below this size the pane is told `mode: "tile"`" | Left out means never. Not said. |
| 160 | "`permissions.query`: it may run read-only SQL on the database" | Missing: 50 rows by default, 1,000 at most, 5 s, one statement, no trailing `--` comment (the wrapper breaks it), parameters as text, every session and the settings table, an error when there is no database. |
| 161-163 | "`http://host:port` … Without any, every request leaves nothing" | `http://host` passes. "Every request" includes the pane's own files, even with origins accepted. The remote must allow `Origin: null`. |
| 174-177 | The copy rules, 20 MB | Correct. |
| 179-180 | "Only what you accept is allowed" | Correct for install. Not for `pane dev` (A3). |
| 185-186 | "its own scripts and styles … its own images and fonts" | The whole server origin (A6). |
| 205-206 | "No forms, no `<base>`, no frames…" | Correct but far from complete (D4). |
| 210-213 | "its `init`, slices, events, status and props are that session's, with nothing to change in the pane" | The page is loaded again (C4). |
| 228 | "new events only; `pane.events` has them all" | C5. |
| 236 | "`await pane.query("SELECT ...", ["param"], 50)`" | The only hint of a limit. |
| 242-243 | "again after every change (once per burst of messages)" | C6. |
| 259 | "answer every `ping`, or after 10 s…" | Any message counts (`index.tsx:161`). The check runs every 5 s, so it is 10 to 15 s. |
| 262 | `found` | Correct. |
| 263 | "`history` … the events of an older turn" | Needs no `events` in `slices`; `[]` after 10 s. |
| 266 | "`settings.set` … 64 KB in all, per pane" | Correct (bytes). Missing: JSON only, shared by every copy of the pane and every session, no notice when another window changes them, kept after `remove`. |
| 272 | "`init` … again when the board shows another session … (the SDK does, and calls your listeners)" | C4. |
| 276 | "`status` … (when `slices` has `status`)" | `init` carries it always (C1). |

Other documents:
- `docs/SECURITY.md:56` and `:73` name "the board's install" and "the board's remove". Only the CLI calls `panes::install` and `panes::remove` (grep over `crates/` and `app/src-tauri/src`).
- `examples/panes/README.md:22` says "→ the pane's id"; the menu lists the title (`PaneMenu.tsx:422`). Typing the id finds it too.
- `docs/help/60-user-panes.md:13-14` sends the reader to "`docs/USER_PANES.md` in the source": a user of a downloaded build has no source.
- `docs/FEATURES.md` (F-56, PAN's Promise) says a second `init` "calls only `onChange`": out of date since `index.ts:219-228`.
- `docs/PANES.md` is for built-in panes and is right for what it covers. Its `slices` type allows `"session"` and `"system"`, which a user pane's bridge skips or gives as `null`.

---

## 3. The developer's path

0. **The `ccboard` command.** USER_PANES.md never says how to get it. The README has it only under "Without the desktop app": `cargo install --path crates/cli`. Someone who runs the app has no `ccboard` on the path until they do that.
1. **Getting the SDK.**
   - Not obtainable outside the repository. `package.json` names `@ccboard/pane-sdk` 0.2.1 with `"files": ["dist"]`; `dist` is ignored by git; there is no `prepare`/`prepublishOnly` script, no `exports`, no `repository`, no README, no LICENSE file.
   - `release.yml` has no publish step, and nothing attaches `index.js` to a release. I did not look the name up on npm.
   - A stranger must clone ccboard and have Node 22 and pnpm 9.
   - Smallest fix: commit or release-attach the built `pane-sdk.js` and `pane-sdk.d.ts`, or have `ccboard panes new <folder>` write a starter folder with the SDK in it.
2. **TypeScript.** Nothing says to copy `dist/index.d.ts` as `pane-sdk.d.ts`. No bundler example, though "or bundle it with your own tools" is offered.
3. **A minimal example.** Good: the tutorial is tested word for word, and there is a no-SDK page. `make examples` runs `pnpm -C sdk/pane-sdk build` without `install` (`Makefile:95-97`), so on a fresh clone it fails for want of `tsc`.
4. **`ccboard pane dev`.**
   - Works by reading on macOS and Linux. On Windows the opener is `xdg-open` (`cli/panes.rs:92-97`, `if cfg!(target_os = "macos") { "open" } else { "xdg-open" }`), the error is dropped, and only the printed address remains.
   - Which session's data shows, the automatic grant (A3), and the stale manifest (C2) are undocumented.
5. **Building.** Nothing needed for plain JS. For a bundled pane: the entry must be inside the folder, `node_modules` and dot-files are not copied, 20 MB (documented).
6. **Installing.** Documented. Missing: reload the board afterwards; a built-in id is silently ignored.
7. **Updating.** One comment in the CLI help ("replaces an earlier install of the same id"). USER_PANES.md has no word on it. Files are `no-store`, so new files show at the next frame load, and the manifest only after a reconnect.
8. **Removing.** Documented. An open board still lists the pane; its settings stay.
9. **Debugging.** Nothing at all in USER_PANES.md: no mention of the browser console, of how to inspect a frame in the desktop app, of "failed · reload", of what a CSP refusal looks like, or of `connect()` waiting for ever outside the board. `docs/PANES.md:87-92` has the console hint for built-in panes only.

---

## 4. Tests: what they prove and what they miss

**SDK (`sdk/pane-sdk/test`)** proves, against a hand-written fake channel:
- hello, then init, then resolve; pong.
- The four callbacks; unsubscribe; a `props` message without props is ignored.
- The message shapes of `select`, `copy`, `found`, `query`, `settings.set`/`get`; a reply with `error` rejects.
- `render` by mode; the 5,000 cap; `windowChannel` ignores other sources.
- The tutorial text equals the files and runs; the four examples run.

**Bridge (`app/src/userPanes/userPanes.test.tsx`)** proves, in jsdom with `postMessage` spied:
- The `src` and `sandbox` attributes; the init contents; a slice and an events push.
- The select whitelist; the second-load cut-off; the query permission and renumbering.
- 64 KB in bytes; the failed/reload button; the dev param; a session switch makes a new frame; the active-hidden case; `found`; `timeline`.

**Core, hub and serve** prove:
- `crates/core/tests/panes.rs`: install, list, remove, the intersection of accepted with asked, bad manifests, the CSP string.
- `crates/core/tests/hub.rs` (by FEATURES F-56; I did not read the tests): panes listed with `accepted`; `query` refused without the permission and for a bad id; a `DELETE` refused; 70 KB settings refused; the dev pane listed and reloaded; a 5 s query does not hold *other* clients.
- `crates/serve/tests/server.rs`: the CSP and `nosniff` headers, 404 for the install record, an unknown pane and `..%2F`.

**No test reaches:**
- The real SDK talking to the real bridge. The two are tested against separate fakes, and `fake.ts` is a hand copy of the bridge's messages; a renamed field on either side passes both suites.
- The built `dist/index.js`. Tests alias `./pane-sdk.js` to `src/index.ts` (`vitest.config.ts:7-14`).
- A real browser: the sandbox, the CSP, module loading from an opaque origin, `copy`, focus. DECISIONS records hand checks in Chrome on 2026-11-30, none in the Mac app's WebKit.
- `pane.history`. The test named "history, query and settings wait for the reply" never calls it. `settings.all` is not called either.
- The SDK's second-`init` branch; `connect()` twice; `connect()` with no parent; any timeout; `render` under separate message tasks; `stop()` with a draw queued.
- The bridge's `history` path; `copy`; a `status` push; `session`; `settings.get` of an inherited name; a `set` of a value that is not JSON; a query while disconnected; a huge limit; a reply after the frame changed.
- The CLI's `install`, `list`, `remove` and their prompts (only `dev` stopping on SIGTERM is tested); `--yes`; no terminal.
- The built-in id clash; a manifest changed during `dev`; a pane installed while a board is open; the `mime` table; the 20 MB refusal; a linked entry; a backslash in a path.

---

## 5. What a first-time pane author will trip on, in order

1. No `ccboard` command and no SDK to download: clone the repository, install Rust, pnpm, build both. Run the `cp` from the repository root.
2. Open `index.html` directly to look at it: "waiting for the board…" for ever (B1).
3. `ccboard pane dev` from the pane's own folder: an empty pane, because that folder has no Claude session. On Windows no browser opens.
4. Pick an id such as `cost`, `git` or `plot`: the built-in pane appears instead; no message (D1).
5. Edit `manifest.json` during dev (add a slice, `query: true`, a threshold): "reloaded", nothing changes until the tab is reloaded (C2).
6. A misspelt slice name: `null`, no error. `onSlice` hands `null` at first, and `value.entries` throws (E).
7. `fetch("./data.json")`, `localStorage`, a chart library that uses `eval`, a `.jpg`, a worker: each fails with a console message the docs never prepare for (D3, D4).
8. `fetch` to an accepted API: refused by that server's CORS rules for `Origin: null`.
9. `pane.query(...)`: 50 rows, silently. Numbers passed as parameters compare as text. A trailing `--` comment is a syntax error (C7, E).
10. `pane.status` never changes because `status` is not in `slices` (C1).
11. An active pane loses its state whenever the window is hidden; the clock example suggests otherwise (C3).
12. `pane.events` is not the whole session (C5).
13. Install, then look in the menu: not there until the board reloads (C2).
14. A call that hangs with no error: a query while reconnecting, a huge limit, an odd settings key or value (B2 to B5).
15. Nowhere to look when it breaks: debugging is not documented.

---

## 6. What I read

**Fully:**
- `sdk/pane-sdk/src/index.ts`, `package.json`, `tsconfig.json`, `tsconfig.build.json`, `vitest.config.ts`, `.gitignore`
- `sdk/pane-sdk/test/fake.ts`, `sdk.test.ts`, `tutorial.test.ts`, `examples.test.ts`, `tutorial/manifest.json`
- `docs/USER_PANES.md`, `docs/PANES.md`, `docs/help/60-user-panes.md`
- `app/src/userPanes/index.tsx`, `app/src/userPanes/userPanes.test.tsx`
- `crates/core/src/panes.rs`, `crates/core/src/store/query.rs`
- `crates/serve/src/routes.rs`, `crates/serve/src/access.rs`, `crates/cli/src/panes.rs`
- `app/src/transport/history.ts`
- `examples/panes/README.md`, the four `manifest.json`, `clock/index.html`, `letter-count-sql/index.html`, and `main.js` of clock, letter-count-sql and plot

**As text I read elsewhere, checked equal with `cmp`:**
- `sdk/pane-sdk/test/tutorial/main.js` and `index.html`, and `examples/panes/letter-count/main.js` and `index.html`: byte-equal to each other, and the tutorial test asserts they are the code blocks of USER_PANES.md, which I read.
- `examples/panes/plot/index.html`: byte-equal to `clock/index.html`.

**In part (the lines about panes, query, settings):**
- `crates/core/src/protocol/hub.rs`, `requests.rs`, `frames.rs`; `crates/core/src/store/db.rs` (table names)
- `crates/core/tests/panes.rs` (lines 25-105); `crates/serve/tests/server.rs` (the pane test); `crates/serve/src/lib.rs` (`url`, grep)
- `app/src/store/apply.ts`, `store.ts`, `types.ts`; `app/src/shell/Shell.tsx`; `app/src/layout/Board.tsx`; `app/src/transport/ws.ts`, `live.ts`; `app/src/main.tsx` (grep); `app/src/shell/PaneMenu.tsx` (grep)
- `docs/plans/issues.md` (lines 296-633, issues 20 to 39); `docs/DECISIONS.md` (the 8.1 to 8.3 entries and the grep hits); `docs/FEATURES.md` (F-56's first 90 lines); `README.md` (lines 28-136)
- `docs/SECURITY.md`, `CHANGELOG.md`, `TODO.md`, `Makefile`, `.github/workflows/*.yml` (grep hits only)

**Not at all:**
- `sdk/pane-sdk/pnpm-lock.yaml`, `dist/`
- `crates/core/tests/hub.rs`, `crates/cli/tests/cli.rs` (names only); `app/src/shell/PaneFrame.tsx` (grep only)
- `docs/PROTOCOL.md`, `docs/SCHEMA.md`, `docs/SPEC.md`
- Everything under `.claude/worktrees/`

One tool result (the first dump of the SDK's small files) was saved by the harness under `~/.claude/projects/…`. I did not open it and printed those files again in smaller pieces.
