# CCVista: architecture review, 2026-12-23

Branch `dev` at `0dc5f76`. Read-only: nothing was changed, built or run. Paths are relative to the repository root.

**How to read the evidence.** A plain `file:line` is a line I read myself. A reference marked **(F)** comes from one of two sub-readers I sent over the board and over the store and tests; I spot-checked their main claims (the checks are listed in section 10) but did not re-open every line. Nothing here was measured: every cost is read from the code, not timed.

**The short version.** The stack is fine. The structure has three real problems, in this order:

1. Nothing that persists or crosses a process boundary is versioned in a way the code acts on. The protocol version is sent and never read, an older binary opens a newer database without complaint, saved layouts and the pane bridge have no room to grow. These get harder with every user who has data on disk or a pane installed.
2. The app and `ccvista serve` are two equal owners of one data folder, coordinated by one per-session lock. Retention, delete, settings and layouts are not covered by it.
3. The hub's single lock is the right shape for deciding what to send and the wrong place for disk and SQLite work. The recorder, the retention sweep, settings reads and several requests all run under it, and the thread that drives it is never restarted.

The board's large components, its store copying, and whole-slice deltas are real but smaller than they look; most of them are listed under "not worth changing" in section 9.

---

## 1. The architecture as built

### Components and threads

```
 Claude Code ──appends──▶ ~/.claude/projects/<proj>/<id>.jsonl      ~/.claude/sessions/<pid>.json
                                   │ notify (RecommendedWatcher, one per followed entry)  │
                                   ▼ wake_tx (unbounded mpsc)                             │ read once a second
┌──────────────────────────── one process (the app, or `ccvista serve`) ─────────────────────────────────┐
│                                                                                                        │
│  TICK THREAD  (serve/lib.rs:240, never restarted)                                                      │
│    Hub::run: recv_timeout(1 s) on wake ─▶ tick() under Mutex<Inner>                                    │
│      per entry:  Locator.poll ─▶ Follower.poll ─▶ Recorder.poll ─▶ send_batch ─▶ notify ─▶ status      │
│                  (Tailer ▶ ClaudeAdapter ▶ Watchers ▶ State)   (2nd Adapter ▶ 2nd Watchers ▶ Indexer   │
│                                                                  with a 2nd State ▶ SQLite write)      │
│      then: live_sessions, system sample, heartbeat, budget, hourly retention sweep                     │
│                                                                                                        │
│  Mutex<Inner>  guards: clients, entries (followers, recorders, notifiers), the hub's SQLite connection │
│                                                                                                        │
│  WORKERS, one OS thread each, no pool, no cap                                                          │
│    ccvista-follow (build a follower)   ccvista-record (take the archive lock, re-index)                │
│    ccvista-git   ccvista-query   ccvista-history   ccvista-vacuum   webhook test                       │
│    results come back on unbounded mpsc channels, drained by the next tick                              │
│                                                                                                        │
│  TOKIO RUNTIME  2 async workers (serve/lib.rs:241-243) + blocking pool                                 │
│    per socket: 1 async task, 1 blocking READER (hub.receive, in order), 1 blocking RELAY               │
│    hub ─▶ client: sync_channel(1000 frames) ─▶ relay ─▶ tokio mpsc(64) ─▶ socket                       │
│    client ─▶ hub: socket ─▶ tokio mpsc(64) ─▶ reader ─▶ hub.receive + hub.wake                         │
│                                                                                                        │
│  WEBHOOK THREAD  sync_channel(64), ureq with a 5 s timeout (serve/webhook.rs:29-49)                    │
│  Shell trait: TauriShell (app) or NoopShell (serve), called from inside the lock                       │
└────────────────────────────────────────────────────────────────────────────────────────────────────────┘
          │ one WebSocket per window or tab, JSON frames
          ▼
   BOARD (one page per window)   WsTransport ─▶ apply.ts ─▶ useBoard (zustand) ─▶ panes
                                 useUi (zustand): focus, zoom, filters, keys, theme, by leaf PATH
                                 user panes: sandboxed iframe, postMessage bridge
```

### A log line to a pixel

1. Claude Code appends a line. `notify` fires and sends on `wake_tx` (`hub.rs:801-808`). The run loop wakes and ticks every entry, not only the one that changed (`hub.rs:1671-1674`).
2. `Follower::poll_keeping` reads chunks until the log's end or 64 MB (`follower.rs:25`, `:262-305`). Each line goes through the adapter, the watchers, the 20,000-event ring and `State::apply_all`.
3. Every slice's `apply` builds its delta as a `serde_json::Value` at once: the whole entry for an upsert, the whole slice for a `set` (`state/mod.rs:74-104`).
4. `Recorder::poll` then reads the same bytes from the source file again, appends them to the archive, parses them with its own adapter and watchers, applies them to the indexer's own `State`, and writes SQLite rows (`hub.rs:1873-1875`, `archive.rs:125-150`, `:252-279`, `index.rs:73-78`).
5. `send_batch` chunks the events under 1 MB, coalesces deltas per (slice, key), and serialises each frame once per subscriber (`hub.rs:2122-2157`, `:934-941`).
6. The relay moves the text to the socket. The board parses it, `apply.ts` copies the touched slice, selectors run, panes render.

### Stores

| Store | Where | Format | Version the code acts on |
|---|---|---|---|
| Archive | `<app>/archive/<id>.jsonl` plus `.meta.json`, `.lock`, `.keep`, `<id>/tool-results`, `<id>/tasks` | Claude Code's own lines, copied as a byte prefix | None **(F)** `archive.rs:394-399` |
| Index | `<app>/ccvista.sqlite`, WAL | Tables derived from the archive | `schema_version` table, forward only (`db.rs:110-147`) |
| Settings, layouts, notes, bookmarks, approvals | Tables in the same SQLite file | JSON values per key | None |
| Hook pointers | `<app>/sessions/<id>.json`, `.ended`, `<app>/wake` | JSON, atomic rename **(F)** | None |
| `server.json` | `<app>/server.json` | `{port, pid}`, plain write (`serve/lib.rs:266-271`) | None |
| Rules, diffs, debug logs | `<app>/` | Text | None |

### Two processes on one folder

The app and `ccvista serve` both call the same `ccvista_serve::start` (`serve/lib.rs:227`). Each gets a full hub, its own tick thread, its own retention sweep and its own SQLite connections. Neither looks for the other: `start` overwrites `server.json` without reading it (`serve/lib.rs:266-271`). The only coordination is the per-session archive lock, which `speaks_for` also reuses to decide who posts webhooks and counts approvals (`hub.rs:2295-2314`).

### Where the code differs from SPEC

| SPEC says | The code does |
|---|---|
| 7.5: "one writer (the follower's recorder thread)" (`SPEC.md:574`) | There is no recorder thread. The tick thread writes through the hub's connection (`hub.rs:1866-1876`); takeover workers, request handlers, vacuum threads, the CLI and the hook also write. |
| 6, step 6: the recorder appends the raw lines the tailer read | The recorder reads the source file itself and parses it a second time with unconfigured watchers (`archive.rs:105`, `:218`, `:257`). |
| 8, steps 1-2: `hello` and `welcome` carry `v` | Neither side reads it. The server checks only the token (`routes.rs:320-321`); the hub ignores `Hello` (`hub.rs:1174`); the board drops `welcome` (`apply.ts:225`). |
| 8, step 6: a client silent for 60 s is closed | A request that runs long on the socket's reader holds that client's pings behind it; `last_seen` was set when the request started (`hub.rs:421`), so a request over 60 s gets its own client dropped (`hub.rs:1607-1623`). |
| 9.1: "No pane touches the transport" | 12 built-in pane files call `useBoardApi().send` with raw frames (`shell/context.ts:7-8`; 14 call sites, for example `panes/page/index.tsx:150`). |
| 9.2: a pane reads "only from the store slices listed in its manifest" | `manifest.slices` is not enforced for built-in panes **(F)** `Shell.tsx:433`, `Board.tsx:184`. |
| 7.3: the board gets "what changed" | True by key for ten slices. `cost`, `context`, `todos`, `questions` and `git` are sent whole on every change (section 4). |

---

## 2. Module boundaries

### Crates

| Crate | Job | Lines (non-test) | Depends on | Used by |
|---|---|---|---|---|
| `crates/core` | Everything except sockets: parse, derive, follow, store, export, and the hub | 26,724 | serde, rusqlite, notify, sysinfo, chrono, similar, regex | serve, cli, src-tauri |
| `crates/serve` | axum server, token, Tailscale, webhook | 1,132 | core, axum, tokio, ureq | cli, src-tauri |
| `crates/cli` | The `ccvista` binary and the hook | 2,958 | core, serve | none |
| `app/src-tauri` | Window, tray, menus, `TauriShell` | 2,609 | core, serve, tauri | none |
| `app/src` | The board | 18,788 | react, zustand | none |
| `sdk/pane-sdk` | The iframe side of the bridge | 412 | none | user panes (copied in) |

### Core modules and the `use` graph

| Module | Job | Lines | Uses (count of `crate::` references) |
|---|---|---|---|
| `model` | Event types | 446 | nothing |
| `adapter` | Log line to events | 2,396 | model, paths |
| `state` | Events to slices and deltas | 4,019 | model, adapter, paths |
| `watch` | Events to findings | 2,151 | model, state (4), adapter, **export (1)** |
| `follow` | Locator, tailer, status, follower | 2,567 | paths, watch, model, adapter, state |
| `store` | Archive, index, SQLite, search, settings | 3,475 | state (10), adapter (8), watch (4), model, paths |
| `export` | Markdown, HTML, JSON, review, redaction | 2,870 | state (16), model, adapter, **store (3)**, paths |
| `protocol` | Frames, hub, requests, notifier | 6,022 | store (50), follow (18), watch, paths, state, shell, model, panes, project, export, adapter, taskout |
| `paths`, `diag`, `shell`, `project`, `panes`, `footprint`, `hook_setup`, `taskout` | Small helpers | 2,755 | see cycles |

**Cycles.**
- `store → watch → export → store`. `watch/secrets.rs:13` imports `export::redact::find`; `export/mod.rs:16`, `:140` and `export/transcript.rs:10` import `store::search::iso` and `store::notes::Mark`; `store/archive.rs` runs the watchers.
- `paths → diag → store → paths`. `paths.rs:113-139` calls `diag`; `diag.rs:143`, `:184-186` opens the database and reads settings.
- `shell → follow` (`shell.rs:6` imports `LiveState`), while `protocol` uses both. Not a cycle, but the `Shell` trait is tied to the follower's status type.

Rust does not mind these inside one crate. They matter because they show where a second job sits in a module: the secret patterns belong in a leaf module both `watch` and `export` use, `iso` is a time formatter living in `store::search`, and `paths` starts logging.

**Modules with more than one job.**
- `protocol/hub.rs` (2,943 lines): client registry and queues; entry lifecycle and locating; the tick; recording control and takeover; retention (`:1811-1853`); notifications, quiet hours, webhook routing and budget alerts (`:2328-2540`); tray; system sampling; heartbeat; request routing in `receive` (`:405-560`); greeting and delta coalescing.
- `protocol/requests.rs`: request handlers under the lock, handlers off the lock, shell actions, export, file diffs, vacuum.
- `store/archive.rs` (1,033 lines): the recorder, the lock protocol, atomic file writes used by unrelated code (`requests.rs:300`, `:688`), retention, delete, sizes.
- `state/diff.rs`, `state/turns.rs`: `normalize`, `diffs_for`, `first_line` are general helpers that `store`, `export` and `watch` reach into `state` for.

**What everything reaches into.** `state` (used by six modules), `adapter::SessionMeta`, `model::Event`, and `store::settings::get_all`, which the hub calls as its settings API: seven direct calls in `hub.rs`, behind helpers used at about ten sites.

**Types passed everywhere.** `Event`, `Delta`/`Op` carrying `serde_json::Value`, `Dirs`, `ServerFrame`, `rusqlite::Connection` (as `Option<&Connection>`), and `BTreeMap<String, Value>` for settings. Settings are untyped maps end to end: every reader re-parses its own key with its own default (`hub.rs:702-707`, `:1815-1824`, `:2224-2230`, `:2452-2456`).

### The two rules, and what they rest on

**"The core has no network code."** Three checks **(F)**: `cargo deny check bans` with the core as the only root (`deny.toml:44-69`), a `cargo tree | grep` over the same names (`Makefile:5`), and a text grep for `std::net|TcpStream|TcpListener|UdpSocket`. All three are denylists, and the crate list is written three times with nothing tying the copies. A network crate not on the list (`tokio`, `mio`, `rustls`, a Unix socket) passes. The core also spawns `git`, `ditto` and `hostname` (`state/git.rs:79`, `diag.rs:286`, `export/redact.rs:776`), and reaches the network through `Shell::alert` and `Shell::webhook_test` (`hub.rs:2459`, `:972`). The rule holds today; it rests on a name list and on review.

**"Read-only toward Claude Code."** Convention. `footprint.rs` is a hand-kept table, and its test checks that `docs/SECURITY.md` matches the table, not that the code matches it **(F)**. There is no test that runs the hub on a temporary Claude folder and asserts nothing under it changed. The two writers are `crates/cli/src/init.rs:87-88` and `app/src-tauri/src/hook_menu.rs:88-90` **(F)**. Git's read-only use rests on call sites; no test lists the git arguments.

---

## 3. Concurrency

### Is "one hub, one lock, a tick" the right shape?

For what it was built for, yes: a handful of clients, followers whose state must be read and sent in one order. For what it does now, no. The lock covers disk reads, SQLite writes that can wait five seconds on another process, a recursive walk of the archive, and calls into the host's `Shell`. Every client request and every `connect` waits behind all of it.

### Everything done under the hub's lock

| Operation | Where | Worst case |
|---|---|---|
| Follower poll: read, parse, watch, derive | `hub.rs:1872`; `follower.rs:262-305` | Up to 64 MB of log per poll (`follower.rs:25`). Normal: one line. |
| Recorder poll: stat twice, read, append, second parse, index flush | `hub.rs:1873-1875`; `archive.rs:125-150` | 8 MiB chunk plus a SQLite write. With another process holding the write lock, up to the 5 s busy timeout **(F)** `db.rs:80`, and again on the next poll (`archive.rs:134-139`). |
| Recorder side copies | `archive.rs:140-143` | Every 5 s, walks the whole tool-results tree **(F)** `archive.rs:534-547`. |
| Retention sweep | `hub.rs:1680-1687`, `:1811-1853`; `archive.rs:735-832` | Hourly. Per archived session: two meta reads, a recursive folder size, a lock probe; then file and row deletes. Grows with the archive (default cap 2,000 MB, 90 days). |
| Whole settings table read | `hub.rs:1410` (each entry, each second), `:1910` (each cost change), `:2168` (each entry, each 5 s), `:2355` (each notice), `:1481`, `:2403`, `:2505` | One `SELECT` of every setting and a JSON parse each time. User panes may store 64 KB each (`requests.rs:36`). |
| Locator poll | `hub.rs:1416`; `locator.rs:187-277` | Each entry each second: reads the pointer folder, Claude's sessions folder and the project's log folder. |
| Live status read | `follower.rs:500-507`; `status.rs:155-159` | Each follower each second: reads every file in Claude's sessions folder. |
| Running sessions list | `hub.rs:1740-1776`; `status.rs:383-437` | Each second: reads every live file again, and builds a new `sysinfo::System` per file to test the pid (`status.rs:321-328`). |
| Greeting a subscription | `hub.rs:1495-1526`, `:2623-2702` | Clones and serialises up to 2,000 events and 15 whole slices (`calls`, `diffs`, `errors`, `findings` up to 5,000 entries each). |
| `switched` | `hub.rs:2083-2120` | The same greeting, once per subscriber. |
| Fallback `locate` | `hub.rs:1397-1404`, called at `:1231`, `:1276` | Reads a whole log to its end under the lock. The comment says "only a fallback"; nothing prevents it. |
| `sessions` request | `requests.rs:341-361` | A query, a settings read, and `archive_bytes`, which walks the archive (`archive.rs:602`). |
| `stats`, `days`, `file_history`, `approvals`, `spend` | `requests.rs:182-332` | Index scans on the hub's connection. |
| `sessions_delete` | `requests.rs:193-232` | File and row deletes per id. |
| `file_read`, `task_output`, `panes`, `rules` | `hub.rs:1048-1161`; `requests.rs:778-801` | Disk reads: a project file, a task output, every pane manifest, the rules file. |
| A pane's query permission | `hub.rs:432`; `requests.rs:510-517` | Reads pane manifests from disk on every query. |
| `Shell` calls | `hub.rs:2199`, `:2365`, `:2459`; `requests.rs:166-170`, `:387-412` | Whatever the host does. `TauriShell` hands off to the main thread or a thread; nothing enforces that. |
| Heartbeat | `hub.rs:1715-1736` | A `stat` per follower and an RSS read, each minute, debug only. |
| System sample | `hub.rs:2585-2616` | A `sysinfo` refresh each second while a system pane is open. |

Already moved off the lock, and correctly: follower builds (`:542-545`, `:1437-1454`), recorder takeover (`:1933-1975`), git (`:2037-2080`), pane queries (`:425-452`), history rereads (`:473-496`), search, export, file change, file diff, project files (`:455-539`).

### Thread spawns and what bounds them

| Thread | Where | Bound |
|---|---|---|
| Tick | `serve/lib.rs:240` | One. Never restarted. |
| Server | `serve/lib.rs:251` | One; 2 async workers. |
| Per socket: reader and relay | `routes.rs:342`, `:349` | Two per client on tokio's blocking pool (default limit 512). No cap on clients. |
| `ccvista-query` | `hub.rs:445` | **None.** One thread and one SQLite connection per `query` frame. User panes are rate-limited in the board only **(F)** `userPanes/index.tsx:67-81`. |
| `ccvista-history` | `hub.rs:489` | **None.** One per `history` frame for a turn not in memory. |
| Webhook test | `hub.rs:971` | **None.** One per frame, 5 s network timeout each. |
| `ccvista-vacuum` | `requests.rs:816` | One per delete request. |
| `ccvista-follow` | `hub.rs:1440` | One per entry (`building` flag). Entries are not capped: a client may open any number of subscriptions, each a follower with a ring of up to 24 MB. |
| `ccvista-record` | `hub.rs:1964` | One per entry (`recorder_job`). |
| `ccvista-git` | `hub.rs:2071` | One per entry, at most every 2 s. |
| Webhook poster | `webhook.rs:30` | One. |

Work that runs on the socket's reader thread, in order, holding that client's later frames: search, export, file change, file diff, project files, and the build for a subscribe (`hub.rs:455-558`; `routes.rs:343-346`). A client's ping waits behind its own export.

### Channels and queues

| Queue | Where | Bound |
|---|---|---|
| Hub to client | `hub.rs:369` | 1,000 frames, then the client is dropped. Counted in frames, not bytes: a frame may hold 1 MB of events (`hub.rs:40`), so the worst case is about 1 GB for one stalled client. |
| Relay to socket, socket to reader | `routes.rs:336`, `:340` | 64 each. |
| Wake | `hub.rs:302` | **Unbounded.** Drained only by `run` (`:581`). If the tick thread is dead, every received frame adds one (`routes.rs:345`) for the life of the process. |
| Built followers, history answers, query answers | `hub.rs:303-305` | **Unbounded**, drained each tick. A history answer holds a whole turn's events. |
| Recorder job, git job | `hub.rs:1962`, `:2069` | 1. |
| Webhook | `webhook.rs:29` | 64. |

### What a panic does

| Thread | Effect |
|---|---|
| Tick | The thread ends and nothing restarts it. `lock()` recovers the poisoned mutex (`hub.rs:347`), so requests keep being answered from a state that may be half changed. In particular `tick_entry` takes the database out of `Inner` (`hub.rs:1866`) and puts it back after the poll (`:1876`): a panic in between leaves `db` empty, and every later store request answers `no_store`. No more live data, status, silence checks or retention. The board does not notice: each pong sets `lastUpdate` (`apply.ts:56-62`, `:225`), so "last update N s ago" stays fresh. |
| Socket reader | That client disconnects (the inbox closes, `routes.rs:368-370`). Other clients go on, with the same half-changed state. |
| `ccvista-follow` | `entry.building` stays true for good (`hub.rs:1424`; cleared only in `install` and on a failed spawn, `:1461`, `:1450-1452`). That entry never follows a new session. |
| `ccvista-record` | The recorder was moved into the thread (`hub.rs:1959`); `Disconnected` clears the job (`:1945`) and the entry has no recorder. Recording for that session stops without a word until the setting is toggled. |
| `ccvista-git` | Handled: the job is cleared and tried again (`hub.rs:2048`). |
| `ccvista-query`, `ccvista-history` | No answer. The board times out (history 10 s, query 30 s **(F)**). |
| Webhook poster | Every later alert is dropped silently (`try_send` on a closed queue). |
| Server | No sockets. The hub keeps ticking and recording with no clients. |

### The smallest target model

Keep the hub as the single owner of clients, entries and followers, under one lock. Take three things out.

1. **A store worker.** One thread, one write connection. It owns every `Recorder`, the retention sweep, vacuum and `sessions_delete`. The hub sends it small messages (`Follow{session, path}`, `Unfollow`, `Wake`, `Sweep{in_use}`, `Delete{ids}`) on a bounded channel and gets back `RecorderState{session, owner, stopped}` and `Deleted{ids}`. This is cheap because the recorder already shares nothing with the follower: it reads the source file itself (`archive.rs:292-360`). It is also what SPEC 7.5 already says.
2. **A bounded job pool.** Three or four threads and a bounded queue for query, history, search, export, file diff, file change, project files and builds. A full queue answers `busy`. A per-client limit on jobs in flight. Replies go back through the hub as they do now. The socket's reader then only parses and enqueues.
3. **A supervised tick.** `catch_unwind` around each entry's tick: log, drop that entry, greet its subscribers with an error, continue. Stop taking `db` out of `Inner`. Send a `tick` counter in `pong` so the board can tell a live hub from a dead one.

A fourth, optional: one scanner that reads Claude's sessions folder once per second (or on its `notify` event) and hands the same snapshot to the locators, the status readers and the running list. Worth doing only if a measurement shows the scans cost something with many sessions.

**Invariants the current design gives for free, which the new one must keep.**
- A subscriber's greeting and the deltas after it come from one state under one lock, with no gap and no repeat (`hub.rs:1495-1526`).
- All frames for one session leave in one order for every client.
- One index writer per session's rows (today the archive lock; then also the single store worker).
- One notifier per session however many entries follow it (`hub.rs:2267-2285`).
- The sweep never removes a session the hub follows or replays (`hub.rs:1831`): the `in_use` set must travel with the sweep message, taken under the lock at send time, and a replay started after it must check that its file still exists.
- `speaks_for` reads the recorder's `owner` flag (`hub.rs:2318-2323`): the hub must keep a copy that the store worker updates.
- Recording switched off takes effect at once for every entry (`hub.rs:876-895`).

---

## 4. State and protocol

### Whole slices and keyed slices

| Sent by key (`upsert`, `remove`) | Sent whole (`set`) on each change |
|---|---|
| `turns`, `calls`, `files`, `diffs`, `tests`, `background`, `web`, `timing`, `findings`, `errors` (entries) | `cost` (`cost.rs:202`), `context` (`context.rs:68`), `todos` (`todos.rs:72`), `questions` (`questions.rs:72`, `:111`), `git` (`git.rs:248`, `:271`, `:311`), and `errors` when the drift line or the rules line changes (`errors.rs:127`, `:137`) |

### Where cost grows with the session

**Core.**
- `cost` holds `per_turn: BTreeMap<u32, TurnTokens>` (`cost.rs:128`) and is sent whole on every `Usage` event (`cost.rs:186-202`), so each assistant message costs one serialisation of every turn's tokens.
- An `errors` `set` carries up to 5,000 entries (`errors.rs:76-94`).
- A `files` upsert carries the file's whole `versions` list, which has no cap (`files.rs:54`).
- `turns`, `timing`, `tests`, `web`, `background` and `files` have no cap on entries; only `calls`, `diffs`, `errors` and `findings` do (`state/mod.rs:35`).
- Deltas are serialised when they are made, not when they are sent. During the first read of a log nobody receives them, and they are built and thrown away (`follower.rs:296-300` with `keep == false`). `coalesce` later drops all but the last per key (`hub.rs:2790-2824`).
- For a recorded session every event is also applied to the indexer's second `State` (`index.rs:78`), which builds the same values to read only their keys.
- Each event is measured as JSON twice (`follower.rs:483`, `hub.rs:753`), cloned once per chunk and once per subscriber, and serialised once per subscriber (`hub.rs:2124-2132`, `:898-903`).
- A reconnect is a full greeting: up to 2,000 events and every slice whole. `subscribe` has no "after seq" (`frames.rs:71-86`).

**Board (F).**
- Every keyed upsert copies the whole map, and a new key copies the order list (`slices.ts:104-113`, verified). A frame with k ops on n entries costs k copies.
- `useEntries` rebuilds the array on every render of every consumer (`slices.ts:117-121`, verified).
- Every frame, pongs included, sets `lastUpdate` and so runs every selector in the window (`apply.ts:56-62`).
- A user pane gets the whole slice again, structure-cloned, on any change (`userPanes/index.tsx:121-126`, `:477-481`).

All of this is bounded by the caps (5,000 entries, 5,000 events), so it is a constant factor, not unbounded growth. See section 9.

### Can the protocol say "this turn changed"?

Only for `turns` and `timing`, whose key is the turn. For `calls`, `diffs`, `tests`, `web`, `findings` and `errors` the key is a call id or a counter, and the turn is a field inside the entry; a client that wants "everything of turn 12" must hold the slice and filter. For `files` the key is the path. For `cost` the per-turn numbers are inside a whole-slice `set`. There is no sequence number on `state` frames and no way to ask for a slice "since".

### Requests and replies

Only eight request types carry a `req` (`frames.rs:1042-1052`). Everything else is paired by "the newest reply of that type", which is why the board keeps a mailbox field per reply type, stores the `sessions` reply in three places routed by the `req` string's prefix **(F)** `apply.ts:114-126`, and has the `layout` slot problem (section 5). A request the server does not know gets no reply at all (`hub.rs:1174`).

### Versions

- `VERSION = 1` (`frames.rs:15`). The board sends the literal `v: 1` (`ws.ts:77`). Nobody compares anything.
- **Newer board, older server** (a browser tab on an older `ccvista serve`): new request types parse as `Unknown` and are dropped without an answer; the screen waits, forever unless it has its own timer.
- **Older board, newer server** (a cached tab after an upgrade; pages are served `no-store`, `routes.rs:110-115`, so this needs a tab left open): unknown frames and unknown slices are ignored, which is right. An unknown delta op on a keyed slice falls through to the upsert branch and writes an entry under the key `undefined` (`slices.ts:104-113`, verified: there is no guard after the `remove` branch).
- After a restart with the same token, nothing tells an open tab that the server's version changed. `welcome.server.version` is sent (`hub.rs:386-391`) and dropped.
- The app bundles both sides, so it cannot disagree with itself. `ccvista serve` plus a browser, and Tailscale access from another device, can.

---

## 5. The board

Most of this section is from the board sub-reader **(F)**; the lines marked "verified" I opened myself.

### State

Two zustand stores, `useBoard` (`store.ts:312`) and `useUi` (`ui.ts:101`). `BoardState` is one flat object of about 40 fields (`store.ts:140-236`) holding five different things: per-subscription session data (`subs`), the tab strip's follow policy, one-shot reply mailboxes, an error ring, and settings.

- **Mailboxes without ids.** `SubState` has `file`, `fileChange`, `fileHistory`, `approvals`, `project`, `taskOutput` (`store.ts:114-137`). Two panes on one subscription asking for different files overwrite each other.
- **Settings twice.** Raw in `useBoard.settings`, decoded in `useUi`. Every writer repeats the same three steps by hand, in five places (`Shell.tsx:325-331`, `:529-532`; `Screens.tsx:461-465`; `userPanes/index.tsx:396-402`; `Strip.tsx:117-127`).
- **Bookmarks twice** (`store.ts:98-100`); **the `sessions` reply three times**.
- **Module-level variables.** Each window is its own page, so none of these leak across windows. They are shared by every pane and subscription in a window: request counters (`lib/req.ts:4`, `userPanes/index.tsx:141`), `exportReq` (`Screens.tsx:1420`), follow timers keyed by subscription (`lib/follow.ts:17-18`), a markdown cache keyed by full text (`panes/messages/index.tsx:161`), and the pane registry, which is written during render and never shrinks (`Shell.tsx:367-372`; `userPanes/index.tsx:583-611`).

### The `layout` slot

`BoardState.layout` holds one `{name, tree}` (`store.ts:213`), set by every `layout` frame, including the echo of each `layout_put` (`requests.rs:126-129`, verified). Three readers filter it by name in their own effects: the startup restore, the named-layout load, and the settings export (`Shell.tsx:445-478`; `Screens.tsx:396-419`). `layout_get` has no `req` (`frames.rs:1042-1052`, verified), and the autosave's echo passes through the same slot every 500 ms of editing. Two frames applied before a render lose the first for all three readers. This is the request-and-reply problem of section 4, at its most visible.

### The three large files

- **`Shell.tsx` (627).** Commands for about 30 actions (`:162-293`), the menu and tray bridge (`:296-348`), and one component with fifteen effects: registration, theme, bootstrap per connection, marks and notes, system sampling, layout restore, layout load, autosave, the global key handler, the search jump.
- **`Strip.tsx` (999).** The status strip, the session tabs, the pin and return feature, and the follow policy state machine (`:202-322`). The window's first `subscribe` is sent from an effect inside the tabs component (`:434-480`). `Shell` imports `followNewest` from it (`Shell.tsx:36`).
- **`Screens.tsx` (1,765).** The settings model (`DEFAULTS`, `applySettings`, `:56-116`), which `Shell` imports (`Shell.tsx:35`); the keys editor; config import and export; Settings; risk rules; Sessions; Export; and `ReplayBar` (`:1641-1765`), which is not a screen.

What should be separate: the logic that other files import from a view file. That is three small modules: a settings model, a follow policy, and a commands module. Splitting the rest by screen is tidying, not structure.

### Panes

`definePane` writes into a mutable registry at import (`registry.ts:6-13`); an id collision overwrites silently. The written contract is `PaneModule` and `PaneProps` (`panes/types.ts:24-65`). The real contract is wider: panes read the store through `useSub`, `useWhole`, `useEntries`; send raw frames through `useBoardApi().send` (verified); and depend on four contexts set by `Board.tsx` (`:192-195`). A user pane gets a data-only subset of `PaneProps` with no `args`, `place`, `pause`, `follow` or keys (`userPanes/index.tsx:106-117`).

### The layout tree, and why panes remount

A node is `{view, args?, sub?}` or `{split, size, first, second}` (`tree.ts:6-20`, verified). There is no id. A leaf's identity is its path, a string of `f` and `s` steps. `Board.tsx` renders `Node` and `Leaf` with no React key (`:365-403`, verified); the only keys are `generation` on the frame (`:198`) and the view name on the error boundary (`PaneFrame.tsx:188`).

So React identifies a pane by its position:
- Split a leaf: the position changes from a leaf to a split; the pane unmounts and two mount.
- Close a leaf: its sibling's subtree moves up a level; every pane in it remounts.
- Swap two leaves: the instances stay and receive each other's view; the boundary's key remounts both. If both show the same view, the instances are reused with the other leaf's subscription and local state.

A remount loses scroll, open entries and the virtual list's place; a user pane's iframe reloads. Everything else keyed by path (`focused`, `zoomed`, `filters`, the selection's origin, the follow drivers) is re-mapped after each change by a heuristic: "by view if exactly one leaf has that view before and after, else by same path" (`ui.ts:126-166`). The page pane already works around the missing id by writing its own into `args.page` (`panes/page/index.tsx:105-116`).

The saved format has no version, and `parse` drops unknown fields (`tree.ts:51-77`), so an older board would strip ids added later on its next autosave.

### Keys

One table (`DEFAULT_KEYS`, `keys.ts:40-324`), one resolver (`actionFor`, `:461-478`), one window listener (`Shell.tsx:488-558`). Around it: hard-coded `End`, text scale, `Escape`, Enter and Space in the listener; a separate fixed list (`keys.ts:327-342`); the filter box's own keys; and one native accelerator in Rust (`menu.rs:141`, `CmdOrCtrl+N`) that the clash check does not know about, so a user can bind `Cmd+n` and it never fires. Which panes handle a key is stated twice, in the table and in each pane's `usePaneKey`, with no test that they agree; a pane listed without a listener swallows the key.

### Transport

Backoff 1, 2, 4, 8, 15 s. While disconnected only `layout_put` (newest per name) and `settings_put` (merged) are held (`ws.ts:147-166`, verified); every other frame is dropped silently, including `marks_set`, notes saves and `sessions_delete`. The interface's own comment still says "dropped while not connected" (`transport.ts:9-10`). A held `layout_put` for `last` goes out before the board reads the server's `last` (`ws.ts:84` against `Shell.tsx:403`), so a window that was offline overwrites a newer layout from another window. The work of re-syncing after a reconnect is spread over five files (`connect.ts`, `Shell.tsx`, `Board.tsx`, `Strip.tsx`, `ws.ts`).

---

## 6. Persistence

From the store sub-reader **(F)** unless marked; I verified the migration loop, the index's staleness test and the delete path.

### Archive and index

- The archive is a byte-prefix copy of Claude Code's log. It has no format marker; `meta.json` records `claude_code_version` and nothing about CCVista (`archive.rs:394-399`).
- Appends are `write_all` with no `fsync`; a half line is tracked by `noted` and completed on the next copy (`archive.rs:78-80`, `:349-358`). Only the last 4,096 bytes are compared before appending (`:362-372`).
- The index is current when `sessions.size` equals the file's size (`index.rs:303-318`, verified). That is the only test. After an upgrade that changes how rows are derived, old rows stay as they are until someone runs `ccvista reindex`.
- Taking a session's lock deletes its rows and re-reads its whole archive (`archive.rs:216-250`). This happens on every app start and every handover between two processes.

### Migrations

- One migration, `SCHEMA_VERSION = 1`, in a `schema_version` table, forward only, each step under `BEGIN IMMEDIATE` (`db.rs:110-147`, verified).
- **Downgrade.** An older binary on a newer database sees a version at or above its own, skips the loop (`db.rs:130`), and carries on. No error, no warning. It then writes with its old column lists.
- Settings values and layout trees have no version. The config export file is the one versioned artefact (`config.rs:16`, `:62-64`).

### Locks

One advisory lock per session, `archive/<id>.lock`, taken with `try_lock` and retried every 2 s (`archive.rs:163-212`). It guards the appender of that session's archive and that session's index rows. It dies with its process, so there is no stale-lock handling to get wrong. Nothing else is locked: not the database beyond SQLite's own locking, not `server.json`, not the folder.

### Two processes: what is safe

| Operation | Safe? | Why |
|---|---|---|
| Archive append, index rows of a recorded session | Yes | The session lock. |
| Migrations | Yes | `BEGIN IMMEDIATE` and a re-read (`db.rs:125-147`). |
| Hook pointer files | Yes | Atomic rename. |
| CLI `reindex` or `ensure` while a hub runs | Slow | It holds SQLite's write lock; each hub flush waits up to 5 s under the hub's lock. |
| Retention, `ccvista clean` | **No** | `in_use` is this hub's sessions only (`hub.rs:1831`). The other process's replay has no recorder and no lock; its log can be deleted under it. `ccvista clean` passes no `in_use` at all (`cli/queries.rs:450-458`). |
| `sessions_delete` | **No** | It checks `held()` and then deletes without holding the lock (`archive.rs:895-915`, verified); the "running" set is per process (`requests.rs:200-210`). |
| Settings, layouts | **No** | Last writer wins per key. The hub's own logic re-reads the table each time, so it sees the other's writes; the boards of the other hub are never told. |
| Notes | **No** | Read, change, write, with no transaction across them (`hook.rs:305-318`). |
| `server.json` | **No** | Last writer wins; when the later starter quits, the survivor has none (`serve/lib.rs:89-95`). |
| Vacuum | Blocks | Every writer in both processes waits. |

### The single rule

**One owner per data folder.** `start` takes an exclusive lock on `<app>/owner.lock` and holds it for the life of the process. The owner records, sweeps, deletes and writes settings. A second process that fails to take it either prints the owner's address from `server.json` and exits, or runs as a guest: no recorder, no sweep, deletes refused with an error frame. With that rule every "No" row above becomes "only the owner does it", and `speaks_for` (`hub.rs:2295-2314`) reduces to "am I the owner".

---

## 7. Testing

### The layers, and what each can and cannot catch

| Layer | Drives | Catches | Cannot catch |
|---|---|---|---|
| Core unit tests | Single functions | Parsing, rules, diffs | Anything across modules |
| Core integration (`crates/core/tests`, 17,996 lines; `hub.rs` 4,994) | A real `Hub` on a temp folder, clients as mpsc receivers, `tick_at` called in a wait loop; real worker threads | Protocol order, switching, recording, most of the hub | Time. See below. No socket, no board. |
| Serve tests | The real server over TCP with the real tick thread | Token, origin, hello timeout, a held hub | The board |
| CLI tests (1,886 lines) | The built binary | Commands, the hook, the frame fixtures' freshness | |
| Tauri unit tests (32) | Pure functions | Menu tables, URLs | Any window, webview or tray |
| Board tests (vitest, jsdom) | Components fed recorded frames through `FakeTransport` | Rendering from a snapshot, key dispatch, store logic | Layout and sizes (jsdom has none; `Board` takes fabricated sizes, `Board.tsx:436`), focus, CSS, iframe sandbox and CSP, real frame order, reconnect against a real restart |
| SDK tests (jsdom) | The SDK alone | Message shapes | The real bridge in a browser |

**No test runs a webview or a browser.** The whole user-pane security model (sandbox, CSP, navigation, `postMessage` source) is untested where it actually runs.

**Two clocks.** `tick_at(now)` is injected (`hub.rs:568`), and `clean_at(now)` is a second injected clock in different units (`hub.rs:651`). Inside the same tick these read the real clock: `release` (`hub.rs:960`), `last_seen` (`:421`), `locate` (`:1231`, `:1276`, `:1347`), the sweep's cutoff (`:1684`), approvals (`:1918`), idle (`:2212`), budget (`:2519-2520`), every recorder timer (`archive.rs:140-141`, `:154`, `:167-170`), the replay pace (`tailer.rs:167-229`), and the follower's status clock (`follower.rs:199`). A test that moves the tick clock forward an hour does not move recorder retries or replay pace. The existing workaround is far-future values (`hub.rs:2938`).

**Fixtures as frames.** `tests/fixtures/frames/*.json` are dumped by `ccvista dump-frames`, and a CLI test fails when they are stale (`cli/tests/cli.rs:1626-1650`) **(F)**. This is the one real tie between Rust and the board, and it works. Its limit: each fixture is one greeting, so the board's tests never see deltas, reconnects or error frames made by the real hub; only 5 of the 15 log fixtures have frames.

**Contract tests between Rust and TypeScript: one**, for the built-in pane ids (`app/src/panes/builtin.test.ts`) **(F)**. Not tied: `SLICES` (`state/mod.rs:156-172` and `types.ts:233-249`, both verified), each slice's container and key field (`slices.ts:28-44`), the frame type lists, the protocol version, error codes, `PANE_SETTINGS_MAX` (`requests.rs:36`) and the board's copy, the setting keys and their defaults, `EVENTS_MAX` in the SDK. `ClientFrame` in TypeScript is `{type: string; [field]: unknown}` (`types.ts:230`, verified), so the compiler checks nothing the board sends.

### Three structural changes

1. **A contract file.** A Rust test writes one JSON file (slice names and shapes, frame types with their fields, the version, error codes, limits, setting keys and defaults) and fails when the checked-in copy is stale, as the frame fixtures do. A vitest reads it and compares the TypeScript lists. Later, generate `ClientFrame` from it.
2. **One clock.** A `Clock` in `HubConfig` that gives both `Instant` and wall time; pass it to `Recorder`, `Tailer` and `Follower`. Delete `clean_at` and `set_minute_for_test`.
3. **One browser smoke test.** Start `ccvista serve` on a fixture folder, open the board in a headless browser, and assert five things: the board renders a session, a split keeps the old pane's scroll, a reconnect after a server restart re-syncs, a user pane cannot navigate its frame away, and a version mismatch shows a notice. It needs a new dev dependency and so a line in DECISIONS.

---

## 8. Extension points

**Is the bridge the right boundary? Yes.** The pane runs in an iframe with `sandbox="allow-scripts"`, an opaque origin, `referrerPolicy="no-referrer"` (`userPanes/index.tsx:573-574`, verified), and a CSP whose `connect-src` is `'none'` unless the user accepted origins at install (`panes.rs:401-413`, verified). It has no token and no way to open the WebSocket. Everything it gets, it gets from the board through `postMessage`. The board is therefore a real enforcement point, not a courtesy.

**So "capabilities enforced server-side per pane" is the wrong fix.** The server cannot tell which iframe asked for anything; the pane id in a `query` frame is written by the board (`hub.rs:425-433`). Moving checks to the server would add a second copy of each rule without closing any hole. The server's one useful check already exists: `pane_may_query` (`requests.rs:510-517`).

**What is actually open (F), `userPanes/index.tsx`:**
- **Data reads are not a capability.** Every installed pane, with no permissions, gets the session id, title, working folder, log path, status, selection and filter text, and may ask for any turn's events (`:273-294`). `docs/USER_PANES.md:199` says the slice list "is a subscription list, not a permission".
- **A pane can send that data out by navigating its own frame.** CSP does not govern a frame navigating itself. The app's board page is served with `frame-src 'self'`, which blocks it (`routes.rs:149`, `:163-168`, verified); under `ccvista serve` in a browser it is not, because the web page pane frames other sites there (`serve/lib.rs:41-46`). The board notices on the frame's second load (`:527-541`), after the data has left.
- **Clipboard writes with no user gesture** (`:253-254`); selection moves for every pane and every other client (`:245-251`).
- **Rate limits live in the board only** (`:67-81`), which is fine for panes but means any authenticated socket client can start unlimited query threads (section 3).
- **The bridge has one integer and no discovery.** Every message carries `ccvista: 1`; anything else is dropped by both sides (`:231`; `sdk:256`). The SDK is copied into each pane (`Makefile:99`), so installed panes pin the bridge they were built with. A pane built for a later bridge gets silence.

**What would make panes safe by construction:**
1. The manifest declares what the pane reads (`permissions.session`: none, state slices, events, paths) and what it does (`clipboard`, `select`). The user accepts it at install, as for `query` and `network`. The board sends only what was accepted. This must exist before panes are in the wild; adding a required permission later breaks every installed pane.
2. The board page is always served with `frame-src 'self'`. The web page pane in a browser moves into a same-origin wrapper page that carries no such restriction and frames the outside site itself. A document's CSP governs its own child frames only, so the wrapper is allowed by `'self'` and the outside site by the wrapper. This one needs checking in a real browser before it is relied on, which is the smoke test of section 7.
3. `init` carries the bridge's version range and the list of messages this board understands; the SDK exposes it. A pane can then degrade instead of going silent.

---

## 9. The ranked list

Eight changes. The first five, and the first step of the sixth and seventh, belong before v1: each one touches a format, an id or a protocol that users' data or installed panes will depend on. Hours are careful work including tests, from reading the code, not from experience of this codebase's pace.

### 1. Make every boundary check its version (before v1)

**Problem.** The protocol version is never read (`routes.rs:320-321`, `hub.rs:1174`, `apply.ts:225`). An older binary opens a newer database without complaint (`db.rs:130`). Index rows are never rebuilt after derivation changes (`index.rs:303-318`). An unknown delta op corrupts a slice on an older board (`slices.ts:104-113`).

**Smallest version.** Four refusals and one field.

**Steps.**
1. `db::open` returns an error when the stored version is above `SCHEMA_VERSION`; the hub already runs without a database (`hub.rs:308-310`) and answers `no_store`. Add the test next to `db.rs:478`.
2. The server answers a `hello` whose `v` is above its own with close code 4426 and the reason "newer board"; the board shows "reload this page".
3. The board reads `welcome`: a different `v`, or a `server.version` that changed since the page loaded, shows a notice with a reload button.
4. `applyDelta` ignores an op it does not know.
5. Add `indexer: N` to `meta.json` and to the `sessions` row; `index_file` treats a different number as stale.

**Risk.** Step 1 turns a silent problem into a visible one for anyone who downgrades; that is the point, but the message must say what to do. Step 5 re-indexes every archive once after the first upgrade.

**How to know.** A test opens a database stamped with version 2 using this build and gets the error. A serve test sends `hello` with `v: 2` and gets 4426. A vitest applies `{op: "patch"}` and the slice is unchanged.

**Size.** 8 to 10 hours, about 10 files.

### 2. Give layout leaves an id (before v1)

**Problem.** A pane's identity is its position, so split, close and swap remount panes and lose their state; everything keyed by path is re-mapped by guesswork (`Board.tsx:365-403`, `ui.ts:126-166`). The saved format has no room for an id and an older board strips unknown fields (`tree.ts:51-77`). Every layout saved before this change is one more to migrate.

**Smallest version.** An `id` on each leaf, minted when missing; React keys from it; `useUi` keyed by it.

**Steps.**
1. `tree.ts`: `LeafNode.id`, minted in `parse` when absent, preserved by `splitLeaf`, `removeLeaf`, `swapLeaves`; `parse` keeps unknown fields instead of dropping them. Tests in `tree.test.ts`.
2. `Board.tsx`: render leaves in one flat keyed list positioned by the tree (or key each `Node` by the ids under it), so a leaf keeps its instance through a move. Test: split a pane, the old pane's component is the same instance.
3. `useUi`: `focused`, `zoomed`, `filters`, `filterOpen` keyed by id; delete `followViews`' heuristic.
4. Selection origin and follow drivers use the id. The page pane uses the leaf id and drops `args.page`.

**Risk.** Step 2 is the hard one: a flat list changes the DOM that the dividers, zoom and `data-path` queries rely on (`Shell.tsx:343-347`). jsdom cannot show a layout regression; do it after the smoke test exists, or check by hand.

**How to know.** A test that scrolls a pane, splits its neighbour, and finds the scroll position unchanged. `followViews` is gone.

**Size.** 14 to 20 hours, about 12 files.

### 3. Pane permissions for data, and a bridge that can grow (before v1)

**Problem.** Section 8: any installed pane reads the whole session and can send it out by navigating under `ccvista serve`; the bridge cannot add a message without stranding installed panes.

**Smallest version.** The manifest declares reads and actions; `init` lists features; the board page always forbids outside frames.

**Steps.**
1. `panes.rs`: `permissions.session` and `permissions.actions` in the manifest and in `Accepted`; install shows them. A manifest without them means "none" for a newly installed pane and "all" for one already installed, so nothing breaks today.
2. The board's bridge sends only accepted data and refuses unaccepted actions with an error message to the pane.
3. `init` carries `{bridge: [min, max], features: [...]}`; the SDK exposes it.
4. The web page pane's same-origin wrapper, then `frame-src 'self'` for every board page. Only after the browser test proves the wrapper works.

**Risk.** Step 1 changes what the examples and the tutorial must declare (`sdk/pane-sdk/test/tutorial.test.ts` checks the tutorial). Step 4 may not hold in every browser; it is the one to verify first.

**How to know.** A test pane with no permissions receives no events and no paths. In the browser test, a pane that sets `location` stays where it is.

**Size.** 12 to 16 hours, about 10 files, plus docs.

### 4. One owner per data folder (before v1)

**Problem.** Section 6: two hubs sweep, delete and write settings on one folder with no knowledge of each other. A replayed session can be deleted by the other process's retention (`hub.rs:1831`; `cli/queries.rs:450-458`); `delete_session` checks and then acts (`archive.rs:895-915`).

**Smallest version.** An owner lock in `start`; a guest does not record, sweep or delete.

**Steps.**
1. `start` tries an exclusive lock on `<app>/owner.lock` and keeps the file open in `Running`. Expose `hub.owner()`.
2. A guest hub sets `forced_off`, skips `clean` (`hub.rs:1680-1687`), and answers `sessions_delete` with `not_owner`.
3. `ccvista clean` and `ccvista reindex` refuse while an owner holds the lock, unless `--force`.
4. `ccvista serve` as a guest prints the owner's address from `server.json` and says it is read-only. `speaks_for` becomes `owner`.
5. `delete_session` holds the session lock while it deletes, as `remove_archived` does.

**Risk.** A user who runs `ccvista serve` beside the app for remote access loses recording in the guest; today the guest could take over recording when the app quit. Say so in the changelog. The lock must be released on a crash: an OS file lock is.

**How to know.** A test starts two hubs on one folder: the second is a guest, its sweep removes nothing, its delete is refused.

**Size.** 8 to 12 hours, about 8 files.

### 5. A request id on every request (wire part before v1)

**Problem.** Section 4: replies are paired by type. Hence the `layout` slot (`Shell.tsx:445-478`, `Screens.tsx:396-419`), three copies of `sessions`, mailboxes two panes overwrite, and requests an older server never answers.

**Smallest version.** The server echoes an optional `req` on every reply and answers an unknown request type that carries one with `error{code: "unknown_request", req}`. The board gets one `request(frame): Promise` with a timeout.

**Steps.**
1. `frames.rs`: `req` on every request and reply variant; `ClientFrame::req()` reads it generically. `hub.rs:1174` answers unknown types that carry a `req`. Update `docs/PROTOCOL.md` (its test at `crates/core/tests/frames.rs:569-723` will insist).
2. Board: `transport/request.ts` keeps a map of pending ids and resolves on the matching frame, before `apply`.
3. Move `layout_get` to it and delete `BoardState.layout`; then `sessions` (delete `homeSessions`, `menuSessions`); then the `SubState` mailboxes one at a time. Each is its own commit.

**Risk.** Low on the wire: `req` is optional and unknown fields are ignored. On the board, each mailbox removed changes a screen's loading logic; do them one by one.

**How to know.** `BoardState.layout` no longer exists. A test pushes two `layout` frames in one tick and both askers get theirs.

**Size.** Wire: 5 hours, 4 files. Board: 2 to 3 hours per mailbox, about 10 of them, after v1 is fine.

### 6. A contract file, one clock, one browser test (contract file before v1)

**Problem.** Section 7. Constants duplicated across languages with one tie; hub tests on two clocks; nothing runs in a browser.

**Steps.**
1. The contract file and its two tests (before v1; it guards changes 1, 3 and 5). 5 hours, 5 files.
2. `Clock` in `HubConfig`, threaded to `Recorder`, `Tailer`, `Follower`; remove `clean_at` and `set_minute_for_test`. One commit per component. 10 to 14 hours, about 10 files plus many test call sites.
3. The browser smoke test. 8 to 12 hours, a new dev dependency (a DECISIONS line), and a CI job.

**Risk.** Step 2 touches 5,000 lines of hub tests mechanically. Step 3 adds a slow, sometimes flaky kind of test; keep it to the five assertions.

**How to know.** Renaming a slice in Rust fails a board test without re-dumping fixtures. `grep -c 'Instant::now()' crates/core/src/protocol/hub.rs` gives 1 (the default clock).

### 7. Supervise the tick, then move the store off the hub's lock (supervision before v1)

**Problem.** Section 3. A panic in the tick leaves a hub that looks alive and is not, with its database gone (`hub.rs:1866-1876`, `serve/lib.rs:240`). The recorder, the sweep and settings reads hold the lock for disk and SQLite time; each recorded line is parsed twice, and the index's findings come from watchers that ignore the user's rules and switches (`archive.rs:105`, `:218`).

**Steps.**
1. (Before v1, 3 hours.) `catch_unwind` per entry in `tick`; stop taking `db` out of `Inner` (pass `&self.db` by splitting the borrow); clear `building` when a build worker's channel disconnects; `pong` carries a tick counter and the board stops counting a pong as an update.
2. A settings cache in `Inner`, refreshed on `settings_put` and on the app folder's watch event. Removes every `get_all` under the lock. 3 hours.
3. The store worker: move `Recorder::poll` and the 5 s side copies to it; the hub keeps `owner` and `stopped` as last reported. 10 hours.
4. Move the sweep, vacuum and `sessions_delete` to it. 4 hours.
5. Configure the recorder's watchers from the same settings as the follower's, or feed the recorder the follower's events instead of parsing again. The first is one line; the second removes the double parse and is a larger change to weigh after measuring.

**Risk.** Step 3 changes when `Recorder` frames reach the board (a tick later) and must keep the invariants listed in section 3. The hub tests that assert recording state right after a tick will need to wait on a condition.

**How to know.** A test holds SQLite's write lock from a second connection and asserts that `hub.connect()` returns within 100 ms (today it can wait 5 s). A test makes a follower's poll panic and asserts the other session's frames keep coming.

**Size.** About 20 hours in all, 8 files.

### 8. A bounded pool for requests (after v1)

**Problem.** One thread per query and per history request, with no cap (`hub.rs:445`, `:489`); slow requests on the socket's reader delay that client's pings and can get it dropped (`hub.rs:455-558`, `:1607-1623`).

**Smallest version.** A pool of four threads with a queue of 64 in the hub; `receive` enqueues and returns; a full queue answers `busy`; eight jobs in flight per client.

**Steps.** Introduce the pool and move `query`; then `history`; then search and export; then file diff, file change, project files; then the subscribe build. One commit each.

**Risk.** Requests from one client may now be answered out of order. With change 5's request ids that is harmless; without them it is not, so this comes after 5.

**How to know.** A test sends 200 `query` frames and counts at most four `ccvista-job` threads. A test sends a slow export followed by a ping and gets the pong first.

**Size.** 10 to 12 hours, 3 files.

### Known pressure points that are not worth changing

- **The size of `hub.rs` by itself.** Splitting it into files changes nothing about how it behaves. It will shrink by a third when changes 7 and 8 take the recorder, the sweep and the request routing out. Split what is left then (notifications and budget are the next natural unit), not before.
- **One lock for the hub's state.** Keep it. Finer locks would trade a latency problem for ordering bugs, and the invariants in section 3 all come from it.
- **Whole-slice `set` for `cost`, `context`, `todos`, `questions`, `git`.** The slices are small. The one real cost is `cost.per_turn` on every assistant message (`cost.rs:128`, `:202`); if a measurement ever shows it, send `per_turn` as its own keyed slice. Do not build lazy or dirty-key deltas.
- **Deltas built and thrown away during the first read** (`follower.rs:296-300`). SPEC 15's replay budget is the test; while it passes, leave it. If it fails, the fix is one flag on `State::apply`.
- **The board's store copying a slice per delta** (`slices.ts:104-113`). Bounded by the 5,000-entry cap. If a profile shows it, apply a frame's ops to one copy instead of one copy per op: ten lines in `apply.ts:301-305`. Do not replace the store.
- **Every follower scanning Claude's sessions folder each second.** A few small files per scan. Fold it into one scanner only if `make measure` shows idle CPU above budget with several sessions followed.
- **One thread per git read, per build, per takeover.** Each is bounded by one per entry.
- **Two blocking threads per socket.** Clients are windows and tabs; there will be a handful.
- **Splitting `Shell.tsx`, `Strip.tsx` and `Screens.tsx` by screen.** Move out only the three pieces other files import from them (the settings model, the follow policy, the commands). The rest is one file per screen for its own sake.
- **The module cycles in the core.** Harmless inside one crate. Fix `watch → export` by moving the secret patterns to a shared module if the file is being touched anyway.
- **The key table's edges.** One fix is worth making: tell the clash check about the native `Cmd+N` (`menu.rs:141`). The rest works.

---

## 10. What I did not read

**Read in full by me:** `crates/core/src/protocol/hub.rs`, `protocol/requests.rs`, `follow/follower.rs`, `state/mod.rs`, `state/keyed.rs`, `crates/serve/src/lib.rs`, `crates/serve/src/routes.rs`, `docs/SPEC.md` sections 4 to 9 and 15, `CLAUDE.md`.

**Read in part by me:** `store/archive.rs` (the recorder, `poll`, `resume`, `note`, the sweep, `delete_session`), `store/index.rs` (the indexer's struct, `feed`, the staleness test), `store/db.rs:105-150`, `follow/locator.rs` (`poll`, `candidates`, the scans), `follow/status.rs` (`read`, `live_sessions`, `pid_alive`), `protocol/frames.rs` (version, `Hello`, `Subscribe`, `Welcome`, `req()`), `watch/mod.rs`, `panes.rs:385-414`, `serve/webhook.rs:20-70`, `deny.toml`, `Makefile:1-14`, the `apply` bodies of the `cost`, `context`, `todos`, `questions`, `errors` and `files` slices.

**Checks I made on the sub-readers' claims:** `store/slices.ts:84-121`, `transport/ws.ts:139-168`, every `key=` in `layout/Board.tsx` and `shell/PaneFrame.tsx`, `Board.tsx:362-404`, `store/apply.ts:56-62` and `:290-310`, `store/types.ts:228-250`, `layout/tree.ts:6-23`, `shell/context.ts`, `userPanes/index.tsx:560-580`, `db.rs` migrations, `index.rs:303-320`, `archive.rs:895-915`. All held.

**Not read by anyone:**
- `docs/DECISIONS.md`, `docs/FEATURES.md`, `docs/SECURITY.md`, `docs/PROTOCOL.md`, `docs/SCHEMA.md`, `docs/plans/*`, `docs/archive/*`, `TODO.md`. Some of what this report calls a problem may be a recorded decision; I did not check.
- The adapter (`adapter/`), the watchers' rule tables, `export/`, `store/search.rs`, `protocol/notify.rs`, `project.rs`, `diag.rs`, `footprint.rs`, `hook_setup.rs`.
- `crates/cli/src` except by grep; `app/src-tauri/src` except `shell.rs:117-145` and greps of `lib.rs` and `menu.rs`.
- Every individual pane except excerpts of `page` and `messages`; `Home.tsx`, `Search.tsx`, `Help.tsx`, `DayView.tsx`; most bodies in `Screens.tsx` and `Strip.tsx` (outlines only); `PaneMenu.tsx`; `sdk/pane-sdk/src/index.ts` beyond greps; `docs/USER_PANES.md` beyond excerpts.
- Test bodies: only headers and helpers of `crates/core/tests/hub.rs`, `crates/serve/tests/server.rs`, `crates/cli/tests/cli.rs`; no board test.
- CI workflows were read by the store sub-reader only.

**Not done:** no build, no test run, no measurement, no `cargo tree`. Every worst case in section 3 is what the code permits, not what was observed. Whether replies that carry a `req` reach only the asking client was not checked for every frame type.
