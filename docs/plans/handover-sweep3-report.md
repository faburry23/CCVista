# The third sweep, 2026-12-22 (read-only agent; nothing was run or proved)

Kept from the session of 2026-12-22 for the owner to triage (never a status).


Nothing was changed, built or run. No real log, archive or credentials file was opened.
Everything below is from reading; nothing was proved with a test.

**Overall:** no serious security hole found in these four areas. The Origin check, the
token, the export route, the pane-file route's path checks, the capability file and the
two asked-first writes under `~/.claude` hold up as read. There are 15 findings: one
medium (a pane can flood the server), then small misreads and edge cases. Findings 9,
10, 11 and 14 depend on a log shape or a size I could not confirm without a real log:
they are marked as guesses.

## Findings, most serious first

### 1. A user pane with no permissions can flood the board and the server (medium)
- `app/src/userPanes/index.tsx:198-202`: every `history` message becomes a request,
  with no limit and no check of `turn`:
  `case "history": void propsRef.current.requestHistory(Number(m.turn)).then((events) => reply(m.req, events));`
- `app/src/transport/history.ts`: each request adds a frame listener and a 10 s timer
  and sends a `history` frame.
- `crates/core/src/protocol/hub.rs:446-468`: for a turn no longer kept in memory, each
  frame starts an OS thread that reads the log again
  (`std::thread::Builder::new().name("ccboard-history".into()).spawn(read)`).
  `history_plan` (`hub.rs:1487-1493`) and `Follower::reread_plan`
  (`follow/follower.rs:400-416`) give a plan for every such frame; nothing joins two
  requests for the same turn. For a turn still kept, each frame queues a full copy of
  the turn's events to the client (`hub.rs:1495-1502`).
- Input: a pane that posts `{ccboard:1,type:"history",req:n,turn:1}` in a loop (a bug in
  the pane is enough). Result: one thread and one log read per message in the app's
  process, or the client dropped as "too far behind" (close 1013) again and again.
- Same lack of a limit: `settings.set` (`index.tsx:240-264`: a store update and a
  `settings_put` frame of up to 64 KB per message), `hello` (each one answered with a
  full `init`: every kept event and slice, `index.tsx:165-168`), `copy` (a toast each).
- With `permissions.query` accepted there is a second effect, certain by reading:
  `crates/serve/src/routes.rs:302-307` handles one client's frames on one thread, in
  order, and `hub.rs:410-424` runs the pane's SQL inside that call
  (`pane_answer(...)`, up to `TIME_LIMIT` = 5 s each, `store/query.rs:17`). N slow
  queries hold every other frame of that window (subscribe, history, settings, shell)
  for N × 5 s. Meanwhile the socket task waits in `inbox.send(...).await`
  (`routes.rs:328`) once 64 frames are queued and stops forwarding server frames too.
- How sure: certain that no limit exists and that each frame costs a thread or a copy;
  how badly it hurts is likely (not run).
- Smallest fix: in the bridge, a cap per frame on open `history` and `query` requests
  (for example 4 each; more are answered at once with an error) and on `settings.set`
  per second; in the hub, run `pane_answer` on its own thread as `history` does.

### 2. A successful command whose output starts with "Exit code N" gets that exit code and loses its first line (low)
- `crates/core/src/adapter/claude/result.rs:132`:
  `let (exit_code, mut content) = split_exit_code(&output);` runs for every result,
  also when `is_error` is false.
- Input: `echo "Exit code 3"` (or a script that prints such a line first), result with
  `is_error: false`. Result: `exit_code: Some(3)`, and the first line removed from
  `content`. LOG_FORMAT §5: the prefix appears "only ... on errors".
- Also: "Exit code 99999999999" does not fit `i32`, so the code is `None` but the prefix
  is still stripped (`result.rs:196-198`).
- How sure: certain by reading.
- Smallest fix: call `split_exit_code` only when `is_error` is true; otherwise
  `(None, output)`.

### 3. ⌘W on `main` while another window is on screen closes it for good until the next start (low)
- `app/src-tauri/src/lib.rs:134-140`: with another board window visible, the close is
  not prevented, so `main` is destroyed.
- `app/src-tauri/src/windows.rs:23-28` and `:127-128`: `next_label` gives only `wN`
  (`(2..).map(|n| format!("w{n}"))`), so ⌘N then opens `w3`, `w4`… with the `default`
  layout; `main`'s own layout (`last`) cannot be reached again in that run.
- `windows.rs:167-175`: `labels_to_save` leaves `main` out because every start opens
  it: quit with only `w2` on screen, and the next start opens `main` and `w2`, one
  window more than at quit.
- How sure: certain by reading. Close to issue 16 but not the same case (that one is a
  hidden window; here it is destroyed).
- Smallest fix: `next_label` returns `main` when no window has that label.

### 4. A `history` answer that comes after a pane's frame was remade goes to the new frame under the old number (low)
- `index.tsx:199-201`: `.then((events) => reply(m.req, events))`, and `reply` posts to
  whatever `frame.current` is by then (`index.tsx:125-128`). `reload()`
  (`index.tsx:367-375`) clears only `asked` (the queries); a `history` request has no
  such record. An active pane hidden and shown again gets a new frame the same way.
- The new frame's SDK numbers its requests from 1 again
  (`sdk/pane-sdk/src/index.ts:161`), so the old answer can settle the new page's own
  request of the same number with another turn's events (`index.ts:253-259`).
- Input: `ccboard pane dev`, a save within 10 s of a `history` request (the reload),
  and the new page asking something at once.
- How sure: certain by reading; not run.
- Smallest fix: remember the frame's `key` (and the frame element) when the request is
  made, and drop the answer when it is no longer the same.

### 5. A prompt the user typed that starts with one of Claude Code's tags is not a prompt (low)
- `crates/core/src/adapter/claude/user.rs:107-154`: `classify_text` decides by the
  text's first characters only (`<bash-input>`, `<bash-stdout>`, `<command-name>`,
  `<local-command-stdout>`, `<local-command-caveat>`, `<task-notification>`,
  `[Request interrupted by user`), and `split_reminders` (`user.rs:175`) by
  `<system-reminder>`. LOG_FORMAT §4 and §10 name three marks (`isMeta`,
  `origin.kind`, the tag prefix); the adapter reads two, never `origin`.
- Input: the owner types or pastes `<task-notification> lines look wrong in the pane`,
  or a prompt starting with `<local-command-caveat>`. Result: a notice (or nothing at
  all for the caveat), no `UserPrompt`, no new turn: that turn's work is counted in the
  turn before it.
- How sure: certain by reading; rare, but this project's own sessions talk about these
  tags.
- Smallest fix: when the line says `origin.kind == "human"`, it is a prompt whatever it
  starts with; a line without `origin` (an SDK prompt, `adapter.rs`
  `sdk_prompt_without_origin_is_a_prompt`) stays as today. To settle first with the
  opt-in `real_logs` test (counts only): whether slash-command lines carry `human` too.

### 6. Three pane messages the bridge leaves without an answer (low; the pane's promise hangs for ever)
- `index.tsx:232-238`, `settings.get` with the key `"constructor"`, `"toString"` or
  `"hasOwnProperty"`: `all[m.key]` is `Object.prototype`'s function, and
  `postMessage` cannot clone a function: it throws inside the listener, no `reply`.
- `index.tsx:245-251`, `settings.set` with a value `JSON.stringify` refuses (a BigInt, a
  cycle): it throws before the reply. A `Map`, a `Date` or `undefined` is "saved"
  (`reply(m.req, true)`) but the server stores `{}`, a string or nothing, while the
  store keeps the original until the next load.
- `index.tsx:226-229`, `query` with `limit` of 2^64 or more (for example `1e300`):
  `Math.floor(m.limit)` is sent as `1e+300`, the server's `limit: Option<usize>`
  (`protocol/frames.rs:262-276`) cannot read it, the whole frame is dropped and
  `asked.current` keeps the entry. The check just above covers only `req`.
- `sdk/pane-sdk/src/index.ts:164-169`: `ask` has no timeout, so each of these (and a
  `query` sent while the board is disconnected) is a promise that never settles and a
  `waiting` entry that stays.
- How sure: certain by reading (the clone failure is standard browser behaviour; not
  run).
- Smallest fix: wrap the handler's body in `try/catch` that replies with the error;
  read a setting with `Object.hasOwn(all, key)`; clamp `limit` to a safe integer (the
  server caps it at 1,000 anyway); in the SDK, reject after a wait (30 s).

### 7. A string or list `toolUseResult` is kept whole in every result (low; memory)
- `result.rs:177-179`:
  `Some(v @ (Value::String(_) | Value::Array(_))) => { Map::from_iter([(RAW_DATA_KEY.to_string(), v.clone())]) }`
- `DATA_KEYS` exists because "the rest ... can be megabytes and is dropped"
  (`result.rs:10-11`), but a list is kept whole. LOG_FORMAT §5 says `toolUseResult` "can
  be a dict, a list, or a string". If a tool's list holds an image block (a screenshot
  from an MCP tool), its base64 text rides in `ToolResult.data.value` through the event
  buffers, the frames and the board's store.
- I found no reader: `RAW_DATA_KEY` is used only in `result.rs`, and a grep for
  `"value"` in `crates/core/src/{state,export,store,watch,protocol}` and for
  `data…value` in the board's panes, store and lib gave nothing. It is kept on purpose,
  though: `adapter.rs` `bash_results` asserts "a string toolUseResult is kept".
- How sure: certain that it is kept whole; likely unread (grep only); that real lists
  hold images is a guess.
- Smallest fix: keep a string up to a few hundred characters (`clip`), and of a list
  only its `text` blocks, clipped the same way.

### 8. A pane whose `entry` is not `.html`, or that uses `.wasm`, installs and then shows nothing (low)
- `crates/serve/src/routes.rs:117-130`: `mime` knows html, js, mjs, css, json,
  webmanifest, svg, png, woff2, woff, ico; anything else is
  `application/octet-stream`, and `routes.rs:178-181` adds `nosniff`.
- `crates/core/src/panes.rs:180`: `read_manifest` accepts any file as `entry`. With
  `"entry": "index.htm"` the frame gets an octet-stream it will not draw. `.wasm` needs
  `application/wasm` for `instantiateStreaming`. USER_PANES.md says "any other files:
  scripts, styles, images": `.jpg`, `.gif`, `.webp` are also octet-stream (browsers
  usually still draw those; not checked).
- How sure: certain about the table; the browser's side is likely.
- Smallest fix: add htm, jpg/jpeg, gif, webp, wasm, txt, map to `mime`; or refuse an
  `entry` that does not end in `.html` in `read_manifest`.

### 9. Text beside a `tool_result` in one user line is dropped without a count (low; a guess that Claude Code writes it)
- `user.rs:28-33`: `if blocks.iter().any(|b| block_type(b) == Some("tool_result")) { ... return results.flat_map(|b| self.result(b, d)).collect(); }`
- A `text` block in the same list (for example "[Request interrupted by user for tool
  use]" written with the refused call's result) is in `USER_BLOCKS`, so it is not
  counted as drift either: no `interrupt` notice, nothing in the errors pane's count.
  LOG_FORMAT §11's row for this line names only the result's keys.
- How sure: certain about the code; whether real logs put text and a result in one line
  is not known to me (the fixture `interrupted.jsonl` has them apart).
- Smallest fix: `self.skipped.add("text-with-result")` when it happens, so the opt-in
  `real_logs` test says whether it exists; then pass that text through `classify`.

### 10. A text line with `stop_reason: null` counts as the final answer (low; a guess on how often)
- `crates/core/src/adapter/claude/assistant.rs:21`:
  `let is_final = message.get("stop_reason").and_then(Value::as_str) != Some("tool_use");`
- LOG_FORMAT §3 lists `null` as a value, and the same function says "a line written
  before its message ended has none" (`assistant.rs:51-52`) and for that reason asks for
  `end_turn` or `stop_sequence` before forgetting calls. `is_final` does not: a text
  block logged before its message ended is `final: true`. `final` sets the follower's
  `answered` (`follow/follower.rs:473`), feeds the claims watcher (`watch/claims.rs:255`)
  and the index's answers (`store/index.rs:109`).
- The fixtures do not settle it: their two `null` lines (`server_tools.jsonl`) hold a
  `server_tool_use` and its result, no text.
- How sure: certain about the code; whether real text lines carry `null`, and whether
  a real answer ever does, is not known.
- Fix, only after a count: the opt-in `real_logs` test prints how many text lines have
  `stop_reason` null and how many of them are a turn's last text. If none is a last
  text, `is_final` becomes true only for `end_turn` and `stop_sequence` (and an API
  error line, as today). Changing it without that count could lose "finished" for real
  answers.

### 11. Usage is counted on every line of a message when `apiBlockIndex` is absent (low; a guess)
- `assistant.rs:121-122`: `matches!(d.get("apiBlockIndex"), None | Some(Value::Null)) || ... == Some(0)`.
- A log whose split messages carry no `apiBlockIndex` (an older Claude Code, an imported
  archive) gives one `Usage` per block line: token totals 2 to 10 times too high. The
  context gauge (the last usage) and the cost (from `cost-state`) are not affected.
- How sure: certain about the code; that such logs exist is a guess.
- Smallest fix: remember the last `message.id` that produced a `Usage` and skip a line
  with the same id.

### 12. A background task's output path is cut at the first ".output" in the line (low)
- `crates/core/src/adapter/claude/background.rs:123-125`:
  `let end = line.find(".output")? + ".output".len();`
- Input: "Output is being written to: /tmp/my.outputs/bg1.output". Result:
  `/tmp/my.output`, which passes the `.output` rule and is tailed as a file that does
  not exist: the tasks pane shows no output.
- How sure: certain by reading.
- Smallest fix: of the ".output" places in the line, take the first that is followed by
  the end of the line, a space or ". ", not simply the first.

### 13. The board says "copied" whether or not the clipboard took the text (low)
- `app/src/main.tsx:37`: `copy: (text) => void navigator.clipboard?.writeText(text),`
  and `app/src/layout/Board.tsx:216-219`: `api.copy(text); notify(copied(text));`
  (`lib/notice.ts:31-33`: "copied N lines").
- A refused write (the window not focused, no user action, as when a user pane calls
  `copy` by itself) still shows the toast.
- How sure: certain by reading. Outside the four areas except through the bridge.
- Smallest fix: `copy` returns the promise; toast on success, "not copied" on failure.

### 14. The task tools' to-do list grows without a bound, and the hook's quick read builds one pattern from every call id (low; a guess on sizes)
- `crates/core/src/adapter/claude/todo.rs:22-24` and `:109-120`: `Tasks.items` drops an
  item only on `status: "deleted"`; every `TodoUpdate` clones and sorts the whole list,
  so the events of a session with n task calls hold about n² items in all.
- `todo.rs:237-248`: `Regex::new(&quoted.join("|"))` over every to-do call id of the
  log; `if let Ok(results) = ...` drops a pattern too large to compile without a word,
  and then no `TaskCreate` or `TaskUpdate` result is fed: the carried-over list is
  missing or stale.
- How sure: certain about the code; whether a real session reaches the pattern's size
  limit (some thousands of calls) is a guess.
- Smallest fix: collect the ids in a `HashSet` and find result lines by one fixed
  pattern on `"tool_use_id"`; log when a pattern fails to compile.

### 15. Hardening, not a defect today: a pane's page opened by itself runs outside the sandbox
- `crates/core/src/panes.rs:324-335`: the policy has `frame-ancestors 'self'` but no
  `sandbox` directive; the sandbox is only the iframe's attribute
  (`app/src/userPanes/index.tsx:422`). `http://127.0.0.1:<port>/panes/<id>/index.html`
  opened as a tab (typed, or from a link in another page) runs the pane's script in the
  board's own origin.
- Today that script finds nothing: the token is in `sessionStorage`, which is per tab,
  `/ws` and `/api/export` need the token, and a service worker from `/panes/<id>/`
  cannot cover `/`. It becomes a hole the day anything is kept per origin
  (`localStorage`, a cookie).
- How sure: certain about the header; the consequences are standard browser behaviour,
  not run.
- Smallest fix: add `sandbox allow-scripts` to the policy string in `panes::csp`.

## Looked for and not found
- **Tauri:** the board's windows load a remote address and the capability
  (`capabilities/default.json`: `windows: ["main","w*"]`, `core:default`, no `remote`)
  gives a page no IPC. `shell` frames are checked in `protocol/requests.rs:379-472`
  (schemes, the page id, `rules.toml` only). Menu hashes are fixed strings, quoted with
  `json!`. Writes under `~/.claude`: only `hook_menu.rs` and `todo_menu.rs`, both after
  a dialog, both read again after the yes, both through `write_atomic_synced` (a
  temporary file beside the target, then a rename), so a quit during the write leaves
  the old file whole (at worst a `.settings.json.<pid>.tmp` beside it). The quit path
  waits 2 s at most.
- **serve:** `origin_ok` refuses `Origin: null` (a sandboxed pane) and any other host;
  the token compare is constant-time; `/api/export/<id>` refuses separators, a colon, a
  leading dot and `..`, and reads only `archive/<id>.jsonl`; `/panes/<id>/<path>`
  refuses hidden parts, `..`, an absolute path and the install record, and
  canonicalizes before `starts_with(root)`. The policy header cannot fail to be set for
  an installed pane (`good_origin` allows only ASCII letters, digits, `.`, `-`, `:`).
  On macOS `/panes/<id>/CCBOARD-INSTALL.JSON` is served (the check is case-sensitive):
  it holds only the accepted permissions, so no harm.
- **Adapter:** no slice at a byte that could be inside a character (every index comes
  from `find`, an ASCII prefix, or `str::get`), no `unwrap` on input, no index without
  a length check (`time.rs:7` checks 19 bytes first); `catch_unwind` covers the rest.
- **Bridge:** a session switch and a replay started again both come with
  `switched: true` (`hub.rs:2030`, `:521-528`), so the pane gets a new `init`; a
  reconnect to the same session keeps the pane's events in step by `seq`.

## What was read
- **Fully:** `app/src-tauri/src/lib.rs`, `shell.rs`, `windows.rs`, `tray.rs`, `menu.rs`,
  `todo_menu.rs`, `main.rs`, `tauri.conf.json`, `tauri.sidecar.json`,
  `capabilities/default.json`, `Info.plist`; `sdk/pane-sdk/src/index.ts`,
  `sdk/pane-sdk/test/fake.ts`; `app/src/userPanes/index.tsx`; `docs/USER_PANES.md`;
  `docs/SECURITY.md`; `docs/plans/issues.md`; `docs/plans/handover-tests-report.md`;
  every file of `crates/core/src/adapter/claude/` and `crates/core/src/adapter/mod.rs`;
  `crates/serve/src/lib.rs`, `routes.rs`, `access.rs`, `tailscale.rs`, `webhook.rs`;
  `crates/core/src/panes.rs`; `app/src/transport/history.ts`.
- **In part:** `app/src-tauri/src/hook_menu.rs` (lines 1 to 400; its remaining tests
  not); `docs/LOG_FORMAT.md` (lines 76 to 431; lines 1 to 75 by grep only);
  `crates/core/tests/adapter.rs` (test names and four tests) and `adapter_part3.rs`
  (test names and the usage test); `app/src/userPanes/userPanes.test.tsx` and the SDK's
  three test files (test names only); `crates/core/src/protocol/requests.rs` (the
  `shell` and pane-query parts), `hub.rs` (the query, history and `switched` parts),
  `hook_setup.rs` (`command_for`, `parse`, `remove`, `set_todo_tools`),
  `store/archive.rs` (`write_replacing`), `follow/follower.rs` (the reread and its
  plan), `store/query.rs` (the limits), `app/src/store/apply.ts` (the `session` case),
  `app/src/lib/links.ts`, `app/src/lib/notice.ts` (`copied`),
  `app/src/panes/registry.ts`, `app/src/shell/PaneFrame.tsx` (`modeFor`).
- **Not at all:** `crates/serve/tests/`, `app/src-tauri/build.rs`, the SDK's
  `test/tutorial/` files, the example panes, `crates/cli` (so how `--tailscale` starts
  and watches the proxy was not read).
