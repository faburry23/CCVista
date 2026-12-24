# Protocol

The board and the core talk through JSON frames over one WebSocket to the local server.
This is true in the desktop app and in a browser tab. Events inside frames are described
in [the event model](SPEC.md#appendix-a--events).

## Connecting

1. The client connects to `ws://127.0.0.1:<port>/ws` and sends
   `{"type":"hello","v":1,"token":"<token>","client":"board"}`.
2. The server answers
   `{"type":"welcome","v":1,"server":{"version":"<version>","pid":4242,"started":"2026-12-03T10:00:00.000Z"}}`, or closes
   the connection with code 4403 when the token is wrong, 4426 when the token is right
   and `v` is not the server's protocol version (the reason says which it speaks), or
   4408 when no `hello` came within 10 s (the board then reconnects as after any other
   drop; after 4403 and 4426 it does not).
   `v` is the protocol version, 1 today, the same number in `hello` and `welcome`. It is
   raised when a frame changes so that the other side of an older build would misread
   it. Each side checks the other's: the server serves only a `hello` with its own
   version, and the board, at a `welcome` with another (an older server, which does not
   check), applies no frame, closes, and says "this page is from another version of
   ccvista: reload". The desktop app bundles both sides; the case is a browser tab left
   open across an update of `ccvista serve`.
3. The client sends `{"type":"subscribe","sub":"main","project":null,"history":"all"}`.
   `project: null` means the session the locator picks for the server's folder; a path
   means that project; `"any": true` means the newest live session anywhere.
4. The server sends `session` (which session), then `snapshot` frames (history in chunks
   of about 1 MB of events, `more: true` until the last; an event larger than that goes
   alone in a larger chunk), then every slice, the drift counts (`skipped`) and the
   recorder's state, then live `events`, `state` and `status` frames as things happen.
5. The client sends `select` when the user clicks; the server broadcasts it to every other
   client on that session.
6. The client sends `ping` every 20 s; the server closes a connection that is silent for
   60 s, after an `error` with code `silent`. The client reconnects with backoff (1, 2, 4,
   8, 15 s) and shows "last update N s ago".
7. When the server's ticks keep failing (5 in a row) it sends every client an `error`
   with code `tick_failing` and closes; until a tick succeeds, new sockets are closed
   (1013) after `hello` with no `welcome`. The client reconnects with the same backoff.

## Rules

- Unknown frame types and unknown fields are ignored by both sides; the board also
  ignores a slice or a delta `op` it does not know, with one warning each.
- Every frame carries `sub` when it belongs to a subscription.
- Events on the wire carry a `kind` field equal to the event's variant name. A variant's
  own kind is written `<variant>_kind`: `notice_kind`, `context_kind`, `background_kind`,
  `finding_kind` (PLAN Appendix A lists their values).
- A `state` frame carries `snapshot` (the whole slice), `delta` (one change) or
  `deltas` (a slice's changes of one tick, in order: one frame per slice per tick, so a
  burst never floods a client's queue). A change is
  `{"op": "upsert", "key": "<entry key>", "value": {...}}`, `{"op": "remove", "key": "..."}`
  or `{"op": "set", "value": {...}}` (the whole slice replaced). The `cost` slice sends
  no `set`: an API message sends an `upsert` keyed by its turn number (that turn's entry
  of `per_turn`) and an `upsert` keyed `totals` (every other field of the slice); any
  other change sends `totals` alone. The key is a call id
  (`calls`, `diffs`, `tests`, `web`), a path (`files`), a turn number (`turns`,
  `timing`, `cost`'s turns), a background task's `task_id` (`background`; a background agent's is its call id), or (`findings`, `errors`) the
  entry's number in the session, depending on the slice.
- `git` lists at most 1,000 uncommitted files in `dirty` (past that, those Claude changed
  first) and counts them all in `dirty_count`.
- The capped list slices (`calls`, `diffs`, `findings`, `errors`) keep the newest 5,000
  entries. `errors` is `{"entries": [{"id", "kind", "turn", "seq", "title", "detail",
  "call_id"}], "dropped", "drift", "rules"}`: a new entry is an `upsert` keyed by its `id`;
  a change of `drift` or `rules` is a `set` of the whole slice. It has no counts: the board
  counts the entries it holds. Their snapshot
  carries `dropped`, the number of entries dropped since the session started, and a
  `remove` delta from them carries the new total: `{"op": "remove", "key": "...",
  "dropped": 3}`. The board shows "N older entries not shown" when it is above 0.
- In the tables below a field written `name?` may be left out. A client's frame then
  takes the default its row gives in brackets (none, false or empty when it gives none);
  any other field of a client's frame is required, and a frame without it is not read
  (no reply). The server leaves a `name?` field out when it has no value; a server field
  without `?` is always sent, `null` when the row says it can be.
- The frame types are defined in `crates/core/src/protocol/frames.rs`; a test checks
  that the tables below name every one of them.

## Client to server

| type | fields | meaning |
|---|---|---|
| `hello` | `v: 1`, `token`, `client: "board"\|"cli"\|"test"` | first frame; wrong token closes with 4403; then a `v` that is not the server's protocol version, or none, closes with 4426 (`client` is not checked: a frame without it is taken as well) |
| `subscribe` | `sub`, `project?: string\|null`, `session?: string`, `any?: bool`, `history?: "all"\|"tail"\|number` ("all") | follow a session |
| `unsubscribe` | `sub` | |
| `select` | `sub`, `turn`, `call?`, `file?`, `seq?` (the clicked entry's log line), `src?` (the pane) | the user selected something |
| `history` | `sub`, `turn` | events of one turn no longer in the client's window. An answer read for a session the subscription has left by the time it is ready is not sent (the answer names no session) |
| `state_get` | `sub`, `slice` | full snapshot of one slice |
| `notes_get` | `sub` | |
| `notes_set` | `sub`, `session`, `text?`, `req?` | `session` is the one the notes were typed for: unless `sub` follows it, the reply is `error` `wrong_session` and nothing is saved; with `req` it is answered once whatever happens ("Request ids" below) |
| `marks_get` / `marks_set` | `sub`; `marks_set` also `session`, `turns?: number[]` (none), `marks?: [{turn, line?, label?}]` (replaces every bookmark when given), `req?` | bookmarks; `session` is the one the bookmarks were made in: unless `sub` follows it, the reply is `error` `wrong_session` and nothing is saved; with `req`, `marks_set` is answered once whatever happens ("Request ids" below) |
| `layouts_list` / `layout_get` / `layout_put` / `layout_delete` | `layouts_list` none; the other three `name`; `layout_put` also `tree?`; `layout_put` and `layout_delete` also `req?` ("Request ids" below) | `layout_put` without `tree` saves none (`null`). `tree` is stored and returned as given; the server does not read it. Leaves carry `id` (SPEC 9.3) since 2026-12-23; a client that does not know it ignores it |
| `settings_get` / `settings_put` | `values?`; `settings_put` also `req?` ("Request ids" below) | includes changed keys; a `rules.<name>.…` key whose name is no built-in rule is refused with `error` `unknown_rule` (owner's note 7), a user pane's settings over 64 KB with `too_big` |
| `sessions` | `query?`, `day?`, `req?` | archived sessions |
| `spend` | | the local day's and week's (from Monday) spend in US dollars, summed from the index's turns (phase 9.10c); the answer is `spend` |
| `sessions_delete` | `ids: string[]`, `notes?: bool` (false), `query?`, `day?`, `req?` | delete archived sessions (owner's note 16): each one's log, meta, lock, keep marker, folder, diffs and index rows, and with `notes` its notes and bookmarks; an `error` per id refused (`bad_frame` not a session id, `session_running` followed by a board, running or being recorded, `delete_failed` its index rows could not be removed, or a file of it stayed: the message names the file, the session stays listed with its meta and keep marker), then `sessions` for `query` and `day`. In a guest, while another CCVista owns the data folder (`owner.lock`, SPEC 3.7), nothing is deleted: one `error` with code `not_owner` ("another CCVista owns this data folder: delete it there"), with the `req` |
| `sessions_keep` | `ids: string[]`, `keep: bool`, `query?`, `day?`, `req?` | keep archived sessions from the retention (the `<id>.keep` marker), or no longer; the answer is `sessions` for `query` and `day` |
| `sessions_keep_project` | `project`, `keep: bool`, `query?`, `day?`, `req?` | keep a folder's archived sessions from the retention (the setting `archive.keep_projects`), or no longer; the answer is `sessions` for `query` and `day` |
| `search` | `query?` (""), `kind?`, `limit?` (50; 500 at most) | full-text search; `kind`: `prompts`, `commands`, `files`, `answers` or `notes`; an empty `query` with a `kind` lists that kind's newest entries |
| `days` | `since?` (366) | the day view: per local day, sessions, turns, cost, working and waiting time, test turns (phase 9.3c) |
| `approvals` | `sub`, `days?` (30) | the commands approved by hand and their allow rules (phase 9.3b) |
| `project_files` | `sub` | the files of the session's project folder (files pane) |
| `file_read` | `sub`, `path` | one project file's text, inside the project folder only (files pane) |
| `file_change` | `sub`, `session`, `call_id`, `path` | one change from an archived session (a history row's diff) |
| `file_diff` | `sub`, `path`, `scope`, `turn?`, `req?` | the file's diff in the subscription's session over one turn (`scope: "turn"` with `turn`) or the whole session (`"session"`: before the first change to after the last), written to `<app dir>/diffs/<session>-<path with / as _>-turn<N>.diff` or `…-session.diff` (owner's note 11; one file per scope, changes.md B17); the answer is `file_diff`, or `error` `no_such_file` when that turn or session did not change the file, `bad_frame` for another scope |
| `file_history` | `sub`, `path`, `limit?` (50; 500 at most) | other sessions that changed a file (history pane) |
| `stats` | `since?`, `project?` | |
| `panes` | | the installed user panes (step 8.1) |
| `query` | `pane`, `req?` (0), `sql`, `params?`, `limit?` (50; 1,000 at most) | read-only SQL for a user pane installed with the database accepted; `req` is the board's own number for the question (one counter per board), not the number the pane's frame chose |
| `export` | `session`, `format`, `redact?: bool` (true), `full?: bool` (false), `turn?` (one turn only), `req?` | `format`: `md`, `html`, `json` or `review`; the answer is `export`; `req` is a request id that comes back on the answer and on an `error` for it |
| `replay` | `sub?` ("main"), `session`, `speed?: number` (0 = at once, the default), `paused?: bool`, `req?` | point the subscription at an archived session, played back at that speed; with `paused: true` it starts paused at its first turn's prompt (issue 2), the rest to come on a resume, a step or a seek |
| `replay_pause` | `sub`, `paused?: bool` (false: resume) | pause or resume a replay (the space key) |
| `replay_speed` | `sub`, `speed` | a replay's speed from now on, from where it is (owner's note 15) |
| `replay_seek` | `sub`, `to` | move a replay forward at once: `to` is `"end"` or `{"turn": N}` (to that turn's prompt); a turn already reached changes nothing; a paused replay stays paused; the answer is `replay_state` |
| `replay_step` | `sub` | move a replay to the next turn's prompt (`replay_seek` to the turn after the current one) |
| `task_output` | `sub`, `task_id` | the last 40 lines of a background task's output (from the last 256 KB of the file its log line named, or the archive's copy) |
| `system_on` / `system_off` | `sub` | system samples, once a second; they go to every subscription of that client, whichever `sub` asked |
| `shell` | `action: "open_url"\|"save"\|"page"\|"new_window"\|"open_path"`, `args?` | native actions through the Shell trait (`page`: a web page pane's webview, step 4.3, its `id` `<window>/<page>` (`main/p1`, `w2/p1`; owner's note 10); `new_window {session?}`: the app opens another window on the board, on that session when given, owner's note 10; other hosts do nothing; `open_path {path}`: `rules.toml` of CCVista's own folder in the system's app for it, owner's note 7, refused for any other path, issue 25); `pong` when done, `error` `bad_shell` when refused |
| `ping` | | every 20 s |
| `log` | `what`, `data?` (ids, counts, yes/no) | a line for the debug log from the board (why it followed, asked, let go; owner's note 20); kept short and plain by the hub, no reply |
| `webhook_test` | `url` | Settings → Send a test (owner's note 31): the server posts `{"event":"test","session":"","turn":0,"state":"test","kind":null}` to `url` (5 s at most) and answers `webhook_test`; a host without network code answers that it has none |
| `rules` | | the risk rules for Settings → Advanced (owner's note 7); the answer is `rules` |
| `rules_init` | `req?` | create `<app dir>/rules.toml` from a template (every built-in rule named, as comments; two examples, commented out) when there is none, never over one; the answer is `rules` |

## Server to client

| type | fields | meaning |
|---|---|---|
| `welcome` | `v: 1`, `server{version, pid, started}` | `v` is the server's protocol version: the board stops at one that is not its own (Connecting, 2) |
| `session` | `sub`, `session{id, path, cwd, project, title, started}`, `meta`, `switched: bool` | after `switched: true` the board resets its panes; `project` is the session's working folder, as `cwd` |
| `none` | `sub`, `project` (null when none was asked for), `recent: string[]` | no session yet |
| `snapshot` | `sub`, `events[]`, `more: bool`, `tail_seq`, `before?` | history in chunks: with `history: "all"` the newest 2,000 events (`FIRST_PAGE`, 9.7b); the last chunk's `before` counts the older events left out (0 when none), which `history` brings back turn by turn |
| `events` | `sub`, `events[]`, `replay: bool`, `history: bool`, `more?: bool`, `turn?` | a `history` answer comes in chunks of about 1 MB of events (an event larger than that alone); every chunk but the last says `more: true`; every chunk, an empty answer included, names the `turn` it answers |
| `state` | `sub`, `slice`, `snapshot?`, `delta?`, `deltas?` | derived state |
| `status` | `sub`, `state`, `detail` (null when none), `since` (null when unknown), `doing` | on change and every 5 s |
| `select` | `sub`, `turn`, `call`, `file`, `seq`, `src` (each null when the selection has none), `origin` | from another client |
| `recorder` | `sub`, `on: bool`, `stopped?: string` | whether this server records the subscription's session; `stopped` says why not when Recording is on: in a guest, "another CCVista owns this data folder: this one only shows the session and records nothing of it" |
| `system` | `sub`, `sample{cpu_per_core[], mem, swap, load, claude{cpu, rss}}` | |
| `skipped` | `sub`, `counts`, `shapes: {kind: [shape]}` (keys and JSON types, never values; up to three per kind) | drift counters, on change |
| `notes` | `sub`, `text`, `req?` | reply to `notes_get` and `notes_set`, sent to the asking client only; `req` is the `notes_set`'s, when it gave one. No answer when the subscription follows no session or the write failed, unless the `notes_set` gave a `req`: then an `error` with it ("Request ids" below). The board sends a `req` and says "saved" when this frame comes back with it, or with the text it sent (a server that sends no `req` back); at an `error` with it, "not saved:" and the message |
| `marks` | `sub`, `turns: number[]`, `marks: [{turn, line, label}]`, `req?` | reply to `marks_get` and `marks_set`, sent to the asking client only; `req` is the `marks_set`'s, when it gave one. No answer when the subscription follows no session or the write failed, unless the `marks_set` gave a `req`: then an `error` with it ("Request ids" below) |
| `layouts` | `names: string[]`, `req?` | reply to `layouts_list` and `layout_delete`; `req` is the `layout_delete`'s, when it gave one |
| `layout` | `name`, `tree` (null when none), `req?` | reply to `layout_get` and `layout_put`; `req` is the `layout_put`'s, when it gave one |
| `settings` | `values`, `req?` | reply to `settings_get` and `settings_put`, and sent to every other client when one saved settings (without `req`); `req` is the `settings_put`'s, when it gave one |
| `spend` | `day`, `week` | reply to `spend`: today's and this week's spend (an estimate: Claude Code's saved costs per turn) |
| `sessions` | `rows[]`, `total`, `req?` | reply to `sessions` and the three requests that change sessions: each row's `kept` (its keep marker) and `project_kept` (its folder kept); `total` is `{archive_bytes, db_bytes}` |
| `search` | `hits[]` | reply to `search` |
| `days` | `rows: [{day, sessions, turns, cost_usd, working_s, waiting_s, tests_passed, tests_failed}]` | reply to `days`, oldest day first; `day` is the local `YYYY-MM-DD` |
| `approvals` | `sub`, `rows: [{rule, example, count, last}]` | reply to `approvals`, most often first; `last` in seconds since 1970 |
| `replay_state` | `sub`, `speed`, `paused`, `done`, `turn`, `turns_total` | a replay started, paused, resumed, moved to another turn, changed speed or reached its end; `turn` the turns read so far, `turns_total` the session's (from the archive's meta.json; null when unknown) |
| `task_output` | `sub`, `task_id`, `lines[]`, `note` | reply to `task_output` |
| `project_files` | `sub`, `root`, `paths[]`, `truncated` | reply to `project_files` (git's list, else a walk; 20,000 at most) |
| `file` | `sub`, `path`, `content` (null when not shown), `note` | reply to `file_read` (512 KB at most, no binaries) |
| `file_change` | `sub`, `session`, `call_id`, `path`, `files[]`, `note` | reply to `file_change` |
| `file_diff` | `sub`, `path`, `file`, `note`, `req?` | reply to `file_diff`: `file` the `.diff` written (its headers `a/<path>` and `b/<path>`, the path relative to the session's folder), or null and `note` says why (the file could not be rebuilt from the log and the log has no hunk for any change of the scope, no difference, or it could not be written). A file whose text could not be rebuilt gets the changes as the log has them: a first line starting `# `, then per change `# turn N · kind`, its own `---`/`+++` headers and hunks, or `# turn N · kind: the log has no hunks for this change` (issue 12) |
| `file_history` | `sub`, `path`, `rows[]` | reply to `file_history`, newest session first |
| `stats` | `rows[]` | reply to `stats` |
| `panes` | `panes: [{manifest, accepted}]` | reply to `panes` |
| `pane_reload` | `id` | a file of the pane `ccvista pane dev` serves changed: reload it; the board also asks `panes` again, since the file may be `manifest.json` |
| `query` | `pane`, `req`, `result` (`{columns, rows}` or null), `error?` | reply to `query`; refused unless the pane's install accepted the database. Eight pane queries run at once, over every client, and four of one pane id at most: one more is answered at once with `error` "busy: too many queries are running, ask again in a moment" |
| `export` | `session`, `format`, `name`, `content`, `req?` | reply to `export`; `req` is the request's id, when the request gave one |
| `error` | `code`, `message`, `sub?`, `req?` | non-fatal; `req` when the request that caused it gave one ("Request ids" below) |
| `pong` | | |
| `live` | `sessions[{id, cwd, state, since, started, pid, has_log, turns?, cost_usd?, title?}]` (`since`, `started`, `pid` null when unknown) | every Claude Code session running now, newest first (3.2): a live process and no ended mark from the hook newer than its start; `pid` is the process (a `/clear` keeps it, with a new `id`); `cost_usd` only once the log has a `cost-state` line (issue 4: before it the total is unknown, not 0); `has_log`: its log exists (none until a first prompt; never for `claude --resume`'s picker, note 34); on change, and always right after `welcome` (an empty list when none runs, so the board can tell none from not yet; computed on the spot when the hub has not looked yet; note 30); `turns?`, `cost_usd?`, `title?` for a session the hub follows (Home's cards, note 35); the strip shows a tab per session that has a log |
| `webhook_test` | `ok`, `message` | the answer to `webhook_test`, to that client only: `ok` when the address answered 2xx; `message` "sent (STATUS)" (a redirect is not followed: its 3xx is the status), or the error with only the address's scheme and host |
| `rules` | `builtin: [{name, reason, level}]`, `user: [{name, level, notify}]`, `error?`, `path`, `req?` | reply to `rules` and `rules_init`: a built-in rule's `level` is null when its check decides it per command; `user` is the rules file's (`notify` false: marked, never notified); `error` what is wrong with the file; `path` the file's |

## HTTP

- Every request, the WebSocket's upgrade included, must name the server in its one
  `Host`: `127.0.0.1`, `localhost` or `[::1]` with the server's port, or, behind
  `tailscale serve`, this machine's tailnet name (alone or with `:443`). Any other is
  answered 403.
- `GET /` and static files, with `Cache-Control: no-store`.
- `GET /api/health`, without a token.
- `GET /api/export/<id>?format=&redact=&full=&turn=` (`turn`: that turn only), with the
  token in `Authorization: Bearer`.

## Request ids

`replay`, `rules_init`, `file_diff`, `sessions`, `sessions_keep`, `sessions_keep_project`
and `sessions_delete` may carry `req` (any short string
the client chooses). It comes back unchanged on the answer (`rules`, `file_diff`,
`sessions`) and on every `error` the request causes, so a client with several screens
asking can tell whose answer arrived; the server itself does nothing with it. `error`
frames for requests that gave no `req` have none (changes.md B5, 2026-12-11).

The requests that save may carry `req` too: `notes_set`, `marks_set`, `layout_put`,
`layout_delete` and `settings_put` (2026-12-23). One that does is answered exactly once,
to the asking client: its usual answer (`notes`, `marks`, `layout`, `layouts`, `settings`)
with the same `req` when it was saved, or an `error` with it when it was not:

| `code` | when |
|---|---|
| `no_session` | the subscription of a `notes_set` or `marks_set` follows no session |
| `wrong_session` | it follows another session than the request's `session` |
| `unknown_rule`, `too_big` | a `settings_put` was refused (its row above) |
| `write_failed` | the database refused the write: nothing was saved (the reason is in the debug log, not in the message) |
| `read_failed` | it was saved, and the answer could not be read back |
| `no_store` | there is no database |

`sessions_keep_project` with a `req` is answered `write_failed` or `read_failed` the same
way. Without `req` these requests are answered as before: the usual answer without one,
and no answer at all when the subscription follows no session or the write failed (a
board of 0.2.0 sends none and reads no `req`). Adding the field did not change the
protocol version: a side that does not know it ignores it.

The board sends a `req` with `notes_set` and `marks_set` (one counter per page, as for
the others). A server that does not send it back is read as before: "saved" and
"bookmarked" by the answer's content, "not saved: no answer" after 5 s without one.
