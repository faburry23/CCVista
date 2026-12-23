 # The features map

> **Reference, written 2026-12-11 from the code as it is.** One entry per feature: what it
> promises (a pointer into SPEC, DECISIONS or the owner's notes, not a restatement), the code
> that keeps the promise (file and function), the tests that prove it (file and test name),
> what it shares with other features, and what the tests do not reach. Ids (`F-NN`) are
> stable: never renumber; a removed feature keeps its line, marked removed. A commit that
> adds or changes a feature updates its entry (CLAUDE.md, "The documents"). Suggested
> changes live in [plans/changes.md](plans/changes.md), never here.

**How to read an entry.** *Promise* says where the behaviour is specified. *Code* lists the
files and functions by area: core (`crates/core`), serve, cli, app (`app/src-tauri`), board
(`app/src`), sdk. *Tests* name the test and what it asserts, so a model changing the feature
knows which tests must keep passing and which it must extend. *Shares* names the concrete
mechanism (a store field, a frame type, a settings key, a table, an event kind) that another
feature also reads or writes: that is the interconnection. *Not covered* lists promise items
with no test and edge cases the tests do not reach. *Notes* appear only where a change to
the feature would touch code owned by several other features.

**Areas and their reviewers' prefixes** (as the 2026-12-05 trace): ADP adapter and model,
STA state slices, FOL following, watchers and hook, PRO protocol (hub, frames, notify,
requests), STO store, export and diagnostics, SYS server, command line and desktop app, BRD
board frame, PAN panes, user panes and SDK.

## Index

### A. Reading a session (core)
- F-01 Log adapter: a line in, events out, unknown shapes counted
- F-02 Turns, prompts, answers and the session's meta
- F-03 Tool calls paired with results; background tasks; agents
- F-04 The derived state engine: slices, deltas, snapshots, keyed lists
- F-05 Finding the session: locator, pointer files, Claude's live status
- F-06 Tailing a live log: file watching, polling, the wake file, a replaced file
- F-07 The follower: catch-up, batches, history on demand, memory bounds
- F-08 The hook: `ccboard hook`, `ccboard init`, Install hook… from the app

### B. Watching and telling the user (core, serve, app)
- F-09 Risk rules: the built-in table, `rules.toml`, Settings → Advanced
- F-10 Secrets watcher
- F-11 Claims watcher
- F-12 Loops watcher
- F-13 System notifications: approval, question, finished, danger, secret, their switches
- F-14 Idle reminder, background task ended, quiet hours and the summary after
- F-15 The webhook: every event to a URL, Send a test
- F-16 Budget alerts and the spend (9.10)
- F-17 Context nearly full (9.11)
- F-18 Costly turns (9.12)

### C. Keeping sessions (core, cli)
- F-19 Recording and the archive: recorder, lock, meta.json
- F-20 Retention: by age and size, keep a session or a project, delete a session
- F-21 The SQLite index and `reindex`
- F-22 Search, stats, file history and approvals queries; the search screen
- F-23 Notes and bookmarks
- F-24 Settings and layouts in the store; `ccboard config`
- F-25 Export: Markdown, HTML, JSON, review; redaction; the export screen
- F-26 Open in editor and a file's diff (Ctrl+O)
- F-27 Replay of an archived session and its controls

### D. Moving it (core, serve)
- F-28 The hub: clients, subscriptions, entries, ticks, workers
- F-29 Frames: the wire format, versions, unknown types ignored
- F-30 The server: WebSocket, token, origin, access and Tailscale, HTTP API, the bundled board
- F-31 The system sample (CPU, memory) for the system pane

### E. The desktop app (app)
- F-32 The tray: icon by state, its menu
- F-33 The menu bar: every item does what the key does
- F-34 More than one window (note 10)
- F-35 Open the board in your browser (note 36)
- F-36 Debug log and diagnostics: the flag, one file per run, heartbeat, Save debug logs…
- F-37 Footprint and measure: what the app touches, the budgets
- F-38 Packaging and CI: the bundle, the sidecar, release.yml, capabilities, Info.plist
- F-39 The command line: status, sessions, grep, stats, history, approvals, clean, query, ps, audit, import-ccview, panes, dump-frames, follow

### F. The board's frame (board)
- F-40 Transport: connect, hello, token, reconnect, ping
- F-41 The store and frame routing; a session's state per subscription
- F-42 Which session the board shows: tabs, follow policy, pin and return, ended, new-session question, hidden tabs, restore
- F-43 Home (note 35)
- F-44 Two sessions side by side (note 17)
- F-45 Layout: splits, dividers, resize, zoom, the pane menu, saved layouts and presets
- F-46 The pane frame: edge, counters, tile or full, error boundary
- F-47 Selection and jump: click, `[` `]`, history on demand in a pane
- F-48 The linked board: one place in time, pause, catch up, the new divider, user scroll
- F-49 Filter and find in a pane
- F-50 Keys: registry, clash rules, hints, the keys editor, the menu's hash grammar
- F-51 The settings screen
- F-52 The sessions screen and the day view
- F-53 The help screen
- F-54 Theme, density, text size, fonts
- F-55 Copy: an entry, the board as text, the resume command
- F-56 User panes and the pane SDK
- F-57 Active panes: the loop that runs only while visible and focused

### G. The panes (a slice in Rust, a pane in React)
- F-58 Commands (`calls`)
- F-59 Messages (`events`, text)
- F-60 Diffs (`diffs`, side by side)
- F-61 Turns (`turns`)
- F-62 To-dos (`todos`)
- F-63 Recap (`turns`, `findings`)
- F-64 Errors (`errors`, `findings`, skipped)
- F-65 Questions (`questions`, `status`)
- F-66 Files (`files`, versions)
- F-67 Cost (`cost`)
- F-68 Tests (`tests`)
- F-69 Tasks (`background`, task output)
- F-70 Web (`web`)
- F-71 Git (`git`)
- F-72 Timeline (`timing`)
- F-73 Context (`context`, skipped)
- F-74 System (`system` samples)
- F-75 Notes pane
- F-76 History pane (a file's versions across sessions)
- F-77 Plot pane
- F-78 Agents pane
- F-79 Approvals pane
- F-80 Web page pane (`page`) and its webview
- F-81 Games: runner and snake

## Entries

Each entry has one block per area that reviewed it, marked `<!-- AREA -->`; a feature
with one block is owned by one area. *Notes* close the entries whose change would touch
several other features. Appendices A to F hold the cross-feature tables.

### F-01 Log adapter: a line in, events out, unknown shapes counted

<!-- ADP/STA -->
#### Promise
SPEC 6 (steps 2–3), SPEC 7.1 (the `Adapter` trait, lenient at runtime, strict in tests),
LOG_FORMAT §2, §3, §11 and "Drift detection". Code promises beyond SPEC: `Skipped` keeps up
to three example *shapes* per kind (keys and JSON types, never values; phase 9.5a,
`adapter/mod.rs:25-27`); the kind `attachment:queued_command` (LOG_FORMAT has it, SPEC 7.1's
list does not); a per-line `catch_unwind` so an adapter bug costs one line
(`adapter/claude/mod.rs:83-90`, Decisions 1.2); `ClaudeAdapter::resume(turns, lines)` for
history from a remembered offset (review.md B.7).
#### Code (ADP/STA)
- `crates/core/src/adapter/mod.rs:8-16` `trait Adapter` — `feed`, `skipped`, `meta`.
- `crates/core/src/adapter/mod.rs:23-28` `struct Skipped` — counts by kind plus example shapes.
- `crates/core/src/adapter/mod.rs:50-99` `fn shape` — a value's keys and types to depth 3; keys of
  `MAP_HOLDERS` (`:37-44`) and non-name keys become `…`.
- `crates/core/src/adapter/mod.rs:103-123` `Skipped::add`, `Skipped::note` — count; keep a new shape
  while fewer than `SHAPES_MAX` (3).
- `crates/core/src/adapter/mod.rs:126-173` `shapes`, `get`, `total`, `is_empty`, `most_common`,
  `summary` — the errors pane's "N unknown shapes in this log (…)" text.
- `crates/core/src/adapter/claude/mod.rs:33-45` `struct ClaudeAdapter` — meta, skipped, `lines`
  (the next `seq`), bounded `calls`/`answered`, `tasks`.
- `crates/core/src/adapter/claude/mod.rs:70-100` `impl Adapter for ClaudeAdapter` — `feed`: parse,
  `bad-json` for non-whitespace junk or a non-object, `catch_unwind` → `adapter-error`.
- `crates/core/src/adapter/claude/mod.rs:111-116` `ClaudeAdapter::resume` — starts with
  `meta.turns` and `lines` preset; empty call maps.
- `crates/core/src/adapter/claude/mod.rs:125-146` `with_max_ids`, `pending_calls`, `pending_ids`,
  `answered_ids` — bounds and introspection.
- `crates/core/src/adapter/claude/mod.rs:148-173` `fn line` — dispatch on `type`; an unknown type
  that carries `message` is `line:<type>` drift, others silently ignored.
- `crates/core/src/adapter/claude/mod.rs:202-210` `fn envelope` — `turn`, `seq`, `ts`, `sidechain`,
  `uuid` from the line.
- `crates/core/src/adapter/claude/mod.rs:212-220` `fn state_line` — `mode` / `permission-mode`
  lines → `ContextInfo`.
- `crates/core/src/adapter/claude/mod.rs:222-232` `fn cost_state` — `cost-state` → `CostState`.
- `crates/core/src/adapter/claude/mod.rs:234-259` `fn system` — `local_command`, `compact_boundary`,
  `turn_duration`; other subtypes ignored, never counted.
- `crates/core/src/adapter/claude/assistant.rs:15-49` `assistant` — one event per block; string
  content treated as one text block; `Usage` first.
- `crates/core/src/adapter/claude/assistant.rs:51-99` `assistant_block` — text (non-empty),
  thinking (non-empty), tool_use (with id), server_tool_use → `server_tool` notice, any
  `*_tool_result` dropped, `ASSISTANT_BLOCKS` silent, else `block:<type>`.
- `crates/core/src/adapter/claude/user.rs:14-39` `user` — compact summary, `USER_BLOCKS` drift
  check, tool_result lines, `isMeta` skip, else `classify`.
- `crates/core/src/adapter/claude/user.rs:41-78` `attachment` — `queued_command`, `hook_success`,
  context attachments.
- `crates/core/src/adapter/claude/text.rs:6-112` `tag`, `text_of`, `count_images`, `block_type`,
  `str_of`, `opt_str`, `truthy`, `flag`, `u64_of`, `value_str`, `clip` — the field readers.
- `crates/core/src/adapter/claude/time.rs:5-70` `parse_ms`, `duration_ms` — ISO-8601 to ms, offsets
  honoured, never negative, never the wall clock.
#### Tests (ADP/STA)
- `crates/core/tests/adapter.rs::garbage_and_unknown_lines_are_ignored` — ten junk lines give no event.
- `crates/core/tests/adapter.rs::unknown_shapes_are_counted_by_kind` — `block:hologram`,
  `line:telepathy`, `bad-json`, `orphan-result` each 1; total 4; `summary(4)` text.
- `crates/core/tests/adapter.rs::the_kinds_of_unknown_shapes_are_bounded` (issue 39) — 1000 distinct line types and one of them again: 65 kinds and 65 sets of shapes (`KINDS_MAX` 64 under their own name, the rest under `OTHER_KIND` "other"), the total unchanged (`adapter/mod.rs` `Skipped::name`).
- `crates/core/tests/adapter.rs::fixtures_have_no_unknown_shapes` — every fixture but drift/mixed is
  clean; mixed has exactly bad-json×2 and orphan-result×1.
- `crates/core/tests/adapter.rs::drift_keeps_shapes_never_values` — shapes of drift.jsonl hold no value.
- `crates/core/tests/adapter.rs::a_shape_is_keys_and_types_to_a_few_levels` — exact shape string.
- `crates/core/tests/adapter.rs::a_shape_keeps_no_key_of_a_map_keyed_by_data` — `MAP_HOLDERS`.
- `crates/core/tests/adapter.rs::release_builds_unwind_so_an_adapter_panic_costs_one_line` — the
  release profile does not set `panic = "abort"`.
- `crates/core/tests/adapter.rs::server_tools_are_known_by_name_never_by_input_or_result` — one
  `server_tool` notice, no ToolCall, no encrypted text on the wire.
- `crates/core/tests/adapter.rs::slash_command_logged_as_system_local_command` — `system/local_command`.
- `crates/core/tests/adapter.rs::a_local_command_line_without_a_known_tag_starts_no_turn` (issue 39) — a `system` / `local_command` line whose text has no tag of LOG_FORMAT §4: no `UserPrompt`, no turn (`user.rs` `classify_command` → `classify_from(…, None)`; `fn system` calls it in place of `classify`).
- `crates/core/tests/adapter.rs::cost_state_line` — all six `CostState` fields.
- `crates/core/tests/adapter.rs::a_queued_prompt_as_blocks_is_a_prompt_and_any_other_shape_is_counted`
  — `attachment:queued_command` drift.
- `crates/core/src/adapter/claude/mod.rs::tests::an_adapter_panic_counts_one_adapter_error_and_the_next_line_parses`.
- `crates/core/src/adapter/claude/text.rs::tests::tag_finds_the_inner_text`,
  `::tests::text_of_joins_text_blocks_and_names_tool_references`, `::tests::clip_respects_characters`.
- `crates/core/src/adapter/claude/time.rs::tests::known_instants`, `::tests::junk_is_none`,
  `::tests::durations_are_never_negative`.
- `crates/core/tests/real_logs.rs::every_local_log_parses_without_unknown_shapes` (opt-in,
  `CCBOARD_REAL_LOGS=1`; counts only), `::the_shapes_phase_5_asks_about` (opt-in survey),
  `::the_survey_prints_names_and_shapes_only`, `::the_shape_check_refuses_values` (always run).
- `crates/core/tests/real_logs.rs::the_shapes_the_third_sweep_asks_about` (opt-in, numbers only; issue 39) — text lines by `stop_reason` and the last text before the next prompt, `apiBlockIndex` present or not, a text block beside a `tool_result`, user lines by `origin`. The counts of 2026-12-22 are in LOG_FORMAT.md, what they settle in issues.md 39.
#### Shares
- `Skipped` → `State::set_skipped` (`state/mod.rs:231-233`) → `Errors.drift` string
  (`state/errors.rs:121-128`), called from `follow/follower.rs:327`; with F-07, F-64.
- `ClaudeAdapter::resume`, `lines_seen`, `meta().turns` with F-07 (`follow/follower.rs:341`).
- `shape()` is reused by `real_logs.rs:13`.
- `Event` on the wire: `ServerFrame::Events { events: Vec<Event> }` (`protocol/frames.rs:520-539`); with F-29.
#### Not covered
- SPEC 7.1 "strict in tests" is only the opt-in `real_logs`; CI never runs it (by design, documented).
- `system` lines with unknown `subtype` (`mod.rs:257`) and unknown `attachment.type`
  (`user.rs:72-76`) are neither counted nor tested: silent, which LOG_FORMAT §2 accepts.
- A `type` line that is not a string (`mod.rs:154`) → `line:None` drift only when it has `message`; untested.
- `truthy` (`text.rs:66-75`) treats `"false"` as true for `isSidechain`/`isMeta`/`is_error`;
  real logs use booleans; no test for a string flag there.
- `parse_ms` with `b[10] == ' '` and a day of 31 in a 30-day month is accepted (`time.rs:7,15`);
  harmless; untested.
#### Findings for changes.md
- `ClaudeAdapter::resume` (`adapter/claude/mod.rs:111-116`) starts with empty `calls`/`answered`,
  so a result whose call was before the resume offset is `orphan-result`
  (`result.rs:56-59`), and `set_skipped` writes that into the errors pane's "log format" line
  (`errors.rs:121-128`). A false drift signal after history on demand. Should fix (count
  orphans after a resume under another kind, or not at all).

### F-02 Turns, prompts, answers and the session's meta

<!-- ADP/STA -->
#### Promise
SPEC 7.1 last rule (a turn starts at each real user prompt; queued prompts count); Appendix A
rows `UserPrompt`, `AssistantText`, `Thinking`, `Notice`, `Compaction`, `SessionMeta`;
LOG_FORMAT §3, §4, §8, §11 (rows "every line", "user, text", "attachment queued_command").
Beyond SPEC: `SessionMeta.last` (last timestamp); `Event.uuid`; `Notice` kinds `system_reminder`,
`subagent_prompt`, `server_tool` are in Appendix A already; `customTitle` beats `aiTitle`
for good (`mod.rs:190-195`).
#### Code (ADP/STA)
- `crates/core/src/adapter/claude/mod.rs:175-200` `update_meta` — session id, first `cwd`
  (slashed) and project name, latest `version`, first `gitBranch`, title, `started`/`last`.
- `crates/core/src/adapter/claude/mod.rs:263-267` `project_name` — last path part.
- `crates/core/src/adapter/claude/user.rs:83-98` `classify` — splits leading
  `<system-reminder>` blocks into notices, then `classify_text`.
- `crates/core/src/adapter/claude/user.rs:100-171` `classify_text` — bash mode, local command
  stdout/stderr, `<command-name>`, caveat (dropped), task notification (+ `BackgroundEvent`),
  interrupt, empty text, sidechain → `subagent_prompt`, else `meta.turns += 1` and `UserPrompt`.
- `crates/core/src/adapter/claude/user.rs:175-192` `split_reminders`.
- `crates/core/src/adapter/claude/assistant.rs:21` `is_final` — `stop_reason != "tool_use"`.
- `crates/core/src/adapter/claude/assistant.rs:60-70` text and thinking blocks (empty ones dropped).
- `crates/core/src/adapter/claude/mod.rs:242-256` `compact_boundary` → `Compaction`;
  `turn_duration` → notice with the ms as text.
- `crates/core/src/model.rs:14-33` `Event`; `:72-112` `UserPrompt`, `AssistantText` (default
  `final: true`), `Thinking`; `:348-370` `Notice`, `Compaction`; `:427-446` `SessionMeta`.
#### Tests (ADP/STA)
- `crates/core/tests/adapter.rs::meta` — mixed.jsonl's id, cwd, project, title, started, branch.
- `crates/core/tests/adapter.rs::custom_title_wins_over_ai_title`.
- `crates/core/tests/adapter.rs::prompts_exclude_meta_and_commands` — three prompts, images=1,
  queued flags.
- `crates/core/tests/adapter.rs::turns_are_numbered_from_one_at_each_prompt` — turns 1..3, seq monotone.
- `crates/core/tests/adapter.rs::sdk_prompt_without_origin_is_a_prompt`.
- `crates/core/tests/adapter.rs::progress_notes_vs_final_answer_in_real_session` — `final` false/true.
- `crates/core/tests/adapter.rs::assistant_blocks_split_across_lines` — thinking kept when
  non-empty, text final flags, API error text.
- `crates/core/tests/adapter.rs::notices_are_kept` — command, command_output, task_notification,
  interrupt, compact_summary; caveat and skill body absent.
- `crates/core/tests/adapter.rs::turn_duration_is_a_notice`, `::compaction`.
- `crates/core/tests/adapter.rs::bash_mode_failed_commands_and_reminders_start_no_turn` — bash
  mode, stderr tags, two reminders, all in turn 1.
- `crates/core/tests/adapter.rs::a_subagents_prompt_is_no_turn_of_the_session`.
- `crates/core/tests/adapter.rs::queued_task_notification_attachment`.
- `crates/core/tests/adapter.rs::assistant_content_as_text_or_blocks_and_the_pending_call_keep_their_input`.
- `crates/core/tests/model.rs::every_variant_round_trips`, `::kind_is_the_variant_name`,
  `::the_wire_form_is_flat`, `::unknown_fields_are_ignored`, `::missing_fields_take_defaults`,
  `::session_meta_round_trips`.
#### Shares
- `Event.turn` / `meta().turns` with F-07 (`follow/follower.rs:162,291,354`), F-28
  (`protocol/hub.rs:1687,1974,2445`), F-21 (indexer applies events per turn).
- `SessionMeta` on the wire in `ServerFrame::Session { meta }` (`protocol/frames.rs:505-514`); F-29.
- `meta().cwd` is the git root for F-71 (`hub.rs:1849`) and the locator's project (F-05).
- `AssistantText.final` is the live-status inference "your_turn" (SPEC 7.2); F-05.
- `Notice` kinds `interrupt`/`interrupted` → errors slice (F-64); `compact_summary` → messages pane (F-59).
#### Not covered
- A prompt that is images only (`user.rs:155`: empty text, images > 0) → `UserPrompt{text: ""}`
  and a new turn; untested. Right per LOG_FORMAT §4.1.
- `stop_reason` null or absent → `final: true` (`assistant.rs:21`); LOG_FORMAT §3 lists `null`.
  Untested; affects live-status inference (hand-off to FOL).
- `update_meta` fixes `cwd`, `project`, `git_branch` to the first line that has them
  (`mod.rs:180-189`): a branch change mid-session is invisible here (the git slice has it).
  Not tested either way.
- `split_reminders` on an unterminated `<system-reminder>` keeps the whole text as the prompt
  (`user.rs:181-183`); untested.
- `/clear` or resume: nothing in the adapter; a `compact_boundary` is tested once (mixed).
- Unicode prompts: `cut`/`clip` are char-safe (`turns.rs:24-33`, `text.rs:110-112`); only
  `clip_respects_characters` covers it.
#### Findings for changes.md
- Reminders are emitted with the *previous* turn's number: `classify` builds them from `env`
  before `classify_text` increments `meta.turns` (`user.rs:91-96` vs `:163-164`), while the
  prompt on the same line opens the new turn. A reminder injected with a prompt therefore files
  under the turn before. Nice to have (possibly intended; decide and document).

### F-03 Tool calls paired with results; background tasks; agents

<!-- ADP/STA -->
#### Promise
SPEC 6 example (ToolCall → ToolResult closes the call with duration and status), Appendix A
rows `ToolCall`, `ToolResult`, `BackgroundStart`, `BackgroundEvent`, `TodoUpdate`;
LOG_FORMAT §4.3 (task notifications), §5, §6 (inputs, AskUserQuestion, background agents,
the missing flag), §7. Beyond SPEC: `ToolResult.{tool, exit_code, interrupted, images}`;
`BackgroundStart.{tool_use_id, label, moved, started}`; `BackgroundEvent.{event, exit_code,
output_path}`; `TodoUpdate.carried`; `DATA_KEYS` of 28 keys and `RAW_DATA_KEY`
(`result.rs:12-44`); 10,000-id bounds on pending and answered calls (`bounded.rs:7`).
#### Code (ADP/STA)
- `crates/core/src/adapter/claude/assistant.rs:71-79` tool_use block → `PendingCall` inserted, `ToolCall` emitted.
- `crates/core/src/adapter/claude/assistant.rs:120-141` `tool_call` — name `?` when empty, input
  object or `{}`, `caller` as string or `{type}`, `summary` via `call_summary`.
- `crates/core/src/adapter/claude/assistant.rs:104-118` `usage` — once per API message (first
  line), never for API errors.
- `crates/core/src/adapter/claude/result.rs:48-70` `result` — second result → notice; orphan
  counted; `answered` insert; sidechain inherited from the call; `build_result`; `after_result`.
- `crates/core/src/adapter/claude/result.rs:74-84` `second_result` — `interrupted` notice when
  `is_error` or text contains "interrupt", else `second-result` drift.
- `crates/core/src/adapter/claude/result.rs:87-108` `after_result` — `TodoUpdate` and
  `BackgroundStart`/`BackgroundEvent` implied by a *successful* result.
- `crates/core/src/adapter/claude/result.rs:122-166` `build_result` — trimmed `data`, exit code
  prefix stripped, benign note, spilled preview, implied exit 0 for a Bash success with `stdout`,
  duration from log timestamps, `error_kind`, `interrupted`, images.
- `crates/core/src/adapter/claude/result.rs:170-182` `trimmed_data`; `:186-199` `split_exit_code`;
  `:202-219` `persisted_preview`; `:222-238` `error_kind`.
- `crates/core/src/adapter/claude/background.rs:12-81` `from_result` — `backgroundTaskId` → Bash
  start; `Monitor` with `taskId`; `Agent|Task` when flag / `isAsync` / "Async agent launched";
  `TaskStop` → stopped event.
- `crates/core/src/adapter/claude/background.rs:92-115` `bash_start` — label, output file,
  `moved` from `timedOutAfterMs`, `started`.
- `crates/core/src/adapter/claude/background.rs:118-124` `output_file`; `:128-144`
  `from_notification` (by `<task-id>` or `<tool-use-id>`); `:148-156` `exit_code_in`.
- `crates/core/src/adapter/claude/bounded.rs:11-75` `BoundedMap` — insertion-ordered, drops oldest past `max`.
- `crates/core/src/adapter/claude/summary.rs:11-23` `short_path`; `:26-36` `call_summary` (clip 120);
  `:39-59` `tool_summary` (mcp__server__tool, file tools, Grep, Agent, TaskUpdate…).
- `crates/core/src/adapter/claude/todo.rs:26-53` `Tasks::update` — `newTodos` data, `TodoWrite`
  input, `TaskCreate`/`TaskUpdate` incremental; `:55-107` `create`, `edit` (deleted removes;
  null priority removes); `:109-120` `list` (sorted by id length then id); `:123-143` `todo_write`;
  `:146-151` `created_id`; `:164-212` `is_carried`, `carried`, `carried_item`.
- `crates/core/src/adapter/claude/todo.rs:220-283` `last_in_log` — the hook's fast last list.
- `crates/core/src/taskout.rs:14-24` `tail` (last 40 lines of the last 256 KB); `:28-48` `output`
  — named file, archived copy, or a note.
- `crates/core/src/model.rs:117-174` `ToolCall`, `ErrorKind`, `ToolResult`; `:178-212` todo types;
  `:216-270` `BackgroundKind`, `BackgroundStart`, `BackgroundEvent`.
#### Tests (ADP/STA)
- `crates/core/tests/adapter.rs::tool_calls` — names, inputs, summary, caller.
- `crates/core/tests/adapter.rs::real_session_pairs_out_of_order_results` — tasks.jsonl, all Bash
  results paired, exit 0, durations, nothing pending.
- `crates/core/tests/adapter.rs::bash_results` — exit code stripped, benign note, denied raw
  string data, spilled path and preview.
- `crates/core/tests/adapter.rs::edit_and_write_results_keep_structured_data`,
  `::tool_result_data_is_trimmed_to_what_the_board_uses`, `::list_content_result_with_image`,
  `::sidechain_result_is_labelled`, `::result_without_seen_call`, `::ask_user_question_answers_are_kept`.
- `crates/core/tests/adapter.rs::second_result_for_one_call_is_a_notice`, `::second_plain_result_is_counted`.
- `crates/core/tests/adapter.rs::answered_and_pending_ids_are_bounded`.
- `crates/core/tests/adapter.rs::sidechain_call_is_labelled_not_dropped`.
- `crates/core/tests/adapter.rs::the_last_todo_list_without_parsing_every_line` — `last_in_log`
  equals a full read on every fixture and on a padded log.
- `crates/core/tests/adapter_part3.rs::task_tools_build_incremental_list`,
  `::todowrite_replaces_whole_list`, `::todowrite_data_works_without_the_call`,
  `::task_update_edits_and_deletes`, `::hook_carry_over_attachment_is_a_carried_todo_list`.
- `crates/core/tests/adapter_part3.rs::usage_is_counted_once_per_api_message`.
- `crates/core/tests/adapter_part3.rs::background_events` — Bash start, moved, Monitor, monitor
  events, failed with exit code and output path, TaskStop.
- `crates/core/tests/adapter_part3.rs::a_background_agent_is_a_background_task_keyed_by_its_call`
  — flag as string/bool/"false"/absent, `isAsync`, launch error, notifications by `<tool-use-id>`.
- `crates/core/src/adapter/claude/result.rs::tests::exit_code_prefix`,
  `::tests::persisted_preview_is_the_inner_text`, `::tests::error_kinds`.
- `crates/core/src/adapter/claude/background.rs::tests::output_files_and_exit_codes` — new cases (issue 39; sweep 3, finding 12): `/tmp/my.outputs/bg1.output` is the path (it was read as `/tmp/my.output`); a line that ends at the path, with or without the sentence's full stop; `/tmp/x.outputs` alone gives none. `output_file` ends the path at the first `.output` followed by the line's end, a space, `. ` or a last `.`.
- `crates/core/tests/adapter.rs::a_successful_command_that_prints_exit_code_keeps_its_first_line` (issue 39; sweep 3, finding 2) — a result with `is_error` false whose output starts "Exit code 3": the line stays in the content and no exit code is read from it (`result.rs` `build_result` calls `split_exit_code` only for an error; LOG_FORMAT 5: the prefix is written on errors only). Failed before: the first line was gone.
- `crates/core/src/adapter/claude/bounded.rs::tests::keeps_the_newest_and_their_order`.
- `crates/core/src/adapter/claude/summary.rs::tests::short_path_keeps_the_separator_it_was_given`,
  `::tests::bash_is_the_first_command_line`, `::tests::files_and_searches`,
  `::tests::mcp_tools_name_their_server`, `::tests::tasks_and_todos`, `::tests::long_summaries_are_clipped`.
- `crates/core/src/adapter/claude/todo.rs::tests::created_ids`, `::tests::carried_lines`.
- `crates/core/src/taskout.rs::tests::the_last_lines_the_archive_and_nothing`.
#### Shares
- `ToolCall.id` ↔ `ToolResult.tool_use_id` is the key of `calls`, `diffs`, `web`, `tests`,
  `questions`, `errors.call_id`, `Finding.call_id` (F-04, F-09…F-12, F-58…F-70).
- `ToolResult.data` keys `structuredPatch`, `bashEditDiff`, `filePath`, `type`, `userModified`
  → F-60, F-66 (`state/diff.rs`); `answers` → F-65; `url`/`code`/`bytes`/`durationMs`/
  `query`/`results`/`durationSeconds` → F-70; `backgroundTaskId`/`taskId`/`isAsync` → F-69;
  `newTodos`/`task` → F-62; `returnCodeInterpretation`/`persistedOutputPath` → F-58.
- `ToolResult.spilled_path` → `CallEntry.spilled_path` (F-58); the file is read by the hub on
  demand (F-28) and copied by the recorder (F-19).
- `last_todos_in_log` → `crates/cli/src/hook.rs:205` (F-08).
- `taskout::output` → `protocol/hub.rs:977` for the `task_output` request (F-69, F-28; SPEC E.6).
- `BackgroundStart.output_path` is the only path the hub may read (SPEC E.6, owner 2026-11-29).
- `call_summary` text is `CallEntry.summary`, `ErrorEntry.title`, the strip's "doing" (F-58, F-64, F-07).
#### Not covered
- `usage` counts a message when `apiBlockIndex` is *absent* (`assistant.rs:106`): a multi-line
  message without the key counts once per line. Only mixed.jsonl has one assistant line without
  the key (a single-block one); the multi-line case is untested.
- `answered` eviction past 10,000 ids: a late duplicate for an evicted id becomes a second
  `ToolResult` plus an `orphan-result` (`result.rs:53-61`). Bounded by design; untested.
- `second_result` of a *successful* second result whose text lacks "interrupt" → `second-result`
  drift and no event (`result.rs:82`); tested only with the plain "ok" case.
- `server_tool_use` with an empty `name` → `block:server_tool_use` drift (`assistant.rs:84,92-96`); untested.
- `from_result` for a `Monitor` whose result has no `taskId` → nothing (`background.rs:29-32`); untested.
- `output_file` when the result names a path without `.output` → `None` (`background.rs:122`); untested.
- `bash_start` without a seen call (orphan with `backgroundTaskId`) → `tool_use_id: ""`, label
  "" (`background.rs:99-106`); untested.
- `exit_code` implied 0 requires `data.stdout` present (`result.rs:147-148`): a Bash success whose
  `toolUseResult` is a string gets `None`; untested.
- `Tasks::create` with neither `task.id` in data nor "Task #N created" text → no update (`todo.rs:65`); untested.
- `carried` text with a status other than pending/in_progress is read as pending (`todo.rs:200-204`);
  tested with "done" only.
- `taskout::tail` of a file with no trailing newline and of non-UTF-8 bytes (`from_utf8_lossy`); untested.
#### Findings for changes.md
- None beyond F-01's resume finding. `BoundedMap` and `DATA_KEYS` keep the adapter's memory
  bounded; `ToolCall.input` and `ToolResult.content` are not bounded by the adapter (the follower's
  ring and the slices bound them downstream; hand-off below).

### F-04 The derived state engine: slices, deltas, snapshots, keyed lists

<!-- ADP/STA -->
#### Promise
SPEC 6 steps 5 and 7, SPEC 7.3 (one struct per slice, `apply` → `Vec<Delta>`, `snapshot`;
"everything the pane shows must be in the slice"), SPEC E.9.2 (`MAX_ENTRIES` 5,000, `dropped`
counters, `removed` deltas), Appendix B → PROTOCOL.md for the `state` frame. Beyond SPEC:
`Op::Set` for small slices, `still_pending` (two-turn retention of pending calls, review
STA-12), `slim` (drop a Write's input, STA-12), `State::pending_calls` for tests.
#### Code (ADP/STA)
- `crates/core/src/state/mod.rs:35` `MAX_ENTRIES`; `:39-45` `Delta`; `:50-71` `Op`
  (`Upsert{key,value}`, `Remove{key,dropped}`, `Set{value}`); `:74-104` `upsert`, `removed`, `set`.
- `crates/core/src/state/mod.rs:107-118` `trait Slice` — `NAME`, `apply`, default `snapshot`.
- `crates/core/src/state/mod.rs:122-153` `struct State` (15 slices); `:156-172` `SLICES` order.
- `crates/core/src/state/mod.rs:177-179` `still_pending(call_turn, turn)` = `call_turn + 1 >= turn`.
- `crates/core/src/state/mod.rs:183-190` `slim`.
- `crates/core/src/state/mod.rs:195-203` `State::pending_calls`; `:206-223` `State::apply` (fixed
  order turns→…→findings); `:226-228` `apply_all`; `:231-238` `set_skipped`, `set_rules_problem`;
  `:241-260` `snapshot(slice)`.
- `crates/core/src/state/mod.rs:264-280` `first_line`, `prompt_preview` (`<pasted_content>` → `[paste]`).
- `crates/core/src/state/keyed.rs:10-87` `Keyed<T>` — capped, insertion-ordered, `push` returns
  dropped keys, `dropped()` total, index by key; `:89-93` serializes as a plain list.
- `crates/core/src/state/status.rs:10-26` `CallStatus`; `:29-46` `result_status`.
#### Tests (ADP/STA)
- `crates/core/tests/state.rs::every_slice_has_a_snapshot_and_unknown_ones_none` — all 15 names
  snapshot; `nope` is `None`; every delta names a known slice.
- `crates/core/tests/state/calls.rs::a_capped_slice_counts_what_it_dropped` — `dropped` 3 and the
  last `Remove{key:"t2", dropped: Some(3)}`.
- `crates/core/tests/state/errors.rs::errors_are_a_capped_keyed_list_and_each_new_one_is_small`.
- `crates/core/tests/state/findings.rs::findings_are_capped_and_keyed_by_their_number`.
- `crates/core/tests/state/turns.rs::calls_that_never_get_a_result_are_not_kept_for_good` —
  `pending_calls()` ≤ 4 per slice after 50 turns; git keeps ≤ 2.
- `crates/core/tests/state/turns.rs::a_call_without_a_result_stops_running_at_the_next_prompt`.
- `crates/core/src/state/keyed.rs::tests::keeps_the_newest_in_order`.
#### Shares
- `State::apply_all` from `follow/follower.rs:241,301,320`; `set_skipped`/`set_rules_problem`
  from `:327,330` (F-07, F-09).
- `State::apply` from `store/index.rs:75` (F-21, the indexer rebuilds state per session).
- `State::snapshot` from `protocol/hub.rs:1430,2361` (F-28).
- `Delta.op` → `WireDelta { op }` (`protocol/frames.rs:481-486`) inside
  `ServerFrame::State { slice, snapshot | delta | deltas }` (`frames.rs:553-569`) (F-29).
- `Op::Remove.dropped` → the board's "N older entries not shown" line (SPEC E.9.2; F-46, F-58…).
- `result_status`/`CallStatus` used by calls, turns, errors, web (F-58, F-61, F-64, F-70).
#### Not covered
- `Op::Set` slices (`context`, `cost`, `todos`, `questions`, `git`) are sent whole on every
  change; only `questions.risks` has a cap (`RISKS_MAX`). `Git.dirty` ≤ 1,000, `Git.commits` ≤ 50.
  `Context.skills_used`, `Context.environment`, `Cost.per_turn` (one per turn) grow unbounded; untested.
- `State::apply` order matters for nothing tested: `turns` runs before `calls` so a `UserPrompt`
  reaches `turns.retain` first; no test pins the order.
- `Keyed::push` of an existing key replaces in place (`keyed.rs:32-35`) and returns nothing;
  `a_restarted_task_keeps_its_place` covers the same idea for `background`, not `Keyed`.
- `prompt_preview` on nested or unterminated `<pasted_content>`; untested.
#### Findings for changes.md
- Uncapped list slices: `Web.entries` (`state/web.rs:45`), `Background.tasks`
  (`state/background.rs:54`), `Tests.runs` (`state/tests.rs:37`), and per-file `Touch.versions`
  (`state/files.rs:54`) grow without a cap; SPEC E.9.2 says "the slices (`calls`, `diffs`,
  `findings`…) keep the newest 5,000". `Web` and `Background` also find an entry by linear scan
  on every result (`web.rs:108`, `background.rs:113-115`). A session with many fetches or
  background tasks grows memory and `O(n)` per result. Should fix for `web`/`tests` (make them
  `Keyed` with `MAX_ENTRIES` and `dropped`); nice to have for `background` and `versions`.

#### Notes (interconnection)
The slices are the contract between three features that never meet: the follower feeds them (F-07), the indexer rebuilds them per session to write rows (F-21, `store/index.rs:75`), and the board mirrors their snapshot shapes by hand (`app/src/store/slices.ts` `SHAPES`, F-41). A field renamed in one slice is a schema change for the index, an expected-file change for the exports (F-25), and a silently empty slice on the board. Four slices are uncapped against E.9.2 (changes.md B15). A change here needs a Rust state test, the `tests/expected` exports, and `apply.test.ts` with `tests/fixtures/frames/mixed.json`.

### F-05 Finding the session: locator, pointer files, Claude's live status

<!-- FOL -->
#### Promise
SPEC 7.2 (the order pointer → live process → newest `.jsonl`; `--session` overrides; `LiveStatus`
from `<claude dir>/sessions/<pid>.json`, inference when absent). DECISIONS 1.5 (pointer file
shape; a dead pid means `not_running`), review FOL-1 (`any` is sticky), FOL-3 (a dead cached
live file is looked past), FOL-4 (pointer sweep), FOL-15 (`updatedAt` orders live files), FLW-1
(`late` pointers, `.ended` marks), FLW-2 (an ended session is picked last, never switched to),
FLW-3 (`any` takes the running session most recently active, then stays), owner's note 29
(`.ended` names pids), note 34 (`has_log`), note 23 (an explicit id is looked for again until
its log exists).
Beyond SPEC: `Target::Any` and `Target::Explicit` with short-id prefix matching
(locator.rs:513), the walk up the parent folders (locator.rs:211), a project folder found under
another encoded name by its logs' `cwd` (locator.rs:448), the sweep constants
(locator.rs:29-36), `Session.started/active`, `LiveSession` for the strip (status.rs:305).
#### Code (FOL)
- `crates/core/src/follow/locator.rs:29` `SCAN_EVERY`, `:31` `SWEEP_EVERY`, `:34` `POINTER_KEEP`, `:36` `MARK_KEEP` — 30 s between folder-name scans; hourly sweep; a pointer whose log is gone goes after a day, an ended mark after a week.
- `crates/core/src/follow/locator.rs:40` `struct Pointer`, `:50` `Pointer::read` — a parsed pointer file (`cwd`, `transcript_path`, `session_id`, `late`); a non-object or unreadable file is `Pointer::default()` (all None).
- `crates/core/src/follow/locator.rs:67` `enum Source`, `:82` `struct Session`, `:97` `enum Target` — where a session was found; the session (its path may not exist yet); what to follow.
- `crates/core/src/follow/locator.rs:107` `encode_project` — Claude Code's folder name: every char outside `[A-Za-z0-9-]` becomes `-`.
- `crates/core/src/follow/locator.rs:124` `struct Locator`, `:153` `Locator::new`, `:158` `with_clock`, `:181` `with_birth` — the picker; the clock and a file's birth time are injectable (tests).
- `crates/core/src/follow/locator.rs:187` `Locator::poll` — dispatch by target; an explicit name is resolved again while its path does not exist (note 23).
- `crates/core/src/follow/locator.rs:203` `Locator::project` — the folder level the session was found for.
- `crates/core/src/follow/locator.rs:210` `poll_project` — walks the folder and its ancestors (truncated to the locked level), partitions candidates into ended/open by `ended_at`, first pick = most active open one (else most active ended), then switches only to an open session with `started > locked_at` and another path.
- `crates/core/src/follow/locator.rs:255` `lock` — `locked_at = max(now, started)`.
- `crates/core/src/follow/locator.rs:261` `candidates` — pointers + live entries of the folder + every `.jsonl` in its log dir (`Source::File`, times from one stat).
- `crates/core/src/follow/locator.rs:282` `read_pointers` — reads `<app dir>/sessions/*.json`, caches the parse by mtime, hourly sweep of day-old pointers whose transcript is gone (with their `.ended`) and of week-old marks.
- `crates/core/src/follow/locator.rs:325` `pointers` — the pointers whose `cwd` (slash-normalised text) equals the folder; a `late` pointer's start is its log's birth.
- `crates/core/src/follow/locator.rs:354` `live_entries` — `<claude dir>/sessions/*.json` with a live pid and no ended mark newer than `startedAt` naming that pid (`ended_process`); sets `live_seen`.
- `crates/core/src/follow/locator.rs:394` `live` — live entries whose `cwd` is the folder, their log at `<logs dir>/<id>.jsonl` (`Source::Live`).
- `crates/core/src/follow/locator.rs:416` `running` — every running session anywhere (log from its pointer when one exists, else `project_dir(cwd)/<id>.jsonl`), one per id, most active kept (`Source::Any`).
- `crates/core/src/follow/locator.rs:448` `project_dir`, `:464` `learn_cwds` — the encoded folder, or, when it does not exist, the folder whose newest log's first `cwd` (first 50 lines) is this folder; learned at most every 30 s and never relearned for a name already known.
- `crates/core/src/follow/locator.rs:488` `explicit`, `:513` `by_prefix` — a path, or `<id>.jsonl` under any project dir, or the one log whose stem starts with the text (none when several match).
- `crates/core/src/follow/locator.rs:541` `poll_any`, `:625` `pick_any` — FLW-3: first look takes the most active running session; else FOL-1's pointer-vs-log rule (ended ones only when they are the only kind); after the pick, with live files ever seen it stays; without, a pointer written or log born after `locked_at` takes over.
- `crates/core/src/follow/locator.rs:639` `by_activity`, `:645` `stem`, `:652` `read_json`, `:657` `files_with`, `:667` `json_files`, `:671` `jsonl_files`, `:675` `subdirs`, `:687` `first_cwd` — helpers.
- `crates/core/src/follow/locator.rs:701` `recent_projects` — the `cwd`s of the most recently written logs, newest first (one stat per log).
- `crates/core/src/follow/status.rs:20` `ended_at`, `:28` `ended_pids`, `:44` `ended_process`, `:55` `ended_since_start` — the `.ended` mark: when; which pids; whether a process started before the mark that the mark names (or a mark naming none) has ended.
- `crates/core/src/follow/status.rs:70` `ancestors` — this process's parent chain via `sysinfo` (the hook writes it into the mark, note 29).
- `crates/core/src/follow/status.rs:92` `enum LiveState`, `:108` `struct LiveStatus`, `:123` `struct LogFacts` — the five states; the status (state, detail, since, pid, inferred); the log facts inference needs.
- `crates/core/src/follow/status.rs:134` `struct StatusReader`, `:144` `new`, `:157` `read`, `:178` `scan` — remembers the file that named the session; a cached file whose pid died is looked past (FOL-3); of the files of processes that run, the greatest by `rank` wins (issue 39: a process that waits for the user's approval or answer, then one that works, then an idle one or one whose status word this build does not know; in one state the newest by `updated()`, FOL-15); ended → `NotRunning` never inferred (FLW-2); no file and no mark → `infer`.
- `crates/core/src/follow/status.rs:213` `read_live`, `:240` `updated`, `:247` `interpret` — a file is about the session when `sessionId` matches; `busy`→Working, `waiting`+`permission prompt`→NeedsApproval, other `waiting`→NeedsInput, else YourTurn.
- `crates/core/src/follow/status.rs:275` `infer` — SPEC 7.2's order: open question → NeedsInput; open call → Working; answered → YourTurn; else NotRunning; `inferred: true`.
- `crates/core/src/follow/status.rs:293` `pid_alive` — one `sysinfo` refresh of that pid.
- `crates/core/src/follow/status.rs:305` `struct LiveSession`, `:337` `has_log`, `:355` `live_sessions` — the strip's list: every live file with a live pid and no newer ended mark naming it, one per id (the file `rank` puts first, as the status reader: issue 39), sorted by `started` desc; `has_log` from `projects/<encoded cwd>/<id>.jsonl` or the pointer's transcript.
- `crates/core/src/follow/mod.rs:11-13` re-exports; `:17` `ON_NEW_SESSION`, `:20` `ON_SESSION_END` — the two `follow.*` setting keys the board reads (FLW-5); the core only names them.
- `crates/core/src/paths.rs:7` `claude_dir`, `:17` `app_dir`, `:28` `app_dir_or_fallback`, `:34` `struct Dirs`, `:43` `Dirs::from_env` — `$CLAUDE_CONFIG_DIR` or `~/.claude`; `$CCBOARD_DIR`, the platform data dir, or temp (never Claude's folder, FOL-10).
- `crates/core/src/paths.rs:56` `slash`, `:71` `canonical` — `/`-joined text and `canonicalize` without `\\?\` (Windows); the locator compares folders through these.
- `crates/core/src/paths.rs:174` `now_secs`, `:181` `secs`, `:188` `mtime`, `:195` `times` — wall clock and file times in f64 seconds; `times` is one stat for (birth, mtime) (FOL-17).
#### Tests (FOL)
- `crates/core/tests/locator.rs::encoding_matches_claude_code` — `encode_project` on two paths.
- `crates/core/tests/locator.rs::nothing_found` — an empty project gives None.
- `crates/core/tests/locator.rs::most_recently_active_file_wins_at_start_without_a_hook` — newest mtime wins, `Source::File`.
- `crates/core/tests/locator.rs::other_projects_never_take_over` — a pointer for project B does not move project A's locator.
- `crates/core/tests/locator.rs::switches_when_new_session_starts_in_same_project` — a log born after the lock takes over.
- `crates/core/tests/locator.rs::activity_in_old_session_does_not_flap` — a write to the older log does not switch.
- `crates/core/tests/locator.rs::pointer_for_resumed_session_switches` — a SessionStart pointer for an old log switches to it (`Source::Pointer`).
- `crates/core/tests/locator.rs::clear_starts_a_new_file_and_pointer` — a pointer to a log not yet written is followed by id.
- `crates/core/tests/locator.rs::pointer_to_not_yet_created_log` — same, first pick.
- `crates/core/tests/locator.rs::live_session_file` — a live file with this process's pid wins over an old log (`Source::Live`).
- `crates/core/tests/locator.rs::dead_live_session_is_ignored` — pid 999999999 is skipped.
- `crates/core/tests/locator.rs::subfolder_walks_up_to_project` — `A/src` finds A's log; `project()` is A.
- `crates/core/tests/locator.rs::any_follows_the_newest_pointer` — `Target::Any` without live files takes the newest pointer.
- `crates/core/tests/locator.rs::any_leaves_a_stale_pointer_for_a_newer_log` — a log born and written after the pointer's session wins.
- `crates/core/tests/locator.rs::any_without_pointers_takes_the_newest_log` — by mtime.
- `crates/core/tests/locator.rs::explicit_session_id` — full id, unique prefix, and an ambiguous prefix (no guess).
- `crates/core/tests/locator.rs::an_explicit_session_whose_log_comes_later_is_found_then` — note 23: resolved again until the path exists, then sticky.
- `crates/core/tests/locator.rs::project_folder_under_another_name_is_found_by_cwd` — `learn_cwds` finds the folder; `recent_projects` lists its cwd.
- `crates/core/tests/locator.rs::any_holds_the_pointer_while_two_hooked_sessions_write` — FOL-1: no flapping between two hooked sessions.
- `crates/core/tests/locator.rs::any_takes_a_fresh_log_without_a_pointer_once` — a log born after the pick takes over once and keeps the board.
- `crates/core/tests/locator.rs::any_without_pointers_is_sticky` — only a log born after the pick takes over.
- `crates/core/tests/locator.rs::pointers_of_logs_long_gone_are_swept` — FOL-4: day-old pointer with a gone log removed; a kept log's and an unborn log's stay.
- `crates/core/tests/locator.rs::pointers_are_parsed_again_only_when_written` — cache by mtime; a rewritten pointer newer than the pick takes over.
- `crates/core/tests/locator.rs::an_ended_session_is_not_picked_while_its_process_lives` — FLW-2 + note 29: mark newer than start, mark naming another pid, mark naming this pid; ended one followed when alone.
- `crates/core/tests/locator.rs::an_ended_session_never_takes_over` — a pointer written after the pick for an ended session does not switch.
- `crates/core/tests/locator.rs::a_late_pointer_does_not_look_like_a_new_session` — FLW-1: a `late` pointer does not switch; a SessionStart pointer does.
- `crates/core/tests/locator.rs::ended_marks_are_swept_with_their_pointer_or_after_a_week` — MARK_KEEP and the pointer's companion mark.
- `crates/core/tests/locator.rs::any_picks_the_running_session_over_an_ended_hooked_one` — FLW-3, note 13's case; a fresh locator agrees (`Source::Any`).
- `crates/core/tests/locator.rs::any_takes_the_more_recently_active_of_two_running_sessions` — activity = max(log mtime, `statusUpdatedAt`).
- `crates/core/tests/locator.rs::a_running_session_is_found_by_its_pointer_when_it_has_one` — the pointer's transcript path wins over the folder guess.
- `crates/core/tests/locator.rs::after_its_pick_any_stays_while_claude_code_writes_live_files` — a new running session and its own end do not move `any`.
- `crates/core/tests/locator.rs::a_reused_pid_does_not_make_an_ended_session_run` — mark newer than `startedAt` → not running.
- `crates/core/tests/locator.rs::with_none_running_any_takes_an_ended_session_only_when_it_is_the_only_kind` — a quiet old log beats an ended recent one; alone, the ended one.
- `crates/core/tests/locator.rs::without_live_files_a_late_pointer_does_not_take_any_over` — FOL-1's after-the-pick rule kept for old Claude Codes.
- `crates/core/tests/follower.rs::live_status_states` — busy/idle/waiting+permission prompt/waiting+dialog open → the four states, with detail and since.
- issue 26, in `live_status_states`: a `status` that is not `busy`, `idle` or `waiting` (or none) with a live process is read from the log's facts (`open_call` → working, `inferred: true`, the file's pid and time kept); with nothing in the log, your turn as before. Not reached: `live_sessions` (the tabs and Home's cards of sessions not followed) has no log facts and still reads such a status as your turn.
- `crates/core/tests/follower.rs::other_sessions_and_dead_processes` — another session's file is ignored; a dead pid is `NotRunning`, not inferred.
- `crates/core/tests/follower.rs::an_ended_session_is_not_running_never_inferred` — FLW-2: inferred before the mark, NotRunning after, a process started after the mark runs.
- `crates/core/tests/follower.rs::live_sessions_say_whether_a_session_has_a_log_yet` — note 34: `has_log` false until `projects/<encoded>/<id>.jsonl` exists.
- `crates/core/tests/follower.rs::live_sessions_leave_out_an_ended_one_and_carry_the_pid` — pid carried; ended after start hidden; started after the mark shown.
- `crates/core/tests/follower.rs::of_two_live_files_the_newer_wins_whether_its_time_is_whole_or_not` — two live files for one session, the newer with `statusUpdatedAt` 2000.5: its state and time are the ones listed (issue 38).
- `crates/core/tests/follower.rs::of_two_processes_the_one_that_works_or_waits_is_shown_before_an_idle_one` (issue 39) — two live files on one session, the idle one updated later: the status reader and `live_sessions` both give the working one's state and time (`status.rs` `rank`). Failed before for the reader (`YourTurn` at 5000, not `Working` at 3000) and, with `scan` fixed alone, the same for `live_sessions`.
- `crates/core/tests/follower.rs::an_ended_mark_hides_only_the_process_that_ended` — note 29: a mark naming another pid leaves this one running (strip and status).
- `crates/core/tests/follower.rs::inference_when_claude_code_wrote_no_live_file` — `infer`'s four outcomes and `inferred: true`.
- `crates/core/tests/follower.rs::a_resumed_session_is_found_after_its_process_died` — FOL-3: a new `<pid>.json` for the same session is found after the cached one died.
- `crates/core/tests/follower.rs::the_newest_live_file_wins_by_updated_at_too` — FOL-15, both folder orders.
- `crates/core/src/paths.rs::tests::without_a_home_the_app_folder_is_never_in_claude_codes` — FOL-10 fallback.
- `crates/core/src/paths.rs::tests::a_files_two_times_come_from_one_read` — FOL-17: `times` equals `mtime`, birth > 0, missing → (0,0). Its temp folder, named by the pid only, is removed before it is made (issue 36; not seen failing: a left folder needs a pid met twice).
- `crates/core/src/paths.rs::tests::a_path_is_kept_with_slashes` — `slash` cases (Windows vs elsewhere).
- `crates/core/src/paths.rs::tests::a_canonical_folder_has_no_verbatim_prefix` — `canonical`.
- `crates/cli/tests/cli.rs::status_reads_the_live_file_and_the_end_of_the_log` — `ccboard status` through the live file (WORKING, NEEDS APPROVAL and exit codes).
- `crates/cli/tests/cli.rs::status_any_names_the_running_session_not_an_ended_hooked_one` — FLW-3 through `status --any`; `--session hooked` is not_running, not inferred, code 4.
- `crates/cli/tests/cli.rs::status_is_inferred_without_a_live_file` — `inferred: true`, code 1.
#### Shares
- `<app dir>/sessions/<id>.json` (pointer), `<app dir>/sessions/<id>.ended` (mark), `<app dir>/wake` — written by F-08 (`crates/cli/src/hook.rs`), read here; rows in `crates/core/src/footprint.rs:83,89,95,221,227,233` (F-37).
- `<claude dir>/sessions/<pid>.json` — read by `status.rs` and `locator.rs::live_entries`; the hub polls `live_sessions` once a second for the `live` frame (F-28/F-42, DECISIONS 3.2).
- `LiveStatus`/`LiveState` — `Batch.status` (F-07), `TrayInfo.state` (F-32, `crates/core/src/shell.rs:105`), the `status` frame (F-29), `Notifier` (F-13).
- `LiveSession.turns/cost_usd/title` — filled by the hub for Home's cards (F-43, note 35).
- `follow.on_new_session` / `follow.on_session_end` keys (`crates/core/src/follow/mod.rs:17-20`) — stored by F-24, read by the board's follow policy (F-42).
- `encode_project` — used by the hook's `previous_session` (F-08), `has_log`, and the CLI's tests.
- `paths::slash`/`canonical` — path text normalisation shared with F-04 (`state::turns::normalize`), F-66 (`project.rs`), F-71 (git), the hub's project key.
- `pid_alive` via `sysinfo` — same crate as F-31 (system sample) and `ccboard ps`.
#### Not covered
- SPEC 7.2's exact order "pointer → live process → newest .jsonl" is not what the code does for a project: `poll_project` takes the **most recently active** candidate across all three sources (locator.rs:236), with the source only labelling it. No test asserts source precedence; `live_session_file` and `pointer_for_resumed_session_switches` pass because of times, not order. The SPEC sentence is stale, not the code (FOL-1/FLW-3 moved it); FEATURES should point at DECISIONS.
- Pointer `cwd` compared as text (locator.rs:330, :399) against a **canonicalised** project (locator.rs:160): on macOS a project under `/tmp/x` canonicalises to `/private/tmp/x` while Claude Code's `cwd` says `/tmp/x` → the pointer and the live file are not matched; only the encoded log folder (`project_dir` falls back to `learn_cwds`, which compares the same text) saves it. Not tested; a symlinked project folder likely loses `Source::Pointer`/`Live` candidates.
- Two live sessions in one folder, both started before the locator: the first look takes the most active; neither takes over later (no `started > locked_at`). Tested only across folders (`any_takes_the_more_recently_active_of_two_running_sessions`), not within one project.
- A pointer file without `transcript_path` (malformed, or a hand-written one): never swept — `gone()` (locator.rs:303) needs `transcript` to be Some. Harmless clutter.
- `learn_cwds` (locator.rs:474) skips a dir already in `dir_cwd`: a project folder whose newest log's `cwd` later changes (a folder renamed and reused) keeps the first mapping for the process's life.
- `Target::Explicit` with a prefix matching nothing: `explicit()` is re-run on **every** poll (locator.rs:192), each doing a `read_dir` of every project folder (`by_prefix`). Once a second per entry; bounded by the number of project folders; not tested for cost.
- `Target::Any` after `live_seen` never re-picks even if the picked log is deleted (locator.rs:555). Intended by FLW-3 ("the window's choice"); nothing tests the deleted-log case.
- `interpret` (status.rs:256) reads the pid with `as u32` (truncation) where every other site uses `try_from`. A pid > u32::MAX is not real; cosmetic.
- `read_live` returns `Some(Live::Dead)` for a file naming the session with **no** `pid` field (status.rs:222-225) → `LiveStatus::default()` (NotRunning). A live file without a pid is treated as dead, not as "unknown, infer". LOG_FORMAT says the pid is always there; untested.
- `poll_project` line 238 `best.unwrap()`: safe (candidates non-empty, partition is total), but a panic path by construction.
#### Findings for changes.md
- **Doc comment split** — `crates/core/src/follow/status.rs:333-336` is the doc of `live_sessions` but sits on `has_log`; `status.rs:354` ("(the newest file's).", since issue 39 "(the file [`rank`] puts first, as the status reader takes it).") is the tail of that sentence on `live_sessions`. `cargo doc` shows nonsense on both. Nice to have.
- **Symlinked project folders** — see Not covered (locator.rs:160 vs :330/:399): the target is canonical, the pointer/live `cwd` is Claude Code's text. `slash()` is applied to both but not `canonical()`. Should fix (or document): compare after canonicalising the pointer's `cwd` once per pointer (cached with the parse), or compare the encoded names.
- **SPEC 7.2 is stale on the order of sources** (see Not covered). Doc change, nice to have.
- `Watch::new`/`Watch::wait` (watch.rs:46-86) have no caller outside `crates/core/tests/follower.rs` (the hub uses `watch_into`, hub.rs:697). Dead public API or test-only; nice to have (move to `#[cfg(test)]`-adjacent or document as the CLI's helper).

### F-06 Tailing a live log: file watching, polling, the wake file, a replaced file

<!-- FOL -->
#### Promise
SPEC 6 step 2 (notify or 1 s polling, read from the saved offset, complete lines only, a
partial last line waits), 7.2 (`Tailer`, replaced/truncated detection; the wake file's mtime
change triggers an immediate status read), 7.8 (the hook touches `<app dir>/wake`). DECISIONS
1.5 (inode on Unix; `Watch` on the log folder, Claude's sessions folder and the app folder),
2026-12-03 Windows entry (file index via `winapi-util`; NTFS creation time cannot), review
FOL-6 (a read of 0 bytes is never `more`), 2026-12-02 review (`more: false` when the log is
gone). Beyond SPEC: `CHUNK` 4 MB per poll (tailer.rs:10), `end_offset` for `tail: true`.
#### Code (FOL)
- `crates/core/src/follow/tailer.rs:10` `CHUNK` — 4 MiB per poll.
- `crates/core/src/follow/tailer.rs:18` `struct Tailer` — `offset` (just after the last complete line), `reset`, `more`, `buf` (the partial line), `file_id`, `pace` (F-27).
- `crates/core/src/follow/tailer.rs:113` `Tailer::new`, `:118` `with_chunk` — at an offset; chunk size ≥ 1.
- `crates/core/src/follow/tailer.rs:194` `path` — the file.
- `crates/core/src/follow/tailer.rs:199` `Tailer::poll` — live path: stat; missing → `more=false`, nothing; a changed `file_id` or `len < read_pos` → `restart()` (offset 0, buf cleared, `reset=true`); nothing when `len == read_pos`; else `read_at` up to `chunk`, `more = more_after(...)`, lines via `take_lines`.
- `crates/core/src/follow/tailer.rs:234` `read_pos`, `:238` `read_at`, `:246` `take_lines`, `:259` `restart` — offset + buffered bytes; open-seek-read of one chunk; split at the last `\n`, keep the rest; start over.
- `crates/core/src/follow/tailer.rs:358` `file_id` (unix: inode), `:366` (windows: file index through `winapi_util`), `:374` (elsewhere: None, only shrinking is noticed).
- `crates/core/src/follow/tailer.rs:379` `end_offset` — offset after the last `\n` in the last 1 MiB (for `Options { tail: true }`).
- `crates/core/src/follow/tailer.rs:399` `more_after` — `got > 0 && read_pos + got < len` (FOL-6).
- `crates/core/src/follow/wake.rs:10` `struct Wake`, `:17` `new`, `:24` `path`, `:29` `fired` — remembers `<app dir>/wake`'s mtime; `fired()` is true once per mtime change (a missing file is mtime 0).
- `crates/core/src/follow/watch.rs:12` `POLL_FALLBACK` (1 s), `:15` `struct Watch`, `:24` `watch_into`, `:46` `Watch::new`, `:73` `Watch::wait` — `notify` recommended watcher on folders (non-recursive); `watch_into` sends `()` into a caller's channel (the hub's one shared wake channel, DECISIONS 2.2); `watching` false when any folder failed (the caller polls); `wait` caps the timeout at 1 s when not watching and drains coalesced events.
- `crates/core/src/follow/follower.rs:492` `Follower::read_status` — the status is read when due (`STATUS_EVERY`) **or** when `wake.fired()`; the inferred `since` is the log's mtime (`modified_ms`, follower.rs:671), kept while the inferred state is unchanged.
- `crates/core/src/follow/follower.rs:265` `poll_keeping` lines 272-278 — on `tailer.reset`, `Follower::restart()` and `batch.reset = true`, the chunk's events replace what was gathered.
#### Tests (FOL)
- `crates/core/tests/tailer.rs::missing_file_yields_nothing` — no file: empty, offset 0.
- `crates/core/tests/tailer.rs::only_complete_lines` — the partial line waits; offset after the last `\n`.
- `crates/core/tests/tailer.rs::returns_raw_bytes_for_byte_exact_mirroring` — a split inside a multibyte char comes out byte-exact.
- `crates/core/tests/tailer.rs::start_offset` — starts at the offset given.
- `crates/core/tests/tailer.rs::malformed_lines_pass_through_untouched` — non-JSON and empty lines are returned as-is.
- `crates/core/tests/tailer.rs::truncation_restarts_from_zero` — a shorter file: `reset`, restart at 0.
- `crates/core/tests/tailer.rs::replaced_file_restarts_from_zero` — a rename over the file (larger): `reset` by inode.
- `crates/core/tests/tailer.rs::large_file_is_read_in_chunks` — `with_chunk(10)` and `more` until done.
- `crates/core/tests/tailer.rs::a_log_that_vanishes_mid_read_leaves_nothing_more` — a removed file: empty, `more=false`.
- `crates/core/tests/tailer.rs::end_offset_is_after_the_last_complete_line` — 8 for `one\ntwo\nthr`; 0 for missing.
- `crates/core/src/follow/tailer.rs::more_tests::a_read_of_nothing_is_never_more` — FOL-6.
- `crates/core/tests/follower.rs::a_growing_log` — the partial line waits across polls; the completed line is turn 2.
- `crates/core/tests/follower.rs::file_system_notifications_report_a_growing_log` — `Watch::new` on the folder fires for an appended line (`watching` true), waited with a timeout.
- `crates/core/tests/follower.rs::truncation_sets_reset_and_starts_over` — `batch.reset && batch.replay`; events equal a fresh parse; history cleared.
- `crates/core/tests/follower.rs::a_replaced_file_starts_over` — rename of another fixture over the log: `reset`, then the new content.
- `crates/core/tests/follower.rs::the_follower_infers_from_its_log` — `touch_wake` makes a status read happen with a stopped clock; `since` is the log's mtime.
- `crates/core/tests/follower.rs::status_is_read_once_a_second_unless_woken` — `STATUS_EVERY` with a stepped clock; the wake file forces a read.
- `crates/core/tests/watchers.rs::an_open_prompt_on_a_risky_call_is_announced_once` — a wake touch (set mtime, FOL-19) makes the next poll re-read status without a second finding.
- `crates/cli/tests/cli.rs::notification_and_stop_touch_the_wake_file` — `ccboard hook` Stop creates `<app dir>/wake`, no pointer.
#### Shares
- `<app dir>/wake` — written by F-08 (`crates/cli/src/hook.rs:63` `wake()`, `write_atomic`), read by `Wake::fired`; the hub's `watch_into` also watches `dirs.app` (hub.rs:697-703) so the touch wakes the run loop (F-28).
- `Tailer.offset` → `Follower::read_bytes` (follower.rs:614) → the debug log heartbeat (F-36, note 20).
- `Tailer.reset` → `Batch.reset` → hub `switched()` (hub.rs:1663, 1869): every subscriber is re-greeted (F-28).
- `Tailer::poll` lines returned byte-exact → the recorder mirrors them into the archive (F-19) — the recorder tails the same file independently (`store/archive.rs`), see hand-offs.
- `winapi-util` (Windows only) — a dependency shared with `notify`, `walkdir`, `same-file` (DECISIONS 2026-12-03).
#### Not covered
- **Truncate-then-regrow on the same inode within one poll**: Claude Code never does this, but a log truncated and refilled past `read_pos` between two polls (tailer.rs:217) is read from the old offset: the tailer returns bytes from the middle of the new content as if appended. The adapter would count a `bad-json` line and continue. Undetectable without a content check; acceptable, undocumented.
- **A last line longer than 1 MiB without a newline** (tailer.rs:391-394): `end_offset` returns `size - 1 MiB`, mid-line; `Options { tail: true }` then starts the tailer there and the first line fed is a fragment → one `bad-json` skipped count. Rare; not tested.
- `Watch`'s `watching == false` path (a folder missing, e.g. `<claude dir>/sessions` before Claude Code ever ran): `wait` caps at 1 s — not tested; the hub's `watch_into` only logs it (hub.rs:705).
- `Watch`/`watch_into` on a folder that **appears later** (the sessions folder created after the hub started): never watched; the 1 s tick covers it. Not tested.
- Windows `file_id` opens the file on every poll (tailer.rs:367); the comment claims sharing is fine. Not exercised on CI beyond the whole suite passing.
- Non-Unix, non-Windows: only shrinking is noticed (tailer.rs:374) — a replaced file of equal or greater size is read from the old offset. No target of ours.
#### Findings for changes.md
- None blocking. `end_offset` mid-line start (above) is nice to have: scan back further or fall back to 0 when the last MiB has no newline.

### F-07 The follower: catch-up, batches, history on demand, memory bounds

<!-- FOL -->
#### Promise
SPEC 6 ("Replay" paragraph: a log with content is read first and marked `replay: true`), 7.2
(`Follower` emits `Batch{events, replay, status, state_deltas}` in SPEC 6's words; the struct's field is `deltas`, beside `reset`, `meta_changed` and `read`: `follow/follower.rs:31-46`), E.3 (history on demand).
DECISIONS 2.2 (a turn no longer in memory is read again from the log, from its offset; B.7),
9.7/9.7a (`catch_up` keeps no batch; `HISTORY_MAX_BYTES` 24 MB), review FOL-2 (a turn whose
start was dropped is not served from the ring), ADP-5/ADP-13 (a reread starts a turn back or
at the oldest waiting call), PRO-6 (`RereadPlan` runs off the hub lock), PRO-12
(`events_of_turn` copies nothing past the turn), FOL-7 (injectable clock). Beyond SPEC: the
bounds (follower.rs:20-27), `Options { tail }`, `reset`, `meta_changed`, `read` in the batch,
`doing()`/`waiting_on()`, the "awaiting your approval" synthetic finding (follower.rs:420).
#### Code (FOL)
- `crates/core/src/follow/follower.rs:20` `HISTORY_MAX` (20,000 events), `:23` `HISTORY_MAX_BYTES` (24 MiB as JSON), `:25` `MAX_READ_PER_POLL` (64 MiB), `:27` `STATUS_EVERY` (1 s).
- `crates/core/src/follow/follower.rs:31` `struct Batch` — `events`, `replay`, `reset`, `status`, `meta_changed`, `read`, `deltas`.
- `crates/core/src/follow/follower.rs:50` `struct Options` — `tail: true` starts at the end after parsing the history silently.
- `crates/core/src/follow/follower.rs:56` `struct Follower` — session, adapter, tailer, `StatusReader`, `Wake`, last `LiveStatus`, clock, `replaying`, `seek_to`, `answered`, the ring (`history`, `sizes`, `bytes`, `dropped`), `State`, `Watchers`, `announced`, `turn_starts`, `call_turns`.
- `crates/core/src/follow/follower.rs:98` `struct TurnStart` — `turn`, byte `offset`, `lines` before it, `waiting_since` (ADP-13).
- `crates/core/src/follow/follower.rs:112` `struct Reread`, `:123` `struct RereadPlan`, `:132` `RereadPlan::run` — opens the log at `from.offset`, resumes an adapter at `from.turn - 1` / `from.lines`, reads to `end` or until `meta().turns > turn`, keeps events of `turn` except `TodoUpdate` (ADP-5).
- `crates/core/src/follow/follower.rs:172` `Follower::new`, `:180` `with_clock`, `:186` `with_tailer` — construction; `Watchers::with_rules(&dirs.app)`; with `tail`, `parse_history(end_offset)` then a tailer at that offset.
- `crates/core/src/follow/follower.rs:227` `parse_history` — reads the whole file once, feeds the adapter and watchers, applies state, remembers; returns nothing to the caller.
- `crates/core/src/follow/follower.rs:246` `poll`, `:255` `catch_up`, `:265` `poll_keeping` — one poll reads chunks until `!more` or 64 MiB; per chunk: feed (each line's events, then the watchers' findings for them: issue 39, they were added once per chunk), (seek stop), remember, apply; `replay = replaying` before the flip; `replaying = false` once `!more`; then `read_status`, `awaiting`, `set_skipped`, `set_rules_problem`, `meta_changed`. `catch_up` loops `poll_keeping(false)` while replaying (keeps no events/deltas).
- `crates/core/src/follow/follower.rs:340` `feed` — one line to the adapter, tracking `call_turns` and pushing a `TurnStart` when `meta().turns` grew (with `waiting_since` = min turn of calls the adapter still waits for); then `watchers.feed` on the line's events, its findings added right after them (issue 39; owner, 2026-12-22), for `parse_history` and `poll_keeping` alike.
- `crates/core/src/follow/follower.rs:373` `turn_start`, `:392` `reread_turn`, `:400` `reread_plan` — turn 0 starts at 0; binary search otherwise; the plan reads from `min(turn-1, waiting_since)`'s start to the next turn's start.
- `crates/core/src/follow/follower.rs:420` `awaiting` — when `live.state == NeedsApproval` and the newest pending Bash call is in `watchers.risk.risky`, one synthetic `Finding` (`AWAITING_APPROVAL` text, the rule's text as detail) per call id (`announced`).
- `crates/core/src/follow/follower.rs:446` `restart` — new adapter, cleared turn starts, ring, state, `Watchers::default()` keeping only `risk.rules`, `announced`, `answered`; `replaying = true`.
- `crates/core/src/follow/follower.rs:463` `remember` — tracks `answered` (a final non-error `AssistantText` sets it; prompt/call/result/thinking clear it); pushes each event with its `json_size`, dropping the oldest while over either bound (one event always stays).
- `crates/core/src/follow/follower.rs:492` `read_status`, `:515` `facts` — see F-06; `LogFacts` from the adapter's pending calls and `answered`.
- `crates/core/src/follow/follower.rs:525` `doing`, `:535` `waiting_on` — newest pending call's summary; the newest open `AskUserQuestion` else the newest pending call's id.
- `crates/core/src/follow/follower.rs:542` `session`, `:547` `adapter`, `:583` `watchers_mut`, `:588` `state`, `:593` `state_mut`, `:598` `live`, `:603` `replaying`, `:608` `history`, `:614` `read_bytes`, `:619` `kept`, `:624` `kept_bytes`, `:630` `dropped` — accessors.
- `crates/core/src/follow/follower.rs:637` `events_of_turn` — the ring's events of a turn, `None` when absent or when it is the oldest kept turn after drops (FOL-2); copies nothing past the turn (PRO-12); `limit`.
- `crates/core/src/follow/follower.rs:654` `json_size` — serde size via a counting `Write`.
- `crates/core/src/follow/follower.rs:671` `modified_ms` — a file's mtime in ms.
#### Tests (FOL)
- `crates/core/tests/follower.rs::replay_equals_feeding_the_adapter_directly` — first batch `replay: true`; the events and the ring equal a direct parse; `replaying()` false after.
- `crates/core/tests/follower.rs::replay_in_small_reads_gives_the_same_events` — 512-byte chunks give the same events.
- `crates/core/tests/follower.rs::tail_skips_the_history_but_keeps_turn_numbers` — `tail: true` returns nothing but the next prompt is turn N+1.
- `crates/core/tests/follower.rs::events_of_turn` — turn 2 only, `limit`, a missing turn is None.
- `crates/core/tests/follower.rs::batches_carry_state_deltas` — a `turns` delta in the first batch; 3 turns in state.
- `crates/core/tests/follower.rs::skipped_counts_reach_the_caller` — `adapter().skipped().total() > 0` on drift.jsonl.
- `crates/core/tests/follower.rs::a_turn_is_read_again_from_where_it_starts` — B.7: every turn's reread equals the direct parse minus `TodoUpdate`; turn 1 reads under a third of the file; a `tail` follower knows earlier turns.
- `crates/core/tests/follower.rs::the_history_is_bounded_by_bytes_too` — 9.7a: kept ≤ 24 MiB, `kept_bytes` exact, `dropped` count, the newest kept, turn 1 comes back by reread; a small log drops nothing.
- `crates/core/tests/follower.rs::a_turn_whose_start_was_dropped_is_reread_from_the_log` — FOL-2: the cut oldest turn is None from the ring; the reread is whole (10 events); the next turn is served.
- `crates/core/tests/follower.rs::a_reread_turn_is_the_live_turn` — ADP-5: a result in the turn after its call, and a TaskUpdate, reread as live.
- `crates/core/tests/follower.rs::a_reread_turn_knows_a_call_made_two_turns_before` — ADP-13: two queued prompts; the result's `tool` is Bash in the reread.
- `crates/core/tests/follower.rs::catching_up_leaves_the_follower_as_polling_does` — 9.7: `catch_up` leaves ring, dropped/kept bytes, every slice snapshot, pending ids and `turn_start(2)` equal to a poll loop, on four fixtures.
- `crates/core/tests/follower.rs::a_finding_sits_right_after_the_event_that_caused_it` (issue 39) — two turns, the first with `git push --force`: the finding is third, at its call's line and turn, before the result and the second turn; the same in the batch, in the ring, in turn 1's kept events (`events_of_turn(1)`: four events, the finding among them) and in the ring after a start at the log's end (`tail`). Failed first on the batch (the finding last). `tests/fixtures/frames/claims.json` was regenerated with the change (the two claim findings next to their lines, `tail_seq` 6 → 12).
- `crates/core/tests/follower.rs::the_follower_infers_from_its_log` — `doing()` is `$ make` then `""`; `since` from mtime; an unchanged inferred state keeps its start.
- `crates/core/tests/watchers.rs::an_open_prompt_on_a_risky_call_is_announced_once` — the `awaiting your approval` finding once, by call id.
- `crates/core/tests/replay_speed.rs::replay_of_a_220_mb_log` *(bench, `#[ignore]`)* — 30,000 lines replay under `budget(2.0)` s.
- `crates/core/tests/replay_speed.rs::history_of_turn_1_of_a_220_mb_log_in_under_200_ms` *(bench, `#[ignore]`)* — B.7: `reread_turn(1)` gives 3 events under 200 ms.
- `crates/core/tests/replay_speed.rs::a_first_subscription_to_a_220_mb_log_stays_small` *(bench, `#[ignore]`)* — the hub's first page on a big log grows RSS by under 250 MB (9.7c, PRO-4).
- `crates/core/tests/memory_owners.rs::where_the_memory_goes_when_a_big_session_is_opened` *(bench, `#[ignore]`, prints only)* — the live heap per stage of a follower and a hub greeting.
- `crates/core/tests/watchers.rs::a_rule_turned_off_stays_off_after_the_log_is_replaced` — `rules.git-push-force.level` off and `secrets.enabled` false; the log truncated to its first line (`batch.reset`), then written again: no `git-push-force` finding before or after (changes.md A5).
#### Shares
- `Batch` → hub `tick` per entry (hub.rs:1658-1680): `events`/`deltas` become `events`/`state` frames (F-28/F-29), `status` the `status` frame and `set_tray` (F-32), `reset` → `switched` re-greeting, `meta_changed` the `session` frame.
- `Follower::events_of_turn` / `reread_plan` — the hub's `history` answer (hub.rs:1388-1400) for F-47 and E.3; `RereadPlan::run` executes off the lock (PRO-6).
- `Follower::doing`/`waiting_on`/`live` — the hub's status frame and tray text (hub.rs:1965-1973, 2094) for F-32/F-65.
- `watchers_mut().configure(...)` — the hub applies `WatchConfig` on build (hub.rs:723, 1336) and on a `settings_put` touching a watcher key (hub.rs:741, requests.rs:171) — F-09..F-12, F-24.
- `State::set_skipped` / `set_rules_problem` (follower.rs:327-330) — the errors slice (F-64) gets the adapter's skipped counts and `rules.toml`'s error.
- `AWAITING_APPROVAL` (`crates/core/src/model.rs:400`) — written here (follower.rs:431), read by `notify.rs:415` (F-13: the approval notification carries "a dangerous command"), `state/questions.rs:89` (F-65), `state/errors.rs:228` (F-64 drops it).
- `ClaudeAdapter::resume`, `pending_ids`, `pending_calls`, `lines_seen`, `meta()` — F-01/F-02/F-03's API this file leans on.
- `Watchers::with_rules(&dirs.app)` → `<app dir>/rules.toml` (F-09).
#### Not covered
- `MAX_READ_PER_POLL` (64 MiB) stopping a poll with `more` still true: no test reads more than 64 MiB in one poll; the loop condition at follower.rs:307 is exercised only by the bench tests.
- `meta_changed`: nothing asserts it flips when a title appears.
- `Batch.read` on a reset poll: the chunk read before the reset is counted (follower.rs:279-280) and so is the new content — the heartbeat's "behind by" would be off for one tick. Cosmetic.
- `events_of_turn(0, ...)`: turn 0 (before any prompt) is served from the ring when present; a fixture starting with non-prompt lines would exercise it. Untested.
- `catch_up` on a **paced** follower (hub.rs:723 does this for every replay): with speed > 0 the first `due()` returns only the lines due at t=0 and `more=false`, so `replaying` flips false at once and the greeting carries almost nothing; with speed 0 everything. Intended; the bench `a_paced_replay_of_a_220_mb_archive_starts_in_under_2_s` only covers speed 0.
- `awaiting()` with the newest pending Bash call not risky but an older one risky: nothing is announced (it looks only at the newest Bash call, follower.rs:425). A permission prompt is for the newest call in practice; fine.
- `remember`'s `answered`: `Thinking` clears it (follower.rs:470) — an answer followed by a thinking block in the same message would infer Working, not YourTurn. Inference-only path; untested.
#### Findings for changes.md
- **`Follower::restart` keeps the watchers' overrides and switches** — fixed (changes.md A5, 2026-12-11): `crates/core/src/follow/follower.rs:446` `restart` starts the watchers over and puts back the rules file, `RiskWatch.overrides` (note 7) and `Watchers.on`; before, a rule the user turned off fired again after Claude Code truncated or replaced the log. Test: `crates/core/tests/watchers.rs::a_rule_turned_off_stays_off_after_the_log_is_replaced`.
- `Follower::seek` on a live (unpaced) follower sets `seek_to` (follower.rs:566) while `tailer.rush()` is a no-op; `seek_to` then clears itself when the turn arrives. Harmless; nice to have a guard (`replay_state().is_none()` → return).

<!-- PRO -->
_PRO: The follower: history on demand, snapshot chunks, more (hub half)_

#### Promise
SPEC 8 step 4 and E.3; PROTOCOL.md `subscribe.history: "all"|"tail"|number`, `snapshot{events, more, tail_seq, before?}` (newest 2,000 = `FIRST_PAGE`, 9.7b; `before` on the last chunk), `history{sub, turn}` → `events{history: true, more?, turn}` in ~1 MB chunks (an event larger alone), review PRO-4 (the first page starts on a turn's first event), PRO-6 (a turn not kept is read again on a worker), PRO-9 = BRD-7 (an empty answer names its turn), PRO-14 (one `state` frame per slice per tick), 9.7 (frames serialized one at a time).
#### Code (PRO)
- `hub.rs:40/43` `CHUNK_BYTES`, `FIRST_PAGE`; `hub.rs:648` `fn chunks`.
- `hub.rs:2291` `fn greeting` — `session`; `wanted` = 0 for `"tail"`, N for a count, `FIRST_PAGE` else; `skip` moved back to the oldest page turn's first event when `whole_turn`; `tail_seq` = the newest kept seq; `before = skip + f.dropped()`; the page in chunks under `CHUNK_BYTES`, each emitted before the next is cloned; every `SLICES` snapshot.
- `hub.rs:1364-1381` `greet` — each frame serialized as made, then `send_text`.
- `hub.rs:419-438` `receive` `History` — `history_plan` (the turn is not kept but can be reread) → the `ccboard-history` thread runs `plan.run()`, sends `(id, sub, turn, events)` on `history_tx` and wakes; `hub.rs:1446-1448` `tick` drains it to `send_history`.
- `hub.rs:1386` `history_plan` — None when the turn is kept (answered under the lock) or was never seen.
- `hub.rs:1394` `Inner::history` — `events_of_turn(turn)` or empty → `send_history`.
- `hub.rs:1405` `send_history` — `chunks(events)` → `Events{history: true, more: i+1<n, turn: Some(turn)}` each.
- `hub.rs:1426` `state_get` — one slice's snapshot or `error no_slice`.
- `hub.rs:1908` `send_batch` — live `events` in chunks (`replay` flag = catching up), then `coalesce`d deltas, one `state` per slice.
- `hub.rs:1641-1665` `tick_entry` — `f.poll()`; `batch.reset` → `switched` (a replaced log).
#### Tests (PRO)
- `tests/hub.rs::history_and_state_on_demand` — `history turn 2` → `history: true`, events that are not empty and all of turn 2 (an answer with no events passed before: issue 36, seen failing on a turn that does not exist); `state_get turns`; `state_get nope` → `error`.
- `tests/hub.rs::history_tail_and_counts` — `"tail"` → empty snapshot with `tail_seq > 0`; `3` → three events.
- `tests/hub.rs::a_big_history_comes_in_chunks_under_a_megabyte` — 60 × 50 KB results → ≥ 3 chunks each < 1.1 MB, `more` true but last, 120 events in all.
- `tests/hub.rs::history_of_a_turn_no_longer_kept_reads_it_from_the_log` — turn 1 beyond `HISTORY_MAX` reread on a worker: same seq/turn as a fresh read; turn 101 too.
- `tests/hub.rs::live_events_and_deltas` — an appended call → `events[0].kind ToolCall`, `replay false`, `state calls upsert live1`.
- `tests/hub.rs::the_first_page_is_the_newest_events_and_says_how_many_came_before` — `FIRST_PAGE` events from `p300`; `before 300` on the last chunk only; `history 1` still answers `p0`; a short log: all, `before 0`.
- `tests/hub.rs::the_first_page_starts_on_a_turns_first_event` — the page's first event is a `UserPrompt`; `before + page == all`.
- `tests/hub.rs::a_history_answer_larger_than_one_chunk_says_more_until_the_last` — a 1.2 MB-answer turn: ≥ 3 `events` frames, `more` on all but the last (which has no `more` key), 4 events; a one-chunk answer has no `more`.
- `tests/hub.rs::a_history_answer_names_its_turn_even_when_empty` — turns 2 and 999 both answered with `turn`.
- `tests/hub.rs::deltas_of_one_poll_keep_the_order_new_entries_arrived_in`, `tests/hub.rs::one_big_poll_never_drops_a_client_that_keeps_up` — `coalesce` and the per-slice `deltas` frame.
- `tests/hub_slow_history.rs::a_blocked_reread_of_an_old_turn_does_not_delay_another_sessions_frames` — a reread blocked on a pipe; `receive` returns at once; the answer comes when the pipe opens, with `turn 1`. The test's `Release` opens and closes the pipe's writer end until that succeeds and then until it fails again (the reread read to the end), 10 s at most: one open that came before the reread's was lost, and this test timed out (issue 36). "Session b's frame" has 10 s (it was 3 s); not seen failing with the reread put back under the lock.
- `tests/hub_slow_history.rs::a_history_answer_that_comes_after_the_subscription_moved_on_is_dropped` — the reread of session a's turn 1 waits on a pipe, the subscription moves to session b, the reread ends: no `history` frame is sent (issue 38; `hub.rs` `Answer` carries the session, `tick` compares it). With the old `Release` it could pass without its reread; with the new one it was seen failing against a hub that sends the late answer anyway (issue 36).
#### Shares
- `Follower::{history, kept, dropped, events_of_turn, reread_plan, poll, catch_up}` and `RereadPlan::run` with F-07's follower half (FOL owns `HISTORY_MAX`/`HISTORY_MAX_BYTES`/`MAX_READ_PER_POLL`); `json_size` (`follow::follower`) for the chunk cut; `SLICES` and `State::snapshot` with F-04; `Inner.history_tx/rx` (F-28); the `snapshot`/`events`/`state` frames with F-41 (the board's routing, `before`, `more`).
#### Not covered
- A `history` request for a turn kept in memory *and* on the worker path at once (two requests for the same turn, one kept one not) is impossible by construction; two concurrent reread requests for the same turn from one client both spawn threads (no dedupe). Untested.
- `history` while the log is being replaced (`batch.reset`): the plan was made for the old file; the worker reads the new file at the old offsets. Edge, untested.
- `reread_plan` for a replay sub: the archived log is reread from its path; fine, untested.
- `state_get` for a slice during a Build (no follower) → silence. Untested.
- A `history` answer for a client that was dropped between the request and the tick: `send_history` → `send` → `clients.get` None → nothing. Fine, untested.
- `Snapshot.before` includes `f.dropped()` (events the ring forgot) — `history` can bring those back only if `reread_plan` knows the turn's offset (FOL's). Untested at the boundary.
#### Findings for changes.md
- `hub.rs:1658` `f.poll()` under the lock reads up to `MAX_READ_PER_POLL` (64 MB) and runs the adapter, watchers and state for it: by design since 9.7 (the catch-up moved off), listed under Lock-held work; a very busy log can still hold the lock for hundreds of ms a tick.
- Concurrent reread threads per client unbounded (nice to have): hub.rs:431-436.

#### Notes (interconnection)
`Follower` is the one object the hub holds per session (`Entry.follower`): select, notify, delete-refusal, tray and Home all identify "a session" by it. `restart()` on a replaced log rebuilds the watchers and loses the settings overrides (changes.md A5): the follower owns watcher state that F-09 to F-12 and F-24 set from outside. `poll()` runs under the hub lock by design (9.7); `MAX_READ_PER_POLL` is the bound.

### F-08 The hook: `ccboard hook`, `ccboard init`, Install hook… from the app

<!-- FOL -->
#### Promise
SPEC 7.8 (stdin JSON; SessionStart writes `<app dir>/sessions/<id>.json` with
`transcript_path`, `cwd`, `time`; Notification and Stop touch `wake`; exit 0, print nothing,
under 50 ms; opt-in `--carry-over`; the `settings.json` registration). DECISIONS 1.10 (`init`
registers the absolute path, keeps every existing setting and hook; the hook copies notes in
the database), B.8 (carry-over scans the whole log with two regexes), 9.6a (a hook is "ours"
only when the program is `ccboard`), FLW-1 (SessionEnd → `.ended`; `late` pointers never
rewritten; `registered()` names missing events), note 29 (`.ended` carries `pids`), review
SYS-16 (no pointer outside the folder), SYS-17 (no log read without `--carry-over`), SYS-10
(`init` replaces a stale path), SYS-4/FOL-5 (unreadable settings leave the file alone), FOL-8
(shell quoting), FOL-9 (`remove` keeps order and the user's empty entry), reread 1.10 (the 50 ms
bench).
Beyond SPEC: `EVENTS` has four events (hook_setup.rs:10); the pointer also carries
`session_id`, `source` and `late`; the mark is JSON `{time, pids}`; a subagent's event
(`agent_id`) writes nothing; carry-over only for `source` `startup`/`clear`.
#### Code (FOL)
- `crates/cli/src/hook.rs:21` `WAKE_EVENTS` — `Notification`, `Stop`.
- `crates/cli/src/hook.rs:24` `struct Args`, `:30` `run` — read all stdin; non-JSON or non-object → 0; wake events → `wake` + `record_late`; `SessionEnd` → `mark_ended` + `wake`; **anything else** → `record` (+ `carry_over`, printed only with `--carry-over`). Always returns 0.
- `crates/cli/src/hook.rs:63` `wake` — `write_atomic(<app dir>/wake, now_secs)`.
- `crates/cli/src/hook.rs:72` `text`, `:81` `session_id` — a non-empty string field; the id from `session_id` else the transcript's stem, refused with `/`, `\` or `..` (SYS-16); None for a subagent (`agent_id`).
- `crates/cli/src/hook.rs:93` `pointer`, `:102` `record` — needs `transcript_path` and `cwd`; writes the pointer atomically and removes `<id>.ended` (a resume).
- `crates/cli/src/hook.rs:119` `record_late` — a `late: true` pointer (no `source`) only when none exists.
- `crates/cli/src/hook.rs:139` `mark_ended`, `:155` `ANCESTORS` (4) — `{time, pids: ancestors(4)}` into `<id>.ended`; the pointer untouched.
- `crates/cli/src/hook.rs:165` `previous_session` — the newest other `.jsonl` of `projects/<encoded cwd>/`, or its archived copy when that is at least as long.
- `crates/cli/src/hook.rs:185` `carry_over` — only for `source` `startup`/`clear` and not a subagent: `copy_notes`, then with `--carry-over` the open to-dos as the fixed "Open to-dos carried over by ccboard…" text. The previous log is read from its end in blocks (`last_todos`: `TODO_BLOCK` 1 MiB first, then doubling, `TODO_TAIL` 64 MiB at most; issue 39, sweep 4 finding 10: the whole log was read at every start): the reading stops at a whole list (`TodoWrite`'s or a carried one); a task-tools list is read back to the log's start or to the cap. `copy_notes` takes the notes' own first "carried over" line away before it adds the new one (`without_carried_line`). `session_id` checks the id with `ccboard_core::paths::safe_id`, the hub's check (issue 39): no colon, no dot first.
- `crates/cli/src/hook.rs:230` `copy_notes` — `db::open_waiting(200 ms)`; copies the previous session's notes to the new id when the new one has none.
- `crates/core/src/hook_setup.rs:10` `EVENTS` — SessionStart, Notification, Stop, SessionEnd.
- `crates/core/src/hook_setup.rs:14` `struct Hook` — `command` (program path), `carry_over`, `missing` events.
- `crates/core/src/hook_setup.rs:26` `SHELL_CHARS`, `:32` `command_for` — single quotes on Unix for a path with shell characters (`'` as `'\''`), double quotes for a space (always the double form on Windows).
- `crates/core/src/hook_setup.rs:44` `snippet` — the four-event JSON, `--carry-over` on SessionStart when asked, `timeout: 5`.
- `crates/core/src/hook_setup.rs:62` `parse` — ours iff the command ends in ` hook`/` hook --carry-over` and the (unquoted) program's file name is `ccboard`/`ccboard.exe`.
- `crates/core/src/hook_setup.rs:91` `commands`, `:101` `has_ours` — the commands inside one entry; whether one is ours.
- `crates/core/src/hook_setup.rs:108` `merge` — adds our entry to every event that has none of ours; a non-object file/`hooks`/event list is replaced by an empty one; returns `changed`.
- `crates/core/src/hook_setup.rs:154` `registered` — the first of ours in `EVENTS` order, `carry_over` if any entry has it, `missing` = events with none of ours.
- `crates/core/src/hook_setup.rs:188` `remove` — strips our commands; an entry that held ours and is empty goes; an emptied event goes (`shift_remove`, FOL-9); `hooks` goes when empty and something changed.
- `crates/cli/src/init.rs:12` `struct Args` (`--carry-over`, `--print`), `:22` `hook_command` (`current_exe()`), `:29` `run` — prints the snippet; reads settings (`read_settings`); asks ("Add it now?" or "registered, but without X"); if `registered == wanted` says already registered; else `remove` then `merge` and `write_atomic_synced`; "Added to" / "The hook is updated in".
- `crates/cli/src/init.rs:95` `read_settings` — missing file → `{}`; any other read error or invalid JSON → an error and nothing written (SYS-4).
#### Tests (FOL)
- `crates/core/tests/hook_setup.rs::the_command_quotes_a_path_with_a_space` — plain path unquoted; a space → double quotes.
- `crates/core/tests/hook_setup.rs::parse_knows_ours_and_only_ours` — ours with/without carry-over; `my-guard hook`, `ccboard follow`, `say done` are not.
- `crates/core/tests/hook_setup.rs::merge_adds_every_event_and_keeps_the_users_own` — all four events added, the user's Stop and PreToolUse kept, idempotent.
- `crates/core/tests/hook_setup.rs::registered_reads_back_the_path_and_the_carry_over` — None for someone else's; path with a space and carry-over read back.
- `crates/core/tests/hook_setup.rs::remove_takes_ours_out_and_leaves_the_users_hooks` — exactly the user's settings back; `hooks` removed when only ours; a mixed entry keeps the user's command.
- `crates/core/tests/hook_setup.rs::a_settings_file_that_is_not_an_object_becomes_one` — null/array/string → object; `remove` leaves them; a non-list event is replaced (what `merge` does; `unmergeable` now names that shape, so the callers refuse the file first: issue 39).
- `crates/core/tests/hook_setup.rs::a_path_with_shell_characters_is_single_quoted_and_read_back` *(unix)* — FOL-8: `$`, `'`, backtick, `"`, `\` round-trip.
- `crates/core/tests/hook_setup.rs::remove_keeps_the_order_of_the_settings_and_the_users_own_empty_entry` — FOL-9.
- `crates/core/tests/hook_setup.rs::hooks_that_is_not_an_object` — FOL-12: `"hooks": 3` merged over; `registered` None; `remove` leaves it.
- `crates/core/tests/hook_setup.rs::an_event_whose_hooks_are_not_a_list_is_not_merged_over` (issue 39) — `{"hooks": {"Stop": {…}}}` and `{"hooks": {"SessionEnd": "mine"}}`: `unmergeable` is Some ("an event in its \"hooks\" is not a list"); an event that is none of the four (`PreToolUse`) is never looked at and `merge` keeps it.
- `crates/core/tests/hook_setup.rs::an_install_without_session_end_reports_it_and_merge_adds_only_that` — FLW-1: `missing: ["SessionEnd"]`; merge adds only that event.
- `crates/cli/tests/cli.rs::the_hook_writes_no_pointer_outside_its_folder` — SYS-16: `../escaped`, `a/b`, `..\c` write nothing.
- `crates/cli/tests/cli.rs::the_hook_is_silent_and_always_exits_zero` — valid payload, `not json`, empty, array, `{"cwd": 5}`: exit 0, no stdout/stderr; the pointer has `session_id` and `source`.
- `crates/cli/tests/cli.rs::the_hook_answers_in_under_50_ms` *(bench, `#[ignore]`)* — SPEC 7.8's 50 ms (`budget(0.05)`) for start, Stop, SessionEnd and garbage.
- `crates/cli/tests/cli.rs::notification_and_stop_touch_the_wake_file` — Stop creates `wake`, no `sessions/`.
- `crates/cli/tests/cli.rs::a_stop_writes_a_late_pointer_once_and_never_rewrites_it` — FLW-1: `late: true` once; later Stop/Notification leave the mtime; a SessionStart pointer is neither rewritten nor marked late; a subagent's Stop writes nothing.
- `crates/cli/tests/cli.rs::session_end_writes_its_mark_and_leaves_the_pointer` — `{time, pids}` with this process among the pids; the pointer unchanged; a mark without a pointer; none for a subagent or a bad id; a resume removes the mark.
- `crates/cli/tests/cli.rs::a_subagent_start_writes_no_pointer` — `agent_id` → nothing.
- `crates/cli/tests/cli.rs::carry_over_prints_the_previous_sessions_open_todos_only_when_asked` — nothing without the flag; the header and `- [in_progress] Ship it` with it; nothing on `resume`.
- `crates/cli/tests/cli.rs::without_carry_over_the_hook_copies_the_notes_and_reads_no_log` *(unix)* — SYS-17: the previous log is a FIFO; the hook returns and the notes are copied.
- `crates/cli/tests/cli.rs::carry_over_of_a_20_mb_log_is_fast` — B.8: under 50 ms in release (5 s debug).
- `crates/cli/src/hook.rs::tests` (issue 39; sweep 4, finding 10) — `a_whole_list_is_found_from_the_end_of_the_log`: 4 MiB of other lines, a `TodoWrite` list, 100 KB more: the same answer as the whole log gives, with less than a quarter of the bytes read (all 4,321,593 were read before); `no_more_than_the_cap_is_read`: with a cap of 256 KiB no more is read, a task-tools list made further back is not carried, the log's last time still is. Both seen failing before, on the read moved behind a reader. `the_task_tools_list_is_read_back_to_its_first_line` and `a_log_shorter_than_a_block_and_an_empty_one` passed before and after.
- `crates/cli/tests/cli.rs::carried_notes_start_with_one_carried_over_line` (issue 39) — notes carried from a session that had carried them begin with one "carried over" line (two before).
- `crates/cli/tests/cli.rs::the_hook_refuses_an_id_with_a_colon_or_a_leading_dot` (issue 39; sweep 4, finding 16) — `.x`, `C:x`, `a:b` as session ids write no `<id>.json` and no `<id>.ended` (all six were written before; `paths::safe_id`, shared with the hub).
- `crates/cli/tests/cli.rs::the_debug_log_is_written_only_when_asked` — includes: `ccboard hook` with `CCBOARD_DEBUG=1` writes no debug line (B.1).
- `crates/cli/tests/cli.rs::init_asks_then_adds_the_hooks_once` — `n` changes nothing; `y` adds all four and keeps the user's Stop hook; a second run says already registered.
- `crates/cli/tests/cli.rs::init_offers_session_end_to_an_install_without_it` — the "registered, but without SessionEnd" prompt; `updated`.
- `crates/cli/tests/cli.rs::init_updates_a_stale_path_and_adds_carry_over` — SYS-10: a stale `/old/place` path replaced; `--carry-over` added; then already registered.
- `crates/cli/tests/cli.rs::init_changes_nothing_when_the_settings_cannot_be_read` *(unix)* — SYS-4: mode 000 → non-zero exit, file untouched.
#### Shares
- `<app dir>/sessions/<id>.json`, `<id>.ended`, `<app dir>/wake` — the files F-05/F-06 read (locator.rs:283, status.rs:21, wake.rs:18); footprint rows (F-37).
- `write_atomic`/`write_atomic_synced` from `store::archive` (F-19) — the hook's and `init`'s writes.
- `db::open_waiting`, `notes::notes_get/notes_set` (F-23) — the notes carry-over; `archive_dir` (F-19) for the archived previous log.
- `adapter::claude::last_todos_in_log` (F-01/F-62) — the to-do carry-over text, whose header "Open to-dos carried over by ccboard" the adapter recognises (DECISIONS 1.4).
- `hook_setup::{snippet, merge, remove, registered, parse, command_for}` — the desktop app's Help → Install/Update/Remove hook… (F-33, `app/src-tauri`), which writes `settings.json` itself; `registered().missing` drives "Update hook…" (FLW-1).
- `follow::status::ancestors` (F-05) — the pids in the mark.
- `encode_project` (F-05) — `previous_session`'s folder.
#### Not covered
- An unknown or missing `hook_event_name` writes nothing (changes.md B18): `run` (`hook.rs:54-58`) records only for `SessionStart`; `crates/cli/tests/cli.rs::the_hook_is_silent_and_always_exits_zero` sends `PreToolUse` and a null name and finds no pointer. Not covered: whether an older Claude Code sends a start with no name (it would no longer be recorded).
- SPEC 7.8's pointer field `time` is written (`now_secs`); nothing reads it (the locator uses the file's mtime). Untested, harmless.
- The hook's exit-0 promise when stdout is closed (`println!` panics on a broken pipe): `carry_over` prints only with the flag; a closed stdout under Claude Code is not a real case. Untested.
- `carry_over` with `previous_session` pointing at an **archived** copy longer than the live one (hook.rs:175): tested only in the live-file branch.
- `copy_notes` when the database is locked for over 200 ms: returns silently (hook.rs:236). Not tested.
- `init` when `current_exe()` fails: falls back to the bare `ccboard` (init.rs:25) — hooks may not have PATH (DECISIONS 1.10 says that is why the absolute path is used). Untested; the fallback contradicts the stated reason but is the only option.
- `init --print` is not tested.
- `command_for` on Windows with a path containing `"`: unquotable (hook_setup.rs:35-36); not reachable on real paths.
#### Findings for changes.md
- `the_hook_answers_in_under_50_ms` is `#[ignore]`: SPEC 7.8's time budget has no companion work-based test in `make test` (owner's note 3 asks for one). Nice to have: a unit test on the amount of work (bytes read, files touched) per event.

<!-- SYS -->
_SYS: The hook: Install hook… from the app (app half)_

#### Promise
SPEC 3.6 Help "Install hook… — step 9.6, optional", DECISIONS 2026-12-02 · 9.6a (ours =
`… hook` or `… hook --carry-over` with program file name `ccboard`; `command_for` quotes),
9.6b (the sidecar `Contents/MacOS/ccboard` next to `ccboard-app`), 2026-12-05 · follow FLW-1
(`registered()` names missing events; an old install is offered Update hook…), owner's note 9
(the outside-Applications warning), reviews SYS-2 (no bundled command → refuse), SYS-6 (App
Translocation → refuse), SYS-8 (`apply` tested), SYS-9 (a bare `ccboard` is not "moved"),
SECURITY "What it writes" row for `~/.claude/settings.json` (only after yes; atomic; other
hooks stay). Code promises the docs do not say: one start-up notification when the hook
points to a gone program or lacks an event; two questions (what runs; carry to-dos over?).

#### Code (SYS)
- `app/src-tauri/src/todo_menu.rs` (issue 9) — Help → "Turn on / Turn off Claude Code's to-do tools…": `ID` `menu:todo-tools`; `label` by `hook_setup::todo_tools` (`On` → Turn off, else Turn on); `act` says and stops on a value that is not ours, else shows `question` (the exact line and the file), and on yes `apply` on a thread (read again, `hook_setup::set_todo_tools`, written with `hook_menu::write_at` only when something changed), a notification, the label refreshed. Core: `crates/core/src/hook_setup.rs` `TODO_VAR`, `TodoTools`, `todo_tools`, `set_todo_tools` (pure; refuses a non-object file or `env`, and a value that is not `"1"`). Tests: `todo_menu.rs::tests::{the_label_follows_the_setting, on_writes_the_one_line_and_off_takes_it_out_again, what_the_user_wrote_is_left_byte_for_byte, the_question_shows_the_exact_line_and_the_file}` (on and off through real files in a temp folder; a value that is not ours, an `env` or a root that is no object and a file that is no JSON left byte for byte), `crates/core/tests/hook_setup.rs::the_to_do_tools_setting_is_one_line_added_and_taken_out_again`, `::the_to_do_tools_setting_never_replaces_what_the_user_wrote`. Not reached: the dialog and the click (the owner's check); that Claude Code then has the tools (its documentation, read 2026-12-15).
- `app/src-tauri/src/hook_menu.rs:22` `ID` — `menu:hook`.
- `app/src-tauri/src/hook_menu.rs:26` `State` / `:37` `state` / `:46` `label` — Missing → "Install hook…", Elsewhere (other path or missing events) → "Update hook…", Here → "Remove hook…".
- `app/src-tauri/src/hook_menu.rs:57` `moved` — an absolute registered program that does not exist.
- `app/src-tauri/src/hook_menu.rs:62` `settings_path` / `:68` `read` / `:72` `read_at` / `:85` `write_at` — `<claude dir>/settings.json`; a missing file is `{}`; unreadable or not JSON is an error (nothing written); `write_atomic_synced`.
- `app/src-tauri/src/hook_menu.rs:95` `program` — `menu::hook_program(current_exe)`.
- `app/src-tauri/src/hook_menu.rs:105` `refusal` — `/AppTranslocation/` in the exe path, or no bundled `ccboard` → a notification, nothing written.
- `app/src-tauri/src/hook_menu.rs:121` `outside_applications` — not under `/Applications` or `~/Applications` → the warning text (asks, does not refuse).
- `app/src-tauri/src/hook_menu.rs:130` `current` / `:139` `item` / `:145` `refresh` — the label from the file now; the item kept as managed state.
- `app/src-tauri/src/hook_menu.rs:167` `Change` / `:174` `apply` — read, `hook_setup::remove`, then `merge(snippet)` or nothing, write; the notification text.
- `app/src-tauri/src/hook_menu.rs:192` `finish` — `apply` on a thread, notify, `refresh`.
- `app/src-tauri/src/hook_menu.rs:203` `act` — Here → Yes/No "Remove…" → `finish(Remove)`; else `refusal` → notify and stop; on macOS `outside_applications` → "Install anyway"/Cancel → `ask_install`; else `ask_install`.
- `app/src-tauri/src/hook_menu.rs:252` `ask_install` — question 1 (the command, four events, "Nothing is sent to Claude"), question 2 (carry to-dos) → `finish(Install{carry_over, updating})`.
- `app/src-tauri/src/hook_menu.rs:295` `notice` / `:307` `check_moved` — at start on a thread: an info line for the debug log, and at most one notification (moved first, else missing events).
- `app/src-tauri/src/menu.rs:396` `hook_program` / `:407` `hook_command` — shared with F-33.

#### Tests (SYS)
- `app/src-tauri/src/hook_menu.rs::tests::the_label_follows_what_is_registered` — none → Install, another path → Update, ours → Remove.
- `app/src-tauri/src/hook_menu.rs::tests::an_install_without_session_end_is_offered_update_hook` — `missing == ["SessionEnd"]` → Update hook…; `notice` says update, or moved when the program is gone, or nothing when complete.
- `app/src-tauri/src/hook_menu.rs::tests::update_adds_session_end_to_an_old_install` — `apply(Install{updating})` fills the missing event and keeps the user's `say done` Stop hook.
- `app/src-tauri/src/hook_menu.rs::tests::a_settings_file_whose_hooks_is_not_an_object_is_left_as_it_is` — `apply(Install)` on `{"hooks": [...]}`, on a root array (issue 30) and on `{"hooks": {"Stop": {…}}}` (issue 39): an error that says nothing changed, the file byte for byte as it was.
- `app/src-tauri/src/hook_menu.rs::tests::install_is_refused_without_the_command_or_from_a_translocated_app` — `refusal` for no bundled command and for an AppTranslocation path; none for a normal app. Its temp folder is removed before it is made, as `moved_when_the_program_is_gone`'s (issue 36; not seen failing).
- `app/src-tauri/src/hook_menu.rs::tests::an_app_outside_applications_is_warned_about_before_installing` — a build folder warns; `/Applications` and `~/Applications` do not; another user's `Applications` and `/ApplicationsOld` warn.
- `app/src-tauri/src/hook_menu.rs::tests::install_writes_a_missing_file_and_remove_takes_only_ours_out` — install creates `.claude/settings.json`; remove leaves none of ours.
- `app/src-tauri/src/hook_menu.rs::tests::update_replaces_our_old_path_and_keeps_the_users_hooks` — `model` stays, the user's hook stays, our old path goes, ours is the new path.
- `app/src-tauri/src/hook_menu.rs::tests::a_file_that_is_not_json_is_left_as_it_is` — `{ not json` → error containing "is not valid JSON", the file unchanged.
- `app/src-tauri/src/hook_menu.rs::tests::moved_when_the_program_is_gone` — an existing path is not moved, a gone path is, a bare `ccboard` is not.
- `app/src-tauri/src/menu.rs::tests::the_hook_runs_the_command_next_to_the_app` — see F-33.
- **No automated test**: `act` (the dialogs and their order), `ask_install`, `finish`, `check_moved`, `item`, `refresh`, `read`/`settings_path` against the real `~/.claude` (rightly: tests never touch it).

#### Shares
- `ccboard_core::hook_setup::{snippet, merge, remove, registered, parse, command_for, Hook, EVENTS}` with F-08's CLI half (`crates/cli/src/init.rs`) and the core.
- `store::archive::write_atomic_synced` with F-19 (STO) and `init.rs:80`.
- The sidecar `Contents/MacOS/ccboard` with F-38 (Makefile `SIDECAR`, `tauri.sidecar.json`, `release.yml:52-60`).
- `menu:hook` id with F-33 (`APP_SIDE`).
- The debug log header line "the hook at start" with F-36.

#### Not covered
- The outside-Applications warning is gated `cfg!(target_os = "macos")` (`hook_menu.rs:227`): on Linux/Windows an app run from Downloads or a build folder installs with no warning. The decision text (note 9) is macOS-worded; say so or drop the gate.
- `refresh` → `item.0.set_text` runs on the spawned thread (`:198`), while `tray.rs:199-202` and `shell.rs:112-116` route `set_checked` to the main thread "as the menu wants". Whether Tauri's menu items may be mutated off the main thread is **verify first**; the inconsistency is visible.
- Sequence: Install clicked twice quickly → two `current()` reads → two dialog chains → two `apply`s → the second finds ours registered, removes and re-adds it: idempotent. Fine.
- Sequence: `~/.claude/settings.json` is a symlink → `write_atomic_synced` (core) keeps the link per SECURITY; not tested here (STO).
- Sequence: the hook was installed by `ccboard init` from a `cargo install` path → `state` sees another program → "Update hook…" and the start-up notification says "needs an update" only when events are missing (`notice` checks `moved` and `missing`, not Elsewhere). Right: two valid installs coexist in intent; the label says Update anyway.
- `check_moved` notifies at every start while the condition holds (no "do not tell me again"). Acceptable; by the module comment.

#### Findings for changes.md
- **Nice to have.** `hook_menu.rs:227`: the macOS gate on `outside_applications` leaves other platforms without the warning note 9 asked for; either widen the check (per-platform application folders) or state the macOS-only scope in help.
- **Nice to have.** `hook_menu.rs:198` mutates a menu item from a worker thread; move `refresh` under `run_on_main_thread` for consistency with `tray.rs:200` (**verify first** whether Tauri requires it).

### F-09 Risk rules: the built-in table, `rules.toml`, Settings → Advanced

<!-- FOL -->
#### Promise
SPEC 7.4 (pure watchers; rule tables verbatim from ccview), SPEC 12 (`rules.enabled`,
`rules.<name>.level` off/caution/danger with `<name>` a built-in's, `rules.<name>.notify`;
`notify.danger`). DECISIONS 6.1 (`rules.toml` format; followers share one copy, re-read on
stat change; a built-in wins at the same level; a bad file → errors slice `rules` field + no
rules; the indexer keeps built-ins only), STA-3 (tokenizer), STA-4 (prefixes, `sh -c`, `eval`,
`$HOME`), 4.2 (a danger finding on a call with no result is held for the approval
notification), note 7 of 2026-12-11 (silence a rule; a structural rule's level is per
command), owner's note 7 (the template `rules_init`).
Beyond SPEC: `RiskWatch.risky` bounded at 1,000 (risk.rs:700); `inner` recursion two deep;
`quiet` on a finding; the `detail` format `"<rule> · $ <first line, 200 chars>"`.
#### Code (FOL)
- `crates/core/src/watch/mod.rs:16` `struct Watchers`, `:86` `Watchers::with_rules`, `:93` `configure`, `:100` `feed` — the four watchers in order risk, secrets, claims, loops; `with_rules` sets `risk.rules = <app dir>/rules.toml`; `feed` skips a switched-off watcher (risk is never skipped here: its switch is `overrides.enabled`).
- `crates/core/src/watch/mod.rs:31` `struct Switches`, `:53` `struct WatchConfig`, `:61` `SWITCH_KEYS`, `:66` `WatchConfig::from_settings`, `:79` `is_key` — the three `*.enabled` keys (off only when `false`) plus `RuleOverrides`; `is_key` = `rules.*` or a switch key.
- `crates/core/src/watch/risk.rs:19-54` `OPERATORS`, `SHELLS`, `SAFE_DEVICES`, `TEMP_DIRS`, `PREFIXES`, `:55` `ASSIGN` — the tokens that split commands, the shells, devices that are not writes, temp roots, prefix programs with their valued options (`sudo`, `doas`, `env`, `nice`, `timeout <n>`, `xargs`, `command`, `exec`, `nohup`, `time`), `VAR=` assignments.
- `crates/core/src/watch/risk.rs:59` `struct Risk`, `:70` `struct Simple`, `:83` `cmd`, `:90` `args`, `:95` `sub` — a classification; one simple command (words, `>` targets, `sudo`, `piped_from`); program name without path; git subcommand past `-C x`/`-c x`.
- `crates/core/src/watch/risk.rs:110` `flags`, `:123` `tilde`, `:134` `expand_home`, `:145` `outside` — short flags split; `$HOME`→`~`; `~` expanded; absolute/`~` path outside the project (None for relative or temp).
- `crates/core/src/watch/risk.rs:168` `rm`, `:200` `force_push`, `:213` `reset_hard`, `:217` `checkout_dot`, `:224` `restore_dot`, `:228` `clean_force`, `:232` `branch_delete`, `:236` `chmod_777`, `:240` `pipe_to_shell`, `:248` `sudo`, `:252` `dd`, `:256` `mkfs`, `:260` `write_device`, `:265` `kill_all`, `:269` `pkill_any`, `:275` `writes_outside` — the sixteen structural checks.
- `crates/core/src/watch/risk.rs:292` `RULES` (16: `rm-recursive`, `git-push-force`, `git-reset-hard`, `git-checkout-dot`, `git-restore-dot`, `git-clean`, `git-branch-D`, `chmod-777`, `pipe-to-shell`, `sudo`, `dd`, `mkfs`, `write-device`, `kill-all`, `pkill-any`, `write-outside`), `:366` `RAW_RULES` (`sql-drop`, `sql-truncate`, `sql-delete-all`, `fork-bomb`; regexes on the raw text).
- `crates/core/src/watch/risk.rs:400` `split`, `:429` `close` — tokens → simple commands on operators; redirect targets; prefixes and assignments stripped (`sudo`/`doas` set `sudo`); `|`/`|&` chain `piped_from`; a tokenizer failure (open quote) falls back to whitespace split with `\n` as `;`.
- `crates/core/src/watch/risk.rs:484` `order`, `:493` `classify` — level ordering; the built-ins only with default overrides.
- `crates/core/src/watch/risk.rs:500` `struct RuleOverrides`, `:522` `from_settings` — `enabled`, `levels: name → Option<level>` (None = off), `quiet`; parsed from `rules.enabled`, `rules.<name>.level` (`off|caution|danger`, others ignored), `rules.<name>.notify == false`.
- `crates/core/src/watch/risk.rs:550` `classify_with`, `:564` `inner`, `:579` `classify_depth` — nothing when `!enabled`; raw rules, then per simple command every structural check, then the command inside `sh -c`/`eval` (depth < 2), then user rules; `offer` applies `levels` by rule name (a changed level replaces, None drops) and keeps the strictly higher level (so a built-in offered first wins a tie).
- `crates/core/src/watch/risk.rs:630` `struct RiskWatch`, `:642` `set_overrides`, `:647` `feed`, `:697` `remember` — for each Bash `ToolCall`: user rules read once per batch via `rules::current(path)`; `classify_with`; `quiet` = rule in `overrides.quiet` or a user rule of that name with `notify=false`; a `Finding{kind: Danger, level, text: reason, detail: "<rule> · $ <first line>", call_id, quiet}` as an event cloned from the call's envelope (`uuid: None`); remembered by call id, newest 1,000.
- `crates/core/src/watch/rules.rs:32` `FILE` (`rules.toml`), `:36` `enum Matcher`, `:50` `struct UserRule`, `:65` `UserRule::matches`, `:77` `struct UserRules` — a regex on the raw line or `command` + all `flags` among a simple command's args; `(rules, error)`.
- `crates/core/src/watch/rules.rs:86` `struct File`, `:93` `struct RawRule` (`deny_unknown_fields`), `:110` `parse` — level `danger` (default) or `caution`; exactly one of `pattern` (no flags) or non-empty `command`; `reason` defaults to "matches your rule <name>"; `notify` default true; the first bad rule fails the whole file with one `"rules.toml: …"` message.
- `crates/core/src/watch/rules.rs:162` `load`, `:175` `stamp`, `:183` `CACHE`, `:186` `current` — missing file → no rules, no error; other read errors → one message; a process-wide cache keyed by path, re-read when `(mtime, len)` changes.
- `crates/core/src/watch/rules.rs:204` `template`, `:237` `level_name` — the commented file `rules_init` writes (every built-in by name; two commented examples).
- `crates/core/src/watch/shell.rs:9` `PUNCTUATION`, `:12` `tokenize`, `:49` `word`, `:79` `double_quoted` — the shlex-like tokenizer (STA-3): newline → `;` unless after `|`/`&`; `#` comment at a word start to end of line; `\`-newline joins; `None` on an open quote.
- `crates/core/src/follow/follower.rs:328-331` — after a batch with findings/events the follower publishes `rules::current(path).error` to the state (`set_rules_problem`).
#### Tests (FOL)
- `crates/core/tests/watchers.rs::classify_cases` — 57 commands with their expected level or None (rm variants, git, SQL, pipe-to-shell, chmod, sudo, dd, device write, kill, fork bomb, cp outside, comments/newlines STA-3, prefixes/shells/eval/`$HOME` STA-4, safe look-alikes).
- `crates/core/tests/watchers.rs::a_shell_fed_a_download_by_process_substitution_is_flagged` (issue 39) — `bash <(curl …)`, `sh <(wget …)`, `bash < <(curl …)`, after `cd … &&`, with a `cd` inside the group, and a shell that is also at the end of a pipe: danger, `pipe-to-shell`; `diff <(curl …) <(curl …)`, `bash <(cat install.sh)`, `bash < install.sh` and a plain group after `&&`: nothing (`risk.rs` `split`: `fed`, the reader's `piped_from`).
- `crates/core/tests/watchers.rs::commands_behind_redirects_keywords_and_groups_are_classified` (issue 20) — 34 commands: a descriptor before a redirect (`. 2>&1`), `>&` to a device, commands after `do`/`then`/`{`/`!`, inside `( … )`, `$( … )`, backticks and a quoted word's `$( … )`, `bash -c "$(curl …)"`, runs of punctuation (`);`, `)|`, `&&(`), git's long flags and `-C`, and the safe look-alikes (`kill -1 1234`, `git restore --staged .`, a loop of echoes).
- `crates/core/tests/watchers.rs::heredoc_bodies_and_climbing_deletes_are_classified` (issue 20's leftovers, 36 cases) — a heredoc's body is left out only when its reader is `cat` or `tee` and every other command is one that runs nothing (`risk.rs` `RUN_NOTHING`: `mkdir -p bin && cat > bin/x.sh <<EOF … ; chmod +x bin/x.sh`, `cd docs; cat <<EOF | tee notes.md … ; ls -la`); read whole for `bash <<EOF`, `sudo -u root bash`, `nohup`/`time bash`, `. /dev/stdin`, `{ cat <<EOF … } | sh`, `cat <<EOF | psql`, `| ssh host`, and a file written then run (`./x.sh`, `python3 x.py`, `make`, `npm run x`, `psql -f q.sql`, `bash x.sh`); `<<<` is no heredoc; `rm -rf ../..`, `../../`, `./*`, `./` are danger, `../build` and `./build` are not. `::a_user_rule_still_reads_a_heredoc_s_body` — a user pattern matches inside a body the built-in rules skip. Not reached: a file written by `cat` and run by a later, separate Bash call.
- `crates/core/tests/watchers.rs::the_follower_flags_the_force_push_by_its_call_id` — one Danger finding in turn 1 with the call id; `calls` slice marks `risk`.
- `crates/core/tests/watchers.rs::an_open_prompt_on_a_risky_call_is_announced_once` — see F-07.
- `crates/core/tests/watchers.rs::user_rules_flag_what_the_built_in_rules_do_not` — a `pattern` rule and a `command`+`flags` rule; a built-in danger beats a user caution.
- `crates/core/tests/watchers.rs::a_bad_rules_file_gives_one_message_and_no_rules` — bad regex, bad level, neither matcher, TOML syntax error, unknown field (`patern`).
- `crates/core/tests/watchers.rs::the_follower_reads_the_rules_file_and_its_changes` — a user rule flags `cat big.log`; a broken file → `errors.rules` starts with `rules.toml:` and is in the snapshot.
- `crates/core/tests/watchers.rs::a_rule_off_finds_nothing_one_lowered_gives_a_caution_the_set_off_finds_none` — note 7: `rules.rm-recursive.level` off/caution; `rules.enabled=false` silences built-ins and user rules.
- `crates/core/tests/watchers.rs::a_rule_whose_notify_is_off_marks_the_command_quietly` — `rules.git-push-force.notify=false` → `quiet`; a user rule's `notify = false` → `quiet`.
- `crates/core/tests/watchers.rs::each_watcher_switched_off_finds_nothing_and_the_others_still_do` — the three switches; risk still finds with all three off.
- `crates/core/src/watch/shell.rs::tests::like_python_shlex` — tokenizer cases incl. STA-3 (comment per line, `#` in a word, `|` across lines, quoted newline, `\`-join, `''`, open quote → None).
#### Shares
- Settings keys `rules.enabled`, `rules.<name>.level`, `rules.<name>.notify`, `secrets.enabled`, `claims.enabled`, `loops.enabled` — stored by F-24; `WatchConfig::is_key` at `crates/core/src/protocol/requests.rs:171` makes a `settings_put` reconfigure every follower (hub.rs:741); the Settings → Advanced table (F-51) and the `rules`/`rules_init` frames (F-29, `protocol/frames.rs:825,933`).
- `rules::template()` → `requests.rs:294` writes `<app dir>/rules.toml` (`rules_init`); `Shell::open_path` (`requests.rs:389`) opens it (F-51, the Shell trait below).
- `Finding{kind: Danger, level, quiet, call_id}` → `calls` slice `risk` (F-58), errors slice (F-64), questions (F-65), `Notifier` (F-13: `notify.danger`, `quiet` skipped at `notify.rs:415`), the webhook `Alert.kind = danger` (F-15), the archive indexer's `risk` column (F-21).
- `RiskWatch.risky` → `Follower::awaiting` (F-07).
- `state::turns::normalize` (F-04) in `outside` (risk.rs:150); `state::first_line` in the detail (risk.rs:675).
- `Watchers::default()` in `store/index.rs:263` and `store/archive.rs:98,185` (F-19/F-21): built-ins only, **no** overrides, no `rules.toml`, no switches (DECISIONS 6.1 says so for the file; the settings overrides are also absent there).
- `errors.rules` (the state's one-line rules problem) — F-64's errors pane shows it like the drift entry.
#### Not covered
- **`rules.<name>.level` for a non-built-in name**: `from_settings` (risk.rs:530-537) accepts any name; `offer` (risk.rs:589-591) looks up `overrides.levels` for user rules too (risk.rs:619-622), so `rules.terraform-destroy.level = "off"` turns a **user** rule off. SPEC 12 says another name "is refused" — that refusal must live in PRO's `settings_put` (not read here; hand-off). `ccboard config import` (F-24) may bypass it. Untested either way.
- **A user rule named like a built-in** (`name = "sudo"`, `notify = false`): the built-in wins the finding at equal level, but `quiet` (risk.rs:673-674) matches the user rule by **name**, so the built-in's finding becomes quiet. Untested; an odd but legal file.
- **Rule names with a dot**: `rules.a.b.level` → `strip_prefix("rules.")`, `strip_suffix(".level")` → name `a.b` (risk.rs:530); harmless since no built-in has a dot; a user rule `a.b` would be addressable. Untested.
- `rules.<name>.level = "info"` or any other string: ignored (`continue`, risk.rs:535) — the rule keeps its level, no error surfaces. Untested; the board only offers the three values.
- `rules.toml` **unreadable** (permissions): `load` returns `"rules.toml: cannot be read: …"` (rules.rs:166-169); not tested (only parse errors are).
- `rules::current`'s cache is keyed by `(mtime, len)` — an edit within the same second leaving the same length is missed until the next change. Untested; documented nowhere.
- Since issue 20 the splitter (`risk.rs` `split`, `pieces`, `operators`) cuts runs of punctuation into operators, takes `(`/`)` and backticks as command ends, drops a descriptor before a redirect and strips shell keywords; `substitutions` classifies a quoted word's `$( … )`. A heredoc's body and `rm -rf ../..`, `./*` are classified since issue 20's leftovers (`heredoc_bodies_and_climbing_deletes_are_classified`, above). Not covered: a `$( … )` inside single quotes is classified too (the tokenizer does not keep which quote it was).
- `RAW_RULES` run on the **raw** command including comments and quoted text (`echo "DROP TABLE x"` is flagged). Intended per the comment (risk.rs:365); `classify_cases` has no such negative case.
- `inner` (risk.rs:564-577) takes `-c`'s next word: `bash -lc "..."` works; `bash -c -- "..."` or `bash --command` does not. Untested.
- `writes_outside` on `mv`/`cp` with flags between the paths (`cp -r a /etc/b`) — flags filtered (risk.rs:277); `cp --target-directory=/etc a` not seen. Untested.
- `RiskWatch.risky` cap of 1,000 — never reached in tests.
- **Watcher state across a session switch**: a new session gets a new `Follower` from the hub's `Build::run` (hub.rs:719-723) with fresh `Watchers`, so `RiskWatch.risky`, `SecretsWatch.seen`, `ClaimsWatch.evidence/pending` and `LoopsWatch.*` never carry over; the only process-wide watcher state is `rules::CACHE` (rules.rs:183), shared by path by every follower (and by two entries following the same log). Right by construction; no test switches sessions and asserts it.
- `template()` is not tested against `parse` (that the template, uncommented, parses) — nice to have.
#### Findings for changes.md
- **Overrides and switches kept on `Follower::restart`** — fixed (changes.md A5), filed under F-07: a rule turned off stays off after a log replacement (`crates/core/tests/watchers.rs::a_rule_turned_off_stays_off_after_the_log_is_replaced`).
- **Level overrides reach user rules** (risk.rs:619-622 via :589): either intended ("an advanced user's tool") and then SPEC 12's "another is refused" should say "built-in or user", or `offer` should apply `levels` only to built-in names. Needs the owner's word; nice to have.
- `quiet` by name across built-in/user rules (risk.rs:673-674): nice to have — tie `quiet` to the rule that produced the finding (`Risk` could carry `user: bool`).

<!-- PRO -->
_PRO: Risk rules: the built-in table, `rules.toml`, Settings → Advanced (hub half)_

#### Promise
DECISIONS note 7 (a built-in rule can be turned off, re-levelled or silenced from Settings → Advanced; `unknown_rule` for a name that is no built-in; a structural rule's level is "per command" → null; `rules_init` writes a template once, never over the user's); PROTOCOL.md `rules`, `rules_init` → `rules{builtin[{name, reason, level}], user[{name, level, notify}], error?, path}`; the settings reach every followed log's watchers and a follower being built (Build carries the config, install re-applies it).
#### Code (PRO)
- `hub.rs:627` `fn watch_config` — `WatchConfig::from_settings(get_all(db))`, default without a DB.
- `hub.rs:670-672` `Build.config`, `hub.rs:1273/1294` `find` — the config read when the Build is made; `hub.rs:723` `Build::run` — `watchers_mut().configure(&config)` before `catch_up` (the catch-up runs the watchers).
- `hub.rs:1332-1337` `install` — configured again from the DB as it is now (a change during the read).
- `hub.rs:737` `Inner::set_watch_config` — every live follower's watchers, from `requests.rs:171-173` when a `settings_put` key `WatchConfig::is_key`.
- `watch/risk.rs` `pub fn unknown_rule` (moved from `requests.rs`, issue 38; a settings import uses it too) — the validation (F-24); `requests.rs:139-145` the `unknown_rule` error.
- `requests.rs:288` `Rules` → `requests.rs:767` `Inner::rules` — `risk::RULES` (level null) + `risk::RAW_RULES` (`level_name`), `rules::load(<app>/rules.toml)` → `user`, `error`, `path`.
- `requests.rs:289-300` `RulesInit` — if no file, `write_atomic(path, rules::template())`; errors logged; then `rules()`.
- `requests.rs:388-391` `open_path` — how the board opens `rules.toml` in the system editor (F-26).
- `notify.rs:415` — a `quiet` finding (rule `notify = false`) is never a notice (F-13).
#### Tests (PRO)
- `tests/hub.rs::a_rule_turned_off_in_the_settings_finds_nothing_in_the_followed_log` — `git-push-force` found by default; after `rules.git-push-force.level: off` a fresh follower (new client, new log) finds nothing.
- `tests/hub.rs::the_claims_watcher_switched_off_in_the_settings_finds_nothing` — `claims.enabled: false` reaches a follower built after.
- `tests/hub.rs::the_rules_request_lists_the_built_in_and_the_users_rules` — `builtin.len() == RULES + RAW_RULES`; the user's `tf` rule with `notify false`; `path` ends `rules.toml`.
- `tests/hub.rs::rules_init_writes_the_file_once_and_never_over_the_users` — the template names `rm-recursive`; a second `rules_init` leaves `# mine`.
- `tests/hub.rs::a_setting_for_a_rule_that_does_not_exist_is_refused` — `unknown_rule`; a real rule saves.
- `tests/hub.rs::open_path_opens_only_the_rules_file` — `rules.toml` opens, nothing else (issue 25: not a pane's `run.command`, not another `rules.toml` deeper in the folder).
- `notify.rs::tests::a_quiet_finding_notifies_nothing`.
#### Shares
- `watch::WatchConfig::{from_settings, is_key}`, `watch::risk::{RULES, RAW_RULES}`, `watch::rules::{FILE, load, template, level_name}` with F-09's core half (and F-10/F-11 for `secrets.*`/`claims.enabled` keys); settings `rules.*` with F-24; `Follower::watchers_mut` (F-07); `write_atomic` (F-19); `Finding.quiet` with F-13.
#### Not covered
- `set_watch_config` while an entry is mid-Build: the live loop skips it (no follower yet), `install` applies the DB's config: by design, untested directly (the two tests use a *new* follower).
- A `settings_put` that changes a rule while a follower is live: `set_watch_config` reconfigures it at once; the test checks a fresh follower only, not an existing one's next poll.
- `rules.toml` edited by hand: `rules::load` is read on each `rules` request; whether followers pick the file up is FOL/WAT's (`WatchConfig` is settings only). Not tested here.
- `rules_init` when the app dir is not writable: logged, `rules` still answers (with `error` from `load`?) — untested.
#### Findings for changes.md
- `requests.rs:291-294` writes `rules.toml` and `requests.rs:777` reads it under the hub lock (small files).
- `hub.rs:1273` settings SELECT per entry per second (see F-28).

#### Notes (interconnection)
One rule, four owners: the watcher (`risk.rs`), the settings keys (`rules.*`, F-24), the Settings → Advanced table (F-51) and the hub that reconfigures every follower on a `settings_put` (`requests.rs:171`). The archive's indexer builds `Watchers::default()` (`store/index.rs:263`, `archive.rs:98,185`): an archived session's `risk` column ignores the overrides and `rules.toml`, so the index can disagree with what the board showed. `unknown_rule` refuses a setting for a non-built-in name, but `config import` writes settings without it, and `classify_depth` applies a level override to a user rule of the same name.

### F-10 Secrets watcher

<!-- FOL -->
#### Promise
SPEC 7.4 ("A secret finding never contains the secret"; port of `secrets.py`), SPEC 12
(`secrets.enabled`, `notify.secret`), DECISIONS note 7 (the switch), review STA-5 (MultiEdit
and NotebookEdit text scanned), FOL-20 (bounded pending calls), owner's note 8 (code printed
by a command is not an assignment). Beyond SPEC: `OUTPUT_MAX` 200,000 chars; one finding per
(rule, turn, place); `random-token` is Caution, others Danger; the fixed `detail` text.
#### Code (FOL)
- `crates/core/src/watch/secrets.rs:17` `OUTPUT_MAX`, `:19` `HASH_LINE` — scan cap; `git log`-like output (a hash at line start) turns token detection off.
- `crates/core/src/watch/secrets.rs:21` `name`, `:41` `place` — rule id → words ("GitHub token"), place → words ("command output", "your prompt", "a file Claude wrote", "a command").
- `crates/core/src/watch/secrets.rs:52` `EDITS`, `:56` `written` — Write/Edit/MultiEdit/NotebookEdit; the text they write (`content`, `new_string`, every `edits[].new_string`, `new_source`).
- `crates/core/src/watch/secrets.rs:78` `struct SecretsWatch` — `seen: (rule, turn, place)`, `calls: BoundedMap<String>` (call id → tool name).
- `crates/core/src/watch/secrets.rs:86` `scan` — `export::redact::find(text, tokens)` spans → one `Finding{kind: Secret, level, text: "<kind> in <place> (turn N)", detail: "It is in the log and the archive: rotate it, and export with --redact.", call_id, quiet: false}` per unseen (rule, turn, place); the event envelope is the source event's.
- `crates/core/src/watch/secrets.rs:122` `feed` — prompts (`prompt`, tokens on), Bash commands (`command`), edit tools' written text (`file`); results: cut at `OUTPUT_MAX` chars, place `file` for a `Read`, skipped for an edit tool (its echo), else `output`; tokens off when `HASH_LINE` matches.
#### Tests (FOL)
- `crates/core/tests/watchers.rs::two_hits_with_rule_and_place_and_none_for_hashes` — secrets.jsonl: AWS key in the prompt, GitHub token in command output (call id), neither value in text or detail.
- `crates/core/tests/watchers.rs::one_finding_per_rule_turn_and_place` — three results with the same token in one turn → one finding.
- `crates/core/tests/watchers.rs::code_printed_by_a_command_is_no_secret_but_an_env_line_is` — note 8: Rust source lines are not assignments; `API_TOKEN=abc123` is.
- `crates/core/tests/watchers.rs::a_password_given_to_curl_is_named_and_a_flag_s_help_is_not` (issue 39) — `curl -u alice:hunter22 …` in a command: one finding, "password given to curl in a command (turn 1)", the value never shown; a result that prints `--password string` and `--user string` raises nothing. The five new rules and their names: `watch/secrets.rs` `name`, `export/redact.rs` `SECRET_RULES` (F-25).
- `crates/core/tests/watchers.rs::a_secret_written_with_multiedit_or_notebookedit_is_found` — STA-5: both report "in a file Claude wrote".
- `crates/core/tests/watchers.rs::past_its_bound_the_secrets_watcher_forgets_the_oldest_call_only` — FOL-20: after 5,000 pending calls a Write's echo is still known as an edit.
- `crates/core/tests/watchers.rs::each_watcher_switched_off_finds_nothing_and_the_others_still_do` — `secrets.enabled=false` → none.
#### Shares
- `export::redact::find` (F-25) — the same patterns redact exports and find secrets here; a rule id here is a redaction rule id there.
- `adapter::claude::bounded::BoundedMap` (F-01) — the pending-call bound.
- `Finding{kind: Secret}` → `Notifier` (`notify.secret`, F-13), `Alert.kind = secret` (F-15), errors slice (F-64), the indexer (F-21).
- `Watchers.on.secrets` ← `secrets.enabled` (F-24, F-51).
#### Not covered
- A secret split across the `OUTPUT_MAX` cut (secrets.rs:147-155): the part after 200,000 chars is never scanned; a token straddling the boundary is missed. Documented by the constant only.
- `HASH_LINE` turning tokens off for **any** output whose first-column word is a 7-40 hex string — a `.env` dump beginning with a hex value (`ab12cd34=…`? no: needs `\b` after the hex, so `ab12cd3 TOKEN=…` would) disables `random-token` for the whole output. Untested; a known trade-off.
- `seen` is per (rule, turn, place) for the **session**: the same kind of secret in a later turn is reported again (intended) and `seen` grows with turns × rules × 4 — bounded in practice, never cleared, not tested.
- A `ToolResult` whose call was never seen (log started mid-session with `tail: true`): place is `output` — a Read's file content is then reported as "command output". Untested; cosmetic.
- Sidechain (subagent) events are scanned like main ones (no `sidechain` check, unlike claims/loops). Untested; arguably right (the secret is in the log either way).
#### Findings for changes.md
- None beyond the shared restart() issue (F-07): `Watchers::default()` also resets `SecretsWatch.seen`, so a replaced log re-reports — correct, since the log is new.

### F-11 Claims watcher

<!-- FOL -->
#### Promise
SPEC 7.4 (port of `claims.py` with its tests), SPEC 12 (`claims.enabled`), review FOL-20
(pending calls forgotten with their turn). Beyond SPEC: four kinds (tests, lint, build,
typecheck), the negation window (6 words / 60 chars), evidence kept 3 turns, "nothing changed
since a passing run in the previous turn" is backed, level Info, never notifies.
#### Code (FOL)
- `crates/core/src/watch/claims.rs:18` `PHRASES`, `:58` `NEGATIONS`, `:63` `EVIDENCE`, `:80` `CHANGERS`, `:82` `label` — the claim regexes per kind; negation words; evidence commands per kind (plus `testruns::detect`); the edit tools; the finding's wording.
- `crates/core/src/watch/claims.rs:92` `before`, `:99` `claims` — the 60 chars before a match; a kind is claimed when a phrase matches with none of the last 6 words a negation.
- `crates/core/src/watch/claims.rs:118` `struct Evidence`, `:125` `struct ClaimsWatch` — `turn`, `evidence[turn][kind]`, `changed[turn]`, `pending[call id] = (turn, kinds, framework)`, `reported`.
- `crates/core/src/watch/claims.rs:134` `kinds`, `:147` `record` — which kinds a Bash command is evidence for; on its result: ok = not error and exit 0/None/benign, refined by `testruns::parse_output` for a test framework; detail "N passed"/"N failed"/"exit N".
- `crates/core/src/watch/claims.rs:179` `verdict`, `:199` `answer` — last evidence of this turn failed → "last run failed"; none this turn but a pass in the previous turn and no change this turn → backed; else "no run"; one `Finding{kind: Claim, level: Info, text: "claims <label> · <what>", detail: "<kind>: <verdict> (a phrase heuristic…)", call_id: the answer's uuid}` per (turn, kind), `sidechain: false`.
- `crates/core/src/watch/claims.rs:234` `feed` — prompts set the turn; main-chain changers mark the turn changed; main-chain Bash with kinds → pending; results → `record`; final, non-error, main-chain `AssistantText` → `answer`; then everything older than `turn - 3` is dropped (evidence, changed, pending, reported).
#### Tests (FOL)
- `crates/core/tests/watchers.rs::claims_found` — 15 positive phrases per kind.
- `crates/core/tests/watchers.rs::no_claim` — 10 negated/conditional phrases.
- `crates/core/tests/watchers.rs::each_turn_gets_the_right_verdict` — claims.jsonl: turn 1 "no tests run", turn 2 "last run failed: 3 failed", turns 3-4 backed; `turns` slice flags and `tests`/`tests_ok`.
- `crates/core/tests/watchers.rs::a_change_after_the_pass_makes_the_claim_stale` — an Edit after a passing run in the previous turn → "no tests run this turn".
- `crates/core/src/watch/claims.rs::tests::a_test_run_that_never_ends_is_forgotten_with_its_turn` — FOL-20: a pending call from turn 1 is gone by turn 6.
- `crates/core/tests/watchers.rs::each_watcher_switched_off_finds_nothing_and_the_others_still_do` — `claims.enabled=false` → none.
#### Shares
- `state::testruns::{detect, parse_output}` (F-68, F-61) — the same test-framework detection that fills `turns.tests`.
- `Finding{kind: Claim}` → errors slice (F-64), recap (F-63), `turns.flags` (F-61); `Notifier` ignores Info findings (F-13).
- `Watchers.on.claims` ← `claims.enabled` (F-24, F-51).
#### Not covered
- Evidence from a **sidechain** (subagent) Bash call is ignored (claims.rs:239), so a subagent running the tests leaves the main answer "no run". Untested; a design choice not written down.
- `verdict`'s "previous turn passed and nothing changed" looks one turn back only (claims.rs:188-192): a pass two turns ago with no changes since is "no run". Untested.
- A claim in a `final` answer that is also `is_error` is skipped (claims.rs:255). Untested.
- The 60-char/6-word negation window: "I have not yet managed to get all the tests to pass" (negation 10 words back) → claimed. Heuristic; `no_claim` covers only near negations.
#### Findings for changes.md
- None.

### F-12 Loops watcher

<!-- FOL -->
#### Promise
Phase 9.2e (TODO/plan: three rules, once per turn, Caution, errors and commands panes, never
notifies); SPEC 12 (`loops.enabled`); DECISIONS note 7 (the switch). No SPEC section
describes the rules themselves: the module doc (loops.rs:1-7) is the only statement.
#### Code (FOL)
- `crates/core/src/watch/loops.rs:15` `SAME_FAILURES` (3), `:17` `SAME_EDITS` (5), `:19` `TEST_RUNS` (4), `:21` `CHANGERS`, `:24` `squeeze`.
- `crates/core/src/watch/loops.rs:30` `struct LoopsWatch`, `:45` `new_turn` — `pending` (call id → (command, framework)), `failing` (command, streak), `edits` per file, `tests` per command (runs, any passed), `reported`; a new turn clears all but `reported` for the previous turn.
- `crates/core/src/watch/loops.rs:54` `found` — one `Finding{kind: Loop, level: Caution, text, detail, call_id, quiet: false}` per (turn, rule).
- `crates/core/src/watch/loops.rs:79` `result` — failed = error or non-zero non-benign exit; the same squeezed command failing `SAME_FAILURES` times in a row; a test framework's run counted per command, reported at `TEST_RUNS` with no pass (the framework's parsed verdict overrides the exit code).
- `crates/core/src/watch/loops.rs:118` `feed` — prompts → `new_turn`; main-chain Bash → clears `edits`, records pending; main-chain changers count edits per `file_path`/`notebook_path`, reporting at `SAME_EDITS`; results → `result`.
#### Tests (FOL)
- `crates/core/tests/watchers.rs::each_loop_is_found_once_in_its_turn` — loops.jsonl: the three rules in turns 1-3 with their details (`make build`, `/Users/dev/demo/parser.py`, `python -m pytest -q`), none in turn 4's near misses; errors slice has 3 `loop` entries; `calls.looped` on the closing call ids.
- `crates/core/tests/watchers.rs::loops_never_notify` — `Notifier::default().events(...)` is empty for loop findings.
- `crates/core/tests/watchers.rs::each_watcher_switched_off_finds_nothing_and_the_others_still_do` — `loops.enabled=false` → none.
#### Shares
- `state::testruns::{detect, parse_output}` (F-68) — the test-command detection.
- `Finding{kind: Loop}` → errors slice `kind: "loop"` (F-64), `calls.looped` (F-58); `Notifier` skips it (F-13).
- `Watchers.on.loops` ← `loops.enabled` (F-24, F-51).
#### Not covered
- **A queued prompt mid-call** (the ADP-13 shape F-07 tests): `new_turn` clears `pending` (loops.rs:50), so the result of a Bash call issued before the queued prompt is dropped — a failure streak crossing a turn boundary never reaches 3. Untested; arguably right ("inside a turn").
- `edits` cleared by **any** Bash call (loops.rs:130), even `ls`: "no command run between" means any command. Untested; matches the doc.
- An edit tool call with no `file_path` (loops.rs:140) is ignored. Untested.
- `reported.retain(|(t,_)| t + 1 >= turn)` keeps the previous turn's marks only; fine.
- Sidechain calls ignored (loops.rs:123, 134) — a subagent looping is invisible. Untested.
#### Findings for changes.md
- None.

### F-13 System notifications: approval, question, finished, danger, secret, their switches

<!-- PRO -->
_PRO: System notifications: approval, question, finished, danger, secret, their switches (hub half)_

#### Promise
SPEC 3.7 and E.2.2 (four kinds; text is the state and the pane name, never content; one per event, never twice for a call id or question; one approval notice for one open prompt, a second only to add "a dangerous command": step 6.3, owner, 2026-12-22; none during replay; a risky prompt is one notification with the finding as body), SPEC 12 `notify.*`, DECISIONS note 7 (`notify.danger`/`notify.secret` split; a quiet rule marks and says nothing), review PRO-10 (one notifier per session id), PRO-13 (a second prompt with no state between), B.17 (fast dangerous command). "None while the window is focused" is the app's (`board_in_front`, app/src-tauri/src/shell.rs:51), not the hub's.
#### Code (PRO)
- `notify.rs:14` `enum Kind`, `notify.rs:37` `Kind::event` (webhook names), `notify.rs:52` `Kind::setting` (`notify.approval`, `.question`, `.finished`, `.danger`, …).
- `notify.rs:110` `struct Notice`, `notify.rs:126` `Notice::setting` — a secret finding's switch is `notify.secret`.
- `notify.rs:134/167` `fn notice`, `fn found`.
- `notify.rs:183` `struct Notifier` — `state`, `sent` (keys posted), `held` (danger findings waiting for a prompt or a result), `prompt` (the open prompt an approval notice went out for: its `since`, and whether a notice for it said the danger; step 6.3), `away`, `context_warned`, `finished` (last 256 result ids, `FINISHED_MAX` 197).
- `notify.rs:202` `Notifier::once` — the dedupe set.
- `notify.rs:209` `Notifier::status` — `NeedsApproval` → one notice for one open prompt (step 6.3): while `since` equals the one in `prompt`, nothing when that notice said the danger or this call is not a held danger; else once per `call:<id or at:since>` (body "a dangerous command" if the call was held, which takes it out of `held`), and `prompt = (since, danger)`. A call passed over is not put in `sent` and stays in `held`. Without a `since` nothing is remembered: once per call, as before; `NeedsInput` → once per `question:<key>`; `YourTurn` only after `Working`, once per `finished:<turn>:<key>`; a repeated non-asking state is nothing.
- `notify.rs:388` `Notifier::events` — a `ToolResult` releases a held danger (notice now) and is remembered in `finished`; a danger finding with a call: held unless the call already finished (then at once), once per `danger:<call>`; without a call once per `danger:<seq>`; a secret once per `secret:<call or seq>`; `AWAITING_APPROVAL` and `quiet` findings skipped; claims never.
- `hub.rs:2375` `fn notifier` — the session's notifier only when the entry is `first_on_session`, not a replay (`pace`), and not catching up (`f.replaying()`).
- `hub.rs:2053` `first_on_session` — the first live entry (BTreeMap order) on the log path.
- `hub.rs:1690-1698` `tick_entry` — `n.events(&batch.events)` then the context notices; `hub.rs:1700` `notify`.
- `hub.rs:1994-1996` `send_status` — `n.status(live.state, call, since, turn)` on change or heartbeat.
- `hub.rs:2076` `Inner::notify` — nothing to do unless notices or `holding`; `deliver` (webhook + switches + quiet window), then `n.quiet(...)`, `n.named(project)` and `shell.notify(title, body, session, turn, sound)` per notice. Step 6.3: the title gets the project folder's name after it ("Claude needs your approval · demo"; `hub.rs` `project_name`, from the log's cwd, the name the tray shows; `notify.rs` `Notice::named`), nothing when the folder is not known (a log that has not said its cwd, the budget alert, a summary released for a left session). `sound` is `notify::sound(settings["notify.sound"])`: false only for `"none"`. The webhook gets neither.
- `hub.rs:2117` `Inner::deliver` — webhook to every notice (F-15) when `post` is true (`Inner::notify` passes `speaks_for(key)`: of two processes on one data folder the one that records the session, issue 39, F-15), then keeps the notices whose `setting()` is not `false`, parses `Quiet`.
- `hub.rs:2411` `local_minute` — the machine's local minute, read here only.
#### Tests (PRO)
- `notify.rs::tests::a_second_prompt_notifies_with_no_other_state_between` — two prompts/questions in a row each notify; the same key once; a repeated `Working` is silent.
- `notify.rs::tests::an_idle_reminder_set_absurdly_far_never_fires_at_once` — `idle` with minutes at u64::MAX and i64::MAX + 1 posts nothing; 5 minutes set and 10 waited still posts (issue 38).
- `notify.rs::tests::each_event_once_and_finished_only_after_working` — `YourTurn` without `Working` before it is nothing; bodies; once per prompt.
- `notify.rs::tests::a_risky_prompt_sends_one_notification` — a held danger becomes the approval's body; its result sends nothing; a danger without a prompt is said at its result.
- `notify.rs::tests::one_open_prompt_is_one_approval_notice_unless_a_later_one_adds_the_danger` (step 6.3; written with the change, **not seen failing**) — one `since`: plain, then nothing for the call's line; that call under a new `since`: plain (it was not marked); a prompt seen before its dangerous call: plain, then the dangerous one, then nothing for a third call; a second dangerous call under the same prompt: nothing, and its finding is said at its result; with no `since`: once per call.
- `notify.rs::tests::a_fast_dangerous_command_without_a_prompt_notifies` — `[result, finding]` in one batch notifies; across two polls too.
- `notify.rs::tests::a_quiet_finding_notifies_nothing` — `quiet: true` → nothing.
- `notify.rs::tests::a_danger_and_a_secret_notify_under_their_own_settings` — `notify.danger`, `notify.secret`.
- `notify.rs::tests::unverified_claims_do_not_notify`.
- `notify.rs::tests::findings_never_carry_session_content` — bodies are the fixed strings; no command, path, key or finding text.
- `notify.rs::tests::a_title_names_the_project_folder_when_known` (step 6.3) — every kind's notice `named("demo")`: the title is "<title> · demo", the kind, body, turn and finding as they were; `named("")` leaves it as it was. Failed first against a `named` that changed nothing.
- `notify.rs::tests::the_sound_is_on_unless_the_setting_says_none` (step 6.3) — unset, `"default"`, `"Glass"`, `false`, `0`, null: on; `"none"`: off. Failed first against a `sound()` that always said true.
- `tests/hub.rs::a_notification_sounds_unless_the_sound_setting_is_none` (step 6.3) — the shell is told `sound` true, then false after `notify.sound: "none"`, then true again (`[true, false, true]`). Failed first with the hub passing a fixed true.
- `tests/hub.rs::a_fast_dangerous_command_without_a_prompt_notifies` — through the hub: one `ccboard found something · demo` for session `s1`, once (mixed.jsonl's cwd is `/Users/dev/demo`; this test, the next two lines' and the titles they expect changed with step 6.3). The unknown folder is held by the tests whose logs say no cwd: `a_context_nearly_full_notifies_once`, `a_1m_session_at_176k_gets_no_context_warning`, the budget test and the released summary, unchanged.
- `tests/hub.rs::a_prompt_seen_before_its_dangerous_call_is_announced_before_the_approval` — status says prompt before the call's line lands; the approval still says "dangerous"; one danger in all.
- `tests/hub.rs::a_prompt_seen_before_its_calls_line_is_one_notice_unless_the_call_is_dangerous` (step 6.3) — the status file gives the prompt with its `statusUpdatedAt` before the call's line: one plain notice, none when the line comes (two plain ones before the change); a new prompt whose late line is `rm -rf ~/secret-project`: the plain notice, then the dangerous one, nothing at its result; every title "Claude needs your approval · demo"; the webhook got three `approval` posts, one per notice shown.
- `tests/hub.rs::another_calls_line_while_a_prompt_is_open_brings_no_second_notice` (step 6.3) — the dangerous prompt is open and a `Read` call's line is logged: still the one dangerous notice and one webhook post (a plain notice followed before the change); after the first call's result, a prompt with a new `statusUpdatedAt` gets its own plain notice.
- `tests/hub.rs::notifications_once_per_event_with_no_session_content` — nothing for the log's past; held danger → one approval notice; `Claude finished`; `notify.finished: false` silences the next; the webhook still gets it.
- `tests/hub.rs::coming_back_to_a_session_with_an_open_prompt_does_not_notify_again` (issue 27) — a running session's permission prompt posted once; unsubscribed for 31 s (the entry closes, the notifier stays while the session runs, its last state forgotten); subscribed again: still one notification; then working, left, idle, back: no "Claude finished" for the turn that ended unwatched. The notifier goes when the session leaves the running list (`hub.rs` `live_sessions`). Notices held for quiet hours by an entry that switched to a newer session (issue 27's second part): `::notices_held_for_quiet_hours_are_summed_up_after_the_entry_left_their_session` (F-14).
- `tests/hub.rs::two_targets_on_one_session_share_selections_and_notify_once` — two entries, one notification.
- `tests/hub.rs::a_sessions_notifier_goes_with_its_last_entry` — a live event makes the session's notifier; after `unsubscribe` and a tick 31 s later the hub holds no follower and no notifier (changes.md B12; the session is not in the running list).
#### Shares
- `Inner.notifiers: BTreeMap<session id, Notifier>` with F-14 (idle, task, quiet), F-17 (`context`), and `Inner.budget` is the hub-wide `Notifier` of F-16.
- `Shell::notify` with F-32/app (five arguments since step 6.3: `sound` last, so every implementor takes it: `NoopShell`, `AppShell`, `WebhookShell`, the tests' shells); `Shell::alert` with F-15; settings keys `notify.*` with F-24/F-51, `notify.sound` among them; `project_name` with F-32 (the tray's `TrayInfo.project`).
- `Entry.asked` (F-79) is set in the same `send_status` from the same `waiting_on()` call.
- `Finding.quiet` (`crate::model`) with F-09 (a rule's `notify = false`).
#### Not covered
- Notifier state across resubscribe: the notifier is keyed by session id and kept, after its last entry closes, for as long as the session is in the running list, its last state forgotten (issue 27, DECISIONS), so a running session followed again reuses it and posts neither a second "needs your approval" nor a late "Claude finished" (`coming_back_to_a_session_with_an_open_prompt_does_not_notify_again`, above). A session that left the running list starts with a new notifier when it is followed again: not tested.
- A danger finding held for a call whose result never comes (session ends) stays in `held` for ever; harmless, untested.
- Step 6.3 rests on Claude Code moving `statusUpdatedAt` for every new prompt: **not verified** (the tests write the status file themselves). If two prompts in a row carried the same time, the second would get no notice unless it added the danger.
- System notifications with two processes on one data folder: each process shows its own, by choice (issue 39; held by `of_two_processes_on_one_data_folder_the_one_that_records_counts_and_posts`, F-15).
- `first_on_session` changes when the first entry is idle-closed; the notifier (per session) persists so no double post. Not tested.
- `sent` grows for the life of the process (one key per call/question/turn); never pruned. See findings.
#### Findings for changes.md
- **`notifiers` are pruned** — fixed (changes.md B12, then issue 27): a session's `Notifier` goes when its last entry closes and the session is not running (`hub.rs:1610-1611`), when the running list changes without it (`hub.rs:1713-1715`), and after `release_held` posted what it held (`hub.rs:2305-2306`); one that holds quiet-hours notices stays until then, so its `away` is summed up, not lost. Tests: `tests/hub.rs::a_sessions_notifier_goes_with_its_last_entry`, `::notices_held_for_quiet_hours_are_summed_up_after_the_entry_left_their_session`.

<!-- SYS -->
_SYS: System notifications (app half)_

#### Promise
SPEC 3.7 (the text is the state and the pane name, never the content; clicking brings the board
to the front on that session, Appendix E.2.2), SPEC 10 item 4 (`tauri-plugin-notification`),
Appendix E.2.2 as cited in `shell.rs:34` (no notification when a board window is in front).
Code promises the docs do not say: "in front" means any visible, focused, non-minimised board
window (note 10); no turn or session is passed to the OS notification.

#### Code (SYS)
- `app/src-tauri/src/shell.rs:35` `board_in_front` — any `is_board` window visible, focused and not minimised.
- `app/src-tauri/src/shell.rs:47` `AppShell::notify` — on the main thread: return if `board_in_front`, else show a notification with the hub's title and body; a warn on failure. `_session`, `_turn` unused. With `sound` true the builder gets `SYSTEM_SOUND` (`sound_name`): `NSUserNotificationDefaultSoundName` on macOS, `Default` on Windows, no name elsewhere; with false, no name (step 6.3; read in the sources of tauri-plugin-notification 2.8.1, notify-rust 4.19 and mac-notification-sys 0.6.15, by which notifications were silent on macOS before). Not heard on a real notification.
- `app/src-tauri/src/menu.rs:412` `notify` and `app/src-tauri/src/hook_menu.rs:153` `notify` — the app's own notices (titled "ccboard"), not the hub's.
- `app/src-tauri/src/lib.rs:121` `RunEvent::Reopen` → `tray::show` — the macOS path by which a notification click (which activates the app) brings a window forward.

#### Tests (SYS)
- `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` — `notify` passes through the wrapper.
- `app/src-tauri/src/shell.rs::tests::a_silent_notification_names_no_sound` (step 6.3) — `sound_name(false)` is None, `sound_name(true)` is `SYSTEM_SOUND` (the macOS literal there). New with the function, never seen failing; it shows no notification.
- **No automated test**: `board_in_front`, `AppShell::notify`, the notification plugin (so: whether a notification sounds), the click → Reopen path.

#### Shares
- `Shell::notify(title, body, session, turn, sound)` with F-28/F-13 core (`protocol/notify.rs` builds the text) and F-14 (idle, summary), F-16/F-17/F-18 (budget, context, costly turns).
- `windows::is_board` (F-34) and the focus state the OS reports.
- `tauri-plugin-notification` also used by F-33/F-08's own notices.

#### Not covered
- SPEC 3.7 / E.2.2 "on that session": the click only activates the app (`Reopen` → `tray::show(None)`), it does not select the session or turn; `shell.rs:46` says so ("no turn is passed"). The promise is weaker in code than in SPEC; a DECISIONS line should say that or the feature is incomplete.
- Sequence: two windows, w2 focused on session B, a notification for session A → suppressed because *a* board window is in front (`board_in_front` is window-agnostic) even though no window shows A. Note 10 accepted "any of them" per the comment; worth a line in help.
- Sequence: a notification while the app's own dialog is open (hook install) → the dialog window is not `is_board` → notification shown. Right.
- Linux (libnotify) and Windows toast behaviour untested by hand (TODO 169-171).

#### Findings for changes.md
- Settled (changes.md B12; DECISIONS 2026-12-11): a notification click brings the window focused last to the front and does not switch it to the notification's session; the DECISIONS line narrows SPEC 3.7 and E.2.2's "on that session", the stronger promise. No automated test (above).

#### Notes (interconnection)
`Inner.notifiers` (one `Notifier` per session id) is shared by F-13, F-14 (idle, task, quiet), F-17 (context) and reused as the type of F-16's hub-wide budget notifier; `deliver` (switches, quiet hours, webhook) is one function for all of them. The notifiers are never pruned (changes.md B12). `Finding.quiet` (F-09) is read only here. A new notification kind touches `Kind`, `setting()`, `away()`'s summary table, `DEFAULTS` on the board (F-51), SPEC 12 and the help.

### F-14 Idle reminder, background task ended, quiet hours and the summary after

<!-- PRO -->
_PRO: Idle reminder, background task ended, quiet hours and the summary after (hub half)_

#### Promise
Phase 9.2a (`notify.idle_minutes`, 0 off, read on the 5 s heartbeat), 9.2b (`notify.task`), 9.2d (`notify.quiet_from`/`quiet_to` local `HH:MM`, across midnight; findings go through; one "While you were away" summary with counts, never content), SPEC 12 rows. Help 50-notifications.md.
#### Code (PRO)
- `notify.rs:71/73/106` `QUIET_FROM`, `QUIET_TO`, `IDLE_MINUTES`.
- `notify.rs:78` `struct Quiet`, `notify.rs:85` `Quiet::parse` (None when empty, malformed, or equal), `notify.rs:96` `Quiet::contains` (wraps midnight when from > to).
- `notify.rs:145` `fn away` — the summary text from counts per kind (finished, question, approval, task, reminder, budget alert, context warning).
- `notify.rs:265` `Notifier::quiet` — inside the window: findings pass, the rest to `away`; outside: the summary (if any) then the notices.
- `notify.rs:286` `Notifier::holding`.
- `notify.rs:359` `Notifier::idle` — `YourTurn`/`NeedsApproval`/`NeedsInput` for ≥ `minutes` since `since` → once per `idle:<since>`; never `Working`/`NotRunning`, never minutes 0.
- `notify.rs:404-413` `Notifier::events` `BackgroundEvent` arm — `completed` → "Background task finished", `failed`/`killed` → "… failed", once per `task:<task_id>`, body "tasks pane".
- `hub.rs:1948-1957` `send_status` — `idle_minutes` read from settings only on the 5 s heartbeat (`setting_u64`), `hub.rs:1997-2002` `n.idle(...)` with `now_secs()*1000`.
- `hub.rs:2087-2104` `Inner::notify` — `holding` lets the heartbeat's empty call release the summary; `n.quiet(shown, quiet, minute)`, the minute from `Inner::minute`.
- `hub.rs:2157-2161` `deliver` — `Quiet::parse` from the two settings on every delivery (a change acts at once).
- `hub.rs:348` `Hub::set_minute_for_test(minute)` — doc-hidden, called by tests only: the local minute of the day (0..1440) the quiet hours are judged by from then on (`Inner.minute`); `hub.rs:2313` `Inner::minute` — that minute when set, else `local_minute()` (issue 27, DECISIONS).
- `hub.rs:2275` `Inner::release_held` — on every tick (`hub.rs:1627`): each notifier that holds notices and that no entry follows any more (its entry switched to a newer session, or closed) is asked; once the quiet hours end its summary goes out under the old session's id, and the notifier is removed unless its session still runs (issue 27). While such a notifier holds, the settings are read once a minute of the ticks' own time and kept in `Inner.held_settings` (`HELD_SETTINGS_EVERY` 60 s; issue 39: every tick read them all, all night); the copy goes when none holds. A setting changed meanwhile reaches these notifiers up to a minute late; the quiet hours' minute is still asked on every tick.
#### Tests (PRO)
- `notify.rs::tests::the_idle_reminder_comes_once_per_wait` — nothing at 9 min, once at 10, not again, again for a new `since`; never working; never with 0; None `since` → nothing.
- `notify.rs::tests::a_background_task_that_ends_notifies_once` — mixed.jsonl's two completed and web.jsonl's failed task; "tasks pane"; once.
- `notify.rs::tests::quiet_hours_hold_all_but_findings_and_sum_up_after` — 23:00–07:00: a finding passes, others held; "2 turns finished, 1 question" at 07:00; once; a lunch window; bad settings → None; no window → straight through.
- `notify.rs::tests::a_budget_passed_notifies_once_per_day_and_per_week` (its last block) — a budget notice held in quiet hours is summarized as "1 budget alert".
- `tests/hub.rs::the_settings_are_read_once_a_minute_while_a_left_session_holds_notices` (issue 39) — the quiet hours' end is written straight to the database: not seen 1 s and 59 s after the read, seen 61 s after (the summary "While you were away", "1 approval", `s1`, comes then). Failed before: the summary came at once.
- `tests/hub.rs::notices_held_for_quiet_hours_are_summed_up_after_the_entry_left_their_session` (issue 27) — quiet hours 23:00–07:00 (across midnight), the minute set to 02:00: a permission prompt is held; the entry switches to a newer session (its pointer written with a set time): still nothing posted; the minute set to 07:30: one summary, under the old session's id.
#### Shares
- `Inner.notifiers` and `Notifier.away` with F-13; settings `notify.idle_minutes`, `notify.task`, `notify.quiet_from`, `notify.quiet_to` with F-24/F-51; `Kind::Task` from `EventBody::BackgroundEvent` (F-03/F-69).
- `log_settings` (hub.rs:74) reports whether quiet hours are set, in the debug header (F-36).
#### Not covered
- No hub-level test of the idle reminder (`send_status` → `n.idle`): only the `Notifier` method is tested.
- `local_minute()` is the clock; a hub test sets the minute with `Hub::set_minute_for_test` instead (issue 27), and the unit tests pass the minute.
- A summary held in `away` for a session whose entry was closed for idleness: `release_held` asks its notifier as it does a switched entry's (read, issue 27); only the switched entry is under the test.
- `idle` uses `live.since` (Claude Code's status file time) against `now_secs()`: a status file with a `since` in the future gives `waited` negative → no notice; a stale file from a dead process is not followed anyway. Untested.
- Changing `notify.idle_minutes` is picked up at the next 5 s heartbeat, not at once; not documented.
#### Findings for changes.md
- `hub.rs:1954` `setting_u64` runs `settings::get_all` (a full SELECT) every 5 s per entry under the lock; `hub.rs:2097` `all_settings()` again on every delivery; `hub.rs:1696` `compaction_share` again on every cost change. Nice to have: read the settings once per tick (they are already read by `find` every second, F-28 finding).

### F-15 The webhook: every event to a URL, Send a test

<!-- PRO -->
_PRO: The webhook: every event to a URL, Send a test (hub half)_

#### Promise
Step 6.2 (every notice, as `{event, session, turn, state, kind}`, whatever the `notify.*` switches say), SPEC 3.7 and DECISIONS 2026-12-22 issue 39 (of two processes on one data folder, the one whose recorder holds the session's archive lock posts; each when nobody holds it), DECISIONS note 31 (test frame pair; the hub hands it to the shell on a thread; the answer's error carries scheme and host only; a host without network says so), PROTOCOL.md `webhook_test` both ways, SPEC 12 `webhook_url`.
#### Code (PRO)
- `hub.rs:2124-2151` `Inner::deliver` — `webhook_url` from settings, only `http://`/`https://`, and only when its `post` argument is true; one `shell.alert(Alert{event: kind.event(), session, turn, state, kind: finding, url})` per notice; `state` is `needs_approval`/`needs_input`/`your_turn`/`budget` by kind, else the session's live state or `"working"`.
- `hub.rs:838` `Inner::webhook_test` — clones the client's `tx` and the shell, spawns a thread: `shell.webhook_test(url.trim())` → `WebhookTest{ok: 2xx, message: "sent (STATUS)"}` or `{ok: false, message}`; `try_send` to that client only.
- `hub.rs` `Inner::speaks_for(key)` (issue 39) — true when the entry has no follower, when a recorder of this hub owns the lock of the session at the entry's log path (`Inner::records`), or when `store::archive::held` says nobody holds that session's lock (it tries the lock and lets it go). `Inner::notify` passes `!notices.is_empty() && speaks_for(key)` as `post`; `release_held` passes false (it has no notices). `Inner::speaks_for_all` for the budget alert (F-16): a recorder of this hub owns some lock, or `archive::any_held` finds none held; `check_budget` passes it. Also gates F-79's count.
- `hub.rs:861` `handle` `WebhookTest` arm.
- `frames.rs:358` `ClientFrame::WebhookTest`, `frames.rs:819` `ServerFrame::WebhookTest`.
- `notify.rs:37` `Kind::event` — the `event` names.
- Default `Shell::webhook_test` (crates/core/src/shell.rs:94) answers that the host has no webhook; serve's posts (`crates/serve/src/webhook.rs:104`, `test_post`).
#### Tests (PRO)
- `tests/hub.rs::notifications_once_per_event_with_no_session_content` — alerts `[approval/needs_approval, finished/your_turn, finished/your_turn]` with `session == "s1"` and the URL; the third after `notify.finished: false`.
- `tests/hub.rs::a_webhook_test_answers_the_client_that_asked` — 200 → ok "sent (200)"; 403 → not ok "sent (403)"; a connection error's message; the URL is trimmed; the other client gets nothing.
- `tests/hub.rs::a_host_without_network_says_so` — `NoopShell` → ok false, message contains "no webhook".
- `tests/hub.rs::of_two_processes_on_one_data_folder_the_one_that_records_counts_and_posts` (issue 39) — three hubs on one data folder, two recording (the first gets the lock, the second is told `recorder on: false`), one with `record: false`; a permission prompt, then the call's result: each hub's shell shows "Needs approval (questions pane)"; the webhook gets one `approval` post, from the first hub, none from the other two; `approvals` has one row and the first hub's `approvals` answer counts 1. Failed before (the second hub posted too; per the commit, two rows with only the webhook gated).
- `tests/hub.rs::of_two_processes_on_one_data_folder_the_one_that_records_posts_the_budget_alert` (issue 39) — two recording hubs on one data folder, a day over its budget: both show "Budget passed", only the one that holds the session's lock posts `budget`; a hub alone on another data folder, following nothing, shows and posts it. Failed before (the second hub posted too). Its turns are written at the clock's now ± 1 s, as `a_day_over_its_budget_notifies_once` does.
#### Shares
- `Shell::alert`/`Shell::webhook_test` with F-30 (serve's `webhook.rs` queue and `test_post`), `Alert` struct (`crate::shell`); setting `webhook_url` with F-24/F-51; `Notice` from F-13/F-14/F-16/F-17.
#### Not covered
- A webhook URL change: `deliver` reads the setting on every call, so a change acts at once; not tested.
- `webhook_url` that is neither http nor https is silently ignored (no alert, no error); not documented, not tested.
- Budget alerts' `Alert` through the hub: `of_two_processes_on_one_data_folder_the_one_that_records_posts_the_budget_alert` counts the `budget` posts; its `session: ""` and `state: "budget"` are not asserted.
- Two processes, still open (issue 39): the budget alert goes twice when each process holds a different session's lock or neither holds any; Recording turned off in one process leaves the other recording (reading `recording` from the database on each tick is not built); by reading, nothing is posted or counted while a recorder that takes a session over is on its worker (`recorder_job`: the entry has no recorder, and the lock reads as held). None under a test. Two real processes were not run: the tests are hubs in one process, where the lock is per open file.
- `state` for `Finding`/`Compaction`/`Idle`/`Task`/`Away` is the live state at delivery (or `"working"` when unknown), which may differ from the state when the event happened; not documented.
- Many `webhook_test` frames in a row spawn one thread each (hub.rs:843), no bound.
#### Findings for changes.md
- `hub.rs:843` unnamed unbounded thread (nice to have), see F-28.
- `hub.rs:2130` `shell.alert` is called under the hub lock; serve's implementation is a `try_send` to a bounded queue (webhook.rs:86-96) so it does not block, but the contract is not stated on the `Shell` trait (docs, nice to have).

<!-- SYS -->
_SYS: The webhook: every event to a URL, Send a test (serve half)_

#### Promise
SECURITY "What it sends" (`{"event","session","turn","state","kind"}` for approval, question,
finished, finding, idle, task; the test post is `{"event":"test","session":"","turn":0,
"state":"test","kind":null}`; posts come from the server, never the core), DECISIONS
2026-11-30 · 6.2 (ureq 3 with rustls in `ccboard-serve` only), 2026-12-09 · owner's note 31
(the test is a frame pair; 5 s at most; a refusal is an answer; errors show scheme and host
only), review SYS-31 (no secret in the log), SYS-1/SYS-8 (every Shell method forwarded).
Code promises the docs do not say: at most 64 posts waiting, a full queue drops the post;
`User-Agent: ccboard`; a plain `http://` address is accepted.

#### Code (SYS)
- `crates/serve/src/webhook.rs:16` `payload` — `serde_json::to_string(alert)`.
- `crates/serve/src/webhook.rs:28` `WebhookShell::new` — a `sync_channel(64)` and one thread with a ureq agent (`timeout_global` 5 s) posting `(url, body)` with `Content-Type: application/json`; logs status or error against `shown_host`.
- `crates/serve/src/webhook.rs:57` `shown_host` — scheme and host only (drops path, query, fragment, `user:pass@`).
- `crates/serve/src/webhook.rs:70` `impl Shell for WebhookShell` — forwards `notify`, `open_url`, `set_tray`, `save_file`, `page`, `alert` (after `try_send`), `recording`, `launch_at_login`; `webhook_test` → `test_post`. **Does not forward `new_window` or `open_path`** (see F-34).
- `crates/serve/src/webhook.rs:110` `TEST_BODY` — the fixed test JSON.
- `crates/serve/src/webhook.rs:114` `test_post` — refuses an address not starting `https://`/`http://`; agent with `http_status_as_error(false)`; returns the status whatever it is; the error string has the URL replaced by `shown_host`.

#### Tests (SYS)
- `crates/serve/tests/webhook.rs::a_fake_endpoint_receives_the_json` — a local listener receives `POST /hook` with `content-type: application/json` and exactly the five fields.
- `crates/serve/tests/webhook.rs::the_payload_is_the_state_only` — the keys are `event, session, turn, state, kind` in that order; `kind` is `null` for finished.
- `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` — ten methods reach the inner shell in order (`notify, open_url, set_tray, save_file, page, new_window, open_path, alert, recording, launch_at_login`); the test's `Recording` shell (`tests/webhook.rs:105`) implements all ten (changes.md A1).
- `crates/serve/tests/webhook.rs::the_test_post_says_the_status_whatever_it_is` — 200 and 403 both come back as `Ok(status)`; the body is `TEST_BODY`.
- `crates/serve/tests/webhook.rs::a_failed_test_post_never_shows_the_secret` — a closed port's error has no `s3cret`; `ntfy.sh/s3cret` (no scheme) is refused with a message naming `https://`.
- `crates/serve/src/webhook.rs::tests::the_log_shows_the_host_and_no_secret` — five URL shapes reduce to scheme+host.

#### Shares
- `Shell::alert` / `Shell::webhook_test` with F-28 (`hub.rs:2130`, `:844`) and F-13/F-14/F-16 (the alerts' producers in core).
- Setting `webhook_url` (read by the hub, carried in `Alert.url`) with F-24 and F-51.
- `Alert` struct (core `shell.rs:41`) with STA/PRO.
- The wrapping itself (`lib.rs:145`) with every Shell-using feature.

#### Not covered
- A webhook URL that redirects: ureq 3 follows redirects by default (**verify first**: the default limit and whether a 301/302/303 turns the POST into a GET, in which case the body is not re-posted and the user sees a 200 from the redirect target). Neither the background poster nor `test_post` sets a redirect policy. No test.
- The background poster does not set `http_status_as_error(false)`, so a 4xx/5xx is logged as "webhook post failed" rather than "posted" with the status; same outcome (one warn line), different wording from the test post.
- A full queue (65th post while the endpoint hangs 5 s each) → `try_send` fails → `warn` and the post is lost. Documented in the module comment; no test.
- The posting thread never ends (it lives as long as the process): fine, untested.
- A URL with `user:pass@` is sent with ureq's default handling of credentials (**verify first** whether ureq 3 sends them as Basic auth). Not tested beyond the log text.
- `test_post` with `https://` to a host whose certificate is invalid → the error string from rustls, with the URL replaced; the host name stays (by design).

#### Findings for changes.md
- Fixed (changes.md A1, shared with F-34): `webhook.rs:89` `new_window` and `:92` `open_path` forward to the host shell; `every_shell_method_reaches_the_host` calls both and its `Recording` shell (`tests/webhook.rs:105`) implements them, so the list cannot drift unseen.
- **Nice to have.** Decide and write down the redirect policy for webhook posts (follow or not); a ntfy/Slack URL rarely redirects, but a 3xx today silently changes the method (**verify first**).

### F-16 Budget alerts and the spend (9.10)

<!-- PRO -->
#### Promise
SPEC 12 `budget.day_usd`/`budget.week_usd` (0 off; one "Budget passed" per limit per day/week; needs recording on), `notify.budget`; DECISIONS 9.10b (one hub-wide notifier once a minute on the tick, whole local day and week, a list since both can pass, no session: webhook `session: ""`, `state: budget`; held in quiet hours, counted in the summary); PROTOCOL.md `spend` → `spend{day, week}` (9.10c); help 50-notifications.md "Budget".
#### Code (PRO)
- `hub.rs:226` `BUDGET_EVERY` (60 s); `hub.rs:259-261` `Inner.budget: Notifier`, `Inner.next_budget`.
- `hub.rs:2168` `Inner::check_budget` — at most every minute; nothing without a DB or with `record` off; limits from settings (`max(0)`); `(0, 0)` → no query; else `local_day_start`/`local_week_start` with `chrono::Local` offset, `spend(db, from, to)` twice, `budget.budget(day, week, limits, day_key, week_key)`; then `deliver(settings, "", None, notices, post)` with `post = speaks_for_all()` (issue 39, F-15: of two processes on one data folder the one that holds a session's lock posts it, each when no lock is held) and `budget.quiet(...)`, `shell.notify(title, body, "", turn)`.
- `notify.rs:322` `Notifier::budget` — per limit: `limit > 0 && spent > limit && once("budget:day:<date>" | "budget:week:<monday>")` → "Today ≈ $12.40 of your $10 limit" / "This week ≈ …"; `$10` vs `$10.50` formatting (`dollars`).
- `notify.rs:30` `Kind::Budget` (`event` "budget", setting `notify.budget`); `notify.rs:153` counted in `away` as "budget alert(s)".
- `hub.rs:2139` `deliver` — `state: "budget"` for the webhook.
- `requests.rs:179-189` `answer` `Spend` arm — the same day/week sums with `local_offset()` → `ServerFrame::Spend{day, week}`; under the lock (two SQL sums).
- `frames.rs:428` `ClientFrame::Spend`, `frames.rs:840` `ServerFrame::Spend`.
#### Tests (PRO)
- `notify.rs::tests::a_budget_passed_notifies_once_per_day_and_per_week` — under the limit nothing; over → one; not again that day; the next day again; the week's; a limit of 0 is none; both at once → two; held in quiet hours → "1 budget alert".
- `tests/hub.rs::a_day_over_its_budget_notifies_once` — two turns at now±1 s, `budget.day_usd 0.01`, ticks at 0 and +61 s → exactly one "Budget passed" starting "Today ≈ $" ending "of your $0.01 limit"; then `spend` answers `day ≥ 1` and `week ≥ day`.
- `tests/hub.rs::of_two_processes_on_one_data_folder_the_one_that_records_posts_the_budget_alert` (issue 39) — see F-15: shown by both, posted by the one that holds a session's lock.
#### Shares
- `Inner.budget` is a `Notifier` (F-13's type) used only for `budget`/`quiet`/`holding`; `deliver` (F-13/F-15) for the switches, quiet window and webhook; `store::search::{spend, local_day_start, local_week_start}` with F-21/F-22; settings `budget.*`, `notify.budget` with F-24/F-51; `cfg.record` with F-19 (off → no alerts, as documented).
#### Not covered
- Across midnight / a DST change: the day and week keys are the local date at check time; `local_week_start` is computed with the offset of *now*, so on the DST-change day the week boundary shifts by an hour; a notice already sent for `budget:week:<monday>` stays sent (the Monday date does not change) — right. A turn written at 23:59:59 and checked at 00:00:30 counts toward the new day's window (not the old): by design (whole local day), untested.
- The check happens on the hub tick regardless of clients; with no client the alert still fires (the app is the shell): fine, untested.
- `check_budget` while `holding` and the limits were cleared to (0, 0) still delivers the held summary (hub.rs:2200-2204): right, untested.
- The `spend` request without a DB → `no_store` (via `request`); untested.
- `spend` sums *every* session's turns, including replays? No: replays are never recorded (F-27), so nothing is indexed for them. Fine.
#### Findings for changes.md
- `hub.rs:2194-2195` two SQL sums under the lock once a minute, and `requests.rs:186-187` the same per `spend` request: small; listed under Lock-held work.
- The budget notifier's `sent` set (`notify.rs:185`) gains two keys a day for ever; trivial.

<!-- STO -->
_STO: Budget alerts and the spend (9.10) — store half_

#### Promise
SPEC 12 `budget.day_usd`, `budget.week_usd` (0 off; "summed from the index's turns"; local day
and week from Monday; needs recording on), `notify.budget`; DECISIONS 2026-12-11 phase 9.10b
(one hub-wide notifier once a minute, the whole local day and week, a turn written a moment
ago counts); 9.10a (`spend`, `local_day_start`, `local_week_start`).
#### Code (STO)
- `crates/core/src/store/search.rs:541` `local_day_start(now, offset)` — midnight of `now`'s local date, in UTC seconds.
- `crates/core/src/store/search.rs:553` `local_week_start(now, offset)` — that day minus `weekday.num_days_from_monday()` days.
- `crates/core/src/store/search.rs:565` `spend(conn, from, to)` — `SELECT started, cost FROM turns WHERE cost IS NOT NULL AND started >= iso(from−1d) AND started < iso(to+1d)`, then `parse_ms` and an exact `[from, to)` compare; a turn without a cost adds 0.
- `crates/core/src/store/index.rs:170-175` `write_turns` — `turns.started` and `turns.cost` (`t.cost_usd` from the cost slice) are what `spend` sums.
#### Tests (STO)
- `tests/store.rs::a_flush_that_fails_keeps_its_rows_for_the_next_one` (issue 31) — a database that refuses writes (`query_only`): `flush` errs and `pending_rows` is unchanged; the next flush writes every row once (`store/index.rs` `flush` → `write`). The `calls` table past 5,000 calls: `::every_call_of_a_long_session_is_indexed` (issue 31). A half line in the archive (issue 31's last part) and the retry of a failed flush (issue 39): F-19's tests.
- `crates/core/tests/store.rs::the_spend_of_a_local_day_and_week` — at +02:00: Tuesday 00:00 and Monday 00:00 local; Monday-only, today-only (a turn with no cost adds 0), the week's total; at −05:00 the week starts on Monday from Monday, Tuesday and Sunday, and the next Monday at its midnight. One timestamp without milliseconds (`2026-12-06T22:10:00Z`).
#### Shares
- `turns` table (F-21) written by the indexer from the cost slice (F-67's `cost_usd` per turn); recording off → no rows → no spend.
- `hub.rs:2168-2208` `check_budget` (PRO): every `BUDGET_EVERY` (60 s) reads `budget.day_usd`/`budget.week_usd` from `settings` (F-24), calls the three functions with `local_offset()`, hands the sums to `Notifier::budget` (F-13/F-14 quiet hours). The `spend` frame (`requests.rs:179-189`) answers `{day, week}` for the cost pane.
- `iso` and `parse_ms` as in F-22.
- Hub test `crates/core/tests/hub.rs::a_day_over_its_budget_notifies_once` (PRO).
#### Not covered
- `spend` with a `started` carrying an offset (`+01:00`): the text cut is a day wide so the row is read, the numeric compare is right. Untested.
- A `started` that `parse_ms` refuses → skipped (counts 0). Untested.
- `local_day_start` with an offset that puts `now` on the previous UTC date (west of UTC near midnight): the test covers −05:00 at 05:00Z (Monday 00:00) but not the day boundary itself for `local_day_start`.
- `spend` with `from >= to` → 0. Untested.
- DST: `FixedOffset` is the machine's offset *now* (STO-13); a week spanning a DST change is off by an hour at its start. Documented for the day view, not for the budget.
#### Findings for changes.md
- None beyond the DST caveat (DECISIONS STO-13 accepts it for the day view; the budget inherits it). Nice to have: a line in SPEC 12 or DECISIONS naming it for the budget too.

<!-- BRD-2 -->
_BRD-2: Budget alerts and the spend (9.10) / F-17 Context nearly full (9.11) / F-18 Costly turns (9.12) — settings UI_

#### Promise
SPEC 12 (`budget.day_usd`, `budget.week_usd`, `notify.budget`, `notify.compaction`,
`notify.compaction_share` (no field, DECISIONS 9.11), `outliers`); help `40-screens.md`
"Settings" ("a daily and a weekly budget with today's and this week's spend under them") and
`50-notifications.md#budget` (not read here).

#### Code (BRD)
- `app/src/shell/Screens.tsx:562–578` — `recording` gate, `spend` request on mount, `money(key)` → `NumberField` with `cents`, disabled without recording.
- `app/src/shell/Screens.tsx:709–726` — "Daily budget (USD, 0: none)", "Weekly budget", the spend line ("today ≈ $… · this week ≈ $…", "…" before the reply, "needs Recording on").
- `app/src/shell/Screens.tsx:691–698` — "Notify: a budget passed" (`notify.budget`), "Notify: context nearly full" (`notify.compaction`).
- `app/src/shell/Screens.tsx:599–602` — "Mark costly turns (⬆ in turns, recap and cost)" (`outliers`).
- `app/src/shell/Screens.tsx:66–69` `DEFAULTS` — `notify.budget` true, `notify.compaction` true, `notify.compaction_share` 0.85, `outliers` true, `budget.*` 0.

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "settings: the daily and weekly budgets save; today's and this week's spend; off without recording (9.10c)" — `spend` asked and shown; the two budgets saved with cents; `notify.budget` false; disabled + "needs Recording on" without recording.

#### Shares
- Settings keys above with F-16/F-17/F-18 core (the notifier, the cost slice's threshold, the outlier mark in F-61/F-63/F-67); store field `spend` (the `spend` reply) with F-41/F-21.

#### Not covered
- `notify.compaction` and `outliers` toggles are rendered, never clicked in a test (grep: none); the key names are untested on the board side.
- `notify.compaction_share` has no field (by decision); an imported settings file can still set it (`keptSetting` keeps it). Fine.
- A budget typed with three decimals is saved as typed (see F-51).
- The spend line while recording is on but the index is empty: the reply `{day:0, week:0}` shows "$0.00"; not tested.

#### Findings for changes.md
- None beyond F-51's.

### F-17 Context nearly full (9.11)

<!-- PRO -->
#### Promise
DECISIONS 9.11: switch `notify.compaction`, share `notify.compaction_share` (0.85) in the settings file only; the hub reads the threshold only when a batch changed the cost slice, never on the first read (the notifier's rule). Help 50-notifications.md lists "context nearly full". Notifier: once per crossing, re-armed below threshold − 0.1.
#### Code (PRO)
- `hub.rs:607` `fn compaction_share` — the setting as f64, default `COMPACTION_DEFAULT` 0.85 (hub.rs:617), clamped ≥ 0; `COMPACTION_SHARE` key (hub.rs:615).
- `hub.rs:1676-1689` `tick_entry` — if any delta of the batch is for slice `cost`, take `(context_share, turns_to_compact, turns)` from the follower's state; `hub.rs:1693-1698` → `n.context(share, left, threshold, turn)` with the threshold read then.
- `notify.rs:294` `Notifier::context` — threshold ≤ 0 → off; share < threshold − 0.1 re-arms; share ≥ threshold and not warned → "Context nearly full", "NN % of the context · ≈ N turn(s) to auto-compact".
- `notify.rs:32` `Kind::Compaction` (`event` "compaction", setting `notify.compaction`); counted in `away` as "context warning(s)".
#### Tests (PRO)
- `notify.rs::tests::a_context_nearly_full_notifies_once_per_crossing` — 0.80 nothing; 0.86 → the body; 0.88 nothing; 0.80 not re-armed; 0.70 re-arms; 0.86 again without the turns part; threshold 0 off; another notifier independent.
- `tests/hub.rs::a_context_nearly_full_notifies_once` — a log at 25 % on first read posts nothing; an appended usage at 90 % posts "90 % of the context…"; a further usage at ~92 % posts nothing more.
- `tests/hub.rs::a_1m_session_at_176k_gets_no_context_warning` (issue 3) — with a `model` attachment whose id ends in `[1m]`, a usage at 176k posts nothing; the same log without the attachment posts the warning (the guess, as before).
#### Shares
- `State.cost.context_share`/`turns_to_compact` (`crate::state`) with F-04/F-67/F-73; `Delta.slice == "cost"` (F-04) as the trigger; `Inner.notifiers` (F-13); setting `notify.compaction_share`/`notify.compaction` with F-24.
#### Not covered
- A `notify.compaction_share` change takes effect at the next cost change (read then): untested, fine.
- First read never warns: guaranteed by `notifier()` returning None while `f.replaying()` and by the Build's `catch_up` finishing before install — the hub test checks the 25 % case, not a log that is *already* at 90 % on first read (the stronger case). Untested.
- `/clear` (same pid, new id): a new session id → a fresh `Notifier` → re-armed; by construction, untested.
#### Findings for changes.md
- `hub.rs:1696` a settings SELECT under the lock per cost change (nice to have, see F-14).

### F-18 Costly turns (9.12)

<!-- ADP/STA -->
_ADP/STA: Costly turns (9.12) — Rust half_

#### Promise
SPEC 12 (`outliers` setting, phase 9.12); `docs/plans/steps.md:162-176`. The rule (≥ 3× the
median of costed turns, ≥ $0.25, 5 costed turns at least) is the board's `lib/outliers.ts`;
the Rust half is `TurnStats.cost_usd` per turn, priced at the session's own rates.
#### Code (ADP/STA)
- `crates/core/src/state/turns.rs:77-81` `TurnStats.cost_usd: Option<f64>` and the skipped `usage: TokenSums`.
- `crates/core/src/state/turns.rs:122-136` `Turns::reprice` — on each `CostState`, every turn with
  usage is re-costed with `since_saved`.
- `crates/core/src/state/turns.rs:287-292` — on a `Usage` event after a saved state, the current
  turn's `cost_usd` updates.
- `crates/core/src/state/cost.rs:47-69` `since_saved` — cost = saved `costUSD` / weighted saved
  tokens × weighted turn tokens, per model; unknown models skipped.
#### Tests (ADP/STA)
- `crates/core/tests/state/cost.rs::totals_estimate_context_and_forecast` — `turns.get(2).cost_usd > 0`.
- `crates/core/src/state/cost.rs::tests::estimate_since_the_last_saved_total` — the formula; an
  unknown model is 0.
#### Shares
- `TurnStats.cost_usd` on the wire in `turns` upserts → turns, recap, cost panes (F-61, F-63, F-67).
- The index's `turns.cost` column (F-21; `steps.md:104`) and the budget (F-16) sum the same number.
#### Not covered
- Turns before the first `cost-state` have `cost_usd: None` until `reprice` runs; the board
  skips nulls (`steps.md:173`). Not tested at the slice level.
- A turn whose model is not in `modelUsage` yet gets `Some(0.0)` not `None` (`turns.rs:126-129`:
  `since_saved` returns 0.0; the `filter` only checks usage is non-empty). Untested.
#### Findings for changes.md
- `reprice` writes `Some(0.0)` for a turn whose model has no saved `costUSD` yet
  (`turns.rs:126-129`, `cost.rs:50-52`). If the board's median skips nulls but not zeros, zeros
  depress the median and over-flag later turns. Nice to have: return `None` when every model of
  the turn was skipped. Hand-off to PAN.

<!-- BRD-1 -->
_BRD-1: Costly turns (9.12) — board half_

#### Promise
SPEC 9.12 (the cost outliers; `docs/DECISIONS.md:326` names them as deferred then built);
the file header `lib/outliers.ts:1-4` promises: a turn at least 3× the median of the costed
turns and at least $0.25, with fewer than 5 costed turns none, no notification, the setting
`outliers` turns the marks off. The constants 3, 0.25 and 5 are the code's, not the docs'.
#### Code (BRD)
- `lib/outliers.ts:11` `median` — the median of the non-null costs; null with none.
- `lib/outliers.ts:23` `outliers(costs, factor = 3, min = 0.25)` — the indexes flagged; empty with fewer than 5 costed turns.
- `lib/outliers.ts:39` `useCostly()` — turn → "how many times the usual turn"; reads the `turns` slice of the leaf's subscription through `useEntries` and `useBoard((s) => s.settings.outliers !== false)`.
- `lib/outliers.ts:54` `costlyTitle(times)` — the mark's title text.
- `test/costly.ts:5` `costlyTurns` — six `state` deltas for the pane tests (five at $0.20, turn 16 at $1.84).
#### Tests (BRD)
- `lib/outliers.test.ts` › "fewer than 5 costed turns flag nothing; nulls are skipped (9.12)" — 4 costed, and 4 costed among nulls, flag nothing.
- `lib/outliers.test.ts` › "a turn at least 3 times the median and at least $0.25 is flagged (9.12)" — 0.61 over a 0.2 median flags, 0.59 does not; `factor` 2.5 flags both.
- `lib/outliers.test.ts` › "cheap sessions never flag: the dollar floor (9.12)" — exactly five costed turns: nothing at the $0.25 floor, index 4 at a $0.10 floor (so the "exactly 5" boundary is covered: `outliers.test.ts:23`).
#### Shares
- `useBoard.settings.outliers` (settings key `outliers`) with F-51 (the settings screen writes it) and F-24 (the store carries it).
- the `turns` slice of the leaf's `SubState.slices` with F-61, F-63, F-67 (the panes that call `useCostly`: `panes/turns`, `panes/recap`, `panes/cost`).
#### Not covered
- `useCostly` (the hook, the `outliers === false` path, the "times" rounding) has no test in these files; `test/costly.ts` exists for the pane tests (PAN).
- The median with an even count of costed turns (the average of the two middle ones) is only reached through `outliers([0.2,0.2,0.2,0.61,0.59,0.2])` (6 values); no assertion names the median itself.
#### Findings for changes.md
- None beyond the missing hook test (nice to have).

<!-- PAN -->
_PAN: Costly turns (9.12) — the pane half_

#### Promise
SPEC 9.12 via help/20-panes.md (Turns, Recap: "marked ⬆ with its cost; Settings → Mark
costly turns turns the mark off"; Cost: "A costly turn's row in the turns table is marked
⬆").
#### Code (PAN)
- `app/src/lib/outliers.ts:23-35` `outliers` — ≥ 3× the median and ≥ $0.25, with at least 5 costed turns; :39-51 `useCostly` — turn → multiple, empty when `settings.outliers === false`; :54-55 `costlyTitle`.
- `app/src/panes/turns/index.tsx:99-106` `Line` — `$X.XX ⬆` in `.costly.status-input` with the title; :113 `useCostly()`, :174 `costly={costly.get(t.turn)}`.
- `app/src/panes/recap/index.tsx:135-146` `Card` — "≈$X.XX ⬆" in the tokens bit when costly, else "≈$X.XX" when ≥ $0.005; :209, :263.
- `app/src/panes/cost/index.tsx:181` `useCostly()`; :314-318 the per-turn table row gets class `costly` and " ⬆" after the turn number.
#### Tests (PAN)
- `app/src/panes/turns/turns.test.tsx` › "a costly turn ends with its cost and ⬆; none with the setting off (9.12)" — with `test/costly.ts`'s six turns (five at $0.20, turn 16 at $1.84), full view.
- `app/src/panes/recap/recap.test.tsx` › "a costly turn's cost bit is amber with ⬆; none with the setting off (9.12)" — full view.
- `app/src/panes/cost/cost.test.tsx` › "the per-turn table marks a costly turn (9.12)" — full view.
- `app/src/lib/outliers.test.ts` (BRD/STA-owned).
#### Shares
- `settings.outliers` with F-51 (the Settings screen's switch) through `useBoard`.
- The `turns` slice's `cost_usd` with F-02/F-04 and F-61/F-63/F-67.
#### Not covered
- Fewer than five costed turns: no marks by `outliers.ts:30`; not tested in a pane.
- A turn with `cost_usd` null (running): skipped (`outliers.ts:31-33`); the turns `Line` renders no mark because `t.cost_usd != null` is also required (`turns/index.tsx:99`). Right.
- Cost's table shows only the newest 25 turns (`RECENT_TURNS`, `cost/index.tsx:48, 192`): an older costly turn is marked in turns/recap but absent from cost. Right by Appendix D; not said in help.
#### Findings for changes.md
- None beyond: the three panes compute `useCostly()` independently (three `useMemo`s over the same `turns`); a store-level selector would do it once. Nice to have.

### F-19 Recording and the archive: recorder, lock, meta.json

<!-- PRO -->
_PRO: Recording and the archive: recorder, lock, meta.json (hub half)_

#### Promise
SPEC 12 `recording` (acts at once, the tray follows: 3.6), PROTOCOL.md `recorder{sub, on, stopped?}`; review PRO-1 (recorder state in every greeting; "off" when no recorder), PRO-17 = SYS-18 (`--no-record` holds whatever the settings say), STO-6 (the takeover's re-read on a worker), review B.2 (the DB is open whether or not recording). The hub promises: replays are never recorded (hub.rs:201, 1293).
#### Code (PRO)
- `hub.rs:171-173` `HubConfig.record`, `HubConfig.forced_off`.
- `hub.rs:514` `Hub::set_recording` → `hub.rs:748` `Inner::set_record` — `on && !forced_off`; off: drop every `recorder` and `recorder_job`; on: a `Recorder::new` for every live entry (never one with `pace`) that has none.
- `hub.rs:709-716` `Build::run` — `record.then(Recorder::new + take_over with its own DB connection)`.
- `hub.rs:1293` `find` — `record: record && entry.pace.is_none()`.
- `hub.rs:1339` `install` — `built.recorder.filter(|_| self.cfg.record)`: recording turned off during the Build drops it.
- `hub.rs:1659-1661` `tick_entry` — `recorder.poll(db)` when the recorder owns the lock (copies new bytes, meta, tool results, task outputs every 5 s; indexes).
- `hub.rs:1719` `Inner::recorder_takeover` — a recorder that `may_take_over` is moved to the `ccboard-record` thread (`take_over` with its own connection), back through `recorder_job` on a later tick; dropped if the entry moved to another log or recording went off meanwhile.
- `hub.rs:2227-2250` `send_extras` — `recorder` frame when `owner` changed; no recorder → `(false, None)`.
- `hub.rs:2399-2405` `extras` — the `recorder` frame in a greeting (only when a recorder exists).
- `hub.rs:1899` `switched` — `entry.owner` set to what was told.
- `requests.rs:159-165` `SettingsPut` — `recording_change(&values)` → `set_record` + `shell.recording(cfg.record)`.
- `hub.rs:543` `Hub::put_settings` — the tray's change saved and broadcast as `settings` (what it does, the caller did).
- `hub.rs:1602` `Inner::clean` and `hub.rs:566` `clean_now` — see F-20.
#### Tests (PRO)
- `tests/hub.rs::recording_can_be_switched_while_running` — off → no archive; `set_recording(true)` → the archive appears (takeover on a worker); off again.
- `tests/hub.rs::turning_recording_off_tells_the_boards_and_the_archive_stops_growing` — `recorder on:true` in the greeting of both boards; off → `on:false` frame; the archive's size stays after a new line.
- `tests/hub.rs::the_settings_screens_recording_acts_at_once` — `recording:false` acts now, another key leaves it, `null` turns it back on; the saved value is what `settings::recording` reads.
- `tests/hub.rs::a_setting_changed_from_the_tray_reaches_every_board` — `put_settings` sends `settings` to every client; `launch_at_login` default not kept.
- `tests/hub.rs::recording_forced_off_stays_off_whatever_the_settings_say` — `forced_off` beats `settings_put` and `set_recording(true)`; nothing archived.
- `tests/hub.rs::without_recording_settings_and_layouts_still_work` — settings/layouts/notes with `record: false`; nothing archived.
- `tests/hub.rs::re_reading_a_big_archive_never_holds_the_other_clients` — the takeover's re-read on a worker.
- `tests/hub.rs::an_archived_session_replays_at_its_pace_times_the_speed` (its last lines) — a replay does not get a recorder (asserted indirectly: the live client is not switched). That the retention leaves a replayed session: F-20.
#### Shares
- `Entry.recorder`/`Entry.recorder_job` (`Recorder`, `store::archive`) with F-19's store half (lock file, meta.json, `copy_*`); `Inner.db` passed to `Recorder::poll` for indexing (F-21); `cfg.record` gates F-16 (`check_budget`), F-20 (`clean`), F-79 (`record_approval` at hub.rs:1701-1702); `Shell::recording` with F-32 (tray item); setting `recording` with F-24.
#### Not covered
- `set_record(true)` for an entry whose `recorder_job` is still out (hub.rs:759 skips it): then the job's recorder comes back and is installed if `record` is still on — right, untested.
- Recording turned off *during* a Build whose recorder already took the archive lock: `install` drops the `Recorder` (its `Drop` releases the lock, store half) — untested.
- The `recorder` frame when `stopped` becomes `Some` (another process took the archive): `send_extras` compares only `owner`, so if `owner` flips to false at the same time the frame carries `stopped`; if `stopped` is set without an owner change, no frame. Untested; PROTOCOL.md's `stopped?` suggests it is always reported.
- `put_settings` from the tray does not run the `unknown_rule`/`too_big` validation or the `WatchConfig` reconfiguration (hub.rs:543-562 vs requests.rs:137-177): the tray only sends `recording`/`launch_at_login`, so no harm today; untested.
#### Findings for changes.md
- `hub.rs:1660` `Recorder::poll` (file copy + meta write + index inserts) runs under the hub lock on every tick for every recorded entry; bounded by what the follower read this poll (`MAX_READ_PER_POLL` 64 MB worst case). Should fix eventually (worker like git), listed under Lock-held work.
- `hub.rs:764` `set_record(true)` makes `Recorder::new` under the lock (cheap: no I/O until `take_over`), fine.

<!-- STO -->
#### Promise
SPEC 7.5 ("one writer, the follower's recorder thread"; "the archive `.jsonl` is the source of
truth"); SPEC 11 / SECURITY.md "What it writes" rows for `archive/<id>.jsonl`, `<id>/tool-results/`,
`<id>.meta.json`, `<id>.lock`, `<id>/tasks/`; DECISIONS 2026-11-28 · 1.8 (lock with the standard
library's `File::try_lock`, re-index on takeover, rows after every poll); DECISIONS 2026-12-09 ·
note 20 ("another follower records this session" said once, note 30).
The code promises more than the docs: the archive is only appended while it is a prefix of the log
(`CHECK_BYTES` compare), recording stops for good on a shorter or mismatching log or a line over
256 MiB (`archive.rs:10-12, 30-34`); the meta file is written atomically through a temp file; the
lock is retried every 2 s (`RETRY_LOCK`). None of these constants are in SPEC or SECURITY.
#### Code (STO)
- `crates/core/src/store/mod.rs:19` `db_path` — `<app>/ccboard.sqlite`.
- `crates/core/src/store/mod.rs:24` `archive_dir` — `<app>/archive`.
- `crates/core/src/store/archive.rs:31-40` `CHUNK` (8 MiB per poll), `MAX_LINE` (256 MiB), `CHECK_BYTES` (4096), `RETRY_LOCK` (2 s), `KEEP_HOURS` (24).
- `crates/core/src/store/archive.rs:43` `archived_logs` — every `*.jsonl` in the archive folder, sorted by path.
- `crates/core/src/store/archive.rs:57-78` `struct Recorder` — source, id, dir, `owner`, `stopped`, lock fd, retry/copy timers, its own `ClaudeAdapter`, `Watchers`, `Indexer`, task-file set, two "said once" flags.
- `crates/core/src/store/archive.rs:82` `Recorder::new` — builds the indexer with the archive path set.
- `crates/core/src/store/archive.rs:106` `pending_rows` — index rows waiting for a database.
- `crates/core/src/store/archive.rs:111` `archive` — the archive file path.
- `crates/core/src/store/archive.rs:116` `poll` — if not stopped and the lock is held/taken: `copy`, every 5 s `copy_tool_results` and `copy_task_outputs`, `write_meta` when bytes were appended; returns the bytes appended.
- `crates/core/src/store/archive.rs:137` `may_take_over` — not owner, not stopped, retry time reached.
- `crates/core/src/store/archive.rs:143` `take_over` — `take_lock` (slow: re-reads the archive; the hub runs it on a worker).
- `crates/core/src/store/archive.rs:147` `take_lock` — creates the dir, opens `<id>.lock` (create, no truncate; `open_lock`), `try_lock` (`lock_opened`); on failure says "another follower records" once (`busy_said`); on success `resume`. After the lock, `is_at` checks that the open file is still the file at the path (device and inode on Unix; volume serial number and file index on Windows, not compiled here; elsewhere taken as the same): a file `ccboard clean` or the retention unlinked since it was opened keeps nobody out, so the lock is let go and tried again later (issue 39; sweep 4, finding 9).
- `crates/core/src/store/archive.rs:183` `resume` — fresh adapter/watchers/indexer, `db::remove_session` first, then re-reads the archive in whole-line chunks of `CHUNK` through `note`.
- `crates/core/src/store/archive.rs:212` `note` — feeds lines to the adapter and watchers, collects `.output` task files (STO-D1), and only with a connection feeds and flushes the indexer (STO-10).
- `crates/core/src/store/archive.rs:243` `copy` — stat both; log shorter → `stopped`; equal → 0; `still_a_prefix` else `stopped`; read up to `CHUNK` from `have`, cut at the last newline; a chunk with no newline reads on to `MAX_LINE` (STO-7) or stops; appends, then `note`.
- `crates/core/src/store/archive.rs:305` `still_a_prefix` — compares the last `CHECK_BYTES` of the archive with the same window of the log.
- `crates/core/src/store/archive.rs:317` `copy_tool_results` — `<log dir>/<id>/tool-results` → `<archive>/<id>/tool-results` via `copy_newer`.
- `crates/core/src/store/archive.rs:327` `copy_task_outputs` — each collected `.output` file into `<archive>/<id>/tasks/` via `copy_if_grown`.
- `crates/core/src/store/archive.rs:335` `write_meta` — `{session_id, project, title, claude_code_version, started, last_update, turns, original, archived_bytes, recorded_at}` through `write_atomic`.
- `crates/core/src/store/archive.rs:350` `close` / `358` `Drop` — unlock, `owner = false`.
- `crates/core/src/store/archive.rs:365` `write_atomic`, `372` `write_atomic_synced`, `376` `write_replacing` — follow a link, keep the mode, temp next to the target, rename; remove the temp on failure. `write_replacing(…, private)`: a file not there yet is made 0600 on Unix when `private` (the meta.json); `private()` is the `OpenOptions` that create a session's file 0600 (the archive log, the copies, the database through `db::open_waiting`; issue 39). The line numbers here are older than that change.
- `crates/core/src/store/archive.rs:400` `temp_next_to` — `.<name>.<pid>[.n].tmp`, `create_new`, the target's mode before any byte (SYS-29, SYS-30).
- `crates/core/src/store/archive.rs:436` `copy_if_grown` — copy when the destination's size differs, through `private()` and `io::copy`, no longer `fs::copy`, which gave the copy the mode of Claude Code's file (issue 39); `449` `copy_newer` — recursive.
- `crates/core/src/store/archive.rs:541` `session_size` — log bytes + folder bytes (`folder_size`, 525).
#### Tests (STO)
- `crates/core/tests/store.rs::the_recorder_archives_and_indexes` — a byte-for-byte mirror; 6 fts_commands, 3 prompts, 3 turns, the sessions row's turns/project; an appended prompt is archived and indexed; meta.json exists.
- `crates/core/tests/store.rs::a_write_to_the_archive_cut_short_loses_no_line` and `::a_takeover_of_an_archive_that_ends_in_half_a_line_loses_no_line` (issue 31) — an archive left with half a line: after the rest is copied, or after a takeover and then the rest, all 5 prompts are indexed (`archive.rs` `Recorder.noted`: how far the archive is noted, the end of a whole line).
- `crates/core/tests/store.rs::rows_a_failed_flush_kept_are_written_at_the_next_poll_without_new_lines` (issue 39) — a database that refuses writes while a line is archived: 3 prompts; the next poll copies nothing and writes the kept rows: 4, the sessions row's turns 4, and once only (`Recorder.flush_failed`, `Recorder::flush`). Not reached: a recorder closed before the retry.
- `crates/core/tests/store.rs::the_archive_and_the_database_are_made_for_their_user_only` *(unix; issue 39)* — the database, its `-wal` and `-shm`, the archive log, its meta.json and a tool-result copy are 0600 though the sources are 0644; set to 0640, they stay 0640 after the next write, a grown output copied again and the database opened again. Not in it: a task output's copy (the same `copy_if_grown`), the folders, the `.lock` and `.keep` files.
- `crates/core/tests/store.rs::only_one_recorder_records_and_a_replaced_log_stops_it` — the second recorder gets 0 and is not owner; a shorter log sets `stopped` and the archive stays.
- `crates/core/tests/store.rs::a_log_two_processes_append_to_is_archived_whole` — two append handles on one log, 80 whole lines, polls landing on a half-written line: the archive equals the log, 80 prompts each indexed once (issue 15; passed without a change).
- `crates/core/tests/store.rs::tool_results_are_copied_but_never_read` — `<id>/tool-results/b1.txt` is copied byte for byte.
- `crates/core/tests/store.rs::a_line_longer_than_a_chunk_is_archived` — a line of CHUNK+1024 bytes is archived within 4 polls; 3 prompts indexed (STO-7).
- `crates/core/tests/store.rs::without_a_database_the_recorder_keeps_no_index_rows` — `poll(None)` archives and `pending_rows() == 0` (STO-10).
- `crates/core/tests/store.rs::the_recorder_copies_only_task_output_files` — `b1.output` copied to `<id>/tasks/`, `notes.txt` not (STO-D1).
- `crates/core/tests/store.rs::a_lock_a_recorder_holds_is_never_removed` — `remove_free_lock` refuses a held lock, removes a free one (STO-14).
- `crates/core/src/store/archive.rs::tests` *(unix; issue 39, sweep 4 finding 9)* — `a_lock_file_unlinked_before_it_is_locked_makes_no_owner`: a recorder opens the lock file, `remove_free_lock` unlinks it, the recorder locks: it does not own the session, and a second recorder does (two owners before); `a_lock_file_made_since_this_one_was_opened_is_not_removed`: `remove_opened_lock` on a stale handle leaves the lock file a recorder made since. Each seen failing on the same code split into the functions it calls, before the check was added. The retention's half: F-20.
- `crates/core/tests/store.rs::an_atomic_write_keeps_a_link_and_the_files_mode_and_leaves_no_temp_file` — link stays, mode 0600 kept, failed rename leaves no `.tmp` (SYS-3).
- `crates/core/tests/store.rs::an_atomic_write_never_follows_a_link_put_at_its_temp_name` — a planted link at the temp name is not followed (SYS-30).
- `crates/core/src/store/archive.rs::tests::the_temp_file_has_the_targets_mode_before_any_data` — the temp file is empty and 0600 before writing (SYS-29).
#### Shares
- `<id>.lock` file + `File::try_lock` with F-20 (`held`, `remove_free_lock`, `delete_session` refuse a held lock) and F-28 (the hub polls `r.poll(db)` under its lock, `hub.rs:1659-1660`; takes over on the `ccboard-record` worker with its own connection, `hub.rs:1750-1756`).
- `<id>.meta.json` with F-20 (`updated`, `project_of` read `last_update` and `project`), F-27 (replay's turn count from `turns`, DECISIONS note 15), F-39 (`import-ccview` reads a previous version's, and judges a session's age by `archived()`'s `updated` before it marks it with `set_kept`: issue 39).
- `Indexer` (F-21) is fed by `note` with the recorder's own `Watchers` (F-09/F-10/F-11 findings go into `findings`).
- `write_atomic` is used by F-08 (`settings.json`, `write_atomic_synced`), F-09 (`rules.toml` template, `requests.rs:292`), F-26 (the `.diff` file, `requests.rs:660`).
- `ServerFrame::Recorder {sub, on, stopped}` (`frames.rs:603-611`) carries `owner`/`stopped` to the board (F-29/F-46 "rec" indicator).
- `archived_logs` with F-21 (`ensure`), F-20 (`archived`, `archive_bytes`), F-39 (`import-ccview`).
#### Not covered
- `still_a_prefix` mismatch ("the log no longer matches the archive"): only the "shorter" stop is tested. Sequence: the log is replaced by a same-length-or-longer different file → `copy` compares the last 4096 bytes → mismatch → `stopped` set, archive untouched. Right by design; untested.
- The `MAX_LINE` stop (a line over 256 MiB) — untested (too large for a test); the code sets `stopped` and returns 0.
- A log that disappears mid-recording: `copy` returns `Ok(0)` silently, `owner` stays true, `stopped` stays None; the recorder keeps the lock until dropped. Right (the archive is kept); untested.
- `take_over(None)` (the worker's `db::open` failed, `hub.rs:1753` `.ok()`): `resume` re-reads the archive, `remove_session` is skipped, no rows are written; later `poll(Some(db))` writes only the new lines' rows and a `sessions` row at full size → `index::ensure` later believes the index current. Untested, and wrong in a corner (see F-21 findings).
- The archive folder not writable: `take_lock` logs "cannot open the lock file" every 2 s (no "said once" flag; `archive.rs:164-167`) and `copy`'s `create_dir_all`/`open` error is warned every poll (`archive.rs:120-123`), `stopped` never set.
- `write_meta` content (fields, `original`, `archived_bytes`, `recorded_at`) is never asserted; only the file's existence is.
- `copy_task_outputs` when the task file shrinks or is replaced at equal size: `copy_if_grown` compares sizes only, so an equal-size rewrite is never recopied.
- A session id with odd characters: `Recorder::new` and every path builder use `format!("{id}.jsonl")` unchecked; the hub derives ids from log file stems and pointer files, the hub's `safe_id` (`hub.rs:643`) guards only the frames that take an id. Untested at this layer.
- Two polls in a row with the log unchanged (`src_size == have`) write no meta — right; and the meta's `last_update` can lag the archive when the last poll wrote bytes but the adapter saw no timestamp.
#### Findings for changes.md
- **Lock-file and copy errors are logged without a "said once" guard.** `archive.rs:164-167` warns every 2 s per session when the lock cannot be opened (an unwritable archive dir); `archive.rs:120-123` warns once a second when `copy` fails, and never sets `stopped`. With the debug log on (F-36) a single bad folder fills `debug-logs` (note 30 fixed the same pattern for "another follower records"). Severity: nice to have (should fix if the owner sees it on an external volume).
- **`copy_if_grown` is "copy if size differs"** (`archive.rs:440`), not "if grown": a `tool-results` or task file rewritten at the same size is never recopied. Nice to have (document or compare mtime too).

#### Notes (interconnection)
The recorder tails the same log the follower reads, independently (`store/archive.rs`), under the hub lock on every tick (`hub.rs:1660`). `cfg.record` gates five features (F-16 budget, F-20 retention, F-79 approvals, F-13's tray recording item, the index). `write_atomic` (here) is the writer for F-08's settings.json, F-09's rules.toml and F-26's `.diff` files. The `.lock`, `.meta.json`, `.keep` and `<id>/` conventions are read by F-20, F-27 (`turns` from meta.json), F-39 (`import-ccview`) and F-37's footprint rows.

### F-20 Retention: by age and size, keep a session or a project, delete a session

<!-- PRO -->
_PRO: Retention: by age and size, keep a session or a project, delete a session (hub half)_

#### Promise
SPEC 12 `archive_days` 90 / `archive_max_mb` 2000 (0 = no limit), review B.4 (swept hourly, first after 120 s), DECISIONS note 16 (keep marker `<id>.keep`, `archive.keep_projects`; delete refuses a followed/live/recorded session and a bad id; the answers keep the table's filter; vacuum on a thread), PROTOCOL.md `sessions_delete`, `sessions_keep`, `sessions_keep_project` and the `sessions` reply (`kept`, `project_kept`, `total{archive_bytes, db_bytes}`).
#### Code (PRO)
- `hub.rs:221-230` `CLEAN_EVERY`, `CLEAN_FIRST`, `ARCHIVE_DAYS`, `ARCHIVE_MAX_MB`.
- `hub.rs:1493-1500` `tick` — schedule the first sweep at `now + CLEAN_FIRST`, then every `CLEAN_EVERY`.
- `hub.rs:1602` `Inner::clean` — only with a DB and `record` on; limits from settings (≤ 0 → none); `keep_projects`; `clean_archive_except(dir, db, days, max_mb, &keep, &running_ids(), false, now)`; logs what went. The sessions this hub follows or replays, and the live list, are never removed, by age or by size: a replay has no recorder to hold its session (issue 39; sweep 4, finding 7). `now` is a parameter (`Hub::clean_at`, for tests; `clean_now` passes the clock).
- `hub.rs:566` `Hub::clean_now` — the same on demand (`ccboard clean`? the CLI's own; here the tests).
- `hub.rs:1765` `Inner::running_ids` — every followed session id (live or replayed) ∪ the last `live` list.
- `requests.rs:190-226` `SessionsDelete` — per id: `bad_frame` (unsafe id), `session_running` (in `running_ids`), else `delete_session(dir, db, id, notes)` → `Refused::Held` → `session_running`, `Refused::Index(e)` → `delete_failed`; an `error` frame per refusal sent at once; `vacuum_later` if anything went; then `sessions_reply(query, day)`.
- `requests.rs:227-240` `SessionsKeep` — `set_kept(dir, id, keep)` per safe id (errors only logged), then the reply.
- `requests.rs:241-260` `SessionsKeepProject` — rewrite `archive.keep_projects` in settings, then the reply.
- `requests.rs:333` `sessions_reply` — `sessions(db, query, day with local offset, 500)`, `mark_kept(rows, dir, keep)`, `total` = `archive_bytes(dir)` + DB file + WAL sizes.
- `requests.rs:802` `fn vacuum_later` — `db::vacuum(path)` on the `ccboard-vacuum` thread.
#### Tests (PRO)
- `tests/hub.rs::the_archive_is_swept_with_the_retention_settings` — nothing at the first tick; at `CLEAN_FIRST + 1` the 100-day-old log goes, the 3-day-old stays, notes stay; `archive_days: 0` → none removed; recording off → `clean_now` 0; on → 1.
- `tests/hub.rs::the_retention_leaves_a_session_that_is_being_replayed` (issue 39) — two old archived sessions, one replayed: `clean_at` removes one (two before: the replayed one went too).
- `tests/hub.rs::sessions_are_kept_and_deleted_but_never_one_followed` — `kept`/`project_kept` false; `total` sizes > 0; `sessions_keep` writes `old1.keep`; `sessions_keep_project` sets the setting; the answer keeps `query`; delete: `bad_frame`, `session_running` (followed), `session_running` (replayed by another client), the free one goes with its keep marker; `sessions` last.
- `tests/hub.rs::a_day_older_than_the_newest_500_sessions_still_lists_its_sessions` — `sessions` with `day` finds a session beyond the newest 500 (PRO-8).
#### Shares
- `store::archive::{clean_archive, delete_session, set_kept, mark_kept, archive_bytes}` with F-20's store half; `store::settings::keep_projects` and the key `archive.keep_projects` with F-24; `Inner.live` and `Entry.follower` (via `running_ids`) with F-28/F-42; `cfg.record` with F-19; the `sessions` frame with F-52 (the sessions screen).
#### Not covered
- Delete of a session another client is replaying: covered (`old2`). Delete of a session whose Build is in flight (entry has `building: true` and no follower yet): `running_ids` does not see it (no follower, and a replay is never in `live`), so the archived log is deleted while `Build::run` reads it; the replay then follows a vanished file. Narrow; untested.
- `running_ids` uses the last `live` list, up to `LOCATE_EVERY` (1 s) stale: a session that started this second is deletable if it is already archived — `delete_session`'s `Refused::Held` catches it only if a recorder holds it. Untested.
- `sessions_keep` with an unsafe id is silently skipped (no `error`), unlike delete; not documented.
- `sessions_keep_project` with `query`/`day` filters the reply but the `project_kept` mark on rows of *other* projects is unchanged: fine, untested.
- `clean` with `record` off does nothing, as the doc comment says; the setting change `archive_days` reaches the next hourly sweep, not now; not documented.
- `archive_max_mb` path (size limit) is not exercised through the hub (only `days`).
#### Findings for changes.md
- **`sessions_reply` walks the whole archive under the hub lock** (should fix): `requests.rs:345` `archive_bytes(&dir)` plus `requests.rs:340` `mark_kept` (a `stat` per row) on every `sessions`, `sessions_delete`, `sessions_keep`, `sessions_keep_project`. With a 2 GB archive of thousands of files this is a directory walk under the lock each time the sessions screen opens.
- **`clean_archive` under the hub lock** (should fix): `hub.rs:1619-1627`, hourly and at `clean_now`; it walks the archive, deletes files and DB rows. Move to a worker like the recorder's takeover.
- **`delete_session` under the hub lock** (nice to have): `requests.rs:207`, file removes + DB deletes per id; user-initiated, few ids.

<!-- STO -->
#### Promise
SPEC 12 `archive_days` 90, `archive_max_mb` 2000, `archive.keep_projects` `[]` + `<id>.keep`;
SECURITY.md "What it deletes" rows 1 and 2 (90 days / 2,000 MB, 0 = no limit, oldest first, never
one used in the last 24 hours, recorded or kept, never notes and bookmarks; delete from the sessions
screen, then VACUUM); DECISIONS 2026-11-30 review B.4 (hub: 2 min after first tick, then hourly,
only while recording); DECISIONS 2026-12-11 note 16 (two lines: keep marker and `keep_projects`,
delete refuses running/held/bad id, vacuum on a thread with its own connection).
The code promises more: `KEEP_HOURS` 24 is a constant (`archive.rs:40`); a dry run; the board's
`ack:` lists go with the session (BRD-21); the `diffs/<id>-*.diff` files go too (note 11).
#### Code (STO)
- `crates/core/src/store/archive.rs:468-481` `struct Archived` — id, `updated` (meta's `last_update`, else the log's mtime), `size`, `held`, `kept`, `project`.
- `crates/core/src/store/archive.rs:484` `keep_marker` — `<dir>/<id>.keep`.
- `crates/core/src/store/archive.rs:489` `set_kept` — write an empty marker, or remove it (NotFound is Ok).
- `crates/core/src/store/archive.rs:502` `mark_kept` — sets `SessionRow.kept` (marker exists) and `project_kept` (`project ∈ keep_projects`) on the sessions list's rows.
- `crates/core/src/store/archive.rs:517` `archive_bytes` — sum of `session_size` over every archived log.
- `crates/core/src/store/archive.rs:547` `project_of` — `project` from meta.json, None when missing/corrupt.
- `crates/core/src/store/archive.rs:553` `updated` — meta's `last_update` through `parse_ms`, else `paths::mtime` of the log (0 when unreadable).
- `crates/core/src/store/archive.rs:570` `remove_free_lock` — take the lock, unlink while holding it, unlock (STO-14); only the file that was locked is unlinked (`remove_opened_lock`, `is_at`: one made at the path since is a recorder's; issue 39).
- `crates/core/src/store/archive.rs:583` `held` — open + `try_lock`; locked by another = held.
- `crates/core/src/store/archive.rs` `any_held(dir)` (issue 39, `pub(crate)`) — true when `held` says so for the id of any `*.lock` file in the folder; false when the folder cannot be read. Used by the hub's `speaks_for_all` (F-15, F-16). No test of its own: reached through `of_two_processes_on_one_data_folder_the_one_that_records_posts_the_budget_alert`.
- `crates/core/src/store/archive.rs:598` `archived` — every archived session, oldest `updated` first.
- `crates/core/src/store/archive.rs:626` `clean_archive(dir, conn, days, max_mb, keep_projects, dry_run, now)` — removable = not held, not kept, not in a kept project, updated more than `KEEP_HOURS` ago; `days`: older than `d` days; `max_mb`: then the oldest until `total <= mb·MiB`; sorted oldest first; unless dry run, `remove_archived` per session: its lock is taken first and held until its files are gone (a session whose lock a recorder took since the list was made stays, and is left out of the answer), then `db::remove_session`, `settings::drop_acks`, remove `<id>.{jsonl,meta.json,keep,lock}` (the lock file last), `<id>/`, and `remove_diffs` in `<app>/diffs` (issue 39; sweep 4, finding 9). `clean_archive` is `clean_archive_except` with no session in use; the hub passes the ones it follows or replays (`in_use`, skipped by age and by size).
- `crates/core/src/store/archive.rs:690` `enum Refused` — `Held`, `Index(String)`.
- `crates/core/src/store/archive.rs:701` `delete_session(dir, conn, id, notes)` — refuse a held lock; one transaction: `remove_session`, `drop_acks`, with `notes` `notes::drop_session`; then the four files, the folder, the diffs. Kept or not.
- `crates/core/src/store/archive.rs:731` `remove_diffs` — every `<id>-*.diff` in the diffs folder.
- `crates/core/src/store/db.rs:144` `remove_session` — `DELETE` from the 13 `SESSION_TABLES`.
- `crates/core/src/store/db.rs:156` `vacuum(path)` — `open` (migrates, busy 5 s) then `VACUUM`.
- `crates/core/src/store/settings.rs:99` `drop_acks` — deletes `ack:<pane>:<session>` keys (pane id without a colon).
- `crates/core/src/store/settings.rs:257` `keep_projects` — `archive.keep_projects` as a list of strings, else empty.
- `crates/core/src/store/notes.rs:137` `drop_session` — `notes`, `fts_notes`, `bookmarks` of one session.
#### Tests (STO)
- `crates/core/tests/store.rs::retention_removes_only_what_it_should` — dry run lists but removes nothing; `days=30` removes the 40-day-old session, its rows and its `.diff`, keeps the recent one, keeps notes (searchable, also after `reindex`); `max_mb=Some(0.0)` with everything within 24 h removes nothing.
- `crates/core/tests/store.rs::a_kept_session_and_a_kept_project_survive_the_retention` — `.keep` and `keep_projects` (project from meta.json) survive; unkept goes; `mark_kept` flags `kept`/`project_kept`.
- `crates/core/tests/store.rs::deleting_an_archived_session_removes_its_files_and_rows_and_its_notes_when_asked` — files, folder, `.keep`, `.diff`, rows gone; notes kept with `notes=false`, dropped (notes, bookmarks, fts_notes) with `true`; a held session → `Refused::Held`.
- `crates/core/tests/store.rs::the_vacuum_runs_beside_a_connection_in_a_read_and_frees_the_pages` — freelist > 0 after deletes; `vacuum` succeeds while another connection is in `BEGIN`; freelist 0 after.
- `crates/core/tests/store.rs::retention_drops_the_seen_lists_of_the_sessions_it_removes` — `ack:*:<gone>` keys removed, others kept (BRD-21).
- `crates/core/tests/store.rs::retention_never_removes_a_session_a_recorder_holds` — the held one and its lock stay (STO-17).
- `crates/core/tests/store.rs::retention_never_removes_a_session_in_use` (issue 39) — `clean_archive_except` leaves the sessions named in use. Written with the fix; the test seen failing is the hub's (`the_retention_leaves_a_session_that_is_being_replayed`).
- `crates/core/src/store/archive.rs::tests::the_retention_takes_a_sessions_lock_before_its_files` *(unix; issue 39)* — `remove_archived` on a session a recorder holds: false, the log and the lock stay; once the recorder is gone: true, both gone.
- `crates/core/tests/store.rs::retention_by_size_removes_the_oldest_until_under_the_limit` — oldest and middle go, newest stays at `max_mb = newest's size`.
- `crates/core/tests/store.rs::a_limit_of_zero_is_no_limit_for_every_caller` — `clean_archive` with `days` or `max_mb` of 0 (or less), alone or together, removes nothing from two 40-day-old sessions; 30 days still removes both (changes.md A2).
#### Shares
- Settings keys `archive_days`, `archive_max_mb`, `archive.keep_projects` with F-24 (store) and F-51 (the settings screen, `app/src/shell/Screens.tsx:78-79, 799-803`); the hub reads them in `clean()` (`hub.rs:1606-1618`), 0 or unset → None.
- `<id>.keep` and `project_kept` with F-52 (sessions screen: `SessionsKeep`, `SessionsKeepProject`, `SessionsDelete` frames, `requests.rs:190-259`; `sessions_reply` marks rows and sends `archive_bytes` + `db_bytes`, `requests.rs:333-349`).
- `safe_id` (no dot first, no separator, no colon; issue 39 added the dot: `.` named the archive folder itself and a delete emptied it) is the hub's check of an id before `delete_session`/`set_kept`; `archive::delete_session` has the same floor of its own (`Refused::NotAnId`), and the HTTP export route the same rule. Tests: `hub.rs` unit `an_id_that_could_leave_the_archive_folder_is_refused`, `tests/store.rs::deleting_a_name_that_is_not_a_sessions_id_removes_nothing`, `serve/tests/server.rs` (the export's 400s).
- `vacuum_later` (`requests.rs:801-813`) runs `db::vacuum` on the `ccboard-vacuum` thread after any delete.
- `ack:<pane>:<session>` settings keys with F-64 and F-69 (errors/tasks panes' cleared entries).
- `diffs_dir` / `remove_diffs` with F-26.
- `ccboard clean` (F-39, `queries.rs:421-470`) removes free locks of sessions not live, then calls `clean_archive` with the flags as given.
- Hub test `crates/core/tests/hub.rs::the_archive_is_swept_with_the_retention_settings` and `::sessions_are_kept_and_deleted_but_never_one_followed` (PRO) cover the frame paths.
#### Not covered
- `days` and `max_mb` both set: `gone` from `days` first, then `total` minus those, then the oldest removable not already in `gone` (`archive.rs:655-666`). Right; untested together.
- `Refused::Index` (the transaction fails): nothing is deleted on disk. Untested.
- A meta.json missing or corrupt: `updated` falls back to the log's mtime (0 when the file cannot be stat'ed → oldest of all), `project_of` is None so a kept *project* cannot protect that session. Partly tested (a meta without a time: the mtime stays its age).
- A `last_update` without milliseconds or with an offset is accepted by `parse_ms` (`time.rs:30-59`); a junk string falls back to mtime. Untested here.
- A session held *and* in `gone` cannot happen (filtered first), but a recorder taking the lock between `archived()` and the file removals: `remove_file` of the lock while another process holds it succeeds on Unix (the holder keeps its fd; a third process can then create a fresh lock). STO-14 fixed this for `remove_free_lock`, and issue 39 for `clean_archive` (`remove_archived` takes the lock before the files; under a unit test). `delete_session` (`archive.rs:720-722`) is as it was by this note; not read again here.
- `delete_session` of a session a *hub entry follows* is refused by the hub (`running_ids`), not by the store; the CLI has no delete.
- `drop_acks` on a key `ack:a:b:<session>` (pane id with a colon) is kept on purpose (`settings.rs:111`); untested.
#### Findings for changes.md
- **`ccboard clean --archive-days 0` / `--archive-max-mb 0` is no limit** — fixed (changes.md A2, 2026-12-11): a limit of 0 or less is no limit in `clean_archive` itself, so SECURITY.md's "0 for no limit" holds for the command line and the hub alike. Test: `crates/core/tests/store.rs::a_limit_of_zero_is_no_limit_for_every_caller`.
- **`clean_archive`'s database removal is not one transaction** (`archive.rs:669-674`: 13 `DELETE`s + `drop_acks` autocommit each, per session), unlike `delete_session` (`archive.rs:710-718`). A crash between leaves partial rows that `ensure` repairs only if the files are gone too. Nice to have.
- **Unreadable log = infinitely old.** `updated` → `paths::mtime` → 0 (`archive.rs:561-564`, `paths.rs:188-190`), so a log whose metadata cannot be read is the first candidate for removal, and a corrupt meta.json loses the `keep_projects` protection (`archive.rs:547-551, 637-641`). Nice to have (skip a session whose age is unknown).
- **Lock unlinked without holding it** in `delete_session` (above; `clean_archive`'s is fixed, issue 39). Nice to have (reuse `remove_free_lock`).
- `archive_bytes` walks every archive file on every `sessions` frame (`requests.rs:345`); with thousands of tool-result files that is a directory walk per keystroke in the sessions filter. Nice to have (perf).

#### Notes (interconnection)
Retention has two callers with different rules: the hub maps 0 to "no limit" (`hub.rs:1607-1614`), the CLI does not (changes.md A2). Keep is a file marker plus a setting, both read by `clean_archive`, `mark_kept` and the sessions screen (F-52). `sessions_reply` walks the whole archive under the lock for the sizes line (changes.md B7). `delete_session` is refused by `running_ids()`, which reads `Entry.follower` and `Inner.live` (F-28, F-42): a replay on another client counts as running.

### F-21 The SQLite index and `reindex`

<!-- STO -->
#### Promise
SPEC 7.5 (one SQLite file, WAL, the table list, FTS5, `docs/SCHEMA.md` generated, `reindex`
rebuilds from the archive); SCHEMA.md (schema version 1, migrations forward only, each one
transaction adding one `schema_version` row; which tables `reindex` rebuilds and which stay);
DECISIONS 1.8 (`rusqlite` 0.37 bundled, FTS5 compiled in), 1.11 (SCHEMA.md rewritten by the test,
fails on a column without a comment); review STO-12 (migration race between the app and `serve`).
The code promises more: `busy_timeout` 5 s (200 ms for the hook), `synchronous=NORMAL`,
`PRAGMA quick_check`, `index_file` skips an archive whose size equals the `sessions.size` row.
#### Code (STO)
- `crates/core/src/store/db.rs:13` `SCHEMA_VERSION` = 1; `16-58` `MIGRATIONS[0]` — the whole schema: 9 session tables, `notes`, `bookmarks`, `layouts`, `settings`, `approvals`, 5 FTS5 virtual tables, 2 indexes.
- `crates/core/src/store/db.rs:62` `SESSION_TABLES` — the 13 (table, session column) pairs `remove_session`/`reindex` clear.
- `crates/core/src/store/db.rs:79` `open` — `open_waiting(5 s)`; `85` `open_waiting` — create the dir, `busy_timeout`, WAL, `synchronous=NORMAL`, `migrate`.
- `crates/core/src/store/db.rs:98` `open_in_memory` — tests.
- `crates/core/src/store/db.rs:105` `version` — creates `schema_version` if missing, `max(version)` else 0.
- `crates/core/src/store/db.rs:115` `migrate`, `123` `migrate_from` — `BEGIN IMMEDIATE`, re-read the version inside, run `MIGRATIONS[current]`, insert the row, commit (STO-12).
- `crates/core/src/store/db.rs:144` `remove_session` — see F-20.
- `crates/core/src/store/db.rs:156` `vacuum` — see F-20.
- `crates/core/src/store/db.rs:161` `quick_check` — `PRAGMA quick_check == "ok"`.
- `crates/core/src/store/db.rs:168` `COMMENTS` — every table and column's one-line meaning; `fts.<col>` shared by the five FTS tables.
- `crates/core/src/store/db.rs:384` `comment` — lookup with the `fts_*` → `fts.` rewrite.
- `crates/core/src/store/db.rs:394` `schema_markdown` — SCHEMA.md from `sqlite_master` + `PRAGMA table_info` + indexes (STO-D2).
- `crates/core/src/store/index.rs:21` `PROMPT_CHARS` = 500 (the `turns.prompt` cut).
- `crates/core/src/store/index.rs:25-32` `struct Pending` — texts, findings, changed turn/call/file/test keys.
- `crates/core/src/store/index.rs:35-57` `struct Indexer` / `new` — its own `State`, call map, meta, size, archive path.
- `crates/core/src/store/index.rs:60` `pending_rows`; `65` `set_archive`.
- `crates/core/src/store/index.rs:70` `feed` — `texts(e)` then `state.apply(e)`; an `Upsert` delta on `turns`/`calls`/`files`/`tests` marks that key pending.
- `crates/core/src/store/index.rs:94` `texts` — prompts (non-empty), final non-error answers, Bash commands, changed paths (normalized, non-error results), findings.
- `crates/core/src/store/index.rs:134` `flush` — one transaction: `INSERT OR REPLACE` into `prompts`/`answers`, plain `INSERT` into `fts_*`, `findings`, then `write_turns`, `write_calls`, `write_files` (+ `file_versions`), `write_tests`, `write_session`.
- `crates/core/src/store/index.rs:163-238` `write_turns`, `write_calls`, `write_files`, `write_tests`, `write_session` — `INSERT OR REPLACE` from the derived state; `sessions.cost` is the saved total.
- `crates/core/src/store/index.rs:242` `word` — a serde name lowercased; `249` `first_int` — the first integer of the tests summary.
- `crates/core/src/store/index.rs:260` `parse_with_watchers` — whole-file parse with watchers. It was the reindex path; since issue 39 `index_file` feeds the adapter and the watchers itself, a chunk at a time, and nothing in the workspace calls this function any more (a grep of `crates` and `app/src-tauri`; it is `pub`, so nothing warns).
- `crates/core/src/store/index.rs:277` `index_file` — skip when `sessions.size == file size`, and when a recorder holds the session's lock (`recorded` → `archive::held`: the size differs between an append and the flush, and the rows went in twice); else `remove_session`, then the file is fed a chunk of whole lines at a time (`archive::CHUNK`) with a flush per chunk, never whole in memory; the file's size is stored only with the last chunk, so a run cut short is not "current" (issue 39; sweep 4, finding 6).
- `crates/core/src/store/index.rs:303` `ensure` — `index_file` for every archived log; returns how many.
- `crates/core/src/store/index.rs:318` `reindex` — `remove_session` for every `sessions.id` but a session being recorded, which keeps its rows (issue 39), then `ensure`.
- `crates/core/src/store/query.rs:59` `open_readonly` — `SQLITE_OPEN_READ_ONLY | URI | NO_MUTEX`, busy 5 s.
- `crates/core/src/store/query.rs:81` `query_readonly(conn, sql, params, limit)` — trim `;`, `prepare(inner).readonly()` else `NotReadOnly`, wrap `SELECT * FROM (<sql>) LIMIT n` (n ≤ 1000, default 50), progress handler every 10 000 steps stopping after 5 s, `TooSlow` when interrupted past the limit. A size limit too (issue 39; sweep 4, finding 2): the rows' bytes are counted while they are collected (a text its length, anything else 8), past `MAX_BYTES` 8 MiB the query fails with `QueryError::TooLarge` ("the answer is larger than 8 MB: ask for fewer rows or shorter values"), and one text is cut at `MAX_VALUE_BYTES` 1 MiB before it is copied, never inside a character (`cut`).
- `crates/core/src/store/query.rs:112` `run` — prepare, `readonly()` again, bind params as text, rows to JSON (`json`, 68: blobs as `<n bytes>`).
#### Tests (STO)
- `crates/core/tests/store.rs::schema_has_a_version_and_survives_a_reopen` — version == `SCHEMA_VERSION`, `quick_check` ok, no migration runs twice.
- `crates/core/src/store/db.rs::tests::a_step_another_process_ran_after_this_one_read_the_version_is_skipped` — a stale read of version 0 followed by another process's migration: no error, version = 1 (STO-12).
- `crates/core/tests/store.rs::index_and_search_by_kind` — `ensure` indexes 2 sessions (also F-22).
- `crates/core/tests/store.rs::a_second_run_does_not_reparse_and_a_grown_archive_is_reindexed` — second `ensure` is 0; an appended line → 1; no duplicate fts_commands rows.
- `crates/core/tests/store.rs::reindex_rebuilds_the_same_rows` — a dump of 9 tables is identical after `reindex`; findings are indexed.
- `crates/core/tests/store.rs::a_session_a_recorder_holds_is_left_to_its_recorder` (issue 39) — `ensure` over an archive whose session a recorder holds indexes 0 (1 before). `::an_archive_is_indexed_a_chunk_at_a_time` — a two-chunk log takes one write more than a small one (15, not 14).
- `crates/core/tests/query.rs::a_select_works_and_is_limited` — columns and rows, `Some(2)` limit, 1,000 cap on a recursive CTE.
- `crates/core/tests/query.rs::an_answer_has_a_size_limit_and_a_long_value_is_cut` (issue 39) — a 2 MiB text comes back as 1,048,576 bytes; 20 rows of 1 MiB fail with `TooLarge`. Failed before on both in turn (the value came whole; `Ok(20)`).
- `crates/core/tests/query.rs::writes_are_refused` — UPDATE/DELETE/DROP/INSERT → `NotReadOnly`; two statements error; ATTACH/PRAGMA error; VALUES and WITH work; a read-write connection still refuses an UPDATE.
- `crates/core/tests/query.rs::a_query_that_never_ends_is_stopped_after_five_seconds` — `TooSlow` between 5 and 7 s; the connection still works.
- `crates/core/tests/query.rs::the_schema_document_is_current_and_every_column_is_explained` — no column without a comment; `docs/SCHEMA.md` equals `schema_markdown`.
#### Shares
- Every table is read by F-22 (search/stats/history/days/spend), F-23 (`notes`, `bookmarks`, `fts_notes`), F-24 (`settings`, `layouts`), F-16 (`turns.started`, `turns.cost`), F-79 (`approvals`).
- `Indexer` is fed by F-19's recorder (`archive.rs:237-238`) and by `index_file`.
- `State` (F-04) is the indexer's source of rows: a slice change (new field, new key scheme) changes the index; `turns`, `calls`, `files`, `tests` keyed lists.
- `remove_session` with F-20; `db::open` is called by the hub, the CLI's `store()` (`queries.rs:23-25`, which runs `ensure` before `sessions`/`grep`/`stats`/`history`/`export`), the hook (`hook.rs:236`, 200 ms busy), the app (`settings::recording`), `diag::retention` (`diag.rs:145`) and `vacuum`.
- `query_readonly` with F-39 (`ccboard query`) and F-56 (a user pane's `permissions.query`; `docs/archive/phases.md:296`).
- `docs/SCHEMA.md` is generated (test in `query.rs`); `CCBOARD_UPDATE_EXPECTED=1` rewrites it.
- CLI tests `crates/cli/tests/cli.rs::sessions_grep_stats_history_reindex`, `::query_is_read_only_and_answers_the_letter_count` (SYS).
#### Not covered
- A migration from an older schema: there is only version 1, so `migrate_from` with `MIGRATIONS.len() > 1` has never run; the loop's re-read-inside-the-transaction is tested only for the race on a fresh file. A future migration 1→2 that fails mid-way rolls back (one transaction) — right by construction, untested.
- A database file that is not SQLite / corrupt: `open` fails → the hub runs without a database (`hub.rs` uses `Option<Connection>`); `quick_check` is called by no production code I read (only the test).
- `index_file`'s same-size shortcut: an archive rewritten in place to the same size is not re-indexed (`index.rs:288`). Untested; wrong in that corner (rare: archives are append-only).
- `flush` with plain `INSERT` into `fts_*`: safe because every path clears the session first (`resume`, `index_file`), but a `flush` after `take_over(None)` then `poll(Some)` (see F-19) indexes only the tail while `write_session` records the full `size`, so `ensure` never repairs it. Untested.
- `word()` on a status enum that serializes to a non-string → empty string row. Untested.
- `first_int("no digits")` → None → `tests_failed` NULL. Untested.
- `query_readonly` with `limit: Some(0)` → `LIMIT 0` → no rows (right). `params` more than the placeholders → rusqlite error. Untested.
- `open_readonly` on a path that does not exist: `SQLITE_OPEN_READ_ONLY` fails (no create) — right; untested.
- `schema_markdown` index column parsing (`rsplit_once('(')`) on a multi-column or expression index would mis-render — only two simple indexes exist.
#### Findings for changes.md
- **SQL built with `format!`** in `remove_session` (`db.rs:147`), `flush` (`index.rs:140-146`), `drop_session` (`notes.rs:140`), `search` (`search.rs:188-201`), `history` (`search.rs:688-693`): every interpolated piece is a compile-time constant (table names, `kind`, `order`, `cond`); user text is always a bound parameter. No injection surface found. `query_readonly` runs user SQL by design, read-only, limited and timed; its `LIMIT {limit}` is a clamped integer.
- **`index_file` same-size heuristic** (`index.rs:288`) — a rewritten archive of equal size is treated as current. Nice to have (compare the meta's `recorded_at` or an mtime too; low risk).
- **Takeover with no database leaves a permanent hole** (`archive.rs:188-192, 233-235` + `hub.rs:1753`): see F-19 Not covered. Nice to have (set a "needs reindex" flag so the next `poll(Some)` re-indexes from the start).
- `db::open` is used to *read one setting* (`settings::recording`, `windows_open`, `diag::retention`): each runs the migrations under `BEGIN IMMEDIATE` with a 5 s busy wait, before the debug log starts for `retention`. Correct but heavier than needed; a read-only open would do. Nice to have.

### F-22 Search, stats, file history and approvals queries; the search screen

<!-- PRO -->
_PRO: Search, stats, file history and approvals queries (hub half)_

#### Promise
PROTOCOL.md `search{query, kind?, limit}` (an empty query with a kind lists the newest), `sessions{query?, day?}`, `days{since?}` (366), `stats{since?, project?}`, review PRO-21 (search and export off the lock, a read-only connection of their own), PRO-8 = STO-2 (the day filter before the 500 cut). `file_history` is F-76, `approvals` F-79 below.
#### Code (PRO)
- `hub.rs:442-453` `Hub::receive` — `Search`/`Export` with a DB: the app dir taken under the lock, then `requests::off_lock`.
- `requests.rs:540` `fn off_lock` — opens `query::open_readonly(db_path)` (→ `no_store` on failure); `Search`: `SearchOptions{limit: min(limit or 50, 500), kinds: [kind] when given}` → `search(conn, query, opts)` → `ServerFrame::Search{hits}`; `Export` → `export(...)` (F-25).
- `requests.rs:178` `Sessions` → `sessions_reply` (F-20).
- `requests.rs:261-271` `Days` — `days(db, since or 366 (≥ 1), now, local_offset())` → `ServerFrame::Days{rows}`.
- `requests.rs:320-324` `Stats` — `stats(db, since, project, now)` → `ServerFrame::Stats{rows}`.
- `requests.rs:728` `fn local_offset` — `chrono::Local::now().offset().fix()`, read here only.
- `requests.rs:18-31` `trait Logged` — a store error is logged with the caller's location; the request then gets no reply (review B.1).
- `requests.rs:40` `Inner::request` — no DB → `error no_store` for every store request but `shell`.
#### Tests (PRO)
- `tests/hub.rs::requests_read_and_write_the_store` — `search pytest` → first hit kind `commands`; `sessions` lists the recorded `s1`; `file_history` of the own session excludes it.
- `tests/hub.rs::a_day_older_than_the_newest_500_sessions_still_lists_its_sessions` — `sessions` with `day`.
- `tests/hub.rs::without_a_database_unknown_and_repeated_hello_frames_are_still_ignored` — `settings_get` without a DB → `no_store`.
- `tests/hub_slow_export.rs::a_blocked_export_does_not_delay_another_sessions_frames` — the `off_lock` path (export side).
#### Shares
- `store::search::{search, sessions, days, stats, SearchOptions}` with F-21/F-22's store half; `store::query::open_readonly` with F-39 (`ccboard query`) and F-56 (`pane_answer`); `local_offset` with F-16 (`Spend`) and F-20 (`sessions` day).
#### Not covered
- `search` with an unknown `kind` finds nothing (requests.rs:565 comment): untested here.
- `days`, `stats` have no hub test (store tests may cover the functions).
- `search` runs off the lock but on the client's serve thread (routes.rs:287): a 500-hit regex over a big index delays that client's later frames, nobody else's; untested beyond the export case.
- `off_lock` is reached only when `inner.db.is_some()` at hub.rs:445; a DB that was open at start and later fails to open read-only → `no_store` from `off_lock`: fine.
- A store error (`Logged`) gives the client *no reply*: the board waits for ever on e.g. `stats`. Not documented.
#### Findings for changes.md
- Store errors answered with silence (requests.rs:18-31, by design B.1): nice to have an `error store_failed` so the board can stop waiting.
- `requests.rs:263`/`322` `days`/`stats` run their SQL under the hub lock (aggregates over the index; small today).

<!-- STO -->
#### Promise
SPEC 7.5 (queries: search, sessions list, stats per day and project with working/waiting time,
history, approvals with the allow rules to paste); SPEC 15 "Search over 100 sessions under 100 ms";
DECISIONS 1.8 (five FTS kinds, tool output not indexed, approvals a table, statistics by UTC day),
2026-12-02 (a regex-looking pattern that is invalid is searched literally), review STO-1, STO-5
(ordered in SQL, read to the limit), STO-13 (one UTC offset for the day view), STO-15 (`_`/`%` are
letters), 9.3a (empty query = newest), 9.3b (`record_approval` called by the hub), 9.3c (`days`),
PRO-8 = STO-2 (`sessions` with `day`). Approvals live in `store/settings.rs`, not `search.rs`.
#### Code (STO)
- `crates/core/src/store/search.rs:15` `KINDS` — `commands`→`fts_commands`, `files`→`fts_paths`, `prompts`, `answers`, `notes`.
- `crates/core/src/store/search.rs:27-40` `struct Hit`; `44-70` `struct SearchOptions` + `Default` (all kinds, limit 50, `now`).
- `crates/core/src/store/search.rs:73` `fts_query` — every `\w+` word quoted as an FTS5 phrase.
- `crates/core/src/store/search.rs:83` `iso` — seconds → `YYYY-MM-DDTHH:MM:SS.mmmZ` (`civil_from_days`, 97).
- `crates/core/src/store/search.rs:109` `session_filters` — project (exact or `substr(...) = "<project>/"`, STO-15) and `last_update >= iso(now − days)`.
- `crates/core/src/store/search.rs:132` `search` — empty pattern → `newest`; regex when it has regex chars, builds, and stacks no quantifier (STO-1), else literal words + FTS `MATCH`; one `UNION ALL` over the kinds ordered `started DESC, seq DESC, k`, rows read until `limit` hits, the first matching line of each text whitespace-collapsed.
- `crates/core/src/store/search.rs:226` `newest` — per kind `ORDER BY s.started DESC, e.seq DESC LIMIT ?`, merged, truncated.
- `crates/core/src/store/search.rs:289-310` `struct SessionRow` (with `kept`, `project_kept`).
- `crates/core/src/store/search.rs:316` `sessions(conn, query, day, limit)` — `LIKE … ESCAPE '\'` on title/project/id, optional `[from, to)` on `started` from `day_bounds` (363), `LIMIT`.
- `crates/core/src/store/search.rs:372-403` `struct StatsRow`; `417` `stats(conn, days, project, now)` — per (UTC day of `started[..10]`, project): sessions, turns, cost, working, waiting (`add_turns`, 489: gap to the next prompt capped at `WAIT_CAP_MS`), commands, failed, edits, tools, test turns/green, top 5 files, pass rate; newest first.
- `crates/core/src/store/search.rs:514-531` `struct DayRow`; `535` `local_day(ts, offset)`; `541` `local_day_start(now, offset)`; `553` `local_week_start(now, offset)` (Monday).
- `crates/core/src/store/search.rs:565` `spend(conn, from, to)` — turns with a cost, coarse text cut a day either side, exact numeric compare after `parse_ms` (F-16's half).
- `crates/core/src/store/search.rs:592` `days(conn, since, now, offset)` — sessions that *started* in the window, grouped by local day (STO-13), oldest first.
- `crates/core/src/store/search.rs:648-669` `struct Change`; `672` `history(conn, path, project, exclude, limit)` — `file_versions` by exact normalized path or folder prefix, joined with sessions and turns, newest first; prompt's first line.
- `crates/core/src/store/settings.rs:119-143` `SUBCOMMANDS`, `RUNNERS`; `146` `record_approval(conn, project, command, time)`; `160` `prefix` — the words a rule should match (VAR= prefixes dropped, `x run tool`, `python -m mod`, sub-commands); `193` `rule` → `Bash(<prefix>:*)`; `199-210` `struct Suggestion`; `213` `suggest(conn, days, now)` — count per prefix since `now − days`, most often first, ties in first-seen order.
#### Tests (STO)
- `crates/core/tests/store.rs::index_and_search_by_kind` — `pytest` → one commands hit; `echo one` across answers/commands/prompts; a `prompts`-only search; `files` kind lists three paths; a regex (`rm -rf \w+`); case sensitivity and `ignore_case`.
- `crates/core/tests/store.rs::an_invalid_regex_is_searched_as_the_words_typed` — `C++` literal, `a**` literal, `a[b` literal, `to C\+\+` still a regex, `C++ rust` finds nothing (STO-1).
- `crates/core/tests/store.rs::an_empty_query_with_a_kind_lists_the_newest` — newest session first then turn, `limit 2` is a prefix, an unknown kind is empty (9.3a).
- `crates/core/tests/store.rs::the_day_view_groups_by_the_local_day_it_is_given` — a 23:30Z session moves a day east; totals equal; oldest first (9.3c).
- `crates/core/tests/store.rs::the_day_view_takes_the_sessions_that_started_in_its_window` — a long-running session started before the window is not a row (STO-13).
- `crates/core/tests/store.rs::stats_per_day_and_project` — two days, commands/failed/test turns/top file/pass rate, `Some(1.0)` days, a project filter that matches nothing.
- `crates/core/tests/store.rs::history_newest_first_with_the_turns_prompt` — order, prompt text, added/removed, `exclude`, a folder's 6 changes.
- `crates/core/tests/store.rs::sessions_list_filters` — count, title filter, `%` and `f_x` are letters (STO-15).
- `crates/core/tests/store.rs::sessions_of_a_local_day_are_counted_at_its_offset` — 21:59:59Z and 22:30Z at +02:00 land on two days; "not a day" is empty (PRO-8 = STO-2).
- `crates/core/tests/store.rs::a_regex_search_gives_the_newest_hits_across_kinds_up_to_the_limit` — newest session first across kinds, `limit 3` (STO-5).
- `crates/core/tests/store.rs::a_project_filter_is_a_folder_not_a_like_pattern` — `/work/my_app` excludes `myXapp`, `My_app`, `myXapp/sub` in `search` and `history` (STO-15).
- `crates/core/tests/store.rs::approvals_become_allow_rules` — counts and tie order, `python3 -m pytest`, `npm test && …`.
- `crates/core/tests/store.rs::search_over_a_hundred_sessions_is_fast` (`#[ignore]`, `make bench`) — 50 hits under `budget(0.1)` s.
- `crates/core/tests/store.rs::notes_and_bookmarks_are_kept_and_searchable` — a notes hit has kind `notes` (also F-23).
#### Shares
- FTS tables and `sessions`/`turns`/`file_versions` with F-21; `fts_notes` written by F-23's `notes_set`.
- `iso` is used by F-25 (`utc`, `now_utc`, `default_name`), F-36 (`log_path`, `bundle_name`), F-20 (`session_filters` via `since_days`).
- `parse_ms` (`crates/core/src/adapter/claude/time.rs:5`, ADP-owned) is used by `spend`, `local_day`, `add_turns`, F-20's `updated`, F-25's `utc`.
- `WAIT_CAP_MS` from `state/timing.rs` (F-72) caps the waiting gap.
- `normalize` (`state/turns.rs`, F-02/F-66) on `history`'s path and the indexed `fts_paths`.
- `local_offset()` (`requests.rs:727-731`, PRO) is the only place the machine's zone is read; `sessions`, `days`, `spend` take it as a parameter.
- Frames `search`, `sessions {query, day}`, `stats`, `days`, `history`, `approvals {days}`, `spend` (F-29); the search screen F-52/F-49; the approvals pane F-79 (`requests.rs:301-319`); the hub's `search` runs off the lock (`requests.rs:325`).
- `record_approval` is called by the hub (`hub.rs:1702-1711`) only while recording and never for a replay (9.3b); `suggest` by `ccboard approvals` (`queries.rs:241`).
- `settings::prefix` uses `watch::shell::tokenize` (F-09's tokenizer).
#### Not covered
- `stats()` groups by `started[..10]` (`search.rs:443-447`): for a timestamp with an offset (`2026-11-24T23:30:00+02:00`) that is the zone's date, not the UTC day DECISIONS 1.8 promises; the fixtures all end in `Z`. Edge; the code is consistent with itself.
- `search` with `limit: 0` returns one hit (`search.rs:217-219`: pushed before the check). Trivial; untested.
- A pattern of punctuation only (`"!!!"`): `fts_query` yields no words → no `MATCH` clause → a full scan of every FTS table filtered by regex in Rust (the STO-5 case for regexes), bounded only by `limit` hits never arriving. Untested; slow on a large index.
- FTS5 special characters in a literal search: words are quoted (`"` doubled), so `AND`, `NOT`, `*`, `:` are literal — right; untested except `C++`.
- `history` with neither `path` nor `project` → empty; with `project` whose folder contains `%` is now safe (prefix compare). Untested for an empty `exclude`.
- `spend` with turns whose `started` has an offset: the coarse text cut is a day wide, the exact compare numeric — right; untested with offsets (the test has one timestamp without milliseconds).
- `sessions` with `limit` 0 → `LIMIT 0`. `day_bounds` for `2026-02-30` → None → empty list (right).
- `suggest(days: Some(0.0))` → `since = now` → only approvals at or after now; `days: None` → `f64::MIN`. The approvals frame clamps `days` to ≥ 0 (`requests.rs:304`). Untested.
- `prefix` on a quoted command the tokenizer refuses (unbalanced quote) falls back to `split_whitespace` (`settings.rs:170`); on `VAR=1` alone → empty → skipped. Untested.
- `newest()` sorts by `started` text then seq; sessions with `started` NULL (no timestamp line) sort last. Untested.
#### Findings for changes.md
- **`search` with `limit: 0` returns one hit** (`search.rs:217`). Trivial / nice to have.
- **A literal pattern with no `\w` characters scans everything** (`search.rs:172-175` builds no `MATCH`). Nice to have: return empty or require one word.
- `stats` day key is the timestamp's own date (`search.rs:445`), not a UTC conversion. Nice to have (document, or use `local_day` with UTC).
- `stats` runs two prepared statements per session (`search.rs:455-477`) — O(sessions) queries; fine at hundreds, slow at tens of thousands. Nice to have.

<!-- BRD-2 -->
_BRD-2: Search, stats, file history and approvals queries; the search screen — shell half_

#### Promise
SPEC 3.6 "Search" (full-text over every archived session; a hit opens that session as a replay
positioned at the hit's turn; empty query + a kind lists the newest entries; the prompt library);
help `40-screens.md` "Search" (regex rules, `\` escaping, `C++` as typed, Enter or click opens,
`y` copies, "more" shows the next fifty, the prompt library); DECISIONS BRD-6 (select after the
replay's own session frame), BRD-8 (local day), BRD-28 (its session ending does not end the
replay), the 2026-12-05 review note (a regex marked nothing).

Code-only: `KINDS` = all, prompts, commands, files, answers, notes (`Search.tsx:24–31`); `PAGE`
50; `asRegex` mirrors `crates/core store/search.rs`'s rule (`:34–45`); the replay opens at speed
0 (`:89–94`); the table rows are focusable (`tabIndex`), ↑/↓ move, Enter opens, `y` on a row
copies with the notice "copied the line".

#### Code (BRD)
- `app/src/shell/Search.tsx:15` `Hit`; `:24` `KINDS`; `:32` `PAGE`.
- `app/src/shell/Search.tsx:37` `asRegex(query)` — the server's rule for "is a regex".
- `app/src/shell/Search.tsx:49` `marked(line, query)` — `<mark>` the regex matches or the words (≥ 2 chars, escaped, case-insensitive).
- `app/src/shell/Search.tsx:75` `dayOf`, `:80` `folder`.
- `app/src/shell/Search.tsx:86` `openHit(hit, send)` — `startReplay(session, 0, …, replayLabel)` then `jumpTo {session, turn, after: generation}`.
- `app/src/shell/Search.tsx:104` `Search` — sends `search {query?, kind?, limit}` on each change (clears hits for empty+all); `at` reset on query/kind; keyboard (`onKey`); the table; "more" when `hits.length >= limit`.
- `app/src/shell/Shell.tsx:504–521` — the `jumpTo` effect: once `generation > after`, the board's and the replay's session both equal `jump.session`, select the turn (`src:"search"`) locally and with `select`, clear `jumpTo`.
- `app/src/shell/Shell.tsx:176–185` `boardKey("search")` (`S`).

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "search: S opens it; a reply renders rows with the words marked (phase 9.3a)" — no request before typing; `search {query, limit:50}`; the row text; `<mark>pytest</mark>`.
- `app/src/shell/Screens.test.tsx` › "search: the prompt library is a kind with no words" — `search {kind:"prompts", limit:50}`.
- `app/src/shell/Screens.test.tsx` › "search: a regular expression is marked as the server matched it, C++ as typed" — `colou?r` marks both; `C++` as a word; `x*` marks nothing.
- `app/src/shell/Screens.test.tsx` › "search: Enter on a hit replays its session, then selects its turn once the session arrives" — the screen closes; `replay speed 0`; no `select` before the session frame; then `select {turn:2, src:"search"}` and the local selection.
- `app/src/shell/Search.test.tsx` › "a hit in the session on the board lands on its turn after the replay starts (BRD-6)" — `openHit` on the board's own session: selection null until the `switched` session frame, then turn 2.
- `app/src/shell/search39.test.tsx` › 'Enter on "more" loads more and opens no hit (issue 39)' — fifty hits, the focus on "more", Enter: no `replay` frame, no `jumpTo`, the key not prevented; a click on it sends `search {query, limit: 100}`; Enter on a hit's row still opens it (`Search.tsx` `onKey`: Enter on a button is the button's). That the key becomes the click is the browser's, not run in the test DOM.
- `app/src/shell/Strip.test.tsx` › "a replay opened from search is not ended when a session pinned before it ends (BRD-28)" — see F-42.

#### Shares
- Store field `searchHits` (the `search` reply) with F-41; frames `search {query, kind, limit}`, `replay`, `select` with F-21/F-22 core, F-27, F-47.
- UI field `jumpTo` (set here, consumed in `Shell.tsx:504–521`, F-47) and `screen`.
- `startReplay`, `replayLabel` (F-27); `subs.main.generation` (F-41) as the "after" marker.
- `asRegex` mirrors `crates/core/src/store/search.rs` — one rule in two places.

#### Not covered
- A hit for a session being deleted (or already deleted): `openHit` sets `replaying`, a ▶ tab and `jumpTo`; the server's `error` is appended and nothing listens (see F-27's finding). `jumpTo` stays set until a session frame for that id with a higher generation comes, which never does; the next unrelated session switch leaves it (the `onBoard !== jump.session` guard) — a stale `jumpTo` with no visible effect. Not tested.
- Two hits opened in a row before the first's session frame: `jumpTo` is replaced; the first replay is replaced by the second (`startReplay` again). Right; not tested.
- A hit's `turn` beyond the replay's turns: `select` is sent; the Shell's "turn N is not in this session" notice fires from `lastTurn()` once turns are known (`Shell.tsx:333–338`). Not tested.
- `y` only when the event target is a `<tr>` (`:138`) — pressing `y` with the focus in the search input does nothing (and does not reach the board's `copy`, since `typing` guards it). Not tested.
- "more": `setLimit(n + 50)` re-sends the whole query with a bigger limit; the reply replaces hits (no append). The request for the second page is tested (`search39.test.tsx`), the reply to it is not.
- The `onKey` handler stops propagation for every key but Escape (`:129–130`): board keys (`z`, `[`) do not act while the search screen has focus, by design. Not tested.
- `marked` with a regex containing a capture group and `|` is fine; a regex that matches the empty string (`x*`) is skipped per match (`:55`). Tested for `x*`.

#### Findings for changes.md
- See F-27: a refused `replay` ends by its `req` (changes.md B5); `jumpTo` still has no timeout or clear on error (`Search.tsx:95–101`, `Shell.tsx:508–521`). Severity: should fix.
- `Search` requests per keystroke (`Search.tsx:111–121`). Severity: nice to have (debounce).

### F-23 Notes and bookmarks

<!-- PRO -->
_PRO: Notes and bookmarks (hub half)_

#### Promise
PROTOCOL.md `notes_get`/`notes_set{sub, session, text?}` and `marks_get`/`marks_set{sub, session, turns, marks?}` with `wrong_session` unless `sub` follows `session` (reviews PAN-1, PAN-27); the `notes`/`marks{turns, marks[{turn, line, label}]}` replies; SPEC E.5 bookmarks.
#### Code (PRO)
- `requests.rs:56-60` `sub_session` — the session id `sub` follows now, or None (no reply).
- `requests.rs:62-68` `NotesGet` → `notes::notes_get(db, sid)`.
- `requests.rs:69-81` `NotesSet` — `session != sid` → `error wrong_session` with `sub`; else `notes_set` and echo `Notes{text}`.
- `requests.rs:82-85` `MarksGet` → `marks_frame`.
- `requests.rs:86-114` `MarksSet` — the same `wrong_session` guard; `marks` given → `replace_marks(db, sid, [(turn, line, label)])`; else `set_marks(db, sid, turns)`; reply `marks_frame`.
- `requests.rs:355` `marks_frame` — `notes::marks` → `turns` (deduped, in the store's order) + `MarkWire` list.
- `frames.rs:125-157` the four client variants; `frames.rs:630/637` `Notes`, `Marks`; `frames.rs:878` `MarkWire`.
- `requests.rs:701-702` `export` — the notes and marks go into the transcript (F-25).
#### Tests (PRO)
- `tests/hub.rs::notes_for_another_session_are_refused` — `notes_set` for `other` → `wrong_session`; `s1`'s notes intact.
- `tests/hub.rs::bookmarks_for_another_session_are_refused` — `marks_set` for `other` → `wrong_session`; `[1, 3]` intact.
- `tests/hub.rs::requests_read_and_write_the_store` — `notes_set`/`notes_get` round trip; `marks_set turns [3, 1]` → `[1, 3]`.
- `tests/hub.rs::bookmarks_keep_their_line_and_label` — `marks` with line/label; the plain `turns` form replaces the turns without a line → `[2, 3]`.
#### Shares
- `store::notes::{notes_get, notes_set, marks, set_marks, replace_marks}` with F-23's store half and F-25 (export embeds them); `follower_for` (F-28) for the session check; `delete_session(..., notes)` (F-20) removes them; `clean_archive` keeps them.
#### Not covered
- `notes_get`/`marks_get` on a sub with no follower → no reply (not `wrong_session`, not `error`); not documented.
- `marks_set` with both `turns` and `marks`: `marks` wins (requests.rs:103-111), as PROTOCOL says "replaces every bookmark when given"; untested with both present.
- Notes for a replayed session: `sub_session` gives the archived id, so notes typed during a replay are saved under it: by design, untested.
- Two boards editing the same session's notes: last write wins, no broadcast of `notes` to the other client (only the writer gets the echo). Not documented.
#### Findings for changes.md
- None (store work under the lock is a single row read/write).

<!-- STO -->
#### Promise
SPEC 7.5 (`notes`, `bookmarks` tables, `fts_notes`); SPEC E.5 (bookmark the turn and `seq`
with a label; `b` toggles; the Markdown export has a Bookmarks section; `marks` frames carry
`[{turn, seq?, label?}]`); SCHEMA.md `notes`/`bookmarks`; DECISIONS 1.10 (the hook copies the
previous session's notes), additions 5 / PAN-27 (`marks_set` carries `session`), note 16
(deleted with the session when asked). Retention and reindex leave them alone (`notes.rs:1-2`).
#### Code (STO)
- `crates/core/src/store/notes.rs:10` `notes_get` — the text or `""`.
- `crates/core/src/store/notes.rs:22` `notes_set` — one transaction: `INSERT OR REPLACE` into `notes` with `now_secs()`, delete the session's `fts_notes` rows, insert one row (turn 0, seq 0) unless blank.
- `crates/core/src/store/notes.rs:40-49` `struct Mark {turn, line, label, time}`.
- `crates/core/src/store/notes.rs:52` `marks` — by turn then `coalesce(line, 0)`.
- `crates/core/src/store/notes.rs:66` `toggle_mark(conn, id, turn, line, label)` — delete `(turn, line IS ?)`; if none, insert with the label whitespace-collapsed and cut at 100 chars; returns "now marked".
- `crates/core/src/store/notes.rs:95` `set_marks(conn, id, turns)` — delete the session's line-less marks, `INSERT OR IGNORE` each turn with `''` label.
- `crates/core/src/store/notes.rs:111` `replace_marks(conn, id, marks)` — delete all, insert each `(turn, line, label)`.
- `crates/core/src/store/notes.rs:128` `next_mark(marks, after_turn)` — first with `turn > after`, wrapping to the first.
- `crates/core/src/store/notes.rs:137` `drop_session` — `notes`, `fts_notes`, `bookmarks` (F-20 delete).
#### Tests (STO)
- `crates/core/tests/store.rs::notes_and_bookmarks_are_kept_and_searchable` — set/get, `""` for none, searchable as kind `notes`; `toggle_mark` with and without a line, label collapsed, order, `next_mark` wraps, toggling again removes, `set_marks` keeps the line mark and adds turns.
- `crates/core/tests/store.rs::retention_removes_only_what_it_should` — notes survive retention and `reindex`, still searchable.
- `crates/core/tests/store.rs::deleting_an_archived_session_removes_its_files_and_rows_and_its_notes_when_asked` — `replace_marks`, then `drop_session` through `delete_session(…, true)` empties notes, bookmarks, fts_notes.
#### Shares
- `fts_notes` is one of F-22's `KINDS`; written only here.
- Frames `notes {sub}` / `notes_set {session, text}` / `marks` / `marks_set {session, turns | marks}` (`requests.rs:60-112`, `353-365` `marks_frame` dedups turns); PAN-27's `wrong_session` check is the hub's.
- The notes pane F-75 and the turns pane's stars F-61; the Markdown/HTML exports' Notes and Bookmarks sections (F-25: `markdown.rs:341-358`, `html.rs:480-487`; the HTML export has no Bookmarks section).
- The hook's carry-over (`crates/cli/src/hook.rs:230-250`, F-08): `notes_get(from)` → `notes_set(to, "<!-- carried over from session … -->…")` when `to` has none, with a 200 ms busy wait.
- `import-ccview` (F-39, `import.rs:100-120`) writes notes and toggles marks.
- `Mark` is the type `Transcript.marks` carries (`transcript.rs:10, 61`).
#### Not covered
- `set_marks` with a repeated turn (`&[2, 2]`): the PK `(session_id, turn, line)` with `line NULL` does not deduplicate (SQLite treats NULLs as distinct in a composite PRIMARY KEY on a rowid table), so `INSERT OR IGNORE` inserts two rows; `marks_frame` dedups the turn list, `marks()` returns both. Untested.
- `replace_marks` with two entries of equal `(turn, Some(line))`: the second is ignored (the PK holds for non-NULL lines) — right; untested.
- `notes_set` with a very large text: no bound; the FTS row holds it all. Untested.
- `toggle_mark` with an empty label after a line mark: stored as `""` — right; untested beyond the test's `""`.
- `next_mark` with marks unsorted — relies on `marks()` order; untested with a hand-built unsorted list.
- `notes_get` for a session whose row has `text` NULL cannot happen (`NOT NULL`).
#### Findings for changes.md
- **Duplicate bookmarks for one turn** through `set_marks` (`notes.rs:95-108`; `db.rs:47-49` PK with a nullable `line`). Nice to have: dedup `turns` in `set_marks`, or `line INTEGER NOT NULL DEFAULT -1` in a future migration.
- The HTML export has Notes but no Bookmarks section (`html.rs:480-506`) while Markdown has both (`markdown.rs:347-358`); SPEC E.5 promises it for Markdown only. Nice to have (parity).

<!-- BRD-2 -->
_BRD-2: Notes and bookmarks — shell half (toggleMark / nextMark)_

#### Promise
SPEC E.5 Bookmarks (`b` bookmarks the selected turn with a label, `B` next, wrapping); SPEC 3.4
(`mark` `b`, `next_mark` `B`); DECISIONS PAN-27 (b waits for the session's bookmarks after a
switch); help `10-start.md` "Copy and bookmarks".

Code-only: the label is the first line of the selected entry's `summary ?? text`, 120 chars
(`Shell.tsx:52–57`); with nothing selected `b` marks the newest turn (`:64`); the `marks_set`
frame carries the whole list (`:83–93`); the notices "bookmarked: turn N" / "bookmark removed:
turn N" / "bookmarks are still loading" / "no bookmarks yet: b marks the selected entry".

#### Code (BRD)
- `app/src/shell/Shell.tsx:52` `labelOf(seq)`; `:61` `toggleMark(send)` (guard `marksLoaded`; add or remove the turn; sorted; `marks` as the turn list; `marks_set {session, turns, marks}`); `:98` `nextMark(send)` (the first mark after the selected turn or the first; selects `{turn, seq: line, src:"marks"}` and sends `select`); `:113` `lastTurn()`.
- `app/src/shell/Shell.tsx:205–207`, `:221–223` `boardKey("mark")`, `("next_mark")`.
- `app/src/shell/Shell.tsx:360–366` — `marks_get` and `notes_get` for `main` on each session/connection.

#### Tests (BRD)
- `app/src/App.test.tsx` › "b bookmarks the selected entry with a label, B lands on the next one" — the `marks_set` frame with the label; `B` selects and sends `select`.
- `app/src/App.test.tsx` › "after a session switch, b waits for that session's bookmarks (review PAN-27)" — the "still loading" guard.

#### Shares
- Store fields `subs.main.marks`, `markList`, `marksLoaded`, `selection`, `events`, `meta.turns`, `slices.turns` with F-41, F-61 (turns stars marks), F-75 (notes pane); frames `marks_get`, `marks_set`, `notes_get`, `select` with F-23 core.
- `setSub("main", …)` (`store/sub.ts`); `hint("mark", keys)` (F-50).

#### Not covered
- `b` during a replay: `session` is the replayed id → `marks_set` for the archived session (fine; bookmarks are per session). Not tested.
- `labelOf` when the selected `seq` is no longer in the 5,000-event ring: label "" (`:53–56`). Not tested.
- `B` with a selection past the last mark wraps to the first (`:106`); with marks whose `line` is null the selection has `seq: null`. Not tested.
- `marks_get`/`notes_get` are sent only for `main` (`:363–364`); a leaf on `s2` has no bookmarks (PAN area).

#### Findings for changes.md
- None beyond the shared observation that `Shell.tsx`'s module-level helpers (`moveTurn`, `labelOf`, `toggleMark`, `nextMark`, `lastTurn`, `:37–119`) are selection/bookmark logic living in the window component's file; they could move to `lib/marks.ts` with their own tests (today they are tested only through `App.test.tsx` with the whole Shell). Severity: nice to have.

### F-24 Settings and layouts in the store; `ccboard config`

<!-- PRO -->
_PRO: Settings and layouts in the store; `ccboard config` (hub half)_

#### Promise
PROTOCOL.md `settings_get`/`settings_put{values?}` (`unknown_rule` for a `rules.<name>.…` key naming no built-in rule, note 7), `layouts_list`/`layout_get`/`layout_put{name, tree?}`/`layout_delete`; SPEC 12 defaults; DECISIONS 3.6 (recording acts at once), review BRD-2 (launch at login reaches the shell), note 7 (watcher settings reach followed logs). The hub promises but no document says: a `pane:<id>` setting is refused over 64 KB (`too_big`, requests.rs:36, 147-156); the tray's `put_settings` skips the validations.
#### Code (PRO)
- `requests.rs:115-133` `LayoutsList`, `LayoutGet` (null when none), `LayoutPut` (echo), `LayoutDelete` (then the list).
- `requests.rs:134-136` `SettingsGet` → `settings::get_all`.
- `requests.rs:137-177` `SettingsPut` — `unknown_rule` check (requests.rs:139-145) → `error unknown_rule`; `pane:` size check → `error too_big`; `settings::put`; `recording_change` → `set_record` + `shell.recording`; `launch_at_login_change` → `shell.launch_at_login`; any `WatchConfig::is_key` → `set_watch_config`; reply `Settings{values: get_all}`.
- `watch/risk.rs` `pub fn unknown_rule` (moved there by issue 38; `requests.rs` `SettingsPut` and `store/config.rs` `plan` call it) — `rules.enabled` allowed; `rules.<name>.<key>` must name a `RULES` or `RAW_RULES` entry; `rules.<name>` without a key is unknown unless `enabled`.
- `requests.rs:34/36` `PANE_SETTINGS`, `PANE_SETTINGS_MAX`.
- `hub.rs:737` `Inner::set_watch_config` — `watch_config(db)` onto every live follower's watchers.
- `hub.rs:627` `fn watch_config` — `WatchConfig::from_settings(get_all)`, default without a DB.
- `hub.rs:543` `Hub::put_settings` — from the tray: `settings::put` + broadcast `settings` to every client.
- `hub.rs:53` `log_settings` — the debug header.
- `hub.rs:2010` `setting_u64`, `hub.rs:2108` `all_settings`, `hub.rs:607` `compaction_share` — readers.
#### Tests (PRO)
- `tests/hub.rs::requests_read_and_write_the_store` — `layout_put` echo, `layouts_list`, `settings_put theme`.
- `tests/hub.rs::without_recording_settings_and_layouts_still_work` — `settings_put`/`settings_get`, `layout_put`/`layout_get` with `record: false`.
- `tests/hub.rs::the_settings_screens_recording_acts_at_once`, `tests/hub.rs::a_setting_changed_from_the_tray_reaches_every_board`, `tests/hub.rs::recording_forced_off_stays_off_whatever_the_settings_say` — the `recording` key (F-19).
- `tests/hub.rs::the_launch_at_login_setting_reaches_the_shell` — `[true, false]` for on, another key, null.
- `tests/hub.rs::a_setting_for_a_rule_that_does_not_exist_is_refused` — `rules.nonsense.level` → `unknown_rule`; `rules.rm-recursive.level` → `settings`.
- `tests/hub.rs::user_panes_are_listed_and_query_needs_the_accepted_permission` (its last block) — `pane:trusted` of 70 KB → `too_big`.
- `tests/hub.rs::a_rule_turned_off_in_the_settings_finds_nothing_in_the_followed_log`, `tests/hub.rs::the_claims_watcher_switched_off_in_the_settings_finds_nothing` — watcher settings reach a follower built after the change (F-09).
- `tests/frames.rs::a_layout_put_without_a_tree_is_read`.
- `tests/hub.rs::a_settings_change_reaches_every_other_client` — client a's `settings_put {theme: light}`: a gets `settings`, client b exactly one `settings` frame with `theme: light` (changes.md B12).
#### Shares
- `store::{settings, layouts}` with F-24's store half and F-39 (`ccboard config` writes the same table); `WatchConfig` with F-09/F-10/F-11; `Shell::recording`/`launch_at_login` with F-32/app; keys read by F-13..F-17, F-19, F-20 (`archive_*`, `archive.keep_projects`), F-56 (`pane:<id>`); the `settings` frame with F-51/F-45 (layouts).
#### Not covered
- `settings_put` while a Build is in flight: `install` re-reads the watch config (hub.rs:1335-1337) — by design, untested.
- A `settings_put` with `values` mixing a bad rule key and good keys is refused whole (nothing saved); not documented.
- `set_watch_config` reaches *live* followers only; the `set_watch_config` call for a watcher key does not reach a follower still in its Build (install does). Fine.
- `layout_put` with a huge `tree` has no size bound (unlike `pane:` settings).
- `unknown_rule` accepts `rules.<name>.<anything>` for a known rule name: a typo in the sub-key (`rules.rm-recursive.lvl`) is saved and ignored. Untested, not documented.
#### Findings for changes.md
- **`settings_put` reaches every client** — fixed (changes.md B12): the sender gets its `settings` answer and every other client one `settings` frame with the new values, so a second window's Settings screen is not stale. Test: `tests/hub.rs::a_settings_change_reaches_every_other_client`.
- `layout_put` unbounded (nice to have): requests.rs:124-127.

<!-- STO -->
#### Promise
SPEC 12 (the table of keys and defaults; "only changed keys are stored"; `ack:` and `pane:`
not in the settings file); SPEC 9.3 (layout tree format; `last` saved on every change,
`last:<label>` per window, note 10); SCHEMA.md `settings`/`layouts`; 9.5b (`ccboard config
export|import`, `{"ccboard": 1, "settings", "layouts"}`, merge key by key / name by name, ask
first); DECISIONS note 7 (`notify.finding` stands for `notify.danger` and `notify.secret` while
unset), note 10 (`windows.open`), 3.6 (`recording` read at start by the app and `serve`).
The code promises more than SPEC 12 lists: `debug.keep_days`/`debug.keep_mb` (F-36, in SECURITY
and the help), and the file export also drops `games.*.best`.
#### Code (STO)
- `crates/core/src/store/settings.rs:14` `get_all` — every row, value parsed as JSON (a non-JSON text becomes a JSON string); `notify.finding` copied into `notify.danger`/`notify.secret` when those are unset.
- `crates/core/src/store/settings.rs:36` `recording(app_dir)` — opens the DB, `recording` as bool, default true (also on any error).
- `crates/core/src/store/settings.rs:47` `windows_open(app_dir)` — `windows.open` as a list of strings, else empty.
- `crates/core/src/store/settings.rs:62` `recording_change(values)` — bool, `null` → true, else None.
- `crates/core/src/store/settings.rs:72` `launch_at_login_change(values)` — bool, `null` → false.
- `crates/core/src/store/settings.rs:81` `put(conn, values)` — one transaction; `null` deletes, else `INSERT OR REPLACE` with `value.to_string()`.
- `crates/core/src/store/settings.rs:99` `drop_acks` — see F-20.
- `crates/core/src/store/settings.rs:257` `keep_projects` — see F-20.
- `crates/core/src/store/layouts.rs:10` `list` (by name), `17` `get` (JSON parsed, None when unparsable), `27` `put` (`INSERT OR REPLACE` with `now_secs()`), `36` `delete`.
- `crates/core/src/store/config.rs:16` `VERSION` = 1; `19` `kept(key)` — not `pane:`, not `ack:`, not `games.*.best`.
- `crates/core/src/store/config.rs:26` `export(conn)` — `{"ccboard": 1, "settings": {kept keys}, "layouts": {name: tree}}`.
- `crates/core/src/store/config.rs:43-55` `struct Plan` / `is_empty`; `58` `plan(conn, file)` — refuse without `"ccboard": 1`; settings whose value differs (kept keys only), layouts that differ (replaced or added).
- `crates/core/src/store/config.rs:85` `import(conn, file)` — `put` the planned settings, `layouts::put` the planned trees.
#### Tests (STO)
- `crates/core/tests/store.rs::layouts_and_settings` — put/list/get/delete a layout; put two settings and read them back; `null` removes one.
- `crates/core/tests/store.rs::the_old_finding_switch_reads_as_both_new_ones` — `notify.finding=false` reads as both; a set `notify.secret` wins.
- `crates/core/tests/store.rs::the_windows_open_at_quit_are_read_back` — empty with no database; a list round-trips; a non-list is empty.
- `crates/core/tests/store.rs::retention_drops_the_seen_lists_of_the_sessions_it_removes` — `drop_acks` (also F-20).
- `crates/core/tests/store.rs::an_import_refuses_a_setting_for_a_rule_that_does_not_exist` (issue 38) — `rules.no-such-rule.level` in a file: `config::plan` errs naming the key, `config::import` errs and no setting is written; `rules.enabled`, `rules.sudo.level`, `rules.chmod-777.notify` are taken (3 settings).
- No other STO test of `config::export/plan/import`; none of `recording`, `recording_change`, `launch_at_login_change`, `layouts::get` on unparsable JSON.
- `crates/core/src/store/config.rs::tests::a_machines_own_settings_stay_out_of_the_file` — `kept` is false for `pane:…`, `ack:…`, `games.snake.best` and `windows.open`; true for `theme`, `follow.pin`, `follow.pin:w2`, `notify.danger`, `keys` (changes.md B13).
#### Shares
- The `settings` table is read by the hub at start (`log_settings`, `hub.rs:53-55`), by `clean()` (F-20), `check_budget` (F-16), `compaction_share` (F-17), the watch config (F-09/10/11, `requests.rs:171`), `keep_projects` (F-20), `diag::retention` (F-36), `settings::recording` (F-19 on/off at start: `app/src-tauri/src/lib.rs:48`, `crates/cli/src/serve.rs:40`, `crates/cli/src/panes.rs:70`), `windows_open` (F-34, `lib.rs:63`).
- Frames `settings_get` / `settings_put` (`requests.rs` `SettingsGet`, `SettingsPut` at `:139`): after `put`, `recording_change` toggles the recorder and `launch_at_login_change` the LaunchAgent (F-32/F-38 shell), the watch config is re-read for watcher keys.
- Frames `layouts_list`, `layout_get`, `layout_put`, `layout_delete` (`requests.rs:117-131`) → F-45.
- Keys that exist in code: `theme`, `density`, `follow_again_seconds`, `follow.on_new_session`, `follow.on_session_end`, `follow.return`, `follow.return_seconds`, `follow.pin[:<label>]`, `follow.last[:<label>]`, `windows.open`, `notify.*` (approval, question, finished, danger, secret, finding (legacy), idle_minutes, task, budget, compaction, compaction_share, quiet_from, quiet_to), `rules.enabled`, `rules.<name>.level|notify`, `secrets.enabled`, `claims.enabled`, `loops.enabled`, `launch_at_login`, `recording`, `archive_days`, `archive_max_mb`, `archive.keep_projects`, `keys`, `webhook_url`, `tailscale`, `budget.day_usd`, `budget.week_usd`, `outliers`, `editor_url`, `font_sans`, `font_mono`, `ui_scale`, `games.<game>.best`, `ack:<pane>:<session>`, `pane:<id>`, `debug.keep_days`, `debug.keep_mb`.
- `ccboard config` (F-39, `crates/cli/src/config.rs:28-75`) is the only caller of `config::*`; the settings screen's Export…/Import… (F-51) go through the shell.
- `import-ccview` (F-39) writes `keys` and layouts through `settings::put`/`layouts::put`.
- CLI test `crates/cli/tests/cli.rs::config_export_then_import_into_a_fresh_data_folder` (SYS).
#### Not covered
- `config::plan` on `"ccboard": 2` → `Err("not a ccboard settings file…")`; on `"settings"` that is not an object → ignored; on a layout tree that is not a tree (any JSON) → imported as is (`layouts::put` stores anything; the board must cope). Untested in core.
- `config::import` of `launch_at_login: true` writes the setting without installing the LaunchAgent (only the `settings_put` frame path calls `launch_at_login_change`); `follow.pin` travels to another machine, `windows.open` does not (changes.md B13: `store/config.rs::tests::a_machines_own_settings_stay_out_of_the_file`). The import's side is untested; a documentation gap at most.
- A settings `value` that is not JSON (an old hand-edit): `get_all` wraps it as a string (`settings.rs:22`); `put` always writes JSON. Untested.
- `layouts::get` on an unparsable `tree` → None (the layout vanishes silently). Untested.
- `put` with an empty map → an empty transaction. `recording_change` with `"recording": "yes"` → None (ignored). Untested.
- `recording()` when the DB is locked for over 5 s → `open` fails → true (recording on). Untested.
#### Findings for changes.md
- **`config::import` does not validate layout trees** (`config.rs:95-98` → `layouts::put`): a hand-edited file can store a tree the board cannot render. Nice to have (validate shape, or let the board fall back to `default`, which it may already do — BRD to confirm).
- **Settings reads open the database read-write and migrate** (`settings.rs:37-38, 48-49`, `diag.rs:145`): see F-21. Nice to have.
- SPEC 12 does not list `debug.keep_days`/`debug.keep_mb` though the settings screen and SECURITY do (`Screens.tsx:80-81, 807-811`, `footprint.rs:240`). Doc drift; nice to have.

#### Notes (interconnection)
The settings table is read by eleven features and written by four surfaces: the board's `settings_put` (answered to the sender only), the tray's `put_settings` (broadcast), `ccboard config import` (it refuses a setting for a rule that does not exist, issue 38; nothing else is validated: layout shape, a pane's 64 KB), and the app at start (`launch_at_login`, `windows.open`). Every default exists twice: the core's and `DEFAULTS` in `Screens.tsx` (changes.md B16). The settings keys that exist are listed under F-24's STO entry; SPEC 12 lacks two.

### F-25 Export: Markdown, HTML, JSON, review; redaction; the export screen

<!-- PRO -->
_PRO: Export: Markdown, HTML, JSON, review; redaction; the export screen (hub half)_

#### Promise
PROTOCOL.md `export{session, format, redact, full, turn?}` → `export{session, format, name, content}`; review PRO-7 = STO-9 (the id must name a file inside the archive), PRO-21 (off the lock); SPEC 7.6.
#### Code (PRO)
- `hub.rs:442-453` `receive` — off the lock with the app dir (F-22).
- `requests.rs:572-578` `off_lock` `Export` arm → `requests.rs:680` `fn export` — `safe_id` and `Transcript::load(<archive>/<id>.jsonl)` else `error no_session`; notes and marks from the DB; `Options{full, turn, home: $HOME}`; `render_redacted(t, format, opts, Identity::of_this_machine(), Report)` or `render`; None → `error bad_format`; else `Export{name: export_name(session, format, turn), content}`. The `export` frame takes an optional `req`, and the answer or any `error` for it carries it, on both paths (off the lock: `hub.rs` `with_req`; `no_store` through `request`): the board saves only the answer to its last request (issue 39).
- `frames.rs:283-297` `ClientFrame::Export` (`redact` default true), `frames.rs:789` `ServerFrame::Export`.
#### Tests (PRO)
- `tests/hub.rs::requests_read_and_write_the_store` — `export s1 md` contains "Fix the greeting".
- `tests/hub.rs::export_refuses_a_session_id_that_leaves_the_archive` — a `../…` path that really reaches a log, `""`, `a/b`, `a\b` → `no_session`.
- `tests/hub_slow_export.rs::a_blocked_export_does_not_delay_another_sessions_frames` — an export blocked on a named pipe; session b's events still flow (within 10 s, it was 3 s: issue 36; seen failing with the export put back under the lock); the export is answered after.
- `tests/hub.rs::an_export_answer_carries_the_requests_id` (issue 39) — an `export` with a `req`: the answer's `req` is the same (null before).
#### Shares
- `export::{Transcript, render, render_redacted, export_name, Options}`, `export::redact::{Identity, Report}` with F-25's core half; `store::notes` (F-23) for the transcript's notes/marks; `safe_id` (F-28) shared with `replay` (F-27), `file_change` (F-76), `sessions_delete` (F-20); the HTTP route `GET /api/export/<id>` (F-30, routes.rs:209) is a second entry point into the same `export` module, not through the hub.
#### Not covered
- `export` of a session being recorded right now reads a partial archive: fine, untested.
- `bad_format` is untested through the hub.
- `turn` for a turn the session does not have: whatever `render` does (core half), untested here.
- An export without a DB → `no_store` via `request`, never `off_lock`: the test `without_a_database_…` checks `settings_get` only.
#### Findings for changes.md
- None in PRO. (`export` opens a read-only connection per request — fine.)

<!-- STO -->
#### Promise
SPEC 7.6 (four formats; redaction on by default for anything that leaves the machine; the review
format); EXPORT.md (the options table, `--lines` ≥ 1, default name `ccboard-<UTC>-<id8>.<fmt>`,
`.review.md`, one turn `<id8>-turn-<N>.<fmt>`, where redaction is on, "first the log's strings,
then the rendered text" (STO-4), the reference comparison and its documented differences, the
JSON format `ccboard-events/1`); DECISIONS 1.9 (UTC, pulldown-cmark, no syntax colours),
2026-12-02 (links keep only http/https/mailto/relative/anchor), STO-18 (originals redacted,
`+`/`-` diff lines), note 8 (`secret-assignment` upper-case names), STO-16 (`home` passed in).
The code promises more: `[REDACTED:<rule>]`/`[REDACTED:token?]` markers, the report's shape
(`redact.rs:332-363`), the home folder's encoded form `-Users-x-` → `-~-`, the host only when ≥ 5
chars, short user names only in paths and before `@`.
#### Code (STO)
- `crates/core/src/export/mod.rs:19` `FORMATS`; `23-50` `struct Options {only, full, lines (40), thinking, turn, home}`.
- `crates/core/src/export/mod.rs:53` `render(t, format, o)` — `turn` → `only_turn` then render; dispatch by format; None for unknown.
- `crates/core/src/export/mod.rs:76` `render_redacted(t, format, o, who, report)` — `secrets_out` (every event's strings, notes, mark labels), for `review` the originals from the raw log redacted too (STO-18), render, then `redact::redact` on the text (STO-4).
- `crates/core/src/export/mod.rs:102` `secrets_out` — events through `serde_json` round trip + `redact_value`; `Transcript::build` again.
- `crates/core/src/export/mod.rs:129` `best_copy(archive, original)` — the longer existing copy, the archive on a tie.
- `crates/core/src/export/mod.rs:140` `export_name(id, format, turn)` — `<id8>-turn-<n>.<ext>` else `default_name`; `154` `default_name` — `ccboard-YYYYMMDD-HHMM-<id8>.<ext>` (`review.md` for review).
- `crates/core/src/export/mod.rs:174` `shown_notice` — not `compact_summary`, not `turn_duration`.
- `crates/core/src/export/mod.rs:179` `utc(ts, with_date)` — `YYYY-MM-DD HH:MM` or `HH:MM`, `?` when unreadable; `192` `now_utc`; `198` `now_iso`; `203` `fmt_duration` (`850ms`, `1.5s`, `2m05s`).
- `crates/core/src/export/transcript.rs:14-66` `Step`, `Item`, `Turn`, `Transcript {path, meta, turns, steps, todos, events, notes, marks, originals}`.
- `crates/core/src/export/transcript.rs:70` `Transcript::load` — the whole log through a fresh `ClaudeAdapter`; `82` `only_turn` — that turn's events regrouped, its marks, the notes and originals kept; `102` `build` — turn 0 "before the first prompt" dropped when empty, calls paired with results by `tool_use_id`, the last `TodoUpdate` wins.
- `crates/core/src/export/markdown.rs:16-25` `HEAD_SHARE` 0.25, `WARNING`, `NO_OUTPUT`, `PASTE_TAG`; `28` `lang`; `55` `fence` (longer than any backtick run); `63` `cut(text, limit)` (≥ 1 line, head/tail with "… n lines omitted …", STO-3); `80` `status`; `105` `diff_label`; `116` `diff_md`; `139` `step_md` (Bash: description, command, output, spilled path, diffs, "…and n more changed files"; edits: diff with "not applied" note; other tools: one summary line); `218` `item_md` (answer, thinking, notice, compaction); `252` `render`; `341` `tail` (Notes, Bookmarks, To-do list).
- `crates/core/src/export/html.rs:18-22` `OPEN_OUTPUT_LINES` 6, `OPEN_DIFF_LINES` 12, `LONG_PROMPT_LINES` 15; `24-64` CSS/JS; `67` `e` (escape incl. quotes); `83` `markdown` (raw HTML → text; unsafe link → `#`); `109` `safe_link`; `126` `status`; `159` `code`; `173` `diff` (rows cut whole, never inside a tag); `220` `step`; `308` `item`; `349` `prompt` (long prompts collapsed); `387` `render` (sections per turn with anchors, a turns index, toolbar); `480` `tail` (Notes, To-do list).
- `crates/core/src/export/json.rs:18` `FORMAT`; `20` `keep` (`only` filters; thinking off by default); `53` `event` (results lose `data`, gain `diffs` for file changes); `73` `render` (`format`, `session` + `log`, `exported_at`, `only`, `events`).
- `crates/core/src/export/review.rs:21` `WHY_CHARS` 300; `25` `MATTERS` (builds/lints); `34` `rel(path, root, home)` (STO-16); `50` `changed_files` (order of first change, normalized); `79` `reasons` (the last non-sidechain answer before each change, deduped); `108` `unified`, `113` `unified_named` (difflib-style, 3 lines of context); `200` `file_section` (why-notes, the net diff or "no net difference", or change by change when it cannot be rebuilt); `253` `commands` (tests via `detect`/`parse_output`, builds via `MATTERS`, 160 chars); `304` `render` (title, "What you asked", files, "Commands that mattered", "Open to-dos").
- `crates/core/src/export/redact.rs:11-71` `SECRET_RULES` (private-key, anthropic-key, openai-key, github-token, aws-access-key, slack-token, google-api-key, stripe-key, jwt, bearer-token, url-password, secret-assignment, secret-field); `75` `PREFILTER`; `87` `may_match`; `100` `tokens` (≥ 32 token chars + up to two `=`); `135` `entropy`; `149` `looks_random` (both cases + digit, entropy ≥ 4.3, not hex, ≤ 3 dashes/underscores); `166-173` `SecretSpan`; `177` `find(text, random_tokens)` (the watcher's entry); `315-364` `Report {hits: (rule, line, preview)}` / `add` / `summary` (line 0 = "log"); `368-392` `Identity` / `of_this_machine` (HOME/USERPROFILE, last path part as user, `hostname` first label); `394` `EMAIL`; `407` `replace_checked`; `431` `redact` (secrets then `anonymize`); `438` `redact_value` (every JSON string, keys kept); `455` `redact_in_log`; `469` `redact_secrets` (rules in order, never re-redacting `[REDACTED`, then random tokens); `508` `anonymize` (home → `~`, encoded home → `-~-`, e-mail, host ≥ 5, user in `/Users|home/`, before `@`, as a word when ≥ 5).
#### Tests (STO)
- `crates/core/tests/export.rs::outputs_match_the_expected_files` — 5 fixtures × 4 formats equal `tests/expected/<fixture>.<format>` (export time and log path lines dropped).
- `crates/core/tests/export.rs::markdown_and_review_match_the_reference` — md and review equal the reference's output (trailing spaces ignored, product name swapped).
- `crates/core/tests/export.rs::markdown_has_prompts_answers_commands_and_diffs` — prompt quote, answer, fenced command + output, edit diff lines, bash-changed label, failed/denied/note statuses, the warning.
- `crates/core/tests/export.rs::html_answers_keep_no_script_links` — `javascript:` and `JavaScript:` become `#`, https/anchor/mailto kept.
- `crates/core/tests/export.rs::only_streams_and_thinking` — `--only` commands/diffs/conversation on md; thinking only with the flag.
- `crates/core/tests/export.rs::cut_and_fence` — head/tail with 90 omitted; `None` keeps all; a fence longer than an inner ```` ``` ````.
- `crates/core/tests/export.rs::todo_list_at_the_end` — the tasks fixture ends with the done to-do.
- `crates/core/tests/export.rs::html_escapes_everything_from_the_log` — `<script>` and `<div onclick>` in notes are text; `*ok*` is `<em>`.
- `crates/core/tests/export.rs::json_carries_diffs_not_tool_data` — `format`, no `data`, `diffs[0].kind == "edit"`.
- `crates/core/tests/export.rs::redaction_replaces_secrets_and_anonymizes` — github token, `API_KEY=` assignment, `~`, `[email]`, `[host]`, `[user]`; 2 hits; the report never repeats the secret; a short user name only in paths and before `@`.
- `crates/core/tests/export.rs::an_ssh_remote_is_no_email_address` (issue 39) — `git@github.com:org/repo.git` and `ssh://git@github.com/org/repo` keep their name when anonymized; an address before a colon, at a line's end, and a person's with a path after it (`alice@host:/srv`) are still `[email]` (`redact.rs` `ssh_remote`, `anonymize` through `replace_checked`).
- `crates/core/tests/export.rs::a_value_under_a_secret_s_name_is_not_repeated_in_the_call_s_line` (issue 39) — an MCP call with `{"api_key": …, "team": …}`: the value is in no redacted md, html or json; the JSON's `summary` is `vault · login [REDACTED:secret-field]`, its `input.api_key` replaced, the other input kept (`export/mod.rs` `secrets_out`, `redact.rs` `redact_fields`, `summary::call_summary` again). Only strings directly under a secret-named key; the board's line is unchanged.
- `crates/core/tests/export.rs::a_value_under_a_secret_s_name_is_replaced_whole` (issue 39; the review of 2026-12-22, 3) — in a redacted JSON export `"password": "correct horse battery"`, `"db_password": "p&ss w0rd"`, `"api_key": "ab\"cdefgh"` and `"Auth-Token": "a\\b c"` leave nothing of the value. `redact.rs` `redact_field`: the key alone decides (`SECRET_KEY_ONLY`, the rule's own name part shared as `SECRET_KEY`); a value of four characters or more that is not already `[REDACTED…` becomes `[REDACTED:secret-field]`. The rule for text is the same pattern (its value still stops at a blank, a quote, `&` or a backslash); no expected export file changed. Failed before: `[REDACTED:secret-field] horse battery`, and the other three whole.
- `crates/core/tests/export.rs::one_turn_only` — every format keeps turn 2's prompt and nothing of turn 1; the review drops turn 1's files; `export_name` both forms (9.3d).
- `crates/core/tests/export.rs::a_planted_env_secret_is_redacted_in_every_format` — `hunter22` (in an Edit's new_string) and `k3yvalue9` (in a prompt) gone from md/html/json/review; the report never repeats them (STO-4).
- `crates/core/tests/export.rs::a_secret_only_in_a_files_original_is_redacted_in_the_review` — a secret only in `originalFile` is redacted in the whole and one-turn reviews, reported as `secret-assignment` (STO-18).
- `crates/core/tests/export.rs::zero_lines_kept_is_one_and_never_a_panic` — `lines: 0` never panics; `cut(…, Some(0))` keeps one line (STO-3).
- `crates/core/tests/export.rs::the_review_shows_the_home_it_is_given_as_a_tilde` — `home=/Users/dev` → `## ~/other/a.py`; `/` and None keep the path (STO-16).
- `crates/core/src/export/redact.rs::tests::finds_rules_and_spans` — github and aws spans; a short hex is nothing.
- `crates/core/src/export/redact.rs::tests::credentials_given_to_a_command_or_a_header_are_found` (issue 39) — 14 lines, each found by exactly one of `aws-secret-key`, `password-flag`, `curl-user`, `basic-auth`, `api-key-header` with the value's span, and replaced by `[REDACTED:<rule>]`; `::help_texts_prose_and_variables_are_no_credentials` — 31 lines no rule may touch (a flag's help, a sentence, `$VARIABLES`, placeholders, a redirection after `--password`, another program's `-u`, a name in code). `::the_prefilters_keep_every_match` also holds `AUTHORIZATION: BASIC …` and `X-API-KEY: …` for the two new rules. What each rule needs: DECISIONS, 2026-12-22.
- `crates/core/src/export/redact.rs::tests::random_tokens_but_not_hashes_or_paths` — random token found only with the flag; hex and dashed folder names not; `==` padding; byte offsets next to multi-byte chars.
- `crates/core/src/export/redact.rs::tests::a_declaration_in_code_is_no_secret_assignment` — `tokens: bool,` etc. are nothing; `API_TOKEN=`, `export DB_PASSWORD=`, `SECRET_KEY:`, `-API_KEY=` are (note 8).
- `crates/core/src/export/redact.rs::tests::an_assignment_inside_a_command_line_is_found` (issue 28) — `cd app && DB_PASSWORD=… npm run x`, `docker run -e POSTGRES_PASSWORD=…`, `-e "POSTGRES_PASSWORD=…"`, `env API_KEY='…'`, `$ GITHUB_TOKEN="…"` each give one `secret-assignment` over the value alone; `the API_KEY: see the vault`, `MAX_TOKENS == limit`, `SECRET_LEN = 4096`, `?MY_TOKEN=…` in a URL give none. Known false alarms, as at the start of a line: `MAX_TOKENS=4096 cmd`, `-e API_KEY=$API_KEY`.
- `crates/core/src/export/redact.rs::tests::a_private_key_is_its_own_lines_never_the_document_between_two_markers` (issue 28) — a BEGIN marker quoted in one turn and an END marker 200 lines later: no `private-key` hit and `redact_secrets` changes nothing; a plain key, one with `Proc-Type`/`DEK-Info` headers and one with `\n` written out are each one hit over the whole key; a key behind line numbers (tab and `→`), a short and a 60-character `path:3:`, `> ` and `+` leaves none of its lines after `redact_secrets`. Not reached: two quoted markers less than 8,000 characters apart (the text between is still taken).
- `crates/core/src/export/redact.rs::tests::the_prefilters_keep_every_match` — BEARER, `export API_KEY=`, `DB_CREDENTIALS:` still match.
- `crates/core/src/export/redact.rs::tests::an_assignment_on_a_diff_line_is_found` — `-API_KEY=…`, `+ export SMTP_PASSWORD=…` found; `--api_key=` not (STO-18).
- `crates/core/tests/export.rs::html_exports_load_no_image` — `html::markdown` of an `https:` image and a `data:` image: no `<img`, no `src=`; the text `[image https://host.example/p.png: a pixel]` (changes.md A3).
#### Shares
- `SECRET_RULES`/`find` with F-10 (the secrets watcher names what it saw; `redact.rs:1-3`); `tokens`/`looks_random` are the watcher's long-token rule (DECISIONS 1.7).
- `state::diff::{diffs_for, is_file_change, more_files, FileDiff, DiffKind}` (F-60/F-66) render every diff; `state::versions::{versions, changes_of, first_originals_from_log}` (F-66/F-26) give the review its net diff; `state::testruns::{detect, parse_output}` (F-68) the commands' counts; `state::status::result_status` (F-58) the statuses; `adapter::claude::summary::tool_summary` (F-01) the one-line tool summaries.
- `Transcript::load` re-reads the log with a fresh `ClaudeAdapter` (F-01): the export does not use the follower's events.
- `notes.rs::Mark` and `notes_get`/`marks` fill `Transcript.notes`/`marks` in the hub's export (`requests.rs:701-702`) and the CLI's (`queries.rs:366-367`) — not in the HTTP API's (`routes.rs:222-247`).
- Entry points: the `export {session, format, redact?, full?, turn?}` frame answered off the hub lock (`requests.rs:680-724`, `safe_id` first), `GET /api/export/<id>?format=&full=&turn=&redact=` (`routes.rs:191-247`, redaction on unless `redact=0|false`), `ccboard export` (`queries.rs:356-407`, `--redact` writes `<out>.redact.txt` from `Report::summary`). All three pass `home: $HOME`.
- `Identity::of_this_machine` (`redact.rs:379`) is called by all three entry points; it spawns `hostname`.
- `iso`/`parse_ms` (F-22/ADP) for every time; `paths::now_secs` for the export stamp.
- `export_name`/`default_name` with F-39 and the board's save dialog (F-51/F-55 shell).
- `tests/expected/*.{md,html,json,review}` and `tests/expected/reference/*` are the oracle; `CCBOARD_UPDATE_EXPECTED=1` rewrites the former.
- CLI tests `crates/cli/tests/cli.rs::export_to_stdout_and_to_a_redacted_file`, `::export_finds_the_folders_session` (SYS); hub test `crates/core/tests/hub.rs::export_refuses_a_session_id_that_leaves_the_archive` (PRO).
#### Not covered
- `--only` on html, json and review: tested on md only (`only_streams_and_thinking`); `json::keep`'s "diffs" branch for a call without a result (`json.rs:44-48`) and the "commands" branch are unasserted.
- A session with 0 turns / an empty log: `Transcript::build` → `turns == []` (turn 0 removed when empty) → md is the header + warning, html has no sections and no nav, json `events: []`, review has "What you asked" empty. Right; untested.
- `best_copy` (the longer of archive/original), `default_name`'s stamp, `shown_notice`, `utc(None|junk)` → `?`, `fmt_duration` boundaries (999 ms, 60 s) — untested.
- `Report::summary` with line-0 rows prints "log" (`redact.rs:355-359`) — untested; `redact_value` on nested arrays/objects — only through `render_redacted`.
- A secret split across lines (`API_KEY=\nvalue`, a key with a soft wrap): every rule but `private-key` is single-line; `tokens` stops at a newline. Not caught; EXPORT.md says it cannot promise everything. Untested.
- `anonymize` on Windows: `in_path` expects `/Users/` or `/home/` (`redact.rs:535`), so `C:\Users\name` is not scrubbed by the path rule (the ≥ 5-char word rule still catches the name). Untested.
- `anonymize` with `who.home` equal to a common prefix (`/Users`): `text.replace` would turn every `/Users/x` into `~/x` — only `"/"` and `""` are refused (`redact.rs:509`). Edge.
- `secrets_out`'s serde round trip (`mod.rs:107-111`): an event that fails to re-deserialize is kept unredacted silently (`unwrap_or_else(|_| e.clone())`). No test; a model change that breaks the round trip would leak secrets in that event. Edge worth a test.
- `html::code` escapes `&<>` only (inside `<pre>` — right).
- `review::commands` counts `run.failed + run.errors`; `reasons` dedups identical "why" texts across files — right; untested directly.
- The one-turn review when the turn's change is the file's *second* change: `only_turn` keeps the whole-log originals (`transcript.rs:91`), `versions` rebuilds from the first original though turn 1's events are gone → `CannotRebuild` or a diff from the wrong base. Untested; edge.
#### Findings for changes.md
- **The HTML export loads no image** — fixed (changes.md A3, 2026-12-11): `html.rs` `markdown()` writes an image as text, `[image <address>: <alt>]`, never `<img src=…>`, so an answer or a note with `![](https://host/pixel.png)` or a `data:` image fetches nothing when the exported file is opened. Test: `crates/core/tests/export.rs::html_exports_load_no_image`.
- **`Identity::of_this_machine` spawns `hostname`** (`redact.rs:384-388`): a program run that SECURITY.md/footprint does not list (the core promises never to run `claude`; it says nothing of other programs). Nice to have: list it, or read the host name from `sysinfo` (already a dependency, `diag.rs:257`).
- **Silent fallback in `secrets_out`** (`mod.rs:107-111`): a round-trip failure keeps the raw event. Nice to have: redact the rendered text is still applied, but a strings-level miss is exactly what STO-4 fixed; log it at least.
- `Options.lines` from the HTTP API is always 40 (`routes.rs:232-238` sets `full` and `turn` only): no `lines=` query parameter though EXPORT.md's options table is for the CLI. Doc/parity; nice to have.
- The HTTP export omits notes and bookmarks (`routes.rs:229-247`) while the frame and the CLI attach them. Parity; nice to have (SYS-owned).

<!-- SYS -->
_SYS: Export (app half: the save dialog)_

#### Promise
SPEC 3.6 Export "Saves through the system dialog. In a browser tab it downloads"; SPEC 10 item 4
(`tauri-plugin-dialog`); SECURITY (exports from the board redact by default; the HTTP API too).
Code promises the docs do not say: the dialog is not waited for (`save_file` returns `Ok(None)`
at once); the file is written in the dialog's callback; a write failure is logged only.

#### Code (SYS)
- `app/src-tauri/src/shell.rs:92` `AppShell::save_file` — copies the content, a save dialog with the suggested name and the focused window as parent, writes the file in the callback (warn on error), returns `Ok(None)`.
- `crates/core/src/protocol/requests.rs:379-387` (PRO) — the `shell` frame action `save {name, content}` → `save_file`.
- `crates/serve/src/routes.rs:190` `export` — the HTTP route the browser-tab download uses (F-30).
- `crates/cli/src/queries.rs:351` `export` — the command (F-39).

#### Tests (SYS)
- `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` — `save_file` passes through the wrapper.
- `crates/serve/tests/server.rs::export_needs_the_token` — the HTTP half.
- `crates/cli/tests/cli.rs::export_to_stdout_and_to_a_redacted_file`, `::export_finds_the_folders_session` — the CLI half.
- **No automated test**: `AppShell::save_file`, the dialog, the write in the callback.

#### Shares
- `Shell::save_file` with F-28; the `shell` frame action `save` with the board's export screen (BRD, F-25 board half) under `inApp()` (F-35); the suggested name from `export::default_name` (STO).
- `windows::focused` (F-34) as the dialog's parent.

#### Not covered
- Sequence: the user picks a path the app cannot write → `std::fs::write` fails → a warn in the debug log and a notification, "the file could not be saved (…)" (changes.md B13). No automated test.
- The content crosses the WebSocket as a JSON string (`s("content").as_bytes()`), so a multi-MB export is held twice in memory and written synchronously in the dialog callback on the main thread (`shell.rs:98-104`); `save_logs` moved its work to a thread. Nice to have.
- `Ok(None)` means the hub can never report "saved to <path>"; the board shows nothing after the dialog. By design (module comment); untested.
- A binary content (JSON with non-UTF-8) cannot occur: the frame is text.

#### Findings for changes.md
- Fixed (changes.md B13): `shell.rs:99-110` writes the file on a thread of its own, and a failed write is logged and said in a notification ("the file could not be saved (…)"). No automated test (above).

<!-- BRD-2 -->
_BRD-2: Export: Markdown, HTML, JSON, review; redaction; the export screen — shell half_

#### Promise
SPEC 3.6 "Export" (format, redact secrets on, full outputs off, system dialog in the app,
download in a browser, "only turn N" when selected); help `40-screens.md` "Export" (the file
name `<session>-turn-<N>`); DECISIONS BRD-22's neighbour (the button stayed on "exporting…").

Code-only: `FORMATS` (`Screens.tsx:1280`); the warning "Without redaction the file may hold
secrets from command output." (`:1400–1404`); `EXPORT_ERRORS` = `no_session`, `bad_format`,
`no_store` (`:1297`); a lost connection ends the wait (`:1331–1334`); "No session to export."
with no session; the reply is matched by `exported.session === session` (`:1311`) and, since issue 39, by its `req`: the board sends `export-<n>`, keeps the last one sent in a module variable (`exportReq`, not the screen's state, so the screen closed and opened again still knows), and saves only the answer that carries it; an answer with no id is not saved.

#### Code (BRD)
- `app/src/shell/Screens.tsx:1280` `FORMATS`; `:1283` `download(name, content)` (Blob + `<a download>`, revoked after 1 s); `:1297` `EXPORT_ERRORS`.
- `app/src/shell/Screens.tsx:1299` `Export` — format/redact/full/oneTurn state (`oneTurn` starts as `selected != null`); on the reply for this session: app → `shell save {name, content}` with a notice, browser → `download`; `exported: null`; the error/disconnect watcher; the Export button sends `export {session, format, redact, full, turn?, req}` after marking `newestBefore`.
- `app/src/shell/Screens.tsx:333` `saveAs` — the same app/browser fork, used by `ConfigFile` (F-51), not by `Export` (duplicated inline at `:1312–1320`).
- `app/src/shell/Shell.tsx:176–185` `boardKey("export")` (`e`).

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "export: asks the server, then downloads the file in the browser" — `export {session, format:"md", redact:true, full:false}`; the reply triggers one anchor click with `download="demo.md"` and one Blob.
- `app/src/shell/Screens.test.tsx` › "export: an error answer or a lost connection ends the wait" — `bad_frame` does not end it; `no_session` does with the notice "export failed: …"; `connection: "closed"` ends it.
- `app/src/shell/Screens.test.tsx` › "export: only the selected turn when ticked (phase 9.3d)" — ticked by default with a selection; `turn: 2` sent; unticked → no `turn`.
- `app/src/shell/Screens.test.tsx` › "export: an answer to an earlier click is never saved by a later one (issue 39)" — an answer that comes after the screen was closed, or while it is open but before the click, is saved by no later click; each click saves its own answer. › "export: the first click's answer that comes after the second click is not saved (issue 39)" — a click without redaction, a click with it, then the first click's answer: nothing is saved until the answer with the second request's id comes (`unredacted.md` was saved before). The older export tests echo the request's id on their answers.

#### Shares
- Store fields `exported`, `errors`, `connection`, `subs.main.session`, `subs.main.selection` with F-41; frames `export`, `shell save` with F-25 core (exporters), F-30 (the `shell` action, SYS).
- `download` is exported and used by `saveAs` (F-51's ConfigFile).
- Error codes `no_session`, `bad_format`, `no_store` with F-29 (the server's `error` frame; `crates/core requests.rs`).

#### Not covered
- The app path (`inApp()` → `shell save`) is not tested for `Export` (the browser `download` path is); `ConfigFile`'s app path is not tested either.
- An export asked twice quickly in the app (the save dialog): the request id is under the browser path's test only. Switching sessions while "exporting…": the reply is ignored when `exported.session !== session` (`:1311`) and `asked` stays true until an `EXPORT_ERRORS` error or a disconnect → the button stays "exporting…". Not tested; wrong (small).
- Export during a replay: `session` is the replayed id (the `session` frame of the replay) → the archived session is exported; fine; not tested.
- `oneTurn` initial state only: a selection made while the screen is open shows the row with `oneTurn` as it was (false if there was no selection at mount). Not tested; small.
- The HTML/JSON/review formats and `redact:false`/`full:true` are not sent in any shell test (only `md`, defaults); the warning line for `redact:false` is never rendered in a test.
- `download` in a browser without `URL.createObjectURL` (none today). Fine.

#### Findings for changes.md
- `Export` duplicates `saveAs` inline (`Screens.tsx:1312–1320` vs `:333–342`). Severity: nice to have (call `saveAs(api, exported.name, exported.content)`).
- "exporting…" sticks after a session switch (`:1311`). Severity: nice to have (reset `asked` when `session` changes).

### F-26 Open in editor and a file's diff (Ctrl+O)

<!-- PRO -->
_PRO: Open in editor and a file's diff (Ctrl+O) (hub half)_

#### Promise
DECISIONS note 11 (three lines: `file_diff` off the lock, only the log path and id under it; `bad_frame` for a wrong scope; the `.diff` name flattens `/`, `\`, `:`; a name the disk refuses is the note; headers `a/<rel>` `b/<rel>`), PROTOCOL.md `file_diff` both ways and `shell open_url` (phase 9.4b: the editors' schemes) / `open_path` (note 7).
#### Code (PRO)
- `hub.rs:456-469` `receive` — `follower_for(id, sub)` → `(log path, session id)` under the lock; no follower → no answer; then `requests::file_diff` off the lock.
- `requests.rs:586` `fn file_diff` — scope `turn`+turn → `DiffScope::Turn`, `session` → `Session`, else `error bad_frame`; `Transcript::load(log)` else `error no_session`; `originals_from_log(log, path)`; `rel(path, cwd)` for the headers; `review::file_diff(...)` → `NoSuchFile` → `error no_such_file`, `CannotRebuild`/`NoDifference` → `FileDiff{file: null, note}`; write `<app>/diffs/<session>-<flat>.diff` with `write_atomic` → `FileDiff{file}` or `note: cannot write…`.
- `requests.rs:735` `OPEN_SCHEMES` (http, https, vscode, vscode-insiders, cursor, zed, jetbrains), `requests.rs:745` `fn openable`.
- `requests.rs:378` `shell` `open_url` arm — only when `openable`; `requests.rs:388-391` `open_path` arm → `in_app_dir` else `error bad_shell`.
- `requests.rs` `fn in_app_dir` — both canonicalized; must be `<app dir>/rules.toml` itself (issue 25: any file of the folder included installed panes' files).
#### Tests (PRO)
- `tests/hub.rs::file_diff_writes_the_turns_or_the_sessions_diff_under_diffs` — the turn-2 diff's exact text and file name `s1-_Users_dev_demo_app.py.diff`; the session diff; `/etc/hosts` → `no_such_file`; a turn that did not change it → `no_such_file`.
- `tests/hub.rs::open_url_takes_the_web_and_the_editors_only` — seven good schemes reach the shell; `file:`, `javascript:`, `vscode:` (no `://`), `ssh:`, `""` → `error`.
- `tests/hub.rs::open_path_opens_only_the_rules_file` — `rules.toml` opens; a file outside, `app/../proj/x.txt`, a missing file, `panes/x/run.command`, `panes/x/rules.toml` → `bad_shell`.
- `tests/hub.rs::a_task_output_is_never_read_from_a_file_that_is_not_an_output_file` (issue 24) — a task whose log line names `secret.txt` gets no lines.
- `crates/cli/tests/cli.rs::the_debug_log_names_the_subcommand_and_never_its_arguments` (issue 29) — `grep SECRETWORD` logs `command="grep"` only.
- `App.test.tsx` › "a view named like an Object property is an unknown pane, not a blank board (issue 33)" — `constructor`, `toString`, `__proto__` (`panes/registry.ts`: `PANES` has no prototype).
#### Shares
- `export::review::{file_diff, rel, DiffScope, NoDiff}` with F-25 (the review export's code, note 11); `state::versions::originals_from_log` with F-66; `store::diffs_dir`, `store::archive::write_atomic` with F-19/F-09 (`rules_init` uses the same writer); `Shell::open_url`/`open_path` with F-30/app; `follower_for` (F-28).
#### Not covered
- `bad_frame` (scope `turn` without a turn, or an unknown scope) is untested through the hub.
- `no_session` (the log unreadable at request time) and the "cannot write the diff" note are untested.
- The `.diff` file is never cleaned up (`<app>/diffs/` grows one file per session, path and scope, `<session>-<path>-turn<N>|session.diff`, `requests.rs:681-685`, changes.md B17 — overwritten on repeat): not documented (SECURITY/footprint?), no test.
- A `file_diff` on a *replay* sub: `follower_for` gives the archived log's path; works by reading; untested.
- `open_url` with a scheme in the list but an attacker-shaped rest (`vscode://file/..`) is passed through: by design (the editors own the URL), untested.
#### Findings for changes.md
- `requests.rs:795-796` `canonicalize` ×2 and `requests.rs:777` `rules::load` run under the lock: small.
- `<app>/diffs` never pruned (nice to have; footprint F-37).

<!-- STO -->
_STO: Open in editor and a file's diff (Ctrl+O) — store half_

#### Promise
DECISIONS 2026-12-11 note 11 (three lines: `file_diff` beside `unified` in `export/review.rs`,
`a/`/`b/` headers via `unified_named`, the review unchanged; the log read again off the hub lock;
the `.diff` name has `/`, `\` and `:` as `_`); EXPORT.md "The same diff outside an export";
SECURITY.md write row `<app dir>/diffs/<session-id>-<path>.diff` ("the path with `/` as `_`;
written again each time"); the delete rows (the diffs go with the session). `store/change.rs` is
additions 1.3 (the history pane's one change).
#### Code (STO)
- `crates/core/src/store/mod.rs:30` `diffs_dir` — `<app>/diffs`.
- `crates/core/src/export/review.rs:108` `unified(old, new, name)` → `113` `unified_named(old, new, old_name, new_name)` — `similar::TextDiff` grouped ops with 3 lines of context, `---`/`+++` headers, `@@ -a,b +c,d @@` ranges in difflib's style.
- `crates/core/src/export/review.rs:153-169` `enum DiffScope {Turn(u32), Session}`, `enum NoDiff {NoSuchFile, CannotRebuild, NoDifference}`.
- `crates/core/src/export/review.rs:173` `file_diff(events, path, scope, originals, name)` — `versions()` filtered to the scope; first `before` and last `after` must exist; `unified_named` with `a/<name>`, `b/<name>`; empty → `NoDifference`.
- `crates/core/src/export/review.rs:34` `rel` — the name shown (relative to the project, else `~`).
- `crates/core/src/store/change.rs:13` `change(archive_log, call_id, path)` — re-parse the archived log up to the result of `call_id`, `diffs_for`, filtered by the normalized path (STO-11).
- `crates/core/src/store/archive.rs:731` `remove_diffs` — the session's `.diff` files (F-20).
#### Tests (STO)
- `crates/core/tests/store.rs::a_change_is_found_by_its_normalized_path` — `change()` finds a Write to `/p/src/../a.py` asked as `/p/a.py` (STO-11).
- `crates/core/tests/store.rs::retention_removes_only_what_it_should` and `::deleting_an_archived_session_removes_its_files_and_rows_and_its_notes_when_asked` — `<id>-_x_a.py.diff` removed with the session.
- `crates/core/tests/export.rs::markdown_and_review_match_the_reference` — `unified`'s output equals difflib's for the fixtures (indirect).
- No STO test calls `file_diff`, `unified_named` with two names, `DiffScope::Turn`, or any `NoDiff` variant directly.
#### Shares
- `state::versions::{versions, originals_from_log, first_originals_from_log}` (F-66) rebuild the file; `diffs_for`/`normalize` (F-60/F-02).
- The hub's `requests.rs:586-668` `file_diff` request handler (PRO): runs off the lock (`hub.rs:465`), `Transcript::load` + `originals_from_log`, `rel(path, cwd, None)`, writes `<diffs>/<session>-<flat>.diff` through `write_atomic` (F-19), answers `file_diff {sub, path, file, note}`.
- `change()` is called by the hub's `file_change` request (`hub.rs:487-493` in `Hub::receive`, off the lock since changes.md B18, for the history pane F-76).
- The `.diff` files are removed by F-20's `clean_archive` and `delete_session`.
- Hub test `crates/core/tests/hub.rs::file_diff_writes_the_turns_or_the_sessions_diff_under_diffs` (PRO).
#### Not covered
- `file_diff` with `DiffScope::Turn(n)` where the file changed in other turns too: `versions` is filtered after rebuilding, so `before` of the first in-turn version is the state after the previous turn — right (a turn's diff). Untested here.
- `CannotRebuild` (a version with `before`/`after` None — an edit whose original is unknown); `NoDifference` (an edit then its exact undo in the scope). Untested.
- `unified_named` on texts without a trailing newline: `lines()` drops it, so a change of only the final newline shows as no difference. Edge.
- `change()` when the result never arrives: `result` None → `diffs_for(&call, None)` (the call's own view). Untested.
- A path with `:` or `\` (Windows): the hub flattens all three (`requests.rs:653-655`); SECURITY says `/` only.
- Two sessions whose ids are prefixes (`abc` and `abc-1`): `remove_diffs` matches `abc-` so `abc-1-…diff`'s prefix `abc-1-` does not start with… it does: `"abc-1-x.diff".starts_with("abc-")` is true → deleting session `abc` removes session `abc-1`'s diffs. Ids are UUIDs in practice; untested edge.
#### Findings for changes.md
- **`remove_diffs` prefix match can cross sessions** (`archive.rs:735-739`) when one id is a prefix of another followed by `-`; UUID ids make it theoretical. Nice to have (match `<id>-` only when the id has no `-`… or store diffs under `<diffs>/<id>/`).
- Footprint text "the path with `/` as `_`" vs the code's `/`, `\`, `:` (`requests.rs:653-655`, `footprint.rs:216`). Doc drift; trivial.

<!-- SYS -->
_SYS: Open in editor and a file's diff (app half: `open_path` on the main thread)_

#### Promise
SPEC 7.7 (as built: `open_url`, `open_path`), DECISIONS 2026-12-11 · owner's note 7 (Edit
rules… opens `rules.toml` through `Shell::open_path`; the hub checks the file is in the app
folder) and note 11 (Ctrl+O's diff file under `<app dir>/diffs/`), SPEC 10 item 4
(`tauri-plugin-opener`). `requests.rs:735` `OPEN_SCHEMES` = `http, https, vscode,
vscode-insiders, cursor, zed, jetbrains` (the comment at `shell.rs:61` says "only http and
https": stale).

#### Code (SYS)
- `app/src-tauri/src/shell.rs:60` `AppShell::open_url` — `opener.open_url` directly from the hub's thread (no main-thread hop); warn on error.
- `app/src-tauri/src/shell.rs:133` `AppShell::open_path` — on the main thread `opener.open_path`; warn on error. **Unreachable from the hub** (F-34's finding).
- `crates/core/src/protocol/requests.rs:378` (PRO) — `open_url` only when `openable` (one of `OPEN_SCHEMES`); `:388-391` `open_path` only when `in_app_dir` (canonical, under the app dir, a file).
- `app/src-tauri/src/menu.rs:424` `open` — the menu's own `open_path` for the data folder and the log.

#### Tests (SYS)
- `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` — `open_url` and `open_path` pass through the wrapper (changes.md A1).
- **No automated test**: `AppShell::open_url`, `AppShell::open_path`, the opener plugin.

#### Shares
- `Shell::open_url` / `open_path` with F-28; the `shell` frame actions `open_url {url}` (editor links built from the `editor_url` setting, `app/src/lib/editor.ts`) and `open_path {path}` (`app/src/shell/Screens.tsx:852`, Edit rules…) under `inApp()` (F-35).
- Setting `editor_url` with F-24/F-51; the `.diff` files under `<app dir>/diffs/` (F-26 core, STO) are opened through `open_url` with the editor template, not `open_path` (**verify first** in BRD's `OpenMenu.tsx:111`).
- `in_app_dir` and `<app dir>/rules.toml` with F-09.

#### Not covered
- Sequence: Settings → Advanced → Edit rules… in the app → `rules_init` creates the template → `Screens.tsx:852` sends `shell open_path` → `requests.rs:389` → `WebhookShell::open_path` (`webhook.rs:92`) forwards to the app's shell, which opens the file (changes.md A1; before, nothing opened and the board thought it did). The forward is under `every_shell_method_reaches_the_host`; the opening itself is not tested.
- `open_url` runs the opener on the hub's thread (`shell.rs:60-65`) while every other method hops to the main thread; the opener plugin's `open_url` spawns a process (`open`/`xdg-open`/`ShellExecute`), which is thread-safe (**verify first** for Tauri's opener on macOS). Note the inconsistency.
- `OPEN_SCHEMES` includes editor schemes; `shell.rs:61`'s comment is stale ("only http and https").

#### Findings for changes.md
- Fixed (changes.md A1, the same fix as F-34): `webhook.rs:92` forwards `open_path`; `every_shell_method_reaches_the_host` asserts it.
- **Nice to have.** `shell.rs:61` comment: list the editor schemes or point at `OPEN_SCHEMES`.

<!-- BRD-1 -->
_BRD-1: Open in editor and a file's diff (Ctrl+O) — board half_

#### Promise
SPEC 3.4 `open_editor` row (`docs/SPEC.md:235`): the file, this turn's diff or the session's, written to `<app dir>/diffs/` (owner's note 11); `lib/editor.ts:1-3`: the setting `editor_url` is a template with `{path}`, `{line}`, `{project}` and only the listed schemes are opened. The code also promises that a `file_diff`'s answer and its error come back with the ask's `req` (`lib/OpenMenu.tsx:127` `useFileDiff`, changes.md B5); the error codes it may answer with (`no_such_file`, `bad_frame`, `no_session`; `requests.rs` `file_diff`) are not listed in the docs.
#### Code (BRD)
- `lib/editor.ts:13` `EDITORS` — the four templates offered in Settings (VS Code, Cursor, Zed, JetBrains).
- `lib/editor.ts:22` `EDITOR_SCHEMES` — the schemes allowed ("the same list as the server's").
- `lib/editor.ts:31` `encodePath` — percent-encodes each `/`-separated part.
- `lib/editor.ts:37` `editorUrl(template, path, line, project)` — null for an empty template or a scheme not in the list; strips the leading slash after `://file/`; `line` floored to ≥ 1.
- `lib/editor.ts:60` `firstChanged(hunk)` — the first `+`/`-` line of a hunk in the new file.
- `lib/editor.ts:74` `openInEditor(api, path, line, sub)` — reads `settings.editor_url` and `getSub(sub).session.cwd`; in the app sends `shell open_url`, else `window.open`; notices for "no editor set" and "not one ccboard opens".
- `lib/OpenMenu.tsx:31` `ChoiceMenu` — numbered choices, arrows/Enter/digits, Escape or blur closes, stops key propagation so the board never sees the menu's keys.
- `lib/OpenMenu.tsx:104` `OpenMenu` — Ctrl+O's menu; with no `editor_url` shows the "no editor set" note instead of choices.
- `lib/OpenMenu.tsx:127` `useFileDiff()` — sends `file_diff {sub, path, scope, turn?, req}` (`lib/req.ts` `nextReq`); acts on the reply in `SubState.fileDiff` only when its `req` is this instance's ask (`asked` ref); an entry of `useBoard.errors` with that `req` ends the ask and its message is the notice (changes.md B5).
#### Tests (BRD)
- `lib/editor.test.ts` › "each editor's URL, with a path holding spaces (phase 9.4b)" — the four templates and `vscode-insiders`, spaces and `#` encoded, line 0 → 1.
- `lib/editor.test.ts` › "off, and anything that is not an editor, opens nothing" — "", `file:`, `javascript:`, `https:` give null.
- `lib/editor.test.ts` › "a diff opens at its first changed line" — context lines advance the line number; a hunk starting with `+` opens at `new_start`.
- `lib/editor.test.ts` › "a Windows path keeps its drive and turns its backslashes (changes.md B14)" — `encodePath` through `editorUrl`.
#### Shares
- settings key `editor_url` (`useBoard.settings`) with F-51 (Settings → Open in editor writes it) and F-24.
- `SubState.fileDiff` (set by `apply.ts:343` on a `file_diff` frame, cleared by `useFileDiff`) with F-41.
- `useBoard.errors` (the board-wide list capped at 20, `apply.ts:137`) with F-41 and every other request that can fail.
- the `shell open_url` ClientFrame with F-35/F-30 (the server opens the system browser) and `lib/links.ts`.
- `SubContext` (the leaf's `sub`, `useSubName`) with F-44: the diff is asked for that leaf's session.
#### Not covered
- `openInEditor` (the app vs browser branch, the two notices) has no test here; `useFileDiff`, `OpenMenu` and `ChoiceMenu` have none in these files (the diffs and files pane tests may: PAN).
- The errors cap of 20 (`store/apply.ts` `error`): an ask's error is found by its `req` (`OpenMenu.tsx:147`, changes.md B5), so another pane's error is never taken for it: `diffs.test.tsx` › "Ctrl+O with no editor set says so and sends nothing; Enter on line 3 asks for the session's diff (note 11)" (an error with another `req` is not shown). Not reached: more than 20 `error` frames between the ask and its own error evict it before the effect runs, and the ask stays pending.
- Two panes on the board (diffs and files) with a `useFileDiff` each: if both asked before a reply came, both see `asked.current` true and both open the editor on the one `fileDiff` reply (`OpenMenu.tsx:140-146`). Narrow (two clicks within a round trip).
- The leaf that asked unmounts before the reply: nobody clears `fileDiff`; the next ask clears it first (`OpenMenu.tsx:163`), so no stale open. Right.
#### Findings for changes.md
- Fixed (changes.md B14): `lib/editor.ts:33-41` `encodePath` writes a Windows path as the editors do, `/C:/Users/…` (the drive kept, the backslashes turned): `lib/editor.test.ts` › "a Windows path keeps its drive and turns its backslashes (changes.md B14)". Not run on a Windows machine.
- `lib/OpenMenu.tsx:147-157` the request/reply pairing by "an error newer than the last one I saw" is the architecture problem behind the two edge cases above: the `file_diff` request has no id and the `error` frame has only an optional `sub`. Nice to have (a `req` on `file_diff`/`error`, as `query` has).

<!-- PAN -->
_PAN: Open in editor and a file's diff (Ctrl+O) — the pane half_

#### Promise
help/20-panes.md Diffs ("{key:open_editor} opens the file in your editor at the first
changed line, or this turn's or the session's diff of it"), Files ("opens the file in your
editor, or the session's diff of it"); DECISIONS 2026-12-11 owner's note 11 (the menu sits
inside the selected entry, takes digits/arrows/Enter/Escape, closes when focus leaves; the
commands pane keeps opening the file without the menu); DECISIONS 2026-11-30 9.4 (editor
schemes).
#### Code (PAN)
- `app/src/lib/OpenMenu.tsx:31-100` `ChoiceMenu` — focused on mount, digits/↑/↓/Enter/Escape handled with `stopPropagation`, `onBlur` closes when focus leaves the menu; :104-125 `OpenMenu` — with no `settings.editor_url` shows "no editor set: Settings (…) → Open in editor" and no choices; :129-174 `useFileDiff` — sends `file_diff {sub, path, scope, turn?}`, on `s.fileDiff` opens `reply.file` at line 1 or notifies `reply.note`; errors `no_such_file`/`bad_frame`/`no_session` arriving after the ask are notified (only the pane that asked acts: `asked` ref).
- `app/src/panes/diffs/index.tsx:504-539` `open_editor` → `setChoosing(call_id)`; `menuFor` builds the three choices: "Open the file at this line" (`openInEditor(api, path, firstChanged(hunk), sub)`), "Diff of this change" (`askDiff(path, "turn", d.turn)`), "Diff of the session's changes to this file" (`askDiff(path, "session")`); the menu is rendered inside the `Block` (:301).
- `app/src/panes/files/index.tsx:312-331` `open_editor` → `setChoosing(path)`; two choices: "Open the file" (line 1), "Diff of the session's changes to this file"; rendered inside the file's row (:394).
- `app/src/panes/commands/Full.tsx:239-247` `open_editor` — finds the diff entry of the current call and opens its first file at `firstChanged(hunk)`; "not a file edit" otherwise; no menu.
#### Tests (PAN)
- `app/src/panes/diffs/diffs.test.tsx` › "Ctrl+O offers the file or its diff; 2 asks for this change's diff and opens it (note 11)" — full view; › "Ctrl+O with no editor set says so and sends nothing; Enter on line 3 asks for the session's diff (note 11)".
- `app/src/panes/files/files.test.tsx` › "Ctrl+O offers the file or the session's diff of it (note 11)".
- `app/src/panes/commands/commands.test.tsx` — no test exercises `open_editor` in commands.
#### Shares
- `file_diff` frame and `SubState.fileDiff` with F-26's server half (PRO/STO: `export/review.rs` `file_diff`).
- `shell open_url` (through `lib/editor.ts` `openInEditor`) with F-30/F-33.
- `settings.editor_url` with F-51.
- `useUi.keys` for the hint with F-50.
#### Not covered
- Commands' `open_editor` ("not a file edit" notice; a Bash call that changed files via `sed`): no test.
- `useFileDiff` while two panes ask at once: each has its own `asked` ref but both read the one `s.fileDiff` (`OpenMenu.tsx:136`); the first effect to run clears it (`setSub(sub, {fileDiff: null})`, :143) and the other pane's ask is lost. Not tested; unlikely (one key press at a time).
- A `file_diff` error ends the ask whatever its code, by its `req` (changes.md B5); an error that carried no `req` would leave the ask pending until the next reply. Not tested.
#### Findings for changes.md
- `useFileDiff` uses `errors.indexOf(newestBefore.current!)` (`OpenMenu.tsx:151`): when the errors list is capped and the remembered entry was dropped, `indexOf` is -1 and every error is scanned, including older unrelated ones with a matching code. Nice to have.

#### Notes (interconnection)
Ctrl+O spans six places: the pane's menu (`OpenMenu.tsx`), the editor URL (`lib/editor.ts`, `shell open_url`), the `file_diff` request (off the hub lock), `export/review.rs` (the review export's diff code, reused), `store/diffs_dir` with `remove_diffs` in retention and delete (F-20), and the footprint row (F-37). The reply has no request id: the pane pairs it by "an error newer than the one I saw" (changes.md B5).

### F-27 Replay of an archived session and its controls

<!-- FOL -->
_FOL: Replay of an archived session and its controls (core half: pacing, seek, speed)_

#### Promise
DECISIONS 3.6 (`replay {sub?, session, speed}`: the archived lines at their log times divided
by `speed`, 0 = at once; never recorded again), review B.6 (a 220 MB archive is not held in
memory: offsets and times per line only), owner's note 15 of 2026-12-11 (two lines: the clock is
`from_ms` at `started`; a speed change and the end of a seek's rush set both from where the
replay is; the methods take `now` so tests set every instant; a seek rushes the lines through the
adapter and stops after the turn's prompt; forward only; a paused replay stays paused after a
jump; the turn count comes from meta.json, not here). The hub half (frames `replay`,
`replay_pause`, `replay_speed`, `replay_seek`, `replay_step`, `replay_state`) is PRO's.
Beyond SPEC: a rush gives **one line per poll**; speed ≤ 0 means at once; a line without a
timestamp goes with the line before; a partial last line is never given.
#### Code (FOL)
- `crates/core/src/follow/tailer.rs:37` `struct Pace` — `lines: VecDeque<PacedLine>`, the open `file`, `started: Instant`, `from_ms` (log ms reached at `started`), `speed`, `paused_at`, `last_ms` (the last line given), `rush`.
- `crates/core/src/follow/tailer.rs:59` `struct PacedLine` — `(ms since the first line, byte offset, len)`: 16 bytes per line.
- `crates/core/src/follow/tailer.rs:69` `line_ms` — a byte scan for the `"timestamp"` key of the line's outermost object only (depth counted, strings stepped over whole; a nested one is another thing's time: issue 38), parsed by `time_after_key` → `adapter::claude::time::parse_ms`.
- `crates/core/src/follow/tailer.rs:82` `index_lines` — one pass over the file: each complete line's time (monotonic: `max` so far; a line without one keeps the last), offset and length; the partial last line is dropped.
- `crates/core/src/follow/tailer.rs:133` `Tailer::paced` — a tailer at offset 0 with a `Pace` (`started: Instant::now()`, `from_ms 0`, `speed`).
- `crates/core/src/follow/tailer.rs:151` `set_paused`, `:158` `set_speed`, `:166` `rush`, `:173` `settle` — forward to `Pace` with `Instant::now()`; no-ops on a live tailer.
- `crates/core/src/follow/tailer.rs:180` `paced_resident_bytes`, `:187` `replay_state` — bytes kept per line left; `(paused, every line given)`.
- `crates/core/src/follow/tailer.rs:199-204` `Tailer::poll` (paced branch) — `Pace::due(now, &mut offset, chunk)` sets `more`; never `reset`.
- `crates/core/src/follow/tailer.rs:268` `Pace::elapsed` — `from_ms + (paused_at or now − started) × 1000 × speed`.
- `crates/core/src/follow/tailer.rs:274` `Pace::set_paused` — pause records `paused_at`; resume moves `started` forward by the time paused.
- `crates/core/src/follow/tailer.rs:288` `Pace::set_speed` — `from_ms = max(elapsed(now), last_ms)`, `started = paused_at or now`, then the new speed (note 15: from full speed the clock goes on from the last line given).
- `crates/core/src/follow/tailer.rs:295` `Pace::settle` — `rush = false`, `from_ms = last_ms`, `started = paused_at or now`.
- `crates/core/src/follow/tailer.rs:303` `Pace::due` — in a rush: the next line whatever its time, paused or not, `more = lines left`; paused: nothing, `more false`; else every line with `ms ≤ elapsed` (all when `speed ≤ 0`) up to about `chunk` bytes, `more` = the next is due too; the file is closed when the lines run out.
- `crates/core/src/follow/tailer.rs:345` `Pace::read` — seek + `read_exact` of one line.
- `crates/core/src/follow/follower.rs:68` `Follower.seek_to`, `:88` `enum SeekTo` (`Turn(u32)`, `End`).
- `crates/core/src/follow/follower.rs:288-295` (in `poll_keeping`) — after each chunk, when `seek_to` is set and `meta().turns >= turn`: `seek_to = None`, `tailer.settle()`; a rush hands one line per chunk, so the stop is right after the turn's prompt line.
- `crates/core/src/follow/follower.rs:552` `set_paused`, `:557` `set_speed` — forwarded to the tailer.
- `crates/core/src/follow/follower.rs:563` `Follower::seek` — `Turn(n)` with `n ≤ replay_turn()` is refused (forward only); `Turn(n)` sets `seek_to` and rushes; `End` clears `seek_to` and rushes (the rush ends when the lines run out).
- `crates/core/src/follow/follower.rs:573` `replay_turn` (the adapter's turn count so far), `:578` `replay_state` (the tailer's `(paused, done)`; None live).
#### Tests (FOL)
- `crates/core/src/follow/tailer.rs::pace_tests::a_speed_change_keeps_the_time_reached` — 1× → 10× → 1×, then paused, 10× while paused, resumed: each next line is due at the computed instant ±1 ms, all at fixed instants.
- `crates/core/src/follow/tailer.rs::pace_tests::from_full_speed_a_speed_goes_on_from_the_last_line_given` — speed 0 gives three lines; 1× after goes on from 200 ms, not from 0.
- `crates/core/src/follow/tailer.rs::pace_tests::a_rush_gives_one_line_per_poll_whatever_the_time_paused_or_not` — paused + rush: one line per `due`, `more` while lines remain.
- `crates/core/src/follow/tailer.rs::pace_tests::settling_starts_the_clock_at_the_last_line_given` — after three rushed lines and `settle`, the 1200 ms line is due 1000 ms later.
- `crates/core/src/follow/tailer.rs::line_time_tests::a_line_s_time_is_its_own_timestamp_not_one_nested_in_it` (issue 38) — a tool input's 2099 `timestamp` before the line's own: the line's own; a line with only a nested one: None; spaces around the colon. `::a_replay_does_not_wait_for_a_nested_time_far_ahead` — `index_lines` over three lines, the middle one with the nested time: due at [0, 1000, 2000] ms.
- `crates/core/tests/tailer.rs::a_paced_replay_keeps_offsets_not_lines` — B.6: 50,000 lines at speed 0 come out byte-exact; resident bytes < 10 MB and < a tenth of the data; `replay_state == (false, true)`; 0 resident after.
- `crates/core/tests/tailer.rs::a_paced_replay_gives_lines_by_their_time` — the timestamp scan (spaced key, escaped key inside a string ignored), a line without a time goes with the one before, the partial line is never given; waits on conditions, not sleeps.
- `crates/core/tests/follower.rs::a_paused_replay_seeks_to_a_turn_then_to_its_end_and_never_back` — note 15: paused gives nothing; `seek(Turn(3))` stops at turn 3's prompt (no more bytes on the next poll), still paused; `seek(End)` → `(true, true)` at the total; `seek(Turn(2))` refused.
- `crates/core/tests/replay_speed.rs::a_paced_replay_of_a_220_mb_archive_starts_in_under_2_s` *(bench, `#[ignore]`)* — B.6: `Tailer::paced(p, 0.0)` through a follower, under `budget(2.0)` s.
#### Shares
- `Tailer::paced` is built by the hub's `Build::run` (hub.rs:719) for an entry with `pace: Some(speed)`; `catch_up` then runs on it (hub.rs:723).
- `Follower::set_paused/set_speed/seek/replay_turn/replay_state` ← the hub's `ReplayPause`/`ReplaySpeed` (clamped `≥ 0`, hub.rs:996)/`ReplaySeek`/`ReplayStep` (`Turn(replay_turn()+1)`, hub.rs:1018) handlers (hub.rs:985-1021); `replay_state` frame from hub.rs:1798-1803 (F-29).
- `adapter::claude::time::parse_ms` (F-01) — the timestamp parse in `line_ms`.
- `Batch.replay` — true only for the first paced poll(s) while `more` holds; the board's "skip animations during replay" (F-41/F-48) sees `replay: false` for a paced replay almost at once.
- `<app dir>/archive/<id>.jsonl` (F-19) is the file paced; `meta.json`'s `turns` (F-19) is the bar's total (note 15), not read here.
#### Not covered
- **A seek past the end** (`Turn(n)` with `n` > the archive's turns, or `End`): the rush never settles — `seek_to` stays `Some(n)` and `rush` stays true (follower.rs:566, tailer.rs:304-316); once the lines are empty `due` returns `(empty, false)` and `replay_state` says done. Harmless; nothing tests `Turn(99)`.
- **Speed 0 then pause**: `is_due` is always true but `paused_at.is_some()` returns first (tailer.rs:317) → nothing; resume gives the rest in `chunk`-sized polls. Untested.
- **A speed change mid-rush**: `set_speed` sets `from_ms` from `elapsed`, not `last_ms`, while the rush keeps giving lines; `settle` then overwrites `from_ms = last_ms`. Consistent; untested.
- `Pace::due` honours `chunk` only after the first line (`read > 0`): one line larger than `chunk` still goes. Fine; untested.
- A timestamp **earlier** than the first line's (clock skew in the log): `last.max(ms − start)` keeps the previous time, so the line is due with the one before. Untested; documented only in code.
- An archive whose first lines have no timestamp: `first` is set at the first timed line; earlier lines are at 0. Untested.
- `Tailer::poll` (paced) never sets `reset`; a replaced archive (retention deleting it mid-replay) keeps giving lines from the still-open `File` handle (Unix) or fails `read_exact` → that line is skipped silently (tailer.rs:349). Untested.
- `replay_turn()` counts turns the **adapter** saw; a `seek(Turn(n))` stops when `turns >= n`, i.e. after the prompt of turn n is parsed; the board's bar shows "turn n" with its prompt in. Matches note 15; the test checks `replay_turn == 3` and no further bytes.
#### Findings for changes.md
- A `Follower::seek` on a live follower (no pace) sets `seek_to` with no effect but a stale field (filed under F-07). Nice to have.
- `Pace::due` in a rush ignores `chunk` by design (one line per poll): a rush across a 220 MB archive is 30,000 polls, each a hub tick cycle (`poll_keeping` loops while `more`, so one `poll()` call handles them all up to `MAX_READ_PER_POLL`, 64 MiB — a rush over a bigger archive takes several polls). Fine; not measured by the bench tests (none rushes).

<!-- PRO -->
_PRO: Replay of an archived session and its controls (hub half)_

#### Promise
SPEC 3.6; PROTOCOL.md `replay{sub?, session, speed}`, `replay_pause`, `replay_speed`, `replay_state`, `replay_seek{to}`, `replay_step`, `replay_state{speed, paused, done, turn, turns_total}`; DECISIONS note 15 (clock as `from_ms` at `started`; turns from meta.json; a seek rushes forward only; paused stays paused), note 35 (a replay restarts on each request; the hub builds it fresh), review B.11 (a replay never moves the tray), the hub's rule "never recorded, never notified".
#### Code (PRO)
- `hub.rs:201-206` `Entry.pace`, `replay_sent`, `turns_total`.
- `hub.rs:1201-1212` `prepare` `Replay` arm — `safe_id` + `is_file` else None (`replay` answers); key `replay:<client>:<sub>:<session>` (`replay_key`, issue 23); a *fresh* `replay_entry` inserted every time; `find` → Build (paced).
- `hub.rs:1133` `Inner::replay` — `no_archive` error for a bad id or a missing file; the fallback entry; point the sub at the key; `locate` fallback; `greet` with `"all"`; `send_replay_state`.
- `hub.rs:1161` `replay_entry` — `Target::Explicit(path)`, `pace = max(speed, 0)`, `turns_total = archived_turns(path)`.
- `hub.rs:620` `fn archived_turns` — `turns` from `<log>.meta.json`.
- `hub.rs:717-720` `Build::run` — `Follower::with_tailer(... Tailer::paced(p, speed))`.
- `hub.rs:986-994` `handle` `ReplayPause` — `f.set_paused(paused)` then `send_replay_state` (no `pace` guard; a live tailer ignores it).
- `hub.rs:995-1003` `ReplaySpeed` → `replay_control`: `pace = max(speed, 0)`, `f.set_speed`.
- `hub.rs:1004-1014` `ReplaySeek` → `SeekTo::Turn(n)` or `SeekTo::End` → `f.seek`.
- `hub.rs:1015-1021` `ReplayStep` → `f.seek(Turn(replay_turn() + 1))`.
- `hub.rs:1778` `Inner::replay_control` — only for an entry with `pace`; apply, clear `replay_sent`, send the state, wake the loop (the seek's rush is read on the next polls).
- `hub.rs:1792` `send_replay_state` — only when `pace` and `f.replay_state()` are Some; `(paused, done, turn)` deduped by `replay_sent`; broadcast to the key's subscribers with `turns_total`.
- `hub.rs:1711` `tick_entry` — `send_replay_state` after every poll (so `turn` and `done` move).
- `hub.rs:1293` `find`, `hub.rs:759` `set_record`, `hub.rs:2381` `notifier`, `hub.rs:2043` `tray_owner`, `hub.rs:2064` `first_on_session`, `hub.rs:1586` `fill_followed`, `hub.rs:2028` `approved` — every place `pace.is_some()` excludes replays.
- `hub.rs:1846` `refresh_git` — `f.replaying()` skips git while catching up (also for a live log's first read).
#### Tests (PRO)
- `tests/hub.rs::an_archived_session_replays_at_its_pace_times_the_speed` — `../s1` → `no_archive`; started at 1× the greeting holds only the first lines; `replay_speed 100` then brings the rest as `events` within 10 s; the first `replay_state` is `{speed 1, paused false}`; the live client is not switched. Started at 100× the whole 26 s log was due a quarter of a second later, and a machine that stalled gave every line at once (issue 36; seen failing with the replay started at speed 0 and with the speed left at 1).
- `tests/hub.rs::a_replay_pauses_and_resumes` — `replay_state paused true`; while paused the speed is set to 0 (every line due at once) and a tick sends no `events`; resume → `paused false`, and the held lines come within 10 s. The pace reads the clock itself, so the old `tick_at(now + 5 s)` proved nothing (issue 36; seen failing with the pause's early return in `Pace::due` taken out).
- `tests/hub.rs::a_replay_steps_seeks_changes_speed_and_starts_again` — `turns_total 3`; a step moves one turn and keeps the pause; a seek back is refused (state unchanged); `replay_speed 10` keeps the turn; `seek end` → `done true, turn 3`; `replay` again restarts with a fresh snapshot at the start turn.
- `tests/hub.rs::two_subscriptions_of_one_client_replay_the_same_session_each_on_its_own` (issue 23) — `main` and `s2` of one client replay `s1`, both paused at turn 1: the second starts no new `session`/`snapshot` for `main`, and a step on `s2` reaches turn 2 with no `replay_state` nor `events` for `main`.
- `tests/hub.rs::a_replay_never_moves_the_tray` — the replay's subscriber gets `status`; the tray count does not grow.
- `tests/hub.rs::sessions_are_kept_and_deleted_but_never_one_followed` — a replayed session counts as running for delete.
- `tests/hub.rs::a_subscription_from_a_client_already_gone_leaves_nothing_open` — a replay from a dropped client makes no follower.
- `tests/frames.rs::a_replay_seek_goes_to_the_end_or_to_a_turn` — the `to` forms; `turns_total` null.
#### Shares
- `Follower::{set_paused, set_speed, seek, replay_turn, replay_state, replaying}` and `Tailer::paced` with F-07/F-06 (FOL owns the clock, note 15); `<archive>/<id>.meta.json` with F-19 (the recorder writes `turns`); `safe_id` (F-28); the `replay_state` frame with F-27's board half; `Entry.pace` read by F-13 (no notifications), F-19 (no recorder), F-32 (no tray), F-42 (`fill_followed` skips replays), F-79 (no approvals).
#### Not covered
- A `replay` while a Build for the same key is in flight: `prepare` inserts a fresh entry (hub.rs:1209-1210) and starts a second Build; both `install` on the new entry; the second to arrive is dropped by the same-path check (hub.rs:1319-1325). Both followers read the whole log. Not tested.
- `replay` on a sub that followed a live session: the old key is `release`d (hub.rs:1149-1152); the live follower closes 30 s later if nobody else has it. Not tested.
- `replay_pause` on a live sub: `set_paused` is a no-op on a live tailer (tailer.rs:149-155) and no `replay_state` goes out; the client gets no answer at all. Not documented.
- `replay_speed`/`replay_seek`/`replay_step` on a live sub: silently ignored (`replay_control`'s filter). Not documented.
- A replay entry nobody watches (the client unsubscribed or died) keeps playing until `IDLE_CLOSE`; with speed 0 it reads the whole archive into memory first. Not tested.
- `turns_total` None when the archive has no meta.json (an import, a crash): the frame says null; the board shows "turn N" (note 15). Not tested through the hub.
- `replay` of a session *being recorded now* (the live session's own archive): allowed; the replay reads a growing file. Not tested.
- Two clients replaying the same session get separate entries (`replay:<id>:…`): by design (own pace); `select` crosses them via `entries_on` (same path); not tested.
#### Findings for changes.md
- **`ReplayPause` lacks the `pace` guard** (nice to have, consistency): hub.rs:986-994 vs `replay_control` hub.rs:1782; harmless today because the live tailer ignores it, but a future `set_paused` on a live follower would freeze every subscriber of that live session.
- `hub.rs:1135`/`1204` `path.is_file()` and `hub.rs:1164` `archived_turns` (read meta.json) under the lock: small, listed.

<!-- BRD-1 -->
_BRD-1: Replay of an archived session and its controls — board half_

#### Promise
SPEC 3.6 (replay), Appendix E.6 "Replay header" (space pauses), `docs/DECISIONS.md:797` (a replay tab left and returned to starts over), `:806` (note 15: turn counts from meta.json, seek only forward), the file header `lib/replay.ts:1-3` ("Back to live" returns to the session shown when the first replay began; owner, 2026-12-09). Note 17 (`:800`): a leaf may replay a session of its own, no tab.
#### Code (BRD)
- `lib/replay.ts:14` `replayLabel(id, project, started)` — the tab's words: folder name · local day.
- `lib/replay.ts` `startsPaused(speed)` (issue 2: full speed starts paused at turn 1) and `startReplay(id, speed, send, label, sub = "main", paused = false)` (`paused` only on main: Home's Replay, a ▶ tab at speed 0; the bar's ⏮ sends the same; tests: `Home.test.tsx` › "Replay on an ended row starts at full speed, waiting at its first turn (issue 2)", `Screens.test.tsx` › "the replay bar: start again, pause, step, to the end, the speed and a turn to go to (note 15)", core `tests/hub.rs::a_replay_asked_for_paused_waits_at_its_first_turn_with_the_rest_to_come`) — for a leaf's subscription: `setSub(sub, {replaying})` and the `replay` frame, no tab; for main: the frame, `replaying`, `returnTo` kept from the first replay, the tab appended (deduped by session), screen and Home closed.
- `lib/replay.ts:58` `backToLive(send)` — clears main's `replaying`/`returnTo`, then `Strip.follow(back)` or `followNewest`; traces it.
- `lib/replay.ts:67` `closeReplayTab(id, send)` — drops the tab; if it is the one on the board, `backToLive`.
- `store/apply.ts:309` `applySub` case `replay_state` — updates `replaying.{speed,paused,done,turn,turns_total}` only while `s.replaying` is set.
- `transport/connect.ts:36` — on every new connection main's `replaying` and `returnTo` are cleared.
- `lib/follow.ts:81-83` — no "── new ──" divider while the leaf's subscription replays.
- `store/apply.ts:245` — `events` with `replay: true` do not bump `changed` (no accent edge).
#### Tests (BRD)
- `lib/follow.test.tsx` › "no divider during a replay (additions 4, BRD-11)" — with `subs.main.replaying` set, a paused list that grows gets no divider.
- `store/apply.test.ts` has no `replay_state` test; `lib/replay.ts` has no test file. (See Not covered.)
- `store/apply.test.ts` › "an error with the replay's request id ends the replay and its tab (changes.md B5)" — an error with another `req` is only appended to `errors`; the one with `replayReq`'s id ends the replay and its tab.
#### Shares
- `SubState.replaying`, `SubState.returnTo` with F-41 (apply), F-42 (Strip reads `replaying` for the tabs and the "back to live" words), F-48 (`useNewDivider`), F-43 (Home starts replays).
- `useBoard.replayTabs` with F-42 (the strip's row).
- the `replay` ClientFrame and `replay_state` ServerFrame with F-28/F-29 (the hub and the frames).
- `useBoard.subTargets[sub] = {replay, speed}` with F-44 (`subs.ts:46` starts a leaf's replay through `startReplay`; `Board.tsx:411-416` re-sends it on reconnect).
- `useUi.screen`, `useUi.home` with F-43 and F-51–F-53 (a replay closes them).
#### Not covered
- `startReplay`, `backToLive`, `closeReplayTab`, `replayLabel` have no test in these files; the Strip's tests (SYS/BRD-2) may reach them through the tabs. `replay_state` handling in `apply.ts:309-321` has no test.
- Reconnect during a main replay: `connect.ts:36` clears `replaying` and `returnTo`; the hub forgets the replay; the opening subscribe (browser) or the strip's first subscribe (app) puts a live session on the board; `replayTabs` keeps the tab. The way back (`returnTo`) is lost: the next "back to live" from a new replay returns to whatever is live then. Acceptable but silent; no test.
- Reconnect during a leaf's replay (s2): `useSubTargets` re-sends `replay` (`Board.tsx:411-416`); `subs.s2.replaying` keeps the old `turn`/`done`/`paused` until the first `replay_state` of the restarted replay. A `done: true` from before shows "replay done" for a replay that just restarted. Narrow; no test.
- `replay_state` for main arriving after FRESH cleared `replaying` (a late frame of the old connection) is dropped by `apply.ts:310-321`. Right.
#### Findings for changes.md
- `lib/replay.ts` has no unit test at all (nice to have; the Strip tests are the only cover, if any).
- `lib/replay.ts:4` imports `follow`, `followNewest`, `trace` from `shell/Strip`, and `shell/Strip.tsx` imports `startReplay`/`closeReplayTab` from `lib/replay` (circular import between `lib/` and `shell/`). It works because both are used at call time, not module init; architecture, nice to have.

<!-- BRD-2 -->
_BRD-2: Replay of an archived session and its controls — shell half (ReplayBar)_

#### Promise
SPEC 3.6 "Sessions" (the replay bar's controls, owner's note 15: ⏮ ⏸/▶ ⏭ (`.`) ⏩ (`>`), the speed
menu, "turn N of M", a later turn by field, only forward, paused stays paused); SPEC E.6 "Replay
header" (the words, `space`); DECISIONS 2026-12-11 note 15 (turn count from meta.json, null →
"turn N" alone; seek only forward; ⏮ is `replay` again); note 35 (replay tabs); help
`40-screens.md` "Sessions and replay" (the bar's buttons paragraph) and `10-start.md` ("After a
replay, 'back to live' returns to the session you were on").

Code-only: the bar says "read-only" and the pause hint with the current key; `done` disables
⏸/⏭/⏩ but not ⏮ and the speed menu; the go-to field keeps its text across turns.

#### Code (BRD)
- `app/src/shell/Screens.tsx:1010` `SPEEDS` — `[1, 2, 10, 60, 0]` (0 = full speed / at once); shared with the Sessions screen's speed menu.
- `app/src/shell/Screens.tsx:1506` `ReplayBar` — null unless `subs.main.replaying`; the words by `done`/`paused`; `seek()` refuses `n <= turn` with a notice, else `replay_seek {to:{turn}}`; buttons send `replay` (⏮), `replay_pause`, `replay_step`, `replay_seek {to:"end"}`, `replay_speed`; "back to live" → `backToLive`.
- `app/src/shell/Shell.tsx:186–204` `boardKey` `replay_pause`, `replay_step`, `replay_end` — only while replaying and not done; else `false` so the key falls through.
- `app/src/shell/Strip.tsx:556–587` — the ▶ tabs (F-42).
- `app/src/shell/Screens.tsx:1029–1030` — Sessions' `open(r)` → `startReplay(r.id, speed, …)`; `Home.tsx:93–101`; `Search.tsx:86–102` `openHit`.
- `app/src/lib/replay.ts` `startReplay`, `backToLive`, `closeReplayTab`, `replayLabel` (BRD-1/F-27 core of the board side; read for context).

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "the replay bar: start again, pause, step, to the end, the speed and a turn to go to (note 15)" — `.`/`>` do nothing when not replaying; "turn 1 of 3"; ⏮ sends `replay`; ⏸ `replay_pause true`; ⏭ `replay_step`; ⏩ `replay_seek end`; the speed menu `replay_speed 10`; Enter in the field with 3 seeks, with 1 refused with the notice; `.`/`>` while replaying; `turns_total: null` → "turn 2" without "of".
- issue 17, in the same two tests ("the replay bar: …", "sessions: rows are picked, kept and deleted from their menu…"): the bar's "⧉ resume" appears once the replayed session's `session` frame gives its `cwd` and copies `cd '<cwd>' && claude --resume <id>` (a `'` in the folder quoted); the row menu's "Copy resume command" (one session, with a project, not running) copies the same and sends nothing (`Screens.tsx`, `lib/resume.ts` `copyResume`). Not reached: whether Claude Code still has the session's log to resume.
- `app/src/shell/Screens.test.tsx` › "sessions: the table filters through the server; a row opens a replay" — the bar's words "▶ replay abc12345 at 10× · read-only · space pauses"; space toggles through `replay_pause`; "⏸ replay paused"; "replay done"; back to live subscribes `returnTo` and the bar goes.
- `app/src/shell/Strip.test.tsx` › "a replay is a tab: ▶ current; a session tab leaves it, the ▶ tab brings it back at its speed (note 35, issue 2)", "× on a replay tab closes it; on the current one it goes back to live (note 35)", "back to live returns to the session shown before the replay, the pin kept (owner, 2026-12-09)", "back to live with nothing to return to follows the newest running session, not the hub's pick (owner, 2026-12-09)" — see F-42.

#### Shares
- Store `subs.main.replaying {session, speed, paused, done, turn, turns_total}` (written by the `replay_state` frame, F-41) and `replayTabs`, `returnTo` with F-42.
- Frames `replay`, `replay_pause`, `replay_step`, `replay_seek`, `replay_speed`, `replay_state` with F-28/F-29 and the core's replay (F-27 core half).
- Key ids `replay_pause` (space), `replay_step` (`.`), `replay_end` (`>`) with F-50 (`DEFAULT_KEYS`, `hint`).
- `SPEEDS` imported by nothing else (Sessions uses it in the same file); `startReplay` called from F-43, F-52, F-22, F-44.

#### Not covered
- A `replay` the server refuses (a deleted or unknown session): the `error` with the replay's `req` ends the replay and closes its ▶ tab (changes.md B5; `store/apply.test.ts`, above). Not reached: whether a pending `jumpTo` is cleared with it (Search → a hit → the session deleted meanwhile → Enter).
- `goTo` beyond `turns_total`: sent as is; the server's answer is not checked here (core). Not tested on the board.
- `goTo` is React state in `ReplayBar` and survives across replays (a new replay keeps the old typed number). Nice to have.
- "back to live" during a replay on a leaf's sub (`s2`): the bar is `main`-only; a leaf's replay has no controls at all (no pause, no speed). SPEC 3.2 note 17 says "a replay of an archived one" with no promise of controls. Not covered either way.
- Space while a text field has focus: `typing` guard in `Shell.tsx:435–442` keeps it in the field. Not tested for space specifically.

#### Findings for changes.md
- Fixed (changes.md B5): a `replay` is sent with a `req` kept in `replayReq` (`lib/replay.ts:48-64`), and an `error` that carries it ends the replay and closes its tab (`store/apply.ts:153`; a leaf's own replay is asked without a `req`: since issue 39 an `error` with code `no_archive` that names a subscription other than `main` which is replaying clears that subscription's `replaying` and sets `replayError`, which the shell turns into the notice "replay refused: …"; `lib/replay39.test.tsx` › "a leaf's replay the server refuses stops replaying and the strip says why" failed before, the leaf stayed replaying; › "another error for the leaf's subscription leaves its replay as it is" is a control that passed before and after; sweep 4, finding 12): `store/apply.test.ts` › "an error with the replay's request id ends the replay and its tab (changes.md B5)"; the hub's side is `tests/hub.rs::a_request_id_comes_back_on_the_answer_and_on_the_error` (`no_archive` with the `req`). The export screen still matches by code (`EXPORT_ERRORS`): the `export` frame names no request (issue 39).

#### Notes (interconnection)
A replay is an `Entry` with `pace: Some(..)`; seven places test `pace.is_none()` to mean "not for a replay" (no notification, no recorder, no tray, no approvals, not in Home's counts). The clock lives in `Tailer`'s `Pace` (FOL), the controls in the hub's `replay_control`, the bar in `Screens.tsx`, the tabs in `Strip.tsx`, the start in `lib/replay.ts` (which imports from `shell/Strip`, the cycle in changes.md C1). A second subscription's replay (F-44) shares all of it but has no tab.

### F-28 The hub: clients, subscriptions, entries, ticks, workers

<!-- PRO -->
#### Promise
SPEC 8 (the flow: hello, subscribe, session/snapshot/events, select broadcast, ping every
20 s, silent 60 s closed), SPEC 7.2 (one follower per followed session), PROTOCOL.md
"Connecting" and "Rules", DECISIONS note 20 (heartbeat), note 30 (`live` on connect, the
hub looks on the spot). Things the code promises that no document states: a client
1,000 frames behind is dropped (`QUEUE_MAX`, hub.rs:38, only the module comment says it);
a follower nobody subscribes to is closed after 30 s (`IDLE_CLOSE`, hub.rs:45); the
locator is polled once a second (`LOCATE_EVERY`, hub.rs:162); the archive is swept 120 s
after the first tick and then hourly (hub.rs:221-223); a frame for a `sub` the client does
not have is silently ignored (no `error`).
#### Code (PRO)
- `hub.rs:38-49` `QUEUE_MAX`, `CHUNK_BYTES`, `FIRST_PAGE`, `IDLE_CLOSE`, `STATUS_EVERY`, `SILENCE_MAX` — the hub's bounds.
- `hub.rs:53` `fn log_settings` — one debug line at start: follow choices, lock/last saved, quiet hours, recording (yes/no only).
- `hub.rs:81-120` `HEARTBEAT_EVERY`, `struct Beat`, `struct BeatSession`, `fn own_rss_mb` — the debug heartbeat's facts (note 20).
- `hub.rs:126` `fn board_line` — the board's `log` frame flattened to short scalars (`BOARD_TEXT_MAX` 64 chars, `BOARD_KEYS_MAX` 16 facts, 8 list items, objects dropped).
- `hub.rs:165` `struct HubConfig` — dirs, the `project: null` folder, `record`, `forced_off`, the `Shell`.
- `hub.rs:179` `struct Client` — `tx` (sync_channel of `QUEUE_MAX`), `subs: sub name → entry key`, `system`, `last_seen`.
- `hub.rs:187` `struct Entry` — locator, follower, recorder, watcher, status cache, timers, `pace`/`replay_sent`/`turns_total`, `building`, `recorder_job`, `git_job`, `asked` (see the Inner table below).
- `hub.rs:233` `struct Hub` — `Mutex<Inner>` plus the wake channel; `hub.rs:239` `struct Inner` — clients, entries, db, dev_pane, system sampler, timers, `notifiers`, `budget`, `live`, the `built_rx`/`history_rx` worker channels.
- `hub.rs:281` `Hub::new` — opens the DB (always, settings live there: review B.2), logs settings, builds `Inner`.
- `hub.rs:321` `Hub::lock` — poison-tolerant lock.
- `hub.rs:327` `Hub::connect` — looks at the live sessions on the spot if the hub never has (note 30), registers the client, queues `welcome` then `live`.
- `hub.rs:359` `Hub::disconnect` → `hub.rs:815` `Inner::drop_client` — removes the client and `release`s each of its entry keys.
- `hub.rs:364` `Hub::receive` — parses (`parse_client`), refuses frames from a client already dropped (PRO-11), updates `last_seen`, then routes the slow frames off the lock: `query` (383), `project_files` (401), `history` for a turn not kept (419, worker thread `ccboard-history`), `search`/`export` (442, `off_lock`), `file_diff` (456), a `subscribe`/`replay` needing a new follower (472: `prepare` → `Build::run` off the lock → `install`), then `handle` under the lock.
- `hub.rs:483/488` `Hub::tick`/`tick_at` — one tick, now or at a given instant (tests).
- `hub.rs:494` `Hub::run` — the loop: tick on wake or every second until `stop`.
- `hub.rs:514-602` `set_recording`, `set_dev_pane`, `dev_pane`, `pane_changed`, `put_settings`, `clean_now`, `recording`, `wake`, `followers`, `git_pending`, `clients`, `beat` — the host-facing surface (tray, pane dev, tests).
- `hub.rs:634` `fn key_of` — entry key: `project:<path>`, `any`, `session:<id or path>`.
- `hub.rs` `safe_id` — an archive id: non-empty, no dot first, no `/`, `\`, `:`, `..` (issues 37 and 39). The function is `crate::paths::safe_id` since issue 39 (the hub re-exports it for its own module): the hook checks its ids with the same one (F-08).
- `hub.rs:648` `fn chunks` — events in groups under `CHUNK_BYTES` (one bigger event alone).
- `hub.rs:664-731` `struct Build`, `struct Built`, `Build::run` — watch the log dir, Claude's sessions dir and the app dir (`watch_into`), make the recorder with its own DB connection and `take_over`, build the follower (paced for a replay), configure watchers, `catch_up`; never under the lock.
- `hub.rs:770` `Inner::send` / `hub.rs:779` `send_text` — `try_send` to the client's queue; `Full` or `Disconnected` drops the client.
- `hub.rs:793` `subscribers`, `hub.rs:806` `broadcast` — every (client, sub) on a key; a frame built per sub name, `skip` one client.
- `hub.rs:829` `release` — the last subscriber gone sets `empty_since`.
- `hub.rs:858` `handle` — the match over `ClientFrame` (every arm listed under its feature below); `hub.rs:1072` `Hello | Unknown` ignored; `hub.rs:1073` the rest to `requests.rs::request`.
- `hub.rs:1078` `entries_on` — every entry following one log path (several targets, one session: PRO-10).
- `hub.rs:1090` `key_for`, `hub.rs:1095` `follower_for` — a client's sub → entry key → follower.
- `hub.rs:1100` `subscribe` — makes the entry, points the sub at it (releasing the old key), clears `empty_since`, `locate`s as a fallback, `greet`s.
- `hub.rs:1169` `target` — `session` wins, then `any: true`, then `project`, then the hub's own folder.
- `hub.rs:1185` `prepare` — before `handle`: the entry a `subscribe`/`replay` needs and, when it has no follower and is not `building`, the `Build` to run off the lock. It clears `empty_since` on the entry it returns a build for (issue 39; sweep 4, finding 8): an entry nobody subscribed to, taken up again, was closed by the idle close during a read longer than 30 s, and the log was read a second time under the lock. Test: `hub.rs::tests::an_empty_entry_subscribed_again_is_not_closed_while_its_session_is_read` (a unit test: nothing public says "prepared, not yet installed"; 0 entries for 1 after a tick 31 s later, before).
- `hub.rs:1228` `new_entry` — an `Entry` at rest (`git_due: true`, everything else none/false).
- `hub.rs:1260` `locate` — the under-lock fallback (`find` + `Build::run` + `install`), true on a switch.
- `hub.rs:1271` `find` — `locator.poll()`; a new path marks `building` and returns a `Build`.
- `hub.rs:1299` `spawn_build` — a tick's new session read on the `ccboard-follow` thread; `built_tx` + wake. A thread that cannot be spawned clears the entry's `building`, so the next `find` tries again (issue 38; by reading, under no test: a spawn cannot be made to fail without a hook).
- `hub.rs:1313` `install` — put a `Built` on its entry unless gone or already on that path; re-applies the watch config and the current `record`; resets `last_status`, `skipped_sent`, `owner`.
- `hub.rs:1351` `greet` — `none` when no follower; else `greeting` (session, snapshot chunks, every slice) + `extras` (skipped, recorder) + the cached status, each frame serialized as made (9.7).
- `hub.rs:1444` `Inner::tick` — drain `history_rx`, send the panes' query answers that workers put in `query_rx` (issue 39), drop silent clients (with `error silent` first, PRO-15), remove idle entries, install `built_rx`, `tick_entry` each, then `system_sample`, `live_sessions`, `heartbeat`, `check_budget`, the hourly `clean`.
- `hub.rs:1506/1528` `heartbeat`, `beat` — the once-a-minute debug line (only at DEBUG).
- `hub.rs:1553` `live_sessions` — once a second: `follow::live_sessions`, `fill_followed`, broadcast `live` to every client when changed.
- `hub.rs:1641` `tick_entry` — due `find` → `spawn_build`; `recorder_takeover`; `f.poll()` and `recorder.poll` (db taken out of `self` meanwhile); `reset` → `switched`; `git_due`; approvals; notices (events + context); `send_batch`; `notify`; `record_approval`; `send_replay_state`; `refresh_git`; `send_status`; `send_extras`.
- `hub.rs:1869` `switched` — greet every subscriber again with `switched: true`, reset `skipped_sent`/`owner`.
- `hub.rs:1908` `send_batch` — events in chunks, then one `state` frame per slice per tick (`coalesce`d; `delta` for one change, `deltas` for several).
- `hub.rs:1945` `send_status` — on change or every `STATUS_EVERY`; tray, `asked`, notifier status/idle.
- `hub.rs:2211` `send_extras` — `skipped` when the total changed, `recorder` when the owner flag changed.
- `hub.rs:2291` `fn greeting` — `session` frame, the first page (`FIRST_PAGE`, moved back to a turn start: PRO-4), `before`, every `SLICES` snapshot.
- `hub.rs:2454` `fn coalesce`, `hub.rs:2490` `op_key` — last change per (slice, key) in first-seen order; a `Set` wipes the slice's earlier changes (PRO-2).
- `hub.rs:2499` `with_sub` — a cached `status` re-addressed to a sub.
- `hub.rs:2519` `fn error`, `hub.rs:2528` `fn value`.
#### Tests (PRO)
- `tests/hub.rs::a_new_client_gets_welcome_then_session_snapshot_slices_and_status` — frame order welcome, live, session, snapshot; ≥15 state frames; status; ping→pong.
- `tests/hub.rs::a_session_followed_before_its_log_exists_is_read_once_the_log_comes` — a by-id subscription before the log exists gets the snapshot when it appears.
- `tests/hub.rs::a_board_log_line_keeps_short_plain_facts_only` — `board_line` keeps scalars, cuts at 64, drops objects; the `log` frame has no reply.
- `tests/hub.rs::the_heartbeat_says_who_is_connected_and_how_far_each_session_is_read` — `Beat` counts, `behind_kb` grows with unread bytes.
- `tests/hub.rs::the_slow_client_is_dropped_and_the_fast_one_gets_every_frame` — a non-draining client is dropped at exactly `QUEUE_MAX` queued frames, its channel closed; the other loses nothing.
- `tests/hub.rs::a_new_session_in_the_project_is_sent_as_a_switch` — a newer log in the project → `session` with `switched: true`.
- `tests/hub.rs::a_project_without_a_session_gets_none_then_the_session_when_it_appears` — `none` with the project path, then `session`.
- `tests/hub.rs::status_on_change_and_every_five_seconds` — no status at +1 s, one at +6 s.
- `tests/hub.rs::a_follower_is_closed_thirty_seconds_after_its_last_subscription` — kept at +10 s, gone at +31 s.
- `tests/hub.rs::a_silent_client_is_dropped_after_a_minute` — `error silent` then the queue closes.
- `tests/hub.rs::catching_up_on_a_big_log_never_holds_the_other_clients` — pongs keep flowing while another client's big log is caught up: the test notes when each pong came and asks that the longest silence is under half of the work's run. It asked for 2,000 pongs, a count that depends on the machine (issue 36; `pongs_until` and `MANY_PONGS` are gone). Measured in a debug build: 4 to 5 s of work, 2 to 140 ms of silence; seen failing with the work put back under the hub's lock (a silence of 4.3 s in 4.3 s).
- `tests/hub.rs::re_reading_a_big_archive_never_holds_the_other_clients` — pongs while the recorder's takeover re-reads a big archive, by the same relative bound on the longest silence (issue 36; seen failing with the work under the lock: 5.0 s in 5.0 s).
- `tests/hub.rs::deltas_of_one_poll_keep_the_order_new_entries_arrived_in` — `[k1, k2]` after `[upsert k1, upsert k2, upsert k1]`.
- `tests/hub.rs::one_big_poll_never_drops_a_client_that_keeps_up` — 1,200 upserts in one poll arrive as `deltas`, the client stays.
- `tests/hub.rs::a_second_subscriber_gets_the_drift_counts_and_a_switch_to_a_clean_log_sends_zeros` — `skipped` in every greeting; `{}` after a switch to a clean log.
- `tests/hub.rs::two_targets_on_one_session_share_selections_and_notify_once` — two entries on one log: select crosses, one notification.
- `tests/hub.rs::a_subscription_from_a_client_already_gone_leaves_nothing_open` — subscribe/replay after disconnect make no follower.
- `tests/hub.rs::without_a_database_unknown_and_repeated_hello_frames_are_still_ignored` — `no_store` for a store request, nothing for `hello`/unknown.
- `tests/hub.rs::the_archive_is_swept_with_the_retention_settings` — also shows that a tick 121 s later drops the silent client, which reconnects (its comment at tests/hub.rs:2247).
- `tests/hub_slow_git.rs::a_hung_git_for_one_session_does_not_delay_another_sessions_frames` — a hung `git` on a worker; the other session's events still go out, within 7 s (it was 3 s; not 10 s: a hung git is killed after `GIT_TIMEOUT`, 10 s, so 10 s could no longer fail; issue 36, seen failing after 7 s with the work under the lock).
- `tests/hub_slow_history.rs::a_blocked_reread_of_an_old_turn_does_not_delay_another_sessions_frames` — a blocked log reread on a worker; `receive` returns at once (the wait and the pipe's release: F-07's line, issue 36).
- `tests/hub_slow_listing.rs::a_hung_project_listing_does_not_delay_another_sessions_frames` — `project_files` off the lock. Before the fake git is put in, the test ticks until each session's git slice came and `hub.git_pending()` is false (three ticks were not a wait: a real read still running met the fake git; issue 36, seen: `git_pending()` still true after the three ticks). "Session b's frame" has 10 s (seen failing after 10 s with the work under the lock).
- `tests/hub_slow_export.rs::a_blocked_export_does_not_delay_another_sessions_frames` — `export` off the lock (10 s for session b's frame, issue 36).
- `tests/hub.rs::a_client_gone_while_its_session_is_read_leaves_no_follower_behind` — client a subscribes to a large log and disconnects while `receive` reads it; after the tick 31 s later the hub has no follower (changes.md A6).
- `tests/hub.rs::none_subscribers_are_greeted_when_another_clients_subscribe_finds_the_session` — a has `none`; b's `subscribe` finds a new log in `receive`, with no tick between: a gets `session` with `switched: true` for it (changes.md A6).
- `tests/hub.rs::a_request_id_comes_back_on_the_answer_and_on_the_error` — `replay` of an unknown session: `no_archive` with the `req`; `rules_init`: `rules` with it; `sessions_delete` of `../x`: `bad_frame` and the `sessions` answer, both with it; without a `req`, none (changes.md B5).
#### Shares
- `Entry.follower` (`Follower`) with F-07 (poll, catch_up, history, reread_plan), F-04 (`state()` snapshots/deltas), F-05 (`Locator::poll`), F-06 (`watch_into`, wake channel).
- `Entry.recorder` (`Recorder`) with F-19; `Inner.db` (`Connection`) with F-21..F-24; `cfg.shell` (`Shell`) with F-13/F-15/F-32/F-34/F-80.
- `Client.tx` (`SyncSender<String>`) with F-30 (serve drains it on a blocking thread, routes.rs:294).
- `ServerFrame`/`ClientFrame` (F-29) for everything on the wire; `Inner.live` (`Vec<LiveSession>`) with F-42/F-43; `Inner.notifiers`/`budget` with F-13..F-17.
#### Not covered
- No test for `Hub::run` (the loop; the wake coalescing at hub.rs:500-501).
- No test subscribes the same sub name twice to different targets (hub.rs:1118-1122 releases the old key) or the same target twice (old == key: no release, a second full greeting).
- `unsubscribe` while a Build is in flight cannot happen: serve feeds one client's frames serially (routes.rs:287-291). A client that *disconnects* during the Build is covered (`a_client_gone_while_its_session_is_read_leaves_no_follower_behind`, above; changes.md A6). Not covered: the same end reached by the silence check: `receive` runs on the client's own blocking thread, so a Build longer than `SILENCE_MAX` (60 s; `last_seen` is set before the Build) starves that client's pings and the tick drops it mid-Build.
- Existing `none` subscribers are greeted when a new client's Build finds the first session, with no tick between (changes.md A6: `none_subscribers_are_greeted_when_another_clients_subscribe_finds_the_session`, above). Not read again: `subscribe`'s own `locate` path, which the review said dropped the result too.
- `QUEUE_MAX` overflow is tested with one client; not tested: the dropping client being the one whose frame is being handled (`send` → `drop_client` while `handle` still holds `id`; later `send`s are no-ops since `clients.get` is None: fine by reading).
- A frame for an unknown `sub` → `key_for` None → silent for `select`, `history`, `state_get`, `task_output`, `replay_*`, `notes_*`, `marks_*`, `file_history` (own session None → the history still answers, with nothing excluded), `project_files`, `file_read`, `file_diff`, `approvals` (answers: `sub` is only echoed). No test, no doc.
- `settings_put` during a Build: covered by design (hub.rs:1335-1339 re-reads the watch config and `record` at install) but not by a test.
- `IDLE_CLOSE` with `pace` (a replay nobody watches) goes through the same sweep — no test.
- `Hub::connect` racing `tick`: `connect` holds the lock, fine. Two connects before the first tick both call `live_sessions` only if `next_live` is still None — the first sets it. Fine.
#### Findings for changes.md
- **Build-race leak** — fixed (changes.md A6, 2026-12-11): a client dropped while its `subscribe`/`replay` Build runs off the lock no longer leaves a followed (recorded) entry that nothing closes; the entry closes as any entry nobody subscribes to. Test: `tests/hub.rs::a_client_gone_while_its_session_is_read_leaves_no_follower_behind`.
- **`none` subscribers are greeted after a Build in `receive`** — fixed (changes.md A6): `receive` acts on `install`'s `true` and greets the entry's other subscribers with `switched`. Test: `tests/hub.rs::none_subscribers_are_greeted_when_another_clients_subscribe_finds_the_session`. A `replay` asked for again is greeted once, not twice (issue 38: `tests/hub.rs::a_replay_asked_for_again_is_greeted_once`).
- **`find` runs a settings SELECT per entry per second** (nice to have): `hub.rs:1273` reads `watch_config` before the `building`/`poll` early-outs; move it after `locator.poll()` returns a new session.
- **`tray_owner` stats every live log on every `send_status`** (nice to have): `hub.rs:2040-2049` runs `paths::mtime` for each entry, called once per entry per tick → N² `stat`s per tick.
- **Stale comment** (trivial): `hub.rs:203-204` says `replay_sent` is `(paused, done)`; it is `(paused, done, turn)` (hub.rs:204 type).
- **`webhook_test` spawns an unnamed, unbounded thread per request** (nice to have): `hub.rs:843`; every other worker is a named `Builder` thread.

#### Notes (interconnection)
Every feature meets here: one `Mutex<Inner>` guards the clients, the entries, the database handle, the notifiers, the live list and the budget. The table "The hub's Inner: who touches what" (Appendix A) is the map; "Lock-held work" (Appendix B) lists the file and database I/O that runs under the lock, with the ones that should move (changes.md B7). The Build of a new subscription runs on the caller's thread off the lock; the race it leaves is changes.md A6.

### F-29 Frames: the wire format, versions, unknown types ignored

<!-- PRO -->
#### Promise
SPEC 8 "Rules" and Appendix B; PROTOCOL.md is the one list; `the_protocol_document_names_every_field` keeps it current. The hub promises but no document says: `hello.v` is not checked (the hub never reads it; serve checks the token), `welcome.v` is always `VERSION` 1 (hub.rs:350).
#### Code (PRO)
- `frames.rs:15` `VERSION` — 1.
- `frames.rs:20` `enum HistorySpec` — untagged `"all"`/`"tail"` or a count; default `"all"` (frames.rs:27).
- `frames.rs:36/49` `enum ReplayTo`, `enum ReplayPlace` — `{"turn": N}` or `"end"` (note 15).
- `frames.rs:57` `enum ClientFrame` — 47 named variants + `Unknown` (`#[serde(other)]`, frames.rs:443); every optional field `#[serde(default)]`; `Export.redact` defaults true (`fn yes`, frames.rs:447); `Replay.sub` defaults `"main"` (`fn main_sub`, frames.rs:889).
- `frames.rs:453` `struct ServerInfo`; `frames.rs:464` `struct SessionInfo` (`project` = `cwd`); `frames.rs:481` `struct WireDelta` (flattened `Op`).
- `frames.rs:490` `enum ServerFrame` — 38 named variants + `Unknown` (frames.rs:858); `NoSession` renamed `none` (frames.rs:510); `Snapshot.before` (531), `Events.more`/`turn` (546-551), `State.snapshot/delta/deltas` (560-568), `Recorder.stopped` (609), `Query.error` (785), `Error.sub` (806), `Rules.error` (833) skipped when none/false.
- `frames.rs:864` `parse_server`, `frames.rs:870` `parse_client` — text → frame; `parse_client` needs a JSON object with a string `type`, else None.
- `frames.rs:878` `struct MarkWire` — `{turn, line?, label}`.
- `frames.rs:894` `CLIENT_TYPES` (47), `frames.rs:945` `SERVER_TYPES` (38) — the names the tests and PROTOCOL.md are checked against.
- `hub.rs:364-372` `Hub::receive` — a frame `parse_client` refuses is logged by its `type` only (a frame may carry notes) and dropped.
#### Tests (PRO)
- `tests/frames.rs::client_frames_round_trip` — one case per `CLIENT_TYPES` entry, serialize → `parse_client` → equal.
- `tests/frames.rs::server_frames_round_trip` — the cases in `SERVER_TYPES` order via an exhaustive `match` (`fn place`), round trip.
- `tests/frames.rs::unknown_types_and_fields_are_ignored` — unknown type → `Unknown` both ways; extra fields ignored; non-JSON and a JSON array → None.
- `tests/frames.rs::the_wire_form_of_some_frames` — `hello`, a `state` delta, `status.state` snake_case, `events[0].kind`.
- `tests/frames.rs::the_protocol_document_names_every_frame` — PROTOCOL.md's two tables name exactly `CLIENT_TYPES`/`SERVER_TYPES`.
- `tests/frames.rs::the_protocol_document_names_every_field` — every field of every variant (read from the source) appears in its PROTOCOL.md row.
- `tests/frames.rs::a_ticks_changes_to_a_slice_travel_in_one_state_frame` — `deltas` serializes as an array of ops, no `delta` key.
- `tests/frames.rs::a_layout_put_without_a_tree_is_read` — `tree` absent → `Null` (PRO-19).
- `tests/frames.rs::the_live_frame_carries_the_pid` — `sessions[0].pid`.
- `tests/frames.rs::a_replay_seek_goes_to_the_end_or_to_a_turn` — `"end"` and `{"turn": 4}`; `turns_total` null when unknown.
- `tests/frames.rs::a_request_id_rides_on_the_frames_that_take_one` — `ClientFrame::req()` reads `req` on `file_diff`, None on `rules_init` without one and on `ping` (`export` takes one too since issue 39: its `req` is in `every_client_frame` and `every_server_frame`, so the round trip and `the_protocol_document_names_every_field` hold it; `tests/hub.rs::an_export_answer_carries_the_requests_id` holds the hub's half); `ServerFrame::with_req` puts it on an `error`, leaves a frame kind without the field (`pong`) alone (changes.md B5).
#### Shares
- `Event`/`SessionMeta` (`crate::model`) with F-01/F-02 (events on the wire are Appendix A with `kind`).
- `Op` (`crate::state::Op`) with F-04 (`WireDelta` flattens it; `Remove.dropped`).
- `LiveSession`/`LiveState` (`crate::follow`) with F-05/F-42.
- Every feature below: its frames are variants here; the board's `parse` side is F-40/F-41.
#### Not covered
- `hello.v` ≠ 1 is accepted (no negotiation); not documented, not tested.
- `HistorySpec::Named` with a string other than `all`/`tail` behaves as `all` (hub.rs:2317-2319 `_ =>`); not tested.
- `Subscribe` with both `session` and `any: true`: `session` wins (hub.rs:1176); not tested.
- Non-finite `speed` cannot arrive (JSON); negative speed is clamped to 0 at hub.rs:996/1163; `Replay.speed` negative → `replay_entry` `.max(0.0)`: not tested.
- Deserialization of a `select.turn` that is negative or a float fails the whole frame (dropped silently with a debug line): by design (unknown shapes ignored), untested.
#### Findings for changes.md
- None beyond documentation: PROTOCOL.md does not say that a malformed-but-typed frame (wrong field type) is dropped with no `error`, nor that `hello.v` is unchecked (nice to have, docs).

### F-30 The server: WebSocket, token, origin, access and Tailscale, HTTP API, the bundled board

<!-- SYS -->

#### Promise
SPEC 8 (hello → welcome or close 4403; `ws://127.0.0.1:<port>/ws`; the server closes a
connection silent for 60 s), SPEC 10 item 1 (random 32-byte token, `127.0.0.1:0`), SECURITY
"What it listens on" (Origin must match Host; `/api/health` and `/panes/<id>/…` need no token;
`--tailscale` with a login gate and `--allow`), DECISIONS 2026-11-28 · 3.1 (embeds `app/dist`
else the placeholder; `server.json`; identity gate covers health), 2026-12-03 · review SYS-21
(clean stop on Ctrl+C/SIGTERM), review.md B.9 (4408 hello timeout), SYS-5/PRO-6 (never block
the async workers), SYS-20 (server.json kept while another server runs). Code promises the
docs do not say: close 4408 after `HELLO_TIMEOUT` (10 s); close 1013 when the hub drops a
client; the export route takes a `Bearer` token and `turn=` (phase 9.3d); `GET /` and every
board file are `no-store`; a first Tailscale login is announced once on stderr with a
`--allow` hint.

#### Code (SYS)
- `crates/serve/src/lib.rs:24` `ServeConfig` — dirs, project, record/forced_off, port, allow list, shell, `hello_timeout`.
- `crates/serve/src/lib.rs:44` `HELLO_TIMEOUT` — 10 s; tests pass 1 s.
- `crates/serve/src/lib.rs:62` `Running::url` — `http://<addr>/?token=<token>`.
- `crates/serve/src/lib.rs:71` `Running::shutdown` — oneshot stop to axum, stop to the hub thread, joins the server thread, removes `server.json` only when its pid and port are this server's (SYS-20).
- `crates/serve/src/lib.rs:93` `Running::wait` — joins the server thread (unused by the CLI, which uses `Stop`).
- `crates/serve/src/lib.rs:108` `Stop` (`watch`, `wait`) — Ctrl+C and SIGTERM watched from `watch`, which `ccboard serve` and `panes dev` call before `start`; `wait` blocks until one came (also one that came before the wait); Ctrl+C alone, from the wait, elsewhere. Test: `tests/stop_signals.rs` (`a_signal_before_the_wait_is_kept`, inside the one test of that binary).
- `crates/serve/src/lib.rs:130` `new_token` — 32 bytes from `getrandom::fill` as 64 hex chars; `expect`s a random source.
- `crates/serve/src/lib.rs:137` `start` — builds the hub with `WebhookShell(cfg.shell)`, spawns `hub.run`, a 2-worker tokio runtime, binds `127.0.0.1:<port>`, serves `routes::router` with graceful shutdown then `shutdown_timeout(500 ms)` (issues.md 1), writes `<app>/server.json` `{port, pid}`.
- `crates/serve/src/lib.rs:193` `running_port` — reads `server.json`, checks the pid is alive (`follow::status::pid_alive`), returns the port.
- `crates/serve/src/access.rs:7` `LOGIN_HEADER` — `tailscale-user-login`.
- `crates/serve/src/access.rs:10` `same` — constant-time string compare for tokens.
- `crates/serve/src/access.rs:17` `origin_ok` — no `Origin` passes; else its netloc must equal `x-forwarded-host`, else `host`, case-insensitively.
- `crates/serve/src/access.rs:35` `refuse` — `x-forwarded-for` without a login → 403 text; a login not in a non-empty `allow` → 403 text; otherwise through.
- `crates/serve/src/routes.rs:27` `Board` — `#[derive(RustEmbed)] #[folder = "$CCBOARD_BOARD_DIR"]`.
- `crates/serve/src/routes.rs:33` `AppState` / `:44` `new` / `:56` `with_hello_timeout` — hub, token, allow, dirs, the `seen` logins set, the hello wait.
- `crates/serve/src/routes.rs:63` `router` — `/`, `/api/health`, `/api/export/{id}`, `/ws`, `/panes/{id}/{*path}`, fallback `file`; all behind `gate`.
- `crates/serve/src/routes.rs:76` `gate` — `refuse` → 403; notes each new login once on stderr with the `--allow` hint when `allow` is empty.
- `crates/serve/src/routes.rs:102` `no_store` / `:109` `embedded` / `:117` `mime` / `:132` `index` / `:136` `file` — the embedded board with a MIME table by extension, `Cache-Control: no-store`, 404 otherwise. The table also serves a user pane's files; since issue 39 (sweep 3, finding 8) it knows `.htm`, `.jpg`/`.jpeg`, `.gif`, `.webp`, `.wasm`, `.txt` and `.map` (they were `application/octet-stream`, which with `nosniff` a frame does not draw and `instantiateStreaming` refuses). Issue 22: `board_file` sends the board's page under `Content-Security-Policy: frame-src 'self'` (`FRAMES_OWN_ONLY`) when the server was started with `ServeConfig.frames_own_only` (the desktop app; `ccboard serve` and `panes dev` pass false), the path is `index.html` and the query holds `app=1` (`app_page`): a frame of the app's page loads only this server's pages. The same server's page without `app=1` (the app's Help menu opens it in a browser tab, where the page pane frames other sites) gets no policy; `/panes/<id>/…` keeps its own.
- `crates/serve/src/routes.rs:143` `pane_file` — a user pane's file (the dev pane first), under its CSP, `nosniff`, `Access-Control-Allow-Origin: *` (PAN owns the CSP; listed here because the route is the server's). Its whole answer (`pane_file_now`: the hub's dev pane, the file read) runs on a blocking thread (issue 32).
- `crates/serve/src/routes.rs:185` `health` — `{"ok":true,"version"}` with no token.
- `crates/serve/src/routes.rs:190` `export` — `Authorization: Bearer <token>` compared with `same`; refuses ids with `/`, `\`, `..` (400); renders on `spawn_blocking` (SYS-5).
- `crates/serve/src/routes.rs:222` `export_body` — `format` (default md), `full`, `turn`, `redact` (default on) → `render_redacted` or `render`; 404 when the archive has no `<id>.jsonl`; 400 on an unknown format.
- `crates/serve/src/routes.rs:248` `ws` — `origin_ok` else 403 "reload the page"; upgrades to `session`.
- `crates/serve/src/routes.rs:256` `session` — waits `s.hello` for the first text frame (else close 4408); it must be `hello` with a matching token (else close 4403); `hub.connect`; two blocking relays (hub → socket through a 64-slot mpsc; socket → hub through another 64-slot mpsc on a blocking thread calling `hub.receive` + `hub.wake`); close 1013 when the hub's channel closes; drains the inbox before `hub.disconnect`. `hub.connect` and `hub.disconnect` run on blocking threads, never on an async worker (issue 32).
- `crates/serve/src/tailscale.rs:13` `cli` — `tailscale` on PATH else `/Applications/Tailscale.app/Contents/MacOS/Tailscale`.
- `crates/serve/src/tailscale.rs:27` `serve_command` — `tailscale serve http://127.0.0.1:<port>` (foreground).
- `crates/serve/src/tailscale.rs:36` `dns_name` — `tailscale status --json` → `Self.DNSName` without the trailing dot.
- `crates/serve/src/tailscale.rs` `START_WAIT` (2 s), `Proxy::ended_within(wait)` — polls `try_wait` every 20 ms: the exit status when `tailscale serve` ends within the wait (the child is then forgotten, so the drop signals nothing), None while it still runs (issue 39; sweep 4, finding 5).
- `crates/serve/src/tailscale.rs:55` `Proxy::start` / `:62` `Drop` / `:73` `stop` — spawns the child; on drop SIGTERM via `kill -TERM`, polls 20 ms up to 5 s, then kills (SYS-33); Windows kills at once.
- `crates/serve/build.rs:6` `main` — picks `app/dist` when `index.html` is there, else `board/`, canonicalises, emits `CCBOARD_BOARD_DIR`.
- `crates/cli/src/serve.rs:32` `run` — the `ccboard serve` wiring: cwd as project, `Dirs::from_env`, `warn_rules`, recording from the saved setting unless `--no-record`, prints the URL (token included), `--tailscale` starts the proxy, waits `START_WAIT` for one that ends at once (then stops with "tailscale serve ended at once (<status>): the board is not on your tailnet" and exit code 1, before the address is printed; issue 39) and prints `https://<dns>/?token=…`, watches for a stop before the start (`ccboard_serve::Stop::watch`, `:53`) and waits on it (`Stop::wait`, `:67`), drops proxy then server.
- `crates/cli/src/serve.rs:72` `warn_rules` — a bad `rules.toml` is said on stderr.

#### Tests (SYS)
- `crates/serve/tests/server.rs::health_needs_no_token_and_the_page_is_not_cached` — 200 on `/api/health` with `"ok":true`; `/` 200 with `cache-control: no-store` and the placeholder `<title>ccboard</title>`; an unknown file 404.
- `crates/serve/tests/server.rs::the_server_says_where_it_listens_while_it_runs` — `running_port` names the port while running, `None` after the stop.
- `crates/serve/tests/server.rs::a_bad_token_is_closed_with_4403` — a wrong token in `hello` gets a Close frame with code 4403.
- `crates/serve/tests/server.rs::a_socket_that_never_says_hello_is_closed_with_4408` — no frame within the hello wait → Close 4408. This test alone starts its server with a 1 s wait (`SHORT_HELLO`, `server_waiting`); every other test of the file has the server's own 10 s, where 1 s gave 4408 to a machine that stalled for a second before its `hello` (issue 36; this test seen failing with a server that waits 30 s).
- `crates/serve/tests/server.rs::the_right_token_gets_welcome_and_a_subscription` — welcome, then a `live` frame, then `none` for a project with no session, then `pong`.
- `crates/serve/tests/server.rs::a_foreign_origin_is_refused` — an `Origin: https://evil.example` upgrade gets HTTP 403.
- `crates/serve/tests/server.rs::a_proxied_request_needs_a_tailscale_login` — `X-Forwarded-For` without a login → 403 on `/` and `/api/health`; with `Tailscale-User-Login` → 200.
- `crates/serve/tests/server.rs::only_allowed_logins_pass` — with `--allow me@`, `me@` 200, `you@` 403, a request with no proxy headers 200.
- `crates/serve/tests/server.rs::export_needs_the_token` — 401 without a bearer, 200 with it (body has the fixture's text), 400 for `..%2Fx`, 404 for an unknown id.
- `crates/serve/tests/server.rs::stopping_returns_while_a_board_is_still_connected` — `Running::stop` returns within 5 s with an open WebSocket (issues.md 1).
- `crates/serve/tests/server.rs::user_pane_files_are_served_under_their_csp` — CSP, `nosniff`, body; 404 for `ccboard-install.json`, a wrong extension, an unknown pane and `..%2F..%2Fserver.json`.
- `crates/serve/tests/server.rs::a_user_panes_files_are_served_as_what_they_are` (issue 39) — a pane whose entry is `index.htm`, with `.jpg`, `.jpeg`, `.gif`, `.webp`, `.wasm`, `.txt` and `.js.map` files: each comes with its own content type; `.js` and an unknown `.bin` as before. Failed before (`index.htm` came as `application/octet-stream`).
- `crates/serve/tests/server.rs::the_apps_page_lets_its_frames_load_only_the_boards_own_pages` (issue 22) — a server started as the app's: `/?app=1`, with other parameters around it, and `/index.html?app=1` carry exactly one policy, `frame-src 'self'`; `/`, `/?app=0`, `/?xapp=1`, `/?app=10`, `/index.html` and `/api/health?app=1` carry none. Failed before the header was sent. `::ccboard_serve_sends_its_page_with_no_policy` and `::a_user_panes_file_keeps_its_own_policy_on_the_apps_server` (a pane's file has its one policy, the pane's, on both servers, with or without `app=1`) are guards: they passed before and after. Not run in a webview: that the app's webview applies the policy to a frame's own navigation is the browser's behaviour.
- `crates/serve/tests/server.rs::a_server_that_stops_leaves_the_running_ones_file` — two servers on one app dir: the first's drop leaves `server.json` naming the second; the second's drop removes it.
- `crates/serve/tests/slow_hub.rs::a_hub_held_by_a_hung_git_leaves_the_server_answering` — three sockets subscribed and pinging while a fake `git` hangs the hub; `/api/health` still answers within 7 s (SYS-5; it was 3 s, and 7 not 10 because the hung git is killed after 10 s; issue 36, not seen failing).
- `crates/serve/tests/held_hub.rs::a_held_hub_leaves_the_server_answering_new_sockets_and_pane_files` — the hub really held (`Hub::hold_for_test`): one socket closes, three more say hello, three pane files are asked; health answers ten times (10 s each, it was 3 s: issue 36, not seen failing), and the three are welcomed once the hub is free (issue 32).
- `crates/serve/src/access.rs::tests::origin_rules` — no Origin passes; matching passes; foreign fails; `x-forwarded-host` is the host compared.
- `crates/serve/src/access.rs::tests::login_rules` — the four `refuse` cases.
- `crates/serve/src/access.rs::tests::tokens_compare` — `same` on equal, different and shorter strings.
- `crates/serve/src/tailscale.rs::tests::serve_runs_in_the_foreground_to_our_loopback_port` — the exact `tailscale serve` argv.
- `crates/serve/src/tailscale.rs::tests::a_child_is_asked_to_stop_before_it_is_killed` — a child trapping TERM exits 0; one ignoring it is killed with signal 9 after the grace.
- `crates/serve/src/tailscale.rs::tests::a_proxy_that_ends_at_once_is_seen_and_one_that_runs_is_not` *(unix; issue 39)* — a shell that exits 3 is seen with its status and leaves nothing to signal; one that runs gives None after 100 ms and is stopped at the drop. New with the function.
- `crates/cli/tests/cli.rs::serve_stops_when_tailscale_serve_ends_at_once` *(unix; issue 39)* — a made-up `tailscale` first on PATH whose `serve` exits 3: the tailnet address is not printed, exit code 1, stderr says "tailscale serve ended", no `server.json` is left (the address was printed before). `::serve_prints_the_tailnet_address_while_tailscale_serve_runs` — the local address, then `https://box.example.ts.net/?token=…`, a clean stop on SIGTERM; passed before and after. The real `tailscale` never runs in a test.
- `crates/cli/tests/cli.rs::serve_stops_cleanly_on_sigterm` — `ccboard serve` writes `server.json`, exits 0 on SIGTERM and removes it. The child is held by a guard (`Reaped`) whose `Drop` kills it and waits for it: an assertion that failed before the last lines left `ccboard serve` running (issue 36; seen both ways).

#### Shares
- `Shell` trait (core) with F-13, F-15, F-25, F-26, F-32, F-34, F-80: `start` wraps `cfg.shell` in `WebhookShell` (`lib.rs:145`), so every host method passes through `webhook.rs`.
- `server.json` `{port, pid}` with F-37 (`audit.rs:9` `running_port`) and F-39 (`serve`, `panes dev` write it through `start`).
- URL query `token` with F-40 (the board moves it to `sessionStorage`); `follow=any`, `app=1`, `window`, `session` are added by the app (F-34, F-35) and `pane=<id>` by `panes dev` (F-39/F-56).
- `CCBOARD_BOARD_DIR` build env with F-38 (`Makefile:14` builds `app/dist` first; `release.yml:49`).
- `Hub::connect/receive/wake/disconnect`, `dev_pane`, `set_dev_pane`, `pane_changed`, `set_recording`, `put_settings` with F-28 (PRO).
- `ccboard_core::panes::{get,file,file_in,dev,csp}` with F-56 (PAN).
- `export::{Transcript, render, render_redacted}`, `Identity::of_this_machine` with F-25 (STO).
- `follow::status::pid_alive` with F-05.
- `tailscale.rs` is used only by `cli/src/serve.rs` (F-39); the app never starts the proxy.

#### Not covered
- SPEC 8 item 6, "the server closes a connection silent for 60 s": no code in `crates/serve` does this; the 1013 reason text says "too far behind, or silent", but whether a silent client is dropped is the hub's decision (PRO, F-28). No serve test sends nothing for 60 s.
- Close 1013 (`routes.rs:306`) has no test (would need the hub to drop a client).
- `Stop` on Windows (Ctrl+C only, from the wait) is untested; `serve_stops_cleanly_on_sigterm` is `#[cfg(unix)]`.
- `--tailscale` end to end (`cli()`, `dns_name`, `Proxy::start`) has no test: it needs a tailnet. The only Tailscale tests are the header gate and the argv.
- The first-login stderr line (`routes.rs:85-97`) is not asserted.
- `export` with `turn=`, `redact=0`, `full=1`, `format=html|json|review` over HTTP: only `format=md` is exercised; the other branches rely on STO's renderer tests.
- The embedded *built* board: `health_needs_no_token_and_the_page_is_not_cached` asserts the placeholder title; when `app/dist` exists the test still passes only because the built `index.html` also has `<title>ccboard</title>` (verify first that it does on the next board change).
- Sequence: a hostile web page on the same machine opens `ws://127.0.0.1:<port>/ws` → the browser sends its `Origin` → `origin_ok` compares it with `Host` → 403 before upgrade. Right. The same page fetching `GET /api/export/<id>` has no token → 401; `GET /` and the JS files are served (public on loopback by design). A local *process* can forge `Origin`, `X-Forwarded-Host` and `Tailscale-User-Login` but already has local access; the token is what protects `/ws` and the export.
- Sequence: a LAN host sends `Tailscale-User-Login: me@…` → it cannot reach the socket at all (`lib.rs:155` binds `127.0.0.1`); only `tailscale serve` on this machine proxies in. Right.
- Sequence: a proxied request whose Host is the tailnet name → `origin_ok` reads `x-forwarded-host` first → matches the browser's Origin. Right. A `Host` that is not loopback without proxy headers (a local `curl -H Host:`) → `/ws` with no Origin passes; with a mismatched Origin 403. Right.
- Sequence: the board stalls (the window is minimised, the OS throttles the webview) → the hub keeps queueing → the relay thread at `routes.rs:294` blocks on `tx.blocking_send` once 64 frames are waiting → the hub's own per-client bound (PRO) decides when to drop → `rx.recv()` errs → `None` → Close 1013. Two `spawn_blocking` threads per connection for its whole life (`:287`, `:294`); tokio's blocking pool has a default cap (512, **verify first**), so hundreds of boards would exhaust it. Not a v1 case.
- Sequence: `Running::stop` while a board is connected → axum's graceful shutdown finishes once hyper hands the upgraded sockets off (the test proves it returns) → `shutdown_timeout(500 ms)` cancels the socket tasks. Right; the test covers it.
- Sequence: two servers on one app dir with the *same* pid (impossible) or a `server.json` from a crashed server whose pid was reused by another program → `running_port` says a port that nobody serves → `audit` prints "in use now" for a dead server. Edge; harmless.
- `new_token` `expect`s a random source: a system without one aborts the app at start with a panic. Acceptable; not tested.

#### Findings for changes.md
- **Should fix.** The board page is served with no `Content-Security-Policy` (`routes.rs:109-115` sets Content-Type and `no-store` only) and `tauri.conf.json:14` has `"csp": null`; only `/panes/` files get one (`routes.rs:164-169`). SECURITY.md promises none, so this is a gap in the promise, not a broken one; the board loads from its own origin and the inline style/script budget would need checking before adding one.
- **Nice to have.** `routes.rs:306` says "silent" but the serve crate has no silence timeout; either the hub has one (then say so in SPEC 8's wording for the server) or the reason text misleads. Hand-off to PRO.
- **Nice to have.** `Makefile:5` and `ci.yml:92` hold the same `NETWORK_CRATES` list twice by hand; `ci.yml:78-101` then runs `make lint` (`:104`), which runs the same checks again. One source (the Makefile) would do.

### F-31 The system sample (CPU, memory) for the system pane

<!-- PRO -->
#### Promise
PROTOCOL.md `system_on`/`system_off` ("once a second; they go to every subscription of that client, whichever `sub` asked") and the `system` frame's shape; SPEC 2.2/review PRO-5 (once a second however often the hub ticks).
#### Code (PRO)
- `system.rs:10` `fn claude_pids` — pids from `<claude>/sessions/*.json` (`pid` field).
- `system.rs:22` `fn sample` — refresh CPU, memory, the Claude processes (cpu+memory only); `{cpu_per_core[], mem{used,total}, swap{used,total}, load[1,5,15], claude{cpu, rss}}`.
- `hub.rs:1039-1044` `handle` `SystemOn | SystemOff` — sets `Client.system`; the `sub` is ignored.
- `hub.rs:2253` `Inner::system_sample` — on every tick: no client wants it → drop the `System` and the timer; else at most once a second (`next_system`), one `sample`, a `system` frame per (client, every sub of that client).
- `hub.rs:248-251` `Inner.system`, `Inner.next_system`.
#### Tests (PRO)
- `tests/hub.rs::system_samples_only_while_asked` — none before `system_on`, a sample with `cpu_per_core` after, none after `system_off`.
- `tests/hub.rs::system_samples_go_out_once_a_second_however_often_the_hub_ticks` — four ticks in 999 ms → one sample; the next at +1000 ms, none at +1500 ms.
#### Shares
- `Client.system` (F-28); the `system` `ServerFrame` (F-29); `<claude>/sessions/*.json` with F-05 (the same status files the locator and `live_sessions` read).
- The `sysinfo::System` is also made in `own_rss_mb` (hub.rs:110) for the heartbeat, a separate instance.
#### Not covered
- A client with `system: true` and no subscriptions gets nothing (the loop over `subs` is empty, hub.rs:2273-2274); not documented ("every subscription of that client" implies it), not tested.
- `claude_pids` reads every status file once a second under the lock while any client asks; a dead process's stale file yields a pid that `refresh_processes_specifics` simply does not find: fine, untested.
- The `claude` cpu/rss figure sums every live Claude process, not the followed session's; PROTOCOL.md says `claude{cpu, rss}` without saying which.
#### Findings for changes.md
- `system.rs:22` runs under the hub lock once a second with `refresh_cpu_usage`/`refresh_memory`/processes (ms-scale); acceptable, note it in Lock-held work. Nice to have: sample on a worker like git.

### F-32 The tray: icon by state, its menu

<!-- SYS -->

#### Promise
SPEC 3.7 (five icons: working, your turn, needs approval, needs input, not running; menu: Open
board, Sessions, Recording on/off, Launch at login, Quit; closing the window keeps the app in
the tray; clicking the icon reopens the window), SPEC 10 item 3 (`Shell::set_tray`), DECISIONS
2026-11-28 · 4.1 (the Sessions item sets `#sessions`; recording through `Hub::set_recording`
saved as `recording`; icons drawn by `scripts/tray-icons.py`), phase 9.2c (two glance lines),
review SYS-5 (never the hub's lock on the main thread), BRD-2 (launch at login kept as a
setting). Code promises the docs do not say: the tooltip is `ccboard · <state>` plus the glance;
left click shows the window, the menu opens on right click only.

#### Code (SYS)
- `app/src-tauri/src/tray.rs:16` `TRAY` — the icon id `main`.
- `app/src-tauri/src/tray.rs:19` `icon` — five PNGs from `icons/tray/` by state.
- `app/src-tauri/src/tray.rs:31` `word` / `:42` `elapsed` / `:54` `glance` — the two glance lines from `TrayInfo` fields only (state, since, project name, turn; waiting → "Approval needed" / "Question open · N options").
- `app/src-tauri/src/tray.rs:75` `Glance`, `:79` `RecordingItem`, `:83` `LoginItem` — managed state so the menu's items can be changed later.
- `app/src-tauri/src/tray.rs:86` `set_launch_at_login` — the autostart plugin's enable/disable, returns `is_enabled`.
- `app/src-tauri/src/tray.rs:98` `save_launch_at_login` — on a named thread, `hub.put_settings(launch_at_login = true | null)`.
- `app/src-tauri/src/tray.rs:113` `tooltip` — `ccboard · <state>`.
- `app/src-tauri/src/tray.rs:125` `show` — the window focused last (`windows::focused`): show, unminimize, focus, and `location.hash = <json string>` when an action is given.
- `app/src-tauri/src/tray.rs:141` `toggle_recording` — on a named thread: `!hub.recording()` → `set_recording` → `put_settings(recording)` → `done(on)`.
- `app/src-tauri/src/tray.rs:157` `create` — items open, sessions, recording (checked from `hub.recording()`), login (checked from the system, saved to the setting at start), quit, two disabled glance lines; `show_menu_on_left_click(false)`; the handlers: `open` → `show`, `sessions` → `show(#sessions)`, `recording` → `toggle_recording` then `set_checked` on the main thread, `login` → `set_launch_at_login` + `set_checked` + `save_launch_at_login`, `quit` → `app.exit(0)`; left click up → `show`.
- `app/src-tauri/src/shell.rs:67` `AppShell::set_tray` — on the main thread: icon, tooltip (two lines), glance texts.
- `app/src-tauri/src/shell.rs:110` `AppShell::recording` / `:121` `launch_at_login` — the tray's items follow the board's settings, on the main thread.
- `app/src-tauri/src/lib.rs:86` single-instance callback → `tray::show`; `:121` `RunEvent::Reopen` (macOS Dock click) → `tray::show`.

#### Tests (SYS)
- `app/src-tauri/src/tray.rs::tests::the_recording_item_never_waits_for_a_busy_hub` — with the hub held by a hung fake `git`, `toggle_recording` returns within 3 s and, once free, recording is on and the callback got `true` (unix only).
- `app/src-tauri/src/tray.rs::tests::the_glance_says_the_state_and_where_only` — the two lines for working, a 3-option question (2h05m), and an approval with no project or turn.
- `app/src-tauri/src/lib.rs::tests::every_state_has_a_tray_icon` — each of the five icons decodes 44 px wide and each tooltip starts `ccboard · `.
- `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` — `set_tray` and `recording` pass through the wrapper the hub holds.
- **No automated test**: `create` (the menu, its handlers), `show` (window show/eval), `set_launch_at_login`, `save_launch_at_login`, `AppShell::set_tray`/`recording`/`launch_at_login`, the left-click event, the single-instance and Reopen paths. These need a running Tauri app.

#### Shares
- `Shell::set_tray` (`TrayInfo`, `Waiting`) with F-28/F-05 (the hub computes the state).
- Settings keys `recording` (with F-19, F-24, F-51: the settings screen's switch calls `Shell::recording` back through `requests.rs:164`) and `launch_at_login` (with F-51, BRD-2).
- `#sessions` hash with F-50/F-52 (`menu-actions.json` lists it; `menu.rs::tests::every_menu_item_sends_a_hash_the_board_accepts` allows it as the one hash no menu item sends).
- `windows::focused` (F-34): the tray acts on the window focused last.
- `app.exit(0)` → `RunEvent::Exit` (F-34, F-36: saves `windows.open`, stops the server, `diag::close_run`).

#### Not covered
- SPEC 3.7 "Clicking the icon reopens the window": the handler is left-button-up only; Linux delivers tray clicks differently per desktop (TODO line 171 lists the Linux tray as untested) — **verify first**.
- Sequence: two windows, tray's Quit → `app.exit(0)` → `RunEvent::Exit` → `on_screen` saves the visible `wN` labels → next start opens `main` and those. Right by note 10 ("the windows open at quit come back"); `main` comes back even when it was hidden at quit (every start opens it; by design).
- Sequence: tray `Recording` clicked twice fast → two threads each read `!hub.recording()` → both may compute the same `on` → the setting ends where the second thread left it and the tick follows the last callback. Harmless race; untested.
- Sequence: `login` clicked when the autostart plugin fails (sandbox, permissions) → `set_launch_at_login` logs a warn, returns the system's state, the tick shows the truth. Right; untested.
- `glance` with a `since` in the future (clock skew) → `elapsed` clamps at 0 (`:43`). Fine.
- The tray's `Sessions…` on a window that is a different `wN`: `show` uses the focused window, so the sessions screen opens in w2 if w2 was focused last. By note 10; the SPEC text says "the window" (singular) — consistent with DECISIONS.

#### Findings for changes.md
- **Nice to have.** `tray.rs:157-170`: `create` calls `save_launch_at_login` at every start (a `put_settings` on a thread), writing the setting even when nothing changed; fine, but it also means a `config import` of `launch_at_login=true` on a machine where the system says off is overwritten at the next start without a word. Say so in the settings help or skip the write when unchanged.

### F-33 The menu bar: every item does what the key does

<!-- SYS -->

#### Promise
SPEC 3.6 "The menu bar" (ccboard: About, Settings…, Quit; File: Export…, Sessions…, New Window
⌘N, Close Window; Edit system; View: Zoom pane, Pane menu…, Layouts, Catch up, Follow newest,
Theme, Density; Window system; Help: ccboard Help, Keys, Open the board in your browser,
Open data folder, Open debug log, Save debug logs…, Install hook…, Check for updates…),
DECISIONS 2026-12-02 · 9.13 (the debug flag file), 2026-12-09 (Check for updates… opens the
releases page, no updater), 2026-12-10 · note 39 (Save debug logs…), 2026-12-11 · note 36,
review SYS-11 (the tick after a failed write). Code promises the docs do not say: File also has
Search… and Save layout as…; View has Home and Copy board as text; Layouts has Saved layouts…
then the six presets; Help has a check item "Debug log (from the next start)" (docs/help names
it); the menu is built once (saved layouts are not listed by name); the releases URL is
`https://github.com/faburry23/ccboard/releases`.

#### Code (SYS)
- `app/src-tauri/src/menu.rs:22-35` ids — `menu:data-folder`, `menu:debug-log`, `menu:debug-flag`, `menu:save-logs`, `menu:updates`, `menu:new-window`, `menu:open-browser`; `:31` `RELEASES`; `:39` `APP_SIDE` (test only: the nine app-side ids: those seven, `menu:hook` (`hook_menu::ID`) and `menu:todo-tools` (`todo_menu::ID`, issue 9)).
- `app/src-tauri/src/menu.rs:53` `LAYOUTS` — `one two four eight twelve default`.
- `app/src-tauri/src/menu.rs:56` `items` — every hash item as `(submenu, label, hash)`: `#screen/*`, `#menu/save_layout`, `#key/*`, `#menu/load_layout`, `#layout/<preset>`, `#theme/*`, `#density/*`, `#screen/help`, `#screen/help/keys`.
- `app/src-tauri/src/menu.rs:103` `item` / `:111` `refs` — `MenuItem::with_id(app, hash, label)`.
- `app/src-tauri/src/menu.rs:116` `create` — About (version from `ccboard_core::VERSION`), Settings…, Quit; File (+ New Window `CmdOrCtrl+N`, Close Window predefined); Edit (undo…select all); View (+ Layouts, Theme, Density submenus); Window (minimize, maximize, fullscreen); Help (+ browser, data, log, flag check item ticked from the flag file, save, hook item from `hook_menu::item`, Check for updates…); `app.set_menu`; `on_menu_event` → `act`.
- `app/src-tauri/src/menu.rs:236` `act` — `NEW_WINDOW` → `windows::open(app, None)`; `OPEN_BROWSER` → `BrowserUrl` through the opener (warn + notify on error); `DATA_FOLDER` → `open(app dir)`; `DEBUG_LOG` → this run's file, else the logs folder, else a notification; `DEBUG_FLAG` → write/remove `debug-log.on`, `tick_after`, then `ask_restart` or notify; `SAVE_LOGS` → `save_logs`; `menu:hook` → `hook_menu::act`; `UPDATES` → opener on `RELEASES`; any id starting `#` → `tray::show(app, Some(hash))`.
- `app/src-tauri/src/menu.rs:305` `save_logs` — a save dialog (parent: the focused window) suggesting `<bundle>.zip` on macOS; the callback spawns a thread running `save_logs_to` and notifies the result.
- `app/src-tauri/src/menu.rs:339` `save_logs_to` — off macOS `diag::gather(app, to)`; on macOS gathers into `<tmp>/ccboard-save-<pid>-<name>/<name>`, `diag::zip` to `to`, removes the stage.
- `app/src-tauri/src/menu.rs:359` `ask_restart` — "Restart now" → `app.request_restart()`; "Later" → a notification.
- `app/src-tauri/src/menu.rs:390` `tick_after` — the tick to show after a click given whether the write succeeded.
- `app/src-tauri/src/menu.rs:396` `hook_program` / `:407` `hook_command` — `<exe's folder>/ccboard[.exe]` and `hook_setup::command_for` of it (shared with F-08).
- `app/src-tauri/src/menu.rs:412` `notify` / `:424` `open` — a notification titled ccboard; `opener.open_path`.

#### Tests (SYS)
- `app/src-tauri/src/menu.rs::tests::a_failed_debug_log_switch_shows_the_tick_as_it_was` — the four `tick_after` cases.
- `app/src-tauri/src/menu.rs::tests::every_menu_item_sends_a_hash_the_board_accepts` — every hash in `items()` is in `app/src/shell/menu-actions.json` and every listed hash (but `#sessions`) is sent by some item; at least 18 items.
- `app/src-tauri/src/menu.rs::tests::saving_the_debug_logs_leaves_a_folder_of_the_same_name_alone` — `save_logs_to` zips (macOS, listing has `ccboard-debug-x/debug-logs/run.log`, no `._`) or copies (elsewhere), leaving the user's `out/logs/keep.txt` alone.
- `app/src-tauri/src/menu.rs::tests::the_app_side_items_send_no_hash` — the nine `APP_SIDE` ids start with no `#` and are not in `items()`; `menu:hook` and `menu:open-browser` are asserted to be among them (`menu:todo-tools` is the ninth).
- `app/src-tauri/src/menu.rs::tests::the_hook_runs_the_command_next_to_the_app` — `hook_program` joins `ccboard[.exe]` to the exe's folder; a spaced path is quoted; `hook_command()` parses back with `hook_setup::parse`.
- **No automated test**: `create` (the menu tree, keyboard accelerator, About metadata), `act` (every branch), `save_logs` (the dialog), `ask_restart`, `notify`, `open`, `on_menu_event` wiring. The board side's acceptance of the hashes is `app/src/shell/hash.test.ts` (BRD, F-50).

#### Shares
- `app/src/shell/menu-actions.json` with F-50 (the hash grammar `#screen/…`, `#key/<key id>`, `#menu/…`, `#layout/…`, `#theme/…`, `#density/…`) and F-52 (`#sessions`).
- `tray::show` (F-32) delivers every hash through `location.hash` on the focused window (F-34).
- `BrowserUrl` managed state (F-35), `windows::open` (F-34), `hook_menu::{item, act, ID}` (F-08), `ccboard_core::paths::{app_dir, DEBUG_FLAG, current_debug_log}` and `diag::{LOGS, bundle_name, gather, zip}` (F-36; `crates/cli/src/debug.rs` uses the same `diag` functions).
- `tauri-plugin-opener` (open_url/open_path) with F-26/F-35; `tauri-plugin-dialog` with F-25; `tauri-plugin-notification` with F-13.

#### Not covered
- SPEC 3.6 "Every item does what the key does": true for hash items by construction (the board maps `#key/<id>` to its key registry; BRD tests). Items with no key (Settings…, Export…, Sessions… screens) send `#screen/…`. Untested in the app: that a hash arriving on a window whose board is mid-reconnect is honoured (BRD).
- Sequence: `ccboard debug on` in a terminal while the app runs → `menu.rs:198-200` read the flag once at `create` → the Help check item stays unticked until the next start; clicking it then *removes* the flag (`:266` `on = !flag.exists()` → false) while the menu flips to ticked, then `tick_after(false, true)` → `Some(false)` corrects it to unticked. Right in the end, but the user's first click turns the log off. Nice to have: re-read the flag on menu open (no Tauri hook for that) or state it in help.
- Sequence: Save debug logs… cancelled → the callback gets `None` → returns silently. Right.
- Sequence: Save debug logs… on macOS to a path on a volume where `ditto` cannot write → `diag::zip` false → "ditto could not write the zip" notification; the stage is removed. Right; the test covers only the success path.
- `DEBUG_LOG` opens the current run's log *file* with the system's default app for `.log` (Console on macOS). Fine; untested.
- `ask_restart`'s `request_restart` while the server stop takes long → `RunEvent::Exit` path with its 2 s wait (F-34). Untested.
- `UPDATES` and `OPEN_BROWSER` on a machine with no browser → warn (and notify for the browser item only). Inconsistent; nice to have.
- Linux/Windows: the same menu is drawn inside the window (module comment); `CmdOrCtrl+N` becomes Ctrl+N; "Quit ccboard" lives under a "ccboard" submenu there too. Untested by hand (TODO 169-171).

#### Findings for changes.md
- **Nice to have.** `menu.rs:293-297` `UPDATES` failure only logs, while `OPEN_BROWSER` (`:241-247`) logs and notifies. Make both notify.
- **Nice to have.** The flag check item's state is read once at start (`menu.rs:198`); `ccboard debug on/off` from the terminal desynchronises it until restart. Either re-read before acting (treat the click as "set to the opposite of the file now", which it already does) and refresh the tick from the file at each `act`, or document.
- **Nice to have.** SPEC 3.6 does not list "Debug log (from the next start)", "Search…", "Save layout as…", "Home", "Copy board as text" or "Saved layouts…" though the menu has them and docs/help does; update SPEC 3.6 (a doc-only change).

<!-- BRD-2 -->
_BRD-2: The menu bar: every item does what the key does — board half_

#### Promise
SPEC 3.6 "The menu bar" and SPEC 9.1 (the `#fragment` grammar; "Every item does what the key
does"); DECISIONS FLW-4a (`F` is a board key for the menu's sake); help `40-screens.md` "The
menu bar (desktop app)".

#### Code (BRD)
- `app/src/shell/menu-actions.json` — the 26 hashes.
- `app/src/shell/hash.ts:26` `parseHash`; `app/src/shell/Shell.tsx:248` `runHashAction`; `:479–490` the `hashchange` listener and the address clean-up.

#### Tests (BRD)
- `app/src/shell/hash.test.ts` › "every hash the menu bar sends is one the board accepts (PLAN 9.1)", "the grammar: screens, keys, layouts, theme, density; anything else is ignored", "the actions do what their keys do".
- `app/src/shell/Help.test.tsx` › "#screen/help opens it too (the desktop app's Help menu)"; `app/src/shell/PaneMenu.test.tsx` › "the menu bar opens the pane menu at Save layout as… and at Load layout…"; `app/src/shell/Strip.test.tsx` › "h opens Home and again closes it; Escape leaves it; #key/home opens it (note 35)"; `app/src/App.test.tsx` › "#sessions in the address opens the sessions screen (the tray's menu)".
- `app/src/shell/keys34.test.tsx` (issue 34) › "Enter and Space on a button focused with the keyboard are the button's (issue 34)" (not prevented; `z` on it still zooms) and "with a screen open the panes behind it take no key; Escape and the screens' keys still work (issue 34)" (`z`, `j`, `k`, `/`, Ctrl+w change nothing; `?` swaps the screen, Escape closes it) — `Shell.tsx` `keyboardFocused`, `OVER_A_SCREEN`. Not reached: a real browser's `:focus-visible` after a click (jsdom gives every focused button the ring).
- `app/src/shell/keys34.test.tsx` › "a button behind an open screen that still has the keyboard's focus is not pressed (issue 34)" — the strip button focused, Settings open: Space and Enter on it are taken; the screen's own "Esc · close" keeps Enter. Run in the app 2026-12-22 (the built bundle on fixtures): Tab to Home then Enter opens Home; File → Close All then New Window shows `main` again (issue 16, the log says "a hidden window shown again"); a TERM signal quits within a second and the log says "stopped from outside: quitting" (issue 14). Not run there: letter keys (`z`, `j`, Ctrl+w), which the background window control cannot send. The same test covers a button focused by a click (Windows and Linux); that the web view then skips the press was not seen in the app.
- `app/src/shell/keys39.test.tsx` (issue 39) › "behind Home the panes take no key; h, Escape and the screens' keys still work" — on Home `z`, ↓, Enter, `/`, End and Ctrl+w tell the focused leaf nothing and change no zoom, filter or tree; `,` opens Settings over Home and Escape goes back to Home; `h` and Escape leave Home. › "on Home h leaves it even when the focused pane has its own h" — a focused files pane: `files_history` is not sent again, Home closes. › "with a screen open End is the screen's, not the pane's behind it" — End not prevented, no `catch_up`. › "the keys reach the focused pane with nothing over it (the test's own check)". Code: `Shell.tsx` `onKey` (`view` is null on Home; End returns before `catch_up` when `ui.screen != null || ui.home`; on Home only `home` and `OVER_A_SCREEN` act). Since the same issue's later fix the rule is one function, `covered(action, ui)`, which `runHashAction` asks too.
- `app/src/shell/hash39.test.tsx` (issue 39) › "behind a screen the menu bar's keys are silent; the ones that open a screen act" and › "behind Home the menu bar's keys are silent; Home's own and the screens' act" — `#key/…` for Zoom pane, Pane menu…, Catch up, Follow newest, Home and Copy board, as the app's menu bar and tray send them: nothing behind them changes (they zoomed, opened the menu, went Home, copied and told the panes before). › "with nothing over the board the menu bar's keys act (the test's own check)". Not run in the app's menu bar.

#### Shares
- `menu-actions.json` read by `app/src-tauri/src/menu.rs:449` (SYS, F-33's app half): the one list both sides test against.
- Everything F-50 lists.

#### Not covered
- `#key/catch_up`, `#key/copy_board`, `#key/follow_newest` are run through `runHashAction` in `shell/hash39.test.tsx` (issue 39), with nothing over the board and behind a screen or Home.
- A hash arriving while a text field has focus: `onHash` does not check `typing`; right (the menu acts regardless).
- Two hashes in quick succession: the address is cleaned after each; `hashchange` fires once per change. Fine.

#### Findings for changes.md
- None.

### F-34 More than one window (note 10)

<!-- PRO -->
_PRO: More than one window (hub half: `new_window`)_

#### Promise
DECISIONS note 10 (the board never opens a window itself; the shell frame's `new_window {session?}`; other hosts do nothing); PROTOCOL.md `shell` row.
#### Code (PRO)
- `requests.rs:392-395` `shell` `new_window` arm — `shell.new_window(args.session as str)`; answer `pong`.
- `crates/core/src/shell.rs:76` default `Shell::new_window` — nothing (serve/CLI hosts).
#### Tests (PRO)
- `tests/hub.rs::a_new_window_frame_reaches_the_shell_with_its_session` — `{session: "s9"}` and `{}` reach the shell as `[Some("s9"), None]`, no error.
#### Shares
- `Shell::new_window` with F-34's app half (window labels `main`, `w2`…); the `page` id `<window>/<page>` of F-80 names those labels.
#### Not covered
- `session` is passed unvalidated (any string, any length): the app decides what to do with it; not tested, not documented as "unchecked".
- `new_window` from a browser tab client (not the app) → the serve host does nothing and still answers `pong`; the tab cannot tell. Not documented.
#### Findings for changes.md
- None (hand-off: the app's `new_window` must validate `session`).

<!-- SYS -->

#### Promise
SPEC 10 item 2 (File → New Window and the `shell` frame's `new_window` open `w2`, `w3`… the
lowest free label on the same address with `&window=<label>` and, when given, `&session=<id>`;
the menu bar and tray act on the window focused last; closing the last window on screen hides
it to the tray, closing another closes it), DECISIONS 2026-12-10 · owner's note 10 (a closed
window's label and keys come back; the windows open at quit come back at start), SPEC 10 item 5
(window-state, single instance), `docs/plans/phase-4-windows.md` Part A (the board never creates
a window; `inApp()` decides between the `shell` frame and `window.open`). Code promises the
docs do not say: `windows.open` is a setting saved at quit (visible `wN` labels, sorted, `main`
left out); a bad `session` is dropped from the address (letters, digits, `-`, ≤ 64); the quit
waits at most 2 s for the server to stop.

#### Code (SYS)
- `app/src-tauri/src/windows.rs:13` `MAIN` — `main`.
- `app/src-tauri/src/windows.rs:16` `BoardUrl` / `:19` `Focused` — managed state: the base address with the token; the label focused last.
- `app/src-tauri/src/windows.rs:22` `next_label` — `main` when no open window has that label (it was closed while another was on screen: issue 39; sweep 3, finding 3), else the lowest `wN` (N ≥ 2) not among the open labels.
- `app/src-tauri/src/windows.rs:31` `window_url` / `:44` `is_session_id` — `&window=<label>` for every window but `main`, `&session=<id>` only for a well-formed id.
- `app/src-tauri/src/windows.rs:50` `Close` / `:58` `close_action` — `Hide` when no other board window is visible, else `Close`.
- `app/src-tauri/src/windows.rs:67` `is_board` — `main` or `w<digits>`.
- `app/src-tauri/src/windows.rs:75` `build` — `WebviewWindowBuilder::new(label, External(url))`, title ccboard, 1280×800, min 480×320.
- `app/src-tauri/src/windows.rs` `open` — with no session, `to_show` first (a hidden board window, `main` then the lowest `wN`: `show`, `unminimize`, `set_focus`, as `tray::show`; issue 16); else `next_label` over `app.webview_windows()` keys, `build`, `set_focus`; warn on failure. Test: `windows::tests::new_window_shows_a_hidden_window_before_it_makes_one` (the pure `to_show` only; `open` itself needs a running app: the owner's check).
- `app/src-tauri/src/windows.rs:108` `focused` — the `Focused` label if that window exists, else `main`, else any board window.
- `app/src-tauri/src/windows.rs:123` `was_focused` — records a board window's label on `WindowEvent::Focused(true)`.
- `app/src-tauri/src/windows.rs:136` `labels_to_save` / `:147` `on_screen` — the visible `wN` labels, sorted (`windows.open`).
- `app/src-tauri/src/windows.rs:157` `others_visible` — how many other board windows are visible.
- `app/src-tauri/src/lib.rs:26` `board_url` — `http://<addr>/?token=<t>&follow=any&app=1`.
- `app/src-tauri/src/lib.rs:42` `setup` — starts the server with `AppShell`, project = home dir, recording from the setting; manages `BoardUrl`, `BrowserUrl`, `Focused(main)`; builds `main`; rebuilds every `settings::windows_open` label that `is_board` and is not `main` (with `?`: a failure aborts setup); tray, menu, `hook_menu::check_moved`; manages `Server`.
- `app/src-tauri/src/lib.rs:77` `run` — plugins single-instance (→ `tray::show`), window-state, notification, opener, dialog, autostart (LaunchAgent); `on_window_event`: `Focused(true)` → `was_focused`; `CloseRequested` → `others_visible` → `close_action` → `Hide` prevents close and hides; `RunEvent::ExitRequested{code: None}` → `prevent_exit` (the tray stays); `Reopen` → `tray::show`; `Exit` → `on_screen`, a thread doing `hub.put_settings(windows.open)` then `running.stop()`, waited at most 2 s, then `diag::close_run`.
- `app/src-tauri/src/shell.rs:145` `AppShell::new_window` — on the main thread `windows::open(app, session)`. **Unreachable from the hub** (see Findings).
- `app/src-tauri/capabilities/default.json:5` — `"windows": ["main", "w*"]`, `core:default`.
- `crates/core/src/store/settings.rs:47` `windows_open` (STO) — reads `windows.open` as a list of strings.

#### Tests (SYS)
- `app/src-tauri/src/windows.rs::tests::the_next_window_takes_the_lowest_free_label` — `w2` after main; `w2` when `w3` is open; `w4` after `w2,w3`; `page-p1` ignored; `main` for `["w2"]`, for `["w2", "page-p1", "w3"]` and for no window at all (issue 39; "w3" for `["w2"]` before). The function only: the app was not started.
- `app/src-tauri/src/windows.rs::tests::a_window_s_address_names_its_label_and_session` — `main` keeps the base; `w2` adds `&window=w2`; `w3` with an id adds `&session=`; `x&token=y` is dropped.
- `app/src-tauri/src/windows.rs::tests::the_last_window_on_screen_hides_the_others_close` — `close_action(0)` Hide, `(1)` Close.
- `app/src-tauri/src/windows.rs::tests::the_windows_kept_at_quit_are_the_visible_ones_but_main` — `[main, w3, w2, w4 hidden]` → `[w2, w3]`; `page-p1` is not saved.
- `app/src-tauri/src/windows.rs::tests::board_windows_are_main_and_w_numbers` — `main, w2, w10` yes; `page-p1, w, wx, settings` no.
- `app/src-tauri/src/lib.rs::tests::the_window_opens_the_server_page_with_a_fresh_token` — 64 hex chars, two tokens differ, `board_url` ends `&follow=any&app=1`.
- `app/src/transport/live.test.ts` (BRD) strips `session=` and keeps `window=w2` — the board's half.
- **No automated test**: `build`, `open`, `focused`, `was_focused`, `on_screen`, `others_visible`, `setup` (incl. restoring `windows.open`), the `CloseRequested`/`Focused` handlers, `ExitRequested`/`Reopen`/`Exit` handling, the 2 s stop wait, `AppShell::new_window`, the window-state plugin's restore by label, the single-instance callback, the capability glob.

#### Shares
- Window labels `main`, `wN` with F-80 (`page-<window>/<id>` webviews; `shell.rs:208` `split_page_id` and core `requests.rs:423` both validate `main|w<digits>`), F-32/F-33 (`focused`), F-13 (`board_in_front` checks `is_board`).
- URL params `window`, `session`, `follow=any`, `app=1`, `token` with F-40/F-42 (`lib/window.ts` `windowLabel()` and `scoped(key)` per the plan; `inApp()` at `app/src/transport/live.ts:59`).
- Setting `windows.open` with F-24 (saved through `Hub::put_settings`; **it travels in `ccboard config export`**: `crates/core/src/store/config.rs:19` `kept` filters only `pane:`, `ack:` and `games.*.best`).
- Per-window board keys `last:<label>`, `follow.pin:<label>`, `follow.last:<label>` (BRD, F-42/F-45): a closed label's keys come back because the label does.
- `Shell::new_window` (core `shell.rs:76`) with F-28 (`requests.rs:392-395`) and F-42 (`Strip.tsx:213`, the new-session question's "New window" answer).
- `Server` state and `Running::stop` with F-30; `diag::close_run` with F-36.
- `tauri-plugin-window-state` writes `.window-state.json` (SECURITY lists it).

#### Not covered
- Sequence (the lead finding): the board answers the new-session question with "New window" in the app → `Strip.tsx:213` sends `{"type":"shell","action":"new_window","args":{"session":id}}` → `requests.rs:392` calls `self.cfg.shell.new_window(…)` → `cfg.shell` is the `WebhookShell` from `lib.rs:145` → `webhook.rs:89` forwards `new_window` to the host's (changes.md A1; before, the trait's empty default ran and no window opened, while File → New Window worked because `menu.rs` calls `windows::open` directly). Right; under a test as far as the wrapper (`every_shell_method_reaches_the_host`), not the window.
- Sequence: quit while the hub's lock is held (a git listing hangs) → `lib.rs:143` `recv_timeout(2 s)` returns → the process exits → `windows.open` is not saved and `running.stop()` never completes, so `Running::shutdown`'s `server.json` removal never runs → `server.json` stays → `ccboard audit` says "in use now" until the pid is reused (pid check saves it mostly). Acceptable for a hang; note it.
- Sequence: `windows.open` holds a label that is malformed → `is_board` filters it. Holds a duplicate (`["w2","w2"]`) → opened once; a window that cannot be built is a warning, never a start that fails (`lib.rs:67-79`, changes.md B13). Only reachable by editing the database: `windows.open` stays out of a config file (`store/config.rs::tests::a_machines_own_settings_stay_out_of_the_file`). The restore loop itself has no test.
- Sequence: a label collision after restore: `w2` restored, then New Window → `next_label` sees `w2` open → `w3`. Right. A window closed (not hidden) frees its label; a hidden one keeps it (hidden windows are still in `webview_windows()`), and since issue 16 New Window with no session shows a hidden window again (`main` first, then the lowest `wN`) before it makes one: `windows::tests::new_window_shows_a_hidden_window_before_it_makes_one` (the choosing; the showing needs the app).
- Sequence: `w2` was the last visible when closed → it hides; the user shows `main` from the tray (`focused` = w2, still there → shows **w2**, not main). Then closes w2 again → `others_visible` (main hidden) = 0 → hides. Fine, but `main` can only come back through the Dock/Reopen or another window's focus. Then quit → `on_screen` saves nothing → next start opens `main` alone: w2's layout keys survive under `last:w2` but the window does not. Note 10 says "the windows open at quit come back" — a hidden window is not open, so this reads as intended; say so in help.
- Sequence: close `main` while `w2` is hidden → `others_visible` counts visible only → 0 → `main` hides. Right (the last *on screen*).
- Sequence: `new_window` with a `session` from a browser tab (not `inApp`) → the board does `window.open` on its own address → that tab has `window=` absent → the board treats it as `main`'s keys (hand-off to BRD below).
- Sequence: `WindowEvent::Focused(true)` for a `page-…` child webview's window: the event is per window, and page webviews are children of a board window, so the label is the board's. Right; untested.
- `setup` uses the home folder as the project (`lib.rs:44-47`): `project: null` subscriptions mean the home folder; the app always sends `follow=any`. Right; undocumented in SPEC 10.
- The capability glob `w*` grants `core:default` to board windows; whether any IPC is reachable at all from an `http://127.0.0.1` origin (remote URL) is a Tauri rule — **verify first**; the board uses none by design.
- `main` is built before the saved windows, so the window-state plugin restores `main`'s geometry first; a saved `wN` whose monitor is gone falls to the plugin's default. Untested.

#### Findings for changes.md
- Fixed (changes.md A1, 2026-12-11): `crates/serve/src/webhook.rs:70` `impl Shell for WebhookShell` forwards `new_window` (`:89`) and `open_path` (`:92`) too, so the board's "New window" answer and Edit rules… reach `AppShell` through the hub. `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` lists ten names and its `Recording` shell implements all of them.
- Fixed (changes.md B13): the restore opens each saved label once, and a window that cannot be built is a warning, never a start that fails (`lib.rs:67-79`); `windows.open` is out of `config::kept`, window state being this machine's (`crates/core/src/store/config.rs::tests::a_machines_own_settings_stay_out_of_the_file`).
- **Nice to have.** `lib.rs:143` the 2 s quit wait leaves `server.json` and the `windows.open` save behind when the hub is stuck; log a warn line when the wait runs out so the debug log says why the next `audit` is wrong.

<!-- BRD-1 -->
_BRD-1: More than one window (note 10) — board half_

#### Promise
`docs/DECISIONS.md:799` (note 10): labels `main`, `w2`, `w3`…; every window but `main` keeps its layout and follow keys under suffixed names; the board never opens a window itself; `lib/window.ts:1-3`. `transport/live.ts:47-48`: the `session` address parameter is taken out so a reload goes where the user went since. `main.tsx:27`: the page webviews closed at open are this window's only (`<label>/all`).
#### Code (BRD)
- `lib/window.ts:6` `windowLabel(loc)` — `?window=` or `main`.
- `lib/window.ts:11` `scoped(key, loc)` — `key` for main, `key:<label>` for another window.
- `transport/live.ts:49` `takeSession(loc)` — reads and removes `?session=`.
- `main.tsx:43` — `useUi.setState({ layoutWait: true, startSession: takeSession() })`.
- `main.tsx:21-30` — the `then` frames: in the app, `shell page close_all` with `id: "<label>/all"`.
- `store/ui.ts:47` `UiState.startSession` — the session the window was opened on; taken once by the Strip.
#### Tests (BRD)
- `lib/window.test.ts` › "the window's label comes from the address; main when it has none (note 10)" — `main` without `window=`, `w2` with it.
- `lib/window.test.ts` › "main keeps the plain key; another window suffixes its label" — `follow.pin` stays, `last` → `last:w3`.
- `transport/live.test.ts` › "takeSession reads the window's first session and takes it out of the address (note 10)" — `s9` read once, the address keeps `follow` and `window`, a second call gives null.
- `App.test.tsx` › "a second window reads and saves its own layout, last:w2 (note 10)" — `layout_get` and `layout_put` name `last:w2`; a `layout` frame named `last` is not applied in `w2`.
- `following.test.tsx` › "a window opened on a session subscribes it first, once (note 10)" — `startSession: "A"` wins over the pin `B`; `startSession` is cleared.
- `following.test.tsx` › "a window's first session that no longer runs gives way to the pin (note 10)" — `startSession: "gone"` gives way to `follow.pin`.
#### Shares
- URL parameters `window`, `session`, `app`, `follow`, `token`, `pane` with F-30 (the server builds the address), F-32/F-33 (the tray and menu open windows), F-40 (`takeToken`).
- settings keys `last`, `follow.pin`, `follow.last` through `scoped()` with F-24 and F-42 (`Strip.tsx:81,104,130`).
- `useUi.startSession` with F-42 (the strip's first subscribe, `Strip.tsx:444-445`).
- the `shell page` ClientFrame (`id: "<label>/all"`) with F-80 (the web page pane's webviews).
#### Not covered
- `windowLabel` with `?window=` empty (`|| "main"` → main) and a label like `window=main` on a non-main window: untested, harmless.
- `takeSession` and `takeToken` both call `window.history.replaceState` (`live.ts:54`, `ws.ts:22`); the order in `main.tsx` is token first (`:15`) then session (`:43`); each re-reads `window.location`, so both are removed. No test runs them together.
#### Findings for changes.md
- None in these files. (The "New window from a browser tab depends on session storage" item is already `docs/plans/changes.md` item 2.)

<!-- BRD-2 -->
_BRD-2: More than one window (note 10) — board half_

#### Promise
SPEC 12 (`follow.pin:<label>`, `follow.last:<label>`, layout `last:<label>`); SPEC 3.2 ("New
window: a window of its own on that session"); help `40-screens.md` "The menu bar" (New Window
⌘N: its own layout and pinned session).

#### Code (BRD)
- `app/src/lib/window.ts:6` `windowLabel`, `:11` `scoped(key)` (BRD-1; read).
- `app/src/shell/Strip.tsx:109–113` `pinOf`/`lastOf` via `scoped`; `:130–131` `savePin`; `:146` `save(scoped(LAST_KEY))`; `:444–459` `startSession` taken once and followed first; `:211–219` `answerNew("window")`.
- `app/src/shell/Shell.tsx:349`, `:390`, `:426` — `scoped("last")` for the layout.
- `app/src/main.tsx:43` — `startSession: takeSession()` (read for context).

#### Tests (BRD)
- `app/src/shell/Strip.test.tsx` › "a second window keeps its own pin and last session, follow.pin:w2 (note 10)", "at start a second window restores its own pin, not main's (note 10)", "New window, in the app: the server is asked for a window on that session; this one stays (note 10)", "New window, in a browser tab: a tab on the board's own address, on that session (note 10)".
- `app/src/following.test.tsx` › "a window opened on a session subscribes it first, once (note 10)", "a window's first session that no longer runs gives way to the pin (note 10)".
- `app/src/App.test.tsx` › "a second window reads and saves its own layout, last:w2 (note 10)" — `layout_get last:w2`; main's `last` frame ignored; `layout_put last:w2`.

#### Shares
- Settings keys `follow.pin:<label>`, `follow.last:<label>`, layout `last:<label>` with F-24; `windows.open` is SYS's (F-34 app half).
- The address parameters `window`, `session`, `app`, `follow`, `token` with F-40 (`transport/live.ts`, `ws.ts`) and SYS (the app opens the window with them).
- UI field `startSession`.

#### Not covered
- A second window's `follow.return_seconds`/`follow.return` are **not** scoped (`Strip.tsx:96–98` read the plain keys): all windows share the return settings while each has its own pin. Not in SPEC 12 either way; not tested.
- A browser tab's "New window" drops the opener's `?window=` (`Strip.tsx:219-221`, changes.md B13), so the new tab is `main` like every browser tab, and browser tabs share `follow.pin` and `last` with the app's `main` window (issue 16's lead). Not tested.

#### Findings for changes.md
- The opened tab inherits the opener's `window` label (`Strip.tsx:215–217`). Severity: nice to have (delete `window` from the URL, or mint a label; the app path is unaffected).

### F-35 Open the board in your browser (note 36)

<!-- SYS -->

#### Promise
SPEC 3.6 Help: "Open the board in your browser (owner's note 36: the server's address with its
token, without `app=1`)"; DECISIONS 2026-12-11 · owner's note 36 (`browser_url`, not
`board_url`: with `app=1` the tab would send links, saved files and Web page panes to the app).
docs/help/40-screens.md line 118 describes it. Code promises the docs do not say: the tab also
gets `follow=any` and no `window=` label.

#### Code (SYS)
- `app/src-tauri/src/lib.rs:32` `browser_url` — `http://<addr>/?token=<t>&follow=any`.
- `app/src-tauri/src/lib.rs:37` `BrowserUrl` — managed state, set at `lib.rs:58`.
- `app/src-tauri/src/menu.rs:35` `OPEN_BROWSER` / `:188-194` the item / `:240-248` `act` — `opener.open_url(BrowserUrl)`; on error a warn and a notification "the browser did not open".

#### Tests (SYS)
- `app/src-tauri/src/lib.rs::tests::the_browser_opens_the_same_board_as_a_tab_not_the_app` — `browser_url` is exactly `http://127.0.0.1:51234/?token=abc&follow=any`.
- `app/src-tauri/src/menu.rs::tests::the_app_side_items_send_no_hash` — `menu:open-browser` is app-side.
- **No automated test**: the `act` branch (opener call, the failure notification).

#### Shares
- `token` and `follow=any` query params with F-30/F-40/F-42; the absence of `app=1` with `inApp()` (`app/src/transport/live.ts:59`) which switches F-25 (save vs download), F-26 (shell open_url vs the browser), F-80 (webview vs iframe) and F-34 (`shell new_window` vs `window.open`).
- `tauri-plugin-opener` with F-26/F-33.

#### Not covered
- Sequence: the tab opens → its URL with the token is handed to the system browser (`open_url`) → the OS and browser may keep the full URL in history/`open` logs before the board strips it (BRD moves it to `sessionStorage`). SPEC accepts the token in the URL for the app's own window; for a browser tab it also lands in the browser's history. Not tested; worth a line in help ("the address contains your token; do not share it").
- The tab has no `window=` label → the board scopes its layout and follow keys as `main` (per phase-4-windows.md item 2) → the tab and the app's main window share `last` and the unsuffixed follow keys and fight over them. Hand-off to BRD/F-42.
- The tab reconnects after the app restarts? The port and token change at every start (DECISIONS FLW-4a), so the tab's token is stale → close 4403 → the board stops reconnecting (DECISIONS 3.2). Right; the help should say to use the item again.

#### Findings for changes.md
- **Nice to have.** Help text: the address carries the token and stops working after the app restarts (new port, new token); open the item again.

<!-- BRD-2 -->

Nothing in BRD-2: the item is `#`-less (it opens the system browser from the app); see F-35 under
SYS. The board's only touch point is that the opened page has no `app=1`, so `inApp()` is false
and saves download instead of asking the server (`Screens.tsx:338–341`, `:1312–1320`).

### F-36 Debug log and diagnostics: the flag, one file per run, heartbeat, Save debug logs…

<!-- STO -->
#### Promise
DECISIONS 2026-11-30 review B.1 (a `tracing` subscriber, debug level, never the hook, never a
frame's content or a webhook URL past its host), 2026-12-02 · 9.13 (the switch is a flag file),
2026-12-09 · note 20 (three lines: header with the build's commit and the machine, one mark per
process under `debug-runs/`; one file per run under `debug-logs/`, `commands.log` for short
commands cut to 1 MB, retention 7 days then 50 MB at each start, never the current run, both in
Settings; `ccboard debug send` zips with `ditto`; heartbeat once a minute: clients, followed
sessions, own memory, per session log size / bytes behind / events held), note 37 (`--norsrc`),
2026-12-10 · note 39 (Help → Save debug logs… gathers in a temp folder of the app's own, zips on
macOS, a folder elsewhere); SECURITY.md rows for `debug-log.on`, `debug-runs/<pid>.json`,
`debug-logs/…`, `~/Desktop/ccboard-debug-<time>.zip`.
#### Code (STO)
- `crates/core/src/diag.rs:14` `RUNS` = `debug-runs`; `18-29` `struct Unfinished {pid, started, version, commit, command}`; `31` `mark(app, pid)`.
- `crates/core/src/diag.rs:37` `marks(command)` — only the app (empty command) and `serve …` leave a mark.
- `crates/core/src/diag.rs:44` `open_run(app, commit, command)` — read every mark; unparsable → removed; a mark whose pid is not this process and not alive → `Unfinished` and removed; then write this run's mark when `marks()`.
- `crates/core/src/diag.rs:82-95` `LOGS` = `debug-logs`, `COMMANDS_LOG`, `COMMANDS_MAX` 1 000 000, `KEEP_DAYS` = `debug.keep_days`, `KEEP_MB` = `debug.keep_mb`, defaults 7 and 50.
- `crates/core/src/diag.rs:99` `log_path(app, command, now)` — `<app>/debug-logs/<iso with ':'→'-'>-<pid>.log`, or `commands.log`.
- `crates/core/src/diag.rs:114-121` `struct LogFile {name, mtime, bytes}`; `126` `prune(files, now, days, max_bytes, current)` — pure: oldest first, delete when older than `days` or while `total > max_bytes`, never `current` nor `commands.log`.
- `crates/core/src/diag.rs:144` `retention(app)` — the two settings from the DB (`> 0`, else defaults).
- `crates/core/src/diag.rs:163` `prune_logs(app, current)` — list files, `prune`, remove; cut `commands.log` to its last `COMMANDS_MAX` bytes.
- `crates/core/src/diag.rs:197` `close_run(app)` — remove this process's mark.
- `crates/core/src/diag.rs:203` `bundle_name(now)` — `ccboard-debug-<iso 19 chars, ':'→'-'>`.
- `crates/core/src/diag.rs:215` `gather(app, out)` — copy the files of `debug-logs/` and `debug-runs/` and an old `debug.log`; nothing else (`copy_files`, 227, non-recursive).
- `crates/core/src/diag.rs:245` `zip(folder, zip)` — macOS only: `ditto -c -k --norsrc --keepParent`.
- `crates/core/src/diag.rs:256` `machine()` — os, arch, cpu brand, cores, memory_gb via `sysinfo`.
- `crates/core/src/diag.rs:282` `log_panics()` — a panic hook logging the panic and a forced backtrace at error level, then the previous hook.
- (ADP/SYS-owned but the feature's spine) `crates/core/src/paths.rs:85` `DEBUG_LOG`, `89` `DEBUG_FLAG` = `debug-log.on`, `94` `debug_wanted` (`CCBOARD_DEBUG=1` or the flag), `111` `debug_log(app, commit)` — installs the subscriber on `log_path`, `prune_logs`, header lines (version, commit, pid, command, machine), the `open_run` warnings, `log_panics`.
#### Tests (STO)
- `crates/core/src/diag.rs::tests::gathering_copies_the_debug_logs_and_marks_and_nothing_else` — the bundle name for a fixed time; only `debug-logs/*`, `debug-runs/*`, `debug.log` are copied (not the archive, not the DB).
- `crates/core/src/diag.rs::tests::a_run_that_never_quit_is_reported_once_and_a_clean_one_never` — a dead pid's mark is reported once and removed; this run's mark exists; a second `open_run` reports nothing; `close_run` removes it.
- issue 14: `diag.rs::tests::a_run_s_last_sign_of_life_is_its_log_s_last_whole_line` (`last_seen`: no log, an empty one, a backtrace after the last timed line, a long log read from its end, the newer of two files of one pid) and the test above (`Unfinished.last_seen`); `crates/serve/tests/stop_signals.rs::a_stop_signal_is_caught_and_named` (HUP, TERM, INT sent to the test's own process: `StopSignals::watch` then `wait`). Not reached: `app/src-tauri/src/lib.rs` `setup`'s thread (the log line, `exit(0)`, the 5 s fallback) needs a running app: the owner's Ports test.
- `crates/core/src/diag.rs::tests::the_retention_keeps_a_week_then_a_size_never_the_current_run` — age first, then size oldest first, the current run never, `commands.log` never.
- `crates/core/src/diag.rs::tests::a_run_has_its_own_file_and_a_short_command_shares_one` — `1970-01-01T00-00-00-<pid>.log` vs `commands.log`.
- `crates/core/src/diag.rs::tests::only_the_app_and_serve_leave_a_mark` — `marks("")`, `marks("serve --port 0")` true; `status`/`sessions` false and no mark written.
- `crates/core/src/diag.rs::tests::the_machine_is_described_without_anything_of_the_user` — the five keys; cores > 0; no value contains `$HOME`.
#### Shares
- Settings keys `debug.keep_days`, `debug.keep_mb` with F-24 (store) and F-51 (`Screens.tsx:80-81, 807-811`).
- `paths::debug_log` is called first thing by `crates/cli/src/main.rs:152-153` (never for `hook`) and the app; `diag::close_run` at a clean quit (`main.rs:171`, `app/src-tauri/src/lib.rs:147`).
- The heartbeat is the hub's (`hub.rs:80-108` `Beat`, `1506-1525` `heartbeat`, `HEARTBEAT_EVERY` 60 s, only when `tracing::enabled!(DEBUG)`); the header's settings line is `hub.rs:53-79` `log_settings` (F-24 keys, yes/no only).
- `ccboard debug on|off|send` (`crates/cli/src/debug.rs:22-64`, F-39): the flag file, `gather` into `~/Desktop/<bundle_name>`, `zip`, remove the folder.
- Help → Debug log / Open debug log / Save debug logs… (`app/src-tauri/src/menu.rs:250-350`, F-33): `paths::current_debug_log`, the flag toggle with an ask-restart (note 21), `save_logs_to` staging under `temp_dir()/ccboard-save-<pid>-<name>` then `zip` to the chosen path.
- `iso` (F-22) names the files; `follow::status::pid_alive` (F-05) decides "gone"; `sysinfo` (F-31) describes the machine.
- `footprint.rs:99-116, 237-260` rows describe all of it (F-37).
- CLI tests `crates/cli/tests/cli.rs::debug_on_off_and_send_work_without_the_app`, `::debug_send_zips_no_macos_dot_underscore_files`, `::the_debug_log_is_written_only_when_asked` (SYS).
#### Not covered
- `prune_logs` and `retention()` end to end (files really removed; settings really read): only the pure `prune` is tested. `retention` with `debug.keep_days` = 0 → the default 7 (a user cannot say "delete at once"). Untested.
- `log_panics` (a panic reaches the log) — untested; `zip` — only via the CLI test on macOS.
- `open_run` with a mark whose pid was *reused* after a reboot by an unrelated live process: never reported, never removed until that pid dies. Edge.
- `open_run` when `debug-runs/` cannot be created: `create_dir_all` ignored, `read_dir` fails → empty, `fs::write` of the mark fails silently. Edge.
- `prune` with `days` 0 or negative → everything but the current run goes (callers filter `> 0`). `max_bytes` 0 → likewise (filtered). Covered indirectly by the `0.5, 0` assertion for `commands.log`.
- `prune_logs`'s `commands.log` cut lands at a raw byte offset (mid-line, possibly mid-UTF-8); `read` of a 1 MB+ file into memory each start. Trivial.
- Two processes starting in the same second with the same pid is impossible; two `serve` runs share nothing (per-pid names). A `log_path` for `serve` when `now` is before 1970 → negative `iso`? `iso` uses `div_euclid`, fine.
- `gather` when `out` already exists (a second save with the same name in the same second): `create_dir_all` succeeds, files are overwritten — right.
- `bundle_name` collides across seconds only; `save_logs_to` on macOS removes its staging folder even on failure — right.
#### Findings for changes.md
- **`diag::retention` opens the database read-write before the debug log is installed** (`paths.rs:135` → `diag.rs:163-165` → `db::open`, with migrations under `BEGIN IMMEDIATE` and a 5 s busy wait) on every start of every command while the flag is on — a short command (`status`) can stall up to 5 s behind a busy app, and the open happens *before* anything is logged. Nice to have (read-only open, or read the two keys after the subscriber is up).
- `prune_logs` cuts `commands.log` mid-line (`diag.rs:190`). Trivial.
- The heartbeat counts `events` as `f.history().count()` (`hub.rs:1539`) — fine; noting that a heartbeat is written only when the subscriber level is DEBUG, which `debug_log` always sets — so "only while the log is on" holds.

<!-- SYS -->
_SYS: Debug log and diagnostics: the flag, one file per run, heartbeat, Save debug logs… (app half)_

#### Promise
DECISIONS 2026-12-02 · 9.13 (the switch is a flag file `debug-log.on` because the log starts
before the database opens and the command shares the folder), 2026-12-09 · owner's note 21
(Restart now = Tauri's `request_restart`: the normal quit then a fresh start), 2026-12-10 ·
owner's note 39 (Save debug logs… saves what `debug send` gathers; a zip on macOS made in a
folder of the app's own under the temp folder; a folder elsewhere), SECURITY rows for
`debug-logs/`, `debug-runs/<pid>.json`, `debug-log.on`, `~/Desktop/ccboard-debug-<time>.zip`
"or where you choose". Code promises the docs do not say: the app logs the webview version at
start; a clean quit calls `diag::close_run`; the CLI's `hook` never opens the log.

#### Code (SYS)
- `app/src-tauri/src/lib.rs:78-83` `run` — `paths::debug_log(app_dir, CCBOARD_COMMIT)`; logs `tauri::webview_version()`.
- `app/src-tauri/src/lib.rs:147` `RunEvent::Exit` → `diag::close_run(app_dir)`.
- `app/src-tauri/build.rs:5-15` — `CCBOARD_COMMIT` from `git rev-parse --short HEAD` ("unknown" without a repo), rerun on `.git/HEAD`, refs, packed-refs.
- `app/src-tauri/src/menu.rs:264-290` `act` `DEBUG_FLAG` — toggles the file, fixes the tick (`tick_after`), `ask_restart` when turned on.
- `app/src-tauri/src/menu.rs:250-263` `act` `DEBUG_LOG` — opens `paths::current_debug_log()` or the `diag::LOGS` folder, else notifies how to turn it on.
- `app/src-tauri/src/menu.rs:305` `save_logs` / `:339` `save_logs_to` / `:359` `ask_restart` / `:384` `RESTART_ASK` — see F-33.
- `app/src-tauri/src/shell.rs:163-178` — `page op asked/done` debug lines with `waited_ms`/`took_ms` (review B.15c), the op name only.
- `crates/cli/src/debug.rs:22` `run` — `debug on` writes `debug-log.on` (`"on\n"`); `off` removes it; `send` → `gather(app, desktop())`.
- `crates/cli/src/debug.rs:46` `desktop` — `$HOME/Desktop` if a dir, else `.`.
- `crates/cli/src/debug.rs:55` `gather` — `diag::gather` into `<into>/<bundle_name>`, `diag::zip` → removes the folder and returns the zip, else the folder.
- `crates/cli/src/main.rs:151-153` — `debug_log` for every command but `hook`; `:170-172` `close_run` after a clean end.
- `crates/cli/build.rs:5-16` — the same `CCBOARD_COMMIT` for the command.

#### Tests (SYS)
- `crates/cli/tests/cli.rs::debug_on_off_and_send_work_without_the_app` — `debug on` creates the flag; a `status` run then `debug send` leaves one `ccboard-debug-*` on the Desktop named in stdout; `debug off` removes the flag.
- `crates/cli/tests/cli.rs::debug_send_zips_no_macos_dot_underscore_files` — (macOS) a log with an xattr zips without `._` entries and with `debug-logs/commands.log`.
- `crates/cli/tests/cli.rs::the_debug_log_is_written_only_when_asked` — nothing without `CCBOARD_DEBUG=1`; with it `commands.log` has `debug log started`, `commit=`, `machine`, `cores=`, `arch=`; no run mark after a clean end; appended, not replaced; the hook writes nothing; the flag file turns it on; removing it turns it off.
- `app/src-tauri/src/menu.rs::tests::a_failed_debug_log_switch_shows_the_tick_as_it_was` — see F-33.
- `app/src-tauri/src/menu.rs::tests::saving_the_debug_logs_leaves_a_folder_of_the_same_name_alone` — see F-33.
- **No automated test**: the app's `run` header (webview version), `RunEvent::Exit` → `close_run`, the `DEBUG_FLAG`/`DEBUG_LOG` menu branches, `ask_restart`/`request_restart`, the dialog in `save_logs`, the `page op` timing lines. `debug send` with no Desktop folder (falls back to `.`) is not tested.

#### Shares
- Flag file `<app dir>/debug-log.on` (`paths::DEBUG_FLAG`) between the app's menu and `ccboard debug on/off`.
- `diag::{gather, zip, bundle_name, close_run, LOGS, RUNS}` and `paths::{debug_log, current_debug_log}` (core, STO F-36 core half) between `menu.rs` and `cli/src/debug.rs`.
- `CCBOARD_COMMIT` build env in both `build.rs` files (the two programs each run `git rev-parse`).
- `RunEvent::Exit` with F-34 (`windows.open`) and F-30 (`Running::stop`).

#### Not covered
- SECURITY's "`~/Desktop/ccboard-debug-<time>.zip` (a folder elsewhere than macOS)": `debug.rs:59` zips wherever `diag::zip` succeeds; `diag::zip` is macOS-only (`ditto`, core `diag.rs:245`), so the promise holds by the core's rule, not the CLI's.
- `debug send` writes to `.` when there is no Desktop: SECURITY says "the Desktop"; untested and undocumented.
- Both `build.rs` files mark rerun on `.git/refs/heads` (a directory): cargo rerun-if-changed on a directory tracks its mtime, which changes when a branch ref file is added or removed, not when an existing branch's commit moves (**verify first**); `.git/HEAD` covers checkouts, `packed-refs` covers packing. A commit on the same branch may leave `CCBOARD_COMMIT` stale until the next rebuild for another reason. Nice to have.
- Sequence: the debug log is on, the app crashes → `close_run` never runs → the next start reports "ended without quitting" (core). Right; the CLI test covers the clean path only.

#### Findings for changes.md
- **Nice to have.** `CCBOARD_COMMIT` can go stale on a same-branch commit (`crates/cli/build.rs:14-16`, `app/src-tauri/build.rs:13-15`): add `rerun-if-changed` on `.git/refs/heads/<current branch>` resolved from HEAD, or accept and note it (the header is for the owner's own testers, who build fresh).
- **Nice to have.** `debug.rs:46-51` falls back to the current folder without saying so; print where it went (it does print the path) and mention the fallback in SECURITY's row.

### F-37 Footprint and measure: what the app touches, the budgets

<!-- STO -->
#### Promise
SPEC 11 (one table in `crates/core/src/footprint.rs`; SECURITY.md generated from it, a test
fails when stale; `ccboard audit` prints the same rows with real paths; "a step that reads or
writes something new adds its row there"); SECURITY.md's three generated tables; MEASURE.md
(budgets and results; `make measure` — SYS-owned, not in STO's files).
#### Code (STO)
- `crates/core/src/footprint.rs:11-35` `enum Act {Read, Write, Delete, Listen, Send}` / `word`.
- `crates/core/src/footprint.rs:39-57` `struct Row {act, path, when, what}` / `row`.
- `crates/core/src/footprint.rs:62-345` `ROWS` — 16 Read, 24 Write, 4 Delete, 2 Listen, 1 Send rows (every path above: logs, sessions pointers, wake, ended, debug files, settings.json, panes, rules.toml, project folder, task outputs, the previous version's folder; writes incl. the sqlite, archive, meta, lock, keep, tasks, diffs, server.json, exports, config/measure files, window state, WebKit cache, LaunchAgent; deletes incl. retention, a session, a pane, own temp/lock files).
- `crates/core/src/footprint.rs:347` `table(act, with_when)` — a Markdown table per act.
- `crates/core/src/footprint.rs:367` `markdown()` — "What it reads" (+ the `CLAUDE_CONFIG_DIR` line), "What it writes" (+ the `<app dir>` paragraph), "What it deletes".
- `crates/core/src/footprint.rs:395` `resolve(path, claude, app)` — backticks off, `~/.claude` and `<app dir>` replaced.
#### Tests (STO)
- `crates/core/tests/footprint.rs::security_md_holds_the_generated_tables` — the text between the markers in `docs/SECURITY.md` equals `markdown()`; `CCBOARD_UPDATE_EXPECTED=1` rewrites it.
- `crates/core/tests/footprint.rs::every_kind_is_there_and_paths_resolve` — every `Act` has a row; `resolve` examples; the once-missing paths (`server.json`, `panes/<id>/`, `rules.toml`, `debug-log.on`, `.settings.json.<pid>.tmp`) are present.
#### Shares
- `ccboard audit` (`crates/cli/src/audit.rs:15-44`, F-39) prints `ROWS` with `resolve` and the live port from `ccboard_serve::running_port`.
- Every feature that touches a path is described here: F-05/F-06/F-08 (logs, pointers, wake, ended, settings.json), F-09 (rules.toml), F-19/F-20/F-26 (archive, meta, lock, keep, tasks, diffs, retention, delete), F-21/F-24 (sqlite), F-25 (exports), F-30 (server.json, listen), F-15 (send), F-36 (debug files), F-56 (panes), F-66 (project folder), F-69 (task output), F-38 (window state, WebKit, LaunchAgent), F-39 (config/measure files, import).
- SECURITY.md's hand-written parts ("What it listens on", "sends", "never happens") are outside the markers and not generated.
#### Not covered
- The table is prose: nothing checks that a row *matches the code* (that is the reviewers' job). Known drifts found: `ccboard.sqlite-wal`/`-shm` are written (WAL mode, `db.rs:91`; `requests.rs:342` even sizes the WAL) but no row names them and the paragraph says "Nothing else is written"; `hostname` is run by the export redaction (`redact.rs:384`); the diffs row says `/`→`_` but the code maps `/`, `\`, `:`; the sqlite row's "when" omits `ccboard config`, `ccboard debug`/the debug-log retention (`diag::retention` opens and may *create* the database), `ccboard clean`, `ccboard reindex`, `ccboard query` (read-only) and `import-ccview`; the `debug-logs/` read row says "while the debug log is on, at start" which matches `prune_logs`.
- `resolve` with a path that contains both placeholders — none does.
- `markdown()`'s row order is `ROWS` order; a reorder changes SECURITY.md (the test would say so).
#### Findings for changes.md
- **SECURITY.md misses the WAL/shm side files and the `hostname` run** (`footprint.rs:177-182`, `redact.rs:384`). Doc completeness for a security page; nice to have (should fix before publishing v1's SECURITY.md).
- The sqlite row's "when" list is incomplete (above). Nice to have.

<!-- SYS -->
_SYS: Footprint and measure: what the app touches, the budgets (cli half)_

#### Promise
SPEC 15 and docs/MEASURE.md (`make measure` = `ccboard measure [--seconds N] [--find]`; `--find`
samples every process whose program name contains `ccboard` and each live Claude Code session's
process once per second; average and peak CPU and RSS; first/last RSS and growth; `--log FILE`
CSV `seconds,pid,program,cpu_percent,rss_bytes`; the eight-hour run), SPEC 11 / SECURITY header
(`ccboard audit` prints the footprint rows with the real paths and the port in use), DECISIONS
review SYS-13, SYS-15, SYS-24. Code promises the docs do not say: `--interval` ≥ 0.1 s,
`--seconds` in (0, 1e9); the first `measure` sample happens after one interval; `audit`
replaces `/` with `\` on Windows and strips backticks.

#### Code (SYS)
- `crates/cli/src/measure.rs:13` `Args` — pids, `--find`, `--seconds` (60, `positive`), `--interval` (1.0, `interval`), `--log`.
- `crates/cli/src/measure.rs:33` `positive` / `:41` `interval` — the validators (SYS-13).
- `crates/cli/src/measure.rs:57` `run` — refresh all processes once; pids from args and `find`; Claude's pids from `<claude dir>/sessions/*.json` (`pid` field); a `Track` per pid; CSV header when the file is new; loop: sleep interval, refresh the watched pids, push cpu/rss, append a CSV line; `print_table`.
- `crates/cli/src/measure.rs:128` `find` — every process (not self) whose `program()` contains `ccboard`, plus Claude's live pids that exist.
- `crates/cli/src/measure.rs:144` `program` — argv[0]'s file name, else the process name.
- `crates/cli/src/measure.rs:153` `claude_pids` — the `pid` of each `sessions/*.json`.
- `crates/cli/src/measure.rs:164` `track` / `:192` `program_column` — the label (first three argv words, argv[0] shortened) and the CSV program (`claude` for a Claude Code process, else the file name).
- `crates/cli/src/measure.rs:207` `print_table` — per process avg/max CPU, avg/max RSS, first/last MB, growth %; `total ccboard` (labels starting `ccboard`) and `total all`; the footer.
- `crates/cli/src/audit.rs:8` `listen` / `:15` `run` — see F-39.
- `Makefile:76-79` `measure` — release build then `target/release/ccboard measure $(MEASURE_ARGS)`.

#### Tests (SYS)
- `crates/cli/tests/cli.rs::measure_samples_a_process` — 0.3 s at 0.1 s on the test's own pid prints `avg CPU%` and `growth`; `--log` writes the header and ≥ 3 lines.
- `crates/cli/tests/cli.rs::measure_refuses_durations_it_cannot_use` — `--seconds -1`, `NaN`, `--interval 0` exit 2 (clap).
- `crates/cli/src/measure.rs::tests::a_claude_code_process_is_named_claude_whatever_runs_it` — `program_column` for a node-run Claude, `ccboard-app`, `node server.js`.
- `crates/cli/tests/cli.rs::audit_lists_the_real_paths` — see F-39.
- **No test**: `--find` (needs real processes and `sessions/*.json`), `claude_pids`, the `total ccboard` row, the "in use now" branch of `audit`.

#### Shares
- `<claude dir>/sessions/<pid>.json` with F-05 (the same files the status reader uses; SECURITY row).
- `server.json` / `running_port` with F-30.
- `footprint::ROWS` with SECURITY.md (generated; `CCBOARD_UPDATE_EXPECTED=1 cargo test -p ccboard-core --test footprint`).
- `sysinfo` (SPEC 4) shared with `ps.rs` and the core's system sample (F-31).

#### Not covered
- SPEC 15 "For the webview helper processes also note Activity Monitor's numbers": `--find` matches program names containing `ccboard`, so WebKit's helper processes (named by the system) are not sampled — MEASURE.md says so. Fine.
- `--find` includes `ccboard measure` runs other than this one and any `ccboard hook` caught mid-run; the table label distinguishes them. Fine.
- A sampled process that exits mid-run is skipped silently (`system.process(pid)` None) and its averages cover only the samples it had; the footer says "N processes" for those with ≥ 1 sample. Fine; untested.
- `avg_f`/`avg_u` divide by `len()`; `print_table` filters empty tracks first, so no NaN. Right.
- `--log` appends to an existing CSV without checking its header. Fine.
- The eight-hour run itself (SPEC 15 "RSS growth under 20 %") has a MEASURE.md procedure but its results are not in MEASURE.md yet (the section "9.7" lists other runs). Owner's work, not code.

#### Findings for changes.md
- **Nice to have.** `measure.rs:71-76`: without `--find`, a pid given by hand that *is* a Claude Code process gets its program's file name (`node`) in the CSV instead of `claude`; compute `claude_pids()` in both cases (cheap: a folder listing).

### F-38 Packaging and CI: the bundle, the sidecar, release.yml, capabilities, Info.plist

<!-- SYS -->

#### Promise
SPEC 15 "Installer size, macOS under 20 MB", README "Opening a downloaded build" (macOS 10.15 or
newer; `.dmg`, `.AppImage`, `.deb`, `.msi`; WebView2 bootstrapper), DECISIONS 2026-12-02 · 9.6b
(sidecar named in `tauri.sidecar.json`, merged by `make build` only), 9.7b (bench.yml on pull
requests to main; docs-only changes start no run), 2026-12-04 · 0.2 (CI green on three OSes;
`tauri-action` v1; `.dmg` arm64 only; signing gated on the secrets), 2026-12-05 · 4.4 (board
built once; `frontendDist` is the placeholder; `.cargo/config.toml` sets
`MACOSX_DEPLOYMENT_TARGET` to `minimumSystemVersion` "(10.13, now written there)"),
2026-12-10 · owner's note 40 (Info.plist usage strings), `.github/dependabot.yml` header
(monthly, grouped minor/patch). TODO line 127: "`tauri-action` v1 inputs checked in
`release.yml`" is still open.

#### Code (SYS)
- `app/src-tauri/tauri.conf.json:3-5` — productName ccboard, version 0.2.0, identifier `com.felipeburry.ccboard`; `:7-9` `beforeDevCommand`/`beforeBuildCommand` `pnpm build`, `frontendDist ../../crates/serve/board`; `:12` `"windows": []` (the app builds its own); `:14` `csp: null`; `:19` `targets: all`; `:21` `minimumSystemVersion 10.15`; `:24` Windows `downloadBootstrapper`; `:26-32` icons.
- `app/src-tauri/tauri.sidecar.json` — `beforeBuildCommand: ""`, `externalBin: ["binaries/ccboard"]`.
- `app/src-tauri/capabilities/default.json` — `windows: ["main", "w*"]`, `core:default`.
- `app/src-tauri/Info.plist:7-12` — `NSDesktopFolderUsageDescription`, `NSDocumentsFolderUsageDescription`, `NSDownloadsFolderUsageDescription`, one sentence each; merged by Tauri.
- `app/src-tauri/Cargo.toml:9-12` — lib `ccboard_app_lib`, `staticlib, cdylib, rlib`; `:24` tauri features `tray-icon, image-png, unstable`; `:25-30` the six plugins; `:31` mimalloc.
- `app/src-tauri/build.rs:16` — `tauri_build::build()` after the commit env.
- `.cargo/config.toml` — `[env] MACOSX_DEPLOYMENT_TARGET = "10.13"`.
- `Makefile:14` `app/dist` — built when missing; `:19` `test` → `scripts/test-summary.mjs`; `:27-41` `lint` (fmt, clippy `-D warnings`, cargo deny bans on the core and licenses on the workspace, the network-crate tree grep, the `std::net` grep, pnpm lints, link check); `:57-62` `build` (board, `cargo build --release -p ccboard`, copy to `binaries/ccboard-<triple>`, `tauri build --bundles app --config src-tauri/tauri.sidecar.json`); `:67-73` `tester` zip; `:78-80` `measure`; `:89-92` `bench` (three ignored suites in release); `:99-101` `clean`.
- `deny.toml:9-10` all-features graph; `:12-19` `[advisories]` (yanked stays a warning; RUSTSEC-2026-0543, chrono unmaintained, ignored: changes.md C8); `:21-38` `[licenses]` (the eleven allowed, each the only license of some crate); `:41` `multiple-versions = allow`; `:44-69` the 24 denied crates (checked with the core as the only root).
- `.github/workflows/ci.yml:7-15` pull_request with path filters (docs and `.md` out, `docs/help/**` in); `:21-23` concurrency cancel; `:30` matrix ubuntu/macos/windows; `:36-55` checkout, stable toolchain with rustfmt+clippy, rust-cache, pnpm 9, node 22 (every action pinned to a commit SHA, its version in a comment); `:57-61` Linux webkit/appindicator/rsvg; `:63-65` cargo-deny; `:67-69` make on Windows; `:71-76` installs; `:78-79` deny bans; `:81-85` deny advisories; `:87-101` the two greps; `:103-107` `make lint`, `make test`.
- `.github/workflows/release.yml:3-5` on tags `v*`; `:13-20` matrix macos-latest dmg, ubuntu-22.04 appimage+deb, windows-latest msi; `:22-34` no cache (neither Rust's nor pnpm's), the actions pinned to commit SHAs; `:49-60` board build, `cargo build --release -p ccboard`, copy as `binaries/ccboard-<triple>[.exe]`; `:68-91` the six-secret presence check (a warning when some are missing); `:93-110` signed `tauri-action@v1` (`projectPath: app`, `tauriScript: pnpm tauri`, `args: --bundles <m> --config src-tauri/tauri.sidecar.json`, `tagName`, `releaseName`, `releaseDraft: true`); `:113-124` the unsigned twin.
- `.github/workflows/bench.yml:7-14` pull_request on adapter/follow/state/watch/replay_speed paths; `:21-32` macos-latest, `CCBOARD_BENCH_SLACK=1.5`, `make bench`.
- `.github/dependabot.yml` — github-actions (one group), cargo (minor+patch group), npm `/app` and `/sdk/pane-sdk` (minor+patch groups; `@types/node` majors ignored), monthly, prefix `Deps`.

#### Tests (SYS)
- `crates/serve/tests/server.rs::health_needs_no_token_and_the_page_is_not_cached` — proves the placeholder is embedded when `app/dist` is absent (the `frontendDist` story).
- `app/src-tauri/src/menu.rs::tests::the_hook_runs_the_command_next_to_the_app` — the sidecar's expected location next to the executable.
- `crates/cli/tests/cli.rs::the_hook_answers_in_under_50_ms` (`#[ignore]`, `make bench`) — the hook's budget with `CCBOARD_BENCH_SLACK`.
- CI itself: `make lint` and `make test` on three OSes per pull request; `cargo deny` + two greps for the core's network rule; `cargo deny check advisories` on the whole workspace, Linux only (RustSec: vulnerable, unmaintained and yanked crates); `make lint` runs `cargo deny check licenses` (a dependency under a license not in `deny.toml` fails).
- **No automated test**: the bundle (never built in CI except on a tag), the Info.plist merge, the capability file, the sidecar's presence in the bundle (SYS-2 was exactly this), the `.dmg`/`.msi` opening steps in README, installer size (SPEC 15), dependabot config, the release workflow's `tauri-action` inputs (TODO 127).

#### Shares
- `tauri.sidecar.json` with F-08 (`hook_program` expects `Contents/MacOS/ccboard`).
- `CCBOARD_BOARD_DIR` (F-30) and `app/dist` ordering (Makefile `:57-58`, release.yml `:48-54`).
- `NETWORK_CRATES` list in `Makefile:5`, `ci.yml:92` and `deny.toml:44-69` (three copies of one rule).
- `minimumSystemVersion` ↔ `.cargo/config.toml` ↔ README ("macOS 10.15 or newer").
- `bench.yml` runs `Makefile:88-91`, which runs the CLI's hook bench (F-39).
- `tauri.conf.json` `version` ↔ workspace `Cargo.toml` version ↔ `ccboard_core::VERSION` (shown in About, `/api/health`); TODO 127 asks for 0.2.0 in all.

#### Not covered
- `tauri-action@v1` input names (`projectPath`, `tauriScript`, `args`, `tagName`, `releaseName`, `releaseDraft`) are unverified against the action's README — TODO 127, **verify first**. A wrong name fails only on the next tag.
- Sequence: a tag is pushed with some but not all six Apple secrets → the check step warns and builds unsigned. Right. With `APPLE_CERTIFICATE` set but invalid → the signed step fails the macOS job (no fallback). Acceptable.
- Sequence: the release's Linux job builds on `ubuntu-22.04` while CI builds on `ubuntu-latest`: a glibc/WebKitGTK difference between the tested and the shipped build. Note.
- `release.yml` restores no cache (2026-12-13): a tag run builds from scratch; the SDK is not built there. Right.
- `ci.yml:9-15` path filters: a change to `.github/workflows/*.yml` alone matches `**` and runs. Right. A change only under `docs/help/` runs (the app bundles it). Right.
- `Makefile:61` `--bundles app` only: the `.dmg` is never built locally (hdiutil issue in the comment); the owner tests the `.dmg` from a tag.
- The Info.plist usage strings cover Desktop, Documents, Downloads only; a project under `~/Library` or on a removable volume asks with no reason string (macOS shows a generic prompt) or needs no prompt. Note 40 says nothing more can be automated.
- `capabilities/default.json`'s `$schema` points at `../gen/schemas/desktop-schema.json` (generated at build); fine.
- Windows: `windows_subsystem = "windows"` in release (`main.rs:2`) means the app has no console; `eprintln!` from `routes.rs:96` goes nowhere. Fine.

#### Findings for changes.md
- **Should fix.** `tauri.conf.json:21` says `10.15`; `.cargo/config.toml` says `MACOSX_DEPLOYMENT_TARGET = "10.13"`; DECISIONS 2026-12-05 · 4.4 recorded both as 10.13. Cargo's `[env]` does not override a variable already set in the environment unless `force = true` (**verify first**), so under `tauri build` Tauri's 10.15 applies while `cargo build -p ccboard` gets 10.13: the C crates (ring, libsqlite3-sys, libmimalloc-sys, objc2) rebuild between the two runs again, which the file exists to prevent, and the sidecar is built for a different minimum than the app. Set the config to `10.15` and append a DECISIONS line.
- **Should fix (open in TODO 127).** Verify `tauri-action@v1`'s inputs before the next tag; the two steps duplicate everything but the env block, so one mistake needs two edits.
- **Nice to have.** Three hand-kept copies of the network-crate list (`Makefile:5`, `ci.yml:92`, `deny.toml:44-69`); `ci.yml:78-101` repeats what `make lint` runs at `:104`. Keep `deny.toml` + the Makefile; let CI call `make lint` only.
- **Nice to have.** The version is in three files (`Cargo.toml`, `tauri.conf.json:4`, `app/package.json`); `About` shows `ccboard_core::VERSION`, `/api/health` too, so the three must move together (a lint could compare them).

### F-39 The command line: status, sessions, grep, stats, history, approvals, clean, query, ps, audit, import-ccview, panes, dump-frames, follow

<!-- SYS -->

#### Promise
README "More" (`ccboard --help` lists every command: status, search, statistics, export,
read-only SQL, cleaning, panes), SPEC 15 (`ccboard measure`), SECURITY rows (`ccboard.sqlite`
brought up to date by the commands that search or list; `ccboard clean` removes a lock nobody
holds; `ccboard export` writes `<file>.redact.txt`; `config export/import` touch only the file
you name; `import-ccview` only when you run it and say yes; `ccboard audit`), help 70-command-line.md and DECISIONS 2026-12-22 issue 39 (`import-ccview` marks the sessions older than the retention's days to keep, and says so before its question), DECISIONS review
SYS-19 (`status` errors exit 6), SYS-7 (`ps --kill` only ccboard processes), SYS-13 (`measure`
refuses bad durations), SYS-15 (`claude` as the CSV program), SYS-16 (the hook writes no
pointer outside its folder), SYS-24 (`audit` = footprint rows), SYS-32 (`panes dev` stops
cleanly), STO-3 (`--lines ≥ 1`), STO-14 (clean never a running session's lock), note 16 (kept
sessions). Code promises the docs do not say: `dump-frames` and `follow` are hidden; exit codes
1 for "nothing found" on `sessions`, `grep`, `stats`, `history`, `approvals`, `ps`,
`import-ccview` (nothing to import), `config import` answered "n"; `status` 0–6.

#### Code (SYS)
- `crates/cli/src/main.rs:30` `Cli` / `:39` `Which` (`--project`, `--any`, `--session`) / `:52` `Command` — the 21 subcommands (`DumpFrames`, `Follow` hidden; `Panes` aliased `pane`).
- `crates/cli/src/main.rs:116` `run` — dispatch, each returning the exit code.
- `crates/cli/src/main.rs:149` `main` — the debug log for every command but `hook`; `status` errors exit 6, others 1; `close_run` after.
- `crates/cli/src/status.rs:33` `target` — `--session` wins, then `--any`, then `--project`, then cwd.
- `crates/cli/src/status.rs:44` `tail` — the last 64 KB through the adapter: the newest pending call's summary and `LogFacts{open_question, open_call, answered}`.
- `crates/cli/src/status.rs:84` `elapsed` / `:97` `line` / `:138` `code` / `:135` `ERROR` — the one-line text per state and the exit code 0–4 (5 no session, 6 error).
- `crates/cli/src/status.rs:148` `run` — `Locator::poll`, `tail`, `StatusReader::read(facts)`; `--json` object with `state, detail, since, doing, inferred, session, path, code`.
- `crates/cli/src/queries.rs:22` `store` — opens the DB and `index::ensure` against the archive (creates `ccboard.sqlite` if missing).
- `crates/cli/src/queries.rs:57` `sessions` — `list_sessions`, `mark_kept` (`.keep` files and `archive.keep_projects`), `~` for home, 8-char ids; exit 1 when empty.
- `crates/cli/src/queries.rs:112` `grep` — `search` with `--project`, `--in` kinds, `--since` days, `-i`, `--limit`; labels `$`, `file`, `you`, `claude`.
- `crates/cli/src/queries.rs:164` `stats` — `day_stats` over `--days` (7), `--all` or `--project` or cwd; `--format json|table`.
- `crates/cli/src/queries.rs:212` `history` — canonical path with `/`, `file_history`.
- `crates/cli/src/queries.rs:239` `approvals` — `settings::suggest` → a count table and a `permissions.allow` JSON snippet.
- `crates/cli/src/queries.rs:271` `at_least_one` / `:279` `ExportArgs` / `:309` `find_log` / `:351` `export` — a path, an archive id prefix (one hit), else the locator; notes and marks from the DB; `render`/`render_redacted`; `-o -` to stdout; `<out>.redact.txt` with `--redact`.
- `crates/cli/src/queries.rs:406` `CleanArgs` / `:418` `clean` — removes locks of archived sessions not held and not live (`remove_free_lock`), `--dry-run`; with `--archive-days`/`--archive-max-mb` opens the DB and runs `clean_archive` with the kept folders.
- `crates/cli/src/queries.rs:471` `reindex` — `index::reindex`.
- `crates/cli/src/queries.rs:480` `QueryArgs` / `:494` `query` — requires an existing DB ("no database yet"), `open_readonly`, `query_readonly` with `--params` and `--limit`; table or `--json`.
- `crates/cli/src/ps.rs:27` `what` — `ccboard-app` → `app`; `ccboard <sub>` → the subcommand; others None.
- `crates/cli/src/ps.rs:43` `find` — every process whose argv[0] file name is ours, with cwd, start time, RSS, sorted by start. `--kill` keeps each listed process's start time: after the 5 s wait only a pid that still names a process started at that time is killed hard (`still_running`), and the ones killed hard are counted as stopped (`stopped`); exit codes as they were (issue 39; sweep 4, finding 11). That sysinfo 0.37.2 replaces a reused pid's entry on a refresh was read in its source for macOS and Linux; its Windows refresh was not seen to do so.
- `crates/cli/src/ps.rs` `tests::a_windows_program_name_is_known_too` — `ccboard.exe`, `CCBOARD.EXE`, `ccboard-app.exe` are ours; `ccboard-helper.exe` is not (issue 37). `crates/core/src/protocol/hub.rs` `tests::an_id_that_could_leave_the_archive_folder_is_refused` — `safe_id` refuses `C:x`, `a:b`, slashes and `..` (issue 37).
- `crates/cli/src/ps.rs:80` `run` — `--kill [pids]`: only ours (others "left alone"), TERM, a fixed 1 s wait, then KILL the rest; the table `PID RUNNING MEM WHAT FOLDER ARGS` else "no ccboard processes" (exit 1).
- `crates/cli/src/audit.rs:8` `listen` / `:15` `run` — the footprint `ROWS` with `resolve(claude, app)`, the listen row replaced by `running_port`'s answer; Windows `\`; the closing two lines.
- `crates/cli/src/import.rs:42` `run` — `<claude dir>/ccview/archive` logs and sizes; nothing to import → exit 1; asks unless `--yes`; copies `<id>.jsonl`, `<id>.meta.json`, the `<id>/` tree (never over an existing file; links in it are skipped, and a session's folder that is itself a link is not copied: issue 39, sweep 4 finding 15), notes and marks, layouts (skipping `<time>-<pid>.json` run state), keys (into `keys` unless set), `index::ensure`.
- `crates/cli/src/import.rs:98` `import_notes` / `:130` `import_layouts` / `:154` `import_keys`.
- `crates/cli/src/import.rs` `retention_days(app)` / `older_than(dir, ids, days, now)` (issue 39; owner, 2026-12-22) — the stored `archive_days`, `ARCHIVE_DAYS` (90) when unset, None when 0 or less; read only from a database that exists. Of the sessions the import brings in (no `<id>.jsonl` in ccboard's archive yet), those `archived()` gives an `updated` more than the days before `now`. `run` prints "N of them are older than D days: they are marked to keep, so the retention leaves them." (singular for one) before the question, also with `--yes`, and writes each one's marker (`set_kept`) with its files.
- `crates/cli/src/panes.rs:12` `Panes` — `install [--yes]`, `list`, `remove <id>`, `dev <folder> [--port] [--no-open]`.
- `crates/cli/src/panes.rs:43` `stamp` / `:64` `dev` — a server with `set_dev_pane(folder)`, prints `<url>&pane=<id>`, opens it with `open`/`xdg-open` unless `--no-open`, a 400 ms polling thread calling `hub.pane_changed(id)` when files change, `ccboard_serve::Stop` (`watch` at `:72`, before the server starts; then its `wait`), then drops the server.
- `crates/cli/src/panes.rs:135` `run` — install asks per permission (`query`, each network origin) when stdin is a terminal, `--yes` accepts all; a non-terminal without `--yes` allows nothing and says so; list; remove.
- `crates/cli/src/frames.rs:17` `frames_of` / `:57` `normalize` / `:76` `run` — a scratch hub, subscribe to the log with `history: all`, tick until git settles, drop `live`, fix the welcome's `pid`/`started`, the session path to its file name, `status.since` to a constant.
- `crates/cli/src/follow.rs:15` `run` — one `Follower` with a `Watch` on the log folder, `sessions/` and the app dir; prints counts per batch; waits 5 s between polls when not replaying; never returns.
- `crates/cli/src/config.rs:28` `run` / `:77` `ask` — F-24's CLI; `export` writes the JSON; `import` plans, prints, asks (exit 1 on no), imports.
- `crates/cli/src/init.rs:29` `run` — F-08's CLI half (see F-08 for the app's).
- `crates/cli/src/hook.rs:30` `run` — the wiring only: reads stdin, dispatches by `hook_event_name`, exits 0 (FOL owns the logic).
- `crates/cli/src/serve.rs` — F-30. `crates/cli/src/measure.rs`, `audit.rs` — F-37. `crates/cli/src/debug.rs` — F-36.

#### Tests (SYS)
- `crates/cli/tests/cli.rs::status_without_a_session` — "– no session" exit 5; `--json` `state: no_session`.
- `crates/cli/tests/cli.rs::status_reads_the_live_file_and_the_end_of_the_log` — busy → `◐ WORKING · $ git push --force origin main` exit 0; `--json` fields; waiting for a permission prompt → `⚠ NEEDS APPROVAL · permission prompt` exit 2.
- `crates/cli/tests/cli.rs::status_any_names_the_running_session_not_an_ended_hooked_one` — `--any` picks the running one; `--session hooked` is `not_running`, not inferred, exit 4.
- `crates/cli/tests/cli.rs::status_is_inferred_without_a_live_file` — `your_turn`, inferred, exit 1.
- `crates/cli/tests/cli.rs::status_says_an_error_with_a_code_of_its_own` — (unix) a deleted cwd → exit 6.
- `crates/cli/tests/cli.rs::serve_stops_cleanly_on_sigterm` — see F-30.
- `crates/cli/tests/cli.rs::panes_dev_stops_cleanly_on_sigterm` — (unix) `panes dev --no-open examples/panes/clock` writes `server.json`, exits 0 on SIGTERM and removes it; its child is held by the same `Reaped` guard (issue 36).
- `crates/cli/tests/cli.rs::measure_refuses_durations_it_cannot_use` — see F-37.
- `crates/cli/tests/cli.rs::the_hook_writes_no_pointer_outside_its_folder`, `::the_hook_is_silent_and_always_exits_zero`, `::the_hook_answers_in_under_50_ms` (ignored), `::notification_and_stop_touch_the_wake_file`, `::a_stop_writes_a_late_pointer_once_and_never_rewrites_it`, `::session_end_writes_its_mark_and_leaves_the_pointer`, `::a_subagent_start_writes_no_pointer`, `::carry_over_prints_the_previous_sessions_open_todos_only_when_asked`, `::without_carry_over_the_hook_copies_the_notes_and_reads_no_log`, `::carry_over_of_a_20_mb_log_is_fast` — the hook as a program (FOL owns the assertions; the wiring `main.rs:130`, `:152` is what they exercise here).
- `crates/cli/tests/cli.rs::init_asks_then_adds_the_hooks_once`, `::init_offers_session_end_to_an_install_without_it`, `::init_updates_a_stale_path_and_adds_carry_over`, `::init_changes_nothing_when_the_settings_cannot_be_read` — `init`'s question, merge, update, and the unreadable-file guard (F-08 CLI half).
- issue 30: `crates/cli/tests/cli.rs::init_keeps_what_was_saved_while_its_question_was_open` (the test waits for the question on the program's output, saves other settings, then answers `y`: both are in the file with the hook) and `::init_refuses_settings_that_are_not_an_object_or_whose_hooks_are_not` (`hook_setup::unmergeable`; the file as it was, a non-zero exit; issue 39 added an event of ours whose hooks are not a list). The app's Install hook… refuses the same shapes: `hook_menu.rs::tests::a_settings_file_whose_hooks_is_not_an_object_is_left_as_it_is` (F-08).
- `crates/cli/tests/cli.rs::sessions_grep_stats_history_reindex` — `sessions` lists two with titles and marks a `.keep`ed one "kept"; `grep pytest` hits, an unknown pattern exits 1; `stats --all --format json` has two rows, `--project /nowhere` exits 1; `history <path>` names turn 1; `reindex` says "indexed 2 archived sessions".
- `crates/cli/tests/cli.rs::export_to_stdout_and_to_a_redacted_file` — `-o -` md and review; `--format html --redact -o out.html` writes the file and `out.html.redact.txt`; an unknown id exits 1.
- `crates/cli/tests/cli.rs::export_finds_the_folders_session` — no SESSION → the cwd's live log.
- `crates/cli/tests/cli.rs::approvals_with_nothing_recorded` — the heading, exit 1.
- `crates/cli/tests/cli.rs::clean_removes_stale_locks_and_old_sessions_only_when_asked` — `--dry-run` counts and keeps the lock; plain removes it; `--archive-days 30` removes 0 recent sessions.
- `crates/cli/tests/cli.rs::audit_lists_the_real_paths` — the sqlite path, `settings.json`, `127.0.0.1`, `server.json`, `panes/<id>/`, `rules.toml`, `debug-log.on`, "Help → Install hook", "tailscale serve", "webhook", the two token-free routes and `Access-Control-Allow-Origin: *`; one line per `ROWS` entry plus two.
- `crates/cli/tests/cli.rs::ps_runs` — either "no ccboard processes" exit 1 or a `PID` table exit 0.
- `crates/cli/tests/cli.rs::ps_kill_stops_only_ccboard_processes` — (unix) `ps --kill <sleep's pid>` leaves it alive and says "not a ccboard process".
- `crates/cli/tests/cli.rs::import_ccview_copies_the_archive_notes_marks_layouts_and_keys` — "n" changes nothing; `--yes` imports 1 session (1 indexed), `grep zebra` finds the note, the originals stay.
- `crates/cli/tests/cli.rs::import_ccview_skips_links_in_a_sessions_folder` *(unix; issue 39)* — a linked folder and a linked file inside a session's folder, and a session whose whole folder is a link: "Imported 2 sessions", the session's own files are copied, none of the three links' targets is, and what a link names stays. Failed before on the linked folder.
- `crates/cli/tests/cli.rs::import_ccview_marks_the_sessions_older_than_the_retention_to_keep` (issue 39) — three sessions: old by its meta, years ahead by its meta, old by its log's time (`set_mtime`) with no meta. Answered "n": the sentence "2 of them are older than 90 days…" comes before the question, "Nothing changed.", no database made. With `--yes`: the sentence again, `.keep` for the two old ones only; `clean_archive` with 90 days at a made-up `now` removes nothing, and removes the first once its marker is taken away. Failed before on its assertions.
- `crates/cli/tests/cli.rs::import_ccview_counts_by_the_retention_setting_and_only_what_it_brings_in` (issue 39) — `archive_days` 0: "Imported 1 sessions", nothing said, no marker; 30: "1 of them is older than 30 days: it is marked to keep, so the retention leaves it", a marker for the session brought in, none for one ccboard's archive already had. Failed before.
- `crates/cli/src/import.rs::tests::a_session_is_old_when_its_last_update_is_more_than_the_days_ago` (issue 39) — `older_than` at a given `now`: last lines 91 and 89 days before, limits 90, 88, 92 and none; a session not among the ids is left out. Failed against a stub that returned none.
- `crates/cli/src/ps.rs::tests::only_the_process_that_was_listed_counts_as_still_running` and `::a_process_killed_hard_counts_as_stopped` (issue 39) — the two decisions as pure functions: of three listed, the pid whose process started at another time is not still running; 3 asked, 1 left and killed hard: 3 stopped, 2 when the kill failed. Both failed against the old logic moved into those functions as it was. No test kills a process.
- `crates/cli/tests/cli.rs::measure_samples_a_process` — see F-37.
- `crates/cli/tests/cli.rs::query_is_read_only_and_answers_the_letter_count` — a `?` param query's table, `--json`, and `DELETE` refused with "only read-only statements" exit 1.
- `crates/cli/tests/cli.rs::the_boards_frame_fixtures_are_current` — `dump-frames` on five fixtures starts `welcome, session` and equals `tests/fixtures/frames/<name>.json` (`CCBOARD_UPDATE_EXPECTED=1` rewrites).
- `crates/cli/tests/cli.rs::config_export_then_import_into_a_fresh_data_folder` — the file's shape and filters; "n" exits 1 with the plan printed; `--yes` imports; a second import says "Nothing to change".
- `crates/cli/tests/cli.rs::debug_on_off_and_send_work_without_the_app`, `::debug_send_zips_no_macos_dot_underscore_files`, `::the_debug_log_is_written_only_when_asked` — see F-36.
- `crates/cli/src/measure.rs::tests::a_claude_code_process_is_named_claude_whatever_runs_it` — see F-37.
- **No binary test**: `panes install` (interactive and `--yes`), `panes list`, `panes remove`, `follow`, `serve --tailscale`, `serve --port`, `serve --no-record`, `init --print`, `init --carry-over` on a fresh file, `export --project`, `export --only`, `export --full`, `export --lines`, `export --include-thinking`, `export` with an ambiguous id prefix, `clean --archive-max-mb`, `stats` table format, `grep --in/--since/-i/--project/--limit`, `history --limit`, `sessions <query>`, `approvals --days`, `query --limit`, `ps --kill` with no pids (would kill real processes), `debug send` without a Desktop, `measure --find`, `config import` of a malformed file, `audit` with a running server ("in use now" branch), `status --project`, `status --short` for the other states, `status` elapsed text.

#### Shares
- `Dirs::from_env` (`CLAUDE_CONFIG_DIR`, `CCBOARD_DIR`) with every core feature; the tests set both plus `HOME`.
- `ccboard.sqlite` through `store()` (`db::open` + `index::ensure`) with F-21/F-22/F-23/F-24 (STO): `sessions`, `grep`, `stats`, `history`, `approvals`, `export` bring the index up to date; `query` refuses to create it.
- `Locator`/`Target` with F-05 (`status`, `export`, `follow`).
- `store::archive::{archived, remove_free_lock, clean_archive, mark_kept, archived_logs, session_size}` with F-19/F-20.
- `settings::{recording, keep_projects, suggest, get_all, put}` with F-24, F-79 (approvals), F-20 (keep).
- `panes::{read_manifest, install, list, remove, Accepted}`, `Hub::set_dev_pane/pane_changed`, `?pane=<id>` with F-56 (PAN).
- `tests/fixtures/frames/*.json` written by `dump-frames` and replayed by the board's tests (BRD, F-41).
- `follow::status::live_sessions` with F-05 (clean skips running sessions).
- `hook_setup::*`, `write_atomic_synced` with F-08 (app half).
- `footprint::{ROWS, resolve, Act}` with SECURITY.md's generated tables (STO/DOC) and F-37.
- `ccboard_serve::{start, ServeConfig, HELLO_TIMEOUT, Stop, running_port}` with F-30.

#### Not covered
- README says "`ccboard --help` lists every command"; `dump-frames` and `follow` are hidden by design (DECISIONS 3.1 hides dump-frames). Fine; the sentence could say "every user command".
- Sequence: a fresh machine, no database yet → `ccboard status`, `audit`, `clean` (no archive flags), `debug on`, `hook` need no DB; `sessions/grep/stats/history/approvals/export/config` create `ccboard.sqlite` and the app dir (`config.rs:30` `create_dir_all`); `query` says "no database yet at <path>" and exits 1. Right and consistent with SECURITY's row.
- Sequence: `ccboard clean --archive-days N` while the app records session X → `archived()` marks X `held` (lock held) → the lock loop skips it; `clean_archive` (core) skips recorded/kept/recent sessions. Right by STO's rules; the CLI test does not run a recorder alongside.
- Sequence: `--any` together with `--project` → `target` returns `Any` and the project is ignored silently (`status.rs:36`). Nice to have: a clap `conflicts_with`.
- Sequence: `export <prefix>` matching two archived ids → not `[one]` → falls to `Locator::Explicit(prefix)` → almost surely "no session matches" without saying it was ambiguous. Nice to have.
- Sequence: `ps --kill` with no pids while the app runs → the app (and any `serve`, `panes dev`) gets TERM, then up to 5 s for a clean exit (ten looks, 500 ms apart, `ps.rs:118-133`; changes.md B13) before KILL, longer than the app's own quit (2 s for its server), so `windows.open` is saved and `server.json` removed. Not tested with an app that is slow to quit.
- Sequence: `panes dev` opens the browser with the token in the URL via `open`/`xdg-open` (`panes.rs:95`); on Windows neither exists (no `start`), so `--no-open` is required there. Nice to have: use the opener crate or document.
- `panes dev` polls the folder every 400 ms forever (CPU is low; `stamp` walks the tree each time; `node_modules` and dotfiles skipped). A big folder makes each walk slow; no bound. Nice to have.
- `panes install` from a script without `--yes` installs with nothing allowed and says so on stderr, exit 0. Right per the comment; could exit non-zero when something was asked and refused.
- `import.rs:45-49` reads the old folder's listing and sizes *before* asking (a read-only listing of `<claude dir>/ccview`, which SECURITY allows "only when you run the import command"). Fine.
- `status.rs:44-56` reads the last 64 KB and drops the first (cut) line; a single JSON line longer than 64 KB (a huge tool result) leaves the adapter nothing → `doing` empty, facts default → the state falls to the live file alone. Edge; untested.
- `follow` has no stop handling (Ctrl+C ends the process; nothing to clean). Fine.
- `frames.rs:39-42` loops on `git_pending` with a 5 ms sleep up to git's own timeout — in a command, acceptable.

#### Findings for changes.md
- Fixed (changes.md B13): `crates/cli/src/ps.rs:118-133` waits up to 5 s, looking every 500 ms, between TERM and KILL (it was a fixed 1 s, shorter than the app's quit).
- **Nice to have.** `status.rs:34-39`: `--any` silently wins over `--project`; add `conflicts_with` on the clap args.
- **Nice to have.** `queries.rs:320-326`: an ambiguous id prefix is reported as "no session matches"; say "N sessions match" instead.
- **Nice to have.** `panes.rs:90-95`: `open`/`xdg-open` only; Windows users of `panes dev` need `--no-open` and the help does not say so.

### F-40 Transport: connect, hello, token, reconnect, ping

<!-- BRD-1 -->
#### Promise
SPEC 8 (`docs/SPEC.md:587-610`): hello `{v:1, token, client:"board"}`, 4403 closes, `subscribe` after, `ping` every 20 s, reconnect with backoff 1, 2, 4, 8, 15 s, "last update N s ago"; unknown frame types ignored. `docs/DECISIONS.md:147`: a close with 4403 stops reconnecting. `docs/DECISIONS.md:792` (note 30): the app's window subscribes nothing at open. The code promises more than the docs: the token moves from `?token=` to `sessionStorage` under `ccboard-token` (`ws.ts:1-3,10`); `wss:` under `https:` (`ws.ts:147`); frames that are not JSON or have no string `type` are dropped (`ws.ts:75-80`).
#### Code (BRD)
- `transport/ws.ts:8-9` `BACKOFF`, `PING_EVERY` — the constants.
- `transport/ws.ts:13` `takeToken(loc, store)` — the token from the address (then removed with `replaceState`) else from `sessionStorage`, else `""`.
- `transport/ws.ts:41` `class WsTransport` — the transport; `connect()` at `:52` makes the socket, sends hello, `subscribe` (when not null), the `then` frames, emits `open`, schedules the ping; `onmessage` at `:73` parses and fans out; `onerror` at `:83` closes the socket so `onclose` runs `lost`.
- `transport/ws.ts:94` `schedulePing` — one `ping` every 20 s while open, re-armed after each.
- `transport/ws.ts:102` `lost(code)` — 4403 → `stopped`, state `refused`; else state `closed` and a retry after `BACKOFF[min(attempt, 4)]`.
- `transport/ws.ts:118` `send(frame)` — dropped unless `readyState === 1`.
- `transport/ws.ts:123,128` `onFrame`, `onState` — subscriptions with an unsubscribe.
- `transport/ws.ts:137` `close()` — stop for good: clears the ping and the retry, closes the socket.
- `transport/ws.ts:146` `wsUrl(loc)` — `ws(s)://<host>/ws`.
- `transport/transport.ts:6` `interface Transport` — the one way the board talks to the core.
- `transport/fake.ts:7` `class FakeTransport` — recorded frames for tests; `connect()` emits `open` then pushes; `close()` emits `closed`; `sent` collects client frames.
- `transport/connect.ts:14` `FRESH` — the board-wide fields a new connection resets (`pinned`, `ended`, `live`, `liveKnown`, `liveChange`, `asking`, `settingsLoaded`).
- `transport/connect.ts:24` `attach(t, now)` — every frame through `applyFrame`; on `open` sets `connection`, spreads `FRESH` and clears main's `replaying`/`returnTo`; returns a detach.
- `transport/live.ts:9` `liveSubscribe(lock, loc)` — the `subscribe` frame: by id, `any: true` under `?follow=any`, else the project.
- `transport/live.ts:34,41,59,65` `followsAny`, `openingSubscribe`, `inApp`, `devPane` — what the address says.
- `main.tsx:13-33` — the one `WsTransport` of the page: `wsUrl()`, `takeToken()`, `openingSubscribe()`, the app's `then` frame; `attach` before `connect`.
- `main.tsx:35-39` `api: BoardApi` — `send`, `copy` (clipboard), `history` → `requestHistory`.
#### Tests (BRD)
- `transport/ws.test.ts` › "hello and subscribe go first; frames come through" — order hello, subscribe; the hello's fields; a `pong` is delivered and "not json" dropped.
- `transport/ws.test.ts` › "with no subscribe at open (the app's window, note 30): hello, then the other frames" — `subscribe: null` sends hello then the `then` frame.
- `transport/ws.test.ts` › "a closed socket reconnects with backoff" — states connecting → closed; timers 1000 then 2000; the third socket opens; a 20 000 ms timer sends `ping`; `close()` makes no fourth socket.
- `transport/ws.test.ts` › "a refused token (4403) stops reconnecting" — state `refused`, no retry timer.
- `transport/ws.test.ts` › "held while disconnected: one layout per name, the newest; the settings as one frame (issue 39)" — several `layout_put` and `settings_put` sent with no connection: at the next one a layout per name (the newest) and one `settings_put` whose values are merged (the newer value of a key wins) go out: three frames where five went before. › "a refused connection drops what was held and holds nothing more (issue 39)" — after 4403 the held list is empty and a later frame is not held (`ws.ts` `hold`; `lost` empties `held`; nothing is held once `stopped`).
- `transport/ws.test.ts` › "the token moves from the address to sessionStorage" — `?token=abc&x=1` → `abc`, the address keeps `?x=1`, a second call reads storage.
- `transport/live.test.ts` › "a browser tab follows the server's folder; the desktop window the newest session" — the project subscribe, and `any: true` under `follow=any`.
- `transport/live.test.ts` › "a locked window goes back to its session, wherever it follows (FLW-4d)" — `session: "s1"` in both addresses.
- `transport/live.test.ts` › "a browser tab still subscribes its project at open; the app's window waits (note 30)" — `openingSubscribe` is the project frame, or null under `follow=any&app=1`.
- `App.test.tsx` › "disconnected: the strip says so with the last update" — `connection: "closed"` with `lastUpdate` 12 s old shows "disconnected · last update 12s ago"; gone when open.
- `linking.test.tsx` › "a leaf on another subscription shows its session; a click selects in it; a reconnect subscribes it again (note 17)" — after `t.close(); t.connect()` the `subscribe sub:s2` frame is sent again (the `open` path of `attach` and `useSubTargets`).
- `transport/ws.test.ts` › "a socket closed before any frame keeps backing off (changes.md B8)" — `attempt` starts over only once a frame came.
#### Shares
- `useBoard.connection`, `useBoard.lastUpdate` (written by `attach`/`applyFrame`) with F-42 (the strip's "disconnected" and "refused" words), F-45 (`Shell.tsx:349` asks the layout once open), F-44 (`useSubTargets`), F-80, F-76, F-66, F-79 (panes that re-ask on `connection === "open"`).
- `FRESH` (`connect.ts:14-22`) with F-42: `pinned`, `ended`, `live`, `liveKnown`, `liveChange`, `asking`, `settingsLoaded` are the strip's fields; the Strip puts the pin back from settings.
- the `BoardApi` context (`shell/context`) with every pane and screen: `send`, `copy`, `history`.
- URL parameters `token`, `follow`, `app`, `window`, `session`, `pane` with F-30 and F-34.
- the `hello`/`subscribe`/`ping` ClientFrames and `welcome`/`pong`/`error` ServerFrames with F-29 and F-30.
#### Not covered
- The token missing from the address and from `sessionStorage`: `ws.ts:25` returns `""`, hello carries `token: ""`, the server closes 4403, `lost` emits `refused`, the strip says "refused: open the address the server printed" (`Strip.tsx:940`). Right; no test runs the empty path.
- `window.sessionStorage` throwing (a sandboxed page, storage blocked): `takeToken` is not guarded; `main.tsx:15` would throw before the first render. Nice to have.
- "shows 'last update N s ago'": `lastUpdate` is bumped on every frame, `pong` included (`apply.ts:60`), so a quiet-but-alive connection never grows old. Right; only the disconnected display is tested.
- A `send` while closed (a `select`, a `history`) is dropped silently (`ws.ts:119-120`); `requestHistory` then resolves `[]` after 10 s. No test.
- `onerror` before the socket opened: `ws.close()` fires `onclose` (1006) → `lost` → retry. The test drives `close()` directly, never `onerror`.
- `FakeTransport.connect()` emits `open` before pushing the recorded frames (`fake.ts:15-16`), the same order a real open has (`FRESH` applied, then frames). Right.
#### Findings for changes.md
- Fixed (changes.md B8): `transport/ws.ts:94` resets `attempt` on the first frame the server sends, not in `onopen`, so a server that accepts the socket and closes it at once is retried at 1, 2, 4, 8, 15 s: `transport/ws.test.ts` › "a socket closed before any frame keeps backing off (changes.md B8)".
- `transport/ws.ts:22` and `transport/live.ts:54` each call `window.history.replaceState` to strip one parameter; a third parameter taken the same way later would be a third rewrite. Nice to have: one "take parameters" helper.
- `main.tsx:46` `React.StrictMode` double-invokes effects in development: `useSubTargets` (`Board.tsx:399-418`) sends each `subscribe`/`replay` twice at mount in `pnpm dev`, and the Shell's `layout_get` likewise. Production is unaffected; nice to have (idempotent on the hub, but it shows up in the debug log).

### F-41 The store and frame routing; a session's state per subscription

<!-- BRD-1 -->
#### Promise
SPEC 9.1 (`docs/SPEC.md:614-624`): one Zustand store, `events` ring of 5,000, `store/apply.ts` applies each frame type, a session's part kept per subscription in `subs` (`main`, `s2`, `s3`…; note 17 `docs/DECISIONS.md:800`), a frame with a `sub` changes that subscription's only, a pane reads its leaf's through `useSub`. SPEC 8 rules: unknown types and fields ignored. `docs/DECISIONS.md:459` (9.7b: `before` on the last snapshot chunk → `olderEvents`), `:132-136` (the UI store is a second Zustand store). Code promises not in the docs: `SYSTEM_MAX` 120 samples (`store.ts:18`), `errors` capped at 20 (`apply.ts:137`), a repeated identical `status` re-renders nothing (`apply.ts:271-277`), a frame for a subscription the board does not hold changes nothing but `lastUpdate` (`apply.ts:63-65`).
#### Code (BRD)
- `store/types.ts:39` `ServerFrame` — every frame the board reads; `:223` `ClientFrame`; `:226` `SLICES` (fifteen names); `:221` `hasLog`.
- `store/slices.ts:28` `SHAPES` — how each slice holds its entries (`map`, `listIn` with a key, `whole`).
- `store/slices.ts:62` `fromSnapshot(name, snapshot)` — a slice as the store keeps it (`{byKey, order, rest}` for keyed slices).
- `store/slices.ts:83` `applyDelta(name, current, delta)` — `set`, `upsert`, `remove` (with `dropped` into `rest`); whole slices only take `set`.
- `store/slices.ts:117` `entries(slice)` — a keyed slice's values in order.
- `store/store.ts:68` `interface SubState` — the per-subscription fields (slices, events, tailSeq, loading, olderEvents, returnTo, session, meta, none, status, skipped, skippedShapes, recording, selection, changed, generation, notes, marks, markList, marksLoaded, replaying, project, file, taskOutput, fileChange, fileDiff, fileHistory, approvals).
- `store/store.ts:133` `interface BoardState` — the board-wide fields and `subs`.
- `store/store.ts:213` `emptySub()`, `:244` `initialState()`, `:279` `useBoard`, `:282` `resetBoard()`.
- `store/sub.ts:8` `SubContext` (default `"main"`), `:11` `useSubName`, `:16` `subOf(s, name)` (a shared `EMPTY` for an unknown name), `:20` `useSub(selector)`, `:26` `getSub(name)`, `:32` `subPatch(s, name, patch)`, `:41` `setSub(name, patch)`.
- `store/apply.ts:23` `PER_SUB` — the nineteen frame types that name a subscription.
- `store/apply.ts:45` `withEvents` — the 5,000 ring; `:50` `tail`.
- `store/apply.ts:55` `applyFrame(s, f, now)` — `lastUpdate` on every frame; a `PER_SUB` frame for a known sub → `applySub` and, for a new session on `main`, `ended`/`asking` (`:67-76`); an unknown sub → `touched` only; then the board-wide cases: `system` (`:84`), `settings` (`:92`, sets `settingsLoaded`), `panes`, `pane_reload`, `query`, `spend`, `sessions`, `search`, `days`, `export`, `layouts`, `layout`, `error` (`:134`, 20 kept), `live` (`:139`, F-42), `rules`, `webhook_test`; default ignores `welcome`, `pong`, unknown types.
- `store/apply.ts:185` `applySub(s, f, now)` — `session` (switch: the whole session reset and `generation + 1`, `:188-212`; same id: events/tailSeq/olderEvents reset, `loading: true`, `:214-222`), `none` (`:223`), `snapshot` (`:232`, `before` → `olderEvents`, `loading: f.more`), `events` (`:240`; history answers ignored; replay does not bump `changed`), `state` (`:247`; `deltas`, `delta` or `snapshot`; a snapshot does not bump `changed`), `status` (`:264`, same object when unchanged), `select` (`:279`), `recorder`, `skipped`, `notes`, `marks` (`:296`, `marksLoaded`), `task_output`, `replay_state`, `approvals`, `project_files`, `file`, `file_change`, `file_diff`, `file_history`.
- `lib/slice.ts:7,12,19` `useWhole`, `useEntries`, `useRest` — how panes read a slice of their leaf's subscription.
- `transport/connect.ts:24` `attach` — the only writer of frames into the store (F-40).
- `test/board.tsx:20` `showPane(view, size, more)`, `:33` `reset()` — one pane on the board fed from `tests/fixtures/frames/mixed.json`; `reset` clears follow timers, the notice, both stores.
- `test-setup.ts:5` — jsdom canvas `getContext` stubbed to null.
#### Tests (BRD)
- `store/apply.test.ts` › "give the session, every event and every slice" — the recorded frames of mixed.jsonl give session `mixed`, `loading` false, > 30 events, all fifteen slices, turns `[1,5],[2,0],[3,1]`, `toolu_bash_fail` is `error`.
- `store/apply.test.ts` › "session resets the panes on a switch" — events 0, generation 4, slices 0, loading true, taskOutput 0.
- `store/apply.test.ts` › "none says there is no session yet, and forgets the last state" — `none` set, `status` null.
- `store/apply.test.ts` › "snapshot and events append; the ring keeps the newest" — two chunks (`loading`, `tailSeq`, `olderEvents` 300 from `before`), `EVENTS_MAX + 10` events keep `EVENTS_MAX`, a history answer adds nothing.
- `store/apply.test.ts` › "a switch forgets the old session's drift counts and recording" — `skipped`, `skippedShapes`, `recording` cleared by a switch.
- `store/apply.test.ts` › "a tick's changes to a slice arrive as one frame, applied in order" — `deltas` upsert b, c, remove a → `[b, c]`; `changed.calls` set.
- `store/apply.test.ts` › "state snapshots and deltas" — upsert/remove on `calls`, map slice `turns`, `set` on `cost`, keyed `errors`, an unknown slice name ignored.
- `store/apply.test.ts` › "status, select, recorder, skipped, system, notes, marks, settings, layouts, layout, error" — each field lands; `welcome`, `pong`, `teleport` change nothing but `lastUpdate`.
- `store/apply.test.ts` › "a repeated status keeps the same object" — identity kept; a changed state replaces.
- `store/apply.test.ts` › "a frame for a subscription lands in its store only; an unknown one changes nothing (note 17)" — `state` for `s2` fills `subs.s2` not `main`; for `s9` no sub is created.
- `store/apply.test.ts` › "system samples are the board's, whatever subscription asked for them (note 17)" — `system` and `systemHistory` on the board.
- `store/sub.test.tsx` › "with no subscription named, main's session (note 17)" — `useSub` without a provider reads `main`; `getSub("main")`.
- `store/sub.test.tsx` › "another subscription reads its own, and nothing when it has none yet" — `s2` reads 3 events; `s3` (absent) reads the empty session.
- `App.test.tsx` › "with recorded frames: the strip and the default layout's frames" — the strip's state and `demo · turn 3`, a `turns` delta moves it to turn 4; the six default frames.
- `App.test.tsx` › "a selection reaches every pane" — `setSub("main", {selection})` shows "turn 2" in two panes.
- `store/apply.test.ts` › "none clears the selection with the session (changes.md B11)" — no stale "turn N" over an empty board.
#### Shares
- `useBoard` and every field in it: see "The stores: who touches what" below.
- `SubContext` / `useSub` with F-44 (the leaf provides the name), F-46 (`useEdge`), F-48 (`useNewDivider`), F-56 (the user-pane bridge reads `subOf`), every pane (F-58…F-81).
- `SubState.generation` with F-45 (`Board.tsx:190` remounts the `PaneFrame` on a switch), F-56 (the bridge, `userPanes/index.tsx:266`), F-77 (plot), F-22 (`Search.tsx` jumpTo waits for a generation after).
- `useBoard.errors` with F-26 (`useFileDiff`), F-51 (the settings screen shows them), F-45 (PaneMenu).
- `useBoard.system`/`systemHistory` (`SYSTEM_MAX`) with F-74 (the system pane) and F-31.
- `useBoard.settings`/`settingsLoaded` with F-24, F-42 (the strip waits for them, note 30), F-51, F-54 (theme/fonts/scale read from them in Shell), F-18 (`outliers`), F-26 (`editor_url`), F-64/F-69 (`ack:*`, `lib/ack.ts`), F-81 (scores).
- `useBoard.layout`/`layouts` with F-45 (Shell applies `last`, PaneMenu lists them).
#### Not covered
- `none` after a session (`apply.ts:258-267`) clears `session`, `status`, `slices`, `events`, `loading` and `selection` (changes.md B11), but not `tailSeq`, `olderEvents`, `marks`/`markList`/`marksLoaded`, `replaying`, `recording`, `skipped`, `taskOutput`, `generation`. Panes keep their expanded entries (keyed by the old session's `seq`) until the next `session` frame bumps `generation`; harmless.
- `state` with `deltas: []` (`apply.ts:250-262`): `ops` is `[]`, the slice is unchanged, `changed[slice] = now` → a 5 s accent edge for nothing. Narrow; the hub sends a tick's changes only when there are some.
- `session` for `main` with the same id and `switched: false` (a reconnect): `apply.ts:214-222` keeps `slices`, `selection`, `changed`, `marks`; `events` empty until the snapshots refill. A pane reading `events` (messages) shows nothing for a moment while the slices panes stay full. Right (the snapshots come at once); no test.
- A `PER_SUB` frame without a `sub` field (an older server) falls through to the `switch` and is ignored (`apply.ts:63` then `:83`, no case) — right, no test.
- `applyDelta` `upsert` on a keyed slice whose `current` is null makes `{byKey:{k}, order:[k], rest:{}}` (`slices.ts:90`): a delta before any snapshot is accepted. No test.
- `marks` with `f.marks` absent (an older server): `markList` built from `turns` (`apply.ts:299`); tested only with `turns` (the "status, select…" test) — the `f.marks` path is tested in App.test's bookmark tests through the Strip.
#### Findings for changes.md
- `store/apply.ts:77-81` builds a new `subs` object and a new `subs[f.sub]` object even when `applySub` returned `{}` (a repeated `status` every 5 s, a `history` `events` answer, an unknown slice). Every `useSub` selector re-runs on each; components re-render only if their selected value changed, so this is cost, not a bug. The test "a repeated status keeps the same object" checks `status` identity only. Nice to have: return `touched` when `Object.keys(sub).length === 0`.
- `store/sub.ts:32-42` `subPatch`/`setSub` create `subs[name]` for a name not in `subs` (they spread the shared `EMPTY`), while `apply.ts:65` drops frames for one. After `backToMain` deleted `s2`, a late `setSub("s2", …)` (a `place()` or `select` closure from the leaf's previous render, `Board.tsx:161,170`; `useFileDiff`'s reply effect, `OpenMenu.tsx:143`) resurrects `subs.s2` with no `subTargets.s2`. Harmless today (the leaf is untargeted and shows the placeholder), but the guard is asymmetric. Nice to have: `setSub` no-ops for an unknown name.
- Fixed (changes.md B11): `none` clears `selection` (`store/apply.ts:266`); `store/apply.test.ts` › "none clears the selection with the session (changes.md B11)".
- `store/store.ts:279`, `store/ui.ts:101`, `lib/notice.ts:9` are module-level stores and `lib/follow.ts:16-17` module-level Maps: every test must call `resetBoard`/`resetUi`/`resetFollow`/`useNotice.setState(null)` (`test/board.tsx:33-39`); a test that forgets one leaks into the next (the `afterEach` blocks in `App.test.tsx:34-42`, `following.test.tsx:17-21` show the ritual). Architecture; after v1.
- `store/sub.test.tsx:1-2` header says main's fields "are the top-level ones until the flip (4.16)"; the flip is done (`subs.main`). Stale comment; nice to have.

#### Notes (interconnection)
`apply.ts` is the one router: every frame type has an arm here, `PER_SUB` decides which go to a subscription's `SubState`. The `live` arm (ended, asking, kept tabs, hidden tabs) is the most branched code in the store and is tested only through the Strip's UI (changes.md C3). `useBoard`, `useUi`, `useNotice` and `lib/follow.ts`'s maps are module-level: tests reset four things. Appendix C lists every store field with its readers and writers.

### F-42 Which session the board shows: tabs, follow policy, pin and return, ended, new-session question, hidden tabs, restore

<!-- PRO -->
_PRO: Which session the board shows (hub half: `live` on connect, `fill_followed`)_

#### Promise
PROTOCOL.md `live` row (every running session newest first; `pid`; `has_log`; on change and right after `welcome`, an empty list included, computed on the spot when the hub has not looked yet: note 30; `turns?`, `cost_usd?`, `title?` for a followed session: note 35); SPEC 3.2; review PRO-18 (an empty `live` when the last ends).
#### Code (PRO)
- `hub.rs:262-265` `Inner.live`, `Inner.next_live`.
- `hub.rs:327-356` `Hub::connect` — `live_sessions(now)` if `next_live` is None (before the client is added, so the change goes to the others), then `welcome`, then `live{sessions: inner.live}`.
- `hub.rs:1553` `Inner::live_sessions` — once per `LOCATE_EVERY`: `follow::live_sessions(dirs)` (follow/status.rs:355), `fill_followed` each, compare with the last list, debug line, broadcast `live` to every client when it changed (so none → none is never sent).
- `hub.rs:1582` `fill_followed` — for a running session a live (non-replay) entry follows: `turns` = meta.turns, `cost_usd` = `state.cost.total_usd`, `title` = meta.title; others keep None.
- `hub.rs:1765` `running_ids` — the `live` list also protects sessions from delete (F-20).
#### Tests (PRO)
- `tests/hub.rs::every_running_session_is_reported_for_the_strip` — `welcome, live` on connect; none running → no more `live`; two status files (a dead pid skipped) → one `live` with `[newer working, older your_turn]`; unchanged → none; a change → again; a new client gets the list; both files removed → an empty list to both clients.
- `tests/hub.rs::a_client_gets_the_running_sessions_on_connecting_even_when_none_run` — `live{sessions: []}` right after `welcome`.
- `tests/hub.rs::a_client_of_a_hub_that_has_not_looked_yet_gets_the_sessions_that_run` — a connect before the first tick carries the real list.
- `tests/hub.rs::the_running_sessions_list_carries_the_turn_and_cost_of_a_followed_session` — `turns 3`, `cost_usd` a number for the followed `s1`; `elsewhere` has none of the three keys.
- `tests/frames.rs::the_live_frame_carries_the_pid`.
#### Shares
- `follow::live_sessions`/`LiveSession` (follow/status.rs) with F-05 (the status files, the hook's ended marks); `Entry.follower` + `adapter().meta()` + `state().cost` with F-02/F-67; the `live` frame with the board's F-42/F-43 (Home cards) and F-52; `Inner.live` with F-20 (`running_ids`).
#### Not covered
- `fill_followed` data is as of the last `live_sessions` pass: a `live` frame sent on connect carries the turn/cost from up to a second ago, and a followed session's turn changing does *not* by itself trigger a new `live` frame unless the list compares unequal — it does (turns/cost are in the compared struct), so every turn or cost change of a followed session broadcasts `live` to every client: a frame per turn per client. Not documented, not tested for frequency.
- `live_sessions` reads every `<claude>/sessions/*.json` and checks pids once a second under the lock (follow/status.rs:355); untested for cost.
- `connect`'s on-the-spot look happens only when `next_live` is None (never looked); a hub that looked 0.9 s ago sends that list, which may miss a session started since: fine (note 30 accepted).
- A session with `has_log: false` (the `--resume` picker) and the board's handling are BRD's.
#### Findings for changes.md
- **`live` broadcast on every cost change of a followed session** (nice to have): `hub.rs:1562` compares the whole `LiveSession` including `cost_usd`/`turns`, so every assistant message of a followed session (cost moves) sends a `live` frame to every client, in addition to the `state cost` frame. Compare on identity/state fields, or send `turns`/`cost` at a slower cadence.

<!-- BRD-1 -->
_BRD-1: Which session the board shows — board half (what `apply.ts` does with `live`)_

#### Promise
SPEC 3.2 (`docs/SPEC.md:118-137`): tabs, ended rows kept until ×, × on a running tab hides it (note 35), restart on the pinned or last session (note 30), "This session ended · go to <project> · stay", the new-session question (FLW-5). `docs/DECISIONS.md:670-675` (FLW-5b/5c: a continuation is not an end; the first list of a connection is only what runs), `:792` (note 30), `:796` (note 35). The Strip (BRD-2/SYS) owns the UI; this entry is the store's part.
#### Code (BRD)
- `store/store.ts:50` `interface LiveChange` — `added`, `continued`, `ended`, `why` (for the debug log, note 20).
- `store/store.ts:135-166` `BoardState.live`, `pinned`, `ended`, `liveKnown`, `liveChange`, `endedTabs`, `stayed`, `hiddenTabs`, `replayTabs`, `settingsLoaded`, `asking` — the strip's fields and their comments.
- `store/apply.ts:139` `applyFrame` case `live` — `liveChange`, `endedNow` (not when a continuation), `endedHere` (ended in this very list → `liveChange.ended`), `asking` kept only while listed, `endedTabs` via `keptTabs`, `hiddenTabs` filtered to those still running.
- `store/apply.ts:67-76` — a new session on `main`: `ended: endedOnArrival`, `asking` cleared when it is the asked one.
- `store/apply.ts:355` `endedNow(s, now)` — main's session ended when the previous list named it and this one does not, not during a replay; stops being ended when it runs again.
- `store/apply.ts:367` `endedOnArrival(s, id)` — a session put on the board while not running is ended; not for a replay nor before `liveKnown`.
- `store/apply.ts:377` `liveChange(s, now)` — null before `liveKnown` or when nothing new; "mine" is main's session, or the pin during a replay; continuation by `pid` (`freshAll`) or by `cwd` (`freshLogged` only, note 34); `added` excludes the continuation and main's own id.
- `store/apply.ts:422` `keptTabs(s, now, change)` — sessions that left the list stay as `not_running` tabs unless carried on, without a log, going on under another id with the same pid, or hidden; one running again leaves the ended tabs.
- `store/types.ts:201` `LiveSession`, `:221` `hasLog`.
- `transport/connect.ts:14` `FRESH` — the reset of these fields on each connection, so the first list is a baseline.
#### Tests (BRD)
- `following.test.tsx` › "the_app_window_subscribes_nothing_before_the_list_and_the_settings" — a `live` list alone sends no subscribe.
- `following.test.tsx` › "the_first_subscribe_is_by_id_when_a_session_runs" — `follow.last: "A"` → `session: "A"`; with no setting the newest started (`B`); the `log` frame says how.
- `following.test.tsx` › "the_first_subscribe_is_any_when_nothing_runs" — an empty list then settings → `any: true`.
- (The `live` frame's `liveChange`, `endedNow`, `endedOnArrival`, `keptTabs`, `hiddenTabs`, `asking` logic has no test in `store/apply.test.ts` or any file in this area; see Not covered.)
#### Shares
- `useBoard.live`, `pinned`, `ended`, `liveKnown`, `liveChange`, `endedTabs`, `stayed`, `hiddenTabs`, `replayTabs`, `asking`, `settingsLoaded` — written by `apply.ts` and `connect.ts` (FRESH), read and partly written by `shell/Strip.tsx` (pinned, ended, asking, hiddenTabs, stayed, replayTabs), `shell/Home.tsx` (live, endedTabs, hiddenTabs), `shell/PaneMenu.tsx` (live, for "Show another session here…", F-44).
- settings keys `follow.pin`, `follow.last`, `follow.on_new_session`, `follow.on_session_end`, `follow.return_seconds` with F-24 and F-51 (read by the Strip, not by these files).
- `SubState.replaying` (main's) with F-27: `endedNow`/`endedOnArrival`/`liveChange` all branch on it.
- `useUi.startSession` with F-34.
#### Not covered
- No test in this area exercises `liveChange` (a `/clear` continuation by pid, a `claude` again by folder, `added` excluding the continuation), `endedNow` (a session leaving the list), `endedOnArrival`, `keptTabs` (hidden or log-less sessions leaving no ENDED tab) or the `asking` clearing. The Strip's tests (BRD-2) may; this reviewer did not read them.
- Reconnect while the board's session ended meanwhile: FRESH sets `ended: null`, `live: []`, `liveKnown: false` (`connect.ts:15-19`); the first `live` list → `endedNow`: `runs(s.live=[], id)` is false and `s.ended` null → `ended` stays null; the re-sent `session` frame has the same id and `switched: false`, so `apply.ts:68-71` skips `endedOnArrival`. The strip shows no "This session ended" banner; the state word comes from the `status` frame (`not_running`). Wrong against SPEC 3.2 ("when the session on the board ends, the strip says…"), narrow (the end must fall inside a disconnect). No test.
- A continuation during a replay (`liveChange` with `mine = s.pinned`, `apply.ts:386-388`): only tested through the Strip's `carryOn`, if at all.
- `hiddenTabs` for a session that ended while hidden: filtered out at `apply.ts:162-164` and excluded from `keptTabs` at `:440`, so it leaves no tab anywhere (the comment says so). Right; no test.
#### Findings for changes.md
- The reconnect-ended gap above: `store/apply.ts:68-71` could call `endedOnArrival` for a same-id `session` frame too when `s.ended` is null and `liveKnown` is true — but `liveKnown` is false at that moment (FRESH), so the fix belongs with the first `live` of a connection: compare it to `subs.main.session.id` when `s.live` is empty. Should fix; hand off to the Strip reviewer for the UI side.
- `store/apply.ts:139-166` the `live` case is the most-branched function in the store and has no unit test in `apply.test.ts` (the Strip tests drive it through the UI). Nice to have: table-driven tests of `liveChange`/`endedNow`/`keptTabs` with plain `LiveSession[]` pairs.

<!-- BRD-2 -->

#### Promise
SPEC 3.2 ("The strip" paragraph: the row of tabs, 🏠 Home first, + last, one tab per running
session once it has a log, ENDED tabs until ×, × hides a running tab, the restart by id, the
pinned tab and `follow.return_seconds`, `F`, "back to live", the ended banner, the two settings)
and SPEC 12 (`follow.on_new_session`, `follow.on_session_end`, `follow.return`,
`follow.return_seconds`, `follow.pin`, `follow.last`). DECISIONS: FLW-3, FLW-4a, FLW-5b, FLW-5c,
2026-12-08 lock-means-tell, 2026-12-09 following decided on the board, 2026-12-09 pinned tab,
2026-12-09 countdown in the UI store, note 20 (trace lines), note 33 (follow by id at start), note
34 (no tab without a log), note 35 (hidden tabs, replay tabs). Help: `docs/help/10-start.md` "The
strip" and "Which session the board shows".

What the code promises that the docs do not say: the pop-up's seconds field refuses less than
10 (`Strip.tsx:850`, Settings' row too: `Screens.tsx:657`); `stayed` and `hiddenTabs` are kept
until the app quits (`store.ts:156–159`), so "stay" is remembered across tab changes; a hidden
session that ends leaves no ENDED tab (`apply.ts:161–164`); `follow.lock` is ignored; the Home row
and the + button are plain buttons with `title`s; the rows tick only while a running one is
`working`; the `log` frames (`trace`) carry ids and yes/no only.

#### Code (BRD)
- `app/src/shell/Strip.tsx:27` `WORDS` — state → `[icon, word]` for the strip, the tabs, Home and the pane menu.
- `app/src/shell/Strip.tsx:35` `elapsed(since, now)` — "1m05s" style durations; `now` is a parameter (no clock in the function).
- `app/src/shell/Strip.tsx:45` `projectOf(cwd)` — last folder of a path.
- `app/src/shell/Strip.tsx:50–53` `ON_NEW_SESSION`, `ON_SESSION_END`, `FOLLOW_CHOICES` — the two settings' keys and values.
- `app/src/shell/Strip.tsx:56` `followChoice(settings, key)` — a setting's value, `ask` when unset or unknown.
- `app/src/shell/Strip.tsx:69` `trace(send, what, data)` — sends `{type:"log"}` to the hub's debug log (note 20).
- `app/src/shell/Strip.tsx:81–104` `PIN_KEY`, `RETURN_KEY`, `RETURN_DEFAULT`, `RETURN_ON_KEY`, `LAST_KEY` — the settings' keys; `returnSettings()` at 92 reads on/seconds with the defaults.
- `app/src/shell/Strip.tsx:106–113` `savedOf`, `pinOf`, `lastOf` — the pin and last-shown ids, scoped by window (`scoped()`).
- `app/src/shell/Strip.tsx:116` `save(key, id, send)` — writes a string setting locally and with `settings_put`; no-op when unchanged.
- `app/src/shell/Strip.tsx:135` `follow(id, send, why)` — the one way a session goes on the board: traces, clears `replaying`, unhides the tab, saves `follow.last`, sends `subscribe {sub:"main", session, history:"all"}`.
- `app/src/shell/Strip.tsx:158` `pinHere(send)` / `:167` `unpin(send)` — set/clear `pinned`, save `follow.pin`.
- `app/src/shell/Strip.tsx:176` `carryOn(from, to, send)` — a continuation (FLW-5b): moves the pin with it, during a replay moves `returnTo` only, else follows.
- `app/src/shell/Strip.tsx:201` `answerNew(id, answer, send)` — Switch follows; Stay clears; "window" sends `shell new_window` in the app, else `window.open(url?session=id)`.
- `app/src/shell/Strip.tsx:226` `started(added, send)` — FLW-5c: nothing during a replay or with no session; `stay`/`switch`/`ask` on the newest added id; returns the outcome word for the trace.
- `app/src/shell/Strip.tsx:246` `endedOnBoard(id, send)` — FLW-5d under `switch`: follows the most recently active running session and notifies "<old> ended, now <new>".
- `app/src/shell/Strip.tsx:262` `useFollowPolicy()` — three effects: trace "shows" (what the board holds), trace "first list", and the reaction to `liveChange` (carryOn → endedOnBoard → started), each traced with facts.
- `app/src/shell/Strip.tsx:316` `NewSessionQuestion` — "New session in <project> · Switch · Stay · New window" for `asking`.
- `app/src/shell/Strip.tsx:345` `newestStarted(live)` — the running session (with a log) started last.
- `app/src/shell/Strip.tsx:359` `followNewest(send)` — `F`: unpins, follows the newest; with none running sends the hub's `any` subscribe.
- `app/src/shell/Strip.tsx:376` `firstSubscribe(saved, pin, live, send)` — the app window's one subscribe at start (note 30): saved id, else newest, else `any`.
- `app/src/shell/Strip.tsx:400` `byStart(live)` / `:404` `showsRows(live, current)` — tab order (oldest left) and whether any row is not the board's.
- `app/src/shell/Strip.tsx:410` `SessionRows({now})` — the tab row: the restore effect (427–468: once per connection when `liveKnown && settingsLoaded`; pin restored or forgotten; `startSession` taken once; `followsAny()` → `firstSubscribe`, else follow the saved or current id), the Home button, one tab per running (with log) or ended session not hidden, × hide/close, ⧉ copy resume on ended tabs, the replay tabs (▶, × closes), the + button.
- `app/src/shell/Strip.tsx:603` `closeTab(id, send)` — × on an ENDED tab: drops it, unpins if pinned, follows the newest if it was on the board.
- `app/src/shell/Strip.tsx:616` `hideTab(id, send)` — × on a running tab: adds to `hiddenTabs`; if on the board, follows the newest other or opens Home.
- `app/src/shell/Strip.tsx:628` `newestRunning(live, but)` — the most recently active running session (by `since ?? started`), not `but`.
- `app/src/shell/Strip.tsx:644` `EndedBanner` — "This session ended · go to <project> · stay" (or the words alone), not for `stayed` ids, not during a replay; `stay` remembers the id.
- `app/src/shell/Strip.tsx:699` `PinButton` — 📌 before the project; hidden during a replay and on Home.
- `app/src/shell/Strip.tsx:733` `usePinReturn(send)` — the countdown: `returnLeft` in the UI store, a 1 s interval only while away, uncovered and not replaying; `pointerdown`/`keydown`/`wheel` (capture) restart it; at 0 `follow(pinned, …, "return")`.
- `app/src/shell/Strip.tsx:773` `ReturnCountdown` — "📌 back to <project> in N s", a click toggles `pinPop`.
- `app/src/shell/Strip.tsx:798` `PinPopup` — the checkbox (`follow.return`), seconds (min 10, saved on blur), "Go back now"; pointerdown outside closes.
- `app/src/shell/Strip.tsx:874` `Strip` — the strip line: state word, elapsed, `doing`, offline words, the paused words (note 38: "⏸ paused · catching up in N s · f to catch up", a click sends `catch_up` to every leaf), countdown, question, notice, 📌 and "project · turn N"; then `PinPopup`, `EndedBanner`, `SessionRows`.
- `app/src/shell/Shell.tsx:208–210` `boardKey("follow_newest")` — `F` → `followNewest`.
- `app/src/store/apply.ts:139–165` (read for context, not my area) — the `live` frame sets `live`, `liveKnown`, `liveChange`, `asking`, `ended`, `endedTabs`, `hiddenTabs`; `endedOnArrival` at 367.

#### Tests (BRD)
- `app/src/shell/Strip.test.tsx` › "one running session: its tab alone; several: one tab each, a click follows it (3.2, note 35)" — one tab marked current; a click on another sends one `subscribe`; the one on the board sends none; ended sessions keep ENDED tabs; no pin set by a pick.
- `app/src/shell/Strip.test.tsx` › "a row for one running session that is not the one on the board (FLW-4)" — the row renders for a session the board does not show.
- `app/src/shell/Strip.test.tsx` › "📌 pins and unpins in place: saved, kept when its session ends, never a move (owner, 2026-12-09)" — `aria-pressed`, `follow.pin` put, kept after its session ends, `null` on unpin, no subscribe.
- `app/src/shell/Strip.test.tsx` › "a tab shows its session; the pin stays where it is (owner, 2026-12-09)" — tab click subscribes and saves `follow.last`; `pinned` unchanged.
- `app/src/shell/Strip.test.tsx` › "at start, the pinned session is followed while it runs, pinned (settings first, owner 2026-12-09)" and "at start, the pinned session is followed while it runs, pinned (the running sessions first, owner 2026-12-09)" — one subscribe by id to the pin in either frame order; `pinned` set.
- `app/src/shell/Strip.test.tsx` › "at start, the session last shown is followed when nothing is pinned (owner, 2026-12-09)" — `follow.last` wins when no pin.
- `app/src/shell/Strip.test.tsx` › "at start, a pin whose session does not run is forgotten (owner, 2026-12-09)" — nothing saved before the list; then `follow.pin: null`, the hub's pick followed by id, `follow.last` saved.
- `app/src/shell/Strip.test.tsx` › "a saved pin does not end a replay (owner, 2026-12-09)" — the restore effect returns early during a replay.
- `app/src/shell/Strip.test.tsx` › "follow newest (F, the menu's item) follows the running session started last and unpins, never the hub's pick (owner, 2026-12-09)" — `F` unpins, subscribes the newest by `started`, saves `follow.last`.
- `app/src/shell/Strip.test.tsx` › "a reconnect forgets the running sessions until the server lists them (BRD-12)" — `live` empties on reconnect; no rows.
- `app/src/shell/Strip.test.tsx` › "a replay opened from search is not ended when a session pinned before it ends (BRD-28)" and "a replay opened from sessions is not ended when a session pinned before it ends (BRD-28)" — `returnTo` is the session shown when the replay opened; a `live` list without it sends no subscribe and keeps `replaying`.
- `app/src/shell/Strip.test.tsx` › "back to live returns to the session shown before the replay, the pin kept (owner, 2026-12-09)" — `returnTo` followed, `replaying`/`returnTo` cleared, pin kept.
- `app/src/shell/Strip.test.tsx` › "back to live with nothing to return to follows the newest running session, not the hub's pick (owner, 2026-12-09)" — `followNewest` path from `backToLive`.
- `app/src/shell/Strip.test.tsx` › "note 13: a session picked in Sessions, it ends during a replay, back to live stays on it (FLW-4)" — back to live resubscribes the ended session; the banner offers the running one.
- `app/src/shell/Strip.test.tsx` › "a row clicked during a replay ends the replay (BRD-12)" — `follow()` clears `replaying`.
- `app/src/shell/Strip.test.tsx` › "the pinned session on the board ends: the pin stays and the banner asks (FLW-4b, owner 2026-12-09)" — banner names the most recently active (`since`); "go to" subscribes; pin stays.
- `app/src/shell/Strip.test.tsx` › "stay keeps the board on the ended session (FLW-4b)" — banner goes, no subscribe, session kept.
- `app/src/shell/Strip.test.tsx` › "nothing else running: the words alone (FLW-4b)" — no buttons.
- `app/src/shell/Strip.test.tsx` › "a reconnect or a replay is not a session ending (FLW-4b)" — no banner after reconnect or during a replay.
- `app/src/shell/Strip.test.tsx` › "a /clear (same process, new id) is followed under stay (FLW-5b)" and "a /clear (same process, new id) is followed under stay, the pin moving (FLW-5b)" — the continuation is subscribed under `stay`; the pin moves and is saved; no banner.
- `app/src/shell/Strip.test.tsx` › "claude again in the folder of the ended session is followed (FLW-5b)" — same-folder continuation after an end.
- `app/src/shell/Strip.test.tsx` › "a new session elsewhere, or the first list after a reconnect, is no continuation (FLW-5b)" — no subscribe for another folder with the same pid, nor for the first list after a reconnect.
- `app/src/shell/Strip.test.tsx` › "ask, the default: one question, Switch follows it (FLW-5c; no lock since 2026-12-09)" — the question's three answers; Switch subscribes, no pin.
- `app/src/shell/Strip.test.tsx` › "Stay clears the question; a later new session asks again, replacing it (FLW-5c)" — newest replaces; its end clears the question.
- `app/src/shell/Strip.test.tsx` › "switch: the window follows it without a lock; stay: only its row (FLW-5c)" — the two settings' outcomes.
- `app/src/shell/Strip.test.tsx` › "a pin does not stop the settings: a new session asks or switches as they say, the pin stays (owner, 2026-12-09)" — `ask` asks, `switch` moves, pin unchanged.
- `app/src/shell/Strip.test.tsx` › "rows run oldest on the left, a new session added on the right (owner, 2026-12-08)" — `byStart` order.
- `app/src/shell/Strip.test.tsx` › "the pin shows 📌 on its tab; a click on the strip's 📌 unpins without moving (owner, 2026-12-09)" — tab shows 📌; unpin saves null, no subscribe.
- `app/src/shell/Strip.test.tsx` › "ask, the default: the banner asks and Stay keeps the ended session (FLW-5d)" — events kept on the board after stay.
- `app/src/shell/Strip.test.tsx` › "switch: the window moves to the most recently active, saying so; a pin stays where it is (FLW-5d, owner 2026-12-09)" — the notice "demo ended, now web"; no question for the added one; pinned variant.
- `app/src/shell/Strip.test.tsx` › "stay: a quiet 'This session ended', no question, the board stays (FLW-5d)" — words alone.
- `app/src/shell/Strip.test.tsx` › "nothing else running: every setting stays (FLW-5d)" — all three choices.
- `app/src/shell/Strip.test.tsx` › "the running sessions sent with the welcome are kept, so a session started after asks (note 22)" — the first list after reconnect is the baseline.
- `app/src/shell/Strip.test.tsx` › "each live change says what the board saw and did, with no folder in it (note 20)" — the `log` frame's data; no `/Users/dev` in any log; the order of trace `what`s at start and on `F`.
- `app/src/shell/Strip.test.tsx` › "a session that ends in the background keeps its tab, marked ended, until × (note 24)" — ENDED class and words; click shows it with the banner; × follows the newest.
- `app/src/shell/Strip.test.tsx` › "an ended tab running again (a resume) is a live tab; a continuation leaves none (note 24)" — `endedTabs` emptied by a /clear.
- `app/src/shell/Strip.test.tsx` › "stay on an ended session is not asked again when its tab is shown again (owner, 2026-12-09)" — `stayed`.
- `app/src/shell/Strip.test.tsx` › "claude --resume's picker (a session with no log) is not asked about, gets no tab, leaves no ENDED tab (note 34)" — `has_log: false`.
- `app/src/shell/Strip.test.tsx` › "a fresh session is asked about once it has a log (note 34)" — the question comes with `has_log: true`.
- `app/src/shell/Strip.test.tsx` › "the picker in the ended session's folder does not carry it on; the resumed log does (note 34)" — same-folder continuation needs a log.
- `app/src/shell/Strip.test.tsx` › "a tab whose process goes on under another id leaves no ENDED tab (note 34)" — pid continuity for any tab.
- `app/src/shell/Strip.test.tsx` › "after 60 s on another tab with no click, key or scroll, the window goes back to the pinned one" — subscribe at exactly 60 s; the trace says `why: "return"`.
- `app/src/shell/Strip.test.tsx` › "a click, a key or a scroll on the board starts the wait again; the setting changes it" — `follow.return_seconds: 90`; keydown and wheel restart.
- `app/src/shell/Strip.test.tsx` › "no return during a replay or while a screen is open" — covered → no subscribe.
- `app/src/shell/Strip.test.tsx` › "× on the pinned tab, once ended, unpins: no return (owner, 2026-12-09)" — `closeTab` unpins.
- `app/src/shell/Strip.test.tsx` › "the countdown shows the seconds the return fires on, and starts again on a key" — 60 → 59 → 60; hidden with a screen.
- `app/src/shell/Strip.test.tsx` › "the pop-up: unticking stops the return; the seconds change the wait; Go back now; Escape closes" — the dialog, the count waits while open, seconds saved on blur, Escape, Go back now subscribes.
- `app/src/shell/Strip.test.tsx` › "the return turned off in the pop-up: no countdown, no return; the pin stays" — `follow.return: false`.
- `app/src/shell/Strip.test.tsx` › "the row of tabs: 🏠 Home first and + last, with no session running (note 35)" — order; + opens Home; the Home row is current.
- `app/src/shell/Strip.test.tsx` › "h opens Home and again closes it; Escape leaves it; #key/home opens it (note 35)" — key, Escape, hash.
- `app/src/shell/Strip.test.tsx` › "in a focused files pane h is the file's versions, not Home (note 35)" — pane key wins.
- `app/src/shell/Strip.test.tsx` › "× on a running tab hides it; the board follows the other; Home brings it back (note 35)" — `hideTab`, the Home card says "(tab hidden)", a click unhides.
- `app/src/shell/Strip.test.tsx` › "a hidden session that ends leaves no ENDED tab (note 35)" — `hiddenTabs` emptied.
- `app/src/shell/Strip.test.tsx` › "a replay is a tab: ▶ current; a session tab leaves it, the ▶ tab brings it back at its speed (note 35, issue 2)" — `replay` frame with the tab's speed (10) on the tab click; a tab at speed 0 asks `paused: true`.
- `app/src/shell/Strip.test.tsx` › "× on a replay tab closes it; on the current one it goes back to live (note 35)" — subscribe to `returnTo`.
- `app/src/shell/Strip.test.tsx` › "paused, the strip says when the board catches up and how, with no count; a click catches up (note 38)" — the words and the click.
- `app/src/shell/Strip.test.tsx` › "a second window keeps its own pin and last session, follow.pin:w2 (note 10)" — scoped keys.
- `app/src/shell/Strip.test.tsx` › "at start a second window restores its own pin, not main's (note 10)".
- `app/src/shell/Strip.test.tsx` › "New window, in the app: the server is asked for a window on that session; this one stays (note 10)" — `shell new_window`.
- `app/src/shell/Strip.test.tsx` › "New window, in a browser tab: a tab on the board's own address, on that session (note 10)" — `window.open` with `session=`; no `shell` frame.
- `app/src/following.test.tsx` › "the strip says the board is paused, with no count; a click there catches up (note 38)" — same words from a pane click; no "pane" in the strip.
- `app/src/following.test.tsx` › "the_app_window_subscribes_nothing_before_the_list_and_the_settings" — nothing before both frames.
- `app/src/following.test.tsx` › "the_first_subscribe_is_by_id_when_a_session_runs" — `follow.last` or the newest; the trace `first subscribe` with `how`.
- `app/src/following.test.tsx` › "the_first_subscribe_is_any_when_nothing_runs" — the hub's `any`.
- `app/src/following.test.tsx` › "a window opened on a session subscribes it first, once (note 10)" — `startSession` wins over the pin and is cleared.
- `app/src/following.test.tsx` › "a window's first session that no longer runs gives way to the pin (note 10)".
- `app/src/App.test.tsx` › "disconnected: the strip says so with the last update" — "disconnected · last update 12s ago".
- `app/src/App.test.tsx` › "with recorded frames: the strip and the default layout's frames" — the strip's state words from the fixture.
- `app/src/shell/Strip.test.tsx` › "× on the pinned tab unpins before hiding it (changes.md B3)" — `hideTab` on the pinned session.
- `app/src/shell/Strip.test.tsx` › "with no session yet the strip says how to start: the menu in the app, the command in a tab" — on `none`: "Run `ccboard init`" in a browser tab; with `?app=1`, "Help → Install hook…" and no `ccboard init`.

#### Shares
- Settings keys `follow.pin`, `follow.last`, `follow.return`, `follow.return_seconds`, `follow.on_new_session`, `follow.on_session_end` (scoped `:<label>` for F-34) with F-24 (store) and F-51 (Settings rows read the same `RETURN_ON_KEY`, `RETURN_KEY`, `FOLLOW_CHOICES`).
- Store fields `live`, `liveKnown`, `liveChange`, `pinned`, `ended`, `stayed`, `asking`, `endedTabs`, `hiddenTabs`, `replayTabs`, `settingsLoaded`, `subs.main.replaying`, `subs.main.returnTo` with F-41 (apply.ts writes them, Strip reads and writes).
- UI store fields `home`, `startSession`, `returnLeft`, `pinPop`, `menu`, `screen`, `follow.main` with F-43, F-50, F-48.
- Frames `subscribe {sub:"main", session|any, history:"all"}`, `settings_put`, `log`, `shell new_window` with F-28/F-29 (PRO) and F-34 (SYS opens the window).
- Module exports imported elsewhere: `follow`, `followNewest`, `trace` by `app/src/lib/replay.ts:4` (F-27); `WORDS`, `elapsed` by `app/src/lib/summary.ts:5` (F-55); `WORDS`, `elapsed`, `follow`, `projectOf` by `Home.tsx:15` (F-43); `WORDS`, `projectOf` by `PaneMenu.tsx:26` (F-45); `FOLLOW_CHOICES`, `ON_*`, `RETURN_*`, `follow` by `Screens.tsx:36–44` (F-51/F-52); `followNewest` by `Shell.tsx:30` (F-50).
- `followsAny()`, `inApp()`, `liveSubscribe()` from `app/src/transport/live.ts` with F-40.
- `startReplay`, `closeReplayTab` from `lib/replay.ts` with F-27; `copyResume` from `lib/resume.ts` with F-55.
- `sendPaneKey(leaf, "catch_up")` with F-48 (the paused words' click).
- `hasLog(r)` from `store/types.ts` with F-41 (note 34).

#### Not covered
- Promise items with no test: the strip's `doing` text ("· $ uv run pytest") and its showing only while `working` or `needs_approval` (`Strip.tsx:933`); the "refused: open the address the server printed" words (`Strip.tsx:939–941`); the "No Claude Code session found…" words for `none` (`Strip.tsx:964–965`); the ⧉ copy-resume button on an ENDED tab (`Strip.tsx:542–552`; Home's card is tested, the tab's button is not); the `trace("shows")` content beyond its order; the ended-banner `trace("ended: stay")`.
- Pin return during Home: `usePinReturn`'s `covered` is `menu || screen != null || pinPop` (`Strip.tsx:739`), so Home does not stop the count; at 0 `follow(pinned)` runs but `home` stays true (`follow()` never touches `home`; a tab click does, `Strip.tsx:474`). The window is back on the pin under Home, with the countdown gone. Probably right (Home is "a view of the board", note 35) but inconsistent with every other follow from Home leaving it.
- Ended banner for a hidden tab: `hideTab` on the only running session leaves the board on it and opens Home (`Strip.tsx:622–624`). When that session then ends, apply.ts sets `ended` to it and removes it from `hiddenTabs` without an ENDED tab (`apply.ts:161–164`, `keptTabs` excludes hidden ids); the banner says "This session ended" under Home and the board shows a session with no tab at all, the very state the restore effect's comment says it avoids (`Strip.tsx:446–447`). Not tested; wrong by the comment's own reasoning.
- `answerNew("window")` in a browser tab: `takeToken` (`app/src/transport/ws.ts:13–26`) strips `token` from the address and keeps it in `sessionStorage`, so the opened URL carries no token; it works only because a `window.open`ed tab of the same origin starts with a copy of the opener's `sessionStorage` (HTML spec; "verify first" for Safari/WebKit). A blocked pop-up returns `null` with no notice. The test checks only `session=`.
- A replay tab × while that replay is on a second subscription: cannot arise; `startReplay` with `sub !== "main"` adds no tab (`lib/replay.ts:34–39`) and `closeReplayTab` reads only `subs.main.replaying` (`lib/replay.ts:67–73`).
- `follow()` clears `replaying` but not `returnTo` (`Strip.tsx:142–145`): a tab click during a replay leaves a stale `returnTo`; harmless because `startReplay` recomputes it when `replaying` is null (`lib/replay.ts:44–46`) and `backToLive` clears both. Not tested.
- Reconnect while `settingsLoaded` is still true from the last connection: `known` (`Strip.tsx:420`) turns true as soon as the first `live` list comes, before this connection's `settings` frame, so the restore reads the previous settings. Whether connect.ts resets `settingsLoaded` was not read here (hand-off to PRO/F-40). The order tests cover a fresh start only.
- `started()` when `on_new_session` is `switch` and two sessions start in one list: the last of `added` wins (`Strip.tsx:228`); the trace says so, no test.
- `endedOnBoard` under `switch` with the ended session also the pinned one: the window moves and the pin stays on an ended session; the countdown then returns the window to the ended session in 60 s (tested only the banner's `ask` branch for a pin; "switch: the window moves… a pin stays" checks `pinned` but not the later return).
- `NewSessionQuestion` and `EndedBanner` both in the strip at once (a new session starts in the same list that ends the board's, under `ask`): `useFollowPolicy` returns after `endedOnBoard` only under `switch` (`Strip.tsx:306–309`); under `ask` both the banner and the question show. Not tested.
- `firstSubscribe` when `saved` is the pin and the pin has been forgotten in the same effect: `saved` is computed before the forget (`Strip.tsx:442` vs 451–453) from `runs(pin)`, so a forgotten pin is never `saved`. Right.

#### Findings for changes.md
- Fixed (changes.md B3): `hideTab` unpins the pinned tab as `closeTab` does (`app/src/shell/Strip.tsx:637-639`), so the return to the pin no longer brings a hidden tab back within a minute: `Strip.test.tsx` › "× on the pinned tab unpins before hiding it (changes.md B3)".
- A hidden session that ends while on the board (the only running one) leaves the board on a session with no tab and the banner under Home — `app/src/shell/Strip.tsx:621–624` with `app/src/store/apply.ts:161–164`. Severity: nice to have (rare: × on the only tab).
- `Strip.tsx` is 976 lines holding two things: the follow policy (pure functions and hooks, `:27–396`, `:603–639`, `:733–768`) and the strip's UI (`:316–342`, `:410–599`, `:644–725`, `:773–976`). The policy is imported by `lib/replay.ts`, `lib/summary.ts`, `Home.tsx`, `PaneMenu.tsx`, `Screens.tsx`, `Shell.tsx`, so a UI change recompiles and risks the policy. Import cycle: `lib/replay.ts:4` imports `follow`, `followNewest`, `trace` from `shell/Strip`, and `Strip.tsx:12` imports `closeReplayTab`, `startReplay` from `lib/replay`. It works because both are used inside functions only, and breaks the moment either file uses the other at module level. Severity: should fix (split: `shell/follow.ts` for the policy and constants, `shell/Tabs.tsx` for `SessionRows`, `shell/Pin.tsx` for the pin's hook and components, `Strip.tsx` for the line, `EndedBanner`, `NewSessionQuestion`; `lib/replay.ts` then imports `follow.ts` only).
- `Strip` recomputes the project name by hand (`Strip.tsx:918`) instead of `projectOf` (`:45`). Severity: nice to have.
- The `live` list's `since` is read in `newestRunning` as "most recently active" (`Strip.tsx:632`), but the ask-banner's choice and the `switch` move use it while `followNewest`/`firstSubscribe` use `started` (`:345–353`). Two notions of "newest" in one file, both documented (SPEC 3.2 says "most recently active" for the ended case and "started last" for `F`). Not a bug; note for a reader.

#### Notes (interconnection)
`Strip.tsx` holds the follow policy (which session the board shows, the pin, the ended banner, the new-session question, hidden and replay tabs) and the strip's UI; six files import the policy from it, and `lib/replay.ts` imports from it while it imports `lib/replay.ts` (changes.md C1). It reads eleven board-wide store fields and writes six of them; `connect.ts`'s `FRESH` resets seven of those on every reconnect. Two notions of "newest" live here (`started` for `F` and restore, `since` for the ended case), both as SPEC says.

### F-43 Home (note 35)

<!-- BRD-2 -->

#### Promise
SPEC 3.2 ("🏠 Home first (a view of every session as a card in place of the panes: the running
ones with state, turn and cost, those ended today, older ones by search; key `h`, View → Home)");
DECISIONS 2026-12-10 note 35 (Home is a board-level view, not a screen; leaves stay mounted;
"Older" rows offer Replay only); help `10-start.md` "The strip" ("Home shows every session as a
card…"; "Copy resume command on an ended session's tab (⧉) or card").

Code-only: an "Ended today" card's **Open** adds a synthetic ENDED tab (`cwd` = the archive's
`project`, `has_log: true`) before following (`Home.tsx:56–72`); a running card shows "(tab
hidden)" (`Home.tsx:46`); "today" is the local day of `now` (`Home.tsx:149`); the cards' clock
ticks only while a session is `working` (`Home.tsx:148`).

#### Code (BRD)
- `app/src/shell/Home.tsx:17` `leaveHome` — `home: false`.
- `app/src/shell/Home.tsx:21` `RunningCard({r, now})` — project, state word and elapsed, turn, cost, title, "(tab hidden)"; `waiting` class for `needs_approval`/`needs_input`; click → `follow(r.id, …, "home")` and leave.
- `app/src/shell/Home.tsx:53` `ArchivedCard({r, open})` — project, local time (an Ended today card: when it ended, `last_update`; a row without it, and an Older card: when it started; issue 39), title, turns · cost; **Open** (today only: adds an `endedTabs` entry then follows), **Replay** (`startReplay(id, 0, …)`), **Copy resume command** (today only).
- `app/src/shell/Home.tsx:118` `Block({title, children})` — a `<section aria-label>` with "none" when empty.
- `app/src/shell/Home.tsx:132` `useNow(ticking)` — the 1 s clock while ticking.
- `app/src/shell/Home.tsx:143` `Home` — sends `sessions {query|null}` on each query change; "Running" from `live.filter(hasLog)`; "Ended today" kept from the no-query answer (`ended` state, `Home.tsx:156–166`); "Older" from a query's answer minus today's. A row is today's by `last_update`, else by `started` (`isToday`; issue 39: it went by the start).
- `app/src/layout/Board.tsx:91–94` and `:437` — leaves hidden (`display: none`) while `home`; `<Home />` drawn in the board.
- `app/src/shell/Shell.tsx:211–213` `boardKey("home")` toggles; `:166` `back` leaves Home after screens and before zoom.
- `app/src/shell/Strip.tsx:477–487`, `:588–596` — the 🏠 row and the + button.

#### Tests (BRD)
- `app/src/shell/Home.test.tsx` › "the running sessions as cards: one waiting stands out with its turn and cost" — `sessions {query:null}` sent on mount; `waiting` class, "turn 3", "$1.50", the title; a working card has no turn.
- `app/src/shell/Home.test.tsx` › "ended today lists today's row; older lists the other after a search" — today's row under "Ended today", not under "Older"; a query sends `sessions {query}`; the older row shows with Replay only; today's row stays. Since issue 39 the test sets the search's answer on `homeSessions`, which Home reads (it set `sessions`, the Sessions screen's rows), so "today's row stays while the search runs" is exercised; a test fix only, it passed before and after.
- `app/src/shell/home39.test.tsx` › "a session that started yesterday and ended today is under Ended today (issue 39)" — four rows at a set `now`: started and ended today, started 26 h ago and ended an hour ago, ended 26 h ago, and one with no `last_update` started today: the first, the second and the fourth are in the block, the third is not. "Older" after a search is not in it.
- `app/src/shell/home39.test.tsx` › "an Ended today card prints when the session ended, not when it started (issue 39)" — a session begun 2026-12-09 23:10 and ended 2026-12-10 00:40: the card says the second (the first before). › "an Older card still prints when the session started (issue 39)" — a control: passed before and after.
- `app/src/shell/Home.test.tsx` › "a click on a card shows that session on the board and leaves Home" — one `subscribe`; `home` false.
- `app/src/shell/Home.test.tsx` › "Open on an ended row keeps a tab for it and subscribes" — the synthetic `endedTabs` entry; subscribe; leave.
- `app/src/shell/Home.test.tsx` › "Copy resume command on an ended card puts the line in the clipboard (note 35)" — `cd '/Users/dev/docs' && claude --resume today1`; no subscribe.
- `app/src/shell/Home.test.tsx` › "a session that ended while Home was open keeps a card: ENDED, Open, Copy resume command (issue 5)", "an ended session the archive already lists has one card, not two; one that ended on an earlier day has none (issue 5)"; `Strip.test.tsx` › "a hidden session that ends leaves no ENDED tab (note 35)" also checks `endedSeen` (`store/apply.ts` `leftNow`, `seenEnded`: every session that left `live`, until it runs again; `Home.tsx` `EndedCard`). Not reached: `endedSeen` is the board's memory only, so a reload forgets it and the card comes back only as the archive's row.
- `app/src/shell/Strip.test.tsx` › "the row of tabs: 🏠 Home first and + last, with no session running (note 35)", "h opens Home and again closes it; Escape leaves it; #key/home opens it (note 35)", "in a focused files pane h is the file's versions, not Home (note 35)", "× on a running tab hides it; the board follows the other; Home brings it back (note 35)" — see F-42.

#### Shares
- Store field `sessions` (the `sessions` reply) with F-52 (the Sessions screen) and F-45 (the pane menu's "Replay an archived session…"): all three send `sessions` and all three read the same field.
- Store fields `live`, `hiddenTabs`, `endedTabs` with F-42; UI field `home` with F-42, F-50 (`back`), F-57 (`Board.tsx:93` hides leaves → `visible`).
- `follow`, `WORDS`, `elapsed`, `projectOf` from `Strip.tsx`; `startReplay`, `replayLabel` from `lib/replay.ts` (F-27); `copyResume` (F-55); `SessionRow` type from `Screens.tsx:993`.
- `localDay`, `localTime`, `money`, `parseTs` from `lib/format.ts` (F-54/format).

#### Not covered
- The 1 s clock (`useNow`) ticking only while a card is `working`: the test fixes `Date` but never advances it.
- "Ended today" with the Sessions screen open over Home: each asker has its own field since changes.md B6 (`store/apply.ts:114-126`: a `sessions` reply goes by its `req`'s prefix to `homeSessions`, `menuSessions` or the screen's `sessions`), so the screen's filtered answer no longer becomes Home's list. `Home.test.tsx` asserts the `home-` prefix on Home's ask and reads `homeSessions`; the routing in `applyFrame` has no test of its own.
- A `RunningCard` click for the session already on the board sends `subscribe` again (`Home.tsx:31–34`); `Strip.tsx:475` guards this. A re-subscribe with `history: "all"` reloads the session and bumps `generation` (panes reset). Not tested.
- **Open** on a today's row whose log Claude Code already removed: the subscribe fails server-side; the board keeps the synthetic ENDED tab and `follow.last` points at it; at the next start `lastOf` is not in `live` so it is skipped (`Strip.tsx:442`). Not tested; acceptable.
- Midnight: `today` is taken from `now`, which does not tick with nothing working (`Home.tsx:148–149`), so "Ended today" is yesterday's until something re-renders Home. Nice to have.
- The Home row's `current` class while a replay is on the board and Home open: `here` in the replay tab is `replaying === r.session && !home` (`Strip.tsx:557`), so Home is current and the replay tab is not. Right.

#### Findings for changes.md
- Fixed (changes.md B6): a field per asker. The `sessions` frame echoes the request's `req`, and `store/apply.ts:114-126` puts a reply into `homeSessions`, `menuSessions` or the screen's `sessions` by the `req`'s prefix (a reply without one is everyone's). `Home.test.tsx` asserts Home's prefix on its ask; the routing has no test of its own.
- `RunningCard` follows the board's own session again (`Home.tsx:31–34`). Severity: nice to have (guard `r.id !== current` as `Strip.tsx:475`).

### F-44 Two sessions side by side (note 17)

<!-- BRD-1 -->
_BRD-1: Two sessions side by side (note 17) — board half_

#### Promise
`docs/DECISIONS.md:800` (note 17): one store per subscription (`subs.main`, `s2`, `s3`…), every pane reading its leaf's; a leaf names its subscription in the layout; the pane menu puts a running or archived session in a pane; the strip, tabs, Home and screens stay main's; following and the place in time are per subscription. SPEC 3.2 (`docs/SPEC.md:122-127`): "Show another session here…", "Back to the main session", the title names that session's project, dimmed. SPEC 9.3 (`:688-690`): a leaf whose subscription the board no longer follows says "Show another session here… in the pane menu".
#### Code (BRD)
- `lib/subs.ts:13` `nextSub(taken)` — the lowest `sN` (N ≥ 2) not taken.
- `lib/subs.ts:19` `showHere(path, target, send, label)` — picks a name not in `subTargets` nor carried by any leaf of the tree; creates `subs[sub] = emptySub()` and `subTargets[sub]` before the first frame can come; sends `subscribe {sub, session}` or starts a replay (`startReplay(…, sub)`); sets the leaf's `sub`; nothing else moves.
- `lib/subs.ts:54` `backToMain(path, send)` — the leaf back to `main`; when no other leaf shows that `sub`: `unsubscribe {sub}`, `subTargets[sub]` and `subs[sub]` deleted (`endSub`). `dropUnshown(send)` does the same for every name in `subTargets` that no leaf carries; `layout/Board.tsx` calls it when the layout changes (issue 39; sweep 4, finding 3: a pane closed while it showed another session, a preset or a loaded layout that dropped its leaf left the subscription followed until the page was reloaded).
- `layout/Board.tsx:396` `useSubTargets()` — on each `connection === "open"`, re-sends `subscribe`/`replay` for every `subTargets` entry (the server forgets a client's subscriptions).
- `layout/Board.tsx:102` `targeted` — `sub === "main" || sub in subTargets`; `:188-235` the `PaneFrame` or the placeholder "Show another session here… in the pane menu".
- `layout/Board.tsx:185` `<SubContext.Provider value={sub}>` — the leaf names its subscription for every hook below it.
- `layout/Board.tsx:99,101,109` — `generation`, `selection`, `follow[sub]` read by name for the leaf's sub.
- `layout/Board.tsx:213` `requestHistory: (turn) => api.history(turn, sub)` — history on demand for that sub.
- `layout/Board.tsx:220-227` `setArgs` — keeps `sub` on the leaf when it is not `main`.
- `store/sub.ts:8-42` — `SubContext`, `useSub`, `getSub`, `setSub`, `subPatch` (F-41).
- `layout/tree.ts:6-11` `LeafNode.sub`, `:51-66` `parse` keeps `sub` matching `^s\d+$`, `:315` `setLeafSub`, `:324-333` `changeView` keeps the leaf's `sub`.
- `store/store.ts:197-202` `BoardState.subTargets` — what each subscription but `main` follows; not reset by a connection.
- `store/apply.ts:84-91` — `system` samples are the board's whichever subscription asked (note 17).
#### Tests (BRD)
- `linking.test.tsx` › "a leaf on another subscription shows its session; a click selects in it; a reconnect subscribes it again (note 17)" — web.json's frames re-labelled `sub: "s2"` fill the right leaf only; `.pane-sub` on that leaf; a click sends `select {sub: "s2"}` and sets `subs.s2.selection`, not main's; after `close()`/`connect()` the `subscribe sub:s2 session:web` is sent again.
- `linking.test.tsx` › "a scroll up in a pane on s2 pauses s2 only: the strip stays quiet; f catches up both (note 17)" — `follow.s2.paused` true with main unpaused and no `.strip-paused`; main's scroll shows it; `f` clears both.
- `store/apply.test.ts` › "a frame for a subscription lands in its store only; an unknown one changes nothing (note 17)" — routing by `sub`.
- `store/apply.test.ts` › "system samples are the board's, whatever subscription asked for them (note 17)" — the shared `system`.
- `store/sub.test.tsx` › "another subscription reads its own, and nothing when it has none yet" — `useSub` under `SubContext`.
- `layout/tree.test.ts` › "a leaf keeps the subscription it names; anything else is dropped (note 17)" — `sub: "s2"` kept, `3` and `"main"` dropped.
- `lib/follow.test.tsx` › "each subscription pauses and catches up on its own, with its own countdown (note 17)" — `pauseSub("s2")` and `pauseSub("main")` run separate countdowns.
- `lib/subs.test.ts` › "back to main stops the subscription's countdown and clears its following" — `showHere` gives `s2`, `pauseSub`; `backToMain` deletes `follow.s2` and sends `unsubscribe`; 25 s later nothing wrote the name back; the next session shown gets `s2` clean (changes.md B2).
- `layout/subs39.test.tsx` (issue 39) › "a pane closed while it shows another session gives that subscription up", › "a preset that drops the leaf gives its subscription up", › "a loaded layout without the leaf gives its subscription up" — each sends `unsubscribe {sub: "s2"}` (none was sent before); › "a subscription another leaf still shows stays when one of its panes closes" — a control: passed before and after.
- `lib/subs.test.ts` › "a leaf shown another session gives its previous one up first" — `subscribe`, `unsubscribe`, `subscribe` in that order; one target left, the new one (changes.md B2).
#### Shares
- `useBoard.subTargets` with F-45 (the layout carries `sub` on leaves; `showHere` reads the tree's names so a saved layout's `s2` is not reused) and F-40 (`useSubTargets` on `connection`).
- `useBoard.subs[sub]` / `SubContext` with every pane, F-46 (`useEdge` per sub), F-47 (`selection` per sub, `requestHistory(sub)`), F-48 (`useUi.follow[sub]`), F-26 (`openInEditor(…, sub)`), F-27 (`startReplay(…, sub)`).
- the `subscribe {sub, session}`, `unsubscribe {sub}`, `replay {sub}` ClientFrames with F-28 (the hub keeps subs per client).
- `shell/PaneMenu.tsx:332-397` (the two menu items, the running list from `useBoard.live`, the archived rows from `useBoard.sessions`) with F-45 and F-52.
- `shell/PaneFrame.tsx:121-150` reads `useSubName()` and the sub's `session.cwd` for the dimmed title — F-46.
#### Not covered
- `nextSub` has no unit test of its own (`lib/subs.test.ts` reaches it through `showHere`); the linking test seeds `subTargets`/`subs` by hand (`linking.test.tsx:295-298`). The placeholder branch (`targeted` false, `Board.tsx:230-235`) is never rendered in a test.
- A layout saved with `sub: "s2"` reopened (a reload: `subTargets` is in memory only): the leaf shows the placeholder (right, SPEC 9.3); `showHere` then hands out `s3` (`subs.ts:27-33`), leaving the placeholder leaf as it is until the user puts a session there. Right; untested.
- A `session` frame for `s2` after the leaf went back to main: `backToMain` deleted `subs.s2`, so `apply.ts:63-65` drops the late frame. Right; untested with a real frame (the `s9` test is the same path).
- A leaf on `s2` whose session ends: `endedNow`/`endedOnArrival` look at `subs.main` only (`apply.ts:356,368`); the leaf's title keeps the project name and nothing in the frame says the session ended (the pane's own `status` goes `not_running` where a pane shows it). SPEC 3.2 describes the banner for the strip's session only; note 17 is silent. Gap to raise with the owner (not a bug against the text).
- Two leaves on the same `sub`, one filtered: both read `follow[sub]`; the filtered leaf's `pause()` is a no-op (`Board.tsx:131-133`) and on `catch_up` both call `followSub(sub)` (`:147-149`), the filtered one not scrolling. Consistent with note 38; untested.
- `useSubTargets` re-subscribes a `session` target whose session ended during the disconnect: the hub's answer (an archived `session` with `status` not_running, or `none`/`error`) is applied to `subs.s2` as any other; untested.
#### Findings for changes.md
- Fixed (changes.md B2): `lib/subs.ts:59-81` `backToMain` ends the subscription's following with it (`followSub(sub)`, `follow[sub]` deleted) before it unsubscribes, so a session shown within 20 s under the same name no longer inherits the pause: `lib/subs.test.ts` › "back to main stops the subscription's countdown and clears its following".
- `layout/Board.tsx:230-235` the placeholder has no way in: the pane menu's "Show another session here…" acts on the focused leaf, and a placeholder leaf can be focused only by clicking it (no `onMouseDown` focus on the placeholder `div`, unlike `PaneFrame`'s `onFocus` at `:195`) or by Alt+arrows. Nice to have: make the placeholder a button that opens the menu, or focus on click.

<!-- BRD-2 -->
_BRD-2: Two sessions side by side (note 17) — shell half_

#### Promise
SPEC 3.2 ("A pane may show another session than the strip's (owner's note 17): **Show another
session here…** in its pane menu (a running one, or a replay of an archived one), **Back to the
main session** to undo; its title names that session's project, dimmed"); SPEC 9.1 (`subs`,
`useSub`); SPEC 9.3 (a leaf's `sub`); help `10-start.md` "Two sessions side by side".

#### Code (BRD)
- `app/src/shell/PaneMenu.tsx:332–335` — "Show another session here…" → step `session`.
- `app/src/shell/PaneMenu.tsx:336–347` — "Back to the main session", only when the focused leaf has a `sub`; runs `backToMain(focused, api.send)`.
- `app/src/shell/PaneMenu.tsx:369–388` — step `session`: one item per running session with a log (label = project, help = state word, `also` = id) → `showHere(focused, {session}, send)`; plus "Replay an archived session…" → step `archived`.
- `app/src/shell/PaneMenu.tsx:389–404` — step `archived`: one item per `sessions` row (label `replayLabel`, help title) → `showHere(focused, {replay, speed: 0}, send, label)`; the list is asked with `sessions {query:null}` when the step opens (`:237–240`).
- `app/src/shell/PaneFrame.tsx:121–124`, `:144–152` — `useSubName()`; a leaf not on `main` shows "· <project or sub>" dimmed with a title.
- `app/src/layout/Board.tsx:396–419` `useSubTargets` — resubscribes every `subTargets` entry on each connection (read for context).

#### Tests (BRD)
- `app/src/shell/PaneMenu.test.tsx` › "Show another session here… puts a running session in the pane; Back to the main session takes it out (note 17)" — `subscribe {sub:"s2"}`, the leaf's `sub`, `subTargets`; a second pane takes `s3`; back to main unsubscribes `s2` and deletes its state, `s3` stays.
- `app/src/shell/PaneMenu.test.tsx` › "a subscription a reopened layout still names is not given to another pane (note 17)" — `nextSub` skips names leaves carry.
- `app/src/linking.test.tsx` › "a leaf on another subscription shows its session; a click selects in it; a reconnect subscribes it again (note 17)" — the title's dimmed project, selection per sub, resubscribe (PAN/BRD-1 area; listed for the PaneFrame label).

#### Shares
- Store fields `subs[sub]`, `subTargets` with F-41; UI tree leaf field `sub` with F-45 (saved with the layout).
- `showHere`, `backToMain` from `app/src/lib/subs.ts` (BRD-1); `startReplay(…, sub)` (F-27); `replayLabel`.
- Frames `subscribe {sub:"sN"}`, `replay {sub:"sN"}`, `unsubscribe {sub}` with F-28.
- `SubContext`/`useSubName`/`useSub` from `store/sub.ts` with every pane (F-58…F-79).

#### Not covered
- "Show another session here…" on a leaf that already has a sub: `showHere` allocates a new sub and sets the leaf (`lib/subs.ts`), never unsubscribing the old one; the old `subTargets` entry stays and is resubscribed on every reconnect (`Board.tsx:396–419`). Sequence: show api in pane f (s2), show web in pane f (s3) → s2 still followed by the hub, no leaf shows it, "Back to the main session" on f ends s3 only. Not tested. Hand-off to BRD-1 (`lib/subs.ts`).
- Close pane (`closePane`, `ui.ts`) or a loaded layout dropping a leaf with a sub: nothing unsubscribes. Hand-off to BRD-1/STA.
- The archived step offers "Replay an archived session…" even when `sessions` is empty (then "nothing matches"); the step sends `sessions {query:null}` with no way to search. Not tested.
- The pane menu's step `session` lists only `live.filter(hasLog)`; an ENDED tab's session cannot be shown in a pane (only replayed). Not in the docs either way.

#### Findings for changes.md
- Fixed (changes.md B2): a leaf shown another session gives its previous subscription up first (`app/src/lib/subs.ts:20-29` `showHere` calls `backToMain`): `lib/subs.test.ts` › "a leaf shown another session gives its previous one up first".

#### Notes (interconnection)
A second subscription touches: the layout (`LeafNode.sub`, saved with it), the store (`subs[sN]`, `subTargets`), the leaf (`SubContext`), every pane's hooks (`useSub`), following (`useUi.follow[sN]`, timers in `lib/follow.ts`), the hub (one more client sub), and the pane menu. Three leaks when a leaf changes target (changes.md B2). The strip, tabs, Home, screens, `[`/`]`/`B` and copy-board act on `main` only; a leaf on `s2` is outside them by design.

### F-45 Layout: splits, dividers, resize, zoom, the pane menu, saved layouts and presets

<!-- BRD-1 -->
_BRD-1: Layout: splits, dividers, resize, zoom, the pane menu, saved layouts and presets — board half_

#### Promise
SPEC 9.1 (`docs/SPEC.md:625-627`): the tree model, draggable dividers (8 px hit area, min leaf 120×80 px), zoom. SPEC 9.3 (`:677-693`): the reference's JSON format, `split`/`size`/`first`/`second`, `view`, `args`, `sub`; unknown views render an empty frame "unknown pane: X"; `last` saved on every change; presets `one`, `two`, `four`, `eight`, `twelve`, `default`. SPEC E.1.5 (zoom hides, never rebuilds), E.6 "The pane menu" (add, change, move, close, save, load, reset), E.9.3 (keyboard resize 5 %), E.9.6 (presets rows-first). `docs/DECISIONS.md:132-136` (the UI store), the review B.5 (resize stops at the divider's 120 px). The code promises: sizes clamped 0.05–0.95 on parse (`tree.ts:48,74`), 0.1–0.9 on keyboard resize (`tree.ts:110,125-126`), leaves of the previous tool converted (`{"run": "ccview …"}`, `{"claude": true}` dropped, `tree.ts:49-50`), filters follow their view across layout changes (review BRD-3, `ui.ts:121-125`), `isPreset` guards `constructor` (review BRD-14, `tree.ts:177-180`), a hidden leaf keeps its last size (`Board.tsx:45-47`), `LAYOUT_WAIT_MS` 2000 before the default draws (`shell/Shell.tsx:35`, `ui.ts:65-69`).
#### Code (BRD)
- `layout/tree.ts:6,13,20,23` `LeafNode`, `SplitNode`, `LayoutNode`, `Path` ("f"/"s" steps).
- `layout/tree.ts:28` `fromCommand(run)` — `ccview <view> --bell --tail --no-status --idle N` → a leaf.
- `layout/tree.ts:51` `parse(raw)` — JSON → tree or null; sizes clamped; one usable side of a split becomes that side.
- `layout/tree.ts:80` `leaves(n)`, `:88` `nodeAt`, `:98` `withSize` (clamped 0.05–0.95), `:112` `resizeLeaf(n, path, axis, delta, minOf)` (the nearest split above on that axis; 0.1–0.9 and `minOf`), `:155` `PRESETS`, `:179` `isPreset`, `:190` `rects`, `:213` `readingOrder`, `:226` `focusFrom` (wraps in reading order at an edge), `:241` `neighbour` (strict), `:272` `replaceAt`, `:287` `splitLeaf`, `:305` `removeLeaf` (null for the last leaf), `:315` `setLeafSub`, `:324` `changeView`, `:336` `swapLeaves`.
- `store/ui.ts:19` `UiState` — `tree`, `layoutName`, `zoomed`, `focused`, `filters`, `filterOpen`, `menu`, `menuStep`, `pendingLayout`, `layoutWait`…; `:72` `initialUi` (the `default` preset, first leaf focused); `:108` `toggleZoom(path?)` (notices "zoomed · z shows every pane"/"every pane"); `:126` `followViews(old, tree, filters, filterOpen)`; `:156` `setLayout(tree, name?, focus?)` (first leaf focused unless `focus` given, nothing zoomed, filters follow); `:171` `closePane()` (the last pane stays with a notice).
- `layout/Board.tsx:32` `MIN_LEAF`, `:37` `splitMin(at, axis)` (the 120×80 as a share of the split on screen, from `[data-split]`), `:48` `useSize()` (ResizeObserver; 0×0 ignored), `:73` `Leaf` (measures, reads its sub, relays keys, the frame or the placeholder, the filter bar, the filter marker), `:303` `Divider` (pointerdown → window `pointermove`/`pointerup`, share clamped by `MIN_LEAF/total`), `:339` `Node` (a leaf or a split; under a zoom the part on the way fills and the other hides; no divider inside the zoom), `:422` `Board({sizes})` (the tree, Home over it, `useSubTargets`).
- `layout/Board.tsx:195-199` — `onFocus` sets `focused`; double-click on the title zooms; right-click opens the pane menu for that pane (E.9.4).
- `layout/Board.tsx:220-227` `setArgs` — a pane's own settings written into its leaf (`args`), with `sub` kept.
- `shell/Shell.tsx:145-146,349,390,408,426` (read for context, not reviewed): keyboard resize through `resizeLeaf`+`splitMin`, `layout_get`/`layout_put` under `scoped("last")`, `LAYOUT_WAIT_MS`.
#### Tests (BRD)
- `layout/tree.test.ts` › "the owner's layout loads and saves unchanged" — the reference's JSON round-trips; leaf paths `f`, `sf`, `ss`.
- `layout/tree.test.ts` › "bad trees are refused and sizes are kept sane" — `split: "sideways"` null; one side only → that side; size 7 → 0.95; `withSize` sets 0.3.
- `layout/tree.test.ts` › "presets" — counts 1, 2, 4, 8, 12, 6; `default`'s six views in order.
- `layout/tree.test.ts` › "focus moves to the neighbour" — right/down/up neighbours; left at the edge stays; `focusFrom` wraps in reading order and visits every pane once.
- `layout/tree.test.ts` › "leaves saved by the previous tool are converted" — `ccview commands --tail --idle 7 --no-status --project x` → args; `htop` null; `{claude: true}` dropped with its split.
- `layout/tree.test.ts` › "add, change, move and close panes (the pane menu)" — `splitLeaf` sides and paths, `changeView`, `swapLeaves`, `removeLeaf` to the sibling, the last leaf null, a split path left alone.
- `layout/tree.test.ts` › "keyboard resize: the focused pane grows on its axis (additions 9.3)" — ±0.05, the 0.9 cap, no split on the axis, the `minOf` clamp both ways (0.3/0.7), a split too small left alone, rows-of-columns.
- `layout/tree.test.ts` › "a leaf keeps the subscription it names; anything else is dropped (note 17)" — `parse` and `sub`.
- `store/ui.test.ts` › "move a pane: the filter stays with its view (BRD-3)" — swap keeps `filters` and `filterOpen` on the view.
- `store/ui.test.ts` › "change a pane's view: the new view starts without the filter (BRD-3)".
- `store/ui.test.ts` › "close a pane: its neighbour does not take its filter (BRD-3)".
- `store/ui.test.ts` › "split a pane: the filter goes with the pane into its half (BRD-3)".
- `store/ui.test.ts` › "two panes of one view: each keeps its own filter where it stays (BRD-3)".
- `App.test.tsx` › "zoom and back keep the tree" — `z` zooms the focused leaf, five leaves hidden, every split part on the way is 100 % and the other hidden, `Escape` restores the same tree object.
- `App.test.tsx` › "focus moves with Alt+arrows".
- `App.test.tsx` › "while zoomed, Alt+arrows move the zoom, and the title row's list picks a pane".
- `App.test.tsx` › "Ctrl+Alt+arrows resize the focused pane by 5 % (additions 9.3)" — 0.55 then 0.5; focus unchanged.
- `App.test.tsx` › "Ctrl+Alt+arrows stop at the 120 px a divider keeps (review B.5)" — a 400 px split clamps at 0.3 (`splitMin`).
- `App.test.tsx` › "the saved layout is loaded and changes are saved as last" — a `layout` frame named `last` draws its views.
- `App.test.tsx` › "the saved layout is asked for once connected, and never overwritten before" — `layout_get` only once open; no `layout_put` before the answer; a change saves after 600 ms; the echo does not move the focus.
- `App.test.tsx` › "a reconnect waits for the saved layout; the old one is not applied again (BRD-13)".
- `App.test.tsx` › "at startup no pane draws before the saved layout; then the saved one first (owner, 8b)".
- `App.test.tsx` › "at startup the server's no saved layout draws the default at once (owner, 8b)".
- `App.test.tsx` › "at startup with no answer the default draws after a while (owner, 8b)" — `LAYOUT_WAIT_MS`.
- `App.test.tsx` › "an unknown view shows an empty frame that says so" — "unknown pane: nope".
- `App.test.tsx` › "a click on a tile never zooms; a double-click on its title row does".
- `App.test.tsx` › "notices: zoom and copy say what happened, then go after 3 s" — `toggleZoom`'s two notices.
- `App.test.tsx` › "tile or full by the leaf's size" — `Shell sizes` fixes a leaf's size; `modeFor`.
- `lib/VirtualList.hidden.test.tsx` › "a hidden leaf keeps its last size, so a state pane does not fall to its tile" — `useSize` ignores 0×0.
- `layout/Divider.test.tsx` › "a cancelled drag stops moving the divider" — a drag to x 200 of 800 sets the split to 0.25; after `pointercancel` a further move changes nothing (changes.md B4).
#### Shares
- `useUi.tree`, `focused`, `zoomed`, `filters`, `filterOpen`, `menu`, `menuStep`, `pendingLayout`, `layoutName`, `layoutWait`, `home` with F-43 (Home hides the leaves), F-49 (filters by path), F-50 (keys act on `focused`), F-57 (`visible` from `hidden`/`windowVisible`), F-56 (the bridge reads `focused`/`zoomed`), F-80 (the page pane reads `zoomed`/`menu`/`screen`).
- `useBoard.layout`/`layouts` and the `layout_get`/`layout_put`/`layouts` frames under `scoped("last")` with F-24 (the `layouts` table), F-34 (`last:w2`).
- `LeafNode.args` (`setArgs`) with F-80 (the page's address) and F-60 (`LeafArgs` read in diffs' counters).
- `LeafNode.sub` with F-44.
- `PANES[view].manifest` (`tile`, `tileThreshold`, `timeline`) with F-46 (`modeFor`) and every pane.
- the `.leaf[data-path]`, `[data-split]`, `.vlist` DOM selectors with `shell/Shell.tsx` (`paneAction`, `splitMin`, the resize keys) and `shell/Strip.tsx:950-952` (the paused click) — a DOM contract between shell and layout.
#### Not covered
- `Divider` (`Board.tsx:310`): `Divider.test.tsx` covers a drag and its end by `pointercancel`; no test of the clamp at `MIN_LEAF` or of the pointer capture.
- `setLeafSub`, `isPreset` (`constructor`, `__proto__`), `rects`, `fromCommand` with an unknown flag, `parse` with `view` not a string and no `run` (returns null via `o.split` check) — untested directly (hash.test may cover `isPreset`: SYS/BRD-2).
- `followViews` when a view appears twice before and once after (count mismatch → by place) is tested; twice-to-twice with a swap of the two is not (`ui.ts:139-141` keeps by place, so swapping two commands panes leaves each filter where it was: arguably wrong, but unobservable since both show the same view).
- `useSize` with no `ResizeObserver` (tests) measures once (`Board.tsx:63`); the `sizes` prop overrides. Right.
- A `zoomed` path that the tree no longer has (a layout loaded from the server while zoomed): `Board.tsx:431` finds no node and passes `null`, but `useUi.zoomed` stays set; `setLayout` (`ui.ts:161`) resets it, and the Shell's layout frame handler uses `setLayout`. Right; untested.
#### Findings for changes.md
- Fixed (changes.md B4): `layout/Board.tsx:324-343` `Divider` prevents the default, captures the pointer and ends the drag on `pointercancel` as on `pointerup`, so a drag released where no `pointerup` reaches the window (over the web page pane's webview, outside the window) no longer leaves the divider following the mouse: `layout/Divider.test.tsx` › "a cancelled drag stops moving the divider".
- Three size clamps disagree: `tree.ts:74` and `:100` 0.05–0.95 (parse, `withSize`), `tree.ts:125-126` 0.1–0.9 (keyboard), `Board.tsx:318-320` `MIN_LEAF/total` only (drag, which can go below 0.05 on a wide board and is then re-clamped by `withSize` to 0.05: a 2000 px board cannot drag a pane under 100 px though `MIN_LEAF.w` says 120 is the floor — consistent by accident). Nice to have: one `clampShare(at, axis, share)`.
- `store/ui.ts:79` `followAgainSeconds: 20` and `lib/follow.ts:13` `FOLLOW_AGAIN_SECONDS = 20` are the same default twice (F-48). Nice to have.

<!-- BRD-2 -->
_BRD-2: Layout: splits, dividers, resize, zoom, the pane menu, saved layouts and presets — shell half_

#### Promise
SPEC Appendix E.6 "The pane menu" (the steps, the actions, "After any change the first pane is
focused unless the action names one"), "Close pane" (the last pane stays with a notice), SPEC 9.3
(`last` saved on every change; presets one, two, four, eight, twelve, default), SPEC 3.6 menu bar
(View → Layouts, Saved layouts…), help `10-start.md` "The pane menu" and "Layouts" (saving under a
taken name asks twice). DECISIONS 2026-12-10 4.3a (the Web page pane offered again).

Code-only: a layout name is `safeName`d to `[A-Za-z0-9_-]`, 60 chars (`PaneMenu.tsx:66–72`);
the name prompt starts empty when the current layout is `last` or `default` (`:457`); the
menu's filter also matches a view's id (`also`, `:87–88`); "Keys…" opens Settings; `#menu/…`
opens at a step; the saved-layout load is applied by the shell when the `layout` frame comes
(`pendingLayout`, `Shell.tsx:412–422`); the startup wait `LAYOUT_WAIT_MS = 2000` (`Shell.tsx:35`);
`last` is saved 500 ms after a change and only after it was read (`Shell.tsx:423–430`).

#### Code (BRD)
- `app/src/shell/PaneMenu.tsx:29` `VIEW_HELP` — one line per built-in view (review B.16 test enforces completeness).
- `app/src/shell/PaneMenu.tsx:58` `SIDES` — left/right/up/down with their words.
- `app/src/shell/PaneMenu.tsx:66` `safeName(name)`.
- `app/src/shell/PaneMenu.tsx:92` `List({items, placeholder, onBack})` — the filtered list: typing filters by label or `also`, arrows move, Enter runs, Escape → `onBack`; keeps the selected `li` in view.
- `app/src/shell/PaneMenu.tsx:161` `NamePrompt({initial, existing, onDone, onBack})` — the name box; a taken name (saved or preset) needs Enter twice.
- `app/src/shell/PaneMenu.tsx:211` `PaneMenu` — opens at `actions` or at `menuStep`; asks `layouts_list` on open; `add` (`splitLeaf`, focus the new leaf), `change` (`changeView`), `move` (`swapLeaves` or notify "no pane <dir> of this one"), `load` (saved → `pendingLayout` + `layout_get`; preset → `setLayout`), `save` (`layout_put`, `layoutName`); the steps' bodies; backdrop mousedown closes.
- `app/src/shell/Shell.tsx:152–161` `boardKey` `zoom`, `pane_menu`, `close_pane`; `:140–151` resize keys (`resizeLeaf`, `splitMin`); `:225–242` focus arrows, zoomed reading-order stepping.
- `app/src/shell/Shell.tsx:265–268` `runHashAction("layout")` → `setLayout(PRESETS[preset], preset)`; `:269–271` `"menu"` → `menu: true, menuStep`.
- `app/src/shell/Shell.tsx:342–357` — `layout_get scoped("last")` once per connection, `layout: null` reset; `:389–401` apply the saved `last` (or the default when `tree` is null), `layoutWait: false`; `:402–411` the 2 s fallback; `:412–422` `pendingLayout`; `:423–430` debounced `layout_put`.
- `app/src/shell/PaneFrame.tsx:78` `ZoomPick` — while zoomed, a `<select>` of every pane in reading order; `:131`, `:135–140` title row double-click → zoom, right-click → menu (Board wires them at `Board.tsx:196–199`).
- `app/src/store/ui.ts` `setLayout`, `closePane`, `toggleZoom`, `followViews` (STA; read for context).

#### Tests (BRD)
- `app/src/shell/PaneMenu.test.tsx` › "ctrl+p opens the menu; add a pane on a side, then change its view" — the help line with the current key; filter + Enter; the new pane focused (`fs`); "Change pane to…" omits the shown view.
- `app/src/shell/PaneMenu.test.tsx` › "move swaps with the neighbour, or says there is none" — notice; menu stays open; the focus moves with the pane.
- `app/src/shell/PaneMenu.test.tsx` › "ctrl+w closes the focused pane; the last pane stays; Escape closes the menu" — the last-pane notice; Escape goes back a step then closes; Escape anywhere closes.
- `app/src/shell/PaneMenu.test.tsx` › "save, load and reset layouts through the server" — `layouts_list` on open; `layout_put` with the safe name; `layoutName`; load lists saved then presets; `layout_get` then applied from the `layout` frame; a preset needs no server; Reset → `PRESETS.default`.
- `app/src/shell/PaneMenu.test.tsx` › "a right-click on a pane's title opens the menu for that pane (additions 9.4)" — `defaultPrevented`; focus moves to that leaf.
- `app/src/shell/PaneMenu.test.tsx` › "views are listed by their title, and every built-in one says what it is (review B.16)" — `VIEW_HELP` covers every non-user pane; the id finds the item.
- `app/src/shell/PaneMenu.test.tsx` › "the Web page pane is offered again (4.3a, owner 2026-12-10)".
- `app/src/shell/PaneMenu.test.tsx` › "saving over an existing layout asks twice (found 2026-12-01)" — alert text, no `layout_put` on the first Enter; a preset name is taken too; a fresh name saves at once.
- `app/src/shell/PaneMenu.test.tsx` › "the menu bar opens the pane menu at Save layout as… and at Load layout…" — `runHashAction({kind:"menu"})`.
- `app/src/shell/hash.test.ts` › "the actions do what their keys do" — `#layout/four` → `PRESETS.four`; `#key/pane_menu` opens the menu.
- `app/src/App.test.tsx` › "zoom and back keep the tree", "focus moves with Alt+arrows", "while zoomed, Alt+arrows move the zoom, and the title row's list picks a pane", "Ctrl+Alt+arrows resize the focused pane by 5 % (additions 9.3)", "Ctrl+Alt+arrows stop at the 120 px a divider keeps (review B.5)", "a click on a tile never zooms; a double-click on its title row does" — the shell's keys and `ZoomPick`.
- `app/src/App.test.tsx` › "the saved layout is loaded and changes are saved as last", "the saved layout is asked for once connected, and never overwritten before", "a reconnect waits for the saved layout; the old one is not applied again (BRD-13)", "at startup no pane draws before the saved layout; then the saved one first (owner, 8b)", "at startup the server's no saved layout draws the default at once (owner, 8b)", "at startup with no answer the default draws after a while (owner, 8b)" — the `last` read/save protocol and `LAYOUT_WAIT_MS`.
- `app/src/App.test.tsx` › "a second window reads and saves its own layout, last:w2 (note 10)" — see F-34.

#### Shares
- Frames `layouts_list`, `layout_get {name}`, `layout_put {name, tree}` and store fields `layouts`, `layout` with F-24 (store) and F-51's `ConfigFile` (Export… fetches every layout through the same `layout` field, `Screens.tsx:401–406`).
- UI fields `tree`, `focused`, `zoomed`, `layoutName`, `menu`, `menuStep`, `pendingLayout`, `layoutWait` with F-50 and STA.
- Layout name `last` scoped by window (`scoped("last")`, `Shell.tsx:349`, `:390`, `:426`) with F-34.
- `PANES` registry (`panes/registry.ts`) for the view list; `manifest.title` for labels, with F-56 (user panes appear as "your pane (<id>)").
- Hash ids `#layout/<preset>`, `#menu/save_layout`, `#menu/load_layout`, `#key/zoom`, `#key/pane_menu` with F-33 (`menu-actions.json`).

#### Not covered
- Loading a saved layout whose name is a preset's: `load()` prefers the saved one (`PaneMenu.tsx:268–276`); "Reset layout" is `load("default")`, so after a user saves a layout as `default` (allowed after the second Enter, `:191–192`) Reset fetches the user's layout, not the preset. Not tested; wrong.
- Saving as `last`: the server lists `last` among saved layouts (the Export test's `names: ["last", "work"]`), so it is "taken" and can be overwritten with two Enters, then overwritten again by the next autosave 500 ms later. Not tested; harmless but confusing.
- `pendingLayout` and the `layout` frame: `ConfigFile`'s Export… asks `layout_get` for every name; if a `pendingLayout` is set at that moment the matching frame applies the layout. Only reachable by opening the menu during an export. Not tested.
- The menu's `List` keys items by `item.label` (`PaneMenu.tsx:144`): two running sessions in same-named folders (`~/a/api`, `~/b/api`) or two archived rows with the same `replayLabel` (same project, same day: common) give duplicate keys. Not tested.
- Add pane when the focused leaf is zoomed: `setLayout` clears `zoomed` (`ui.ts`), so the board un-zooms. SPEC E.6 says "zoom is left" (ambiguous). Not tested.
- `#menu/save_layout` while a screen is open: `runHashAction` sets `screen: null` (`Shell.tsx:270`). `#key/pane_menu` behind a screen or Home does nothing since issue 39 (`covered`; `hash39.test.tsx`), so the menu no longer opens under the screen's dialog.

#### Findings for changes.md
- `List` item keys collide for equal labels — `app/src/shell/PaneMenu.tsx:144` `key={item.label}`. Evidence: the archived step's label is `replayLabel(id, project, started)` (`:391`), two sessions of one project on one day are identical; the live step's label is `projectOf(cwd)` (`:372`). React warns and the second item may not update. Severity: should fix (`also ?? label` as key, or an explicit `key` on `Item`).
- "Reset layout" can load a user layout named `default` — `app/src/shell/PaneMenu.tsx:349–352` with `:268–276`. Severity: nice to have (Reset should `setLayout(PRESETS.default, "default")` directly; and `NamePrompt` could refuse preset names outright).
- `PaneMenu` (479 lines) builds every step's items inside the component body on each render (`:287–462`); fine for now, but the `session`/`archived` steps belong to F-44 and could move to their own component when the menu grows. Severity: nice to have.

#### Notes (interconnection)
The tree (`layout/tree.ts`) is read by the shell's keys, the pane menu, the strip's catch-up click and the subs helper; the `.leaf[data-path]`/`[data-split]`/`.vlist` selectors are a DOM contract between `Shell.tsx`, `Strip.tsx` and `Board.tsx`. The layout name is scoped per window (`last:w2`, F-34). Three size clamps disagree (changes.md C4); a divider drag can stick (B4).

### F-46 The pane frame: edge, counters, tile or full, error boundary

<!-- BRD-1 -->
_BRD-1: The pane frame: edge, counters, tile or full, error boundary — board half (edge.ts, fit.ts)_

#### Promise
SPEC 3.2 "The panes" (`docs/SPEC.md:138-143`): a 3 px edge, neutral when quiet, accent when something arrived in the last 5 s, red when the pane holds a danger finding or something that needs the user; an alarm pulses three times. SPEC 3.2 "Tile or full view" (`:144-148`) and E.9.1. `docs/DECISIONS.md:142-147` (audit 3.2: "recent" for 5 s after a delta or live events for the pane's slices; snapshots and replay do not count; `alert(state)`; the unread dot). `docs/DECISIONS.md:466-472` (9.8: `fit`, `TITLE_ROW` 24 px, blocks are estimates, "…" through a context). `RECENT_MS` 5000 is the code's constant (`edge.ts:10`).
#### Code (BRD)
- `lib/edge.ts:15` `useLastChange(module)` — the newest `changed[slice]` over the manifest's slices, of the leaf's subscription.
- `lib/edge.ts:24` `useEdge(module, focused, now)` — `recent` for `RECENT_MS` after `last` (one timer), `alert` from `module.alert(sub)`, `unread` = data since the pane was last focused (`seen`).
- `lib/fit.ts:7` `TITLE_ROW`, `:9` `Block` (`h` or `h(w)`, `min`), `:23` `fitHeights(size, blocks)` (the first block always; stops at the first that does not fit; `min` rows first, the rest of the room after), `:46` `fit`, `:52` `More` context, `:56` `ShowsMore({when})`, `:65` `present`.
- `layout/Board.tsx:176` — `useEdge(PANES[view], focused || zoomed)` feeds `edge`/`unread` to `PaneFrame`; `:126` `tile = modeFor(view, size) === "tile"`.
- `store/apply.ts:245,261` — what bumps `changed`: live `events` (not replay), a `state` with deltas (not a snapshot).
- `shell/PaneFrame.tsx:65` `modeFor(view, size)` (read for context): `tile: false` or no threshold → full; else by `tileThreshold`.
#### Tests (BRD)
- `App.test.tsx` › "the edge: accent for 5 s after live data, red on alert, unread dot" — the clock set to the frames' `NOW`; quiet; a snapshot stays quiet; a delta → `edge-recent`; after 5001 ms quiet; `alert` → `edge-alert`; the unread dot on an unfocused pane after a delta, gone when focused.
- `App.test.tsx` › "a list pane (tile: false) is its full view at any size (additions 9.1)" — `modeFor` full at 10×10.
- `App.test.tsx` › "tile or full by the leaf's size" — 299 wide → tile; 300×200 → full; the full view renders at 800×600.
- `App.test.tsx` › "a pane that throws is isolated" and › "a failed pane recovers when its view changes; a counter that throws is isolated (BRD-17)" — the error boundary (PaneFrame, read for context).
- `lib/fit.test.ts` › "fit: the blocks that fit from the top, the first always" — thresholds at 60/80/279/280; a height by width.
- `lib/fit.test.ts` › "fit: nothing after the first block that does not fit; a min lets a list in" — `min` lets the block after a long list in; `fitHeights` gives the list what is left (140).
#### Shares
- `SubState.changed` (written at `apply.ts:245,261`) with F-41; the manifest's `slices` (which may name `"events"`, `"status"`, `"session"`, `"system"`) with every pane.
- `PaneModule.alert(sub)` with F-58 (commands: an approval or a dangerous running command) and F-65 (questions) — the two panes that set the red edge.
- `useUi.focused`/`zoomed` with F-45 (the "seen" time resets when focused or zoomed).
- `More`/`ShowsMore` with F-67, F-73, F-74, F-71, F-65, F-75 (the state panes that `fit`).
- `edge-alert` pulse: `shell/shell.css:260-264` (`animation: edge-pulse 0.5s ease-in-out 3`), outside these files (BRD-2).
#### Not covered
- `useEdge` after a session switch: `applySub` resets `changed: {}` (`apply.ts:194`), so `last` is 0 and nothing is unread until the first delta; `seen` (`edge.ts:42`) keeps the old time. Right; untested.
- The accent on a `state` with `deltas: []` (F-41 Not covered).
- `useEdge` on a leaf showing `s2`: `changed` is per subscription, so a delta on main leaves s2's edge quiet. Right by construction; untested.
- `ShowsMore` with two views racing (one unmounting while another mounts under the same `More` provider): the unmounting one's cleanup `set(false)` may run after the new one's `set(true)` within the same commit (React runs cleanups before new effects in a commit, so it does not). Right.
- `fitHeights` with `size.h < TITLE_ROW` (`left` negative): the first block is still chosen with `got = need` (`fit.ts:32-33`), so a tiny pane shows the first block clipped. By design ("the first always"); tested at `at(10)`.
#### Findings for changes.md
- None; `edge.ts` and `fit.ts` are small and tested. The DOM contract `data-view`/`edge-*` class names between `PaneFrame` and the tests is the only coupling.

<!-- BRD-2 -->

#### Promise
SPEC 3.2 ("The panes… Each pane has a frame: a 3 px coloured edge on the left and a title row
with the pane's name and its own counters. The edge is neutral… accent… red…"; "Tile or full
view"; "Zoom… double-click a title row"), SPEC 9.2 ("A pane that throws is caught by
`PaneFrame`'s error boundary: the frame shows 'failed · reload'… The error goes to the browser's
console"), SPEC E.9.1 (`tile: false` → full at any size; `modeFor`), SPEC 9.3 ("Unknown views
render an empty frame titled 'unknown pane: X'"), E.9.1 "the pane's title row ends with '…'"
(`More`), DECISIONS BRD-17 (a counter that throws is the title's failure; keyed by view).

Code-only: the unread dot "●" with the title "new since you last looked" (`PaneFrame.tsx:153–158`);
`ZoomPick` numbered in reading order (`:78–102`); the counters' fallback is "!" (`:166–171`).

#### Code (BRD)
- `app/src/shell/PaneFrame.tsx:16` `Boundary` — the error boundary; `componentDidCatch` logs `[ccboard] pane <name> failed`; "failed · reload" or a given fallback.
- `app/src/shell/PaneFrame.tsx:52` `FrameProps` — view, size, edge, unread, pane props, title callbacks.
- `app/src/shell/PaneFrame.tsx:65` `modeFor(view, size)` — `"tile"` for an unknown view; `"full"` when `tile === false` or no threshold; else by `tileThreshold`.
- `app/src/shell/PaneFrame.tsx:78` `ZoomPick` — the zoomed pane's `<select>`.
- `app/src/shell/PaneFrame.tsx:104` `PaneFrame` — `edge-<edge>` and `focused` classes, `data-view`, `data-mode`; the title row (name, sub label, unread dot, counters in a `Boundary`, "…" from `More`, `ZoomPick` when zoomed); the body in a `Boundary` keyed by view with `More.Provider`.
- `app/src/layout/Board.tsx:176` `useEdge(PANES[view], focused || zoomed)` → `edge`, `unread` (lib/edge.ts, BRD-1); `:189–199` the `PaneFrame` call with `key={generation}`.

#### Tests (BRD)
- `app/src/App.test.tsx` › "a pane that throws is isolated" — `.pane-failed` for the thrower; the other pane draws.
- `app/src/App.test.tsx` › "a failed pane recovers when its view changes; a counter that throws is isolated (BRD-17)" — body draws though the counter threw; Change pane to… clears "failed".
- `app/src/App.test.tsx` › "a list pane (tile: false) is its full view at any size (additions 9.1)" — `modeFor`.
- `app/src/App.test.tsx` › "tile or full by the leaf's size".
- `app/src/App.test.tsx` › "the edge: accent for 5 s after live data, red on alert, unread dot" — `edge-quiet`/`edge-recent`/`edge-alert`; the dot appears for an unfocused pane and goes when focused.
- `app/src/App.test.tsx` › "an unknown view shows an empty frame that says so" — "unknown pane: nope".
- `app/src/App.test.tsx` › "while zoomed, Alt+arrows move the zoom, and the title row's list picks a pane" — `ZoomPick` options and change.
- `app/src/App.test.tsx` › "a click on a tile never zooms; a double-click on its title row does".
- `app/src/shell/PaneMenu.test.tsx` › "a right-click on a pane's title opens the menu for that pane (additions 9.4)".
- `app/src/linking.test.tsx` › "a leaf on another subscription shows its session; a click selects in it; a reconnect subscribes it again (note 17)" — the sub label.

#### Shares
- `PANES[view].manifest` (`title`, `tile`, `tileThreshold`, `slices`), `module.Tile`/`Full`/`Counters` with every pane (F-58…F-81) and F-56 (`userPanes` re-render hook at `PaneFrame.tsx:114`).
- `Edge` type and `useEdge` from `lib/edge.ts`; `More` context from `lib/fit.ts` (the state panes' "…") with F-67, F-73, F-74, F-71.
- `PaneProps` from `panes/types.ts`; `useSub`, `useSubName` from `store/sub.ts` with F-44.
- UI fields `tree`, `zoomed`, `focused` with F-45.

#### Not covered
- The "…" (`more`) state lives in `PaneFrame`, which is not remounted on Change pane to… (the Board keys the frame by `generation`, not view): a state pane that set `more = true` then changed to a list pane leaves "…" in the title until something calls `setMore(false)`. `ShowsMore` (lib/fit.ts) sets it on each render of the state pane only. Sequence: cost tile too small (…) → Change pane to… commands → "…" stays. Not tested; wrong (small).
- `Boundary` "reload" button: `setState({failed:false})` re-renders the same pane; a pane that throws on every render fails again at once with no limit. Not tested; acceptable.
- The counters' `Boundary` fallback "!" has no reload. Not tested.
- The edge's "pulses three times" on an alarm (SPEC 3.2) — CSS only; nothing in the frame or tests checks a pulse.
- `modeFor` with a `tileThreshold` and `tile` undefined but no `Tile` component: `View = module.Tile || module.Full` falls back to Full at tile size (`PaneFrame.tsx:125`). Right; not tested here (pane tests cover it per pane).

#### Findings for changes.md
- The title's "…" can outlive the view it came from — `app/src/shell/PaneFrame.tsx:116`, `:176–180`, `:189` (the `More.Provider` and `more` state are per frame, the view is keyed only in the two `Boundary`s). Severity: nice to have (reset `more` in an effect on `view`).

<!-- PAN -->
_PAN: The pane frame: edge, counters, tile or full, error boundary — the pane half_

#### Promise
SPEC 9.2 (`PaneModule`: Counters "3 ✗", `alert` turns the edge red); SPEC 3.2 edge rules via
`lib/edge.ts`; Appendix D tile lines; E.9.1 list panes have no tile; DECISIONS 2026-12-02
9.8 (`size` with the title row; `fit`; "…" through the `More` context).
#### Code (PAN)
- `app/src/shell/PaneFrame.tsx:65-74` `modeFor` (BRD-owned; read for the contract): `tile: false` or no threshold → full; else tile when smaller in either dimension. `:161-175` renders `module.Counters` in its own `Boundary`; `:189-191` `More.Provider` → the "…" counter.
- `app/src/lib/edge.ts:16-21, 30` the edge lights from `manifest.slices` (`s.changed[name]`) and `module.alert?.(s)`.
- `app/src/lib/fit.ts` (`fit`, `fitHeights`, `present`, `ShowsMore`, `TITLE_ROW` 24) used by questions, cost, git, context, system, notes.
- Counters: commands `index.ts:11-16` ("N ✗" of error/denied); diffs `:104-115` ("N files · side by side", `LeafArgs.side`); todos `:71-79` ("done/total"); errors `:147-150` (unseen count, `useAck`); files `:71-75` ("N changed"); cost `:122-145` (total · context % · "N % of today"; sends `spend` when a budget is set); tests `:70-81` ("P ✓ F ✗" of the last parsed run); tasks `:113-128` ("N ◐ M ✗", failures not acked); web `:71-74` (count); git `:88-94` ("N uncommitted"/"clean"); agents `:105-115` ("N running · M done").
- `alert`: commands `index.ts:19-24` (`needs_approval`, or a running `Danger` call); errors `:410-414` (a `danger` or `secret` entry); questions `:179-187` (`needs_approval`, `needs_input`, or an open question). No other pane defines one.
- `timeline: false`: todos, questions, cost, files, tasks, git, context, system, notes, history, page, plot, approvals, runner, snake, a user pane whose manifest says so (`userPanes/index.tsx:450-452`, changes.md B9; agents until changes.md B10).
#### Tests (PAN)
- Counters: commands › "at tile size: the full list, failures only works; the title's counter" (`.pane-counters` is "2 ✗"); tasks › "at tile size: the full view, the running task; the title's counter"; tests › "at tile size: the full view, the head; the title's counter"; web › "at tile size: the full view, the fetch with its link; the count"; agents › "the agent calls, two running; the counters; first and last lines; click selects (phase 9.4a)"; cost › "the title row shows today's share of the daily budget, only with one set (9.10c)"; diffs › "v shows the changes side by side and back; the choice is kept with the leaf (phase 9.4c)" (title says "side by side").
- alert: errors › "a danger finding turns the edge red". Commands' and questions' `alert` have no test in PAN files (BRD's `edge.test` may; not read).
- fit: cost › "by priority, as many blocks as fit; '…' when one is left out (9.8c)"; system › same title; git › "26 uncommitted files: the list scrolls and the commits still show (PAN-11)"; questions › "a question answered twice is listed twice, with no repeated key (PAN-19)".
#### Shares
- `manifest.slices` → `s.changed[name]` with F-41 (STA/BRD set `changed`).
- `LeafArgs` context (`lib/paneKeys.ts:9`) with F-45 (the leaf's `args`) for diffs' counter.
- `spend` frame from cost's `Counters` with F-16.
- `ack:<pane>:<session>` with F-24 (`lib/ack.ts:13-14`) for errors' and tasks' counters.
#### Not covered
- `alert` for commands and questions: untested here.
- A Counters component that sends frames (cost): a board with two cost panes sends `spend` twice per cost change. Not tested.
- Slices a pane reads but does not declare never light its edge (see the compliance table).
#### Findings for changes.md
- Declared-vs-read slice mismatches (table below): commands reads `diffs` (`Full.tsx:242`), notes reads `turns` (`notes/index.tsx:38`), agents reads events (`:151` via `fullOutput`), tests reads events (`tests/index.tsx:123`), errors/context read `s.skipped` (not a slice). Consequence: the edge and unread dot miss those changes. Should fix for notes/commands (declare them) — or accept and document.
- `system` declares `"system"`, which is not in `SLICES` (`store/types.ts:228-242`); `useLastChange` reads `s.changed["system"]` — whether anything sets it is STA/BRD's to say. Hand-off.

### F-47 Selection and jump: click, `[` `]`, history on demand in a pane

<!-- PRO -->
_PRO: Selection and jump (hub half: `select` broadcast)_

#### Promise
SPEC 8 step 5 (the server broadcasts `select` to every other client on that session); PROTOCOL.md `select{sub, turn, call?, file?, seq?, src?}` → `select{…, origin}`; review PRO-10 (every entry on the same log, not only the same key).
#### Code (PRO)
- `hub.rs:878-910` `handle` `Select` — `key_for` (unknown sub → nothing); `origin = "c<id>"`; the follower's log path → `entries_on(path)` (every live or replay entry on that log), else the key alone; `broadcast(key, skip: Some(id), Select{sub: <their sub>, …, origin})` per key.
- `hub.rs:1078` `entries_on`.
- `frames.rs:93-110` `ClientFrame::Select`, `frames.rs:584-601` `ServerFrame::Select`.
#### Tests (PRO)
- `tests/hub.rs::select_goes_to_every_other_client_on_the_session` — a's select on `main` reaches b as `sub: other, turn 2, file /x.py`; nothing back to a.
- `tests/hub.rs::two_targets_on_one_session_share_selections_and_notify_once` — a (project) → b (pinned by path, another entry) gets `sub: pinned, turn 2`; nothing back to a.
#### Shares
- `Entry.follower.session().path` (F-28) as the identity of "the same session"; the `select` frame with the board's F-47/F-48 (soft selection is never sent, note 38).
#### Not covered
- `skip` is by client id (hub.rs:900): a client with two subs on the same session (note 17's s2 pane) does not see its own selection on its other sub; whether the board wants that is BRD's. Not documented.
- `select` on a sub whose entry has no follower yet → `keys = [key]` → the entry's other subscribers (also without a session) get it. Harmless, untested.
- `turn` is not checked against the session (any u32); fine.
- Two replays of one session by two clients cross-select (same path) even at different places in time; untested, arguably wrong for replays (the other client may not have reached the turn).
#### Findings for changes.md
- Replay-to-replay / replay-to-live select crossing via `entries_on` (nice to have, product call): `hub.rs:892-898` does not exclude entries with `pace`.

<!-- BRD-1 -->
_BRD-1: Selection and jump: click, `[` `]`, history on demand in a pane — board half_

#### Promise
SPEC 3.2 "Selection" (`docs/SPEC.md:155-158`), E.1.2 (what a selection is: `{turn, call?, file?, seq?, src/origin}`; `[`/`]`; "turn N is not in this session"), E.1.3 (where a selection made elsewhere lands: the last entry at or before `seq` that the pane accepts, the start of the turn from the turns pane; the pane that made it does not move; the board pauses), E.1.4 (tiles follow). E.3 (history on demand: `history {turn}`, a chunked answer, review 2026-12-02 at `docs/DECISIONS.md:474-476`; review PRO-9: the answer names its turn). `docs/DECISIONS.md:798` (note 38: a soft selection from a scroll, never sent). The code promises: `FLASH_MS` 1500 (`jump.ts:10`), a 10 s timeout on `history` (`history.ts:10`), `landingNear` (the last entry before a turn the pane has nothing of, the owner 2026-12-01, `jump.ts:137-138`), lists not in log order land by `seq` (review PAN-23, `jump.ts:29-30`).
#### Code (BRD)
- `lib/jump.ts:19` `landing(items, sel, accepts, exact)` — the index: `exact` first; else by `seq` within the turn; no `seq` or `src === "turns"` → the first of the turn by `seq`.
- `lib/jump.ts:60` `useJump(items, selection, accepts, exact)` — `reveal`, `flash` (for `FLASH_MS`), `missing`, `mine(sel)`; a selection equal to what `mine` announced is this pane's own and does not move it (review BRD-10 by key `turn:seq:call:file`).
- `lib/jump.ts:108` `userTop(items, selection, mine, place)` — a VirtualList `onUserTop` for a reading pane: `mine({turn})` then `place(turn)` unless already the board's turn.
- `lib/jump.ts:125` `currentOf(items, landed, cursor)` — the entry the keys act on.
- `lib/jump.ts:139` `landingNear(items, sel)` — the newest entry before the turn, by turn then `seq`.
- `lib/jump.ts:160` `isSelected(sel, turn, call, files)` — by file, else call, else turn.
- `layout/Board.tsx:158` `select` — `setSub(sub, {selection: {src: view, …sel, origin: me}})` and `send select {sub, …}`.
- `layout/Board.tsx:166` `place(turn)` — `driveSub(sub, me)`; a soft selection `{turn, soft: true, src, origin: me}` unless the turn is already the board's; nothing sent.
- `layout/Board.tsx:139-143` — a selection from elsewhere pauses a timeline leaf (not tiles: `pause` checks `linked`).
- `layout/Board.tsx:213` — `requestHistory(turn)` for the leaf's `sub`.
- `transport/history.ts:6` `requestHistory(transport, turn, sub, wait)` — sends `history {sub, turn}`; gathers `events` frames with `history: true`, this `sub`, this `turn` (or by the events' turn for an older server) until `more` is false; `[]` after `wait` ms.
- `store/apply.ts:279` `applySub` case `select` — another client's selection into `selection` (origin: its client id); `:241` history answers skipped by the store.
- `store/store.ts:23` `interface Selection` — `turn`, `call`, `file`, `seq`, `src`, `origin`, `soft`.
- `lib/older.tsx:18,33` `olderThanKept`, `useTooOld` — "turn N is older than this pane keeps" when a jump goes below a capped slice's oldest entry; `:47` `OlderNote`.
- `lib/TurnBar.tsx:39` `TurnBar`, `:20` `TurnHead`, `:7` `usePreview` — the rule between turns and the sticky head; a click selects the start of the turn.
- `lib/VirtualList.tsx:88-93` — `reveal`/`revealKey` scroll to the landed row; `:136` the `flash` class.
#### Tests (BRD)
- `lib/jump.test.tsx` › "the last entry at or before the clicked line, else the start of the turn" — `landing` by `seq`, no `seq`, from `turns`, a missing turn, `landingNear`, the `accepts` filter.
- `lib/jump.test.tsx` › "useJump: another pane's selection scrolls and flashes for 1.5 s; its own does not" — reveal and flash 3; a missing turn lands near and `missing`; the flash ends after `FLASH_MS`; `mine` then the same selection → no reveal.
- `lib/jump.test.tsx` › "useJump: a later selection from elsewhere with the same content lands (BRD-10)".
- `lib/jump.test.tsx` › "a list not in log order (errors, grouped by kind) lands by seq, not by place (PAN-23)".
- `transport/history.test.ts` › "an empty answer for one turn never resolves another turn's request" — two requests, answers matched by `turn`.
- `App.test.tsx` › "[ and ] move the selection and tell the server" — with none, `[` → the last turn (3), then 2; `]` ×2 → 3; four `select {sub: "main", turn, src: "turns"}` frames.
- `App.test.tsx` › "a turn the session does not have says so" — "turn 12 is not in this session".
- `App.test.tsx` › "a selection reaches every pane".
- `App.test.tsx` › "b bookmarks the selected entry with a label, B lands on the next one" — `B` sets `selection {turn: 3, seq: 42, src: "marks"}`.
- `linking.test.tsx` › "an answer clicked in messages: commands lands on the last command before it" — `selection {turn 1, seq 23, src messages}`; `toolu_shot` flashes, gone after 1600 ms.
- `linking.test.tsx` › "a command clicked: messages lands on the note before it, shown though notes are off".
- `linking.test.tsx` › "a file clicked in files: diffs highlights every change of it; diffs back to files".
- `linking.test.tsx` › "a turn without file changes: diffs says so".
- `linking.test.tsx` › "g selects the focused pane's entry like a click" — `sync` → `{turn 3, call toolu_sed, src commands}`.
- `linking.test.tsx` › "tasks: the task a clicked line started flashes, even when finished ones are hidden".
- `linking.test.tsx` › "to-dos: the items that changed in the selected turn flash".
- `linking.test.tsx` › "small list panes are their full view: a click on a turn selects it (additions 9.1)".
- `linking.test.tsx` › "a wheel scroll in messages sets the board's turn softly: turns highlights it, nothing is sent; a click still is (note 38)" — `selection {turn 3, soft: true, src: messages}`, no `select` frame; a click sends one.
- `linking.test.tsx` › "catching up forgets the turn a scroll placed, so turns stops highlighting it; a clicked turn stays (issue 6)" — `f` after a wheel scroll: `selection` null, no `.turn-line.selected`; after a click, `f` keeps the turn (`lib/follow.ts` `followSub`).
- `lib/VirtualList.reveal.test.tsx` › "a new selection on the same row reveals it again; a render alone does not (BRD-4)".
#### Shares
- `SubState.selection` (per subscription) with F-41, F-42/F-50 (the Shell's `[`/`]`/`B`/search jump write `main`'s: `shell/Shell.tsx:46,108,517`), F-48 (a selection pauses the board), F-49 (`useFind` drops its place on a new selection), every pane (`PaneProps.selection`, `select`, `place`).
- the `select` ClientFrame/ServerFrame with F-28/F-29 (the hub broadcasts to the other clients).
- the `history` ClientFrame and `events {history: true, turn, more}` with F-07 (the follower's history on demand) and F-29.
- `BoardApi.history(turn, sub)` (`main.tsx:38`) with F-59, F-68, F-78 (messages, tests, agents call `requestHistory`), F-58 (commands' `data.ts`), F-56 (the bridge).
- `lib/follow.ts` `drivers` through `place` → `driveSub` with F-48.
#### Not covered
- `requestHistory`'s timeout (`[]` after 10 s), the chunked answer (`more: true` then false), the older-server path (`f.turn === undefined`, matched by the events' turn) and a `history` sent while disconnected: none tested here.
- `userTop` has no unit test (the "wheel scroll in messages" linking test drives it end to end once).
- A `select` frame from another client for a sub this board has: `apply.ts:279-289` sets `selection` with `origin` = that client's id; every timeline leaf then pauses (`Board.tsx:139-143`) and jumps. Right by E.1.3 ("a selection arriving from another pane"); untested. For a sub this board lacks: dropped at `apply.ts:63-65` (the `s9` test covers the path with a `state` frame).
- `userTop` checks `selection?.turn === turn` on the render-time prop while `place` checks `getSub(sub).selection?.turn` live (`Board.tsx:169`): if the board's turn changed between the render and the scroll event, `mine` was called and `place` returned early, leaving `own.current` set to a `turn:::` key; the next hard selection of that turn from another pane (a turns-line click) would be taken as this pane's own and not move it (the BRD-10 class). Narrow (a stale render during a wheel burst); no test.
- `[`/`]`, `B` and a search hit set `subs.main.selection` (`Shell.tsx:46,108,517`) whatever leaf is focused; a focused leaf on `s2` is not moved by `[`/`]`. Not in SPEC either way; note 17 says the place in time is per subscription. Hand off to the Shell reviewer (nice to have).
#### Findings for changes.md
- `lib/jump.ts:88-93` the flash effect depends on `[selection]`: a soft selection from another pane's scroll (every few rows while the user scrolls) re-flashes this pane's landed row on each new `selection` object, so a reading pane next to the one being scrolled blinks continuously during the scroll. Nice to have: skip the flash for `selection.soft`.
- `transport/history.ts:23` adds an `onFrame` listener per request and removes it on answer or timeout; a burst of `[` presses (each a `history` request when the turn is off screen) keeps up to N listeners for 10 s each. Bounded; nice to have.

<!-- BRD-2 -->
_BRD-2: Selection and jump: click, `[` `]`, history on demand in a pane — shell half_

#### Promise
SPEC 3.2 "Selection" (`[` and `]` move the selection one turn back or forward in every pane);
SPEC E.1; help `10-start.md` "Selection"; DECISIONS BRD-6 (the jump after a search hit).

Code-only: with no selection `[` goes to the last turn and `]` stays there (`Shell.tsx:40–43`);
the selection is clamped to 1…last (`:44`); "turn N is not in this session" when a selection (from
another client or an old bookmark) is out of range (`:333–338`).

#### Code (BRD)
- `app/src/shell/Shell.tsx:37` `moveTurn(step, send)` — sets `selection {turn, src:"turns", origin:"here"}` on `main` and sends `select`.
- `app/src/shell/Shell.tsx:170–175` `boardKey("prev_turn"|"next_turn")`.
- `app/src/shell/Shell.tsx:331–338` — the out-of-range notice.
- `app/src/shell/Shell.tsx:504–521` — the `jumpTo` effect (F-22).

#### Tests (BRD)
- `app/src/App.test.tsx` › "[ and ] move the selection and tell the server" — 3, 2, 3, 3 and the four `select` frames.
- `app/src/App.test.tsx` › "a turn the session does not have says so" — the notice for turn 12.
- `app/src/App.test.tsx` › "a selection reaches every pane" (BRD-1/PAN).
- `app/src/shell/Screens.test.tsx` › "search: Enter on a hit replays its session, then selects its turn once the session arrives"; `app/src/shell/Search.test.tsx` › "a hit in the session on the board lands on its turn after the replay starts (BRD-6)".

#### Shares
- Store `subs.main.selection` (`turn`, `seq`, `src`, `origin`, `soft`), `slices.turns`, `meta.turns`, `generation` with F-41, F-48 (soft selection), every pane; frame `select {sub, turn, src}` with F-28; UI `jumpTo` with F-22.

#### Not covered
- `[`/`]` during a paused board (note 38): `moveTurn` sets a hard selection (`origin:"here"`, not `soft`) and sends `select`; whether that catches the board up is the panes' rule (F-48). Not tested through the shell.
- `moveTurn` on a leaf's subscription: always `main` (`:46–47`); a focused pane on `s2` still moves `main`'s selection. Not in the docs; not tested.
- The out-of-range notice fires for `soft` selections too, if a scroll ever set a turn > last (it cannot today). Fine.

#### Findings for changes.md
- None (see F-23's note on moving the helpers out of `Shell.tsx`).

<!-- PAN -->
_PAN: Selection and jump: click, `[` `]`, history on demand in a pane — the pane half_

#### Promise
SPEC E.1.2 (how a selection is made: click, `g`, turn bar, `[`/`]`), E.1.3 (the table of what
each pane does with a selection from elsewhere; reverse links), E.3 and E.9.2 (history on
demand in messages; the 5,000 cap and the "older than this pane keeps" notice elsewhere);
owner's note 38 (a scroll places the board softly: `place`).
#### Code (PAN)
- `app/src/lib/jump.ts:19-47` `landing` — by log line, not list place (grouped lists, PAN-23): `exact` first, else the last accepted entry of the turn at or before `seq`, else the turn's first; `sel.src === "turns"` → the turn's start. :60-102 `useJump` — `reveal`, `flash` (1.5 s), `missing`, `mine()` (the pane's own selection does not move it; BRD-10). :108-120 `userTop` — a VirtualList `onUserTop` that calls `mine` then `place(turn)`. :125-135 `currentOf` — landed ?? cursor ?? newest. :139-156 `landingNear` — the last entry before the turn when the pane has nothing of it. :160-170 `isSelected`.
- `app/src/lib/older.tsx:13-15` `useDropped`; :18-26 `olderThanKept`; :33-44 `useTooOld` (the notice on a selection older than the kept entries); :47-54 `OlderNote`.
- Per pane (how each uses it): commands `Full.tsx:172-177` (`useJump` with `exact` = `sel.call === c.id`), `:150-151` `useTooOld`, `:209-222` ↑/↓ step with `mine`+`select`+`pause`, `:231-236` `g`, `:280-288` sticky `TurnHead` click selects `{turn, src:"turns"}`, `:294-301` `reveal`/`revealAlign`/`onUserTop`. diffs `index.tsx:423-442` (`exact` = a file selected in files; the "no file changes in turn N" and too-old notices), `:470-482`, `:490-495`, `:596-603`. messages `index.tsx:286-305` history on demand (a selected turn older than `live[0].turn` is fetched with `requestHistory`, shown detached until `atLatest`), `:311-318` a command's selection reveals the note before it, `:338`, `:366-378`, `:425-432`. turns `index.tsx:126-142`, `:161-165`. recap `:240, :250-252`. errors `:257, :274-287, :371-374`. tests `:257-262, :295-296`. web `:171-176, :207-209`. timeline `:95, :115-118`. todos `index.tsx:86-93` (flash by `changed_turn`, never scrolls, skips `src === "todos"`). tasks `index.tsx:164-190` (exact by `seq`/`end_seq`, else every task running during the turn; `scrollIntoView` only for an exact hit). files `index.tsx:253-266` (selects the file the clicked entry was about: `sel.file`, a version's `call_id`/`seq`, or `last_seq`), `:298-309` `showChange` (click or `g` selects `{turn, file, call}` of the last version). history `index.tsx:41-52` follows `s.selection.file`. agents `index.tsx:124-127` `pick` selects `{turn, seq, call}` (no `pause`). notes `index.tsx:163-174` a bookmark row selects `{turn, seq}`. questions, cost, context, git, system, plot, games, page, approvals: ignore selections (E.1.3's last row).
#### Tests (PAN)
- `app/src/linking.test.tsx` › "an answer clicked in messages: commands lands on the last command before it" — flashes `toolu_shot`, unflashes after 1.6 s; › "a command clicked: messages lands on the note before it, shown though notes are off"; › "a file clicked in files: diffs highlights every change of it; diffs back to files"; › "a turn without file changes: diffs says so"; › "g selects the focused pane's entry like a click"; › "tasks: the task a clicked line started flashes, even when finished ones are hidden"; › "to-dos: the items that changed in the selected turn flash"; › "small list panes are their full view: a click on a turn selects it (additions 9.1)"; › "a click pauses the board; no pane shows a paused marker, the strip does (note 38)"; › "a wheel scroll in messages sets the board's turn softly: turns highlights it, nothing is sent; a click still is (note 38)"; › "a leaf on another subscription shows its session; a click selects in it; a reconnect subscribes it again (note 17)" — a click in the s2 leaf sends `select {sub: "s2"}` and leaves main's selection null.
- `app/src/panes/commands/commands.test.tsx` › "a selection with a call highlights that command only"; › "dropped calls: a line at the top; a jump to an older turn says so (additions 9.2)"; › "g acts on the entry the pane landed on, not the newest (found 2026-12-01)"; › "↓ and ↑ select the next and previous entry, like a click (found 2026-12-01)".
- `app/src/panes/diffs/diffs.test.tsx` › "a file selected elsewhere highlights every change of that file".
- `app/src/panes/messages/history.test.tsx` › "an older turn is loaded, shown detached, and End goes back to live" — `requestHistory(1)` once; "history from turn 1"; `catch_up` returns to live.
- `app/src/panes/files/files.test.tsx` › "a click shows the file's last change in the other panes; double-click copies the path"; › "g on the file the pane is on shows its last change, as a click does (PAN-20)".
- `app/src/lib/jump.test.tsx` (BRD-owned).
#### Shares
- `PaneProps.selection/select/place/pause` with F-48 (`Board.tsx` wires `pause` to `pauseSub` for linked panes only).
- `VirtualList`'s `reveal/revealKey/revealAlign/flash/onUserTop` with F-48/F-49.
- `requestHistory` → `history {turn}` frame with F-07/F-28.
- `SubState.marks/markList` (bookmarks) with F-23 in turns and notes.
#### Not covered
- A selection whose turn is older than the slice keeps *and* the pane has a filter on: `useTooOld` is on the unfiltered list in commands/errors (`Full.tsx:151`, `errors/index.tsx:222`) but diffs tests `olderThanKept(diffs, …)` on the unfiltered list too (`:439`) — consistent. Not tested with a filter.
- An entry with no turn (`Jumpable.turn` undefined): `landing` compares `it.turn !== sel.turn` and skips; `userTop` places nothing (`jump.ts:116`). Right.
- A pane on sub s2 whose session switches: the Leaf remounts the frame on `generation` (`Board.tsx:190`), so cursors/open maps are dropped; `useJump`'s refs die with it. Right. A leaf whose **sub** changes without a generation change (Show another session here… when both subs are at generation 0) does not remount: `useOldOutputs.fetch` keeps the first `sub` (`commands/data.ts:104-119`, `useCallback([])`) and tasks' polling effect omits `sub` from its deps (`tasks/index.tsx:147-153`). Not tested; see Findings.
- The errors pane is grouped by kind, so `userTop` (`errors/index.tsx:371`) places the board at the turn of whatever group's row is on top: a scroll from "danger" into "failed" can jump the board backwards in time. Not tested.
- `[`/`]` with a filter on (E.1.2): the keys are the board's (BRD); the pane only lands. Not tested here.
#### Findings for changes.md
- **agents is a reading pane since changes.md B10**: its manifest no longer says `timeline: false`, and a click in it pauses the board as in every list pane (`agents/index.tsx:123-127`). Left: the dead `pause()` calls in tasks (`tasks/index.tsx:156`, `:267`) and files (`files/index.tsx:345`), both `timeline: false`, for which `Board.tsx` makes `pause()` a no-op. Nice to have.
- **errors feeds a grouped list to `useNewDivider` and `userTop`** (`errors/index.tsx:240-250, 256, 371`): the divider index assumes append order (a new "failed" entry lands mid-list, above "interrupted" ones), and a user scroll places the board by group position. Should fix (compute the divider by id set, or mark errors `timeline: false` and drop `onUserTop`).
- Fixed (changes.md B10): `sub` is in the deps of `useOldOutputs.fetch` (`commands/data.ts:109-124`) and of tasks' `task_output` polling (`tasks/index.tsx:147-153`). No test changes a leaf's subscription without a remount.
- `history` and `agents` `expand` act on `rows[0]` (`history/index.tsx:96`) and cursor-or-last (`agents/index.tsx:121-122`) rather than `currentOf(shown, reveal, cursor)` as the other list panes do: Enter after a jump from another pane opens the wrong entry. Nice to have. Tasks was fixed (changes.md B10): the task a selection landed on first (`tasks/index.tsx:173`).

#### Notes (interconnection)
Selection is per subscription (`SubState.selection`), set by a click, by `[`/`]`/`B`/search (which write `main`'s whatever leaf is focused), by another client's `select`, and softly by a user scroll (`place`, F-48). Every list pane wires it through `useJump`; three panes expand the wrong entry after a jump (changes.md B10). The server broadcasts `select` to the other clients and across live and replay entries of one log.

### F-48 The linked board: one place in time, pause, catch up, the new divider, user scroll

<!-- BRD-1 -->
#### Promise
SPEC 3.3 "Following" (`docs/SPEC.md:166-180`): one place in time per subscription; scrolling up in one reading pane pauses the board, the others go to its turn; the strip says "⏸ paused · catching up in 20 s · f to catch up"; catch up after 20 s, on `End` or `f`, on a click on the strip's words, or when the pane being read is scrolled to its bottom; "── new ──" before entries that arrive while paused; a filter pauses nothing; tiles and the panes of one current state never pause. E.4 (`:1190-1214`): the divider also for entries that arrive while the window is in the background, removed once the pane follows again and the divider has scrolled off the top; not during replay; a filter keeps its pane's marker "⏸ paused · filter active, Esc"; an entry that grows while following also scrolls to the bottom. `docs/DECISIONS.md:798` (note 38: a soft selection, user input only so a reveal never loops), `:800` (note 17: per subscription). The code promises `USER_MS` 250 (`VirtualList.tsx:10`: a scroll is the user's for 250 ms after a wheel, touch or key) and `FOLLOW_AGAIN_SECONDS` 20 (`follow.ts:13`; the setting is Settings → Catch up after, `useUi.followAgainSeconds`).
#### Code (BRD)
- `lib/follow.ts:16-17` `timers`, `drivers` — module Maps: the countdown timers of each paused subscription and the leaf being read on it.
- `lib/follow.ts:29` `pauseSub(sub)` — stops the old timers; `follow[sub] = {paused: true, left}`; an interval ticks `left` down; a timeout calls `followSub` at the end.
- `lib/follow.ts:43` `followSub(sub)` — stops the timers, forgets the driver, `paused: false`.
- `lib/follow.ts:51,56` `driveSub(sub, leaf)`, `drivesSub(sub, leaf)` — the leaf that placed the turn is the one whose bottom catches the board up (or any when none).
- `lib/follow.ts:62` `resetFollow()` — tests.
- `lib/follow.ts:74` `useNewDivider(count, atLatest, top)` — the index the divider goes before: the count at the pause; not while `replaying`; a filter change re-bases; lingers after the follow until `top` passes it.
- `layout/Board.tsx:109` `paused = follow[sub]?.paused`, `:125-129` `timeline`, `tile`, `linked`, `atLatest`; `:131` `pause()` (only linked and not filtering → `pauseSub`), `:136` `follow()` (only when this leaf drives → `followSub`), `:144-157` the `catch_up` key → `followSub(sub)` and every `.vlist` to its bottom unless filtering; `:166` `place` (F-47) sets the driver; `:290-295` the filter marker.
- `lib/VirtualList.tsx:42` `VirtualList` — `atLatest` → scroll to the end when the count changes (`:82-87`); `reveal`/`revealKey` (`:88-93`); `onScroll` (`:94-108`) only while `userScroll` (set by `onWheel`/`onTouchMove`/`onKeyDown` for `USER_MS`, `:60-74`): up and not at the bottom → `onScrollUp`, at the bottom → `onBottom`, the first row changed → `onUserTop`; hidden lists keep their last rows (`:109-122`); the `top` row for `onTop` (`:125-129`); the divider row (`:139`).
- `store/ui.ts:40` `UiState.follow: Record<sub, {paused, left}>`, `:27` `followAgainSeconds`, `:36` `windowVisible`.
- `shell/Shell.tsx:287-298` `paneAction` (read for context): `catch_up` goes to every `.leaf`, other actions to the focused one; `:461-467` `End` → the focused leaf's `catch_up`, unless a screen or Home is over the panes (issue 39); `shell/Strip.tsx:947-957` the strip's paused button sends `catch_up` to every leaf.
#### Tests (BRD)
- `lib/follow.test.tsx` › "paused, a new entry gets the divider above it" — count 10 → 11 while paused: divider at 10.
- `lib/follow.test.tsx` › "no divider during a replay (additions 4, BRD-11)".
- `lib/follow.test.tsx` › "clearing a filter is not new entries (BRD-11)" — the count jumping on Escape is not new; the next real entry is.
- `lib/follow.test.tsx` › "with the first row on screen known, the divider stays until it scrolls off the top (BRD-11)" — lingers at `top` 3, gone at `top` 11.
- `lib/follow.test.tsx` › "a lingering divider gives way to the next pause's new entries (BRD-11)".
- `lib/follow.test.tsx` › "each subscription pauses and catches up on its own, with its own countdown (note 17)" — s2 and main count down apart; `followSub` ends one.
- `lib/VirtualList.scroll.test.tsx` › "scrolling up pauses; scrolling back to the bottom follows again" — after a wheel: bottom → `onBottom`; up → `onScrollUp`; down short of the bottom → nothing; bottom again → `onBottom`.
- `lib/VirtualList.user.test.tsx` › "a wheel then a scroll up reports the top row and pauses" — a bare scroll reports nothing; after a wheel, `onUserTop(8)` and `onScrollUp`.
- `lib/VirtualList.user.test.tsx` › "a reveal's scroll reports nothing, even right after a wheel".
- `lib/VirtualList.user.test.tsx` › "250 ms after the last wheel the scroll is the list's again" — and a `PageUp` in the list is the user's.
- `lib/VirtualList.hidden.test.tsx` › "a hidden list keeps its last rows instead of drawing every one" — nothing drawn before a measure; 15 rows; `onTop` 100 then 103 with overscan; hidden keeps 15; a shorter list drops rows past the end; an empty list has a 0 px spacer.
- `following.test.tsx` › "a filter keeps the pane paused past the countdown; f leaves it; Escape clears it" — the filter marker survives 30 s and `catch_up`; Escape clears it.
- `following.test.tsx` › "the strip says the board is paused, with no count; a click there catches up (note 38)".
- `following.test.tsx` › "errors: back in front, the divider stays while its row is on screen (BRD-11)", › "turns: back in front, the divider stays while its row is on screen (BRD-11)", › "timeline: back in front, the divider stays while its row is on screen (BRD-11)", › "recap: back in front, the divider stays while its row is on screen (BRD-11)", › "tests: back in front, the divider stays while its row is on screen (BRD-11)", › "web: back in front, the divider stays while its row is on screen (BRD-11)" — generated by the `for` loop at `following.test.tsx:148-173`: with the window in the background a grown slice shows the divider; back in front it stays.
- `following.test.tsx` › "entries that arrive while the window is in the background go under the divider" — commands.
- `linking.test.tsx` › "a click pauses the board; no pane shows a paused marker, the strip does (note 38)".
- `linking.test.tsx` › "a scroll up in commands pauses the board: turns stops following too; f catches up (note 38)" — the turns pane shows the divider for a new turn; `f` unpauses.
- `linking.test.tsx` › "a filter typed in diffs pauses nothing; its pane says the filter is on (note 38)".
- `linking.test.tsx` › "the pane being read scrolled to its bottom catches up the board (note 38)".
- `linking.test.tsx` › "the board catches up by itself after the seconds set (note 38)" — `followAgainSeconds` 5: `left` 1 at 4 s, unpaused at 5 s.
- `linking.test.tsx` › "a scroll up in a pane on s2 pauses s2 only: the strip stays quiet; f catches up both (note 17)".
- `App.test.tsx` › "End makes the focused pane follow again" — `End` dispatches `catch_up` on the focused leaf's element.
- `lib/VirtualList.scroll.test.tsx` › "a scrollbar drag is the user's scroll too (changes.md B1)" — a scroll with the pointer held down on the list, no wheel, touch or key.
- `lib/VirtualList.grow.test.tsx` › "a taller last row re-anchors the end while following" — the last row grows, the count does not: the end stays in view.
#### Shares
- `useUi.follow[sub]` (written only by `follow.ts`; read by `Board.tsx:109` and `shell/Strip.tsx:883-884` for main's marker) with F-42 and F-44.
- `useUi.followAgainSeconds` (Settings → Catch up after) with F-51; `useUi.windowVisible` (set by the Shell from `visibilitychange`) with F-57 and F-45.
- `SubState.replaying` with F-27 (`useNewDivider`), `SubState.selection` with F-47 (a selection pauses; a soft one is the place).
- `PaneProps.atLatest`, `pause`, `follow`, `place` with every reading pane (F-58–F-64, F-68, F-70, F-72): they wire `VirtualList`'s `onScrollUp`/`onBottom`/`onUserTop` to them and call `useNewDivider`.
- the `.leaf`/`.vlist` DOM selectors and the `catch_up` `PANE_KEY` event with `shell/Shell.tsx` and `shell/Strip.tsx` (F-50).
- `Needle` context (F-49) inside `useNewDivider` (a filter change re-bases the count).
#### Not covered
- The driver after the driving leaf changes view or is closed: `drivers.get(sub)` keeps `leaf:<path>`; `drivesSub` denies every other leaf until `followSub` (the countdown, `f`, `End`) clears it, so for up to 20 s no pane's bottom catches the board up. No test.
- `useNewDivider` with `count` shrinking for a reason other than the filter (a `remove` delta on a capped slice: `dropped`): `count > atPause.current` is false, no divider until the count passes the old mark. Harmless; no test.
- The strip's words count down `follow.main.left` only; a paused `s2` has no visible marker anywhere (its leaf shows only the filter marker, `Board.tsx:290-295`). Note 17 says the strip shows main's; nothing says what shows s2's. Raise with the owner.
- SPEC E.4 "a result that makes an existing block taller also scrolls to the bottom": see the first finding.
#### Findings for changes.md
- Fixed (changes.md B1): `lib/VirtualList.tsx:96-105` re-anchors to the end while `atLatest` when a row is added and when the measured total grows (a running command's output, a test run's counts), SPEC E.4's last rule: `lib/VirtualList.grow.test.tsx` › "a taller last row re-anchors the end while following".
- Fixed (changes.md B1): a pointer held down on the list is the user's until it is released (`lib/VirtualList.tsx` `dragging`, `onPointerDown`), so a scrollbar drag pauses the board and calls `onUserTop` like a wheel: `lib/VirtualList.scroll.test.tsx` › "a scrollbar drag is the user's scroll too (changes.md B1)".
- Fixed (changes.md B2, the F-44 finding): `lib/subs.ts:59-81` `backToMain` calls `followSub(sub)` and drops `follow[sub]`; `lib/subs.test.ts` › "back to main stops the subscription's countdown and clears its following".
- `lib/follow.ts:20` clears `setInterval` ids with `clearTimeout` (`timers` holds both). Works in browsers and Node (one id pool), but `clearInterval` is the documented pair. Nice to have.
- `lib/follow.ts:13` and `store/ui.ts:79` both define the 20 s default (F-45 finding). Nice to have.
- `layout/Board.tsx:144-157` `catch_up` also scrolls every `.vlist` under the leaf to its bottom with a direct `scrollTo`; `VirtualList` then runs its own `scrollToIndex(end)` when `atLatest` flips. Two scrolls, the second making the first redundant; harmless. Nice to have.

#### Notes (interconnection)
One place in time per subscription: `lib/follow.ts` (module-level timers and the driving leaf), `VirtualList`'s user-scroll detection (wheel, touch, key, and a pointer held down, which is a scrollbar drag), `Board.tsx`'s `pause`/`follow`/`place` wiring and every reading pane's `onScrollUp`/`onBottom`/`onUserTop`. Tiles and `timeline: false` panes are outside it; a user pane is inside it unless its manifest says `timeline: false` (changes.md B9). The two missed scroll cases (B1) and the timer leaked on `backToMain` (B2) are fixed.

### F-49 Filter and find in a pane

<!-- BRD-1 -->
#### Promise
SPEC 3.3 "Filter" (`docs/SPEC.md:185-189`): `/` opens a text box, only matching entries stay, `Esc` clears, every occurrence marked, the box counts ("3 of 12"), `Enter`/`Shift+Enter`, the box's ↓ ↑, `Ctrl+g`/`Ctrl+Shift+g` step, a collapsed entry is expanded when the match is inside. `docs/DECISIONS.md:430-437` (9.9a: `Needle` context, `rehypeMark`, `MARK_CAP` 1000, the collapsed entry's swapped preview), `:438-449` (9.9b: `Ctrl+g`; the match stepped to is the n-th drawn mark; count-only panes), `:558-560` (BRD-5: no overlapping matches), review BRD-19 (final sigma, `find.tsx:25-28`), review BRD-9 (the class survives a row redraw, `find.tsx:354-356`).
#### Code (BRD)
- `lib/find.tsx:20,23` `Needle`, `useNeedle` — the pane's filter text from the leaf.
- `lib/find.tsx:29` `lower(text)` — same-length lowercase, final sigma to sigma.
- `lib/find.tsx:44` `occurrences(text, needle)` — non-overlapping start offsets; `:55` `holds`.
- `lib/find.tsx:60` `MARK_CAP`; `:64` `Marked({text, needle?, current?})` — `<mark class="match">` per match up to the cap; `:96` `MatchCount`; `:108` `previewWith(shown, hidden, needle)` — swaps the last preview line for the first hidden match; `:136` `markTree(node, needle)` and `:168` `rehypeMark` — marks inside the Markdown tree.
- `lib/find.tsx:173` `Found`, `:180` `foundText(f)` — "3 of 12", "12 matches", "no matches".
- `lib/find.tsx:188` `useFindCount(texts, props)` — count-only panes: `setFound({index: -1, total, steps: false})`.
- `lib/find.tsx:235` `useFind(o)` — counts per shown entry; `find_next`/`find_prev` through `usePaneKey`; the place as `{needle, key, n, tick}` so a growing list keeps it; a selection ends the stepping (`active` false); the n-th mark of the entry's element gets `current` after render (a rAF loop while the virtual list draws it, expanding a collapsed entry once per needle); a `MutationObserver` puts the class back when the row redraws; returns `root`, `reveal`, `item`.
- `layout/Board.tsx:104-106` `filter`, `found`; `:187` `<Needle.Provider value={filter}>`; `:174` `setFilter`; `:237-289` the filter bar: the box (`aria-label="filter"`), Escape clears and closes, Enter/Shift+Enter → `find_next`/`find_prev`, the counter (`aria-label="matches"`), the ↑ ↓ buttons unless `found.steps === false` or none; `:290-295` the "⏸ paused · filter active, Esc" marker on a full view with a filter.
- `store/ui.ts:24-26` `filters: Record<Path, string>`, `filterOpen`; `:126` `followViews` (filters follow their view, F-45).
- `shell/Shell.tsx:288-291` `paneAction("filter")` opens the box on the focused leaf (read for context).
- `lib/keys.ts:303-316` `find_next`/`find_prev` pane keys for commands, diffs, messages, errors, turns.
#### Tests (BRD)
- `lib/find.test.tsx` › "occurrences: none for an empty needle, one after another, any case" — `aaaa`/`aa` → `[0, 2]`; case; `İ`; final sigma both ways.
- `lib/find.test.tsx` › "Marked: each match in a mark, the current one too, the rest as it was".
- `lib/find.test.tsx` › "Marked: the needle comes from the pane; as many marks as occurrences; no needle, no mark".
- `lib/find.test.tsx` › "Marked: at most MARK_CAP marks in one text".
- `lib/find.test.tsx` › "previewWith: a preview with a match stays; else its last line is the first hit".
- `lib/find.test.tsx` › "markTree: text nodes split around marks, inside code too, nothing else changed".
- `lib/find.test.tsx` › "foundText: the counter's words".
- `lib/find.test.tsx` › "useFind: counts, steps forward and back, wraps around" — `{index, total}` per step; the current mark's row and number; `reveal`.
- `lib/find.test.tsx` › "useFind: prev before any step goes to the last; no filter, no count".
- `lib/find.test.tsx` › "useFind: the place survives new entries; a gone entry moves to the first match".
- `lib/find.test.tsx` › "useFind: a new needle starts over; a selection takes the list back".
- `lib/find.test.tsx` › "useFind: clearing the filter stays on the entry the find was on, once, and forgets the place (issues 7, 18)" — after a step, an empty filter gives that entry's index in the whole list as `reveal` once and calls `onLeave` with it (messages and commands pause and `place` its turn); the same word again counts from no place and its first Enter is the first match; cleared without a step, or with a place kept from an earlier word (stepped on one word, another typed, then cleared), nothing.
- `lib/find.test.tsx` › "useFind: a match in the hidden part of a collapsed entry opens it".
- `lib/find.test.tsx` › "useFind: the current mark stays when its row draws itself again (BRD-9)".
- `following.test.tsx` › "a filter keeps the pane paused past the countdown; f leaves it; Escape clears it" — the box via `paneAction("filter")`, typing, the marker, Escape.
- `linking.test.tsx` › "a filter typed in diffs pauses nothing; its pane says the filter is on (note 38)".
- `store/ui.test.ts` (the five BRD-3 tests, listed under F-45) — filters move with their view.
- `test/board.tsx:49` `counted(needle)` — a helper for the pane tests: the box's words against the marks drawn.
#### Shares
- `useUi.filters[path]`, `filterOpen` with F-45 (`followViews`) and F-50 (`/` and Escape).
- `Needle` context with every list pane (`Marked` reads it), F-48 (`useNewDivider`), F-59 (`rehypeMark` in messages).
- `PaneProps.filter`, `setFound` with every pane; `Found.steps` with the count-only panes (tasks, to-dos, files, recap, web).
- the `find_next`/`find_prev` `PANE_KEY` events with F-50 (`usePaneKey`, `sendPaneKey`).
- `SubState.selection` with F-47 (a selection ends the stepping).
- theme tokens `--match`/`--match-current` with F-54 (`theme.ts:48`).
#### Not covered
- The ↑ ↓ buttons in the filter bar (`Board.tsx:264-285`) and their hiding for `steps: false` panes: no test clicks them or checks their absence.
- `Ctrl+g` end to end (key → `actionFor` → `paneAction` → `find_next`): `keys.test.ts` tests the mapping, `find.test.tsx` the event; no test joins them.
- `useFind` with a filter on a leaf showing `s2` (per-leaf filters, per-sub lists): by construction; untested.
- An entry the user re-collapsed after a step opened it: `opened` (`find.tsx:304`) remembers it for this needle, so the next step to a hidden match of that entry flags the last drawn mark instead (`:340`). Documented in the comment at `:336`; a small wrong.
- `MARK_CAP` in `markTree` (`:150`) is per text node, so a Markdown answer with many paragraphs can draw more than 1000 marks in total. By design (the cap is per text); untested.
#### Findings for changes.md
- `lib/find.tsx:286-287` `usePaneKey("find_next", () => step(1))` passes a new closure every render, and `paneKeys.ts:28` lists `fn` in its deps: the listener is removed and added on every render of every list pane with a filter. Not a leak; churn. Nice to have (`useCallback` or a ref).
- `lib/find.tsx:308-350` the placing effect has no dependency array and runs after every render, querying `mark.match.current` across the pane each time. Cheap in practice (the pane's DOM is virtualised); nice to have.

<!-- PAN -->
_PAN: Filter and find in a pane — the pane half_

#### Promise
SPEC 3.3 "Filter" (only entries containing the text stay; every occurrence marked; the box
counts; Enter/Shift+Enter/Ctrl+g step, expanding a collapsed entry); help/20-panes.md
intro ("In commands, diffs, messages, errors and turns its box counts the matches and steps
through them; in tasks, to-dos, files, recap, web and tests it counts them. Timeline and
history have no filter"); DECISIONS 2026-12-02 9.9a/9.9b, 2026-12-04 9.9a (no overlapping
counts), review PAN-5/PAN-6 (`textOf` = what is drawn).
#### Code (PAN)
- `app/src/lib/find.tsx:20-23` `Needle`/`useNeedle` (the Leaf provides the filter text); :44-55 `occurrences`, `holds`; :60-96 `MARK_CAP`, `Marked`, `MatchCount`; :108 `previewWith` (a collapsed entry swaps in its first matching hidden line); :136-168 `markTree`/`rehypeMark` (messages' Markdown); :173-185 `Found`, `foundText`; :188-203 `useFindCount` (count only, `steps: false`); :235-… `useFind` (stepping; the n-th `mark.match` of the row, expanding a collapsed entry; a selection change ends the step).
- Stepping panes (`useFind`): commands `Full.tsx:158-167` filter on `searchText` (every text, hidden lines too), `:184-195` `textOf = drawnText` (command + output as drawn), `expand` opens the entry; `Entry` :82-96 the 9.9a swap and `MatchCount`. diffs `:410-417`/`:443-456` (`drawnText(d, side, call)`: short path + lines without sign, both halves side by side), `:119-130` `matchRow`. messages `:326-334`/`:341-348` (`drawnText` = the text Markdown renders via `markdownText`, `:148-166`), `Message` :195-228 marks inside Markdown with `rehypeMark`. errors `:238-250`/`:259-266` (`drawnText` = title as drawn + detail; the kind label never). turns `:115-122`/`:145-151` (filter on the whole prompt, marks on the preview).
- Count-only panes (`useFindCount`): todos `:96-111` (`text(i)` per line), recap `:210-236` (preview + the first `MAX_FILES` relative paths), files `:275-291` (the tree's labels), tasks `:139-224` (name, command's first line, last event, summary, the open task's output lines), web `:140-167` (target + the listed hit titles), tests `:226-253` (framework, command line, listed failing names, the open run's tail).
- No filter at all: timeline (`props.filter` unused), history, questions, cost, context, git, system, notes, plot, page, games, approvals, agents (none reads `props.filter`).
#### Tests (PAN)
- `app/src/panes/commands/commands.test.tsx` › "the filter box opens with / and Escape clears it"; › "a filter marks the word in a command and in its output (9.9a)"; › "collapsed, with no match in its preview: the matching line and the count (9.9a)"; › "Enter and Shift+Enter in the filter box step through the matches (9.9b)"; › "the counter counts what is drawn: a command once, a hidden output not (PAN-5)"; › "Ctrl+g steps from the pane; without a filter it does nothing (9.9b)".
- `app/src/panes/diffs/diffs.test.tsx` › "the counter counts the marks: short path, lines without their sign, both sides (PAN-6)".
- `app/src/panes/messages/messages.test.tsx` › "the counter counts the marks: the text Markdown draws, not its syntax (PAN-6)".
- `app/src/panes/errors/errors.test.tsx` › "the counter counts the marks: title as drawn, detail, never the kind (PAN-6)".
- `app/src/panes/turns/turns.test.tsx` › "the counter counts the marks: the preview, not the whole prompt (PAN-6)".
- `app/src/panes/todos/todos.test.tsx` › "the counter counts the marks: the text each line shows (PAN-6)"; recap › "the counter counts the marks: the preview and the files listed (PAN-6)"; files › "the counter counts the marks: the tree's names, not the folder above (PAN-6)"; tasks › "the counter counts the marks: name, the command's first line, the last event (PAN-6)"; web › "the counter counts the marks: the query and the results listed (PAN-6)"; tests › "the filter marks and counts what a run shows (PAN-15)".
- `app/src/linking.test.tsx` › "a filter typed in diffs pauses nothing; its pane says the filter is on (note 38)".
- All use `test/board.tsx` `counted(needle)` (`:49-57`): the box's text and `foundText` of the drawn marks, asserted equal.
#### Shares
- `PaneProps.filter/setFound` and the `Needle` context with F-46/F-48 (the Leaf owns the filter box and the counter).
- `usePaneKey("find_next"/"find_prev")` with F-50 (`lib/keys.ts:304-317`, panes commands/diffs/messages/errors/turns).
- `VirtualList.reveal` with F-47 (a step reveals the entry).
#### Not covered
- Filter + a regex special character: `occurrences` is substring-based (`find.tsx:44-53`, read: `indexOf` loop) and the filters use `.includes(filter)` on lower-cased text — no regex anywhere in the panes. Right; untested with `(`, `[`, `.`.
- Filter case: the filters lower-case both sides; `Marked`/`occurrences` — case handling not confirmed here (BRD's `find.test.tsx`). A count can disagree with the filter when the needle matches only in upper case and `occurrences` is case-sensitive; hand off to BRD.
- Recap: the filter tests every file path but marks only the first `MAX_FILES` relative paths and the preview (`recap/index.tsx:211-235`): a card can pass the filter with zero marks ("no matches" while entries show). Same for turns (preview vs prompt, documented in the comment). Not tested as a mismatch.
- Timeline ignores `props.filter` (`timeline/index.tsx:84-142`): if the frame still opens a box on `/`, typing narrows nothing. Help says it has no filter; whether the box opens is BRD's.
- `useFind` with an entry that is in `shown` but whose row is virtualised away: `place()` retries up to 30 frames (`find.tsx:316-322`); after that the step is silently lost. Not tested.
#### Findings for changes.md
- Filter semantics differ per pane (what is searched vs what is marked): commands and diffs search hidden text too (by design, PAN-5); recap/turns/files search more than they mark. A one-line note in help ("the box counts what is drawn") would settle user confusion. Nice to have (doc).

### F-50 Keys: registry, clash rules, hints, the keys editor, the menu's hash grammar

<!-- BRD-1 -->
_BRD-1: Keys: registry, clash rules, hints, the keys editor, the menu's hash grammar — board half (keys.ts, paneKeys.ts)_

#### Promise
SPEC 3.4 (`docs/SPEC.md:197-245`): every key has an id, default, description, scope; the table of defaults; the five clash rules. `docs/DECISIONS.md:132-133` (pane keys clash only within the panes that handle them; event names like `Ctrl+n`), `:438-440` and `:561-564` (9.9b: Shift kept in a letter's chord with Ctrl/Cmd), `:138-139` (keys reach the focused pane as an event on its leaf, `usePaneKey`). `keys.ts:22-24`: the id `follow` migrates to `catch_up` (owner's note 25). The code's defaults add ids the SPEC table lacks: `home` `h`, `sync` `g`, `ack` `c`, `todo_sort` `o`, `replay_pause` space, `replay_step` `.`, `replay_end` `>`, `next_entry`/`prev_entry` arrows (fixed), `files_history` `h` (in the table). `keys.ts:433-436`: a printable key with Alt alone is that character (a Spanish Mac's `[`).
#### Code (BRD)
- `lib/keys.ts:9,11` `Scope`, `KeyDef`; `:24` `RENAMED`; `:28` `migrateKeys(changes)`.
- `lib/keys.ts:40` `DEFAULT_KEYS` — 47 definitions.
- `lib/keys.ts:327` `isFixedKey(key)` — Escape, Tab, Home, End, PageUp/Down, Ctrl+c, Ctrl+q, Cmd+q, Cmd+w, arrows with any modifier.
- `lib/keys.ts:346,354,363,373` `defOf`, `current`, `shown` (arrows as glyphs, space), `hint`.
- `lib/keys.ts:381,387` `share` (same scope; pane keys only when a pane is in both), `hides` (board/pane, board/entries, entries/pane).
- `lib/keys.ts:395` `clash(id, key, changes, defs)` — rules 5 (fixed), 1–3, with the rule-4 exemption for two defaults.
- `lib/keys.ts:421` `changesToStore(changes)` — only the changes that differ from the defaults, never fixed ones.
- `lib/keys.ts:437` `keyName(e)` — the event's name.
- `lib/keys.ts:461` `actionFor(key, changes, pane)` — the focused pane's key first, else board, else entries.
- `lib/paneKeys.ts:6` `LeafContext` (an `EventTarget` per leaf), `:9` `LeafArgs`, `:11` `PANE_KEY`, `:14` `sendPaneKey(target, action)`, `:19` `usePaneKey(action, fn)`.
- `layout/Board.tsx:110-123` — the leaf's `EventTarget`, relayed from the leaf's DOM element (the shell dispatches on `.leaf[data-path]`); `:184` `<LeafContext.Provider>`.
- `store/ui.ts:28` `UiState.keys: Changes` — the user's changes (from the settings, `keys` key; the Shell applies them: read for context).
#### Tests (BRD)
- `lib/keys.test.ts` › "1: the same scope may not share a key" — `catch_up`/`z` vs zoom; `files_view`/`t` vs `files_touched`; `toggle_done`/`t` allowed (other panes).
- `lib/keys.test.ts` › "2: a board key may not equal a pane or entries key" — `d`, `e` (pane vs board), `Enter`.
- `lib/keys.test.ts` › "3: an entries key may not equal a pane key" — `expand`/`n`.
- `lib/keys.test.ts` › "4: two actions both at their defaults may overlap" — two pane keys on `q` in files; `x` in another pane fine; `t` in files refused.
- `lib/keys.test.ts` › "5: fixed keys cannot be assigned, fixed actions cannot change" — thirteen fixed keys; `back` cannot change.
- `lib/keys.test.ts` › "a changed key frees its old one".
- `lib/keys.test.ts` › "current keys, hints, what is stored" — `hint("focus_left")` is "Alt+←"; `changesToStore` drops defaults, fixed and unknown ids.
- `lib/keys.test.ts` › "key names from keyboard events and the action they trigger" — `keyName` cases incl. Option-typed `[`, `Ctrl+Shift+g`, `Cmd++`; `actionFor` pane-first, board, entries, null.
- `lib/keys.test.ts` › "a key change saved under the old id follow applies to catch_up (owner's note 25)".
- `App.test.tsx` › "End makes the focused pane follow again" — `sendPaneKey` reaches the leaf (`ccboard-key` event).
- `App.test.tsx` › "keys typed in an editable element stay there (review B.14)" — the Shell's guard (read for context).
- `App.test.tsx` › "focus moves with Alt+arrows", › "Ctrl+Alt+arrows resize the focused pane by 5 % (additions 9.3)" — the fixed keys at work.
- `lib/find.test.tsx` (the six `useFind` tests) — `sendPaneKey`/`usePaneKey` carry `find_next`/`find_prev`.
#### Shares
- `useUi.keys` with F-51 (the keys editor writes it, `shell/Screens.tsx` uses `clash`, `keyName`, `migrateKeys`, `changesToStore`), F-53 (`shell/Help.tsx` shows `{key:id}` through `hint`), every pane that shows a hint, F-26 (`openInEditor`'s notice), F-45 (`toggleZoom`, `closePane` notices).
- settings key `keys` (the saved changes) with F-24.
- the `PANE_KEY` DOM/EventTarget event with F-48 (`catch_up`), F-49 (`find_*`), every pane (`usePaneKey`), `shell/Shell.tsx:287-298,461-467` and `shell/Strip.tsx:950-952` (the senders).
- `PaneManifest`-declared keys: SPEC 9.2 says a pane declares its keys in its manifest; the code declares them in `DEFAULT_KEYS[].panes` (`keys.ts:245,252,…`) instead — the registry is the one place. Promise differs from code; both reviewers of F-50 and F-56 should know.
#### Not covered
- `DEFAULT_KEYS` is never checked against its own rules (a test that `clash(id, def.key, {})` is null or rule-4-exempt for every default). Today `home` `h` (board) and `files_history` `h` (pane: files) overlap under rule 4; `docs/help/10-start.md:17` documents that Home's key does nothing in a focused files pane. Documented, not a bug; a self-check test would catch the next one.
- `keyName` with `e.key` of length 1 and both Alt and Shift on a letter (`Alt+Shift+a` → "A"): returns the character. By design; untested.
- `actionFor` with a changed key that moved a board action onto a pane key's default (allowed by rule 4 only when both are defaults, so `clash` refuses it): the editor path is in Screens (BRD-2).
- `usePaneKey` on a leaf whose `LeafContext` is null (a pane rendered outside a leaf: the user-pane dev page?) returns early (`paneKeys.ts:22`). Untested.
#### Findings for changes.md
- `lib/paneKeys.ts:28` `[target, action, fn]` deps re-subscribe on every render for inline `fn` (F-49 finding). Nice to have.
- SPEC 9.2 "Every key the pane handles is declared in its manifest" vs `keys.ts` `panes: [...]`: the docs and the code name different owners of the pane list. Nice to have: one line in SPEC or DECISIONS saying the registry owns it (not a code change).

<!-- BRD-2 -->
_BRD-2: Keys: registry, clash rules, hints, the keys editor, the menu's hash grammar — shell half_

#### Promise
SPEC 3.4 (the table, the clash rules 1–5, "The settings screen lists them, lets the user change
one by pressing the new key, refuses clashes and says why, and every hint… shows the current
key"); SPEC 9.1 (`#screen/…`, `#key/…`, `#layout/…`, `#theme/…`, `#density/…`, `#menu/…`; the
desktop app acts through `location.hash`, never IPC: SPEC 4.1); SPEC E.9.3 (Ctrl+Alt+arrows
fixed); DECISIONS 9.9b (Shift in a chord), BRD-14 (object-own keys in the grammar), FLW-4a
("Follow newest" is a board key so the menu can reach it via `#key/`). Help `30-keys.md`
(`{keys-table}`), `40-screens.md` "The menu bar".

Code-only: `#sessions` without `screen/` still works (the tray's old form, `hash.ts:28–29`);
`#help` alone is **not** accepted (`:28` excludes it; `#screen/help` is the form); the hash is
removed from the address after acting (`Shell.tsx:482–486`); the "all to defaults" button in the
editor (`Screens.tsx:152–156`); `End` sends `catch_up` to the focused pane, not behind a screen or Home (issue 39; `Shell.tsx` `onKey`);
Escape in a text field still acts when a screen or the menu is open (`:441–442`); `Cmd/Ctrl` +
`=`/`+`/`-`/`0` scale the text in the app only (`:447–461`).

#### Code (BRD)
- `app/src/shell/hash.ts:13` `HashAction` — the six kinds.
- `app/src/shell/hash.ts:26` `parseHash(hash)` — the grammar; `#key/<id>` only for a `DEFAULT_KEYS` entry with `scope === "board"`; `isPreset` guards `#layout/`; a third segment is refused except `#screen/help/<section>`.
- `app/src/shell/menu-actions.json` — the 26 hashes the desktop menu sends; read by `hash.test.ts` and `app/src-tauri/src/menu.rs:449`.
- `app/src/shell/Shell.tsx:122` `boardKey(action, send, copy)` — every board-scope action: resize (`:140–151`), zoom, pane_menu, close_pane, `back` (the Escape order: pinPop → menu → screen → home → zoomed → the focused pane's filter text, `:162–169`), prev/next_turn, the five screens (toggle; `helpAt: null`), replay keys (only while replaying), mark, follow_newest, home, copy_board, next_mark, focus arrows (reading order while zoomed).
- `app/src/shell/Shell.tsx:248` `runHashAction(action, send, copy)` — screen (sets `helpAt`, closes the menu), key (nothing when `covered`, issue 39: behind a screen only Escape's "back" and the keys that open a screen act, behind Home those and Home's own; else `boardKey` else `paneAction`), layout, menu, theme/density (apply + save + `settings_put`).
- `app/src/shell/Shell.tsx:287` `paneAction(action, focused)` — `filter` opens the box; `catch_up` → every `.leaf`; else the focused leaf, via `sendPaneKey`.
- `app/src/shell/Shell.tsx:431–500` — the `keydown` listener (`typing` guard, Cmd± scale, End, `keyName` → `actionFor(name, keys, view)` → `boardKey` else `paneAction`), the `hashchange` listener (`onHash` runs once at mount too), `visibilitychange` → `windowVisible`.
- `app/src/shell/Screens.tsx:114` `KeysEditor` — one row per `DEFAULT_KEYS` entry: fixed keys as `<kbd>`, others a button → "press a key…"; a capture `keydown` listener on `window` takes the next key (`keyName`), `clash()` refuses with the reason in `.keys-why`, else `changesToStore` → `useUi.keys` + `settings_put {keys}`; "default (<key>)" per changed row; "all to defaults".
- `app/src/shell/Screens.tsx:99–104` `applySettings` → `migrateKeys(settings.keys)` into `useUi.keys`.
- `app/src/shell/Help.tsx:79` `KeysTable` — the `{keys-table}` rendering (F-53).
- `app/src/lib/keys.ts` `DEFAULT_KEYS`, `clash`, `actionFor`, `keyName`, `hint`, `current`, `shown`, `changesToStore`, `migrateKeys` (BRD-1; read `:350–480`).

#### Tests (BRD)
- `app/src/shell/hash.test.ts` › "every hash the menu bar sends is one the board accepts (PLAN 9.1)" — `menu-actions.json` ⊆ grammar.
- `app/src/shell/hash.test.ts` › "the grammar: screens, keys, layouts, theme, density; anything else is ignored" — the accepted forms; 17 refused ones incl. `#key/expand` (entries scope), `#layout/constructor` (BRD-14).
- `app/src/shell/hash.test.ts` › "the actions do what their keys do" — screen, key, layout, theme (applied, stored, `settings_put`). It asserted Pane menu… behind the export screen, the old behaviour: its key now runs before its screen (issue 39).
- `app/src/shell/Screens.test.tsx` › "settings: changing a key updates its hint; a clash is refused with its reason" — zoom → `q`, `settings_put {keys:{zoom:"q"}}`; `catch_up` → `x` refused with "x is failures_only"; "default (z)" restores; Escape closes.
- `app/src/shell/Help.test.tsx` › "#screen/help opens it too (the desktop app's Help menu)" — the hash is cleared after.
- `app/src/shell/Help.test.tsx` › "the keys table lists every key with its current binding" — every `DEFAULT_KEYS` id has a row; the binding follows `useUi.keys`.
- `app/src/shell/Help.test.tsx` › "{key:zoom} in the text shows the key as it is now".
- `app/src/shell/Strip.test.tsx` › "h opens Home and again closes it; Escape leaves it; #key/home opens it (note 35)", "in a focused files pane h is the file's versions, not Home (note 35)" — `actionFor`'s pane-first rule through the shell.
- `app/src/shell/PaneMenu.test.tsx` › "the menu bar opens the pane menu at Save layout as… and at Load layout…".
- `app/src/App.test.tsx` › "#sessions in the address opens the sessions screen (the tray's menu)" — the legacy form; hash cleared.
- `app/src/App.test.tsx` › "keys typed in an editable element stay there (review B.14)" — the `typing` guard.
- `app/src/App.test.tsx` › "in the app, Cmd+ and Cmd- scale the board and save it; Cmd+0 resets" — `?app=1`, `ui_scale` put, `documentElement.style.zoom`.
- `app/src/App.test.tsx` › "End makes the focused pane follow again" — `catch_up` to the focused leaf only.
- `app/src/App.test.tsx` › "focus moves with Alt+arrows", "while zoomed, Alt+arrows move the zoom, and the title row's list picks a pane", "Ctrl+Alt+arrows resize the focused pane by 5 % (additions 9.3)", "Ctrl+Alt+arrows stop at the 120 px a divider keeps (review B.5)", "[ and ] move the selection and tell the server", "zoom and back keep the tree".
- `app/src/shell/Screens.test.tsx` › every `key(",")`, `key("s")`, `key("e")`, `key("S")` and `Help.test.tsx` › "? opens the help screen, Escape closes it" exercise the screen toggles.
- `app/src/following.test.tsx` › "a filter keeps the pane paused past the countdown; f leaves it; Escape clears it" — `paneAction("filter")`, `paneAction("catch_up")` (BRD-1/PAN area; listed because `paneAction` is the shell's).

#### Shares
- UI field `keys` (the user's changes) with F-51 (Settings), F-53 (Help's table and `{key:}`), every pane's hints (`hint(id, keys)`), F-42 (`hint("catch_up")` in the paused words), F-45 (the menu's help lines).
- Setting `keys` (`settings_put {keys}`) with F-24; `applySettings` (F-54) migrates it.
- `DEFAULT_KEYS` with `hash.ts:40` (board-scope ids only) and `menu-actions.json` with `app/src-tauri/src/menu.rs:449` (F-33, SYS).
- `sendPaneKey` / the `ccboard-key` custom event with F-57/every pane (`Board.tsx:113–123` relays it).
- UI fields `screen`, `helpAt`, `menu`, `menuStep`, `home`, `pinPop`, `zoomed`, `filters`, `filterOpen`, `windowVisible`, `scale` with F-51–F-53, F-45, F-43, F-42, F-49, F-57, F-54.

#### Not covered
- User panes' keys: nothing in `app/src/userPanes/` registers keys into `DEFAULT_KEYS` (grep: no hit), so `clash()` cannot see them and SPEC 9.2's "Every key the pane handles is declared in its manifest so the board can detect clashes" does not hold for installed panes; a user pane's key equal to a board key is hidden or hides (the shell's listener runs on `window`, the iframe's keys stay in the iframe unless the SDK forwards them). Not tested here; hand-off to PAN/F-56.
- `#key/copy_board` and the `copy_board` key: only `parseHash` is tested; no test runs `boardKey("copy_board")` through `boardText` → `copy` → the "copied board (N lines)" notice (grep over the shell and App tests: no `copy_board`).
- `#theme/`/`#density/` through `runHashAction` with no connection: `settings_put` is sent into a closed transport and dropped; the local change applies and is lost at the next `settings` frame. Not tested; acceptable.
- Escape order with both `pinPop` and a screen open (the pop-up opens from the strip while a screen is up? `ReturnCountdown` is hidden with a screen (`Strip.tsx:775`), so no). Right.
- `boardKey("back")` with a zoomed pane under Home: Escape leaves Home first, the zoom stays. Tested for Home alone only.
- `KeysEditor` while `waiting` and the screen closes (Escape is captured by the editor first, `Screens.tsx:128–131`, so the screen stays). Clicking the "Esc · close" button while waiting: the editor unmounts, the listener is removed in cleanup. Right; not tested.
- The editor's `useEffect` deps `[waiting, keys, save]`: `save` is a new function each render (`useSave`, `Screens.tsx:108–112`), so the listener is re-added on every render while waiting; harmless.
- `keyName` on a Spanish keyboard for `[`/`]` (Alt+key as the character) — tested in `lib/keys.test.ts` (BRD-1), not through the shell.
- Cmd+`=` is also what `Cmd+Shift+=` yields on US keyboards (`+`): both are in the step map. Fine; not tested for `+`.

#### Findings for changes.md
- `boardKey` and `runHashAction` in `Shell.tsx` are the only places that know every board action (`:122–245`, `:248–284`); the Escape order (`:162–169`) is hand-maintained and has grown to six layers (pinPop, menu, screen, home, zoomed, filter). Severity: nice to have (a table of "what Escape closes" with a test per layer; today only menu, screen, home, filter are reached by tests).
- The keys editor cannot see user-pane keys (above). Severity: should fix (SPEC 9.2 promise) — owned by F-56.

### F-51 The settings screen

<!-- BRD-2 -->

#### Promise
SPEC 3.6 "Settings"; SPEC 12 (every key and default); DECISIONS note 7 (Advanced: risk rules and
watchers; "per command" level), 9.10b/c (budgets and spend; disabled without recording), 9.11
(no field for `notify.compaction_share`), note 31 (Send a test), BRD-20 (numbers saved on blur,
whole, min), BRD-22 (Export… 5 s wait), BRD-29 (text fields saved on blur), PRO-20 (recorder's
`stopped` shown); help `40-screens.md` "Settings", "Settings and layouts as a file", "Open in
editor" (the picker's presets).

Code-only (not in SPEC 12 or the help): `DEFAULTS` (`Screens.tsx:48–83`) is the board's own
copy of the defaults, incl. `follow_again_seconds` 20, `debug.keep_days` 7, `debug.keep_mb` 50
(the two debug rows have no SPEC 12 line); the minimums: `follow_again_seconds` ≥ 1,
`follow.return_seconds` ≥ 10, `debug.keep_*` ≥ 1, others ≥ 0; the webhook box accepts only `""`
or `^https?://`; the text size buttons − / + step 0.1 within 0.5–2; `keptSetting` (`:327–330`)
mirrors the core's `store::config::kept` (`pane:`, `ack:`, `games.*.best` stay out of the file);
the import file must say `"ccboard": 1`.

#### Code (BRD)
- `app/src/shell/Screens.tsx:48` `DEFAULTS` — the defaults table; `:86` `setting(values, key)`.
- `app/src/shell/Screens.tsx:91` `applySettings(values)` — theme, density, fonts, scale, `followAgainSeconds`, keys into the UI store (F-54, F-50, F-48).
- `app/src/shell/Screens.tsx:108` `useSave()` — `settings_put {values}`.
- `app/src/shell/Screens.tsx:114` `KeysEditor` (F-50).
- `app/src/shell/Screens.tsx:199` `FONTS`, `:210` `FontPicker` (F-54): presets or "custom" → `TextField`.
- `app/src/shell/Screens.tsx:255` `EditorPicker` (F-26): `off`, the `EDITORS` presets, "custom" → `TextField` for `editor_url`.
- `app/src/shell/Screens.tsx:298` `TextField` — `defaultValue` keyed by value; saved trimmed on blur/Enter when changed.
- `app/src/shell/Screens.tsx:327` `keptSetting(k)`; `:333` `saveAs(api, name, content)` (app: `shell save`; browser: `download`); `:345` `readText(file)`.
- `app/src/shell/Screens.tsx:359` `EXPORT_WAIT_MS`; `:361` `ConfigFile` — Export… (`layouts_list` → `layout_get` each → one JSON with kept settings and trees; 5 s timeout with a notice of the missing count); Import… (JSON parse, `ccboard: 1`, kept settings → `settings_put` + apply, each layout → `layout_put`, a notice with the counts).
- `app/src/shell/Screens.tsx:467` `clampScale(x)`.
- `app/src/shell/Screens.tsx:474` `NumberField` — `type=number`, keyed by value; on blur: non-empty, whole (or finite with `cents`), `≥ min` → save when changed, else the value is put back.
- `app/src/shell/Screens.tsx:514` `Settings` — `set(key, value)` applies, stores and saves one key; the row builders `choice`, `toggle`, `number`, `money`, `time`; `spend` asked on mount; the webhook row with "Send a test" (`webhook_test {url}`, the answer from `webhookTest`); the recorder's `stopped`; the table of rows (`:589–814`); the footnote; `RiskRules`, `WatcherSwitches`, `ConfigFile`, `KeysEditor`.
- `app/src/shell/Screens.tsx:850` the Settings row "This board in a browser" (issue 13) — the button "Copy the board's address with its token" copies `<origin>/?token=<token>&follow=any` through the board's `copy` and says "copied"; disabled while no token is held (`:595` `storedToken()`, `transport/ws.ts`); beside it the warning: anyone with the address can read the sessions, it works on this Mac only, the token changes at each start.
- `app/src/shell/Screens.tsx:833` `RiskRules({values, set})` (F-09) — asks `rules` on mount; `rules.enabled` switch; a table of built-in rules (level select with "default (<level or per command>)", notify checkbox) saved as `rules.<name>.level` (`null` for default) and `rules.<name>.notify`; the user's rules or `rules.error`; "Edit rules…" → `rules: null`, `rules_init`, then in the app `shell open_path` when the reply comes; a browser tab shows the path.
- `app/src/shell/Screens.tsx:955` `WATCHERS`, `:966` `WatcherSwitches` (F-10/11/12) — `secrets.enabled`, `claims.enabled`, `loops.enabled`.
- `app/src/shell/Screens.tsx:1464` `Screens` — the dialog shell: title, "Esc · close", the body by `screen` (memoised on `screen`).
- `app/src/shell/Shell.tsx:358–359` — `applySettings(settings)` on every settings change; `:350` `settings_get` per connection.

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "settings: changing a key updates its hint; a clash is refused with its reason" (F-50).
- `app/src/shell/Screens.test.tsx` › "settings: the theme applies at once and is saved" — `data-theme="light"`, `settings_put {theme}`.
- `app/src/shell/Screens.test.tsx` › "settings: the two following choices are ask and ask with nothing saved, and are saved (FLW-5a)" — the selects' options and default; `settings_put`.
- `app/src/shell/Screens.test.tsx` › "settings: the webhook URL is saved when it is http or https (step 6.2)" — `ftp://` not saved; trimmed https saved.
- `app/src/shell/Screens.test.tsx` › "settings: the notification sound is default until none is chosen, and is saved (step 6.3)" — the select labelled `notify.sound` shows `default`, offers `default` and `none`; choosing `none` sends `settings_put {"notify.sound": "none"}` (`Screens.tsx` `DEFAULTS["notify.sound"]`, the row "Notification sound" under the Notify switches). Failed first without the row. What the setting does: F-13.
- `app/src/shell/Screens.test.tsx` › "settings: Copy the board's address with its token, beside a warning (issue 13)"; › "settings: with no token held, the address is not offered (issue 13)" — `Screens.tsx` Settings row "This board in a browser": `storedToken()` (transport/ws.ts), copied as `<origin>/?token=…&follow=any` through the board's `copy`.
- `app/src/shell/Screens.test.tsx` › "settings: Send a test posts the address typed and shows the answer (owner's note 31)" — `webhook_test {url}` from the box (unsaved); "sending…"; `test-failed` class on `ok:false`; `dim` on ok.
- `app/src/shell/Screens.test.tsx` › "settings: Import… reads the file and sends its settings and layouts (phase 9.5b)" — `pane:` and `games.*.best` dropped; `settings_put {theme}`, `layout_put work`; theme applied.
- `app/src/shell/Screens.test.tsx` › "settings: Export… gathers the settings and every layout into one file" — `layouts_list`, one `layout_get` per name, the file only after every layout came.
- `app/src/shell/Screens.test.tsx` › "settings: Export… does not wait for ever for a layout that never comes (BRD-22)" — saved at `EXPORT_WAIT_MS`; the button enabled again.
- `app/src/shell/Screens.test.tsx` › "settings: a font applies at once as a CSS variable and is saved" — preset → `--font-mono`; custom → `"Avenir", "Inter", …`; back to bundled → "".
- `app/src/shell/Screens.test.tsx` › "settings: a custom font or editor is saved when its field is left, not per key (BRD-29)" — no put per keystroke; one on blur, one on Enter; none when left unchanged.
- `app/src/shell/Screens.test.tsx` › "settings: why recording stopped for the session is shown by its toggle" — the `recorder` frame's `stopped`.
- `app/src/shell/Screens.test.tsx` › "settings: a number is saved when the field is left with a whole number (BRD-20)" — empty and `-5` put back to 90; `30` saved once; `follow_again_seconds` 0 refused (min 1).
- `app/src/shell/Screens.test.tsx` › "settings → Advanced: the risk rules come from the server; a level and a notify switch are saved (note 7)" — `rules` asked; level → `rules.rm-recursive.level: "caution"`; notify → `false`; the user's rule listed.
- `app/src/shell/Screens.test.tsx` › "settings → Advanced: the secrets, claims and loops watchers each have a switch (note 7)" — on by default; each saves `false`.
- `app/src/shell/Screens.test.tsx` › "settings → Advanced: Edit rules… creates the file, then opens it (note 7)" — `rules_init`, no `shell` before the reply, `open_path` after.
- `app/src/shell/Screens.test.tsx` › "settings: the daily and weekly budgets save; today's and this week's spend; off without recording (9.10c)" — `spend` asked; "today ≈ $4.20 · this week ≈ $18.90"; `10.5` and `50` saved; `notify.budget` false; disabled and "needs Recording on" with recording off.
- `app/src/shell/hash.test.ts` › "the actions do what their keys do" — `#theme/dark` applies and saves (the same `applySettings` path).
- `app/src/App.test.tsx` › "in the app, Cmd+ and Cmd- scale the board and save it; Cmd+0 resets" — `ui_scale`.

#### Shares
- Every settings key in SPEC 12 (`theme`, `density`, `font_*`, `ui_scale`, `follow_again_seconds`, `follow.*`, `notify.*`, `outliers`, `budget.*`, `editor_url`, `webhook_url`, `launch_at_login`, `recording`, `archive_*`, `debug.keep_*`, `rules.*`, `secrets/claims/loops.enabled`, `keys`) with F-24 (store), F-13/F-14/F-15/F-16/F-17/F-18 (the notifier reads them), F-09–F-12 (watchers), F-20 (retention), F-26 (editor), F-36 (debug retention), F-42 (follow), F-48 (`followAgainSeconds`), F-54 (look), F-50 (keys).
- Store fields `settings`, `settingsLoaded`, `spend`, `rules`, `webhookTest`, `subs.main.recording`, `layouts`, `layout` with F-41; frames `settings_get`, `settings_put`, `spend`, `rules`, `rules_init`, `webhook_test`, `layouts_list`, `layout_get`, `layout_put`, `shell save`, `shell open_path` with F-28/F-29/F-30 (SYS's `shell` actions).
- `DEFAULTS` (`Screens.tsx:48`) duplicates the core's defaults table (SPEC 12 and `crates/core` settings/notify defaults) — one fact in two places; `keptSetting` duplicates `store::config::kept`; `WATCHERS` and `EXPORT_ERRORS` mirror core strings.
- `EDITORS` from `lib/editor.ts` (F-26); `applyTheme`/`applyFonts` (F-54); `ChoiceMenu` (`lib/OpenMenu.tsx`, F-26) used by the Sessions menu.
- UI fields `keys`, `scale`, `theme`, `density`, `fontSans`, `fontMono`, `followAgainSeconds`, `screen`.

#### Not covered
- `NumberField` blur with a non-number: a `type=number` input yields `""` for junk, so it takes the tested empty-string path (`Screens.tsx:500–505`, value put back). With `cents`, "10.555" is finite and ≥ 0 → saved as 10.555 (`step 0.01` is a hint, not a check). Not tested; small.
- `RiskRules` with `rules.error`: the error shows in "your rules" (`:930–931`) and the built-in table still renders from `builtin`. If the reply never comes (an older server): "…" for ever, no timeout. Not tested.
- `RiskRules` "Edit rules…" clicked before the mount's `rules` reply arrived: `edit()` sets `rules: null` and `opening` (`:856–860`); the **mount's** reply then lands first and the effect at `:846–855` sends `open_path` for a file `rules_init` may not have written yet. Race; not tested; wrong (small).
- The webhook box is a bare `defaultValue` input (`:739–750`), not keyed by value like `TextField` (`:311`): a `webhook_url` changed elsewhere (Import…, another window) does not show until the screen reopens. An invalid URL typed is kept in the box, not saved, with no word. Not tested.
- "Send a test" with an empty box returns silently (`:755–756`). Not tested.
- The toggles `notify.compaction` (`:697`), `outliers` (`:601`), `notify.approval/question/finished/danger/secret/task` (`:669–689`), `launch_at_login` (`:783`), `recording` (`:788`) and the `time` fields `notify.quiet_from/to` (`:702`) are rendered and never clicked in a test (grep for `notify.compaction` and `outliers` in the shell tests: none). Each goes through the same `set()`; the key names are the only thing a test would catch (a typo breaks the notifier silently).
- `archive_days`/`archive_max_mb` min 0 ("no limit"); `debug.keep_*` min 1 — only `archive_days` and `follow_again_seconds` are tested.
- Import… with a `layouts` entry that is not a tree: `layout_put` is sent unchecked (`:434–435`); `parse` fails later on load ("no layout named"). Not tested.
- Import… of `follow.pin` from another machine: forgotten at the next start (F-42). Fine.
- `ConfigFile` Export… if the hub's `layouts` list is the same array it already holds: `useBoard((s)=>s.layouts)` changes identity on every `layouts` frame (`apply.ts` sets `f.names`), so the `[names]` effect fires. Right; not tested for a second export in a row.
- The screen's `Settings` reads the whole `settings` object; every `settings_put` echo re-renders the table. Acceptable.
- `applySettings` is called both by `Settings.set()` locally and by the `Shell` effect on the store's `settings` (`Shell.tsx:358–359`): two applications per change, idempotent.

#### Findings for changes.md
- `Screens.tsx` (1,609 lines) holds five screens, the settings sub-fields, `DEFAULTS`, the replay bar and the help loader. `Settings` alone is `:514–829` (315 lines) with the rows as JSX; `Sessions` `:1012–1278` (266 lines). Severity: should fix (split: `shell/Settings.tsx` (DEFAULTS, setting, applySettings, clampScale, KeysEditor, FontPicker, EditorPicker, TextField, NumberField, RiskRules, WatcherSwitches, ConfigFile, keptSetting, saveAs), `shell/Sessions.tsx` (SessionRow, Sessions), `shell/Export.tsx` (FORMATS, download, EXPORT_ERRORS, Export), `shell/ReplayBar.tsx` (SPEEDS, ReplayBar), `shell/Screens.tsx` (TITLES, Help lazy, HelpBoundary, Screens)). Imports today: `Shell.tsx` takes `ReplayBar, Screens, applySettings, clampScale`; `Home.tsx`/`PaneMenu.tsx` take `type SessionRow`; the split changes those four import lines only.
- `DEFAULTS` is the board's copy of SPEC 12 (`Screens.tsx:48–83`): a default changed in the core (e.g. `notify.compaction_share`) and not here shows the old value in Settings while the notifier uses the new one. Severity: should fix in the long run (the `settings` frame could carry defaults, PRO) — nice to have for v1 (document in SPEC 12 that the board's `DEFAULTS` mirrors the table).
- `SessionRow` type is defined in `Screens.tsx:993` and imported by `Home.tsx:14` and `PaneMenu.tsx:25`; it is the `sessions` frame's row and belongs in `store/types.ts`. Severity: nice to have.
- "Edit rules…" race (above) — `Screens.tsx:843–860`. Severity: nice to have (wait for a `rules` reply whose arrival follows the `rules_init` ask: mark `newestBefore` as Export does, or have the server answer `rules_init` with its own frame type).
- The webhook box not keyed by value — `Screens.tsx:739–750`. Severity: nice to have (use `TextField` with the URL check in `onSave`).

#### Notes (interconnection)
`Settings` is 315 lines of JSX inside the 1,609-line `Screens.tsx` and knows every settings key of every feature; `DEFAULTS` mirrors SPEC 12 and the core by value. A new setting touches the core's reader, this screen, SPEC 12, the help and often `config::kept`. The split proposed in changes.md C1 changes four import lines.

### F-52 The sessions screen and the day view

<!-- BRD-2 -->

#### Promise
SPEC 3.6 "Sessions" (table columns, search box, Follow for a running one, Replay for every row,
the speed; Keep and delete per owner's note 16: right-click or ⋯, Keep, Keep this project's
sessions, Delete… with notes only when ticked, checkbox column with Shift+click range, never a
running/followed/recorded session, sizes under the table) and "The day view" (53×7 local days,
Monday on top, colour by working time/cost/turns/test pass rate, click filters, again clears);
DECISIONS 2026-12-11 note 16 (the three requests carry query and day so the answer keeps the
filter; `kept` marks from files; `session_running`/`bad_frame`); BRD-8 (local day); FLW-4c/note 13
(a running row is followed, not replayed). Help `40-screens.md` "Sessions and replay", "Keep and
delete", "The day view".

Code-only: the default replay speed is 10× (`Screens.tsx:1016`); `days {since: 366}`
(`:1027`); the day title format "Tue 10 Nov · 3 sessions · 2h10m working · $4.21" (`DayView.tsx:67–79`);
future days are drawn unclickable (`:111`, `:128`); 🔒 with two different titles for kept vs
project-kept (`Screens.tsx:1241–1251`); the search box has `autoFocus`; `sessions` is sent on
every keystroke (no debounce); the errors list is capped at 20 (`apply.ts:137`).

#### Code (BRD)
- `app/src/shell/Screens.tsx:993` `SessionRow` — the row type (`kept`, `project_kept` optional).
- `app/src/shell/Screens.tsx:1111` `Sessions` — sends `sessions {query|null, day?}` on query/day change and `days {since:366}` once; `open(r)` → `startReplay(id, speed, …, replayLabel)`; `followRow(id)` → `follow(id, …, "sessions")` and closes the screen; the pick set with Shift ranges (`pick`, `:1060–1078`); `targets(r)` (picked rows or the row); the refusal watcher (`:1186–1197`: `askedDelete` holds the delete's `req`; the errors that carry it → notice "not deleted: …"; a refusal, or the `sessions` answer with that `req`, ends the ask; changes.md B5); `remove()` sends `sessions_delete {ids, notes, …filter, req}`; `menuFor(r)` builds the `ChoiceMenu` (Keep/Unkeep, Keep this project's sessions / Stop keeping, Delete…); the table with checkbox, date (`localTime`), project, 🔒 + title, turns, cost, size, actions (Follow when running, Replay, ⋯); the confirm bar (`role=alertdialog`); "No archived sessions match."; the sizes line.
- `app/src/shell/DayView.tsx:9` `DayRow`; `:20` `SERIES` (the four colourings); `:33` `dayOf(d)`; `:39` `grid(today)` (53 weeks ending with today's week, Monday first); `:67` `dayTitle(day, r)`; `:81` `DayView({rows, picked, onPick, today})` — levels 1–5 by `ceil(v/max*5)` as `color-mix` of the accent; the "colour by" select; "every day" when picked.
- `app/src/shell/Shell.tsx:176–185` `boardKey("sessions")` toggles the screen; `hash.ts:28–29` `#sessions`.

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "sessions: the table filters through the server; a row opens a replay" — `sessions {query:null}` then `{query:"demo"}`; the row's text (local time, project, title, turns, $0.50, 20.0KB, Replay, ⋯); a click sends `replay speed 10`; the bar; back to live.
- `app/src/shell/Screens.test.tsx` › "sessions: a running session is followed, not replayed; Replay stays (FLW-4c, note 13)" — Follow/Replay/⋯ on a running row, Replay/⋯ on an archived one; the row click subscribes, no pin, the screen closes; Replay on the running row replays at 10×.
- `app/src/shell/Screens.test.tsx` › "sessions: the day view shows a year of days; a click filters the table to one (phase 9.3c)" — the test sets the date; the file's `afterEach` puts the real one back (`vi.useRealTimers()`), where the test's last line did and a failure before it left the date set for the tests after it (issue 36; seen both ways). `days {since:366}`; 371 squares; Monday top of the last column; three coloured; level 5 and the title; a click → `sessions {query:null, day}`, `picked`; a second click clears.
- `app/src/shell/Screens.test.tsx` › "sessions: rows are picked, kept and deleted from their menu; the sizes under the table (note 16)" — "archive 1.2GB · index 180.0MB"; 🔒 on the kept row; right-click menu lines "1 Keep", "2 Keep this project's sessions", "3 Delete…"; `sessions_keep {ids, keep:true, query}`; "Unkeep"; `sessions_keep_project`; a Shift range picks a, b, c; the ⋯ menu acts on 3; Delete… asks, Cancel; Delete with notes → `sessions_delete {ids, notes:true, query}`; a `session_running` error → "not deleted: …".
- `app/src/shell/Strip.test.tsx` › "note 13: a session picked in Sessions, it ends during a replay, back to live stays on it (FLW-4)" — Follow from the table.
- `app/src/App.test.tsx` › "#sessions in the address opens the sessions screen (the tray's menu)".

#### Shares
- Store fields `sessions`, `sessionsTotal`, `days`, `live`, `errors` with F-41, F-43 (Home reads `sessions`), F-45 (the pane menu's archived step reads `sessions`); frames `sessions {query, day}`, `days {since}`, `sessions_keep`, `sessions_keep_project`, `sessions_delete`, `replay`, `subscribe` with F-20 (retention/keep/delete, core), F-21 (index), F-28.
- `follow` (F-42), `startReplay`/`replayLabel` (F-27), `ChoiceMenu` (`lib/OpenMenu.tsx`, F-26's menu reused), `localTime`/`parseTs`/`money`/`size` (`lib/format.ts`).
- `SessionRow` type with F-43 and F-44/F-45 (imports).
- Error codes `session_running`, `bad_frame`, `delete_failed` with F-20/F-29 (the server's `error` frame has no request id).

#### Not covered
- `sessions_delete`'s answer keeps this screen's filter (the request carries its `query`/`day`), and a later `sessions` reply to Home or to the pane menu no longer replaces the screen's rows: each asker has its own field by its `req`'s prefix (changes.md B6, see F-43). The routing has no test of its own.
- `newestBefore.current` null → `indexOf(null)` is −1 → `slice(0)`: before any error every error counts; fine. The errors array keeps 20: if 20 errors arrive after the ask the marker falls off and `indexOf` is −1 again → all 20 count, all newer than the ask. Right.
- `pick()` with Shift when `lastPick` is no longer in `rows` (the table re-filtered): `indexOf` −1 → single pick. Right; not tested.
- The picked set is not cleared when `rows` change (a new query): ids no longer in the table stay picked and `targets()` filters by `rows`, so they are ignored; the count in the menu's label uses `targets`, right. `setPicked(new Set())` after a delete only.
- Keep/Unkeep on a mixed pick (`allKept` false → `keep: true` for all) — the label says "Keep"; fine; not tested.
- The project-kept item is offered when `r.project` is set even for a multi-row pick: it acts on **that row's** project only, while the label does not say so. Not tested; small.
- `DayView` with a `rows` entry for a future day (clock skew): `day > end` → level 0, unclickable. Right.
- `dayTitle` for a day with no row says "· nothing" — the hover for an empty day; not tested.
- `SERIES["test pass rate"]` null when no tests → level 0; not tested.
- The replay speed select in the Sessions bar and the ReplayBar's share `SPEEDS` but not the chosen value: a replay opened at 10× from Sessions then changed to 60× in the bar does not change the Sessions default. Fine.
- Running rows in the table: `runs(r.id)` uses `live` incl. `has_log:false` pickers (`:1033–1034`, no `hasLog` filter), unlike the strip. A `claude --resume` picker row (if ever indexed) would show "Follow". Edge; not tested.

#### Findings for changes.md
- Fixed (changes.md B5): `askedDelete` holds the delete's `req` and is cleared by a refusal that carries it or by the `sessions` answer with that `req` (`app/src/shell/Screens.tsx:1186-1197`), so a later error of another request is never said as "not deleted: …": `Screens.test.tsx` › "sessions: rows are picked, kept and deleted from their menu; the sizes under the table (note 16)".
- Fixed (changes.md B5): an `error` carries its request's `req`, so the screen says only the refusals of its own delete, whatever their code (`DELETE_ERRORS` is gone): `Screens.test.tsx` › "sessions: rows are picked, kept and deleted from their menu; the sizes under the table (note 16)" (an error with another `req` is not shown, the delete's is).
- `Sessions` sends a `sessions` request per keystroke (`:1019–1025`); `Search` does the same (`Search.tsx:111–121`). Severity: nice to have (a 150 ms debounce; the hub's index query is cheap but the reply replaces rows under the user's cursor).

#### Notes (interconnection)
The sessions screen combines F-20 (keep, delete), F-21/F-22 (the rows, the day view), F-27 (Replay), F-42 (Follow), F-26's `ChoiceMenu`, and shares `useBoard.sessions` with Home and the pane menu (changes.md B6). Its delete has no reply path of its own (B5).

### F-53 The help screen

<!-- BRD-2 -->

#### Promise
SPEC 3.6 "Help" ("the documentation inside the board, from `docs/help/`, with a table of
contents and a filter box; every key shown with its current binding"); SPEC 13 rule 13 (the help
changes with what the user sees); DECISIONS 2026-12-11 note 1 (only the help loads on demand,
React.lazy, 44.92 kB); help `10-start.md` "Help" ("the filter box above hides what does not
match"); `#screen/help/<section>` (hash.ts).

Code-only: pages are ordered by their file number (`Help.tsx:40–45`); headings `#` and `##` cut
sections, headings inside fenced code are skipped (`:49–52`); the TOC entries and `data-section`
ids are GitHub-style slugs (`slug`, `:31–37`, shared with `scripts/check-links.mjs`); links
`page.md#id` or `page.md` navigate inside the help (`:133–152`), `http(s)` links go through
`linkProps` (the app's `shell open_url`); `{key:id}` becomes inline code "⌨id" then a `<kbd>`
(`:157`, `:125–132`); the filter searches titles and bodies with the **current** key names
(`searchable`, `:73–77`); a failed load says "The help could not be loaded: reload the board."
(`Screens.tsx:1453–1456`); "loading help…" meanwhile (`:1477`).

#### Code (BRD)
- `app/src/shell/Help.tsx:14` `FILES` — `import.meta.glob("../../../docs/help/*.md", {query:"?raw", eager:true})`.
- `app/src/shell/Help.tsx:31` `slug(heading)`; `:40` `sections(files)` → `Section[]` (`id`, `level`, `title`, `body`, `page`).
- `app/src/shell/Help.tsx:70` `KEY` regex; `:73` `searchable(s, keys)`.
- `app/src/shell/Help.tsx:79` `KeysTable` — `DEFAULT_KEYS` with `current()` bindings, scope/panes, "· fixed".
- `app/src/shell/Help.tsx:113` `Body({text, go})` — `react-markdown` with `skipHtml`; custom `code` (⌨ → `<kbd>`) and `a` (internal → `go`, external → `linkProps`); `{keys-table}` split.
- `app/src/shell/Help.tsx:172` `Help` — TOC (filter input stops key propagation except Escape), the filtered sections, `go(page, id)` clears the filter and scrolls to `[data-section]` after a tick; `helpAt` → `go(at, at)` on mount/change; "Nothing in the help matches “…”".
- `app/src/shell/Screens.tsx:1441` `Help = lazy(() => import("./Help")…)`; `:1444` `HelpBoundary`; `:1474–1481` the `Suspense` fallback.
- `app/src/shell/Shell.tsx:176–185` `boardKey("help")` (`?`), `:254–259` `#screen/help[/section]` → `helpAt`.

#### Tests (BRD)
- `app/src/shell/Help.test.tsx` › "? opens the help screen, Escape closes it" — "loading help…" first, then the "Getting started" heading; Escape.
- `app/src/shell/Help.test.tsx` › "#screen/help opens it too (the desktop app's Help menu)" — hash cleared.
- `app/src/shell/Help.test.tsx` › "every pane in the registry has its section in the panes page" — `20-panes.md` has "## … (`<id>`)" for every pane (SPEC 13 rule 13).
- `app/src/shell/Help.test.tsx` › "the keys table lists every key with its current binding" — every `DEFAULT_KEYS` id; `zoom` follows `useUi.keys`.
- `app/src/shell/Help.test.tsx` › "{key:zoom} in the text shows the key as it is now".
- `app/src/shell/Help.test.tsx` › "the filter hides the sections without the text" — all sections first; "webhook" keeps `a-webhook`, drops `zoom`.
- `app/src/shell/Help.test.tsx` › "pages come in the order of their numbers" — `10-start.md` first, `90-troubleshooting.md` last.

#### Shares
- `docs/help/*.md` bundled at build (the CLAUDE.md docs checklist: a user-visible change edits the help) with every feature's help text; `scripts/check-links.mjs` shares `slug`'s rule.
- UI fields `keys` (F-50), `helpAt`, `screen`; `DEFAULT_KEYS`, `current`, `hint`, `shown` from `lib/keys.ts`.
- `linkProps` from `lib/links.ts` (the app's `shell open_url`, F-30/SYS; BRD-1).
- `react-markdown` (the same renderer the messages pane uses, DECISIONS note 1).
- Hash `#screen/help`, `#screen/help/keys` with F-33 (`menu-actions.json`).

#### Not covered
- The lazy import failing: `React.lazy` rethrows the rejected import during render, so `HelpBoundary` (`Screens.tsx:1444–1461`) catches it and shows the message. Not tested (no test makes the dynamic import reject).
- `#screen/help/<section>` scrolling: `helpAt` is set (`Shell.tsx:257`) and `Help` calls `go(at, at)` (`Help.tsx:198–200`) — the `scrollIntoView` is a `setTimeout` and jsdom has no layout; no test checks that the section is reached, only that `#screen/help` opens.
- Opening the help a second time at the same `helpAt` while it is already open: `screen` unchanged → `Screens`' memo keeps the mounted `Help`; `helpAt` unchanged → the effect does not fire → no scroll. Not tested; wrong (small).
- A `{key:<id>}` whose id is not in `DEFAULT_KEYS`: `hint` returns "" → an empty `<kbd>`. Not tested; a doc typo would show nothing.
- Two headings with the same slug across pages (e.g. two "## Settings"): duplicate `data-section`, `go` finds the first. Not tested.
- The TOC `<a href="#help-…">` with `preventDefault` — a middle-click opens the board's address with that hash, which `parseHash` ignores. Fine.
- The help filter with `Escape`: the key propagates to the shell's listener which closes the screen (`over` allows Escape while typing, `Shell.tsx:441–442`). Not tested with the filter focused.

#### Findings for changes.md
- No reload path from a failed help import — `Screens.tsx:1444–1461` says "reload the board"; a retry button (reset `failed` and re-import) would be cheap. Severity: nice to have.
- The same `helpAt` twice does not re-scroll — `Help.tsx:198–200`, `Shell.tsx:254–259`. Severity: nice to have (bump a counter with `helpAt`, or clear `helpAt` after the scroll).

### F-54 Theme, density, text size, fonts

<!-- BRD-1 -->
_BRD-1: Theme, density, text size, fonts — board half (theme.ts)_

#### Promise
SPEC 9.4 (`docs/SPEC.md:695-702`): CSS custom properties on `:root`, overridden under `[data-theme="light"]`; follow the system unless the user chose; respect `prefers-reduced-motion`; two bundled fonts (JetBrains Mono, Inter); sizes 13/16/28 px; compact density 12 px and 0.75 paddings. Appendix C (colours). `docs/DECISIONS.md:135-136` (the colours below 4.5:1 are listed and the test fails if the list changes — the list is now empty: `theme.test.ts:30`), `:411` (text size as `ui_scale`, CSS `zoom` on the root), `:570` (fonts as `font_sans`/`font_mono` settings). The code promises `MARKS`/`ON_MARKS` contrast for the find marks (`theme.ts:46-49`) and quoting a user-typed font name with the bundled fallback (`theme.ts:88-89`).
#### Code (BRD)
- `lib/theme.ts:4` `TOKENS` (dark and light), `:45` `SURFACES`, `:48` `MARKS`, `:49` `ON_MARKS`, `:50` `TEXT`.
- `lib/theme.ts:64,72` `luminance`, `contrast(a, b)` — WCAG ratio.
- `lib/theme.ts:77,80` `ThemeChoice`, `resolveTheme(choice, systemDark)`.
- `lib/theme.ts:90` `applyFonts(sans, mono, doc)` — `--font-sans`/`--font-mono` on the root, removed for "".
- `lib/theme.ts:112` `applyTheme(choice, density, doc)` — `data-theme` and `data-density` on the root; follows `prefers-color-scheme` changes while on "system"; returns the unsubscribe.
- `store/ui.ts:29-35` `UiState.theme`, `density`, `fontSans`, `fontMono`, `scale`.
- `lib/instruments.tsx:24-34` — canvases watch `data-theme` to redraw (F-67).
- `shell/Shell.tsx:305-324,453-456` (read for context): the effects that call `applyTheme`/`applyFonts`; Cmd+/Cmd−/Cmd+0 → `scale`, `ui_scale`, CSS `zoom`.
- `lib/theme.css:81` `@media (prefers-reduced-motion: reduce)` and `app/src/App.tsx:2-5` (the two fonts imported) — outside the brief's list but in `lib/`; noted, not reviewed.
#### Tests (BRD)
- `lib/theme.test.ts` › "the system theme is followed unless one is chosen".
- `lib/theme.test.ts` › "every text colour reaches 4.5:1 on every surface" — the list below is empty; `contrast(#000, #FFF)` ≈ 21.
- `lib/theme.test.ts` › "text on a find match reaches 4.5:1 in both themes (9.9a)".
- `App.test.tsx` › "in the app, Cmd+ and Cmd- scale the board and save it; Cmd+0 resets" — `scale` 1.1/0.9/1, `document.documentElement.style.zoom`, `settings_put {ui_scale}`.
- `lib/instruments.test.tsx` › "a gauge draws again when the theme shown or its size changes (BRD-18)" — `data-theme` change redraws (F-67).
#### Shares
- `useUi.theme`, `density`, `fontSans`, `fontMono`, `scale` with F-51 (Settings writes them) and the Shell (applies them from `useBoard.settings` keys `theme`, `density`, `font_sans`, `font_mono`, `ui_scale`: F-24).
- `document.documentElement.dataset.theme` with F-67 (`useCanvas` watches it), F-77/F-81 (canvas panes read `TOKENS`-named properties through `getComputedStyle`).
- the hash grammar `#theme/x`, `#density/x` (`docs/DECISIONS.md:336`, `shell/hash.ts`) with F-33.
#### Not covered
- `applyTheme` and `applyFonts` have no unit test (DOM effects; jsdom's `matchMedia` is undefined, so `media?.` short-circuits and "system" resolves dark: `theme.ts:121` `media?.matches ?? true`).
- The "system" listener (`theme.ts:126`) is registered even when the choice is `dark`/`light` (then `set` ignores `media`), and removed by the Shell's effect cleanup; harmless.
- `prefers-reduced-motion` (`theme.css:81`) and the 13/16/28 px sizes and compact 12 px are CSS; no test.
#### Findings for changes.md
- None in `theme.ts`.

<!-- BRD-2 -->
_BRD-2: Theme, density, text size, fonts — shell half_

#### Promise
SPEC 9.4 (CSS custom properties; follow the system unless chosen; bundled Inter and JetBrains
Mono; compact density); SPEC 12 (`theme`, `density`, `font_sans`, `font_mono`, `ui_scale`); help
`10-start.md` "Zoom" (Cmd+/−/0 in the app; "Text size" with − and + in Settings; compact
density; the fonts) and `40-screens.md` "Settings".

Code-only: `ui_scale` is applied as `document.documentElement.style.zoom` (`Shell.tsx:326–330`),
clamped to 0.5–2 in tenths (`clampScale`); the notice "text N %"; the font presets (`FONTS`,
`Screens.tsx:199–208`) and a custom name quoted with the bundled font after it (`applyFonts`,
`lib/theme.ts`, tested in `Screens.test.tsx`).

#### Code (BRD)
- `app/src/shell/Shell.tsx:305–306`, `:321` — `applyTheme(theme, density)` on change; `:322–324` `applyFonts(fontSans, fontMono)`; `:325–330` the zoom; `:447–461` Cmd±/0.
- `app/src/shell/Screens.tsx:91–106` `applySettings` (theme, density, fonts, scale into the UI store); `:467` `clampScale`; `:591–598` the Theme/Density selects; `:603–626` Text size; `:627–646` the two `FontPicker`s; `:199` `FONTS`, `:210` `FontPicker`.
- `app/src/shell/Shell.tsx:272–281` `runHashAction("theme"|"density")`.

#### Tests (BRD)
- `app/src/shell/Screens.test.tsx` › "settings: the theme applies at once and is saved", "settings: a font applies at once as a CSS variable and is saved", "settings: a custom font or editor is saved when its field is left, not per key (BRD-29)".
- `app/src/App.test.tsx` › "in the app, Cmd+ and Cmd- scale the board and save it; Cmd+0 resets".
- `app/src/shell/hash.test.ts` › "the actions do what their keys do" — `#theme/dark`.

#### Shares
- Settings `theme`, `density`, `font_sans`, `font_mono`, `ui_scale` with F-24; UI fields `theme`, `density`, `fontSans`, `fontMono`, `scale`; `applyTheme`/`applyFonts` (`lib/theme.ts`, BRD-1); hashes `#theme/*`, `#density/*` (F-33); `data-theme` on `<html>` read by every pane's CSS and the games (F-81).

#### Not covered
- The density select (`compact`) is never changed in a test; `applyTheme`'s density half is tested in `lib/theme.test.ts` only.
- The Settings "−"/"+" text-size buttons (`Screens.tsx:606–620`) are not clicked in a test (only Cmd± through the shell).
- `#density/compact` through `runHashAction` is parsed, not run.
- `style.zoom` in a browser tab is applied too (the comment says a browser tab has its own zoom, but `scale` from the settings applies everywhere, `Shell.tsx:326–330`); only the Cmd± **keys** are app-only. Right by the help ("Text size… with − and + for a browser tab"); not tested in a browser context.

#### Findings for changes.md
- None.

### F-55 Copy: an entry, the board as text, the resume command

<!-- BRD-1 -->
_BRD-1: Copy: an entry, the board as text, the resume command — board half (summary.ts, resume.ts)_

#### Promise
SPEC 3.3 "Copy" and 3.4 `copy_board` `Ctrl+y` ("copy the board as text (phase 9)"); E.6 "Copy feedback" ("copied <what> (<n> lines)"); `summary.ts:1-4`: the state line, what Claude waits for, the last five commands, the files changed, the tests, the cost and the findings, from the slices only, 40 lines at most (`MAX_LINES`). `resume.ts:1-2` (note 35): "Copy resume command" copies `cd "<cwd>" && claude --resume <id>`; ccboard never runs `claude`.
#### Code (BRD)
- `lib/summary.ts:11` `MAX_LINES`; `:14` `FINDINGS` (the finding kinds of the errors slice); `:18` `boardText(s, now)` — main's state word and elapsed, folder, turn; the open question or the approval; the last five Bash commands with glyph and duration; files changed (≤ 10, relative to cwd); the last test run; cost and context share; findings by kind; cut at 40 lines.
- `lib/resume.ts:7` `resumeCommand(cwd, id)` — `"` escaped; `:12` `copyResume(cwd, id, copy)` — copies and notices.
- `lib/notice.ts:31` `copied(text)` — "copied N lines"; `layout/Board.tsx:209-212` the pane's `copy` → `whenCopied(api.copy(text), () => notify(copied(text)))`. Issue 39 (sweep 3, finding 13): `BoardApi.copy` gives the clipboard's answer (`lib/notice.ts` `toClipboard`: false on a refusal or with no clipboard), and `whenCopied` says the caller's words on success and "not copied" (`NOT_COPIED`) on a refusal; a copy that gives nothing (a test's stand-in) counts as taken, at once. Callers: a pane's copy, the resume command (`lib/resume.ts`), the board's address in Settings, `copy_board`, the search screen's `y`.
- `main.tsx:37` `copy: toClipboard` (it was `(text) => void navigator.clipboard?.writeText(text)`, the answer thrown away: issue 39).
- `shell/Shell.tsx:216` `boardText(useBoard.getState(), Date.now())` on `copy_board` (read for context).
#### Tests (BRD)
- `lib/summary.test.ts` › "the board as text: state, commands, files, tests, cost; nothing for empty slices (phase 9.4d)" — the first line `NOT RUNNING · 0s · demo · turn N`; five commands with glyphs and durations, the sixth left out; `Files changed: 2`; the test line; `Cost: $0.50 · context 0%`; no Question/Approval/Findings; ≤ 40 lines.
- `lib/summary.test.ts` › "an empty board is one line" — "NOT RUNNING".
- `lib/resume.test.ts` › "the resume command: cd to the folder, then claude --resume the id (note 35)".
- `lib/resume.test.ts` › "a folder's name never runs as a command when the line is pasted (CodeQL)" — the folder goes in single quotes, where a shell expands nothing: `$(…)`, backticks, a last `\` and double quotes stay text; a `'` is closed, escaped and opened again.
- `lib/resume.test.ts` › "an id that is not a session id is left out: --resume alone asks" — `s1; rm -rf ~` or an empty id gives `cd '/w' && claude --resume`.
- `App.test.tsx` › "notices: zoom and copy say what happened, then go after 3 s" — a pane's `copy("a\nb")` notices "copied 2 lines", gone after 3 s; since issue 39 the test gives jsdom a clipboard and waits for its answer.
- `lib/copy.test.tsx` (issue 39) › "a pane's copy says copied when the clipboard took the text, not copied when it refused"; › "the board's own copy asks the clipboard: a refusal, or no clipboard at all, is not copied"; › "the resume command is said to be copied only when it was"; › "the board as text and a search hit's line are said to be copied only when they were" (Ctrl+y: "copied board (N lines)"; `y` on a search row: "copied the line"). Each failed before its fix: the notice said "copied …" after a refusal.
#### Shares
- `subs.main.*` (`session.cwd`, `meta.turns`, `status`, slices `turns`, `calls`, `questions`, `files`, `tests`, `cost`, `errors`) with F-41 — `boardText` reads main only (a leaf on `s2` is not in the copy).
- `shell/Strip.tsx` `WORDS`, `elapsed` and `panes/commands/data.ts` `GLYPH`, `Call` — `summary.ts:5-6` imports from the shell and a pane (a `lib/` module depending upward).
- `BoardApi.copy` with every pane (`PaneProps.copy`) and `shell/Home.tsx`/`shell/Strip.tsx` (`copyResume`).
- `useNotice` (`lib/notice.ts`) with F-42 (the strip shows it) and everything that notices.
#### Not covered
- `boardText` with `needs_input` and an open question, with `needs_approval` and a running call, with findings, with more than 10 files ("… N more"), and the 40-line cut: the fixture has none of these.
- `copyResume`'s notice and a refused or missing clipboard are under `lib/copy.test.tsx` since issue 39 ("not copied"). Not reached: the files pane's own "path copied" beside the file (`panes/files/index.tsx` `setCopied`, set as the key is pressed; that commit and the next did not change it), and a user pane, which gets no answer to its `copy` message (the board's notice says it). Whether the app's webview refuses a write is not run.
- A folder with `$` or a backtick: `resumeCommand` escapes only `"`, so a shell would expand them inside the double quotes. Rare; untested.
#### Findings for changes.md
- `lib/summary.ts:5-6` imports `shell/Strip` and `panes/commands/data` from `lib/`: `lib/` is otherwise below both. Architecture; nice to have (move `WORDS`/`elapsed`/`GLYPH` to `lib/format.ts` or a `lib/words.ts`).
- Fixed 2026-12-12 (CodeQL, high): the folder was in double quotes with only `"` escaped, so `$(…)`, a backtick or `\` in a folder's name ran or broke on paste; it is in single quotes now, and a non-id is left out.

<!-- BRD-2 -->
_BRD-2: Copy: an entry, the board as text, the resume command — shell half_

#### Promise
SPEC E.6 "Copy feedback"; help `10-start.md` "Copy and bookmarks" (`Ctrl+y` and View → Copy
board as text: 40 lines at most); note 35 (Copy resume command on an ended tab or card).

#### Code (BRD)
- `app/src/shell/Shell.tsx:214–220` `boardKey("copy_board")` — `boardText(useBoard.getState(), Date.now())` → `copy` → notice "copied board (N lines)" once the clipboard took it, "not copied" when it refused (`whenCopied`, issue 39).
- `app/src/shell/Strip.tsx:542–552` — ⧉ on an ENDED tab → `copyResume(r.cwd, r.id, api.copy)`; `Home.tsx:105–112` the card's button.
- `app/src/shell/context.ts:13–17` `BoardContext` default `copy` → `toClipboard`; `BoardApi.copy` returns `Copied` (a promise of whether the clipboard took the text, or nothing).
- `app/src/shell/Search.tsx:124–127` `copy(h)` → "copied the line" through `whenCopied` (issue 39).

#### Tests (BRD)
- `app/src/shell/Home.test.tsx` › "Copy resume command on an ended card puts the line in the clipboard (note 35)".
- `app/src/App.test.tsx` › "notices: zoom and copy say what happened, then go after 3 s" — a pane's `copy` → "copied 2 lines" notice (the notice area; the pane's copy is F-55's pane half).
- `app/src/lib/summary.test.ts` (BRD-1) tests `boardText` itself.

#### Shares
- `boardText` from `lib/summary.ts` (which imports `WORDS`, `elapsed` from `Strip.tsx:5`); `copyResume` from `lib/resume.ts`; `BoardApi.copy` (the app's copy goes through the context, `main.tsx`).

#### Not covered
- `copy_board` by its key is under `lib/copy.test.tsx` (issue 39), and `#key/copy_board` behind a screen or Home under `shell/hash39.test.tsx`.
- The ⧉ button on an ENDED **tab** (`Strip.tsx:542–552`) is not tested (only Home's card is).
- `boardText(…, Date.now())` reads the clock in production (fine); the test would need a fixed `Date`.

#### Findings for changes.md
- `lib/summary.ts:5` imports `WORDS`, `elapsed` from `shell/Strip`: a lib depending on a shell component file (with the Strip ↔ replay cycle, two libs now reach into `Strip.tsx`). Severity: should fix with F-42's split (move `WORDS`, `elapsed`, `projectOf` to `lib/format.ts` or `shell/follow.ts`).

### F-56 User panes and the pane SDK

<!-- FOL -->
_FOL: User panes and the pane SDK (core half: `panes.rs` discovery, manifest validation, install, CSP)_

#### Promise
Step 8.1 (module doc, panes.rs:1-16: a folder with `manifest.json` and static files, copied to
`<app dir>/panes/<id>/`, served under `/panes/<id>/` with a strict CSP, run in a sandboxed
iframe; what the user accepted is kept in `ccboard-install.json`); SPEC 9.2 (the pane
manifest: `id`, `title`, `kind`, `slices`, `tileThreshold`, `keys`…), SPEC 12 (`pane:<id>`
settings, 64 KB — the store's, not here), docs/USER_PANES.md and docs/PANES.md (not read
here; PAN's). Beyond the step text: `MAX_BYTES` 20 MiB per pane, `good_id` 1-40 chars
lowercase/digits/`-`, origins `https://host[:port]`/`http://…` only, no hidden files or
symlinks copied, atomic replace through a staging folder, `dev()` for `ccboard panes dev`.
#### Code (FOL)
- `crates/core/src/panes.rs:24` `dir` — `<app dir>/panes`.
- `crates/core/src/panes.rs:29` `INSTALL` (`ccboard-install.json`), `:32` `MAX_BYTES` (20 MiB).
- `crates/core/src/panes.rs:37` `struct Permissions` (`query`, `network: Vec<origin>`), `:46` `struct Manifest` (`id`, `title`, `kind` default `passive`, `slices`, `version`, `entry` default `index.html`, `permissions`, `rest` flattened for the board), `:81` `struct Accepted`, `:90` `struct Installed`, `:99` `enum PaneError` (`Manifest(String)` → "manifest.json: …", `Io`, `Missing(id)`).
- `crates/core/src/panes.rs:128` `good_id`, `:137` `good_origin`, `:151` `good_path` — the three validators (a path: relative, no empty/hidden/`..` parts).
- `crates/core/src/panes.rs:160` `read_manifest` — parse; `good_id`; non-empty title; kind `passive|active`; `entry` a good path **and** an existing file in the folder; every network origin good.
- `crates/core/src/panes.rs:194` `copy_tree` — recursive copy skipping dot-files, `node_modules`, the install record and symlinks; fails past `MAX_BYTES`.
- `crates/core/src/panes.rs:225` `install` — `accepted` is intersected with what the manifest asks (`query && manifest.query`; origins the manifest lists); copy to `.<id>.new`, write the record, remove the old folder, rename.
- `crates/core/src/panes.rs:254` `get` — `good_id`, `read_manifest`, the manifest's id must equal the folder name, the record (default when missing/bad).
- `crates/core/src/panes.rs:271` `list` — every folder that `get`s, sorted by id. `:283` `remove` — `Missing` when not installed, else `remove_dir_all`.
- `crates/core/src/panes.rs:293` `file`, `:301` `file_in` — a served file: `good_path`, not the record, canonical and inside the canonical folder, a regular file.
- `crates/core/src/panes.rs:312` `dev` — a pane from its own folder with everything it asks for accepted (`ccboard panes dev`).
- `crates/core/src/panes.rs:324` `csp` — `default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src <accepted origins or 'none'>; form-action 'none'; base-uri 'none'; frame-ancestors 'self'; sandbox allow-scripts`. The last directive says what the board's iframe says (issue 39; sweep 3, finding 15, hardening): the pane's page opened by itself as a tab ran in the server's own origin.
#### Tests (FOL)
- `crates/core/tests/panes.rs::install_list_remove` — an origin the manifest never asked for is dropped from `accepted`; `rest["tileThreshold"]` kept; `entry` default; `file` serves `lib/app.js`, refuses `.secret`, the install record, `../…` and a bad id; reinstall replaces (accepted reset); remove, then `Missing`.
- `crates/core/tests/panes.rs::bad_manifests_are_refused_with_the_reason` — `Bad Id`, blank title, kind `loud`, missing entry, `../index.html`, `ftp://x` → "manifest.json: …" naming the field.
- `crates/core/tests/panes.rs::the_csp_allows_the_accepted_origins_only` — `connect-src 'none'`, `default-src 'none'`, `frame-ancestors 'self'`, `sandbox allow-scripts` (issue 39, a new assertion that failed before, as the one added to `crates/serve/tests/server.rs::user_pane_files_are_served_under_their_csp`); one accepted origin appears in `connect-src`.
- **Issue 39, 2026-12-22, the manifest checks and the `panes` commands** (the line numbers above are from before these commits). The promise changes: a pane with a built-in pane's id is **refused at install** and by `panes dev`, not only left out by the board; `slices` and `tileThreshold` are checked. Code: `crates/core/src/panes.rs` `BUILT_IN` (25 ids, the board's registry written a second time), `slice_names` (`state::SLICES` plus `events` and `status`), `read_manifest` (also: a slice name of that list, a `tileThreshold` that is `{w, h}` numbers; since `get` reads with it, an installed pane that fails either is no longer listed, shown or removable, until a corrected install replaces it: by reading, no test), `read_new` (`read_manifest`, then no built-in id; what `install`, `dev` and the command's install and dev call), `good_path` (no `\`), `good_origin` (the port optional for both schemes; the refusal says so). `crates/cli/src/panes.rs`: `asks_for`, `database_question`, the `--yes` line before the copy, `allowed without asking: …` in `dev`, install's last line, and `Remove` deleting `pane:<id>` when the database file exists (`protocol::PANE_SETTINGS`, exported for it). Tests, each failed before its fix unless said:
  - `crates/core/tests/panes.rs::an_unknown_slice_and_a_bad_tile_threshold_are_refused_by_name` — `"turn"` refused with every name listed; every name of `slice_names` accepted; `session` and `system` refused; five bad thresholds refused, `{"w": 0, "h": 12.5}` and none at all accepted.
  - `crates/core/tests/panes.rs::a_built_in_panes_id_is_refused_at_install` — `cost`: the exact refusal, nothing copied, `dev` refuses too; one already in the panes folder is listed and removed.
  - `crates/core/tests/panes.rs::a_path_with_a_backslash_is_refused` — five paths with `\`; `file_in` for a file of that name; an `entry` with one. Not run on Windows.
  - `crates/core/tests/panes.rs::an_origin_may_leave_the_port_out_and_the_refusal_says_so` — four origins pass, five do not, the refusal's exact words.
  - `app/src/panes/builtin.test.ts` › "the core's list of built-in pane ids is the registry's" — reads `BUILT_IN` from the Rust source (the commit: seen failing with one id taken out).
  - `crates/cli/tests/cli.rs::panes_remove_deletes_the_panes_settings_and_yes_says_what_it_accepts` — the `--yes` line first, none for a pane that asks for nothing; `pane:letters` gone, `pane:letters-2` and `theme` kept; a pane not installed: exit not 0, its settings kept. `::panes_remove_makes_no_database_where_there_is_none` (the commit does not say it failed).
  - `crates/cli/tests/cli.rs::panes_install_ends_by_saying_to_reload_an_open_board`; `::panes_dev_says_what_it_allowed_without_asking` (unix; waits for the command to end with a 20 s deadline); `crates/cli/src/panes.rs` `the_database_question_says_what_the_database_holds`, `what_a_manifest_asks_for_in_words` (new with its function).
  - `crates/core/tests/footprint.rs::only_the_command_installs_and_removes_a_pane` (F-37's rows: no "the board's install", the remove row names `pane:<id>`).
  - Not covered: `good_origin` still takes `https://a:b`; the watcher of `panes dev` reads with `read_manifest`, not `read_new`; nothing tells an open board of an install or a remove.
#### Shares
- `<app dir>/panes/<id>/` and `ccboard-install.json` — footprint rows `crates/core/src/footprint.rs:125,269,317` (F-37).
- `panes::get/file/file_in/dev/csp` ← `crates/serve/src/routes.rs:152-164` (F-30: `/panes/<id>/<path>` with the CSP, no token, `Access-Control-Allow-Origin: *`); `panes::list/dev` ← hub.rs:1046-1050 (the `panes` frame to the board, F-29); `panes::get(..).accepted.query`/`dev` ← requests.rs:499-501 (the `query` permission gate for a pane's SQL, F-22).
- `panes::{read_manifest, install, list, remove, Accepted}` ← `crates/cli/src/panes.rs:67-201` (`ccboard panes install|list|remove|dev`, F-39).
- `Manifest.rest` carries the board's manifest fields (`tileThreshold`, `keys`) untouched to F-56's board half (SDK); `Manifest.slices` names F-04's slices.
- The `pane:<id>` setting (SPEC 12) is F-24's; `MAX_BYTES` here caps files, not settings.
#### Not covered
- `copy_tree` size cap counts **after** copying up to the file that passes 20 MiB (panes.rs:210-216): the staging folder is removed on error (panes.rs:241), fine; no test installs a pane over 20 MiB.
- `install` when the rename over an existing `target` fails (Windows, a file open in the old folder): the old pane is already removed (panes.rs:248-249) — a failed install leaves no pane. Untested.
- `good_origin` accepts `https://` + any `[A-Za-z0-9.-:]` text: `https://:` or `https://a:b:c` pass. Cosmetic; CSP would just not match.
- A manifest `id` that differs from its folder name after a manual copy: `get` returns None (panes.rs:260) and `list` skips it silently — no error surfaces. Untested.
- `file_in` follows symlinks **inside** the installed copy (none are copied, but a user can add one): `canonicalize` + `starts_with(root)` refuses one pointing out. Untested.
- `dev()` is tested through `ccboard panes dev` in `crates/cli/tests/cli.rs::panes_dev_stops_cleanly_on_sigterm` (SYS's) and, since issue 39, `::panes_dev_says_what_it_allowed_without_asking`, and directly for a built-in id (`a_built_in_panes_id_is_refused_at_install`).
- `csp` with `'unsafe-inline'` scripts — a documented choice of step 8.1 (not read here); no test checks the exact string, only fragments.
#### Findings for changes.md
- None blocking. `good_origin` leniency (above) is nice to have.

<!-- PRO -->
_PRO: User panes and the pane SDK (hub half)_

#### Promise
PROTOCOL.md `panes` → `panes[{manifest, accepted}]`, `pane_reload{id}` (a file of the `ccboard pane dev` pane changed), `query{pane, req, sql, params?, limit?}` → `query{pane, req, result|null, error?}` refused unless the install accepted the database; step 8.1/8.2; review PRO-6 = STO-6 (the SQL off the lock, a read-only connection, the limits of `ccboard query`); pane settings 64 KB (`pane:<id>`, requests.rs:36).
#### Code (PRO)
- `hub.rs:520/525` `Hub::set_dev_pane`, `dev_pane`; `hub.rs:245-246` `Inner.dev_pane`.
- `hub.rs:530` `Hub::pane_changed` — `pane_reload{id}` to every client.
- `hub.rs:1045-1059` `handle` `Panes` — `panes::list(app)`; the dev pane replaces an installed pane of the same id.
- `hub.rs:383-398` `receive` `Query` — permission checked under the lock (`pane_may_query`), then `pane_answer` on a `ccboard-query` thread (issue 39; sweep 3, finding 1, the server half): the answer goes through `Inner.query_tx`/`query_rx` and the next tick, which the worker wakes, sends it; a client gone meanwhile gets nothing. It ran inside `receive`, off the lock, and one client's frames are handled in order: N slow queries held that window's subscribe, history, settings and shell frames for N × 5 s. Without permission falls to `hub.rs:1060-1069` → `pane_query` → the refusal.
- `requests.rs:462` `Inner::pane_query` — the refusal text "this pane may not query the database (permissions.query)" or `pane_answer`.
- `requests.rs:495` `pane_may_query` — the dev pane's manifest asks for it, or `panes::get(app, id).accepted.query`.
- `requests.rs:507` `fn pane_answer` — `query::open_readonly` + `query_readonly(conn, sql, params, limit)` → rows or `error` text.
- `requests.rs:146-156` `SettingsPut` — `pane:<id>` over `PANE_SETTINGS_MAX` → `error too_big`.
#### Tests (PRO)
- `tests/hub.rs::user_panes_are_listed_and_query_needs_the_accepted_permission` — two installed panes listed with `accepted`; `asks`, `nobody`, `../trusted` refused with null result; `trusted` → `[[2]]` with `req 3`; a `DELETE` → an error mentioning read; `pane:trusted` 70 KB → `too_big`.
- `tests/hub.rs::a_pane_in_development_is_listed_and_reloaded` — the dev pane listed first with its asked permission accepted; `pane_changed` → `pane_reload`; its query answers.
- `tests/hub.rs::a_heavy_pane_query_never_holds_the_other_clients` — a 5 s runaway query: the other client's longest pong gap < 3 s (it was 1 s, which a machine that stalls for a second failed; 3 s still tells a held hub, 5 s, from a free one: issue 36, seen failing with the query run under the hub's lock); the error "the query was stopped after 5 seconds".
- `tests/hub.rs::a_heavy_pane_query_never_holds_its_own_windows_other_frames` (issue 39) — the same client sends a 5 s query and then a `panes` frame: the `panes` answer comes first (the frames came as `["query", "panes"]`, after 5 s, before). The three older tests of pane queries keep their assertions; they now tick until the answer is there, since it no longer comes inside `receive`.
#### Shares
- `panes::{list, get, dev, install, Installed, Accepted}` (`crate::panes`) with F-56's core/SDK half and F-39 (`ccboard panes`, `pane dev`); `store::query::{open_readonly, query_readonly}` with F-39 (`ccboard query`) and F-22 (`off_lock`); settings `pane:<id>` with F-24; the `query` frame's `req` with the SDK's request matching.
#### Not covered
- `pane_may_query` reads manifests from disk under the lock on every `query` (requests.rs:496-501, from hub.rs:390): small files, untested for cost.
- Any client can send `query` naming any permitted pane id (the hub cannot tell which pane sent it); by design (same origin), not documented here.
- `pane_reload` goes to every client even those without the pane; fine.
- `panes` with a dev pane whose manifest is broken (`panes::dev` Err) silently lists the installed ones only; untested.
- `limit` above 1,000 is clamped by `query_readonly` (STO's); untested here. The answer's size limits (8 MiB, one text 1 MiB) are STO's too: `tests/query.rs::an_answer_has_a_size_limit_and_a_long_value_is_cut` (F-22).
- A `ccboard-query` thread that cannot be started: a warning is logged and the pane gets no answer (by reading; the board stops counting the query after 30 s, the SDK rejects it then). Answers of two queries may come in another order than they were asked: each carries its `req`.
#### Findings for changes.md
- `hub.rs:1046/1050` and `requests.rs:496-501` read pane manifests under the lock (small; listed).

<!-- PAN -->
#### Promise
SPEC 9.2 last rule ("User panes (phase 8) get the same PaneProps through a bridge into a
sandboxed iframe, plus `query(sql, params)`"); docs/USER_PANES.md (the folder, install, what
the page may do, the SDK, the bridge tables); SPEC 3.5 (an active pane is unloaded while
hidden). The code promises more than the docs: a `pane dev` reload (`paneReloads`), a
`found` message with `steps: false`, and `init` re-sent on a session switch (documented in
USER_PANES "init … again when the board shows another session"). The docs promise more than
the SDK does in one place: USER_PANES says a second `init` "calls your listeners"; the SDK
once called only `onChange`; it now calls every typed listener (changes.md B9; see Not covered: not tested).
#### Code (PAN)
- `app/src/userPanes/index.tsx:33-39` `PING_MS`, `DEAD_MS`, `SETTINGS_MAX`, `settingsKey` — 5 s pings, 10 s to "failed", 64 KB, the `pane:<id>` key.
- `app/src/userPanes/index.tsx` limits per frame (issue 39; sweep 3, findings 1, 4 and 6): `OPEN_MAX` 4 open `history` requests and 4 open `query` requests, a further one answered at once with "too many history requests at once (4 at most)" or "too many queries at once (4 at most)"; a query the server has not answered for `QUERY_WAIT_MS` 30 s no longer counts (one sent while disconnected never is answered); `SETTINGS_SET_PER_SECOND` 10, a further one "too many settings.set in one second (10 at most)"; `HELLO_PER_SECOND` 2, a further `hello` is left out (it has no `req`). A frame remade (a reload, an active pane shown again) starts its own count (`use`, `noUse`), and each open history or query remembers the frame that asked: an answer for a frame that is no longer the pane's is dropped, and another frame's open queries are not counted. `settings.get` reads the pane's own key only (an inherited name such as `constructor` gives `undefined`); `settings.set` with a value JSON cannot hold (a BigInt, a cycle) is answered "settings.set needs a value JSON can hold"; a query's `limit` is at most `Number.MAX_SAFE_INTEGER`. `SELECT_TEXT_MAX` 4,096: `paneSelection` leaves out a `call` or a `file` longer than that (the review of 2026-12-22, 16).
- `app/src/userPanes/index.tsx:42-53` `propsData` — the data half of `PaneProps` sent to the page (mode, size, visible, focused, zoomed, selection, filter, atLatest).
- `app/src/userPanes/index.tsx` `paneSelection` (issue 39) — what a pane's `select` message may carry: a whole `turn`, and `seq`, `call`, `file` of their own kinds; everything else is left out. Before, the object went whole to `Board.tsx` `select`, which spread it after the frame's `type`: a pane with no permissions could send any client frame. `Board.tsx` now puts `type` and `sub` last too. Test: `userPanes.test.tsx` "a pane's select names a turn, a line, a call and a file, and nothing else reaches the server (issue 39)".
- `app/src/userPanes/index.tsx:57-70` `sliceData`, `readSlices` — a keyed slice becomes `{...rest, entries}`; `events`, `status`, `session` are not slices and are sent on their own.
- `app/src/userPanes/index.tsx:75-320` `useBridge` — the whole bridge: `init` on `hello` and on a `generation` change (:98-110, :266-269, review PAN-3); pane→board messages `select`, `copy`, `found`, `history`, `query`, `settings.get`, `settings.set` (:118-223); `query` refused without `permissions.query && accepted.query` (:163-170) and with a non-integer `req` (:173-176, review PRO-20), else sent as a `query` frame with `pane`, `req`, `sql`, `params` (strings), `limit` (:177-187); replies arrive through `useBoard.subscribe` on `queryReplies` keyed `<id>:<req>` and are deleted once delivered (:229-250); `props` posted when its JSON changes (:253-258); slices/events/status posted from a store subscription on the leaf's sub (:259-293), events only above `sentSeq`; ping loop (:296-310): a hidden *active* pane is not dead (PAN-4), any message clears `failed` (:122-123).
- `app/src/userPanes/index.tsx:322-356` `makeView` — one component for both modes; `pane_reload` (`paneReloads[id]`) triggers `reload()` (:329-336); an active pane renders `null` while `!visible` (:337); the iframe has `sandbox="allow-scripts"`, `referrerPolicy="no-referrer"`, `src=/panes/<id>/<entry>` (:345-352); "`<id>` failed · reload" button (:340-344).
- `app/src/userPanes/index.tsx:359-385` `registerUserPanes` — skips an id a built-in pane owns (:363-365; since issue 39 install refuses such an id, so this is for a pane installed before); registers with `tileThreshold ?? {w:0,h:0}` and `timeline: m.timeline !== false` (`:450-452`, changes.md B9), `Tile` and `Full` both the same view.
- `sdk/pane-sdk/src/index.ts:7` `EVENTS_MAX` 5000; :10-83 the types (`LiveState`, `Status`, `Selection` with `soft` since 0.2.1, `Props`, `BoardEvent`, `SessionInfo`, `ListSlice`, `Rows`); :87-104 `Channel`, `windowChannel` (listens only to `win.parent`, PAN-25).
- `sdk/pane-sdk/src/index.ts:148-308` `connect` — sends `hello` (:306), resolves on the first `init` (:216-218), answers `ping` (:206-208), keeps `props`/`slices`/`events` (newest `EVENTS_MAX`, PAN-16, :236)/`status`; `ask()` numbers requests from the module's `nextReq`, one counter for the page (issue 39: two `connect()` calls both sent a request 1), and resolves on `reply` (:164-169, :244-251), or rejects with "no answer from the board after 30 s" (`ASK_MS` 30,000; `connect(channel, { timeout })` gives another time in ms; an answer in time clears the timer, one after it is ignored: issue 39); `makePane()` (:258-304) exposes getters, `onProps/onSlice/onEvents/onStatus/onChange`, `select`, `copy`, `found`, `history`, `query`, `settings.get/all/set`.
- `sdk/pane-sdk/src/index.ts:324-344` `render` — tile or full by `props.mode`, empties the root on a mode change, draws once per burst in a task of its own (`setTimeout(draw, 0)`, issue 39: as a microtask it drew after every message in a browser), returns a stop function with `.redraw()` that also clears a draw that waits.
- `sdk/pane-sdk/package.json:2-8` `@ccboard/pane-sdk` 0.3.0, ESM, `dist/index.js` + `.d.ts`; `dist/` is not tracked (`git ls-files sdk/pane-sdk` lists `src`, `test`, `package.json`, `pnpm-lock.yaml`, `.gitignore` only).
- `examples/panes/README.md:5-10` the four examples; `examples/panes/.gitignore:1` ignores the copied `pane-sdk.js` (`make examples`, `Makefile:94-96`, builds and copies it).
- `examples/panes/letter-count/main.js:11-17` `perTurn` — "a" per `AssistantText` turn; :20-24 `tile`, :27-42 `full` (a bar per turn, click → `pane.select({turn})`); :45-48 `start(root, channel)`. `manifest.json`: passive, `["events"]`, `tileThreshold {300,160}`, no permissions.
- `examples/panes/letter-count-sql/main.js:9-12` `SQL` on the `answers` table by `session_id`; :17-25 `ask` (errors shown as text); :49-56 `start` re-asks on `onSlice("turns")`. Manifest: `permissions.query: true`, slices `["turns"]`.
- `examples/panes/clock/main.js:19-30` `follow` — the interval runs only while `props.visible`; :52-63 `start` returns `running()`/`ticks()` for the test. Manifest: `kind: "active"`, slices `["status"]`.
- `examples/panes/plot/main.js:6-14` `SERIES` (tokens, cost, duration; a running turn's missing duration is left out, PAN-17); :38-57 `chart` (SVG, a dot's click selects the turn); :70-79 `full` saves the pick with `pane.settings.set("series", …)`; :81-87 `start` reads it back and ignores an unknown saved pick. Manifest id `plot-user` (the built-in owns `plot`).
#### Tests (PAN)
- `app/src/userPanes/userPanes.test.tsx` › "an installed pane runs sandboxed from its own address, and gets its slices" — `src` is `/panes/letters/index.html`, `sandbox` is `allow-scripts`; `init` carries `turns.entries`, events and `mode: "full"`; a turns delta posts a `slice`, new events post `events`; a `select` from the page sets the sub's selection. Rendered at 800×500 only.
- › "a query with a req the server cannot read is answered, never left waiting" — `req: 2.5` gets an error reply and no frame; `limit: 3.7` is floored to 3.
- › "query is refused without the permission, asked for with it" — the refusal text; with permission the `query` frame and the `reply` with `{columns, rows}`; `queryReplies` is emptied after delivery.
- `app/src/userPanes/userPanes.test.tsx` › "two leaves of one pane each get their own query's answer (issue 35)" — two frames of `letters` both ask `req: 1`; the two frames sent carry different numbers; the answers, pushed in the other order, reach each frame once, as `req: 1`, with its own rows; the store is empty after. An answer arriving after its frame was closed or reloaded is dropped: `query39.test.tsx`.
- › "a query asked before the frame's load event is still answered (issue 35)" — query, then the frame's `load`, then the answer: the reply arrives.
- `app/src/userPanes/query39.test.tsx` (issue 39) › "the answer to a query of a pane closed meanwhile is not kept" and "the answer to a query asked before the frame's reload is not kept" — the answer comes after the pane left the board, or after its frame's reload: `queryReplies` is `{}` (`userPanes/index.tsx` `waiting`: the numbers of the queries a frame still waits for, and a store subscription that deletes an answer under any other number).
- › "settings are the pane's own, 64 KB at most" — `settings_put` under `pane:letters`; `settings.get` reads it back; a 70,000-char value is refused with the 64 KB error.
- `app/src/userPanes/userPanes.test.tsx` (issue 39), each failed before its fix:
  - › "a history answer that comes after the frame was remade is dropped, not given to the new frame" — the new frame got `{type: reply, req: 2, value: []}` before.
  - › "a frame has four history requests open at most; a further one is refused at once" — five requests went out before.
  - › "a frame has four queries open at most; one the server never answered stops counting after 30 s" — five `query` frames were sent before.
  - › "settings.set is taken ten times a second, hello twice; a new frame starts its own count" — three `init`s before.
  - › "three messages that got no answer are answered: an inherited settings key, a value JSON cannot hold, a limit that is no whole number" — the value was a function; then no error reply for the BigInt; then the limits sent were `[1e+300, Infinity, 50]`.
  - › "an active pane hidden and shown: the new frame's queries are its own, the old frame's answers are dropped" — the new frame's first query was answered "too many queries at once (4 at most)" before.
- `app/src/userPanes/selection39.test.tsx` › "a pane's selection leaves out a call or a file over 4,096 characters (issue 39)" — the turn still selects; the 4,097-character call came back in the selection before.
- `app/src/userPanes/userPanes.test.tsx` › "the 64 KB of a pane's settings are bytes, as the server counts them (issue 38)" — 40,000 two-byte letters are refused by the board, nothing sent.
- › "a pane that stops answering shows failed · reload" — 16 s of fake time without a pong shows "letters failed · reload".
- › "a frame that loads a second page is cut off: nothing more is sent to it or taken from it (issue 22)" — after a second `load` of one frame: "failed · reload", no `init` for a hello, no `query` sent on, no slice posted; reload makes a new frame that is greeted. The PAN-4 clock test also checks that a new frame's first load (an active pane shown again) is not taken for one (`userPanes/index.tsx` `loaded`, `left`). Not reached: the navigation itself (browser behaviour, not run); a foreign page between its commit and its `load` event, or one that never finishes loading, still has the bridge.
- › "ccboard pane dev: the board shows that pane alone and reloads it on a change" — `?pane=letters` gives a one-leaf tree and no `layout_get`; `pane_reload` makes a new iframe.
- › "a session switch starts the pane again from the new session (PAN-3, PAN-7)" — a `session` frame with `switched: true` remounts the iframe; the new `hello` gets an `init` with the new session and `events: []`; a low-seq event after it is delivered.
- › "the clock (an active pane) hidden for 15 s is not failed when it shows again (PAN-4)" — the iframe is gone while zoomed away and comes back without the failed button.
- › "a failed pane that answers again is not failed (PAN-4)" — a `pong` after 16 s clears the button.
- › "a user pane's found message is the filter box's count (PAN-25)" — `found {index:-1,total:3}` shows "3 matches"; `null` removes the counter.
- `sdk/pane-sdk/test/sdk.test.ts` › "connect says hello, resolves on init, answers pings"; › "props, slices, events and status reach their callbacks; messages of others do not"; › "calls: select and copy are sent; history, query and settings wait for the reply"; › "render draws the view for the mode, again after a change, once per burst"; › "a pane keeps the newest EVENTS_MAX events, as the board does (PAN-16)"; › "the page's channel hears the board only, not another frame or window (PAN-25)"; › "a call the board never answers is rejected after 30 s, or after the time connect was given (issue 39)" (fake timers, no real waiting; nothing was rejected at 30 s before).
- `sdk/pane-sdk/test/tutorial.test.ts` › "the tutorial in docs/USER_PANES.md is these files"; › "the letter counter counts, draws both sizes, and a click selects a turn".
- `sdk/pane-sdk/test/examples.test.ts` › "letter-count is the tutorial"; › "letter-count-sql asks the database for this session and draws the rows"; › "clock: its timer runs only while the pane is on screen"; › "plot: the series from the slices, the pick from the settings, a dot selects"; › "plot: a running turn is not plotted at 0; an unknown saved pick does not throw (PAN-17)"; › "clock: hidden for 15 s, it ticks nothing, and runs again when shown (phase 9's done-when)".
- **Issue 39, 2026-12-22, the board asking `panes` again and SDK 0.3.0**, each failed before its fix unless said:
  - `app/src/userPanes/manifest39.test.tsx` › "a pane_reload asks for the panes again, and a changed manifest takes effect at once" — `Shell.tsx` sends `panes` when the connection opens and at each `pane_reload` (of any id); the answer with more slices, another entry and title and the database allowed gives a new frame with the new `src` and title, an `init` with both slices, and a `query` that is sent on. `kind` and `tileThreshold` are not changed in it. A pane gone from the list is not unregistered.
  - `sdk/pane-sdk/test/sdk.test.ts` › "render draws the view for the mode, again after a change, once per burst" (rewritten: fake timers, one message per task; 6 draws where 1 was expected before; `stop()` leaves no timer); › "connect outside the board is rejected at once, with what to do (issue 39)" (`Channel.outside`, set by `windowChannel` when the page is its own parent); › "two connects in one page do not share request numbers: a reply settles one call (issue 39)" (`test/fake.ts` now hears with a set of listeners).
  - `sdk/pane-sdk/test/examples.test.ts` › "letter-count-sql asks the database for this session and draws the rows" now expects `limit` 1000.
  - `sdk/pane-sdk/test/types.ts` — no test that runs: `pnpm -C sdk/pane-sdk lint` (tsc) checks that `onSlice`'s value may be null, that `select` takes `Selected` (`turn`, `seq`, `call`, `file`; `src`, `soft`, `origin` and a missing `turn` refused), that a `query` parameter may be a number and not `null`.
  - `Makefile` `examples` installs the SDK's packages first (`--frozen-lockfile`): no test.
  - Not run: a real browser or the Mac app for any of the SDK's changes (jsdom and fake timers only).
- The SPEC 9.2 two-rendering rule: the board test renders a user pane at 800×500 only (full); the SDK tests cover `mode: "tile"` through the fake channel (tutorial test "draws both sizes").
- `userPanes/userPanes.test.tsx` › "a user pane is linked to the board's place unless its manifest says timeline false (changes.md B9)" — `registerUserPanes`: `PANES[id].manifest.timeline` true by default, false when the manifest says so.
#### Shares
- `pane:<id>` settings key (`settingsKey`) with F-24 (the store's settings) through `settings_put`.
- `queryReplies` in the board store and the `query` frame with F-22/F-28/F-30 (the server runs the SQL read-only; the bridge forwards the text unchanged).
- `paneReloads[id]` and the `pane_reload` / `panes` frames with F-39 (`ccboard pane dev`, `ccboard panes`).
- `PaneProps.select/copy/requestHistory/setFound` with F-47, F-55, F-07, F-49 (the bridge turns messages into these calls).
- `SubState.generation` with F-42 (a session switch re-sends `init`; the Leaf remounts the frame on it, `app/src/layout/Board.tsx:190`).
- `manifest.slices` with F-46 (`lib/edge.ts:16-21` lights the edge from the declared slices).
#### Not covered
- A user pane that never answers `ping` *while visible and passive*: tested ("failed · reload"). A pane that answers every message type except `pong` is also not failed, because any `ccboard: 1` message resets `lastPong` (`userPanes/index.tsx:122`). Right by the comment's intent (it answers); the docs say "answer every ping".
- A `query` with a write statement: the bridge sends it as-is (`:177-187`); the refusal is the server's. No board test sends a write (hand-off to PRO/STO).
- `atLatest` for a user pane: `registerUserPanes` takes `timeline` from the manifest (`userPanes/index.tsx:450-452`, changes.md B9), so a user pane is linked to the board's place and sees its pause unless its manifest says `timeline: false`; the bridge has no `pause` message, so a user pane cannot pause the board itself.
- A second `init` (a reload, a session switch): SDK `connect` replaces `state.*` and calls every listener with the new state, `onProps`, `onSlice`, `onEvents`, `onStatus`, not only `onChange` (`sdk/pane-sdk/src/index.ts:209-225`, changes.md B9), as USER_PANES.md promises. Not tested.
- A pane posting a `select` with a non-numeric `turn`: `paneSelection` makes no selection of it (issue 39; the line above under Code names its test).
- `settings.set` with `value: undefined`: `JSON.stringify` drops the key, the stored object loses it; reply `true`. Not tested; harmless.
- The limits are the board's and the SDK's only: nothing in the server counts a pane's frames. `connect()` itself has no timeout inside a frame (in a page opened by itself it rejects at once, issue 39); only the calls after it reject. In the app, that a frame cannot be taken to another site rests on the webview applying `frame-src 'self'` to a frame's own navigation (issue 22, F-30): not run.
- The `found` message with `index` greater than `total`: passed through as given (`:144-154`); the box then says "N of M" with N > M. Not tested.
- A tile threshold of `{0,0}` (manifest without one): `modeFor` returns `"full"` whenever `size.w < 0 || size.h < 0` is false, so always full. Not tested.
#### Findings for changes.md
- **User panes see the board's pause** — fixed (changes.md B9): `app/src/userPanes/index.tsx:450-452` registers a user pane with `timeline: m.timeline !== false`, so `atLatest` is the board's one following state (note 38) unless the manifest says the pane shows one current state: `userPanes/userPanes.test.tsx` › "a user pane is linked to the board's place unless its manifest says timeline false (changes.md B9)".
- **SDK re-`init` calls the typed listeners** — fixed (changes.md B9): at a second `init` (a reload, another session) `sdk/pane-sdk/src/index.ts:219-226` calls every `onProps`, `onSlice`, `onEvents` and `onStatus` listener with the new state, so a pane that redraws from those alone no longer keeps the old session's data. Not tested.
- The bridge's `onMessage` effect (`:115-226`) depends on `[api, frame, id, info, slices]` and re-subscribes on every `info` identity change; `useBridge` reads `info.accepted.query` at message time (fine). Nice to have: no issue found, noting the dependency.
- `examples/panes/*/pane-sdk.js` and `sdk/pane-sdk/dist/index.js` are gitignored build outputs; on this machine the copies (5 Dec) predate `src/index.ts` (10 Dec, 0.2.1's `soft`). Not a repository defect; "run `make examples`" belongs in a release checklist.

#### Notes (interconnection)
A user pane crosses the server (`/panes/` route, CSP, `panes.rs` manifest rules), the hub (`query`, `pane_reload`, `pane:<id>` settings capped at 64 KB), the bridge (`userPanes/index.tsx`, postMessage, ping), the SDK types and the examples' built copies. Registered `timeline: false`, so never linked to the board's place in time (changes.md B9); a pane with `permissions.query` can read every settings row, including `webhook_url` and other panes' settings.

### F-57 Active panes: the loop that runs only while visible and focused

<!-- BRD-1 -->
#### Promise
SPEC 9.2 (`docs/SPEC.md:655-656`): an active pane starts its loop in an effect that depends on `visible && (focused || mode === "full" && zoomed)` and stops it in the cleanup. SPEC 3.5. `activeLoop.ts:1-2`.
#### Code (BRD)
- `lib/activeLoop.ts:7` `loopShouldRun(p)` — the rule.
- `lib/activeLoop.ts:14` `useActiveLoop(p, step)` — `requestAnimationFrame` loop while the rule holds; cancelled in the cleanup; restarts when `run` or `step` changes.
- `layout/Board.tsx:200-205` — the `PaneProps` fed in: `visible: !hidden && windowVisible`, `focused`, `zoomed`; `:91-95` `hidden` (zoomed away or Home showing), `windowVisible`.
#### Tests (BRD)
- `lib/activeLoop.test.tsx` › "the rule" — four cases of `loopShouldRun`.
- `lib/activeLoop.test.tsx` › "an active pane's loop stops when it is no longer visible" — a registered `game` pane steps under fake rAF; after zooming the other leaf no more steps.
#### Shares
- `PaneProps.visible`, `focused`, `mode`, `zoomed` with F-45 (`hidden`), F-43 (Home hides the leaves), the Shell's `windowVisible` (`visibilitychange`), F-81 (`panes/games/common.tsx` calls `useActiveLoop`), F-77 (plot) and F-80 (page) if they loop, F-56 (the bridge passes `visible`/`focused` to user panes).
#### Not covered
- `step` changing identity each render (an inline closure) cancels and restarts the rAF every render; not a leak, but a game whose `step` is not memoised redraws from frame 0 of its loop each render. Untested.
- The window hidden (`windowVisible` false) while the pane is focused: `visible` false → stops. By the rule; the test covers only zoom.
#### Findings for changes.md
- None.

<!-- PAN -->
#### Promise
SPEC 3.5 (active pane: loop only while visible and zoomed or focused; tile is a static card
with name, high score, "Claude is working, play while you wait"; stops and shows the state in
large type on needs-approval / needs-input); SPEC 9.2 rule ("starts its loop in an effect
that depends on `visible && (focused || mode === "full" && zoomed)`"); PANES.md "An active
pane runs its loop with `useActiveLoop(props, step)`".
#### Code (PAN)
- `app/src/lib/activeLoop.ts:7-11` `loopShouldRun` — exactly the 9.2 predicate; :14-27 `useActiveLoop` — `requestAnimationFrame` chain started in an effect on `[run, step]`, cancelled in the cleanup.
- `app/src/panes/games/common.tsx:21-34` `stateMessage` — the large-type words per `LiveState` ("✓ YOUR TURN", "⚠ NEEDS YOUR APPROVAL", "⚠ NEEDS YOUR INPUT", "paused", "claude is not running").
- `app/src/panes/games/common.tsx:37-47` `useClaudeStops` — calls `stop` once per transition from `working` to anything else (ref-held callback).
- `app/src/panes/games/common.tsx:51-72` `useBest` — high score from `settings[key]`, `record()` sends `settings_put` from outside the state updater (PAN-22).
- `app/src/panes/games/common.tsx:75-96` `useFixedStep` — fixed-step accumulator over `useActiveLoop`; a gap after a stop is capped at 250 ms so a hidden spell is not replayed.
- `app/src/panes/games/common.tsx:99-113` `GameTile` — the static card; "Claude is working, play while you wait" when `status.state === "working"`, else "focus or zoom (z) to play".
- `app/src/panes/games/common.tsx:117-158` `boardKeeps`, `GameFrame` — focuses itself when `focused`; every key but Escape, Tab and Ctrl/Alt/Cmd chords is consumed (`preventDefault` + `stopPropagation`) and passed to `onKey`; pointer events to `onPointer`.
- `app/src/panes/games/common.tsx:162-181` `useCanvas` — resizes the canvas to CSS px × dpr on every render, draws only where a 2D context exists; :184-190 `token` — a CSS variable's value with a fallback (also imported by plot).
- Consumers: `runner/index.tsx:90-93`, `snake/index.tsx:92-95` (`useFixedStep`, `useClaudeStops`); the page pane is `kind: "active"` but uses `props.visible` directly (`page/index.tsx:150, 178`), not `useActiveLoop`; the user-pane bridge unloads an active pane's iframe while hidden (`userPanes/index.tsx:337`).
#### Tests (PAN)
- `app/src/lib/activeLoop.test.tsx` (BRD-owned; not read here).
- `app/src/panes/games/games.test.tsx` › "the runner plays while focused, keeps its keys, and stops when hidden" — the score grows over 1 s of fake rAF; `z` inside the game does not zoom; zooming the other pane freezes the score.
- › "Claude stops working: the game pauses once and says why; any key resumes" — "✓ YOUR TURN · space to keep playing", a frozen score, `x` resumes.
- › "the tile: name, best, and an invitation while Claude works" — snake at `TILE`, the card says "Claude is working, play while you wait".
- `sdk/pane-sdk/test/examples.test.ts` › "clock: hidden for 15 s, it ticks nothing, and runs again when shown (phase 9's done-when)" — the user-pane side of the same rule.
#### Shares
- `PaneProps.visible/focused/mode/zoomed` with F-45/F-46 (the Leaf computes them; `useUi.windowVisible` folds into `visible`).
- `settings_put` with `games.runner.best` / `games.snake.best` with F-24.
- `SubState.status.state` with F-05/F-41 (`useClaudeStops`, `GameTile`).
#### Not covered
- A game loop while the window is hidden: `visible` is false when the window is hidden (types.ts:29-30), so `loopShouldRun` is false and the rAF chain is cancelled; the 250 ms cap in `useFixedStep` (`common.tsx:85`) keeps the resume from fast-forwarding. Right. Not tested with `windowVisible` directly (the test zooms instead).
- `needs_approval` while the game is zoomed: `useClaudeStops` pauses (the message shows in `.game-message`); the loop itself keeps running (the paused state's `step` returns early, `runner/engine.ts:56`). SPEC 3.5 says the pane "stops"; the rAF keeps ticking a no-op. Nice to have.
- A `focused` game whose `GameFrame` lost DOM focus to a click elsewhere in the same leaf: the effect runs only on `focused` changes (`common.tsx:136-138`), so keys go to the board until focus moves and back. Not tested.
#### Findings for changes.md
- The page pane is `kind: "active"` (`page/index.tsx:26`) but does not use `useActiveLoop`; it unloads on `visible` alone, as SPEC 3.5's web-pane paragraph says. Consistent with SPEC, inconsistent with the 9.2 rule's wording. Nice to have (doc).
- `useCanvas` redraws on *every* render of the game (`common.tsx:166-179`, no deps), which is once per tick — fine — but also on unrelated store renders. Nice to have.

### F-58 Commands (`calls`)

<!-- ADP/STA -->
_ADP/STA: Commands (`calls`) — Rust slice half_

#### Promise
SPEC 7.3 row `calls` (status, duration, risk level, summary); SPEC 6 example (running marker,
"doing" text); SPEC E.9.2 (cap and `dropped`). Beyond SPEC: head/tail of the output with
`LINE_MAX` (9.7), `output_cut`, `looped` (phase 9.2e), `Stale` status (review STA-11),
`result_seq`, `command` (Bash only), `spilled_path`.
#### Code (ADP/STA)
- `crates/core/src/state/calls.rs:12-20` `COMMAND_LINES`, `OUTPUT_HEAD` 3, `OUTPUT_TAIL` 5, `LINE_MAX` 1,000.
- `crates/core/src/state/calls.rs:24-70` `CallEntry`.
- `crates/core/src/state/calls.rs:74-87` `Calls` (`Keyed<CallEntry>` capped, `dropped`).
- `crates/core/src/state/calls.rs:101-110` `mark_stale` — every Running call with `turn < new turn`.
- `crates/core/src/state/calls.rs:115-132` `head_tail` — char-safe cut with "…", line count, `cut` flag.
- `crates/core/src/state/calls.rs:137-205` `apply` — prompt → stale; ToolCall → push (removed
  deltas first); ToolResult → status/duration/exit/note/output/spilled/result_seq; Loop finding →
  `looped`; Danger finding → `risk` (never downgrade).
#### Tests (ADP/STA)
- `crates/core/tests/state/calls.rs::calls_carry_status_duration_and_output` — Ok/Error/Note/Denied, none Running.
- `crates/core/tests/state/calls.rs::snapshot` (insta `calls`).
- `crates/core/tests/state/calls.rs::a_call_left_behind_by_a_new_turn_is_stale_and_risk_never_downgrades`.
- `crates/core/tests/state/calls.rs::long_output_keeps_head_and_tail` — 20 lines → 3 + 5.
- `crates/core/tests/state/calls.rs::a_capped_slice_counts_what_it_dropped`.
- `crates/core/tests/state/calls.rs::a_long_output_line_is_kept_cut_and_said_so` — `LINE_MAX`+1 chars,
  `output_cut`, bytes, a wide-char line cut on a boundary.
#### Shares
- `Finding.call_id` with `FindingKind::Danger`/`Loop` from the watchers (F-09, F-12) sets `risk`/`looped`.
- `CallStatus` with F-61 (`failed` count), F-64 (entry kind), F-70.
- `CallEntry.spilled_path` and `result_seq` → the hub's full-output read (F-28, F-47).
- `output_cut`/`spilled_path` → the commands pane's "full output" affordance (F-58 board half).
#### Not covered
- A result for a `Stale` call (a queued prompt, then the late result) overwrites the status
  (`calls.rs:164-180`); self-healing; untested.
- A `ToolResult` whose call was dropped by the cap → no delta (`calls.rs:164-166`); untested.
- A sidechain call's result: `sidechain` is set from the call event only (`calls.rs:154`); fine.
- A `Loop` finding without `call_id`, or for a dropped call → nothing; untested.
- Empty output: `head_tail("")` → `([], [], 0, false)`; `output_bytes` 0; untested directly
  (mixed has short outputs only).
#### Findings for changes.md
- `mark_stale` (`calls.rs:101-110`) stales every running call of any earlier turn on *every*
  prompt, while the other slices keep the previous turn's calls as pending (`still_pending`,
  `mod.rs:177-179`, "a queued prompt starts a turn while calls are in flight"). After a queued
  prompt, the previous turn's in-flight call shows ◐→stale, then its late result sets Ok/Error.
  Transient wrong status, self-healing. Nice to have: `if c.status == Running &&
  !still_pending(c.turn, turn)`.

<!-- PAN -->
#### Promise
Appendix D row "commands" (first 3 lines, last 5 of output, status, duration, risk mark;
expand; failures only); E.6 "`x` in commands shows … in the header", "Expand all / collapse
all"; help/20-panes.md Commands (✓ ✗ ~, ⚠ ☠, ↻ loop mark, the sticky turn rule, Enter reads an
old output from the log, `x`). The code also promises (not in docs): ↑/↓ step entries like a
click; `Y` copies the output; `Ctrl+O` opens a file edit's file.
#### Code (PAN)
- `app/src/panes/commands/manifest.ts:3-9` — id `commands`, passive, slices `["calls","status","events"]`, `tile: false`.
- `app/src/panes/commands/index.ts:11-16` `Counters` ("N ✗"); :19-24 `alert`; :26 `definePane`.
- `app/src/panes/commands/data.ts:8-35` `Call`; :37-47 `GLYPH`, `FAILED`; :49-50 `useCalls`; :54-59 `fullOutput(id, sub="main")` from the sub's event ring; :63-74 `everyLine`, `wholeOutput`, `foldedOutput` (a short output whole, else the tail); :78-81 `searchText`; :87-94 `drawnText`; :100-121 `useOldOutputs` (fetch an old call's result through `requestHistory`, once per id); :126-134 `keptOutput` ("… N lines not loaded …").
- `app/src/panes/commands/Full.tsx:47-146` `Entry` — risk mark, ↻ for `looped`, glyph, `$ ` for Bash, the first 3 command lines (all when open), "… N more lines", duration, exit code, note; the output `<pre>` with "… N lines above · Enter to expand" / "… long lines cut"; 9.9a swap and count; `data-call`.
- `app/src/panes/commands/Full.tsx:148-338` `Full` — `OlderNote`, `useTooOld`; `failuresOnly` (`x`); `openAll` + per-seq `open` Map; `shown` by failures and `searchText`; sticky `TurnHead`; `useNewDivider`; `useJump` with `exact` by call; `useOldOutputs`; `useFind`; `current`; ↑/↓ (`next_entry`/`prev_entry`), `sync`, `expand`, `open_editor`, `copy` (command), `copy_more` (full output); "expand all"/"collapse all" button (pauses); `VirtualList` with `TurnBar` per turn and `onUserTop`.
- Keys handled: `failures_only`, `next_entry`, `prev_entry`, `sync`, `expand`, `open_editor`, `copy`, `copy_more`, `find_next`, `find_prev` (via `useFind`).
#### Tests (PAN)
`app/src/panes/commands/commands.test.tsx` (tile-size rendering at 300×150: test 1; full view at 900×600: all others):
- › "at tile size: the full list, failures only works; the title's counter" — `data-mode="full"`, >3 `[data-call]`, `x` leaves only error/denied/interrupted, counter "2 ✗".
- › "the full view: every call, failures only, filter, expand, copy".
- › "following pauses on a click and resumes on f; new entries go under the divider".
- › "following comes back by itself after 20 s without interaction".
- › "the filter box opens with / and Escape clears it".
- › "a selection with a call highlights that command only".
- › "dropped calls: a line at the top; a jump to an older turn says so (additions 9.2)".
- › "commands only: no progress notes in this pane (review B.18)".
- › "g acts on the entry the pane landed on, not the newest (found 2026-12-01)".
- › "↓ and ↑ select the next and previous entry, like a click (found 2026-12-01)".
- › "a filter marks the word in a command and in its output (9.9a)".
- › "collapsed, with no match in its preview: the matching line and the count (9.9a)".
- › "Enter and Shift+Enter in the filter box step through the matches (9.9b)".
- › "the counter counts what is drawn: a command once, a hidden output not (PAN-5)".
- › "Ctrl+g steps from the pane; without a filter it does nothing (9.9b)".
- › "folded, a short output shows whole; a long one its last lines (bug, 2026-12-02)".
- › "a cut output line is not the whole output: the fold says so and expanding fetches it (9.7)".
- › "expanding a call older than the board's events reads its output from the log (9.7b)".
- › "expand all reads an old call's output too, and says what is not loaded yet (PAN-8)".
- › "a session switch starts the pane afresh: no entry stays open (PAN-7)".
- 9.2 renderings: both (tile size = full view; full from `mixed.json`).
#### Shares
- `calls` slice with F-03/F-04; `events` ring (`fullOutput`) with F-41; `requestHistory` with F-07.
- `useOldOutputs` shared with F-68 (tests) and F-78 (agents).
- `diffs` slice read for `open_editor` with F-60; `DiffEntry` type imported from diffs.
- `useNewDivider`, `pause/follow/atLatest/place` with F-48; `useJump` with F-47; `useFind` with F-49; `OlderNote/useTooOld` with F-04's `dropped`.
#### Not covered
- `open_editor` in commands (no test).
- `copy_more` with an old call whose output was fetched (uses `fetched`, `Full.tsx:252-261`): no test.
- A call whose `ToolResult` is in the ring but `output_cut` is true: `fullOutput` wins (`:77`), so the full text shows. Right.
- `alert` for a running Danger call: no PAN test.
- A sidechain call (`c.sidechain`): shown like any other (no badge in commands; diffs has one). Not tested.
#### Findings for changes.md
- `fullOutput`/`drawnText` default `sub = "main"` (`data.ts:54, 87`): a safe default that hides a missing argument (see F-68). Should fix: make `sub` required.
- `useOldOutputs.fetch` closes over `sub` with `useCallback([], …)` (`data.ts:109-119`); see F-47 Findings.

### F-59 Messages (`events`, text)

<!-- ADP/STA -->
_ADP/STA: Messages (`events`, text) — Rust half (adapter only; no slice)_

#### Promise
SPEC 3.3 (messages pane shows prompts, answers, progress notes, thinking, dim notices),
Appendix A rows `UserPrompt`, `AssistantText`, `Thinking`, `Notice`; LOG_FORMAT §3, §4. The
messages pane reads the event ring (F-07/F-28), not a slice; the Rust half is the event shapes
and the text flattening.
#### Code (ADP/STA)
- `crates/core/src/adapter/claude/assistant.rs:60-70` text / thinking blocks.
- `crates/core/src/adapter/claude/user.rs:17-19` compaction summary notice; `:83-171` classification.
- `crates/core/src/adapter/claude/text.rs:15-38` `text_of`, `block_text` — text blocks joined by
  `\n`, `tool_reference` → `[tool: name]`, images skipped.
- `crates/core/src/model.rs:84-104` `AssistantText` (`final`, `is_error`, `model`); `:109-112` `Thinking`.
#### Tests (ADP/STA)
- `crates/core/tests/adapter.rs::assistant_blocks_split_across_lines`, `::notices_are_kept`,
  `::prompts_exclude_meta_and_commands`, `::bash_mode_failed_commands_and_reminders_start_no_turn`.
- `crates/core/src/adapter/claude/text.rs::tests::text_of_joins_text_blocks_and_names_tool_references`.
#### Shares
- `AssistantText.is_error` → errors slice `api-error` (F-64, `state/errors.rs:215-223`).
- `Notice.kind` vocabulary (`model.rs:349-355`) is what the messages pane dims or hides (board half).
- `Event.sidechain` → the messages pane's agent labelling (F-78).
#### Not covered
- `text_of` on a `tool_result` content list with `image` blocks only → "" (images counted
  separately); untested at the adapter level.
- A `text` block whose `text` is not a string → "" → dropped as empty (`assistant.rs:60`); untested.
#### Findings for changes.md
- None.

<!-- PAN -->
#### Promise
Appendix D "messages" (prompts and answers as Markdown; progress notes toggle); E.3 history
on demand (detached, the bar, End/f reattaches); E.1.3 row (a command's selection reveals the
note before it); help/20-panes.md Messages ("older entries not shown"; `[`/`]` bring a turn
back); DECISIONS 2026-11-30 review B.18 (notes only here); owner's note 5 (server tool
notice); review PAN-28 (http(s) links only), PAN-19 (two text blocks of one line are two
rows).
#### Code (PAN)
- `app/src/panes/messages/index.tsx:36-42` manifest — passive, `["events"]`, `tile: false`.
- `:50-59` `Link` (http(s) only, `linkProps`) and `MD`; `:61-70` `NOTICE_LABELS`, `NOT_SHOWN`.
- `:94-135` `rows(events, notes)` — prompt / answer / note (`final === false && !is_error`) / slash + its output / notice (200 chars, labelled) / compaction; duplicate keys get `:n`.
- `:148-166` `markdownText` — the text react-markdown renders (calls `Markdown({...})` as a function with a collecting rehype plugin), cached by text up to 5,000 entries; `:172-178` `drawnText`.
- `:180-266` `Message` — notices/compactions, slash rows, prompt/answer rows ("You", "You (sent while Claude was working)", "Claude · note", "Claude · subagent"), a long prompt cut at 12 lines with the 9.9a swap, `rehypeMark` inside the Markdown, "[N image(s)]".
- `:268-454` `Full` — `n` toggles notes; history on demand (`:286-305`: a selected turn below `live[0].turn` fetches `requestHistory`, shown detached with the "⟲ history from turn N … press f" bar; cleared when `atLatest`); the "older entries not shown" line when the ring is full or `olderEvents > 0` (`:309-310`); the revealed-note rule (`:311-325`); filter; `useNewDivider`; `useJump`; `useFind`; `current` = the prompt of the landed/stepped row; sticky `TurnHead`; ↑/↓ step prompts; `sync`, `expand` (a prompt), `copy` (the text); `VirtualList` with `onUserTop`.
- Keys handled: `notes_toggle`, `next_entry`, `prev_entry`, `sync`, `expand`, `copy`, `find_next`, `find_prev`.
#### Tests (PAN)
- `messages.test.tsx` › "an image named in a message is drawn as its address, never loaded (issue 21)" — `![alt](https://…)` and a reference-style image render no `img` and no `src`, only "[image: alt · address]" (`index.tsx` `Image`, in `MD` beside `Link`).
`app/src/panes/messages/messages.test.tsx` (tile size `TILE` test 1; `FULL` the rest):
- › "at tile size: the full view; n toggles notes (additions 9.1)".
- › "full: prompts and answers as Markdown, notes on n, no raw HTML".
- › "full: a long prompt collapses to 12 lines; Enter expands it".
- › "a first page that left older events out says so (9.7b)".
- › "the counter counts the marks: the text Markdown draws, not its syntax (PAN-6)".
- › "only http and https links are drawn as links; others are their text (PAN-28)".
- › "two text blocks of one log line are two rows with their own keys (PAN-19)".
- › "a server tool is a notice with its name (owner's note 5)".
`app/src/panes/messages/history.test.tsx` › "an older turn is loaded, shown detached, and End goes back to live" (900×600).
`app/src/linking.test.tsx` › "a command clicked: messages lands on the note before it, shown though notes are off"; › "a wheel scroll in messages sets the board's turn softly: turns highlights it, nothing is sent; a click still is (note 38)".
- 9.2 renderings: both.
#### Shares
- `SubState.events`, `olderEvents`, `EVENTS_MAX` with F-41/F-07; `requestHistory` with F-07; `openUrl` via `linkProps` with F-30.
- `useJump/landing` with F-47 (the `src === "commands"` reveal rule); `useFind/rehypeMark` with F-49; `useNewDivider/place` with F-48.
#### Not covered
- Detached history while new live events arrive: `events = history.events` (`:283`), live ones wait; `useNewDivider` counts `shown.length` of the history list, so no divider for the waiting live entries. Right per E.3 ("they wait").
- A selection to turn 0 or below (`sel.turn < 1`): history is cleared, nothing fetched (`:290-293`). Right.
- `requestHistory` returning `[]` for a turn: `history` stays null and the pane shows nothing of that turn, no notice. E.9.2 asks for "turn N is older than this pane keeps" only for slice panes; messages gives no feedback. Not tested.
- `markdownText` on a 10,000-line prompt: computed once per distinct text, cached; the cache holds whole prompt strings as keys (memory ∝ total text of up to 5,000 distinct prompts/answers). Not tested.
#### Findings for changes.md
- `Markdown({...})` called as a plain function (`messages/index.tsx:157-161`) relies on react-markdown's component being synchronous and returning after running the rehype pipeline; an upgrade (async plugins, Suspense) would silently return an empty string and the find counter would count 0 while marks show. Should fix on the next react-markdown bump: test pins it (`"the counter counts the marks: the text Markdown draws…"`) but a note in DECISIONS would help. Severity: nice to have now.
- Module-level cache `drawnMarkdown` (`:148, :163`) is shared across sessions and subs and cleared only at 5,000 entries; a long day's answers stay in memory after a session switch. Nice to have (clear on `generation`).

### F-60 Diffs (`diffs`, side by side)

<!-- ADP/STA -->
_ADP/STA: Diffs (`diffs`, side by side) — Rust slice half_

#### Promise
SPEC 7.3 row `diffs` (unified diff per edit, computed as soon as the call appears); LOG_FORMAT
§5 (`structuredPatch`, `originalFile`, `bashEditDiff`); SPEC E.9.2. Beyond SPEC: `DiffKind`
(edit/create/overwrite/write/bash), `approximate`, `user_modified`, `more_files`, `failed`,
`DIFF_DEADLINE` 200 ms (review STA-16).
#### Code (ADP/STA)
- `crates/core/src/state/diff.rs:13-16` `DIFF_DEADLINE`, `EDIT_TOOLS` (Edit, MultiEdit, Write).
- `crates/core/src/state/diff.rs:20-58` `Hunk`, `DiffKind`, `FileDiff`; `:72-87` `added`/`removed`
  (content lines when no hunks).
- `crates/core/src/state/diff.rs:95-98` `is_file_change`; `:101-143` `diffs_for` — Bash from
  `bashEditDiff.files`; Write via `write_diff`; patch if present; else snippet diff (MultiEdit edits), `approximate`.
- `crates/core/src/state/diff.rs:145-162` `write_diff` — `update` + patch → Overwrite; else
  Create/Write with content.
- `crates/core/src/state/diff.rs:165-177` `more_files`, `bash_files`; `:180-193` `hunks`;
  `:196-244` `snippet_diff`, `line_diff` (similar, grouped ops of 3, difflib numbering);
  `:247-255` `line_counts`.
- `crates/core/src/state/diffs.rs:15-46` `DiffEntry`, `FileDiffEntry`; `:59-76` `Diffs` (Keyed,
  `dropped`, pending `calls`).
- `crates/core/src/state/diffs.rs:107-121` `apply` — edit tool → entry at once (running); Bash →
  pending only; result; prompt → `stale`.
- `crates/core/src/state/diffs.rs:127-141` `stale`; `:143-169` `result` — Bash: entry only when
  it changed files; edit: `running=false`, `failed`, `user_modified`, files replaced on success.
#### Tests (ADP/STA)
- `crates/core/tests/state/diffs.rs::edit_uses_claude_codes_patch_once_result_arrives` — first delta
  approximate 1/1, final hunk from the patch, `old_start` 1, kind Edit.
- `crates/core/tests/state/diffs.rs::write_create_and_bash_edit` — Create with 2 added, sed via
  `bashEditDiff`, a plain Bash is no diff.
- `crates/core/tests/state/diffs.rs::overwrite_uses_patch`.
- `crates/core/tests/state/diffs.rs::user_modified_mark` (usermod.jsonl).
- `crates/core/tests/state/diffs.rs::snapshot` (insta `diffs`).
- `crates/core/tests/state/turns.rs::a_call_without_a_result_stops_running_at_the_next_prompt` —
  the diff stops running and a `diffs` delta is sent.
- `crates/core/tests/state/files.rs::a_diff_of_two_unrelated_long_texts_keeps_its_counts` — past
  the deadline the counts are still exact.
- `crates/core/src/state/diff.rs::tests::snippet_diff_keeps_removed_markdown_rule`,
  `::tests::insertion_into_an_empty_text_numbers_like_difflib`.
#### Shares
- `diffs_for`, `is_file_change`, `FileDiff::added/removed` with F-61 (`turns.rs:146-152`),
  F-66 (`files.rs:132-164`), F-71 (`git.rs:299-309`), versions (F-66/F-76).
- `ToolResult.data` keys from F-03 (`structuredPatch`, `bashEditDiff`, `type`, `filePath`, `userModified`).
- `DiffEntry.files` shape is reused by `ServerFrame::FileChange { files }` (`frames.rs:734`) (F-26, F-29).
#### Not covered
- `NotebookEdit` is not in `diff::EDIT_TOOLS` (`diff.rs:16`) so it has no diff entry (the files
  slice handles it, STA-9); consistent, untested here.
- A failed edit (`failed: true`) keeps the approximate snippet diff from the call
  (`diffs.rs:158-167`); untested.
- A Bash result with `bashEditDiff.files` empty and `moreFiles > 0` → no entry (`bash_files`
  returns None); untested.
- `MultiEdit` snippet diffs concatenate hunks of several edits with per-snippet numbering; untested.
- A Write whose result is an error → `failed`, content kept from the call; untested.
#### Findings for changes.md
- `write_diff` reads `data.get("content")` first (`diff.rs:150-153`) but `DATA_KEYS`
  (`result.rs:12-41`) never keeps `content`, and
  `tool_result_data_is_trimmed_to_what_the_board_uses` asserts it is absent: a dead branch; the
  input's content is always used. Nice to have (remove the branch or document it).
- A no-op overwrite (`type: "update"`, empty `structuredPatch`) falls to `DiffKind::Write` with
  the whole content, and `FileDiff::added` (`diff.rs:72-77`) counts every line as added. The
  turns `files` map and `files.versions` then over-count. Nice to have.

<!-- PAN -->
#### Promise
Appendix D "diffs" (unified diffs per file, colour by line, running state, `userModified`
mark); E.6 expand all/collapse all; E.1.3 (last change at or before `seq`; with `file` every
change highlighted; "no file changes in turn N"); help/20-panes.md Diffs (`v` side by side,
kept with the layout, title says "side by side"; Ctrl+O menu); phase 9.4c.
#### Code (PAN)
- `app/src/panes/diffs/index.tsx:42-43` `DIFF_LINES` 24 / `MORE_FILE_LINES` 8; :45-69 `Hunk`, `FileDiff`, `DiffEntry`; :71-77 `KIND` labels; :79-85 manifest — passive, `["diffs","calls","turns"]`, `tile: false`.
- `:88-91` `shortPath`; `:93` `useDiffs`; `:95-102` `useCallsById`; `:104-115` `Counters` ("N files · side by side").
- `:119-130` `matchRow` (9.9a); `:138-179` `sideRows` (side-by-side rows with budget and swap); `:183-259` `fileRows` (unified rows: new file content as `+` lines, hunks with gutters, `\` lines dim, budget, swap).
- `:261-361` `Block` — per file: subagent badge, kind, short path, +/−, "◐ running", "✗ not applied", duration, "✎ you changed this file after Claude's edit", `MatchCount`; a Bash change's command line; the failure's first output line; "… N more lines · Enter to expand"; "… and N more changed files"; the Ctrl+O `menu` inside.
- `:364-398` `commandLine`, `fileTexts`, `drawnText`, `searchText`.
- `:400-643` `Full` — `OlderNote`; open/openAll; filter on `searchText`; `TurnHead`; `useNewDivider`; `useJump` with `exact` = file selected in files; the notices effect (`:433-442`: too-old, else "no file changes in turn N" when the turn exists); `useFind` over `drawnText(d, side, call)`; ↑/↓, `sync`, `expand`, `diff_side` (toggles `args.side`), `open_editor` → `OpenMenu`, `copy` (paths), `copy_more` (a unified patch); "No file changes yet"; expand-all button; `VirtualList` (`estimate 160`) with `TurnBar`s and `isSelected` by file/call/turn.
- `app/src/panes/diffs/side.ts:24-65` `sideBySide` — deletions pair with the insertions that follow, leftovers one-sided, `\` lines dropped.
- Keys handled: `next_entry`, `prev_entry`, `sync`, `expand`, `diff_side`, `open_editor`, `copy`, `copy_more`, `find_next`, `find_prev`.
#### Tests (PAN)
`app/src/panes/diffs/diffs.test.tsx` (`TILE` test 1; `FULL` the rest):
- › "at tile size: the full view, diffs under turn bars (additions 9.1)".
- › "full: unified diffs by line under turn bars, expand, running and user marks".
- › "a file selected elsewhere highlights every change of that file".
- › "v shows the changes side by side and back; the choice is kept with the leaf (phase 9.4c)".
- › "the counter counts the marks: short path, lines without their sign, both sides (PAN-6)".
- › "Ctrl+O offers the file or its diff; 2 asks for this change's diff and opens it (note 11)".
- › "Ctrl+O with no editor set says so and sends nothing; Enter on line 3 asks for the session's diff (note 11)".
`app/src/panes/diffs/side.test.ts` › "a pure insert, a pure delete, and a change with unequal sides (phase 9.4c)".
`app/src/linking.test.tsx` › "a file clicked in files: diffs highlights every change of it; diffs back to files"; › "a turn without file changes: diffs says so"; › "a filter typed in diffs pauses nothing; its pane says the filter is on (note 38)".
- 9.2 renderings: both.
#### Shares
- `diffs`, `calls`, `turns` slices with F-04/F-03/F-02; `args.side` (leaf settings, F-45) read by `Counters` through `LeafArgs`.
- `fileRows` and `FileDiff`/`DiffEntry` exported to F-76 (history) and F-66 (files, type only); `Call` type from F-58.
- `useFileDiff`/`OpenMenu` with F-26; `useJump` with F-47; `useFind` with F-49; `useNewDivider` with F-48.
#### Not covered
- Side by side of a huge hunk: `sideRows` builds every row (`all = sideBySide(hunks)`, `:143-149`) even when `budget` is 24, then slices; for a 50,000-line rewrite that is 50,000 row objects per render of a collapsed block (and `fileTexts` again for `drawnText` when a filter is on). Not tested; see Findings.
- A `DiffEntry` with `files: []` (`more_files` only): `Block` draws nothing but the "… and N more" line; `copy_more` copies ""; `open_editor` does nothing (`:509`). Not tested.
- `approximate` diffs (bash): gutters blank, "@@" without numbers (`:218, :238-240`). Not tested.
- The too-old notice uses the unfiltered `diffs` while `missing` is computed on `shown` (`:423-440`): with a filter hiding the turn's changes, "no file changes in turn N" is said although the turn has some. Not tested; wrong wording in that corner.
#### Findings for changes.md
- `sideRows`/`fileRows` are computed for every file of every rendered block on every render (`Block` :283-289), and `fileRows` for collapsed blocks walks all hunks even after the budget is spent (`:214-215` returns per hunk but `texts`/`flatMap` at `:254-257` touch every line). With `estimate 160` and a 24-line budget this is bounded per screen, but a single huge hunk is O(n) per render. Nice to have (memoise per `d`+`open`+`side`+`needle`).
- "no file changes in turn N" while a filter hides them (`:440`). Nice to have.

### F-61 Turns (`turns`)

<!-- ADP/STA -->
_ADP/STA: Turns (`turns`) — Rust slice half_

#### Promise
SPEC 7.3 row `turns` (number, prompt, start, end, duration, counts of commands, edits,
errors). Beyond SPEC: `preview` (300 chars) and `prompt` cut at 8 KB (review STA-6), `failed`,
`tools`, `running`, `files` (added/removed per path), `tests`/`tests_ok`, `questions`,
`output_tokens`, `flags`, `cost_usd` (F-18).
#### Code (ADP/STA)
- `crates/core/src/state/turns.rs:19-33` `PROMPT_MAX`, `PREVIEW_MAX`, `cut` (char-safe, "…").
- `crates/core/src/state/turns.rs:36` `EDIT_TOOLS` (4, with NotebookEdit).
- `crates/core/src/state/turns.rs:40-82` `TurnStats`; `:86-92` `Turns` (map, saved `state`, pending `calls`).
- `crates/core/src/state/turns.rs:138-176` `result` — running−1; error → `errors`+1 and `failed`
  for a Bash `CallStatus::Error`; else file counts via `diffs_for`; test run label via
  `detect`/`parse_output`; `extend_end`.
- `crates/core/src/state/turns.rs:178-206` `other` — ToolCall counts (Bash/edit/other, questions,
  running, keep full input only for Bash and edit tools), Usage, AssistantText.
- `crates/core/src/state/turns.rs:209-218` `extend_end` — only ToolCall/ToolResult/AssistantText with a ts.
- `crates/core/src/state/turns.rs:222-242` `normalize` — normpath with `/`.
- `crates/core/src/state/turns.rs:247-294` `apply` — prompt: retain pending by `still_pending`,
  zero `running` on older turns, new stats; CostState → `reprice`; Finding (not
  `AWAITING_APPROVAL`) → `flags` on its turn or the current one.
#### Tests (ADP/STA)
- `crates/core/tests/state/turns.rs::counts_match_the_reference_on_mixed` — (5,2,1,2,10.0s),
  (0,0,1,0,7.1s), (1,0,0,0,3.3s); files map; tests "1 passed"; failed 1; running 0.
- `crates/core/tests/state/turns.rs::snapshot` (insta `turns`).
- `crates/core/tests/state/turns.rs::deltas_name_the_turn`.
- `crates/core/tests/state/turns.rs::a_huge_prompt_is_sent_short_with_every_change_of_its_turn`.
- `crates/core/tests/state/turns.rs::a_call_without_a_result_stops_running_at_the_next_prompt`.
- `crates/core/tests/state/turns.rs::calls_that_never_get_a_result_are_not_kept_for_good`.
- `crates/core/tests/state/findings.rs::awaiting_approval_is_not_a_second_finding` — `flags` 1.
- `crates/core/tests/state/cost.rs::totals_estimate_context_and_forecast` — `cost_usd` on turn 2.
#### Shares
- `normalize` with F-66 (`files.rs:10`), F-71 (`git.rs:13`), versions (`versions.rs:14`).
- `detect`/`parse_output` with F-68 (`testruns.rs`).
- `since_saved`/`TokenSums` with F-67 (`cost.rs:9`).
- `AWAITING_APPROVAL` with F-64, F-65, F-09 (`model.rs:400`).
- `TurnStats` on the wire → turns, recap (F-63), timeline, Home's "turns" count (F-43 via `hub.rs:1687`).
#### Not covered
- A turn with no answer (prompt, then the session ends): `end`/`duration_ms` stay `None`,
  `running` stays until the next prompt; untested.
- `Usage` and `Finding` events never move `end` (`turns.rs:210-213`) while timing's `end_ms` does
  (`timing.rs:95`); the two slices can disagree on a turn's end; untested.
- A Finding before the first prompt (turn 0) → `current()` is None → dropped (`turns.rs:277-280`); untested.
- A `ToolResult` for a sidechain call counts in the parent turn (no sidechain filter); untested.
- `result` for a Bash test run that errored without a summary → `tests: "failed"`, `tests_ok: Some(false)`
  (`turns.rs:168-171`); untested.
- Prompt text with a `<pasted_content>` wrapper → `[paste]` in `preview`; untested.
#### Findings for changes.md
- See F-18 (`Some(0.0)` cost) and F-60 (no-op overwrite inflates `files` counts).

<!-- PAN -->
#### Promise
Appendix D "turns" (one line per turn; bookmarks starred; click selects); help/20-panes.md
Turns (prompt, time, commands and files counts; ★; ⬆ costly). E.1.2 (a click in turns selects
the turn with no `seq`).
#### Code (PAN)
- `app/src/panes/turns/index.tsx:18-32` `Turn`; :34-40 manifest — passive, `["turns"]`, `tile: false`; :45-53 `counts` ("$5 ✎2 •1 ✗2 ◐"); :56-61 `clock`; :65-109 `Line` (number, ★, HH:MM, counts, duration, preview, costly mark; `data-turn`).
- `:111-186` `Full` — filter on the prompt; `useNewDivider`; `useJump`; ↑/↓ step by `props.selection.turn`; `useFind` over the preview; "No turns yet"; `VirtualList` (`estimate 22`), a click selects `{turn}` (no seq) and pauses.
- Keys handled: `next_entry`, `prev_entry`, `find_next`, `find_prev`. No `expand`, `sync`, `copy`.
#### Tests (PAN)
`app/src/panes/turns/turns.test.tsx` (`TILE` test 1; `FULL` the rest):
- › "at tile size: the full view; a click on a turn selects it".
- › "full: one line per turn with the reference's counts; bookmarks; click selects".
- › "the counter counts the marks: the preview, not the whole prompt (PAN-6)".
- › "a costly turn ends with its cost and ⬆; none with the setting off (9.12)".
`app/src/linking.test.tsx` › "small list panes are their full view: a click on a turn selects it (additions 9.1)"; › "a click pauses the board; no pane shows a paused marker, the strip does (note 38)".
- 9.2 renderings: both.
- `turns.test.tsx` › "y copies the selected turn's prompt (SPEC 3.3; changes.md B10)" — the board's `copy` gets the prompt of the turn selected.
#### Shares
- `turns` slice with F-02; `SubState.marks` with F-23; `useCostly` with F-18; `useJump/userTop` with F-47; `useNewDivider` with F-48; `useFind` with F-49.
#### Not covered
- `sync` (`g`) in turns: not handled; E.1.2 lists `g` as an entries key for every pane. A `g` in turns does nothing. Not tested.
- A `start` that `parseTs` cannot read: five blanks (`:58`). Right.
- `y` in turns with nothing selected: E.6 says it explains itself (BRD); not tested.
#### Findings for changes.md
- Turns handles `copy` since changes.md B10 (`turns/index.tsx:144`: `y` copies the selected turn's prompt, SPEC 3.3; `turns.test.tsx` › "y copies the selected turn's prompt (SPEC 3.3; changes.md B10)"), but not `sync`. Nice to have.

### F-62 To-dos (`todos`)

<!-- ADP/STA -->
_ADP/STA: To-dos (`todos`) — Rust slice half_

#### Promise
SPEC 7.3 row `todos` (the list from both mechanisms); LOG_FORMAT §7; the hook's carry-over
(step 1.10, `todo.rs:13-18`). Beyond SPEC: `changed_turn` per item, `done`, `carried`, `turn`.
#### Code (ADP/STA)
- `crates/core/src/state/todos.rs:12-18` `TodoEntry` (item flattened + `changed_turn`).
- `crates/core/src/state/todos.rs:22-35` `Todos` — items, source, carried, done, turn, `changed` map.
- `crates/core/src/state/todos.rs:37-39` `key` — id, else subject.
- `crates/core/src/state/todos.rs:44-73` `apply` — a non-carried update after a carried one
  clears history; `changed_turn` kept while the status is unchanged; `done` counts `completed`.
- Adapter side: `crates/core/src/adapter/claude/todo.rs` (F-03).
#### Tests (ADP/STA)
- `crates/core/tests/state/todos.rs::task_tools_list_with_the_turn_each_item_changed` — 3 items, 3
  done, Tasks source, all `changed_turn` 1.
- `crates/core/tests/state/todos.rs::todowrite_list`.
- `crates/core/tests/state/todos.rs::snapshot` (insta `todos`).
- Adapter: `crates/core/tests/adapter_part3.rs::task_tools_build_incremental_list`,
  `::todowrite_replaces_whole_list`, `::todowrite_data_works_without_the_call`,
  `::task_update_edits_and_deletes`, `::hook_carry_over_attachment_is_a_carried_todo_list`.
#### Shares
- `TodoUpdate.carried` from the hook's `hook_success` attachment (F-08); `last_todos_in_log` (F-03/F-08).
- `Op::Set` whole-slice delta (F-04).
#### Not covered
- `changed_turn` across turns: the only fixtures finish in one turn; a status change in turn 2
  keeping turn 1 for unchanged items is untested.
- A carried list followed by Claude's recreation (`todos.rs:48-50` clears `changed`); untested.
- Items keyed by subject (TodoWrite, no id): two items with the same subject share one
  `changed` entry; untested.
- An empty `TodoWrite` (`todos: []`) → `items` empty, `done` 0; untested.
#### Findings for changes.md
- `Todos.changed` (`todos.rs:34`) is never pruned: deleted task ids stay in the map for the
  session. Tiny; nice to have.

<!-- PAN -->
#### Promise
Appendix D "todos" (the checklist; finished toggle; sort); help/20-panes.md To-dos (`d`,
`o`); E.1.3 row (flashes the items whose status changed in that turn, never scrolls).
#### Code (PAN)
- `app/src/panes/todos/index.tsx:13-27` `TodoItem`, `Todos`; :29-34 `EMPTY_HINT` (the Help item and the `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` advice, issue 9), `CARRIED`; :36-40 `MARK` (☑ ◐ ☐); :42-49 manifest — `timeline: false`, passive, `["todos"]`, `tile: false`.
- `:52-66` `ordered` (priority, unset last, then numeric id); `:68-69` `text` (`active_form` while in progress); `:71-79` `Counters` ("done/total").
- `:81-172` `Full` — the flash effect by `changed_turn` (skips `src === "todos"`); `d` (`toggle_done`), `o` (`todo_sort`); filter on subject + active_form; `useFindCount`; the head ("N/M done", "N finished hidden, d shows them", sort hint, "updated in turn N", or the carried-over note); items with mark, text, `P<n>`, "turn N"; a click selects `{turn: changed_turn}` and pauses; "✓ everything on the list is done".
- Keys handled: `toggle_done`, `todo_sort`.
#### Tests (PAN)
`app/src/panes/todos/todos.test.tsx` (`TILE` test 1; `FULL` the rest):
- › "at tile size: the full view, the checklist".
- › "full: the checklist by priority, finished on d, number order on o" — `o` sorts 1, 2, 3 for a list received 3, 1, 2 (issue 38).
- › "full: no list yet says how to get one".
- › "the counter counts the marks: the text each line shows (PAN-6)".
`app/src/linking.test.tsx` › "to-dos: the items that changed in the selected turn flash".
- 9.2 renderings: both.
#### Shares
- `todos` slice with F-04 (`todo::last_in_log`, DECISIONS review B.8 for the carry-over); `FLASH_MS` with F-47; `useFindCount` with F-49; `pause` with F-48 (a no-op for a `timeline: false` pane: `Board.tsx:131-133`).
#### Not covered
- A carried-over list (`t.carried`): the head says so and items are dim; tested? No title mentions it.
- Items without `id` keyed `${n}:${subject}` (`:146`): two identical subjects at different positions are fine; a reorder re-keys. Not tested.
- The list is not virtualised (`items.map`, `:144`): a 500-item list renders whole. Fine for the size Claude writes.
#### Findings for changes.md
- `props.pause()` after a click (`:153`) is dead for a `timeline: false` pane (Board.tsx makes it a no-op); harmless, but misleading. Nice to have.

### F-63 Recap (`turns`, `findings`)

<!-- ADP/STA -->
_ADP/STA: Recap (`turns`, `findings`) — Rust data_

#### Promise
SPEC 3.3 (recap pane); data is F-61's `TurnStats` and F-64's `Findings`. Recap uniquely reads
`TurnStats.flags`, `tests`/`tests_ok`, `files`, `cost_usd`, `preview`.
#### Code (ADP/STA)
- `crates/core/src/state/turns.rs:66-79` the fields; `:275-281` `flags` from findings.
- `crates/core/src/state/findings.rs:12-23` `FindingEntry` (turn, seq, finding flattened).
#### Tests (ADP/STA)
- `crates/core/tests/state/findings.rs::awaiting_approval_is_not_a_second_finding` — flags not doubled.
- `crates/core/tests/state/turns.rs::counts_match_the_reference_on_mixed` — tests label and files.
#### Shares
- As F-61 and F-64.
#### Not covered
- A `quiet` finding (`Finding.quiet`, owner's note 7) still counts in `flags` (`turns.rs:276-281`
  has no `quiet` check); whether recap should mark quiet ones is a board question; untested.
#### Findings for changes.md
- None.

<!-- PAN -->
#### Promise
Appendix D "recap" (one card per turn); help/20-panes.md Recap (time, commands, files
changed, tests, cost, anything flagged; ⬆); E.1.3 row (the turn's card).
#### Code (PAN)
- `app/src/panes/recap/index.tsx:18-40` `TurnCard`, `Flag`; :43 `MAX_FILES` 4; :44-48 `FLAG_ICON` (☠ 🔑 ?); :50-56 manifest — passive, `["turns","findings","session"]`, `tile: false`; :58-59 `tokens`; :69-73 `rel` (project-relative or `~`).
- `:75-193` `Card` — "turn N", HH:MM, duration, "◐ working", preview; bits: `$N` (+ "✗N failed") or "✗N errors", files with +/− (first 4, "+N more"), "tests: …" green/red, "Nk out · ≈$X.XX" (⬆ when costly), "? N questions"; flags per finding (Caution amber, else red); classes `errors`/`flagged`; `data-turn`.
- `:195-205` `useCards` (findings grouped by turn, root = `session.cwd`); `:207-275` `Full` — filter on prompt + file paths; `useFindCount` (preview + first 4 relative paths); `useNewDivider`; `useJump`; "No turns yet"; `VirtualList` (`estimate 64`); click selects `{turn}` and pauses.
- Keys handled: none (filter only, count-only).
#### Tests (PAN)
`app/src/panes/recap/recap.test.tsx` (`TILE` test 1; `FULL` the rest):
- › "at tile size: the full view, a card per turn".
- › "full: a card per turn with counts, files, tests and flags; click selects".
- › "the counter counts the marks: the preview and the files listed (PAN-6)".
- › "a costly turn's cost bit is amber with ⬆; none with the setting off (9.12)".
- 9.2 renderings: both.
#### Shares
- `turns`, `findings` slices with F-02/F-09-F-12 (the watchers' findings); `session.cwd` with F-05; `useCostly` with F-18; `useJump/useNewDivider/useFindCount` with F-47/F-48/F-49.
#### Not covered
- A finding with an unknown `finding_kind` → "!" (`:188`). Not tested.
- `errors` on the card without commands (`:102-107`): shown as "✗N errors". Not tested.
- Recap has no `copy`/`sync`/`expand` keys; `y` on a card does nothing. Not tested.
#### Findings for changes.md
- None beyond the filter/mark mismatch noted under F-49.

### F-64 Errors (`errors`, `findings`, skipped)

<!-- ADP/STA -->
_ADP/STA: Errors (`errors`, `findings`, skipped) — Rust slice half_

#### Promise
SPEC 7.3 rows `errors` ("everything that needed the user, by kind; plus the drift entry from
Skipped") and `findings`; LOG_FORMAT "Drift detection" (the errors pane's "⚠ log format"
entry); SPEC E.9.2 cap. Beyond SPEC: `rules` problem string (step 6.1), `DETAIL_MAX` 16 KB with
20/40 head/tail lines (review STA-7), entry ids as keys (several entries per log line), kinds
`denied|failed|tool-error|api-error|interrupted|compacted|danger|caution|secret|claim|loop`.
#### Code (ADP/STA)
- `crates/core/src/state/errors.rs:17-49` `DETAIL_MAX`, `HEAD_LINES`, `TAIL_LINES`, `bounded` (char-boundary safe).
- `crates/core/src/state/errors.rs:53-70` `ErrorEntry`; `:76-102` `Errors` (Keyed, `dropped`, `drift`, `rules`, slim pending calls, `next`).
- `crates/core/src/state/errors.rs:121-138` `set_drift`, `set_rules` — `Op::Set` only on change.
- `crates/core/src/state/errors.rs:140-164` `add`; `:166-196` `result` — Error/Denied/Interrupted
  only; title from the call's summary + " (exit N)"; `failed` for Bash else `tool-error`.
- `crates/core/src/state/errors.rs:202-256` `apply` — ToolCall (slim), prompt (retain), result,
  `api-error`, notices `interrupt`/`interrupted`, findings by kind/level (skip AWAITING_APPROVAL), `compacted`.
- `crates/core/src/state/findings.rs:27-43` `Findings` (Keyed, `dropped`, `next`); `:55-76` `apply`.
#### Tests (ADP/STA)
- `crates/core/tests/state/errors.rs::everything_that_needed_the_user` — kinds failed, denied,
  api-error, interrupted, compacted on mixed; "$ … (exit 2)"; insta `errors`.
- `crates/core/tests/state/errors.rs::a_second_result_interruption_shows`.
- `crates/core/tests/state/errors.rs::errors_are_a_capped_keyed_list_and_each_new_one_is_small`.
- `crates/core/tests/state/errors.rs::a_finding_and_a_failed_result_on_one_line_are_two_entries`.
- `crates/core/tests/state/errors.rs::log_format_drift_is_one_entry` — one `set`, no delta when unchanged.
- `crates/core/tests/state/errors.rs::a_failed_call_keeps_a_bounded_detail` — ≤ 16 KB, start and end kept.
- `crates/core/tests/state/findings.rs::findings_are_listed_with_their_turn` — also context.secrets
  and the errors `secret` entry.
- `crates/core/tests/state/findings.rs::findings_are_capped_and_keyed_by_their_number`.
- `crates/core/tests/state/findings.rs::awaiting_approval_is_not_a_second_finding`.
#### Shares
- `Skipped::summary(4)` → `Errors.drift` (F-01); `set_rules_problem` from `follower.rs:330` (F-09).
- `Finding` events from the watchers (F-09…F-12) via the follower (`follower.rs:320`); `Finding.call_id` → `ErrorEntry.call_id`.
- `AWAITING_APPROVAL` with F-61, F-65.
- `ErrorEntry.kind` strings are what the board counts per kind (board half of F-64).
#### Not covered
- A failed `BackgroundEvent` (status `failed`, exit code) makes no errors entry
  (`errors.rs:202-256` has no BackgroundEvent arm); SPEC 7.3 says "everything that needed the
  user". Question for the owner: should a failed background task be listed?
- An interrupted Bash (`interrupted: true` in `toolUseResult`) followed by the usual
  `[Request interrupted by user…]` user line yields two `interrupted` entries (`errors.rs:166-196`
  and `:224-226`); untested, possibly intended.
- `ToolResult` for a call the slice never saw → title "(call not seen)"; untested.
- A `Finding` with `FindingLevel::Info` and kind Danger maps to `danger` (`errors.rs:231-232`
  matches `(Danger, _)`); `Info` is not in Appendix A. Untested.
- `bounded` with one line over 16 KB (no newline) cuts in the middle; `a_failed_call_keeps_a_bounded_detail`
  uses many short lines only.
#### Findings for changes.md
- `FindingLevel::Info` (`model.rs:394-395`) is not in Appendix A (Danger|Caution) and no code in
  ADP/STA produces or distinguishes it; the errors kind match treats it as `danger`. Nice to
  have: either add it to Appendix A with its meaning or remove it.

<!-- PAN -->
#### Promise
Appendix D "errors" (everything that needed the user; the "log format" drift entry);
help/20-panes.md Errors (kinds, rules.toml and the "⚠ your rules" line, grouped worst first,
`c` clears, `d` shows cleared, the title counts new ones, loop ↻ amber); E.9.2 (the dropped
line); phase 9.5a (shapes and "copy for docs/LOG_FORMAT.md").
#### Code (PAN)
- `app/src/panes/errors/index.tsx:31-48` `ErrorEntry`, `ErrorsRest` (`drift`, `rules`, `dropped`); :51-64 `KINDS` (label, quiet); :67-85 `GROUP_ORDER`, `rank`, `quiet`; :88-100 `driftMarkdown`; :102-105 `DRIFT_HINT`, `DETAIL_LINES` 3; :107-113 manifest — passive, `["errors"]`, `tile: false`.
- `:118-138` `countKinds`, `Counts` ("no problems so far" or "label N · …"); `:141-150` `useUnseen`, `Counters` (unseen count, red).
- `:153-159` `titleOf`, `drawnText`; `:161-216` `Block` — label, "turn N", title, `MatchCount`, the first 3 detail lines (all when open; 9.9a swap), "… N more lines · Enter"; `data-seq`, `data-error`; `quiet` class.
- `:218-407` `Full` — `useTooOld`; `useAck("errors")` (`seen`, `ack`), `d` toggles `showSeen`, `c` acks what is shown; `shown` = (seen or unseen) filtered on kind+title+detail, sorted by rank, seq, id; head with counts, "N cleared, d shows/hides", "c clears"; `OlderNote`; the drift note with "shapes"/"hide shapes" and "copy for docs/LOG_FORMAT.md" (`driftMarkdown(skipped, shapes)`); the "⚠ your rules" note; `VirtualList` (`estimate 60`) with group headers ("label · N"), `useNewDivider`, `useJump`, `useFind`, ↑/↓, `sync`, `expand`, `copy` (title + detail).
- `:410-414` `alert` (danger or secret present).
- Keys handled: `toggle_done`, `ack`, `next_entry`, `prev_entry`, `sync`, `expand`, `copy`, `find_next`, `find_prev`.
#### Tests (PAN)
`app/src/panes/errors/errors.test.tsx` (`TILE` test 1; `FULL` the rest):
- › "at tile size: the full view, the drift entry, lines with their turn".
- › "full: the drift entry, blocks with their turn, expand, click selects".
- › "a danger finding turns the edge red".
- › "a broken rules.toml is one entry at the top (step 6.1)".
- › "counts per kind come from the entries; dropped ones are said (review B.3)".
- › "a loop finding is amber and says loop (phase 9.2e)".
- › "the drift entry shows the shapes and copies a block for docs/LOG_FORMAT.md (phase 9.5a)".
- › "groups by kind, worst first; c clears what is shown, d shows it again, new ones show (2026-12-01)".
- › "the counter counts the marks: title as drawn, detail, never the kind (PAN-6)".
- 9.2 renderings: both.
#### Shares
- `errors` slice (keyed, with `rest.drift/rules/dropped`) with F-04/F-09; `SubState.skipped/skippedShapes` with F-01 (the adapter's unknown shapes); `ack:errors:<session>` settings key with F-24 (`lib/ack.ts`); `useUi.keys` for hints with F-50; `useJump/useFind/useNewDivider` with F-47/F-49/F-48.
#### Not covered
- `c` with a filter on acks only the filtered entries (`:253`, `shown`): right by "clears what is on screen"; not tested.
- An ack list that grows without bound: `seen` is a Set of every id ever acked, saved whole on each `c` (`lib/ack.ts:39-43`); a session with thousands of errors sends a thousand-id array each time. Not tested.
- `useAck` before the session id is known (`session === ""`): `save` returns early (`ack.ts:31`), `c` does nothing silently. Not tested.
- Grouped list + divider + `userTop`: see F-47 Findings.
#### Findings for changes.md
- See F-47: grouped order vs `useNewDivider`/`userTop` (`errors/index.tsx:240-250, 256, 371`). Should fix.
- `stepEntry` builds `{turn, call: x.call_id, seq}` with `call_id` possibly `null` (`:280`); `Selection.call` is `string | null` in the SDK's type, fine; the server frame schema is PRO's to confirm.

### F-65 Questions (`questions`, `status`)

<!-- ADP/STA -->
_ADP/STA: Questions (`questions`, `status`) — Rust slice half_

#### Promise
SPEC 7.3 row `questions` ("open AskUserQuestion, permission prompt, dialog; past answers");
LOG_FORMAT §6 (AskUserQuestion input and `answers`). Divergence stated in code, not in
DECISIONS: the permission prompt and dialogs come from the live status, not this slice
(`questions.rs:1-3`). Beyond SPEC: `risks` (danger findings for calls without a result, newest
50, review.md B.14).
#### Code (ADP/STA)
- `crates/core/src/state/questions.rs:14` `TOOL`; `:18-25` `OpenQuestion`; `:29-40` `Questions`; `:45` `RISKS_MAX`.
- `crates/core/src/state/questions.rs:50-112` `apply` — AskUserQuestion call → open; result →
  close, `answered` from `data.answers` (cleared on error/interrupt), drop its risk; Danger
  finding with call_id → `risks` (AWAITING_APPROVAL may replace an existing one); prompt → clear all.
#### Tests (ADP/STA)
- `crates/core/tests/state/questions.rs::answered_question_is_cleared_and_its_answers_kept` (insta `questions`).
- `crates/core/tests/state/questions.rs::an_unanswered_question_is_open_until_a_new_prompt`.
- `crates/core/tests/state/questions.rs::risks_without_a_result_are_capped_at_the_newest_50`.
- Adapter: `crates/core/tests/adapter.rs::ask_user_question_answers_are_kept`.
#### Shares
- `ToolResult.data.answers` (F-03, `DATA_KEYS`).
- `Finding.call_id` + `AWAITING_APPROVAL` from the follower's reminder (F-09, F-13: the approval notification).
- Live status (`needs_input`, `waitingFor`) is F-05/F-07, merged in the board.
#### Not covered
- Two open questions at once (two calls before any result): `open` keeps both; a result closes
  only its own; untested.
- `answered` is replaced, not appended (`questions.rs:78-82`): "past answers" (SPEC) is the last
  call's answers only. Untested as a promise.
- A `Finding` for a call whose result already came (watcher after result) stays in `risks` until
  the next prompt; untested.
#### Findings for changes.md
- SPEC 7.3 says the slice holds "permission prompt, dialog"; the code says those come from live
  status (`questions.rs:1-3`). No DECISIONS line records the choice. Nice to have: one line in
  DECISIONS or a SPEC fix.

<!-- PAN -->
#### Promise
Appendix D "questions" (tile: first open question and option count or "Nothing waiting";
full: every question with options, the permission prompt and its detail, past answers);
help/20-panes.md Questions; DECISIONS 2026-12-02 9.8 (fit).
#### Code (PAN)
- `app/src/panes/questions/index.tsx:11-25` `Option`, `Question`, `Questions` (`open`, `answered`, `risks`); :27-34 manifest — `timeline: false`, passive, `["questions","status"]`, `tileThreshold {380,220}`.
- `:36-54` `useWaiting` — open questions, the permission `prompt` (`status.detail` when `needs_approval`), `dialog` (`needs_input` + "dialog open"), risks, `doing`.
- `:56-79` `Tile` — "⚠ needs approval · <prompt>", or the first question with "N options · M more questions", or "▣ a dialog is open in Claude Code", or "Nothing waiting".
- `:84-176` `Full` — blocks `waiting` / `detail` (doing + risks) / `answers` (min 3 rows, scrolls) through `fitHeights`; the permission block with "☠ LEVEL · text"; questions with header badge, "(pick any)", options with descriptions; "Last answers" `question → answer`.
- `:179-187` `alert` (`needs_approval`, `needs_input`, or any open question).
- Keys handled: none.
#### Tests (PAN)
`app/src/panes/questions/questions.test.tsx`:
- › "tile: nothing waiting, then the first question and its option count" (`TILE`).
- › "full: the options, the last answers, and the permission prompt with its risk" (`FULL`).
- › "a question answered twice is listed twice, with no repeated key (PAN-19)" (`FULL`).
- 9.2 renderings: both.
#### Shares
- `questions` slice with F-04; `status` with F-05/F-41; `fit` with F-46; `alert` with F-46/F-13 (the same states that notify).
#### Not covered
- `alert` for an open question with `status.state === "working"`: red by `:185`; not tested.
- `multiSelect`, `header` badge: not tested.
- The tile ignores `props.size` (no fit): a 380×219 leaf with a long question overflows; the tile has no scroll by design. Not tested.
#### Findings for changes.md
- None.

### F-66 Files (`files`, versions)

<!-- ADP/STA -->
_ADP/STA: Files (`files`, versions) — Rust slice half_

#### Promise
SPEC 7.3 row `files` (kind created/edited N/changed by command N/read, version history with
+/− and `userModified`); LOG_FORMAT §5 (`originalFile`, `structuredPatch`, `bashEditDiff`).
Beyond SPEC: `versions::` rebuilds each version's text from the raw log's `originalFile`
(`versions.rs:1-5`), `first_originals_from_log` one pass (STA-16), NotebookEdit as an edit
without counts (STA-9), `Version.seq` at the call's line (STA-10).
#### Code (ADP/STA)
- `crates/core/src/state/files.rs:15` `EDIT_TOOLS` (4); `:19-34` `Version`; `:38-62` `Touch`, `changed()`.
- `crates/core/src/state/files.rs:66-72` `Files` (BTreeMap by normalized path, pending with seq and turn).
- `crates/core/src/state/files.rs:98-123` `call` — Read → reads+1 (last_seq only if never changed);
  edit tools and Bash → pending.
- `crates/core/src/state/files.rs:125-165` `result` — NotebookEdit; else `diffs_for` → a Version
  per file, `by_command` for Bash, `edits`/`created` otherwise; one version per call.
- `crates/core/src/state/files.rs:171-189` `notebook`.
- `crates/core/src/state/versions.rs:23-40` `Version` (before/after text); `:52-88` `apply_hunks`;
  `:90-99` `edit`; `:117-145` `changes_of`; `:151-215` `next_text` (Write content, Bash hunks,
  patch else old/new strings, MultiEdit); `:219-258` `versions`; `:261-293`
  `originals_from_log`, `first_originals_from_log`; `:297-343` `scan_originals`.
#### Tests (ADP/STA)
- `crates/core/tests/state/files.rs::touch_map` — reads, edits, created, by_command, /etc/hosts listed, version counts.
- `crates/core/tests/state/files.rs::snapshot` (insta `files`).
- `crates/core/tests/state/files.rs::versions_rebuild_each_step` — patch, then old/new, then
  write; unknown start → `after: None`.
- `crates/core/tests/state/files.rs::originals_come_from_the_raw_log`.
- `crates/core/tests/state/files.rs::a_notebook_edit_marks_the_notebook_changed`.
- `crates/core/tests/state/files.rs::a_version_is_at_its_calls_line`.
- `crates/core/tests/state/files.rs::one_pass_finds_each_files_first_original`.
- `crates/core/tests/state/files.rs::a_diff_of_two_unrelated_long_texts_keeps_its_counts`.
- `crates/core/tests/state/files.rs::a_files_diff_over_a_turn_or_the_session` (export::review
- issue 12: `tests/state/files.rs::a_later_edit_s_original_anchors_the_versions_again` (`versions`: an Edit after a misfit whose `originalFile` is a text anchors the text again; a null one does not; the misfit's own `after` stays unknown) and `::a_diff_that_cannot_be_rebuilt_shows_the_changes_as_the_log_has_them` (`file_diff` → `as_logged`: a file changed only through Bash gives each change under its own header, turn and session scope; `NoSuchFile` unchanged). Also `::the_review_export_s_one_original_per_file_can_anchor_a_later_edit`: the export's map (`first_originals_from_log`, one original per file, STA-16) holds a later Edit's original when the file's first change was through Bash; the versions from that Edit on are then known, the first `before` is not, so the export's "could not be rebuilt … one by one" section is as before. In the fallback a change with no hunks gets a line saying so and a created file its whole content as added lines. Not reached: why the owner's Bash hunks did not fit is not known; the fallback on the owner's own file.
  `file_diff`, F-26; built on `versions`).
- `crates/core/src/state/versions.rs::tests::a_hunk_that_does_not_fit_is_an_error`.
#### Shares
- `versions::{changes_of, first_originals_from_log, versions}` → `export/review.rs:18,340`,
  `export/mod.rs:87` (F-25); `originals_from_log` → `protocol/requests.rs:620` (F-26, F-76).
- `normalize`, `diffs_for`, `is_file_change` with F-60, F-61, F-71.
- `Touch.versions[].call_id` → the diffs pane jump and Ctrl+O (F-26, F-47).
#### Not covered
- A file edited then read: `last_seq` stays at the edit (`files.rs:106-108`); untested.
- A Bash edit whose `bashEditDiff.files[].filePath` is relative: `normalize` keeps it relative,
  so it never matches the absolute path from an Edit; untested; depends on Claude Code's shape.
- A second change of the same file in one call (MultiEdit) → one version (`files.rs:159-161`); untested.
- `versions` with a `replace_all` edit, or an `old_string` not found (→ `after: None` for the
  rest); untested at the integration level (unit test covers hunks only).
- `scan_originals` on a log line > memory? `BufReader::split` holds one line; fine. A line with
  `originalFile` nested somewhere else (not under `toolUseResult`) is skipped; untested.
- Unicode paths: `normalize` is byte-safe on `/`; `a_staged_rename_is_one_row_even_of_a_non_ascii_file`
  covers git, not files.
#### Findings for changes.md
- `Touch.versions` grows without a cap (`files.rs:54`): a loop editing one file thousands of
  times grows one `Set`-sized upsert per edit. Nice to have (see F-04).

<!-- PAN -->
#### Promise
Appendix D "files" (tree with marks; preview; changes view; versions list; copy `@path`);
help/20-panes.md Files (`t`, `v`, `h`, Ctrl+O); E.1.3 (files selects the file the clicked
entry was about; a click/`g` selects its last change; double-click copies the full path,
`Y` likewise, `y` copies `@path`); SPEC 11 (the server lists and reads the folder while
asked).
#### Code (PAN)
- `app/src/panes/files/index.tsx:24-42` `FileVersion`, `Touched`; :44-51 manifest — `timeline: false`, passive, `["files","diffs","session"]`, `tile: false`; :53-54 `useFiles`, `changed`; :57-64 `marks` ("✎2 + $1 r"); :66-69 `rel`; :71-75 `Counters` ("N changed").
- `:77-126` `Changes` — the session's diffs of the path (from the `diffs` slice), unified rows (not `fileRows`); `:128-154` `Versions` — "versions this session (N)", a row per version (click selects its turn, "✎ you changed it after").
- `:157-199` `Row`, `rows()` — folders before files, sorted by relative path, depth.
- `:202-217` `useProject` — sends `project_files {sub}` when visible, connected, a session exists, and the count of changed files moves; returns `s.project`.
- `:219-236` `Preview` — sends `file_read {sub, path}` on path/visible/version-count change; shows `s.file` when its `path` matches, with `note`.
- `:238-433` `Full` — root = `project.root ?? session.cwd`; `t`/`v`/`h`; the selection effect (`:253-266`); filter on the path; `useFindCount` on labels; no file open until one is picked (issue 8, 2026-12-22): `opened = picked`, `mark` = the file the arrows are on (`step`, over file rows only, revealed in the list), `current = mark ?? picked` for `g`, Ctrl+O and the copies; `open(path)` = pick + `showChange` (a click, or Enter on the mark); `showChange` (`:298-308`); `g`; Ctrl+O menu; `y` → `@rel`, `Y` → full path; the hint line (incl. "the list stops at 20,000 files"); a `VirtualList` tree (`atLatest false`, `estimate 20`) with `data-path`, marks, double-click copies; the detail: `Versions` / `Changes` / `Preview`.
- Keys handled: `files_touched`, `files_view`, `files_history`, `sync`, `open_editor`, `copy`, `copy_more`, `next_entry`, `prev_entry`, `expand`.
#### Tests (PAN)
`app/src/panes/files/files.test.tsx` (own `board(size)` helper recording sent frames; `TILE` test 1, `FULL` the rest):
- › "at tile size: the full view asks for the project tree".
- › "full: the project tree with marks; t shows touched files only".
- › "full: opens on the list, no file open; the arrows and Enter open one (issue 8)" — no `file_read` and no selected row until a pick; ↓/↑ move the `.at` mark over files only; Enter opens the marked file. Not reached by any test: that the tree is drawn at all in a real window (`shell.css` `.files-tree` gives the list its height; it was empty until 2026-12-22, seen and checked in the built app on fixtures).
- › "full: a preview read by the server; v for changes, h for versions".
- › "a click shows the file's last change in the other panes; double-click copies the path".
- › "the counter counts the marks: the tree's names, not the folder above (PAN-6)".
- › "g on the file the pane is on shows its last change, as a click does (PAN-20)".
- › "Ctrl+O offers the file or the session's diff of it (note 11)".
`app/src/panes/files/files39.test.tsx` (issue 39):
- › "Enter does not open a marked file the list no longer shows" — README.md marked with the arrows, then `t` (touched only) takes it out of the list: Enter sends no `file_read`, and after `t` again the mark is back and Enter opens it; the filter's case is not in the test (`index.tsx`: `expand` needs `markedRow`; the mark is kept).
- › "two files panes on one session each keep their own file's preview" — the second pane's answer replaces the store's `file`; the first pane still shows its own text, not "reading…" (`Preview` keeps the last answer whose `path` is its own).
- › "y, Y, g and Ctrl+o leave a marked file the list no longer shows alone" — the mark's row taken away: `y` and `Y` copy nothing, `g` sends no select, Ctrl+o's menu does not come up when the row is back (before: the path was copied, a select was sent, the menu came with the row). › "with a file open and the mark hidden, y and Y copy the open file" — `@README.md`, not the hidden mark's `@src/app/main.py`. `index.tsx` `target`: the mark while the list shows it, else the open file, else nothing; Ctrl+o also needs its file's row in the list.
`app/src/linking.test.tsx` › "a file clicked in files: diffs highlights every change of it; diffs back to files".
- 9.2 renderings: both.
#### Shares
- `project_files` → `SubState.project`, `file_read` → `SubState.file` frames with F-30/F-28 (SYS/PRO serve them); `files`, `diffs` slices with F-04; `session.cwd` with F-05; `useFileDiff/OpenMenu` with F-26; `select({turn, file, call})` with F-47 (diffs' `exact`, history's `useFile`); `useFindCount` with F-49; `useUi.keys` with F-50.
#### Not covered
- A cwd change mid-session (`session.cwd` moves, `project.root` differs): `root` prefers `project.root` (`:247`); `rel` of touched paths under the old root shows them absolute. `useProject` does not re-ask on a root change (deps `:215` have no `cwd`). Not tested.
- `file_read` for a file the server refuses (outside the project, binary): shown through `file.note` (`:230`); no test title names it.
- A `project_files` reply for another sub arriving (two files panes on main and s2): each reads its own `s.project` (`useSub`). Right.
- The tree holds `project.paths ∪ touched` (`:277`): a touched path outside the project shows at depth of its absolute parts. Not tested.
- `Changes` builds rows for every diff of the file with no budget (`:84-123`): a rewritten 10,000-line file renders 10,000 rows. Not tested.
#### Findings for changes.md
- Fixed (changes.md B10): `useProject` sends `project_files` at once for the first listing and then once more two seconds after the number of changed files last moved (`files/index.tsx:213-227`), not per new file touched. The wait has no test.
- `Changes` duplicates `fileRows` (`files/index.tsx:97-119` vs `diffs/index.tsx:183-259`): no gutters, no budget, no marks. Nice to have (reuse `fileRows`).

#### Notes (interconnection)
The files pane spans the core's `project.rs` (list and preview, inside the project only), the hub's `project_files`/`file_read` requests under the lock, the `files`/`versions` slices, Ctrl+O (F-26) and the history pane (F-76). It re-lists the project on every edit of a new file (changes.md B10).

### F-67 Cost (`cost`)

<!-- ADP/STA -->
_ADP/STA: Cost (`cost`) — Rust slice half_

#### Promise
SPEC 7.3 row `cost` (totals, per model, context size, estimate since the last `cost-state`,
compaction forecast); SPEC 12 `notify.compaction_share` (F-17 reads `context_share`).
Beyond SPEC: `WEIGHTS` (1/5/0.1/1.25), `CONTEXT_WINDOWS` 200k/1M (issue 3: 1M when the `model`
attachment's id ends in `[1m]`, 200k for another id, `known_window`; a guess from the context's
size without the attachment, or when the context is larger than the id's window),
`AUTOCOMPACT_SHARE` 0.92 "unverified guess" (`cost.rs`), `FORECAST_TURNS` 5, `per_turn`
tokens, sidechain usage excluded from the context gauge.
#### Code (ADP/STA)
- `crates/core/src/state/cost.rs:15-21` constants; `:25-43` `TokenSums`; `:47-69` `since_saved`;
  `:73-89` `turns_to_compact`.
- `crates/core/src/state/cost.rs:93-104` `TurnTokens`; `:108-129` `Cost`.
- `crates/core/src/state/cost.rs:132-144` `usage` — unsaved sums; context from the newest
  non-sidechain message; `ctx_at_turn`; per-turn tokens.
- `crates/core/src/state/cost.rs` `recompute` — totals, window pick (`known_window`, or the
  guess by size when there is none or the context is larger), share, forecast.
- `crates/core/src/state/cost.rs` `apply` — CostState resets unsaved; Usage; a `ContextInfo` of
  kind Model sets `known_window` (issue 3); Compaction clears the gauge and forecast.
#### Tests (ADP/STA)
- `crates/core/tests/state/cost.rs::totals_estimate_context_and_forecast` — saved 1.2345, estimate
  > 0, context 71,010 / window 200k, 3 per_turn, forecast 11.
- `crates/core/tests/state/cost.rs::compaction_resets_the_gauge`.
- `crates/core/tests/state/cost.rs::snapshot` (insta `cost`).
- `crates/core/tests/state/cost.rs::a_context_past_the_largest_window_is_measured_against_it`.
- `crates/core/tests/state/cost.rs::the_model_attachment_says_the_window` (issue 3) — 176k with a
  `[1m]` id: 1M, share 0.176; with another id: 200k, known; with no attachment: 200k, a guess.
- `crates/core/tests/state/cost.rs::token_counts_near_the_largest_number_stop_there` (issue 39) — answers whose four counts are near `u64::MAX`: no panic; the context, turn 1's four sums and its output tokens are `u64::MAX`, its calls 2; contexts of 3, the largest, 3, the largest give a forecast of `Some(0)` (`cost.rs` `TokenSums::add`, `usage`, `turns_to_compact`; `turns.rs` `output_tokens`).
- `crates/core/tests/state/cost.rs::an_answer_with_no_usage_numbers_leaves_the_context_gauge` (issue 39) — after 150k and 176k, a `<synthetic>` answer with every count 0: context 176000, share 0.88, the forecast as before it (`cost.rs` `usage`: the context is taken only when input + cache read + cache create is above 0). Not asserted: that "Context nearly full" (F-17) is not re-armed.
- `::a_model_attachment_after_the_usage_recomputes_and_a_second_one_replaces_it`;
  `::the_forecast_uses_the_known_window_and_a_delta_follows_the_attachment` (0 turns → 28);
  `::a_context_larger_than_the_window_the_model_id_suggests_is_read_as_the_larger_one`.
- `crates/core/src/state/cost.rs::tests::estimate_since_the_last_saved_total`, `::tests::forecast`.
#### Shares
- `CostState` event (F-01/F-02 adapter `cost_state`); `Usage` event (F-03 `usage`).
- `since_saved`/`TokenSums` with F-61/F-18.
- `Cost.context_share` → F-17 (compaction notification, notify.rs); `Cost.total_usd` → F-16
  budget and Home's `cost_usd` (`hub.rs` `fill_followed`; only once `cost.saved` is set, issue 4: `tests/hub.rs::a_followed_session_whose_log_has_no_saved_cost_carries_no_cost`).
- `Compaction` event also → errors `compacted` (F-64).
#### Not covered
- Two models in one session: `since_saved` prices each at its own rate; only one model is in any fixture.
- A `cost-state` whose `modelUsage` lacks `costUSD` → estimate 0 (`cost.rs:53,62`); untested.
- Without a `model` attachment (an older Claude Code), `window` is still the guess: 1M as soon
  as context > 200k, and a 1M session under 200k shows the 200k window and a wrong forecast.
  Whether a real `[1m]` session writes the suffix in `identity.modelId` was seen only in the
  owner's context pane (2026-12-15), never in a fixture.
- Sidechain usage counts in `per_turn` and `unsaved` but not in `context` (`cost.rs:133-137`); untested.
- `Compaction` does not reset `per_turn`; correct; untested.
#### Findings for changes.md
- `AUTOCOMPACT_SHARE` is marked an unverified guess (`cost.rs:18-19`) and SPEC 12 sets the
  notification at 0.85 of the window; the forecast's "turns to compact" and the notification use
  different thresholds by design, but the 0.92 figure has no source. Nice to have: verify once
  against a real compaction (`preTokens` of the `compact_boundary`) and record it in DECISIONS.

<!-- BRD-1 -->
_BRD-1: Cost (`cost`) — instruments half (Gauge, Sparkline)_

#### Promise
SPEC 3.5 and the file header `instruments.tsx:1-4`: canvases drawn when their values, size or the theme shown change, never on a timer; colours from the theme's CSS properties. Review BRD-18 (`instruments.tsx:22-23`): the theme shown, not the one chosen. `docs/DECISIONS.md:468` (9.8: a sparkline's height is a block estimate; `height` prop).
#### Code (BRD)
- `lib/instruments.tsx:8` `colour(el, token)` — a token's computed value or `#888`.
- `lib/instruments.tsx:12` `useCanvas(draw, deps)` — a `MutationObserver` on `data-theme`, a `ResizeObserver` on the canvas, a draw effect on `[...deps, theme, size]` at `devicePixelRatio`; no context (tests) → nothing.
- `lib/instruments.tsx:64` `Gauge({share, marks})` — green/amber/red by 60 %/85 %, ticks at `marks`; `aria-label` "N %".
- `lib/instruments.tsx:106` `Sparkline({values, label, height})` — a line over `values` (max ≥ 1), the newest point marked.
- `test-setup.ts:5` — jsdom's `getContext` returns null so panes draw nothing in tests.
#### Tests (BRD)
- `lib/instruments.test.tsx` › "a gauge draws again when the theme shown or its size changes (BRD-18)" — a `data-theme` change → one more draw; a resize → one more.
#### Shares
- `document.documentElement.dataset.theme` with F-54 (`applyTheme` sets it).
- `useBoard.system`/`systemHistory` with F-74 (the system pane feeds `Sparkline`), the `cost` and `context` slices with F-67/F-73 (the cost pane's gauge and sparkline).
- `lib/fit.ts` `Block.h` estimates with F-46 (the sparkline's `height`).
#### Not covered
- `Sparkline` has no test (an empty `values`, one value with `step` 0, the newest-point marker).
- `Gauge`'s thresholds (0.6, 0.85) and the `marks` ticks: untested.
- `useCanvas` with no `ResizeObserver` (jsdom) skips the size watch (`:39`); the instruments test stubs one.
#### Findings for changes.md
- `lib/instruments.tsx:136` `values.join(",")` as a dep rebuilds a string of up to 120 numbers every render of the system pane (once a second). Negligible; nice to have (`values` identity from the store is already stable per sample).

<!-- PAN -->
#### Promise
Appendix D "cost" (tile: total cost; context gauge with forecast; full: per-model table,
tokens per turn sparkline, API vs wall time, lines added/removed); help/20-panes.md Cost
("62 % of today" with a daily budget, 9.10c; the two ticks at 85 % and 92 % and the amber
forecast, 9.11; ⬆ in the turns table, 9.12); DECISIONS 2026-12-02 9.8 (blocks by priority,
"…").
#### Code (PAN)
- `app/src/panes/cost/index.tsx:19-43` `Saved`, `TurnTokens`, `Cost`; :46 `AUTOCOMPACT_SHARE` 0.92; :48 `RECENT_TURNS` 25; :50-57 manifest — `timeline: false`, passive, `["cost","turns"]`, `tileThreshold {380,220}`; :59-64 `tokens`; :66 `useCost`; :69-73 `total` ("≈ $x" when `since_saved` ≥ $0.005).
- `:76-83` `useWarnAt` (`settings["notify.compaction_share"]`, default `COMPACTION_SHARE` 0.85); `:85-98` `Forecast` ("compaction is close" / "≈ N turns to auto-compact at this rate", amber past the warning); `:100-120` `Context` (tokens / window, %, "1M window" when `known_window` says so and "assuming a 1M window" when it is the guess, `Gauge` with marks at warnAt and 0.92).
- `:122-145` `Counters` — total · context % · "N % of today"; sends `spend` whenever `limit > 0` and the total moves.
- `:151-176` `Tile` — `fit(size, [total, context])`, `ShowsMore`.
- `:178-330` `Full` — "No cost data yet…" before data; blocks by priority (`total`, `context`, `models`, `spark`, `time`, `lines`, `turns`) through `fit(props.size, …)`; the `/cost` lines, the per-model table (`claude-` stripped), the output-tokens `Sparkline`, API/wall durations, lines added/removed, the newest 25 turns with calls, output, new ctx, prompt (60 chars) and the ⬆ mark.
- Keys handled: none.
#### Tests (PAN)
`app/src/panes/cost/cost.test.tsx`:
- › "tile: the saved total, then with usage the gauge and the forecast" (`TILE`).
- › "full: the /cost lines, models, context and tokens per turn" (`FULL`).
- › "by priority, as many blocks as fit; '…' when one is left out (9.8c)" (200×90, `TILE`, `FULL`, 1600×1000, 600×300).
- › "the title row shows today's share of the daily budget, only with one set (9.10c)" (`FULL`).
- › "the context bar marks the warning's threshold; the forecast turns amber past it (9.11)" (`FULL`).
- › "the per-turn table marks a costly turn (9.12)" (`FULL`, with `test/costly.ts`).
- 9.2 renderings: both.
#### Shares
- `cost`, `turns` slices with F-04/F-02; `settings["notify.compaction_share"]` with F-17/F-51; `settings["budget.day_usd"]` and the `spend` frame → `useBoard.spend` with F-16; `useCostly` with F-18; `Gauge`/`Sparkline` (`lib/instruments.tsx`) with F-74; `fit`/`ShowsMore` with F-46.
#### Not covered
- `c.saved == null` with `context > 0` (a session before Claude Code's first save): the total shows `money(total_usd)` from the estimate, models/time/lines blocks absent (`:205-208` gated on `s`). Not tested by title.
- `window > 200_000`: tested by › "a 1M window: known from the log's model line, or assumed from the size (issue 3)".
- A cost pane on sub s2 with a budget set: its `Counters` sends `spend` for the board (no `sub`), as main's does — two senders. Not tested.
#### Findings for changes.md
- `Counters` sends a frame (`cost/index.tsx:129-132`): a title-row component with a side effect; two cost panes (or main + s2) double the `spend` traffic. Nice to have (move the ask to the board when a budget is set).

### F-68 Tests (`tests`)

<!-- ADP/STA -->
_ADP/STA: Tests (`tests`) — Rust slice half_

#### Promise
SPEC 7.3 row `tests` (tool, passed, failed, failing names, trend); SPEC 6 example ("the tests
state detects a pytest run and records its counts"). Beyond SPEC: frameworks pytest, unittest,
jest, vitest, cargo, go, npm (`testruns.rs:14-28`); `skipped`, `errors`, `duration`, `parsed`,
`ok`, `is_error`, `duration_ms`.
#### Code (ADP/STA)
- `crates/core/src/state/testruns.rs:14-28` `RUNNERS`; `:30-50` the summary regexes.
- `crates/core/src/state/testruns.rs:54-78` `TestRun`, `ok()`; `:81-87` `detect`.
- `crates/core/src/state/testruns.rs:118-135` `parse_output` (npm tries pytest, jest, vitest);
  `:137-219` `unittest`, `pytest`, `jest`, `vitest` (20 names max), `cargo` (sums several
  result lines), `go`.
- `crates/core/src/state/tests.rs:14-32` `RunEntry`; `:36-40` `Tests` (Vec, pending by call id);
  `:52-86` `apply` — Bash call with a detected runner → pending; result → `RunEntry` upsert.
#### Tests (ADP/STA)
- `crates/core/tests/state/tests.rs::test_runs_from_commands` — mixed: one pytest run, 1 passed,
  ok; claims.jsonl has a run with 3 failed.
- `crates/core/tests/state/tests.rs::snapshot` (insta `tests`, claims.jsonl).
- `crates/core/src/state/testruns.rs::tests::detects_runners`, `::tests::parses_pytest`, `::tests::parses_others`.
#### Shares
- `detect`/`parse_output` with F-61 (`turns.rs:158-173`) and F-11 (claims watcher reads test outcomes).
- `RunEntry.call_id` → the commands pane jump (F-47).
#### Not covered
- A test command whose output was spilled (`persistedOutputPath`): `r.content` is the preview
  only, so the summary line may be missing → `parsed: false`, `ok: false` (`tests.rs:70-76`);
  untested; a real risk for long test logs.
- A Bash command with several lines where the runner is not on the first line: `detect` runs on
  the whole trimmed command (`testruns.rs:82`), fine; untested.
- `vitest` names capped at 20, `pytest` names uncapped; untested.
- `go` with `ok` lines only (no FAIL) → `passed` = package count, not test count; by design; untested.
#### Findings for changes.md
- `Tests.runs` is an uncapped `Vec` (`tests.rs:37`); see F-04. Nice to have.
- A spilled test output defeats the parser (above). Should fix or document: read the summary
  from the spilled file on demand, or parse `toolUseResult.stdout` (kept in `DATA_KEYS`) which
  may hold the full text when `content` is a preview. Verify first against a real spilled result.

<!-- PAN -->
#### Promise
Appendix D "tests" (failing test names; per-run detail); help/20-panes.md Tests (passed and
failed counts per run, the names of the failing tests); review PAN-9 (an old run's output read
from the log), PAN-15 (marks and a count).
#### Code (PAN)
- `app/src/panes/tests/index.tsx:18-39` `Run`, `Claim`; :42-43 `TREND` 30, `FAILING_SHOWN` 5; :45-51 manifest — passive, `["tests","findings","turns","events"]`, `tile: false`; :53-56 `useRuns`, `finished`, `bad`.
- `:58-68` `Trend` (█ per run, green/red); `:70-81` `Counters` ("P ✓ F ✗" of the last parsed run); `:83-114` `Head` ("last: N passed, M failed · R runs, G green", the trend, "last claim: unverified · … (heuristic)").
- `:117-127` `commandLine`, `tailOf` (`fullOutput(r.call_id)` — **no `sub`** — else `fetched`, last 30 lines); `:129-210` `Block` — framework, "◐ running" / counts / "✗ error" / "finished (no summary found)", duration, the command line, failing names (5, all when open), the tail when open; asks `onFetch` when open; `data-call`.
- `:212-218` `useClaim` (the newest `Claim` finding, only while its turn is the current one); `:220-328` `Full` — `useOldOutputs`; filter on framework+command+failing; `useFindCount` (what is drawn, the open run's tail included); `useNewDivider`; `useJump`; `sync`, `expand`, `copy` (command), `copy_more` (output, again without `sub`); `VirtualList` (`estimate 60`) with plain "turn N" bars.
- Keys handled: `sync`, `expand`, `copy`, `copy_more`.
#### Tests (PAN)
`app/src/panes/tests/tests.test.tsx` (`TILE` test 1; `FULL` the rest; fixture `claims`):
- › "at tile size: the full view, the head; the title's counter".
- › "full: head, a block per run with failing names, expand".
- › "full: the newest claim shows while its turn is the current one".
- › "the filter marks and counts what a run shows (PAN-15)".
- › "an old run opened reads its output from the log; Y copies it (PAN-9)".
- 9.2 renderings: both.
#### Shares
- `tests`, `findings`, `turns` slices with F-04/F-11; `events` ring via `fullOutput` and `useOldOutputs` with F-58/F-41/F-07; `useJump/useNewDivider/useFindCount` with F-47/F-48/F-49.
#### Not covered
- A tests pane on sub s2: `useOldOutputs.fetch` checks s2's ring with the right sub (`commands/data.ts:104, :110`) and, finding the result there, asks the log for nothing; `tailOf`/`copy_more` then read **main's** ring (`:123`, `:283`), find nothing, and `fetched` is never set — an open run's tail is `""` and `Y` copies `""` for every run whose output the board has. Not tested (every test is on main).
- No ↑/↓ stepping (`next_entry`/`prev_entry` not handled) unlike commands/diffs/errors/messages/turns. Not tested.
- `useClaim` picks the last `Claim` by array order, not by seq (`:216`); findings are in log order so fine.
#### Findings for changes.md
- **`fullOutput(r.call_id)` without the leaf's `sub`** (`tests/index.tsx:123` and `:283`; default `"main"` at `commands/data.ts:54`). On another subscription an open run shows an empty tail and `Y` copies "" whenever the board already holds the result (the fetch is skipped because s2's ring has it, the read looks in main's). Should fix: pass `useSubName()` as agents (`agents/index.tsx:151`) and commands do; and make `sub` a required argument.

### F-69 Tasks (`background`, task output)

<!-- ADP/STA -->
_ADP/STA: Tasks (`background`, task output) — Rust slice half_

#### Promise
SPEC 7.3 row `background` (background tasks and monitors); SPEC E.6 "Tasks live output" (last
40 lines of the last 256 KB; archive copy; only a path named by a `BackgroundStart`);
LOG_FORMAT §4.3, §6 (background agents, review LEAD-1). Beyond SPEC: `end_seq`, `end_turn`,
`events`/`last_event` for monitors, `moved`, a restarted task keeps its place (STA-13).
#### Code (ADP/STA)
- `crates/core/src/state/background.rs:10-49` `Task` (`tool_use_id` skipped on the wire).
- `crates/core/src/state/background.rs:53-67` `Background`, `running()`.
- `crates/core/src/state/background.rs:72-141` `apply` — start: replace in place or push; event:
  find by `task_id` else by `tool_use_id`; status/ended/end_seq/end_turn; summary; monitor
  events; exit code; output path if unknown.
- `crates/core/src/taskout.rs:14-48` `tail`, `output` (F-03).
- Adapter: `crates/core/src/adapter/claude/background.rs` (F-03).
#### Tests (ADP/STA)
- `crates/core/tests/state/background.rs::tasks_start_and_end` — failed, exit 2, label, output path,
  running 0; insta `background`.
- `crates/core/tests/state/background.rs::a_notification_for_an_unknown_task_changes_nothing`.
- `crates/core/tests/state/background.rs::a_restarted_task_keeps_its_place`.
- `crates/core/tests/state/background.rs::a_background_agent_runs_until_its_notification` —
  agents.jsonl lines 5–10: running → completed/failed; foreground agents are no tasks.
- `crates/core/src/taskout.rs::tests::the_last_lines_the_archive_and_nothing`.
#### Shares
- `BackgroundStart`/`BackgroundEvent` events (F-03).
- `Task.output_path` → `taskout::output` via `hub.rs:977` (`task_output` request, F-28) and the
  recorder's copy of task files (F-19, step 1.8).
- `Task.status` change → "background task ended" notification (F-14, notify.rs) and the tray (F-32).
#### Not covered
- A `BackgroundEvent` with a status for a *completed* task arriving again (duplicate
  notification) overwrites `ended`/`end_seq`; untested.
- A monitor event after the monitor was stopped → `events` still increments; untested.
- A `TaskStop` for an unknown task → nothing; untested.
- `output_path` from a notification replaces nothing when the start had one (`background.rs:134-136`); untested.
- Tasks of a sidechain agent: no sidechain field on `Task`; untested.
#### Findings for changes.md
- `Background.tasks` is an uncapped `Vec` with linear lookup (`background.rs:54,100,113-115`);
  see F-04. Nice to have.

<!-- PRO -->
_PRO: Tasks (`background`, task output) (hub half)_

#### Promise
PROTOCOL.md `task_output{sub, task_id}` → `task_output{sub, task_id, lines[≤40], note}` (from the last 256 KB of the file its log line named, or the archive's copy); phase 9.2b notice (F-14).
#### Code (PRO)
- `hub.rs:956-985` `handle` `TaskOutput` — only a task in `state().background.all()` of the sub's follower (unknown sub or task → no answer, so no path from the client is ever read); `named` = the task's `output_path`; `archived` = `<archive>/<session>/tasks/<file name>`; `taskout::output(named, archived)` → `(lines, note)`.
- `crates/core/src/taskout.rs:28` `fn output` (STO/FOL's) — the reading.
- `frames.rs:310-315` `ClientFrame::TaskOutput`, `frames.rs:677-686` `ServerFrame::TaskOutput`.
#### Tests (PRO)
- `tests/hub.rs::a_task_output_is_read_from_the_file_its_log_line_named` — `bg1` → `["compiling", "linking"]`, note `""`; `../etc` (not a task of the session) → no answer.
- `notify.rs::tests::a_background_task_that_ends_notifies_once` — the notice (F-14).
#### Shares
- `State.background` (`state::background::Task.task_id`, `output_path`) with F-03/F-04/F-69's slice; `<archive>/<session>/tasks/` with F-19 (`Recorder::copy_task_outputs`); `follower_for` (F-28).
#### Not covered
- The file read (up to 256 KB) happens under the hub lock (hub.rs:977); untested for a slow disk/network file.
- A task's `output_path`: only a file whose name ends in `.output` is read (issue 24: `tests/hub.rs::a_task_output_is_never_read_from_a_file_that_is_not_an_output_file`, above); among those a relative path or a symlink outside the project is still the log's word, not checked; not documented.
- `note` variants ("(archived copy)", "(no output yet)") untested through the hub.
#### Findings for changes.md
- `hub.rs:977` file read under the lock (small, bounded; listed).

<!-- PAN -->
#### Promise
Appendix D "tasks" (all tasks; output live; finished and failed toggles); E.6 "Tasks live
output" (last 40 lines of the last 256 KB, once a second only while expanded and visible,
`task_output {sub, task_id}`); E.1.3 row (the task the clicked line started/ended is
scrolled to and flashed even if hidden; else every task running during the turn; never
scrolls for a turn-only selection); help/20-panes.md Tasks (`d`, `x`, `c` clears finished
and failed, the title counts running and uncleared failures).
#### Code (PAN)
- `app/src/panes/tasks/index.tsx:18-37` `Task`; :39-41 `EMPTY`; :43-50 manifest — `timeline: false`, passive, `["background","status"]`, `tile: false`; :53-57 `state()` (running/completed/failed/stopped); :59 `useTasks`; :62-72 `useNow` (a 1 s tick only while Claude works); :74-79 `elapsed`.
- `:81-111` `Head` — state glyph and words, "turn N · elapsed", label or first command line, "monitor"/"agent", "moved to background after the 2-min timeout".
- `:113-128` `Counters` — "N ◐ M ✗" (failures not in `seen`).
- `:130-312` `Full` — `d`/`x`; `useAck("tasks")`; the output poll (`:147-153`: `task_output {sub, task_id}` at once and every second while `open && visible`); `expand` toggles the cursor's or the newest task; the selection effect (`:164-190`: exact by `seq`/`end_seq` → `scrollIntoView`, else every task `during` the turn; flash 1.5 s); `shown` keeps exact hits, running ones, and finished/failed per `d`/`x` and `seen`; `useFindCount`; `c` acks the non-running shown; the summary line; task blocks (not virtualised) with command, last event, summary, "N events", and the open task's "── last N lines of <file> <note>" + lines.
- Keys handled: `toggle_done`, `failures_only`, `expand`, `ack`.
#### Tests (PAN)
`app/src/panes/tasks/tasks.test.tsx` (`TILE` test 1; `FULL` the rest; fixture `web.json`):
- › "at tile size: the full view, the running task; the title's counter".
- › "full: running by default, failed on x, the event and the summary".
- › "a task says the turn it started in (the owner, 2026-12-01)".
- › "c clears the failed task from the screen; the running one stays (2026-12-01)".
- › "the counter counts the marks: name, the command's first line, the last event (PAN-6)".
`app/src/panes/tasks/output.test.tsx` › "a double-click shows the task's output, read every second while open and visible" — the frame `{type:"task_output", sub:"main", task_id:"mon1"}`, 4 asks over 3 s, none while `windowVisible` is false, none after closing (900×600).
`app/src/panes/tasks/tasks39.test.tsx` › "a selection landing on a task whose id holds a quote scrolls to it (issue 39)" — the pane is still drawn (the selector built from the id threw; `index.tsx` now `CSS.escape`).
`app/src/linking.test.tsx` › "tasks: the task a clicked line started flashes, even when finished ones are hidden".
- 9.2 renderings: both.
#### Shares
- `background` slice with F-03; `status.state` with F-05; `task_output` frame → `SubState.taskOutput` with F-28/F-30 (the server's 256 KB / 40-line limits); `ack:tasks:<session>` with F-24; `Task` type exported to F-78 (agents); `useFindCount` with F-49.
#### Not covered
- Polling after the leaf is hidden: `props.visible` false ends the interval (`:148`) — tested through `windowVisible`, not through a zoom-away.
- Polling when the leaf's `sub` changes without remount: the effect deps (`:153`) omit `sub`, so the old sub's id keeps being polled until `open` or `visible` changes. See F-47 Findings.
- `expand` on a task hidden by `d`/`x`: `cursor` can point at a task no longer in `shown`; toggling opens it but nothing renders until it is shown again. Not tested.
- A task whose `output_path` is null (Agent kind): the server's `note` says what; the pane shows "── last 0 lines …". Not tested.
#### Findings for changes.md
- Fixed (changes.md B10): `expand` opens the task a selection landed on first, else the one clicked, else the newest (`tasks/index.tsx:170-175`). No test presses Enter after a jump from commands.
- The list is not virtualised (`:257`); a session with hundreds of background commands renders them all, each with `<pre>` blocks. Nice to have.

### F-70 Web (`web`)

<!-- ADP/STA -->
_ADP/STA: Web (`web`) — Rust slice half_

#### Promise
SPEC 7.3 row `web` (WebFetch and WebSearch calls); LOG_FORMAT §5 (`url, code, bytes,
durationMs` / `query, results, durationSeconds`). Beyond SPEC: `host`, `hits` (first 5
title/url pairs), status via `CallStatus`, duration from data else from log timestamps.
#### Code (ADP/STA)
- `crates/core/src/state/web.rs:11-13` `WEB_TOOLS`, `SHOW_RESULTS`; `:17-40` `WebEntry`; `:44-53` `Web`.
- `crates/core/src/state/web.rs:56-60` `host`; `:62-80` `hits` (from `results[].content[].{title,url}`).
- `crates/core/src/state/web.rs:85-126` `apply` — call → entry with target/host; result → status,
  duration (`durationMs` | `durationSeconds`×1000 | log duration), code, bytes, hits.
#### Tests (ADP/STA)
- `crates/core/tests/state/web.rs::fetches_and_searches` — host, 200, 5120 bytes, 340 ms, Ok;
  search target, 1500 ms, 1 hit; insta `web`; `host("http://a.b:8080/x?y")`.
#### Shares
- `ToolResult.data` web keys (F-03 `DATA_KEYS`); `result_status` (F-04).
- `web.jsonl` fixture exists but only the risk/secret tests may use it (not read here).
#### Not covered
- A WebFetch error (`is_error`) → status Error, `code`/`bytes` None; untested.
- `results` as a flat list of `{title,url}` (not grouped under `content`) → no hits
  (`web.rs:66-69`); depends on Claude Code's shape; untested.
- A URL without scheme or with userinfo (`user@host`) → `host` includes `user@`; untested.
- A `WebSearch` result whose `durationSeconds` is huge or negative → `as u64` saturates; harmless; untested.
#### Findings for changes.md
- `Web.entries` uncapped and linear lookup (`web.rs:45,108`); see F-04. Should fix (cheap: `Keyed`).

<!-- PAN -->
#### Promise
Appendix D "web" (every fetch and search with links); help/20-panes.md Web; review PAN-12
(only http(s) addresses are links).
#### Code (PAN)
- `app/src/panes/web/index.tsx:19-31` `WebEntry`; :34-35 `SHOW_RESULTS` 5, `FAILED`; :37-43 manifest — passive, `["web"]`, `tile: false`; :45 `useWeb`; :48-69 `outcome` ("HTTP 200 · 17.8KB · 640ms", "✗ failed", "◐ running", "3 results · 1.4s"); :71-74 `Counters` (count).
- `:76-134` `Block` — "fetch <a>" / "search “query”", the outcome, hits as links (5, all when open), "… N more · Enter"; `data-call`.
- `:136-239` `Full` — filter on tool+target+hits; `useFindCount` (target + listed titles); `useNewDivider`; `useJump`; `sync`, `expand`, `copy` (target), `copy_more` (title url per line); "No web calls yet"; `VirtualList` (`estimate 44`) with "turn N" bars.
- Keys handled: `sync`, `expand`, `copy`, `copy_more`.
#### Tests (PAN)
`app/src/panes/web/web.test.tsx` (`TILE` test 1; `FULL` the rest; fixture `web.json`):
- › "at tile size: the full view, the fetch with its link; the count".
- › "full: fetches with links, searches with results; click selects".
- › "the counter counts the marks: the query and the results listed (PAN-6)".
- › "only http(s) addresses from the log are links; others are plain text (PAN-12)".
- 9.2 renderings: both.
#### Shares
- `web` slice with F-04; `linkProps`/`webLink` (`lib/links.ts`) → `shell open_url` with F-30/F-33; `useJump/useNewDivider/useFindCount` with F-47/F-48/F-49.
#### Not covered
- A WebFetch with `code >= 400` is red (`:59`) but not in `FAILED`, so no `bad` class: not tested.
- No ↑/↓ stepping. Not tested.
#### Findings for changes.md
- None.

### F-71 Git (`git`)

<!-- ADP/STA -->
_ADP/STA: Git (`git`) — Rust slice half_

#### Promise
SPEC 7.3 row `git` (branch, uncommitted files, commits this session; read-only `git`
commands); CLAUDE.md "Git commands in the code are read-only". Beyond SPEC: `ahead`/`behind`,
`dirty_count` with `MAX_DIRTY` 1,000 (Claude's files first; STA-2), `MAX_COMMITS` 50,
`GIT_TIMEOUT` 10 s with kill, `GIT_OPTIONAL_LOCKS=0`, `core.fsmonitor=false`,
`core.hooksPath=/dev/null` (STA-14), `GitRead` for a worker thread (PRO-6), `since` = the
session's first event timestamp.
#### Code (ADP/STA)
- `crates/core/src/state/git.rs:18-22` constants; `:26-46` `Dirty`, `Commit`; `:50-75` `Git`.
- `crates/core/src/state/git.rs:78-93` `command` — the safe git invocation.
- `crates/core/src/state/git.rs:97-125` `output_within` — stdout on a thread, kill past the limit; `:127-134` `git`.
- `crates/core/src/state/git.rs:140-164` `GitRead`, `read`; `:170-203` `read_status`
  (porcelain v2 `-z`, renames consume the old path); `:206-229` `read_commits` (`--since`, shortstat).
- `crates/core/src/state/git.rs:238-272` `refresh`, `apply_read` — not a repo; branch; ahead/behind;
  dirty with `claude` mark, sort and truncate; commits.
- `crates/core/src/state/git.rs:278-318` `apply` — `since` from the first event; pending Bash/edit
  calls; prompt retain; result → `changed` set and mark dirty rows.
#### Tests (ADP/STA)
- `crates/core/tests/state/git.rs::branch_dirty_files_and_commits`, `::not_a_repository`,
  `::refresh_never_rewrites_the_index`, `::a_staged_rename_is_one_row_even_of_a_non_ascii_file`,
  `::paths_with_spaces_and_every_kind_of_entry`, `::ahead_and_behind_the_upstream`,
  `::a_refresh_runs_no_program_the_repository_names` (unix), `::a_thousand_dirty_files_at_most`,
  `::commits_since_the_session_started_and_unicode_paths`.
- `crates/core/src/state/git.rs::tests::a_command_past_its_limit_is_killed` (unix).
#### Shares
- `GitRead::read` on a worker and `git.apply_read` / `git.since` in `protocol/hub.rs:1840-1860`
  (F-28; refresh after a tool result, at most every `GIT_EVERY`).
- `meta().cwd` as the root (`hub.rs:1849`; F-02).
- `diffs_for`/`is_file_change`/`normalize` (F-60, F-61, F-66).
#### Not covered
- `since` is the first *event's* ts (`git.rs:279-281`), not `SessionMeta.started`; a log whose
  first lines have no events but a timestamp differs by those lines; untested.
- A git `status` that fails (not `success()`) → empty status, `branch` unchanged, `ok` true
  (`git.rs:171`); untested.
- A detached HEAD (`# branch.head (detached)`) → branch "(detached)"; untested.
- A `u` (unmerged) record and a `2` record's path parsing: only `1`, `2`, `?` are exercised.
- Windows paths: `normalize(format!("{top}/{path}"))` with a `C:\` top; untested here (CI runs
  Windows; the git tests run there).
- A repository whose `cwd` is a subfolder: `-C root` with paths relative to `top`; covered by
  `rows()` only for `/repo/` suffix matching.
#### Findings for changes.md
- `read_status` treats a failed `git status` as an empty tree (`git.rs:171`, `unwrap_or_default`):
  the pane then shows "clean" with the previous branch. Nice to have: keep `ok=false` with an error.

<!-- PAN -->
#### Promise
Appendix D "git" (tile: branch; uncommitted count with Claude's marked; commits this session;
full: file list; commits); help/20-panes.md Git (read-only); review STA-2 (`dirty_count` past
the 1,000-row cap), PAN-11 (lists show 3 rows at least and scroll).
#### Code (PAN)
- `app/src/panes/git/index.tsx:11-32` `Dirty`, `Commit`, `Git`; :35 `dirtyCount`; :38 `DIRTY_SHOWN` 80; :40-47 manifest — `timeline: false`, passive, `["git","session"]`, `tileThreshold {360,200}`; :49 `useGit`; :52 `shortStat`; :60-63 `rel`; :66-70 `clock`; :73-86 `Branch` (↑ahead ↓behind).
- `:88-94` `Counters` ("N uncommitted" / "clean", nothing when `!ok`); `:96-124` `Tile` ("reading git…", the error or "not a git repository", branch, "N uncommitted · M ✎ claude" or "clean", "N commits this session").
- `:130-205` `Full` — blocks `branch` / `dirty` (min 3 rows) / `commits` (min 3 rows) through `fitHeights`; the uncommitted list (80 rows, "… N more", `??` dim, "✎ claude"); the commits (hash, HH:MM, subject 90 chars, `shortStat`).
- Keys handled: none.
#### Tests (PAN)
`app/src/panes/git/git.test.tsx`:
- › "tile: a folder that is not a repository says so" (`TILE`).
- › "tile and full for a repository" (`TILE`, `FULL`).
- › "a capped list counts every uncommitted file (review STA-2)" (`TILE`, `FULL`).
- › "26 uncommitted files: the list scrolls and the commits still show (PAN-11)" (900×600).
- 9.2 renderings: both.
#### Shares
- `git` slice with F-04 (the core's read-only git commands); `session.cwd` with F-05; `fitHeights`/`ShowsMore` with F-46.
#### Not covered
- `g.ok === false` with an `error` text (not a repo vs git missing): the text shows; not tested beyond "not a repository".
- The tile ignores `size` (no fit): below 360×200 but very short it overflows. Not tested.
#### Findings for changes.md
- None.

### F-72 Timeline (`timing`)

<!-- ADP/STA -->
_ADP/STA: Timeline (`timing`) — Rust slice half_

#### Promise
SPEC 7.3 row `timing` (per turn: thinking time, tool time by kind, gap). Beyond SPEC:
`WAIT_CAP_MS` 30 min, kinds `model|bash|edit|read|web|other`, `start_ms`/`end_ms` epoch ms.
#### Code (ADP/STA)
- `crates/core/src/state/timing.rs:13` `WAIT_CAP_MS`; `:16-24` `tool_kind`.
- `crates/core/src/state/timing.rs:28-51` `TurnTime`, `refresh` (model = total − tools).
- `crates/core/src/state/timing.rs:55-66` `Timing`; `:71-110` `apply` — events without a
  parseable ts ignored; prompt closes the last turn's `waiting_ms` and clears pending calls;
  other events extend `end_ms`; call/result pairs add tool time.
#### Tests (ADP/STA)
- `crates/core/tests/state/timing.rs::where_the_time_went` — kinds sum to the turn; bash > 0;
  model present; waiting > 0; insta `timing`.
#### Shares
- `parse_ms` from the adapter (`adapter/claude/time.rs`; F-01).
- `TurnTime` per turn keyed like `TurnStats` (F-61) for the timeline pane.
#### Not covered
- Events before the first prompt (turn 0) are ignored (`timing.rs:92-94`); untested.
- A call whose result comes after the next prompt loses its tool time (cleared at
  `timing.rs:89`) and the time lands in "model" of the old turn; untested.
- Overlapping calls (parallel tool use): tool time is summed per call, so `by_kind` can exceed
  the turn and `model` saturates to 0 (`timing.rs:49`); untested; by design of the reference.
- A gap > 30 min capped; untested.
#### Findings for changes.md
- `end_ms` moves on any timestamped event, including `Usage`, `Notice`, `Compaction`
  (`timing.rs:95`), while `turns.extend_end` counts only call/result/answer (`turns.rs:209-218`):
  the two slices can disagree on a turn's end. Nice to have (align the rule, or document).
- Fixed (issue 38): a call still running when a queued prompt starts the next turn keeps its tool time (`timing.rs` `calls` holds each call's turn and is cut by `still_pending`, no longer cleared at every prompt): `tests/state/timing.rs::a_call_running_when_a_queued_prompt_starts_the_next_turn_keeps_its_time`.
- Fixed (issue 39): that fix gave every running call the time up to the old turn's end at the prompt, also a call that never gets a result. The prompt now only keeps the calls; when the result comes, the turn before gets the call's time up to its end (and is sent again) and the current turn the time since its prompt. `tests/state/timing.rs::a_call_whose_result_never_comes_adds_no_tool_time` — two calls at second 2, one result at second 10, text until second 50: 8 s of tools and 42 s of model (56 s of tools and no model time before). The issue 38 test still passes; no snapshot changed.

<!-- PAN -->
#### Promise
Appendix D "timeline" (one bar per turn: thinking, tool time by kind, gap); help/20-panes.md
Timeline (and "Timeline and history have no filter"); E.1.3 row (the turn's bar).
#### Code (PAN)
- `app/src/panes/timeline/index.tsx:15-21` `TurnTiming`; :24 `KINDS` (model, bash, edit, read, web, other); :26-32 manifest — passive, `["timing","turns"]`, `tile: false`; :34-35 `useTiming`, `span`.
- `:38-63` `Bar` — segments per kind as a share of the turn's work, the wait segment, a title "X working, Y waiting"; `:66-82` `Legend` (time per kind, "waiting for you").
- `:84-142` `Full` — previews from `turns`; `scale` = the longest turn; `useNewDivider`; `useJump`; "No turns yet"; the head ("claude X · you Y · N turns" + legend); `VirtualList` (`estimate 22`) rows with number, duration, bar, preview; a click selects `{turn}` and pauses.
- Keys handled: none. `props.filter` is not read.
#### Tests (PAN)
`app/src/panes/timeline/timeline.test.tsx`:
- › "at tile size: the full view, one row per turn" (`TILE`).
- › "full: totals, a legend, one bar per turn scaled to the longest; click selects" (`FULL`).
- 9.2 renderings: both.
#### Shares
- `timing`, `turns` slices with F-04/F-02; `useJump/userTop/useNewDivider` with F-47/F-48.
#### Not covered
- A filter typed in the pane (if the frame opens the box): nothing changes and no count is set (`setFound` never called → no counter, by `types.ts:45-47`). Right by help; whether `/` opens the box is BRD's.
- `waiting_ms` longer than the longest turn: `wait` is clamped to `100 - work` (`:41`). Right.
#### Findings for changes.md
- None.

### F-73 Context (`context`, skipped)

<!-- ADP/STA -->
_ADP/STA: Context (`context`, skipped) — Rust slice half_

#### Promise
SPEC 7.3 row `context` (model, modes, MCP servers, skills, instructions, agents); LOG_FORMAT §11
(the seven attachment types, `mode`, `permission-mode`); "Drift detection" (a line under
environment; the board reads `errors.drift`). Beyond SPEC: `model_id`, `skills_used` (first-use
order), `environment` key: value lines (no scratchpad path), `secrets` count.
#### Code (ADP/STA)
- `crates/core/src/adapter/claude/context.rs:9-44` `from_attachment` — model, skill_listing,
  invoked_skills, mcp_instructions_delta, agent_listing_delta, instructions, environment.
- `crates/core/src/adapter/claude/context.rs:47-54` `from_state_line`; `:56-73` `model`
  (marketing name, else id); `:75-119` `names`, `skill_names`, `instruction_files`
  ("path (type)"), `environment` (plain values only).
- `crates/core/src/state/context.rs:13-36` `Context`; `:41-69` `apply` — Secret finding → secrets+1;
  ContextInfo by kind (sets replaced; mcp/agents as add/remove sets; skills_used appended once).
- `crates/core/src/model.rs:308-343` `ContextKind`, `ContextInfo`.
#### Tests (ADP/STA)
- `crates/core/tests/adapter_part3.rs::context_events` — all nine kinds, environment without
  scratchpad, a `date` attachment makes nothing, 10 infos.
- `crates/core/tests/state/context.rs::what_claude_has_loaded` — model/id, mode/permission, mcp
  after removal, skills 2, skills_used deduplicated, environment; insta `context`.
- `crates/core/tests/state/findings.rs::findings_are_listed_with_their_turn` — `context.secrets` 1.
#### Shares
- `ContextInfo` from `mode`/`permission-mode`/attachments (F-01); `FindingKind::Secret` from F-10.
- `Errors.drift` is the "log format" line (F-64); the context pane shows it from the errors slice.
- `Context.model` → the strip/Home model label (F-43).
#### Not covered
- A `model` attachment with neither `marketingName` nor `modelId` → `None`, no event
  (`context.rs:66`); untested.
- An `instructions` attachment with an empty `files` list → no event (`:35`); untested.
- An `mcp_instructions_delta` naming a server in both added and removed → added then removed →
  absent; untested.
- Environment values that are floats or nested objects are dropped (`:115`); untested.
#### Findings for changes.md
- None.

<!-- PAN -->
#### Promise
Appendix D "context" (tile: model, mode, MCP count, skills used; full: full lists);
help/20-panes.md Context; DECISIONS 2026-12-02 9.8 (sections by priority, "…"); review
PAN-11 (3 rows at least, scroll).
#### Code (PAN)
- `app/src/panes/context/index.tsx:11-23` `Context`; :26 `SKILLS_SHOWN` 40; :28 `LOOSE` (auto, bypassPermissions → amber); :30-37 manifest — `timeline: false`, passive, `["context"]`, `tileThreshold {360,200}`; :39 `useContext`; :42 `tilde`; :44-60 `Head` (model, id, mode, permissions).
- `:62-80` `Tile` — "nothing loaded yet", the head, "N MCP servers · M skills", "used: …"/"no skill used yet".
- `:86-115` `Section` (title, rows or "none", scrolls in its height); `:117-208` `Full` — `skipped` total from `s.skipped`; skills capped at 40 with "… N more"; environment rows plus "secrets in this log: N (errors pane; export with redaction)" and "parser: N unknown shapes"; blocks `head`, `mcp`, `used`, `memory`, `agents` (agents + environment), `skills` through `fitHeights`; drawn in the fixed order head, MCP, instructions, skills used, skills available, agents, environment.
- Keys handled: none.
#### Tests (PAN)
`app/src/panes/context/context.test.tsx`:
- › "tile: mode from the recorded frames; model, MCP and skills when loaded" (`TILE`).
- › "full: every section, home as ~, secrets and unknown shapes" (`FULL`).
- 9.2 renderings: both.
#### Shares
- `context` slice with F-04; `SubState.skipped` with F-01 (also read by F-64); `fitHeights`/`ShowsMore` with F-46.
#### Not covered
- The priority order (`mcp` before `memory` before `used`…) vs the drawn order: a size where `used` fits but `memory` does not shows skills used above the missing memory section; the test covers the full set only.
- `c.secrets` > 0 line: tested by title ("secrets and unknown shapes").
#### Findings for changes.md
- The local hook is named `useContext` (`context/index.tsx:39`), shadowing React's; nothing imports React's here, but a future edit that does will be surprised. Nice to have (rename).

### F-74 System (`system` samples)

<!-- PAN -->
#### Promise
Appendix D "system" (tile: CPU and memory gauges; Claude's CPU and RSS; full: per core,
swap, load, sparklines); help/20-panes.md System (Claude's CPU as a share of the whole
machine); DECISIONS 2026-12-02 9.8 (sparklines grow with the pane, blocks by priority); SPEC
"samples only while a system pane is on screen" (the shell's `system_on`, BRD/SYS).
#### Code (PAN)
- `app/src/panes/system/index.tsx:14-20` `Sample`; :22-29 manifest — `timeline: false`, passive, slices `["system"]`, `tileThreshold {360,200}`; :33-42 `claudeCpu` (per-core share), `cpu`, `share`, `pct`; :44-46 `useSample` — `useBoard((s) => s.system)` (board-level, not the sub).
- `:49-64` `Gauges` (CPU, memory); `:67-76` `ClaudeRow` ("N % CPU · RSS"); :79-80 `ROW`, `SUB`.
- `:82-97` `Tile` — "waiting for the first sample…", `fit(size, [gauges, claude])`.
- `:100-101` `sparkHeight` (h/8, 28–160 px); `:103-193` `Full` — `useBoard.systemHistory`; blocks `gauges`, `claude`, `swapload`, `cores` (height by columns), `sparks` (3 × height) through `fit`; swap gauge, load averages, per-core gauges, "last N s" sparklines of CPU, memory, Claude's CPU.
- Keys handled: none.
#### Tests (PAN)
`app/src/panes/system/system.test.tsx`:
- › "tile: CPU and memory gauges, Claude's CPU and memory" (`TILE`).
- › "full: per core, swap, load and the history" (`FULL`).
- › "samples are asked for only while a system pane is on screen" (the shell's `system_on`; sizes at :99).
- › "full: the sparklines grow with the pane (9.8b)" (`FULL` vs 1600×1000).
- › "by priority, as many blocks as fit; '…' when one is left out (9.8c)" (200×90, `TILE`, `FULL`, 1600×1000, 500×260).
- 9.2 renderings: both.
#### Shares
- `useBoard.system` / `systemHistory` and the `system_on` frame with F-31 (the server's sample) and F-41 (the store's board-level fields); `Gauge`/`Sparkline` with F-67; `fit` with F-46.
#### Not covered
- Two system panes (main and s2): both read the one board sample — right, the machine is one. Not tested.
- `cpu_per_core` empty (a sandboxed server): `cpu` 0, `claudeCpu` = raw (`:33-39`). Not tested.
#### Findings for changes.md
- The manifest's slice name `"system"` is not in `SLICES` (`store/types.ts:228-242`); the edge/unread logic reads `s.changed["system"]` on the *sub*, while the data is board-level. Whether `changed.system` is ever set is STA/BRD's; if not, the system pane's edge never lights. Hand-off (see below).

### F-75 Notes pane

<!-- PAN -->
#### Promise
Appendix D "notes" (tile: the last entry's first line; bookmark count; full: editor;
timestamped entries; bookmarks); help/20-panes.md Notes (`Ctrl+n`); DECISIONS 2026-12-05
additions 5 / review PAN-1, PAN-27 (`notes_set` carries `session`; a switch drops the edit).
#### Code (PAN)
- `app/src/panes/notes/index.tsx:17` `SAVE_AFTER_MS` 1000; :19-26 manifest — `timeline: false`, passive, `["session"]`, `tileThreshold {380,220}`; :29-33 `stamp` ("## HH:MM · turn N"); :36-44 `useTurn` (the highest key of `turns.order`, else `meta.turns`).
- `:46-65` `Tile` — "No notes yet", the last `## ` head and the line after it, "N bookmarks".
- `:67-181` `Full` — `text`/`state` ("saved"/"saving…"); `editFor` = the session the edit was typed for; the server's text replaces ours unless editing, and a session change drops the edit (`:84-91`); the 1 s autosave sends `notes_set {sub, session, text}` only while `editFor === session` (`:92-100`); `change`, `newEntry` (appends a stamp, focuses the end); `Ctrl+n` both as `usePaneKey("new_entry")` and inside the textarea's `onKeyDown` (board keys skip text fields); blocks `editor` / `marks` through `fit`; the bookmarks list (`markList`, a click selects `{turn, seq: line}`), or "bookmarks: none yet (b on a turn; B jumps to the next)".
- Keys handled: `new_entry`.
#### Tests (PAN)
`app/src/panes/notes/notes.test.tsx`:
- › "tile: the last entry's first line and the bookmark count" (`TILE`).
- › "full: the saved notes, autosave a second after typing, the notes are asked for" (`FULL`).
- › "full: Ctrl+n adds a timestamped entry; bookmarks are listed and select" (`FULL`).
- › "a switch inside the save window writes nothing to the new session (review PAN-1)".
- › "what was typed in the last second is saved when the editor goes away (issue 35)" — type, 500 ms, the pane swapped: one `notes_set` with the text, none later (`index.tsx` `unsaved`, sent at unmount only while the board still shows that session; the two switch tests below keep it from saving after a switch).
- › "a session switch during the autosave saves the text to neither session (PAN-25)".
- › "with no database the editor says the notes cannot be read, not loading… (issue 39)" — a `no_store` error and no `notes` frame: the head says "notes cannot be read" (it said "loading…" for good); the editor stays read-only. `index.tsx` `noStore`: any `no_store` among the board's newest errors counts while the notes have not come, since the error names no subscription and no request (the review of 2026-12-22, 7).
- 9.2 renderings: both.
#### Shares
- `SubState.notes`, `marks`, `markList` and the `notes_set` frame with F-23 (STO/PRO: `wrong_session` refusal); `turns.order` (undeclared) with F-02; `useUi.keys` hints with F-50; `select({turn, seq})` with F-47.
#### Not covered
- Two notes panes on the same session typing at once: each has its own `text`; the last autosave wins and the other's editor is replaced on the next `notes` frame (`:90`). Not tested.
- A `notes` frame arriving while editing: ignored until the save (`editing.current`), then the server's newer text replaces the local one only if a new frame arrives. Not tested.
- The textarea's own `Ctrl+n` and the pane key both call `newEntry` — if a board key ever reaches the textarea too, a double entry. Not tested.
#### Findings for changes.md
- Manifest declares `["session"]` but the pane reads `turns` (`notes/index.tsx:38`) for the stamp and `notes`/`marks` (not slices). Declaring `turns` would light the edge on every turn, which is wrong for notes; the current declaration is the better of two imperfect choices — document it. Nice to have.

### F-76 History pane (a file's versions across sessions)

<!-- PRO -->
_PRO: History pane: a file's versions across sessions (hub half)_

#### Promise
PROTOCOL.md `file_history{sub, path, limit?}` → `file_history{sub, path, rows}` newest session first, the sub's own session left out; `file_change{sub, session, call_id, path}` → `file_change{…, files[], note}` (a history row's diff rebuilt from the archived log; a note when the log is gone or the change is not in it).
#### Code (PRO)
- `requests.rs:272-287` `FileHistory` — `own = sub_session(sub)` (None when the sub has no session: nothing excluded); `search::history(db, Some(path), None, own, min(limit or 50, 500))` → rows.
- `hub.rs:916-955` `handle` `FileChange` — `safe_id(session)` else nothing found; `store::change::change(<archive>/<session>.jsonl, call_id, path)` (reads the archived log, under the lock); note "the session's log is gone; only the index remembers this change" / "the change is not in the log any more" / `""`; each diff with `added`/`removed` counts.
- `frames.rs:226-246` the two client frames; `frames.rs:724-747` the two replies.
#### Tests (PRO)
- `tests/hub.rs::requests_read_and_write_the_store` — `file_history` of the own session's file → `rows []`.
- `tests/hub.rs::a_change_from_an_archived_session_is_rebuilt_for_the_history_pane` — `toolu_edit1` → `added 1`, hunk line `-print('helo')`, note `""`; session `nope` → the "log is gone" note; `../s1` → `files []`.
#### Shares
- `store::search::history` with F-21/F-22 (the `changes` index); `store::change::change` with F-60/F-66 (the diffs' `FileDiff` shape, `value(&d)`); `safe_id` (F-28); `<archive>/<id>.jsonl` with F-19.
#### Not covered
- `file_change` for an unsafe id answers with `files []` and the "log is gone" note rather than `bad_frame`: not documented.
- `file_history` with rows from a session being recorded now: the index is live; fine, untested.
#### Findings for changes.md
- Fixed (changes.md B18): `file_change` is answered off the hub's lock, as `file_diff` is (`hub.rs:487-493` in `Hub::receive`: the app's folder is taken under the lock, the archived log read after it is dropped). No test holds the hub meanwhile.

<!-- PAN -->
#### Promise
Appendix D "history" (table; a row opens the diff); E.1.3 (follows the file selection; Enter
on a row shows the change's diff inline, read from that session's archived log; "the
session's log is gone; only the index remembers this change" via the server's note);
help/20-panes.md History.
#### Code (PAN)
- `app/src/panes/history/index.tsx:18-29` `Change`; :31-38 manifest — `timeline: false`, passive, `["files","session"]`, `tile: false`.
- `:41-52` `useFile` — `s.selection.file`, else the newest changed touched file; `:55-65` `useHistory` — sends `file_history {sub, path, limit: 50}` when the file, visibility or connection changes; returns `s.fileHistory.rows` when its `path` matches.
- `:74-159` `Full` — "No file selected or changed yet"; "looking… (the history needs recording on)" / "no other session changed it" / the table (date, project, turn, +/−, prompt 80 chars); a click or `expand` sends `file_change {sub, session, call_id, path}` and the reply (`s.fileChange`) is drawn under the list with `fileRows(d, null)` (diffs' renderer) and the server's `note`.
- Keys handled: `expand` (the first row).
#### Tests (PAN)
`app/src/panes/history/history.test.tsx` (own `board(size)` helper):
- › "at tile size: the full view asks for the newest changed file's history" (`TILE`).
- › "full: a selected file is asked for; the table" (`FULL`).
- › "full: a row shows that change's diff, rebuilt from its session's log" (`FULL`).
- 9.2 renderings: both.
#### Shares
- `file_history` → `SubState.fileHistory`, `file_change` → `SubState.fileChange` with F-22/F-28/F-30 (the SQLite index, the archive); `files` slice with F-04; `SubState.selection.file` with F-47 (set by files/diffs); `fileRows`/`FileDiff` from F-60; `session.cwd` with F-05.
#### Not covered
- Recording off: the server's answer shape decides the text; the pane shows "looking…" until a reply with the path arrives. Not tested.
- A reply for a previous file (the user clicked two files fast): `reply.path === file` guards it (`:64`). Right.
- The pane reads the sub's `selection` directly (`:42`) rather than `props.selection`; the two are the same object (Board.tsx:101). Fine.
#### Findings for changes.md
- `expand` shows `rows[0]` (`history/index.tsx:96`), never the row the user picked; there is no cursor. Nice to have (keep an index as approvals does).

### F-77 Plot pane

<!-- PAN -->
#### Promise
Appendix D "plot" (tile: the series' current value and a sparkline; full chart with axes and
hover); SPEC 3.5 lists charts among active panes; help/20-panes.md Plot (tokens, cost,
duration or context use); step 5.2.
#### Code (PAN)
- `app/src/panes/plot/index.tsx:28-49` `Series`, `SERIES` (tokens, cost, duration, context); :51-58 manifest — `timeline: false`, **passive**, `["turns","cost"]`, `tileThreshold {340,200}`.
- `:61-84` `points` — x = turn, y per series; `:88-107` `useContextSamples` — the context size per turn sampled while the board is open, reset on `generation` (a ref written during render); `:109-121` `useSeries` — the pick from `args.series`, `data` memoised on pick/turns/cost (context excluded on purpose).
- `:124-136` `sparkPath`; `:138-152` `Tile` — label, current value or "no data yet", an SVG sparkline of the last 40 points.
- `:157-235` `Chart` — uPlot loaded lazily (`chartLib.ts:3`), axes from theme tokens, whole-turn ticks, `ResizeObserver` → `setSize`, destroyed on unmount; a new chart per `pick`, `setData` per `data`.
- `:237-263` `Full` — a `<select aria-label="series">` saving `args.series`; "sampled while the board is open" for context; "No data yet."; the chart.
- Keys handled: none.
#### Tests (PAN)
`app/src/panes/plot/plot.test.tsx` (`chartLib` replaced by the test):
- › "series from the slices".
- › "picking a series charts it, keeps the pick, and a new turn updates it" (`FULL`).
- › "the tile: the current value and a sparkline" (`TILE`).
- 9.2 renderings: both.
#### Shares
- `turns`, `cost` slices with F-02/F-04; `args.series` (leaf settings) with F-45; `token()` from F-81's `games/common.tsx`; `SubState.generation` with F-42; `uplot` dependency (SPEC 4 / DECISIONS) with F-38 (bundle size).
#### Not covered
- The context series on a pane mounted mid-session: only turns seen since mount have samples (by design, "sampled while the board is open"). Not tested.
- Two plot panes: each samples separately. Not tested.
- `loadUPlot` failing (offline bundle is local, so unlikely): the promise rejects unhandled (`:221` `void`). Not tested.
#### Findings for changes.md
- `useContextSamples` writes a ref during render (`plot/index.tsx:105`); under StrictMode's double render it is idempotent (same turn → same context), so harmless, but it is the pattern PAN-22 removed from the games. Nice to have (move into an effect).
- Manifest `kind: "passive"` while SPEC 3.5 names "charts" among active panes; uPlot redraws only on data so passive is the honest kind. Nice to have (doc: amend 3.5 or Appendix D).

### F-78 Agents pane

<!-- PAN -->
#### Promise
help/20-panes.md Agents (what each was asked, running/done/failed, duration, first and last
lines, Enter shows the rest, a click selects the call, the counter, a background agent runs
until Claude Code says it finished, "N calls inside" when subagent lines appear); phase
9.4a; review LEAD-1, PAN-10.
#### Code (PAN)
- `app/src/panes/agents/index.tsx:27-34` manifest — passive (a reading pane: no `timeline: false` since changes.md B10), `["calls","background"]`, `tile: false`; :36 `AGENTS` (Agent, Task); :40-43 `stateOf` (call status → running/done/failed); :52-55 `stateOfTask`; :57-64 `Agent`; :68-86 `agentsOf` — non-sidechain Agent/Task calls, the background task by `task_id === call.id`, `inside` = sidechain calls between the call's seq and its end.
- `:89` `asked`; `:91-95` `useAgents`; `:98-103` `ranFor`; `:105-115` `Counters` ("N running · M done").
- `:117-195` `Full` — `current` = cursor or newest; `pick` selects `{turn, seq, call}` (no pause); `expand` toggles the open set; `sync`; `useOldOutputs` fetch for open agents without the whole output (`:140-143`); per agent: glyph+state, what was asked, "turn N · background · duration · N calls inside", the first and last kept lines (or the whole output when open: ring → fetched → `keptOutput`), the task's summary, "… Enter for the rest".
- Keys handled: `expand`, `sync`.
#### Tests (PAN)
`app/src/panes/agents/agents.test.tsx` (all at `FULL`):
- › "the agent calls, two running; the counters; first and last lines; click selects (phase 9.4a)".
- › "subagent calls are counted under the agent that was running".
- › "a background agent runs until its notification, and fails when it says so (review LEAD-1)".
- the same test (issue 19): a background agent, running or ended, never shows the launch notice ("Async agent launched…", the call's result) nor "Enter for the rest"; a running one says "running in the background" (`index.tsx`: an agent with a task takes no line from its call and fetches no output).
- › "Enter on an agent shows its whole report, read from the log when old (PAN-10)".
- 9.2 renderings: **full only**; no test renders the list at tile size.
#### Shares
- `calls` slice and `Call`/`useCalls`/`useOldOutputs`/`fullOutput`/`keptOutput` with F-58; `background` slice and `Task` with F-69; `requestHistory` with F-07; `select` with F-47.
#### Not covered
- The list is not virtualised and has no filter (`props.filter` unused), no `copy`, no ↑/↓. Not tested.
- An agent whose call has `result_seq` null and no task: `end = Infinity` so every later sidechain call counts "inside" (`:76-83`). Not tested.
- Rendering at tile size (9.2 rule): missing.
#### Findings for changes.md
- Fixed (changes.md B10): agents is a reading pane (no `timeline: false` in its manifest), so a click pauses the board (`agents/index.tsx:126`) and the pane follows and pauses with it — see F-47 Findings.
- No tile-size test (SPEC 9.2 "a list pane: its full view at tile size"). Should fix (one test).

### F-79 Approvals pane

<!-- PRO -->
_PRO: Approvals pane (hub half)_

#### Promise
PROTOCOL.md `approvals{sub, days?}` → `approvals{sub, rows[{rule, example, count, last}]}` most often first (phase 9.3b); the hub records a Bash command as approved by hand when a permission prompt asked about its call and the result came without a denial; never for a replay; only with recording on; one entry per session counts (PRO-10), and of two processes on one data folder the one that records the session (issue 39; owner, 2026-12-22).
#### Code (PRO)
- `hub.rs:214-215` `Entry.asked` — the call a prompt asked about.
- `hub.rs:1988-1992` `send_status` — state `NeedsApproval` with `f.waiting_on()` Some → `asked = call`.
- `hub.rs:2020` `Inner::approved` — the batch's `ToolResult` for `asked` clears it; None if the entry replays, the follower is catching up, or `error_kind == Denied`; else `(meta.cwd, calls[id].command)`.
- `hub.rs:1675` `tick_entry` — `approved(...).filter(first)`; `hub.rs:1701-1710` with `record`, `speaks_for(key)` (issue 39: a recorder of this hub holds the session's archive lock, or nobody does; F-15) and a DB: `settings::record_approval(db, project, command, now)`.
- `requests.rs:301-319` `Approvals` — `settings::suggest(db, days or 30 (≥ 0), now)` → rows `{rule, example, count, last}`.
- `frames.rs:248-254` `ClientFrame::Approvals`, `frames.rs:760-765` `ServerFrame::Approvals`.
#### Tests (PRO)
- `tests/hub.rs::a_command_approved_by_hand_is_counted_with_its_rule` — status `needs_approval` for `a1`, then `busy` + its result → `approvals` lists `Bash(npm test:*)`, count 1, the example command, `last > 0`.
- `tests/hub.rs::of_two_processes_on_one_data_folder_the_one_that_records_counts_and_posts` (issue 39) — see F-15: two recording hubs and one with Recording off on one data folder, one hand approval: one row in `approvals`, count 1.
#### Shares
- `store::settings::{record_approval, suggest}` with F-21/F-24's store half (the `approvals` table); `Follower::waiting_on`, `LiveState::NeedsApproval` (F-05/F-07); `State.calls[id].command`, `ToolResult.error_kind` (F-03/F-04/F-58); `cfg.record` (F-19); `first_on_session` (F-13).
#### Not covered
- A denied result (`ErrorKind::Denied`) is not counted: untested through the hub.
- A prompt for a non-Bash call (Edit, etc.): `calls.get(&id).command` is None → nothing recorded; by design, untested.
- Two prompts in a row before either result: `asked` keeps only the latest (hub.rs:1991 overwrites); the first approval is lost. Edge, untested. The same is suspected, by reading and not tested, when a second call's line is logged while one prompt is open: `asked` becomes the newer call (`waiting_on()`), so the first call's hand approval is probably not counted (issues.md 38 and 39, "Plan 6.3"; step 6.3 changed the notice, not this).
- `asked` set on an entry that is not `first` is never used (`filter(first)`), but if the first entry closes between prompt and result the new first has its own `asked` (set on every entry) — works; untested.
- `approvals` with recording off: the table is simply not fed; the reply is whatever was recorded before; not documented.
#### Findings for changes.md
- `hub.rs:1706` `record_approval` (an INSERT) under the lock per approval: small, listed.
- `asked` overwrite with two open prompts (nice to have): hub.rs:1991.

<!-- PAN -->
#### Promise
help/20-panes.md Approvals (the last 30 days, most often first, the allow rule, `y` copies
the rule, `Y` the `"permissions"` block; only watched sessions, only while recording); phase
9.3b; review PAN-18 (no re-ask while hidden or offline).
#### Code (PAN)
- `app/src/panes/approvals/index.tsx:18-24` `Approval`; :27 `ASK_EVERY` 5000; :29-36 manifest — `timeline: false`, passive, `["questions"]`, `tile: false`; :39-42 `allowBlock`.
- `:45-78` `useApprovals` — sends `approvals {sub, days: 30}` on mount, session change, connection, and every `questions` slice change, at most every 5 s; a pending timer is dropped when hidden or offline; returns `s.approvals`.
- `:82-133` `Full` — "looking… (needs recording on)" / "No command approved by hand in the last 30 days." / the table (times, rule, last, example); a click picks a row; `y` copies the rule, `Y` the block; the hint line.
- Keys handled: `copy`, `copy_more`.
#### Tests (PAN)
`app/src/panes/approvals/approvals.test.tsx` (all at `FULL`):
- › "asks the server, shows the rules most often first; y copies a rule, Y the block".
- › "asks again at most once every 5 s when an answer comes".
- › "a re-ask waiting when the connection drops is not sent; the note names the keys (PAN-18)".
- 9.2 renderings: **full only**.
#### Shares
- `approvals` frame → `SubState.approvals` with F-22 (the approvals query) / F-28; `questions` slice as the re-ask trigger with F-65; `useUi.keys` with F-50; `copy` with F-55.
#### Not covered
- `props.selection` is ignored and the pane never selects: its rows are not log entries. Right.
- `props.filter` is ignored (no filter, no count). Help does not list approvals among the filterable panes. Right.
- Tile-size rendering: missing.
#### Findings for changes.md
- No tile-size test. Should fix (one test).
- The re-ask fires on *every* `questions` slice change (`:70`), including a question opening, not only an answer; the 5 s cap bounds it. Nice to have.

### F-80 Web page pane (`page`) and its webview

<!-- PRO -->
_PRO: Web page pane (`page`) and its webview (hub half)_

#### Promise
PROTOCOL.md `shell` row (`page`: a web page pane's webview, step 4.3, id `<window>/<page>` (`main/p1`, `w2/p1`; note 10); `bad_shell` when refused); DECISIONS 2026-12-11 (the pane is back for v1).
#### Code (PRO)
- `requests.rs:396-399` `shell` `page` arm → `page_op(args)` → `shell.page(&id, op)` or `error bad_shell "refused page action"`.
- `requests.rs:416` `fn page_op` — `id` = `<window>/<page>`: window `main` or `w<digits>`, page non-empty of `[A-Za-z0-9_-]`, whole id ≤ 40 chars; `op`: `show{url http(s), x, y, w ≥ 1, h ≥ 1 all finite}`, `hide`, `close`, `back`, `reload`, `close_all`; anything else None.
- `frames.rs:335-342` `ClientFrame::Shell{action, args}` (the doc comment there still names only `open_url`, `save`, `page`).
#### Tests (PRO)
- `tests/hub.rs::page_actions_reach_the_shell_and_bad_ones_are_refused` — `main/p1 show` with a YouTube URL and geometry, `back`, `w2/p1 hide` → `pong` and the exact `PageOp`s; refused: `file:` URL, `../x`, op `eval`, `show` without geometry, ids `p1`, `/p1`, `w2/`, `w2/p1/x`, `page-x/p1`, `../p1`; `shell notify` → `bad_shell` and nothing shown (review B.10).
#### Shares
- `Shell::page`/`PageOp` (`crate::shell`) with the app's webview (F-80 app half); the window labels with F-34; `bad_shell` error code shared with `open_url`/`open_path` (F-26).
#### Not covered
- `reload` and `close_all` ops are parsed (requests.rs:452-453) but not sent in the test.
- `w0/p1`, `w01/p1` are accepted (digits only, no range): fine, untested.
- Geometry bounds: `x`/`y` may be negative or huge; `w`/`h` clamped ≥ 1 only; a page placed off-window is the app's problem. Untested.
#### Findings for changes.md
- `frames.rs:336-337` doc comment lists three actions; five exist (`new_window`, `open_path` missing) — trivial docs.

<!-- SYS -->
_SYS: Web page pane (`page`) and its webview (app half)_

#### Promise
SPEC 10 item 6 (a child webview positioned over the leaf; Tauri 2 multi-webview, feature
`unstable`), SPEC 7.7 `Shell::page(id, op)`, core `shell.rs:69-72` (`id` is `<window>/<page>`,
note 10), DECISIONS 2026-12-11 (the Web page pane is back for v1; 4.3a/4.3b), review B.15c
(timing lines in the debug log). Code promises the docs do not say: the webview's label is
`page-<window>/<id>`; `Show` with the same address again does not navigate (a page the user
clicked through stays); `CloseAll` closes only that window's pages; page webviews have no
capability and no IPC.

#### Code (SYS)
- `app/src-tauri/src/shell.rs:155` `AppShell::page` — splits the id (`split_page_id`), label `page-<id>`, logs `page op asked`, then on the main thread `page_on` and `page op done` with `waited_ms`/`took_ms`.
- `app/src-tauri/src/shell.rs:183` `op_name` / `:195` `since_start` — the op's name and a monotonic ms clock for the log.
- `app/src-tauri/src/shell.rs:204` `PAGE` — `page-`.
- `app/src-tauri/src/shell.rs:208` `split_page_id` — `<window>/<page>` with `is_board(window)` and a non-empty page.
- `app/src-tauri/src/shell.rs:215` `page_on` — `Show{url,x,y,w,h}`: parse the URL; an existing view is moved, resized, navigated only when `asked` says the address is new, shown; else `window.add_child(WebviewBuilder::new(label, External(url)), pos, size)` on the board window; `Hide` → hide; `Close` → forget + close; `Back` → `history.back()`; `Reload` → reload; `CloseAll` → every webview whose label starts `page-<window>/` is forgotten and closed.
- `app/src-tauri/src/shell.rs:273` `ASKED` (thread-local map) / `:282` `asked` — the last address the board asked each label for; `Some(url)` → true when new; `None` → forget.
- `app/src-tauri/Cargo.toml:24` — tauri feature `unstable` (for `add_child`).
- `crates/core/src/protocol/requests.rs:416` `page_op` (PRO) — validates `main|w<digits>` / page chars / `id.len() ≤ 40` / http(s) / finite numbers before the shell sees it.

#### Tests (SYS)
- `app/src-tauri/src/shell.rs::tests::a_page_id_names_its_window_and_its_page` — `main/p1`, `w2/all` split; `p1`, `/p1`, `w2/`, `page-x/p1` are refused.
- `crates/serve/tests/webhook.rs::every_shell_method_reaches_the_host` — `page` passes through the wrapper.
- **No automated test**: `AppShell::page`, `page_on` (every op), `asked`, the `add_child` call, the timing lines, `CloseAll`'s label prefix match against live webviews.

#### Shares
- `Shell::page` / `PageOp` with F-28 (`requests.rs:397`) and the board's page pane (PAN, F-80 board half) through the `shell` frame action `page` with `{id, op, url, x, y, w, h}`.
- Window labels `main`/`wN` and the `page-<window>/<id>` convention with F-34 (`is_board`); `is_board` is duplicated in core `requests.rs:423-426` and app `windows.rs:67-72`.
- `inApp()` (F-35): in a browser tab the board uses an iframe instead (DECISIONS 2026-11-29 lines on `allow-scripts allow-same-origin`).
- The debug log (F-36) for `page op asked/done`.

#### Not covered
- Sequence: window `w2` closes (Close, not Hide) while its page webviews exist → Tauri closes child webviews with their window → `ASKED` keeps `page-w2/p1` → later a new `w2` shows the same address → `existing` is None → the `else if` branch creates it and `asked` overwrites. Right; only a stale map entry remains (bounded by page ids).
- Sequence: `Show` for a window label that exists but is *hidden* → `add_child` on a hidden window → shown with the window later. **Verify first** what Tauri does; untested.
- Sequence: `Show` arrives while the main thread is busy (a dialog open) → `run_on_main_thread` queues; the log's `waited_ms` says how long (B.15c). Right.
- Sequence: the board sends `Show` with the same `url` after the user navigated inside → `asked` returns false → no `navigate` → the user's page stays. Right by the comment. But a `Reload` then reloads the *current* page, not the asked one. Fine.
- Sequence: two boards in two windows show pages `main/p1` and `w2/p1` → labels differ (`page-main/p1`, `page-w2/p1`) → `CloseAll` for `main` matches `page-main/` only. Right.
- `page_on` ignores an `add_child` error beyond a warn; the board never learns the page did not open (no frame back). Nice to have: PRO/PAN hand-off.
- The `unstable` feature's API may change between Tauri minors (SPEC 10 item 6 foresaw a fallback window). Risk, not a bug.

#### Findings for changes.md
- **Nice to have.** `shell.rs:208-211` and core `requests.rs:423-426` both define "a board window label"; one helper in core (exported) would keep them aligned if `wN` ever changes.
- **Nice to have.** `page_on`'s `add_child` failure (`shell.rs:232-236`) is a warn only; the board shows a blank leaf with no message. Consider a `shell` error frame (PRO) so the pane can say "the page could not open".

<!-- PAN -->
#### Promise
SPEC 3.5 web pane (active; unloaded when hidden; never receives session data); Appendix D
"web pane" (tile: page title, "pinned"; unloaded while hidden); help/20-panes.md Web page
(bar, back, reload, open in browser, ⤢/⤡, ✕; a real webview in the app, an iframe in a tab;
YouTube embed → watch; a small pane shows the address and **open ⤢**); DECISIONS 2026-11-30
4.3 (child webview through `shell page`, label `page-<id>`; the iframe is `allow-scripts
allow-same-origin`), review B.15a-d, 2026-12-11 (back on for v1, the off switch removed),
owner's note 10 (`<window>/<id>`).
#### Code (PAN)
- `app/src/panes/page/index.tsx:22-29` manifest — `timeline: false`, **active**, `slices: []`, `tileThreshold {260,160}`.
- `:34-50` `pageUrl` — `https://` added, http(s) only, never the board's origin, YouTube embed rewritten; `:55-65` `youtubeWatch` (`/embed/<id>` → `/watch?v=<id>&t=<start>s`); `:67-73` `hostOf`.
- `:75-97` `Tile` — the host and "not loaded at this size · open ⤢" (`toggleZoom`), or "No page · make the pane larger to type an address"; keeps the app webview hidden (`useKeptPage`).
- `:99-110` `usePageId` — the webview id in `args.page` (set once in the app); `:114` `shellId` (`<windowLabel>/<id>`); `:119-135` `keep`/`closeSoon` (a close waits one tick so a tile↔full switch keeps the page, B.15c); `:139-153` `useKeptPage` (tile in the app: `hide` while visible, `close` otherwise, `close` on unmount).
- `:157-224` `useNativePage` — `shell page` ops: `close` when no url / hidden / not connected; `hide` under a menu or screen; `show {url, x, y, w, h}` at most once per frame and only when the rectangle moved (ResizeObserver + resize); `close` on unmount (deferred).
- `:226-386` `Full` — address form (`pageUrl`, "not an http or https address (or the board itself)"), back (app: `op: "back"`; tab: the typed-before list), reload (app: `op: "reload"`; tab: remount), ✕ clears `args.url` and focuses the field, ⤢/⤡ `toggleZoom`, ↗ open in the system browser (app) or a `_blank` link (tab); the slot: the hint, or in a tab an `<iframe sandbox="allow-scripts allow-same-origin allow-popups allow-forms allow-presentation" referrerPolicy="no-referrer">` only while visible.
- `:389` `pagePane` exported for tests; :391 `definePane`.
- Keys handled: none (the address field stops key propagation, `:316`).
#### Tests (PAN)
`app/src/panes/page/page.test.tsx` (own `board(size, args)` helper):
- › "addresses: https added, only http and https, never the board itself".
- › "a YouTube embed address becomes its watch page (review B.15d)".
- › "browser tab: a sandboxed iframe, kept in the layout; back; unloaded when hidden" (`FULL`).
- › "a small pane shows the address and loads nothing" (`TILE`).
- › "a small pane offers to open the page: open ⤢ zooms this leaf (4.3b)" (`TILE`).
- › "a small pane with no address has nothing to open (4.3b)" (`TILE`).
- › "desktop app: the app's webview is shown over the pane, hidden under the menu, closed when hidden" (`FULL`).
- › "the bar's zoom button zooms and focuses the leaf, and goes back (review B.15a)" (`FULL`).
- › "✕ closes the page and empties the address (review B.15b)" (`FULL`).
- › "in the app, a switch to the tile and back keeps the page loaded (review B.15c)" (`FULL`↔`TILE` rerenders).
- › "a page's webview names its window: ${label}/ (note 10)" (a `test.each`-style template title; `FULL`).
- 9.2 renderings: both.
#### Shares
- `shell {action: "page"}` frame with F-30/F-33/F-34 (the Tauri side's child webview; `windowLabel()` from `lib/window.ts`); `args.url`/`args.page` (leaf settings) with F-45; `useUi.menu/screen` with F-45/F-51; `useBoard.connection` with F-40 (every page closes on a new connection); `inApp()` (`transport/live.ts`) with F-40; `openUrl` with F-30.
#### Not covered
- The page pane in a browser tab vs the app: both tested. The iframe in a tab is granted `allow-popups allow-forms allow-presentation` beyond what DECISIONS 2026-11-30 4.3 records (`allow-scripts allow-same-origin`). Not a bug (the page is cross-origin), but the decision line is out of date.
- Two page panes with the same `args.page` id (a layout duplicated by hand): both drive one webview. Not tested.
- The app's `show` when the slot has zero size (collapsed divider): `w`/`h` clamp to 1 (`:197-198`). Not tested.
- Appendix D's tile says "page title, pinned"; the tile shows the host and "open ⤢" (no title is known to the board). Doc drift.
#### Findings for changes.md
- DECISIONS 4.3's sandbox list vs `page/index.tsx:378`: amend the line (nice to have, doc).
- Appendix D "web pane" tile wording vs the tile (`:75-97`): amend Appendix D (nice to have, doc).

### F-81 Games: runner and snake

<!-- PAN -->
#### Promise
SPEC 3.5 (the runner, a port of `play.py`, and snake; keys reach the game only while it has
focus; tile card; pause with the state in large type); Appendix D "runner, snake";
help/20-panes.md Runner/Snake; review PAN-21 (a hidden snake takes the grid once shown),
PAN-22 (a best sent once under StrictMode).
#### Code (PAN)
- `app/src/panes/games/runner/engine.ts:5-9` `TICK_MS` (1/15 s), `RUNNER_COL`, gravity, `OBSTACLES`; :30-40 `newRunner`; :43-47 `jump` (resume / restart / jump from the ground); :50-79 `step` (distance, speed to 1.6, gravity, obstacles scrolling in with 18–40 gaps, collision).
- `app/src/panes/games/runner/index.tsx:28-39` `BEST` key `games.runner.best`, manifest — `timeline: false`, **active**, `["status"]`, `tileThreshold {300,160}`; :41-44 `Tile` (`GameTile`); :46-72 `draw` (ground, obstacles, ᗧ/ᗤ/✖); :74-128 `Full` — `useBest`, `useFixedStep(props, TICK_MS, tick)`, a dead game records once in an effect, `useClaudeStops` pauses, `useCanvas`, keys (space/↑/Enter jump, `r` restarts, any key resumes a pause), a tap jumps, the message ("… · space to keep playing" / "✖ crashed · space to play again"), "score N · best M".
- `app/src/panes/games/snake/engine.ts:5` `TICK_MS` (1/8 s); :44-50 `place` (food on a free cell); :52-75 `newSnake`; :78-81 `turn` (never straight back; resumes a pause); :83-102 `step` (eat, grow, wall, bite).
- `app/src/panes/games/snake/index.tsx:21-42` `BEST` `games.snake.best`, `CELL` 14, `KEYS` (arrows, WASD), manifest — active, `["status"]`, `tileThreshold {300,200}`; :44-47 `Tile`; :49-59 `draw`; :61-163 `Full` — the grid measured from the field until the first tick (PAN-21), `useFixedStep`, record once, `useClaudeStops`, keys, swipe/tap pointer handling, the message, canvas sized to the grid.
- Shared: `games/common.tsx` (F-57).
#### Tests (PAN)
`app/src/panes/games/games.test.tsx` (own two-leaf `board(view, size)` helper; fake rAF; canvas context mocked null):
- › "runner rules: it runs, jumps, crashes into an obstacle" (engine).
- › "snake rules: it eats and grows, never turns straight back, dies at a wall" (engine).
- › "the runner plays while focused, keeps its keys, and stops when hidden" (`FULL`).
- › "Claude stops working: the game pauses once and says why; any key resumes" (`FULL`).
- › "the best score is saved in the settings and read back" (snake, `FULL`).
- › "a new best is sent to the settings" (runner, `FULL`).
- › "the tile: name, best, and an invitation while Claude works" (snake, `TILE`).
- › "snake mounted hidden takes the grid it has room for once shown (PAN-21)".
- › "a new best is sent once, even where updaters run twice (StrictMode; PAN-22)" (runner).
- 9.2 renderings: snake both; runner full only (its tile is the same `GameTile` component, exercised through snake).
#### Shares
- `games.runner.best` / `games.snake.best` settings keys and `settings_put` with F-24; `status.state` with F-05; `useActiveLoop` with F-57; `token()` exported to F-77.
#### Not covered
- Runner tile rendering: no test (shared component).
- The swipe on snake (`snake/index.tsx:110-132`): no test.
- `r` in the runner restarts even mid-run (`runner/index.tsx:99`): not in help. Not tested.
- A game on sub s2: `useClaudeStops`/`GameTile` read the leaf's sub status (`useSub`) — right for note 17. Not tested.
#### Findings for changes.md
- Runner has no tile test; cheap to add. Nice to have.
- `useBest` with recording off keeps the best until reload (comment at `common.tsx:49-50`); help does not say so. Nice to have (doc).

## Appendices

### A. The hub's `Inner`: who touches what (PRO)

`Inner` (hub.rs:239-274) and `Entry` (hub.rs:187-216). "W" writes, "R" reads. Everything is
under the one `Mutex<Inner>` (hub.rs:234); the only state outside it is the wake channel
(`Hub.wake_tx`/`wake_rx`, hub.rs:235-236) and the worker threads' channels' far ends.

| Field | Type | Written by (feature: fn, line) | Read by (feature: fn, line) |
|---|---|---|---|
| `Inner.cfg.record` | bool | F-19 `set_record` 751; F-24 `SettingsPut` requests.rs:162 (via set_record) | F-19 `find` 1272, `install` 1339, `recorder_takeover` 1720; F-20 `clean` 1603; F-16 `check_budget` 2173; F-79 `tick_entry` 1702; `Hub::recording` 572 |
| `Inner.cfg.forced_off` | bool | `Hub::new` only | F-19 `set_record` 750 |
| `Inner.cfg.shell` | `Arc<dyn Shell>` | — | F-13 `notify` 2103; F-15 `deliver` 2130, `webhook_test` 842; F-16 `check_budget` 2206; F-32 `send_status` 1986 (`set_tray`); F-19/F-24 `SettingsPut` requests.rs:164, 168; F-26/F-34/F-80 `shell` requests.rs:378-397 |
| `Inner.cfg.dirs` / `cfg.project` | `Dirs`, `PathBuf` | — | F-28 `target` 1179, `new_entry` 1234, `find` 1272; F-27 `replay`/`prepare` 1134/1203; F-20/F-25/F-76 archive dir; F-31 `system_sample` 2271; F-42 `live_sessions` 1558; F-56 `Panes` 1046 |
| `Inner.clients` | `BTreeMap<u64, Client>` | F-28 `connect` 344, `drop_client` 816 | F-28 `send_text` 780, `subscribers` 795, `receive` 377, `tick` 1450; F-31 `system_sample` 2255; F-42 `live_sessions` 1574; F-24 `put_settings` 558; F-56 `pane_changed` 532; F-15 `webhook_test` 839 |
| `Client.subs` | `BTreeMap<sub, key>` | F-28 `subscribe` 1118, `Unsubscribe` 873; F-27 `replay` 1149 | F-28 `key_for` 1091, `subscribers` 796; F-31 `system_sample` 2258; `drop_client` 823 |
| `Client.system` | bool | F-31 `SystemOn/Off` 1042 | F-31 `system_sample` 2257 |
| `Client.last_seen` | Instant | F-28 `receive` 380 | F-28 `tick` 1452 (silence) |
| `Client.tx` | `SyncSender<String>` | — | F-28 `send_text` 782; F-15 `webhook_test` 839 (cloned to a thread) |
| `Inner.next_id` | u64 | `connect` 337 | `connect` 336 |
| `Inner.entries` | `BTreeMap<key, Entry>` | F-28 `subscribe` 1113, `prepare` 1197/1210, `tick` 1476 (idle remove); F-27 `replay` 1144 | everywhere: `tick` 1485, `entries_on` 1079, `first_on_session` 2062, `tray_owner` 2041, `running_ids` 1766, `fill_followed` 1584, `followers` 583, `git_pending` 591, `beat` 1530 |
| `Inner.db` | `Option<Connection>` | `Hub::new` 287; `tick_entry` 1652/1655/1662 (`take`/restore around the poll) | F-24 `put_settings` 545, `watch_config` 1273/1337, `setting_u64` 2011, `all_settings` 2109, `compaction_share` 1696; F-19 `recorder.poll` 1660; F-20 `clean` 1603; F-16 `check_budget` 2173; F-79 1702; `request` 41 and every `answer` arm (requests.rs 62-328); `off_lock` gate 445 |
| `Inner.dev_pane` | `Option<PathBuf>` | F-56 `set_dev_pane` 521 | F-56 `Panes` 1048, `pane_may_query` 497, `dev_pane` 526 |
| `Inner.started` | String | `Hub::new` 298 | F-28 `connect` 348 (`welcome.server.started`) |
| `Inner.system`, `next_system` | `Option<System>`, `Option<Instant>` | F-31 `system_sample` 2261-2270 | F-31 2265 |
| `Inner.wake_tx` | `Sender<()>` | — | F-28 `receive` 422/473, `locate` 1265, `spawn_build` 1300; F-19 `recorder_takeover` 1721; F-71 `refresh_git` 1824; F-27 `replay_control` 1788 |
| `Inner.next_clean` | `Option<Instant>` | F-20 `tick` 1494/1496 | 1493 |
| `Inner.notifiers` | `BTreeMap<session id, Notifier>` | F-13 `notifier()` 2384 (insert), `Notifier` methods via `tick_entry` 1690/1694, `send_status` 1994/1999, `notify` 2099-2102 | F-13 `notify` 2087 (`holding`) |
| `Inner.budget` | `Notifier` | F-16 `check_budget` 2197/2204 | 2200 |
| `Inner.next_budget` | `Option<Instant>` | F-16 2172 | 2169 |
| `Inner.live` | `Vec<LiveSession>` | F-42 `live_sessions` 1565 | F-42 `connect` 352, 1562; F-20 `running_ids` 1772 |
| `Inner.next_live` | `Option<Instant>` | F-42 1557 | 1554; F-28 `connect` 333 |
| `Inner.next_heartbeat` | `Option<Instant>` | F-36 `heartbeat` 1511 | 1507 |
| `Inner.built_tx/rx` | `Sender/Receiver<Built>` | F-28 `spawn_build` 1300-1304 (tx, from the worker) | F-28 `tick` 1478 |
| `Inner.history_tx/rx` | `Sender/Receiver<Answer>` | F-07 `receive` 422-428 (tx, from the worker) | F-07 `tick` 1446 |
| `Entry.locator` | `Locator` | `new_entry` 1234 | F-05/F-28 `find` 1279 (`poll`) |
| `Entry.follower` | `Option<Follower>` | F-28 `install` 1341 | F-07 `tick_entry` 1654-1658, `history` 1395, `state_get` 1427, `greet` 1355; F-13 `notifier` 2380; F-27 replay arms 990-1018, `send_replay_state` 1798; F-71 `refresh_git` 1828; F-32 `send_status` 1962; F-42 `fill_followed` 1587; F-20 `running_ids` 1769; F-36 `beat` 1533; F-47 `Select` 893; F-69 `TaskOutput` 958; F-26 `FileDiff` 458; F-56/F-66 `project_root` 1224 |
| `Entry.recorder` | `Option<Recorder>` | F-19 `set_record` 755/764, `install` 1339, `recorder_takeover` 1736/1745 | F-19 `tick_entry` 1659, `send_extras` 2228, `extras` 2399, `switched` 1899, `recorder_takeover` 1742 |
| `Entry._watcher` | `Option<RecommendedWatcher>` | F-06/F-28 `install` 1331 | (held only) |
| `Entry.last_status`, `status_sent` | `Option<ServerFrame>`, `Option<Instant>` | F-28 `send_status` 2003-2004, `install` 1343 | `send_status` 1975-1978, 1949-1952; `greet` 1376 |
| `Entry.next_locate` | `Option<Instant>` | F-28 `find` 1275 | `tick_entry` 1645 |
| `Entry.empty_since` | `Option<Instant>` | F-28 `release` 832, `subscribe` 1124 | F-28 `tick` 1470 (idle close) |
| `Entry.skipped_sent` | u64 | F-28 `send_extras` 2234, `switched` 1895, `install` 1344 | `send_extras` 2233 |
| `Entry.owner` | bool | F-19 `send_extras` 2235, `switched` 1899, `install` 1345 | `send_extras` 2232 |
| `Entry.project` | `Option<String>` | `new_entry` 1229-1232 | F-28 `greet` 1358 (`none.project`) |
| `Entry.git_due`, `git_at`, `git_job` | bool, `Option<Instant>`, `Option<(PathBuf, Receiver<GitRead>)>` | F-71 `tick_entry` 1672, `refresh_git` 1838-1856, `install` 1342 | `refresh_git` 1831-1846; `git_pending` 591 |
| `Entry.pace` | `Option<f64>` | F-27 `replay_entry` 1163, `ReplaySpeed` 998 | F-27 `send_replay_state` 1797, `replay_control` 1782; F-19 `set_record` 759, `find` 1293; F-13 `notifier` 2381; F-32 `tray_owner` 2043; F-13/F-79 `first_on_session` 2064, `approved` 2028; F-42 `fill_followed` 1586 |
| `Entry.replay_sent` | `Option<(bool, bool, u32)>` | F-27 `send_replay_state` 1807, `replay_control` 1786 | 1804 |
| `Entry.turns_total` | `Option<u32>` | F-27 `replay_entry` 1164 | `send_replay_state` 1808 |
| `Entry.building` | bool | F-28 `find` 1287, `install` 1317 | `prepare` 1216, `find` 1276 |
| `Entry.recorder_job` | `Option<(PathBuf, Receiver<Recorder>)>` | F-19 `recorder_takeover` 1731-1749, `set_record` 756, `install` 1340 | 1728; `set_record` 759 |
| `Entry.asked` | `Option<String>` | F-79 `send_status` 1991, `approved` 2026 | `approved` 2021 |

Cross-feature couplings the table shows: `cfg.record` is read by five features; `Entry.pace`
by seven (every "not for a replay" rule is a separate `pace.is_none()` test); `Inner.db` is
`take()`n out during the poll (hub.rs:1652-1662), so nothing inside `f.poll()` may need it;
`Entry.follower` is the identity of "a session" for select, notify, delete, tray and Home.

### B. Work under the hub lock (PRO)

Every place file or database I/O (or a process call) runs while `Hub.inner` is locked. "Per
tick" means for every entry on every tick (≥ 1/s). Serve calls `Hub::receive` from one
blocking thread per client (routes.rs:287-291) and `Hub::run` from its own, so a long hold
here delays every client's frames and the tick.

**Per tick, always**
- hub.rs:1658 `f.poll()` — reads the log (up to `MAX_READ_PER_POLL` 64 MB), adapter, watchers, state. The one deliberate hold since 9.7 (the catch-up moved off).
- hub.rs:1660 `Recorder::poll` — copies the new bytes to the archive, writes meta.json, every 5 s copies tool results and task outputs, indexes into the DB.
- hub.rs:1279 `locator.poll()` — directory listing of the project's log folder (every `LOCATE_EVERY`).
- hub.rs:1273 `watch_config` — a settings SELECT per entry per second, before the early-outs.
- hub.rs:1558 `follow::live_sessions` — reads every `<claude>/sessions/*.json`, checks pids, once a second.
- hub.rs:2045 `paths::mtime` — a `stat` per live entry, per `send_status` call (N² per tick).
- hub.rs:1954 `setting_u64` — a settings SELECT per entry every 5 s (idle minutes).

**Per tick, conditional**
- hub.rs:1986 `shell.set_tray` — for the tray-owning entry, on a status change or the 5 s heartbeat; the app's is `run_on_main_thread` (non-blocking); the trait does not say so.
- hub.rs:1696 `compaction_share` — settings SELECT when the cost slice changed.
- hub.rs:1706 `record_approval` — an INSERT per hand-approved command.
- hub.rs:2097 `all_settings` + hub.rs:2103 `shell.notify` + hub.rs:2130 `shell.alert` — per notice delivery; serve's `alert` is a bounded `try_send` (webhook.rs:86-96), the app's `notify` is `run_on_main_thread`.
- hub.rs:2176, 2194-2195 `check_budget` — settings SELECT + two SUMs once a minute.
- hub.rs:2269 `system::sample` — sysinfo refresh + `<claude>/sessions` listing once a second while any client asks.
- hub.rs:1534, 1546 `beat` — a `stat` per follower and a sysinfo process refresh, once a minute at DEBUG.
- hub.rs:1606, 1619 `clean` → `clean_archive` — settings SELECT, then a walk of the archive with deletes (files + DB rows), hourly and on `clean_now`. **Should move off.**
- hub.rs:1335-1337 `install` → `watch_config` — one SELECT per install.
- hub.rs:1265 `locate` → `Build::run` — the whole catch-up **under the lock**, reachable only as a fallback: when `prepare` found nothing (no session yet, or `building`) and the locator finds one in the same `subscribe`/`replay` (hub.rs:1126, 1155). A race window of one `locator.poll` → normally unreachable, but the full read of a big log under the lock when it hits.

**Per request (under the lock in `handle`/`request`)**
- hub.rs:334 `live_sessions` on the first `connect`.
- hub.rs:548-549 `put_settings` — settings UPDATE + SELECT (tray).
- `change::change` (`file_change`) reads a whole archived log off the lock since changes.md B18 (`hub.rs:487-493`, in `Hub::receive` as `file_diff`): no longer under it.
- hub.rs:977 `taskout::output` — reads ≤ 256 KB of a task's output file (or the archive copy).
- hub.rs:1103 `project::preview(root, path, never, home)` — reads ≤ 512 KB of a project file (`file_read`); nothing under Claude Code's or ccboard's own folder, nor a hidden file of the home folder or anything under a hidden folder of it, when the session's folder is the home folder or above it (issue 39).
- hub.rs:1046, 1050 `panes::list`/`dev` — manifests from disk (`panes`); requests.rs:501 `panes::get` per `query` (also from `receive` hub.rs:390).
- hub.rs:1135, 1204 `path.is_file()`; hub.rs:1164 `archived_turns` (reads meta.json) — per `replay`.
- hub.rs:1359 `recent_projects` — a directory listing per `none` greeting.
- requests.rs:65, 79, 109, 111 notes/marks SELECT/UPDATE; 116, 119, 125, 129 layouts; 135, 157, 175 settings; 186-187 `spend` SUMs; 248, 258 keep_projects read/write; 263 `days`; 274 `history` (changes index); 302 `suggest` (approvals); 322 `stats` — index reads, mostly small; `days`/`stats` aggregate the whole index.
- requests.rs:207 `delete_session` — file removes + DB deletes per id; 235 `set_kept` — a file create/remove per id.
- requests.rs:337 `sessions` SELECT (500 rows) + requests.rs:340 `mark_kept` (a `stat` per row) + requests.rs:345 `archive_bytes` (**walks the whole archive**) — on every `sessions`, `sessions_delete`, `sessions_keep`, `sessions_keep_project`. Should move off or cache.
- requests.rs:291-294 `rules_init` writes `rules.toml`; requests.rs:777 `rules::load` reads it (`rules`, `rules_init`).
- requests.rs:795-796 two `canonicalize` (`open_path`); requests.rs:383 `shell.save_file`, 389 `open_path`, 395 `new_window`, 397 `page` — host calls whose blocking behaviour the trait does not pin down (the app's `page` and `new_window` go to the main thread; `save_file` may show a dialog: SYS/app to confirm).

**Off the lock (for contrast)**: `pane_answer` (hub.rs:394), `project::files` (406), the history reread thread (426-437), `off_lock` search/export (449), `file_diff` (465), the `subscribe`/`replay` Build (475, on the caller's thread), `spawn_build` (1299, `ccboard-follow`), `recorder_takeover` (1750, `ccboard-record`), `refresh_git` (1857, `ccboard-git`), `webhook_test` (843), `vacuum_later` (requests.rs:802, `ccboard-vacuum`).

### C. The board's stores: who touches what (BRD-1)

Non-test files, by grep (`s.<field>`, `useBoard((s) => s.<field>`, `{ <field>:`), then read where it matters. "W" = writes (through `setState`, `setSub`, `applyFrame`), "R" = reads. `apply.ts` writes every field a frame carries; `connect.ts` writes the `FRESH` fields and `connection`; `store.ts`/`ui.ts` initialise. Grep hits that were a different symbol of the same name were dropped (`rules` in `panes/games/snake/engine.ts`, `tree`/`errors`/`screen` in `store/types.ts`, `store/apply.ts`, `lib/VirtualList.tsx`, `lib/keys.ts`; `follow` in `lib/keys.ts`; `live` in `panes/messages/index.tsx`; `focused` in `lib/edge.ts`).

##### `useBoard` — `BoardState` (board-wide)

| field | W | R | features |
|---|---|---|---|
| `live` | apply (live), connect (FRESH) | Strip, Home, PaneMenu, Screens | F-42, F-43, F-44, F-52 |
| `pinned` | apply? no — Strip (`pinHere`/`unpin`/`carryOn`), connect (FRESH) | Strip, apply (`liveChange`) | F-42 |
| `ended` | apply (live, session), connect | Strip, panes/tasks, panes/agents | F-42, F-69, F-78 |
| `liveKnown` | apply (live), connect | Strip, apply | F-42 |
| `liveChange` | apply (live), connect | Strip | F-42 |
| `rules` | apply (rules) | Screens, panes/errors | F-09, F-51, F-64 |
| `webhookTest` | apply | Screens | F-15, F-51 |
| `endedTabs` | apply (live) | Strip, Home | F-42, F-43 |
| `stayed` | Strip | Strip | F-42 |
| `hiddenTabs` | apply (live), Strip (`follow`) | Strip, Home, apply (`keptTabs`) | F-42, F-43 |
| `replayTabs` | lib/replay, Strip | Strip | F-27, F-42 |
| `settingsLoaded` | apply (settings), connect | Strip | F-42 (note 30) |
| `asking` | apply (live, session), connect, Strip | Strip | F-42 |
| `connection` | connect | Shell, Board (`useSubTargets`), Strip, Screens, panes/page, panes/history, panes/files, panes/approvals | F-40, F-44, F-45, F-80, F-76, F-66, F-79 |
| `lastUpdate` | apply (every frame) | Strip | F-40 |
| `settings` | apply (settings), Shell (ui_scale), lib/ack | Shell, Screens, Strip, panes/cost, panes/games/common, lib/editor, lib/OpenMenu, lib/ack, lib/outliers, userPanes | F-24, F-51, F-54, F-18, F-26, F-64/69, F-81, F-56 |
| `layouts` | apply | Screens, PaneMenu | F-45, F-51 |
| `sessions`, `sessionsTotal` | apply | Home, Strip, DayView, PaneMenu, Screens | F-52, F-43, F-44 |
| `spend` | apply | Screens, panes/cost | F-16, F-67 |
| `searchHits` | apply | Search | F-22 |
| `exported` | apply | Screens | F-25 |
| `days` | apply | Screens, panes/approvals | F-52, F-79 |
| `userPanes`, `queryReplies`, `paneReloads` | apply | PaneFrame, Shell, userPanes | F-56 |
| `layout` | apply (layout) | Shell, PaneMenu, Screens | F-45 |
| `errors` | apply (error) | Screens, PaneMenu, lib/OpenMenu, (slices named `errors` in panes are the slice, not this) | F-26, F-51, F-45 |
| `subTargets` | lib/subs | Board (`useSubTargets`, `targeted`), lib/subs | F-44 |
| `system`, `systemHistory` | apply (system) | panes/system, PaneMenu | F-74, F-31 |
| `subs` | apply, connect, lib/subs, lib/replay, Strip, Shell, every `setSub` caller | Shell, Search, Strip, Screens, lib/summary, every `useSub` | F-41, F-44 and all panes |

##### `useBoard` — `SubState` (per subscription, `subs[name]`)

| field | W | R | features |
|---|---|---|---|
| `slices` | apply (state, session, none) | lib/slice (every pane), Shell, Strip, lib/summary, lib/TurnBar, userPanes, panes/commands/data | F-41, F-04, all panes |
| `events` | apply (snapshot, events, session, none) | Shell, Strip, panes/messages, panes/commands/data, userPanes | F-41, F-59, F-58 |
| `tailSeq`, `olderEvents`, `loading` | apply | panes/messages (olderEvents), Strip (loading) | F-41, F-59, F-42 |
| `returnTo`, `replaying` | lib/replay, Strip, connect (main), apply (replay_state) | Shell, Screens, Strip, lib/follow, apply | F-27, F-48, F-42 |
| `session`, `meta` | apply (session, none) | PaneFrame, Shell, Screens, Strip, panes/recap, notes, history, files, approvals, git, lib/editor, lib/summary, lib/ack, lib/replay, userPanes | F-41, F-44 (title), F-26, F-55 and panes |
| `none` | apply | Strip | F-42 |
| `status` | apply (status, none) | Strip, panes/tasks, games/common, questions, commands, lib/summary, userPanes | F-42, F-69, F-81, F-65, F-58, F-55 |
| `skipped`, `skippedShapes` | apply | panes/context, panes/errors | F-73, F-64 |
| `recording` | apply | Screens | F-19, F-51 |
| `selection` | apply (select, session), Board (`select`, `place`), Shell (`[`/`]`/`B`/search) | Board, Shell, Screens, lib/find, every list pane | F-47, F-48, F-49 |
| `changed` | apply (events, state) | lib/edge | F-46 |
| `generation` | apply (session) | Board (PaneFrame key), Shell, Search, panes/plot, userPanes | F-41, F-45, F-22, F-77, F-56 |
| `notes`, `marks`, `markList`, `marksLoaded` | apply (notes, marks, session) | panes/notes, panes/turns, Shell | F-23, F-75, F-61 |
| `project`, `file` | apply (project_files, file, session) | panes/files | F-66 |
| `taskOutput` | apply (task_output, session) | panes/tasks | F-69 |
| `fileChange`, `fileHistory` | apply | panes/history | F-76 |
| `fileDiff` | apply, lib/OpenMenu (clears) | lib/OpenMenu | F-26 |
| `approvals` | apply | panes/approvals | F-79 |

##### `useUi` — `UiState`

| field | W | R | features |
|---|---|---|---|
| `tree` | ui (`setLayout`, `closePane`), Board (`Divider`, `setArgs`), Shell (resize, layout frame), PaneMenu, lib/subs | Board, PaneFrame, PaneMenu, Shell, panes/messages, panes/files, lib/find, lib/subs, test/board | F-45, F-44 |
| `layoutName` | ui (`setLayout`) | PaneMenu | F-45 |
| `zoomed` | ui (`toggleZoom`, `setLayout`), Shell (Alt+arrows while zoomed) | Board, PaneFrame, Shell, panes/page, userPanes | F-45, F-57, F-80, F-56 |
| `focused` | ui, Board (`onFocus`, context menu), Shell (Alt+arrows), PaneMenu | Board, PaneFrame, PaneMenu, Shell, panes/games, userPanes, test/board | F-45, F-50, F-57, F-81 |
| `filters`, `filterOpen` | Board (the box), ui (`followViews`), Shell (`paneAction("filter")`, Escape) | Board, Shell, test/board | F-49, F-45 |
| `followAgainSeconds` | Screens | lib/follow | F-48, F-51 |
| `keys` | Screens | Shell, Strip, PaneMenu, Help, lib/OpenMenu, lib/editor (via `hint`), many panes | F-50, F-51, F-53 |
| `theme`, `density`, `fontSans`, `fontMono`, `scale` | Shell (from settings), Screens | Shell, Screens, lib/theme (density param), panes/timeline (scale) | F-54, F-51, F-72 |
| `windowVisible` | Shell (`visibilitychange`) | Board, lib/follow | F-48, F-57 |
| `follow` | lib/follow only | Board, Strip, lib/replay (reads none; grep hit is `follow` the function), every reading pane via `atLatest` | F-48, F-44, F-42 |
| `screen` | Shell, PaneMenu, Home, hash, Screens, Strip, lib/replay | Board (no: grep noise), Shell, Strip, panes/page | F-51–F-53, F-27, F-80 |
| `home` | Shell, Home, Strip, lib/replay | Board, Shell, Strip | F-43, F-45 |
| `startSession` | main.tsx, Strip (takes it) | Strip | F-34, F-42 |
| `helpAt` | Shell, Help | Help | F-53 |
| `jumpTo` | Search, Shell | Shell | F-22 |
| `menu`, `menuStep` | Shell, Board (right-click), Strip, PaneMenu | PaneMenu, Shell, panes/page | F-45, F-80 |
| `pinPop`, `returnLeft` | Strip, Shell | Strip | F-42 |
| `pendingLayout` | Shell, PaneMenu | Shell | F-45 |
| `layoutWait` | main.tsx, Shell | Shell | F-45 |

##### `useNotice` (`lib/notice.ts:9`) — one `{text, at}`; written by `notify` from the Shell, PaneMenu, Search, Screens, Board, Strip, panes/cost, panes/diffs, panes/commands, lib/editor, lib/older, lib/OpenMenu, lib/resume, ui.ts; read by `useCurrentNotice` in the Strip (F-42, E.6 toasts).

### D. `Strip.tsx` and `Screens.tsx`: what lives where (BRD-2)

Ranges run from the item's first line through the blank after its closing brace; a doc comment
belongs to the item it describes. "Exported" = `export`ed from the file.

##### `app/src/shell/Strip.tsx` (976 lines)

| Name | Lines | Exported | Kind | Feature | Imported by (outside Strip) |
|---|---|---|---|---|---|
| `WORDS` | 27–34 | yes | const | F-42 | `lib/summary.ts`, `Home.tsx`, `PaneMenu.tsx` |
| `elapsed` | 35–43 | yes | function | F-42 | `lib/summary.ts`, `Home.tsx` |
| `projectOf` | 45–48 | yes | const | F-42 | `Home.tsx`, `PaneMenu.tsx` |
| `ON_NEW_SESSION`, `ON_SESSION_END`, `FOLLOW_CHOICES`, `FollowChoice` | 50–54 | yes | const/type | F-42 (settings keys) | `Screens.tsx` |
| `followChoice` | 56–65 | yes | function | F-42 | — |
| `trace` | 69–76 | yes | function | F-42 / F-36 (debug log) | `lib/replay.ts` |
| `PIN_KEY`, `RETURN_KEY`, `RETURN_DEFAULT`, `RETURN_ON_KEY` | 81–90 | yes | const | F-42 (settings keys) | `Screens.tsx` (RETURN_*) |
| `returnSettings` | 92–101 | yes | function | F-42 | — |
| `LAST_KEY` | 104 | yes | const | F-42 / F-34 | — |
| `savedOf` | 106–108 | no | const | F-42 | — |
| `pinOf`, `lastOf` | 109–114 | yes | const | F-42 / F-34 | — |
| `save` | 116–129 | no | function | F-42 | — |
| `savePin` | 130–132 | no | const | F-42 | — |
| `follow` | 135–155 | yes | function | F-42 (the one subscribe path) | `lib/replay.ts`, `Home.tsx`, `Screens.tsx` |
| `pinHere` | 158–165 | yes | function | F-42 | — |
| `unpin` | 167–172 | yes | function | F-42 | — |
| `carryOn` | 176–193 | no | function | F-42 (FLW-5b) | — |
| `NEW_WINDOW`, `NewAnswer` | 196–199 | yes | const/type | F-42 / F-34 | — |
| `answerNew` | 201–221 | yes | function | F-42 / F-34 | — |
| `started` | 226–241 | no | function | F-42 (FLW-5c) | — |
| `endedOnBoard` | 246–260 | no | function | F-42 (FLW-5d) | — |
| `useFollowPolicy` | 262–314 | yes | hook | F-42 | — |
| `NewSessionQuestion` | 316–343 | no | component | F-42 | — |
| `newestStarted` | 345–354 | yes | function | F-42 | — |
| `followNewest` | 359–371 | yes | function | F-42 | `lib/replay.ts`, `Shell.tsx` |
| `firstSubscribe` | 376–397 | no | function | F-42 (note 30) | — |
| `byStart`, `showsRows` | 400–406 | yes | const | F-42 | — |
| `SessionRows` | 410–600 | yes | component | F-42 (tabs; replay tabs F-27; Home row F-43; ⧉ F-55) | — |
| `closeTab` | 603–612 | yes | function | F-42 | — |
| `hideTab` | 616–626 | yes | function | F-42 | — |
| `newestRunning` | 628–640 | yes | function | F-42 | — |
| `EndedBanner` | 644–695 | yes | component | F-42 | — |
| `PinButton` | 699–726 | no | component | F-42 | — |
| `usePinReturn` | 733–769 | no | hook | F-42 | — |
| `ReturnCountdown` | 773–794 | no | component | F-42 | — |
| `PinPopup` | 798–873 | no | component | F-42 (shares `follow.return*` with F-51) | — |
| `Strip` | 874–976 | yes | component | F-42 (the line; paused words F-48; notice area E.6; offline words F-40) | `Shell.tsx` |

Reading of the table: lines 27–406 and 603–640 (about 470 lines) are policy with no JSX, imported
by four other files; lines 316–343, 410–600, 644–976 (about 520 lines) are the strip's UI. The two
halves share only `follow`, `WORDS`, `projectOf`, `elapsed`, `trace`, `newestStarted`,
`newestRunning`, `returnSettings`. A split along that line changes the import lines of
`lib/replay.ts`, `lib/summary.ts`, `Home.tsx`, `PaneMenu.tsx`, `Screens.tsx`, `Shell.tsx` and
nothing else, and removes the `Strip.tsx` ↔ `lib/replay.ts` cycle.

##### `app/src/shell/Screens.tsx` (1,609 lines)

| Name | Lines | Exported | Kind | Feature | Imported by (outside Screens) |
|---|---|---|---|---|---|
| `DEFAULTS` | 48–84 | yes | const | F-51 / F-24 (the board's copy of SPEC 12) | — |
| `setting` | 86–89 | yes | function | F-51 | — |
| `applySettings` | 91–107 | yes | function | F-54 / F-50 / F-48 | `Shell.tsx` |
| `useSave` | 108–113 | no | hook | F-51 | — |
| `KeysEditor` | 114–196 | no | component | F-50 | — |
| `FONTS` | 199–209 | yes | const | F-54 | — |
| `FontPicker` | 210–253 | no | component | F-54 | — |
| `EditorPicker` | 255–295 | no | component | F-26 | — |
| `TextField` | 298–325 | no | component | F-51 | — |
| `keptSetting` | 327–331 | yes | const | F-51 / F-24 (mirrors core `kept`) | — |
| `saveAs` | 333–343 | no | function | F-51 / F-25 | — |
| `readText` | 345–353 | no | function | F-51 | — |
| `EXPORT_WAIT_MS` | 359 | yes | const | F-51 | `Screens.test.tsx` |
| `ConfigFile` | 361–465 | no | component | F-51 / F-24 (settings and layouts as a file) | — |
| `clampScale` | 467–470 | yes | function | F-54 | `Shell.tsx` |
| `NumberField` | 474–513 | no | component | F-51 (F-16 with `cents`) | — |
| `Settings` | 514–830 | no | component | F-51 (rows for F-13/14/15/16/17/18/20/26/36/42/48/54) | — |
| `RiskRules` | 833–953 | no | component | F-09 | — |
| `WATCHERS` | 955–963 | no | const | F-10/11/12 | — |
| `WatcherSwitches` | 966–992 | no | component | F-10/11/12 | — |
| `SessionRow` | 993–1006 | yes | interface | F-52 (the `sessions` row) | `Home.tsx`, `PaneMenu.tsx` |
| `SPEEDS` | 1010–1011 | yes | const | F-27 | — |
| `Sessions` | 1012–1279 | no | component | F-52 (Follow F-42, Replay F-27, keep/delete F-20) | — |
| `FORMATS` | 1280–1282 | yes | const | F-25 | — |
| `download` | 1283–1295 | yes | function | F-25 / F-51 | — |
| `EXPORT_ERRORS` | 1297–1298 | no | const | F-25 | — |
| `Export` | 1299–1430 | no | component | F-25 | — |
| `TITLES` | 1431–1438 | no | const | F-51–F-53, F-22, F-25 (the dialog titles) | — |
| `Help` (lazy) | 1441–1442 | no | const | F-53 | — |
| `HelpBoundary` | 1444–1462 | no | class | F-53 | — |
| `Screens` | 1464–1504 | yes | component | the screen frame (F-50's `screen` field) | `Shell.tsx` |
| `ReplayBar` | 1506–1609 | yes | component | F-27 | `Shell.tsx` |

Reading of the table: five unrelated features share one file; the only cross-uses inside it are
`SPEEDS` (Sessions and ReplayBar), `download`/`saveAs` (Export and ConfigFile), `TextField`/
`NumberField` (Settings' pickers) and `setting`/`DEFAULTS`/`applySettings` (Settings, ConfigFile,
Shell). The split proposed under F-51's findings (Settings.tsx, Sessions.tsx, Export.tsx,
ReplayBar.tsx, Screens.tsx) cuts along those lines; `SessionRow` should go to `store/types.ts` and
`SPEEDS` with `ReplayBar`.

### E. Pane contract compliance (PAN)

Legend: *declared* = `manifest.slices`; *read* = what the pane actually reads through `useSub`/`useEntries`/`useWhole`/`useRest`/`getSub` (sub-level) or `useBoard` (board-level), beyond the slices; `req` = request answers kept on the sub (`project`, `file`, `taskOutput`, `fileChange`, `fileDiff`, `fileHistory`, `approvals`), which are not slices. Tests: tile? = a rendering at tile size (for a list pane: the full view at `TILE`); full? = the full view from a fixture.

| id | kind | timeline | declared slices | also read (undeclared) | tile? | keys handled | test tile? | test full? | alert? | Counters? |
|---|---|---|---|---|---|---|---|---|---|---|
| commands | passive | yes | calls, status, events | `diffs` (`Full.tsx:242`) | none (list) | failures_only, next_entry, prev_entry, sync, expand, open_editor, copy, copy_more, find_next, find_prev | yes | yes | yes (`index.ts:19-24`) | yes "N ✗" |
| messages | passive | yes | events | `olderEvents` (`:309`) | none | notes_toggle, next_entry, prev_entry, sync, expand, copy, find_next, find_prev | yes | yes | no | no |
| diffs | passive | yes | diffs, calls, turns | — | none | next_entry, prev_entry, sync, expand, diff_side, open_editor, copy, copy_more, find_next, find_prev | yes | yes | no | yes "N files · side by side" |
| turns | passive | yes | turns | `marks` (`:114`) | none | next_entry, prev_entry, find_next, find_prev | yes | yes | no | no |
| todos | passive | no | todos | — | none | toggle_done, todo_sort | yes | yes | no | yes "done/total" |
| recap | passive | yes | turns, findings, session | — | none | — | yes | yes | no | no |
| errors | passive | yes | errors | `skipped`, `skippedShapes` (`:234-235`), settings `ack:errors:*` | none | toggle_done, ack, next_entry, prev_entry, sync, expand, copy, find_next, find_prev | yes | yes | yes (`:410-414`) | yes unseen count |
| questions | passive | no | questions, status | — | 380×220 | — | yes | yes | yes (`:179-187`) | no |
| files | passive | no | files, diffs, session | req `project`, `file` (`:207, :222`), `connection` | none | files_touched, files_view, files_history, sync, open_editor, copy, copy_more | yes | yes | no | yes "N changed" |
| cost | passive | no | cost, turns | settings `notify.compaction_share`, `budget.day_usd`, `outliers`; board `spend` | 380×220 | — | yes | yes | no | yes total · % · "of today" |
| tests | passive | yes | tests, findings, turns, events | — (events read on **main** only, `:123`) | none | sync, expand, copy, copy_more | yes | yes | no | yes "P ✓ F ✗" |
| tasks | passive | no | background, status | req `taskOutput` (`:144`), settings `ack:tasks:*` | none | toggle_done, failures_only, expand, ack | yes | yes | no | yes "N ◐ M ✗" |
| web | passive | yes | web | — | none | sync, expand, copy, copy_more | yes | yes | no | yes count |
| git | passive | no | git, session | — | 360×200 | — | yes | yes | no | yes "N uncommitted"/"clean" |
| timeline | passive | yes | timing, turns | — | none | — (ignores `filter`) | yes | yes | no | no |
| context | passive | no | context | `skipped` (`:119`) | 360×200 | — | yes | yes | no | no |
| system | passive | no | **system** (not in `SLICES`) | board `system`, `systemHistory` (`:45, :106`) | 360×200 | — | yes | yes | no | no |
| notes | passive | no | session | `turns.order` (`:38`), `notes`, `marks`, `markList` | 380×220 | new_entry | yes | yes | no | no |
| history | passive | no | files, session | `selection.file` (`:42`), req `fileHistory`, `fileChange`, `connection` | none | expand | yes | yes | no | no |
| page | **active** | no | (none) | `args.url/page`, `connection`, `ui.menu/screen` | 260×160 | — | yes | yes | no | no |
| runner | active | no | status | settings `games.runner.best` | 300×160 | (GameFrame takes raw keys) | **no** | yes | no | no |
| snake | active | no | status | settings `games.snake.best` | 300×200 | (GameFrame takes raw keys) | yes | yes | no | no |
| plot | passive | no | turns, cost | `generation` (`:98`), `args.series` | 340×200 | — | yes | yes | no | no |
| approvals | passive | no | questions | req `approvals`, `session.id`, `connection` | none | copy, copy_more | **no** | yes | no | no |
| agents | passive | yes (changes.md B10) | calls, background | events via `fullOutput(id, sub)` (`:151`) | none | expand, sync | **no** | yes | no | yes "N running · M done" |
| user pane (`registerUserPanes`) | manifest's | manifest's: yes unless `timeline: false` (`:450-452`, changes.md B9) | manifest's | — (bridge posts only the declared) | manifest's or {0,0} | none (messages) | no | 800×500 | no | no |

Every built-in pane goes through `definePane` and passes its check (a `Tile` with a threshold, or `tile: false`): verified by reading each manifest above.

### F. The Shell trait: what the core promises hosts (FOL)

##### Promise
SPEC 7.7 (the trait with `notify`, `open_url`, `set_tray`, `save_file`, `page`, `alert`,
`recording`; `NoopShell` for serve and tests; `TauriShell` in the app (SPEC's name; the type is `AppShell`, `app/src-tauri/src/shell.rs:22`); "the trait as built is
in crates/core/src/shell.rs", review DOC-14). Beyond SPEC 7.7's list the trait has
`new_window` (owner's note 10), `open_path` (note 7), `launch_at_login` (review BRD-2) and
`webhook_test` (note 31), all with default no-op (or "no webhook here") bodies, so a host
implements the four required ones and opts into the rest.
##### Code (FOL)
- `crates/core/src/shell.rs:11` `enum PageOp` — `Show{url, x, y, w, h}`, `Hide`, `Close`, `Back`, `Reload`, `CloseAll`: what a web page pane asks of its child webview (F-80).
- `crates/core/src/shell.rs:41` `struct Alert` — `event` (`approval`, `question`, `finished`, `finding`, `idle`, `task` per the doc), `session`, `turn`, `state`, `kind` (`danger`/`secret` for a finding), `url` (`serde(skip)`): the webhook body (F-15); the core has no network code.
- `crates/core/src/shell.rs:59` `trait Shell: Send + Sync` —
  - `:61` `notify(title, body, session, turn)` **required** — a system notification; clicking opens the board on that session and turn (F-13; hub.rs:2103, 2206).
  - `:63` `open_url(url)` **required** — the system browser (F-26's editor URLs and links; requests.rs:378).
  - `:66` `set_tray(&TrayInfo)` **required** — tray icon/menu/tooltip for the newest live session (F-32; hub.rs:1986).
  - `:68` `save_file(suggested_name, content) -> io::Result<Option<PathBuf>>` **required** — ask where and save; `None` = cancelled (F-25's export save; requests.rs:383).
  - `:72` `page(id, PageOp)` default no-op — `id` is `<window>/<page>` (`main` or `wN`, note 10) (F-80; requests.rs:397).
  - `:76` `new_window(session: Option<&str>)` default no-op — another board window, on a session when given; the board never opens one itself (F-34; requests.rs:395).
  - `:80` `open_path(&Path)` default no-op — a file of ccboard's own folder (Edit rules…, F-09/F-51; requests.rs:389; the hub checks the file exists first).
  - `:83` `alert(&Alert)` default no-op — every notification event while `webhook_url` is set (F-15; hub.rs:2130).
  - `:86` `recording(on)` default no-op — recording toggled from the board (F-19/F-32's tray item; requests.rs:164).
  - `:90` `launch_at_login(on)` default no-op — the setting changed (F-24/F-32; requests.rs:168).
  - `:94` `webhook_test(url) -> Result<u16, String>` default `Err("no webhook here…")` — one test post, blocking up to 5 s, called from a hub thread (F-15; hub.rs:844).
- `crates/core/src/shell.rs:103` `struct TrayInfo` (`state: LiveState`, `since`, `project` folder name, `turn`, `waiting: Option<Waiting>`), `:118` `enum Waiting` (`Approval`, `Question{options}`), `:130` `TrayInfo::of(state)` — never a command or a question's text (the notifications' rule).
- `crates/core/src/shell.rs:143` `struct NoopShell`, `:145` `impl Shell for NoopShell` — the four required methods do nothing; `save_file` returns `Ok(None)`.
##### Tests (FOL)
- None exercise the trait directly. `NoopShell` appears only as `HubConfig.shell` in `crates/core/tests/replay_speed.rs::a_first_subscription_to_a_220_mb_log_stays_small` *(bench, `#[ignore]`)* and `crates/core/tests/memory_owners.rs::where_the_memory_goes_when_a_big_session_is_opened` *(bench, `#[ignore]`)*. The hub's own tests (PRO area, `crates/core/tests/hub*.rs`, not read here) are where a recording `Shell` would assert `notify`/`set_tray`/`alert` calls; the implementations are `app/src-tauri/src/shell.rs:44` (`impl Shell for AppShell`, SYS/F-32..F-34, F-80) and `crates/serve/src/webhook.rs:70` (`impl Shell for WebhookShell`, the wrapper that posts `alert`s and forwards the rest).
##### Shares
- `TrayInfo.state: LiveState` and `TrayInfo.waiting` — from F-05's status and F-65's open question (hub.rs:1965-1986).
- `Alert.event`/`kind` — F-13's `Notifier` decides the event; F-15 posts it; `Alert.url` is the `webhook_url` setting (F-24).
- `PageOp::Show`'s `url` is `http`/`https` only — checked by the hub before `page()` (F-80, requests.rs).
- `Shell::open_path` ← `rules_init` (F-09); `Shell::open_url` ← `editor_url` schemes (F-26, SPEC 12's allowed list).
- `Arc<dyn Shell>` in `HubConfig.shell` (F-28) — one shell per hub; `WebhookShell` wraps the host's (DECISIONS 6.2).
##### Not covered
- The `Alert.event` doc (shell.rs:44) lists six events; SPEC 12 names `budget` (9.10) and `compaction` (9.11) as webhook events too. Either the doc is stale or those events do not reach `alert` — PRO/SYS to confirm (hand-off).
- `save_file`'s `io::Result<Option<PathBuf>>` contract (error vs. cancelled) is asserted nowhere in core.
- `webhook_test`'s 5 s bound and "secret parts left out" are promises of the implementations, not checked by any core test.
- `NoopShell::webhook_test` returns the default error text: the `webhook_test` frame on `ccboard serve` without `WebhookShell` would answer "no webhook here" — serve wraps it, so unreachable; untested.
##### Findings for changes.md
- SPEC 7.7's method list is stale by four methods (`new_window`, `open_path`, `launch_at_login`, `webhook_test`); SPEC says "the trait as built is in shell.rs", so the code is the reference, but a one-line pointer per method to its note would help. Nice to have.
- `Alert.event` doc vs SPEC 12 webhook events (above): nice to have, confirm with PRO.

### G. Behaviour no feature id names (each area's "unlisted features")

#### ADP/STA
- **Hook fast path for the last to-do list**: `adapter/claude/todo.rs:220-283` `last_in_log` reads
  only the lines that can make a list (regex over bytes, then the ids' results, then the last
  timestamped line) so the SessionStart hook stays under 50 ms (review.md B.8). Tested by
  `crates/core/tests/adapter.rs::the_last_todo_list_without_parsing_every_line`. Belongs under
  F-08 (hook) but is implemented in ADP; propose naming it in F-08's Code list.
- **Drift shapes without values** (phase 9.5a): `adapter/mod.rs:50-99` `shape` with `MAP_HOLDERS`;
  used by `real_logs.rs` to print survey shapes. Part of F-01 above; worth its own line in F-36
  (diagnostics) if the shapes are ever written to the debug log.
- **Adapter resume from an offset** (`ClaudeAdapter::resume`, review.md B.7) is F-07's history on
  demand; listed under F-01 here.

#### FOL
- **Recent projects** — `crates/core/src/follow/locator.rs:701` `recent_projects(claude_dir, limit)`: the `cwd`s of the most recently written logs, newest first, one stat per log (FOL-4). Tested in `locator.rs::project_folder_under_another_name_is_found_by_cwd`. Used by the app's first-run / project picker (SYS to confirm the caller). Fits no id; propose **"F-82 Recent projects list (first run, project picker)"** or fold into F-05.
- **Project folder found under another encoded name** — `locator.rs:448` `project_dir` + `:464` `learn_cwds`: a Claude Code project folder whose name does not encode to the folder (a moved project, a different encoder) is found by the `cwd` in its logs. Part of F-05 as written above; worth its own line in FEATURES if the owner wants F-05 to stay "the order of sources".
- **The project's file list and preview** — `crates/core/src/project.rs:31` `files`, `:47` `git_files` (`git ls-files --cached --others --exclude-standard -z`, read-only, `core.fsmonitor` not run per STA-14), `:68` `walk` (skips `SKIP_DIRS` and hidden folders, cut at `MAX_FILES` 20,000), `:117` `preview(root, path, never, home)` (inside the project only after `canonicalize`, nothing under a folder in `never`, no hidden file of `home` and nothing in a hidden folder of it when the project folder is `home` or above it, regular files only, 512 KiB cap, binary refused); tests `project.rs::tests::listing_the_files_runs_no_program_the_repository_names` *(unix)*, `::tests::a_folder_without_git_is_walked_without_the_noise`, `::tests::previews_stay_inside_the_project_and_skip_binaries`. This is **F-66 Files pane**'s core half (PAN); listed here because the file was in FOL's reading list. Hand-off below.
- **The preview's own-folder rule (issue 39)** — `project::preview(root, path, never, home)`: nothing under a folder in `never`, which the hub fills with Claude Code's folder, ccboard's data folder and, since the same issue's later fix, Claude Code's own `~/.claude.json` (`project::never_previewed`, which `hub.rs` `FileRead` calls; the file stands beside the folder and can hold MCP servers' keys) (a session started in the home folder has them all inside its project: the credentials file, `server.json` with the token, the archive). Tests: `project.rs` units `claude_codes_and_ccboards_own_folders_are_never_previewed` and `claude_codes_own_file_in_the_home_folder_is_never_previewed` (the file is refused with the project at the home folder and one above it; it read "secret" back before; `~/.profile` is refused too since the owner's second choice of 2026-12-22, with the note "a hidden file or folder of your home folder: not read"). The home folder's hidden files and folders (`~/.netrc`, `~/.ssh` and the like) are the owner's choices, below; a project's own hidden files (`.env`) are still previewed.
- **The preview opens regular files only (issue 38)** — a named pipe, socket or device gets "cannot read it" (opening a pipe waits for a writer for ever, under the hub's lock). Test: `project.rs` unit `a_named_pipe_is_not_opened`. The `calls` table (issue 31): `index.rs` `Pending.calls` holds the entries, copied in `feed`; `tests/store.rs::every_call_of_a_long_session_is_indexed`. A background task's output path with spaces (issue 38): `background.rs` `output_file`, unit `output_files_and_exit_codes`.
- **Two more of issue 38** — a replay asked for again is greeted once (`hub.rs` `greet(…, switched)`, `Hub::receive` skips `switched` for a `replay` frame; `tests/hub.rs::a_replay_asked_for_again_is_greeted_once`); a call running across a prompt keeps its time (`state/timing.rs` `calls` holds the call's turn; the time is split between the two turns when the result comes, and a call with no result adds none: issue 39; `tests/state/timing.rs::a_call_running_when_a_queued_prompt_starts_the_next_turn_keeps_its_time`).
- **Brought over from agents' worktrees, 2026-12-22 (each test reported failing first)** — issue 38: `panes/tests/reveal38.test.tsx` (the tests pane's `revealKey`). Issue 34: `panes/games/games.test.tsx` › "a game whose pane lost the board's focus leaves the keys to the board (issue 34)"; `shell/keys34.test.tsx`, the three tests that use `filterThenLeave`. Issue 35: `layout/pause35.test.tsx`; `transport/ws.test.ts` › "a layout or a setting saved while disconnected goes out when the connection is back (issue 35)". Issue 39: `shell/Screens.test.tsx` › "export: an answer to an earlier click is never saved by a later one (issue 39)"; `panes/notes/notes.test.tsx` (two tests, `notesLoaded` in `store/store.ts`, `SubSaved` in `layout/Board.tsx`) and `store/apply.test.ts` › "a switch forgets the old session's notes until the new one's come (issue 39)" (not seen failing); `panes/page/page.test.tsx` › "a layout's address is checked as a typed one is: the board's own and a script are no address (issue 39)"; `tests/export.rs::a_redacted_json_export_always_parses` (`export/json.rs` `document`/`serialize`, `redact.rs` `redact_document`); `export/redact.rs` unit `an_assignment_s_value_is_taken_whole`; `tests/watchers.rs::a_heredoc_body_with_a_command_substitution_is_read`. Not reached: a late answer to a first Export click after a second; the notes pane with no database.
- **Issue 26, 2026-12-22** — `follow/status.rs` `StatusReader::scan` (every live file on each read; an ended run counts as dead): `tests/follower.rs::{a_second_process_on_the_session_is_seen_while_the_first_one_lives, a_process_that_ended_does_not_hide_one_that_runs}`; of two that run, the one shown is chosen by state before time (issue 39, F-05's `rank`). `adapter/claude/assistant.rs` (the main thread's answer forgets its unanswered calls; `BoundedMap::retain`): `tests/adapter.rs::an_answer_forgets_the_calls_that_never_got_a_result`. `hub.rs` `fill_followed` (the row's state from the follower when inferred): `tests/hub.rs::a_status_word_this_build_does_not_know_is_read_from_the_log_in_the_running_list_too`. Not reached: a reused pid; an unfollowed session with an unknown status word.
- **Issue 39, the owner's choices, 2026-12-22** — `project.rs` `home_hidden` (a hidden file of the home folder, or a file in a hidden folder of it, is never previewed when the session's folder is the home folder or, since the review of 2026-12-22 (2), a folder above it such as `/Users` or `/`: `home.starts_with(root)`, the path judged relative to home; `paths::home_dir`, passed by `hub.rs` `FileRead`): unit tests `project::tests::the_home_folders_hidden_folders_are_never_previewed` and `::a_project_folder_above_the_home_folder_hides_its_hidden_folders_too` (`home/.ssh/config`, a file deeper in it and, since the second choice of that day, a hidden file directly in the home folder, `.netrc` also through `src/..` and `home/.profile`, are refused with "a hidden file or folder of your home folder: not read"; `other/.ssh`, a project's `.github` and `code/.env` further down and the top folder's own hidden folder are read; `.ssh` was read before the first choice, `.netrc` and `.profile` before the second: the three tests' assertions changed with it, their names kept, no test added); not reached: the hub's passing of the home folder. `footprint.rs`'s row says both, and SECURITY.md's generated table follows it. `shell/Screens.tsx` `ConfigFile` (Import… lists and asks): `Screens.test.tsx` › "settings: Import… reads the file and sends its settings and layouts (phase 9.5b)" and "settings: Import… changes nothing when the answer is Cancel, and says so when the file changes nothing (issue 39)".
- **Debug log plumbing** in `crates/core/src/paths.rs:85-170` (`DEBUG_LOG`, `DEBUG_FLAG`, `debug_wanted`, `current_debug_log`, `debug_log`; tests `paths.rs::tests::the_flag_file_turns_the_debug_log_on`, whose temp folder is removed before it is made: issue 36) — **F-36**'s (SYS). Not FOL's; noted so SYS cites the right lines.

#### PRO

Behaviour in these files that no F-id in the skeleton names:
- **The debug heartbeat and the board's `log` frame** (note 20): `Beat`, `heartbeat`, `board_line`, `log_settings` (hub.rs:53-159, 1506-1549). Belongs to F-36 (debug log) — SYS should claim the `Beat` surface; the tests `the_heartbeat_says_who_is_connected_and_how_far_each_session_is_read` and `a_board_log_line_keeps_short_plain_facts_only` live in `tests/hub.rs`.
- **The tray's glance** (phase 9.2c): `tray_owner`, `tray_info` (hub.rs:2040, 2418; its project name is `project_name`, which a notification's title uses too since step 6.3, F-13), tests `a_replay_never_moves_the_tray`, `only_the_newest_live_session_moves_the_tray`, `the_tray_gets_a_glance_without_content`. F-32 (the tray) is the app's; the hub chooses *which* session and builds `TrayInfo` (no content).
- **Git on a worker** (`refresh_git`, `GitRead`, `git_due`/`git_at`/`git_job`, hub.rs:1823-1866; `GIT_EVERY`), test `git_is_read_for_a_new_session_and_after_tool_results_only` and `hub_slow_git.rs`. F-71 (Git pane) should carry the hub half: read for a new session and after a tool result, at most every 2 s, never while catching up or for a replay.
- **The files pane's `project_files`/`file_read`** (hub.rs:401-415, 1026-1038; `project_root`), test `the_project_folder_is_listed_and_read_inside_only`, `hub_slow_listing.rs`. F-66 (Files pane) should carry it: git's list else a walk, 20,000 at most, 512 KB preview inside the project folder only.
- **`skipped` frames** (`send_extras`, `extras`): the adapter's drift counters and shapes to the board, on change and in every greeting (PRO-1) — F-01/F-64/F-73 ("skipped") on the board side; the hub half has no owner in the skeleton.
- **`shell save`** (requests.rs:379-387): the board saves a file through the host; part of F-25/F-55 (export, copy); no test in PRO.
- **`state_get`** (hub.rs:1426): a slice snapshot on demand — F-41/F-07; tested in `history_and_state_on_demand`.
- **`Hub::run`** (hub.rs:494): the tick loop itself; untested.

#### STO
- **`store/change.rs::change`** — the history pane's "show this change" from an archived log (additions 1.3): in no skeleton entry by name; it belongs to F-76 (History pane) with F-26's mechanics.
- **`archive::write_atomic` / `write_atomic_synced` / `temp_next_to`** — a general atomic-write utility used by F-08 (settings.json, synced), F-09 (rules.toml), F-19 (meta.json), F-26 (.diff); its link/mode/temp-name guarantees (SYS-3, SYS-29, SYS-30) are tested under F-19 here but are F-08's promise.
- **`db::quick_check`** — exists and is tested, called by no production code.
- **`search::newest`** — the prompt library (9.3a) behind an empty query; part of F-22/F-52.
- **`settings::drop_acks`** — BRD-21's cleanup; part of F-20/F-64/F-69.
- **`config::kept`** — the rule for which settings travel in a file; part of F-24.
- **`export::best_copy`** — "the archive unless the original has more"; used by `ccboard export` only (F-39).
- **`transcript::Transcript::only_turn`** — one-turn exports (9.3d), part of F-25.
- **`diag::machine`, `diag::log_panics`, `diag::marks`** — the header, crash capture and "which runs leave a mark" rules of F-36.
- **`footprint::resolve`** — `ccboard audit`'s path substitution (F-39/F-37).
- **`index::parse_with_watchers`** — the whole-file parse with findings. `reindex` and `index_file` no longer use it (issue 39: `index_file` feeds a chunk at a time); no caller is left.

#### SYS

Things the SYS files implement that no F-NN names:

- **`ccboard panes dev`** (`crates/cli/src/panes.rs:64`): a server with a live-reloaded pane from its folder, `?pane=<id>` in the URL, `Hub::set_dev_pane`/`pane_changed`, the dev pane served first by `routes.rs:149-155`. Belongs under F-56 (PAN) but the server and command halves live here; tested by `panes_dev_stops_cleanly_on_sigterm` and, since issue 39, `panes_dev_says_what_it_allowed_without_asking`.
- **`ccboard config export/import`** (`crates/cli/src/config.rs`) is F-24's CLI; listed there presumably, but its one test (`config_export_then_import_into_a_fresh_data_folder`) is in `cli.rs`.
- **`ccboard import-ccview`** is named in F-39's title; SECURITY's row and, since 2026-12-22, help 70-command-line.md (the keep marks) promise it; the code is `import.rs`.
- **The restart** (`menu.rs:373` `app.request_restart()`, DECISIONS note 21): quit, then `open -n` of the bundle (Tauri's). No test; the Linux/Windows behaviour of `request_restart` is **verify first**.
- **The tester kit** (`Makefile:66-72` `make tester`: the .app, TESTER.md, two `.command` scripts, SECURITY.md zipped) — DECISIONS 9.13.
- **`make bench`** (`Makefile:88-91`) and `bench.yml`: three ignored suites in release with `CCBOARD_BENCH_SLACK`; the CLI's `the_hook_answers_in_under_50_ms` is one of them.
- **The placeholder board** (`crates/serve/board/`): the one page served when `app/dist` is absent and the page Tauri embeds as `frontendDist` (never shown).
- **Tray glance lines** (phase 9.2c) are part of F-32 but not in SPEC 3.7's text.
- **`debug-runs/<pid>.json` run marks and the "ended without quitting" report** (SECURITY rows; `diag::close_run`) — F-36 core half, exercised from `main.rs:170-172` and `lib.rs:147`.
- **The `Hub::put_settings` from the app** for `recording`, `launch_at_login`, `windows.open` — the app writes settings the board also writes; the board learns of them through the hub's settings frames (PRO).

#### BRD-1

Things these files do that no F-NN names:

- **Layouts of the previous tool converted** (`layout/tree.ts:27-46,67` `fromCommand`; `{"claude": true}` leaves dropped): a compatibility feature of F-45 for the owner's saved layouts; tested ("leaves saved by the previous tool are converted").
- **Notices** (`lib/notice.ts`: one line for 3 s in the strip; `copied`): SPEC E.6 "Toasts"; shared by every feature; tested in `App.test.tsx` "notices: zoom and copy say what happened, then go after 3 s". Not a skeleton entry; lives between F-42 (the strip) and F-55.
- **Seen/ack entries** (`lib/ack.ts` `useAck`: `ack:<pane>:<session>` settings keys, saved with `settings_put`): `docs/DECISIONS.md:425-428`; used by errors and tasks (F-64, F-69). No test in these files.
- **Links** (`lib/links.ts` `linkProps`, `webLink`, `openUrl`): in the app a click sends `shell open_url`; only `http(s)` drawn as links (review PAN-12). Tests: `lib/links.test.tsx` › "in a browser tab a link opens a new tab", › "in the app a click asks the server to open the system browser". Belongs with F-35/F-30 and F-59/F-70.
- **Older entries** (`lib/older.tsx`: `OlderNote`, `useDropped`, `useTooOld`): the capped slices' `dropped` (additions 9.2) and the "turn N is older than this pane keeps" notice. No test in these files (pane tests: PAN).
- **The turn rule and sticky head** (`lib/TurnBar.tsx`): `TurnBar`, `TurnHead`, `usePreview` (the owner, 2026-12-01). No test here.
- **Formatting** (`lib/format.ts`: `duration`, `size`, `money`, `localDay`, `localTime`, `parseTs`): tests `lib/format.test.ts` › "durations, sizes, money", › "localDay is the calendar day where the user is", › "localTime is the day and time where the user is, to the minute (BRD-8)". The board's tests run in `Etc/GMT+3` (UTC-3, no summer time; `vite.config.ts` `test.env.TZ`): on CI's UTC machines "local, not UTC" could not fail (issue 36). › "the tests run in a time zone that is not UTC" asserts the offset is 180 minutes in January and July, so a machine where the setting did not take fails; `notes.test.tsx`'s Ctrl+n test asserts the same. Seen: with the product reading the UTC day and hour the three tests fail; started with `TZ=UTC` before, they passed. Not seen on Windows.
- **Dev pane address** (`transport/live.ts:63-67` `devPane`: `?pane=<id>` for `ccboard pane dev`, step 8.2): F-56's board half; untested here.
- **The build**: `app/vite.config.ts:12-24` `woff2Only` (strips the `.woff` fallbacks from the font stylesheets, 300 kB of 1.3 MB), `:32` `target: "safari15"`, `:43` `fs.allow ../docs/help` (F-53), `:57-60` vitest jsdom with `test-setup.ts`, and `env: { TZ: "Etc/GMT+3" }` for the tests only (issue 36). `app/eslint.config.js:15-18` turns off `react-hooks/refs` and `react-hooks/set-state-in-effect` on purpose (the board's ref-in-render and store-sync patterns). F-37/F-38 territory.
- **The fake transport** (`transport/fake.ts`) and the recorded frames `tests/fixtures/frames/mixed.json`/`web.json` (`ccboard dump-frames`, `docs/DECISIONS.md:130-131`): the test harness every board test rests on; `test/board.tsx` `showPane`/`reset`/`counted`.
- **Window-hidden following** (`useUi.windowVisible` → `useNewDivider`'s `away`): E.4's `app_blurred`; tested in `following.test.tsx` (the divider while in the background).

#### BRD-2

Things the shell does that no F-id in the skeleton names, or that a skeleton line names only in
passing:

- **The notice area** (SPEC E.6 "Toasts"): `useCurrentNotice()` rendered in the strip
  (`Strip.tsx:881`, `:961`), `notify()` in `lib/notice.ts` (3 s). Every feature uses it; no entry
  owns it. Tested by `App.test.tsx` › "notices: zoom and copy say what happened, then go after 3 s".
  Suggest a line under F-46 or a new F-id in section F.
- **The offline words** ("· disconnected · last update N ago", "refused: open the address the
  server printed", `Strip.tsx:936–944`): the strip's half of F-40; `App.test.tsx` › "disconnected:
  the strip says so with the last update" covers the first, nothing the `refused` words.
- **"No Claude Code session found in a project yet. Run `ccboard init`…"** (`Strip.tsx:964–965`,
  the `none` frame): the strip's half of F-05/F-08; untested on the board.
- **The startup layout wait** (`LAYOUT_WAIT_MS`, `layoutWait`, `Shell.tsx:33–35`, `:389–411`;
  owner 8b): named by no skeleton line; tested by three `App.test.tsx` "at startup…" tests. Belongs
  under F-45 or F-41.
- **System samples only while a system pane is on screen** (`Shell.tsx:367–388`, SPEC 2.2/F-31's
  board half: `system_on`/`system_off` by `wantSystem`, incl. Home and the zoom): no test in the
  shell files (the system pane's test may cover it, PAN).
- **User-pane registration on connect** (`Shell.tsx:307–318`: `panes` request, `registerUserPanes`
  once per list): F-56's shell half; tested in `userPanes/` (PAN).
- **`windowVisible`** from `visibilitychange` (`Shell.tsx:491–497`): F-57's input; tested in
  `following.test.tsx` › "entries that arrive while the window is in the background go under the
  divider" (BRD-1).
- **The debug-log trace lines** (`trace`, `Strip.tsx:69–75`, the `log` frame): F-36's board half
  (note 20); tested by `Strip.test.tsx` › "each live change says what the board saw and did, with
  no folder in it (note 20)".
- **`BoardContext` / `BoardApi`** (`context.ts`): the one seam between the shell and the transport
  (`send`, `copy`, `history`); `lib/ack.ts`, `lib/editor.ts`, `lib/links.ts` import it. No
  skeleton line; F-40 or F-41 should name it.
- **Settings and layouts as a file** (`ConfigFile`, phase 9.5b): F-24 names `ccboard config`; the
  board's Export…/Import… has no line of its own. Tested (three tests under F-51).
- **The replay-speed default 10×** and the Sessions bar's speed select: F-27/F-52 overlap, no owner.

#### PAN
Behaviour the code has that no F-entry or document names:
- **↑/↓ step entries like a click** in commands, diffs, messages, errors, turns (`next_entry`/`prev_entry`, fixed arrows in `lib/keys.ts:202-215`); the owner asked for it on 2026-12-01 (comments) but help/20-panes.md does not list it.
- **Expand all / collapse all** buttons in commands (`Full.tsx:269-278`) and diffs (`:571-580`) — E.6 names them; help does not.
- **Sticky turn head** (`TurnHead`) in commands, diffs, messages — help mentions it for Commands only.
- **Commands' `Ctrl+O`** opens a Bash/edit call's file without a menu (`Full.tsx:239-247`) — help's Commands section does not list `{key:open_editor}`.
- **Diffs' `Y`** copies a unified patch with `---/+++` headers (`:544-564`); **files' double-click** copies the full path; **web's `Y`** copies "title url" lines; **errors' `y`** copies title + detail.
- **Tasks: "moved to background after the 2-min timeout"** label and the once-a-second elapsed clock only while Claude works (`tasks/index.tsx:62-72`).
- **The to-dos empty hint** with `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` and the Help item (`todos/index.tsx:29-33`).
- **Context: the permission mode is amber for `auto`/`bypassPermissions`** (`context/index.tsx:28, :53-57`).
- **Cost: "assuming a 1M window"** past 200k (`cost/index.tsx:110`).
- **Plot's context series** sampled while the board is open (`plot/index.tsx:86-107`).
- **Page: the browser-tab back stack** of typed addresses (`page/index.tsx:234, :243`), and `↗` as a `_blank` link in a tab.
- **Runner `r`** restarts; **snake swipe and tap** (`snake/index.tsx:110-132`).
- **User panes: `pane dev` reload** (`paneReloads`), the `found` message, `settings.*` — all in USER_PANES.md but not in SPEC 9.2.
- **`fullOutput` / `useOldOutputs`** — reading an old call's output from the log, shared by commands, tests, agents (review PAN-8/9/10); SPEC 9.7b says it for commands only.

### H. Facts across areas (each area's hand-offs)

What one area's reviewer found that another area's code depends on. Read these before
changing a feature that another area implements half of.

#### ADP/STA
- The `turns` slice entry carries `cost_usd: Option<f64>` per turn (`turns.rs:79`), priced at the
  session's own rates by `since_saved`; `None` before the first `cost-state`, `Some(0.0)` for a
  turn whose model is not yet in `modelUsage` (PAN: check `lib/outliers.ts` skips zeros, not
  only nulls).
- `ToolCall.input` and `ToolResult.content` leave the adapter unbounded (a Write's content can be
  megabytes, `assistant.rs:17`); the slices slim or bound them (`slim`, `head_tail`, `bounded`,
  `PROMPT_MAX`); the event ring's memory bound is FOL/PRO's (review STA-12 / 9.7).
- `AssistantText.final` is `stop_reason != "tool_use"`, so a `null`/absent `stop_reason` is
  `final: true` (`assistant.rs:21`); FOL's live-status inference "your_turn" relies on it.
- `SessionMeta.cwd`, `project`, `git_branch` are fixed to the first line that has them
  (`mod.rs:180-189`); `title` and `claude_version` follow the latest; `last` is the last timestamp.
- `Event.uuid` is set from the line (`mod.rs:208`) and is `Finding.call_id` for secrets in prompts
  and claims (review STA-18); watchers (F-10, F-11) depend on it.
- `Finding.quiet` is serialized only when true (`model.rs:420-421`) and not read by any slice:
  `turns.flags`, `errors`, `findings`, `calls.risk` all count quiet findings. PRO/notify decides.
- `Op::Remove { dropped }` carries the slice's running total (`state/mod.rs:85-94`); BRD must
  store it with the slice for the "N older entries not shown" line (SPEC E.9.2).
- `Keyed` serializes as a plain list, so `calls`/`diffs`/`errors`/`findings` snapshots are
  `{ "<field>": [entries], "dropped": N, ... }` (see `Calls` at `calls.rs:74-78`); the board keys
  entries by `Upsert.key` (call id, or the entry's number for errors/findings).
- `State::apply` runs slices in a fixed order (`state/mod.rs:206-223`); deltas of one event are
  emitted in that order and PRO groups them per slice (`ServerFrame::State.deltas`, review PRO-14).
- The questions slice holds only AskUserQuestion and `risks`; permission prompts and dialogs are
  the live status (`questions.rs:1-3`): the board merges both (BRD/PAN F-65).
- `errors` has no entry for a failed background task (only F-69's `Task.status`): if the owner
  wants it listed, it is a one-arm change in `errors.rs:apply` plus a test.
- `git.since` is the first event's timestamp, set by `Git::apply` (`git.rs:279-281`); the hub's
  worker reads it (`hub.rs:1854`). Nothing else sets it.
- `tests` parses `ToolResult.content`, which is the *preview* when the output was spilled; a
  long test log may show `parsed: false`. STO/PRO: the spilled file is readable on demand; a
  summary re-read is possible there.
- `ClaudeAdapter::resume` starts with empty pending/answered maps, so FOL's history on demand
  can produce `orphan-result` counts that STA turns into the errors pane's drift line.

#### FOL
- **ADP (F-01/F-02/F-03):** the follower relies on `ClaudeAdapter::resume(turn, lines)` (follower.rs:144), `pending_ids()`, `pending_calls()`, `lines_seen()`, `meta().turns/title/cwd` — these are contract surface; `RereadPlan::run` assumes "the first line read is a prompt, counted as `from.turn`". A seek stops when `meta().turns >= n` right after the prompt line is fed (follower.rs:289-295). `tailer::line_ms` uses `adapter::claude::time::parse_ms` on the raw `"timestamp"` value.
- **STA (F-04/F-58/F-61/F-64/F-65/F-68):** findings are plain `Event`s cloned from the source event's envelope (`seq`/`ts`/`turn` of the call or answer; `uuid: None` for risk) — slices must tolerate two events with the same `seq`. `AWAITING_APPROVAL` (model.rs:400) is dropped by `errors.rs:228` and recognised by `questions.rs:89`. `State::set_skipped`/`set_rules_problem` are called only when a batch had events (follower.rs:326-331): a `rules.toml` fixed while the log is quiet is reported on the next event, not at once. Watchers call `state::testruns::{detect, parse_output}` and `state::turns::normalize`.
- **PRO (F-13/F-15/F-24/F-28/F-29):** (1) `Follower::restart()` resets `Watchers` to default — after `batch.reset` the hub's `switched()` (hub.rs:1869) does **not** reconfigure; either fix it in `restart()` (FOL's proposal) or call `configure` there. (2) SPEC 12 says a `rules.<name>.level` for a non-built-in name "is refused": confirm `settings_put` does that (requests.rs) and whether `config import` bypasses it; the core applies such a level to a user rule of that name (risk.rs:589, 619). (3) `Batch.replay` is false almost at once for a paced replay with speed > 0 — if the board relies on `replay: true` to suppress animations during a replay, it gets none. (4) `Alert.event` doc lists six events; SPEC 12 names `budget`/`compaction` as webhook events — reconcile. (5) The hub polls `live_sessions` once a second (DECISIONS 3.2); `pid_alive` is a `sysinfo` refresh per file per second — cheap, but it is the hub's budget.
- **STO (F-19/F-21):** `store/index.rs:263` and `store/archive.rs:98,185` build `Watchers::default()` — the built-in rules only, with **no** `rules.toml`, no settings overrides and no switches: an archived session's `risk` column and recorded findings can differ from what the live board showed (a rule turned off live is on in the index). DECISIONS 6.1 covers the file; the overrides are new since note 7. The recorder tails the same log independently of `Tailer` (not read here).
- **SYS (F-33/F-36/F-39):** the app's Help → Install/Update/Remove hook… uses `hook_setup::{snippet, merge, remove, registered, command_for}` and writes `settings.json` itself; `registered().missing` drives "Update hook…" (FLW-1). `ccboard hook` with any event name other than Notification/Stop/SessionEnd writes a pointer (hook.rs:40-54) — if the app ever registers more events, that must change. `paths.rs:85-170` is F-36. `project.rs` is F-66's.
- **BRD (F-41/F-42/F-48):** `follow.on_new_session`/`follow.on_session_end` are only **named** in core (`follow/mod.rs:17,20`); the policy lives on the board. `LiveSession.has_log` (status.rs:321) gates a tab (note 34). After FLW-3 `Target::Any` never moves once live files were seen (locator.rs:552-557): "F", back-to-live and restart pick sessions on the board (DECISIONS 2026-12-09).
- **PAN (F-56/F-66/F-80):** `panes::Manifest.rest` carries `tileThreshold`, `keys` etc. untouched; `csp()` allows `'unsafe-inline'` scripts/styles and `img-src data:`; `connect-src` is exactly the accepted origins (space-joined). `project.rs` (`files`, `preview`, `MAX_FILES`, `MAX_PREVIEW`, `SKIP_DIRS`) is F-66's core half; its three unit tests are listed above under Unlisted. `PageOp` (shell.rs:11) is F-80's host contract: `Show` carries CSS-px coordinates from the window's top left; `CloseAll` on a board reload.
- **All:** every `.jsonl`/pointer/live-file fixture in these tests is made up under a `TempDir`; no test reads `~/.claude`. Time is injected everywhere (`with_clock`, `with_birth`, `set_mtime`, `Instant` arithmetic in `pace_tests`), except `Tailer::paced`'s `Instant::now()` seams exercised by `a_paced_replay_gives_lines_by_their_time` with condition waits.

#### PRO

Facts the other reviewers need from the PRO side:
- **Frame names the board must handle** (server → client, `SERVER_TYPES` frames.rs:945): `welcome`, `session`, `none`, `snapshot`, `events`, `state`, `status`, `select`, `recorder`, `system`, `skipped`, `notes`, `marks`, `layouts`, `layout`, `settings`, `sessions`, `search`, `task_output`, `replay_state`, `project_files`, `file`, `file_change`, `file_history`, `stats`, `days`, `approvals`, `panes`, `pane_reload`, `query`, `export`, `error`, `pong`, `live`, `webhook_test`, `rules`, `file_diff`, `spend`. Error codes the hub emits: `silent`, `no_slice`, `no_archive`, `wrong_session`, `unknown_rule`, `too_big`, `no_store`, `bad_frame`, `session_running`, `delete_failed`, `no_session`, `no_such_file`, `bad_format`, `bad_shell`.
- **Order on subscribe** (BRD F-41): `session` → `snapshot` chunks (`more: true` … last with `before`) → one `state{snapshot}` per `SLICES` entry → `skipped` → `recorder` (only when a recorder exists) → the cached `status` (only if one was sent before). `none{project, recent}` instead when there is no session yet, followed later by `session{switched: true}` + the same greeting.
- **A frame for an unknown `sub` or a sub without a session gets silence**, never `error` (BRD must not wait on `notes_get`, `marks_get`, `history`, `state_get`, `task_output`, `project_files`, `file_read`, `file_diff`, `approvals`-with-no-session is answered). A store failure also gets silence (requests.rs:18-31).
- **`status.sub`** is filled per subscriber by `with_sub` (hub.rs:2499); every other broadcast frame is built per sub name by `broadcast`.
- **`live` on connect** carries `turns`/`cost_usd`/`title` from the *last* `live_sessions` pass; and `live` is re-sent to every client whenever any followed session's cost or turn changes (hub.rs:1562) — BRD should treat `live` as frequent.
- **`select` is not echoed to the sender's other subs** (skip by client id, hub.rs:900) and crosses live ↔ replay entries on the same log.
- **`replay_pause`/`replay_speed`/`replay_seek`/`replay_step` on a live sub** produce no reply; `replay_state` comes only for replay entries.
- **`hello.v` is unchecked** by the hub; serve (SYS F-30) checks the token and `hello` timing (4403/4408).
- **`Hub::receive` can block its caller** for a whole catch-up (`Build::run`, hub.rs:475) — serve runs it on a per-client blocking thread with that client's frames serialized (routes.rs:287-291), so a client's own pings queue behind its subscribe; see the F-28 finding (silence drop mid-Build).
- **`Shell` calls under the lock**: `notify`, `set_tray`, `alert`, `page`, `new_window`, `open_path`, `open_url`, `save_file`, `recording`, `launch_at_login` — SYS/app must keep them non-blocking (the app's `notify`/`set_tray`/`page` use `run_on_main_thread`; `save_file` is the one to check).
- **`new_window.session`** reaches the app unvalidated (requests.rs:395).
- **`settings_put` is answered to the sender only**; `Hub::put_settings` (the tray) broadcasts. With two windows (note 10) the second window's Settings screen is stale until it asks again.
- **Settings keys the hub reads** (STO/BRD): `recording`, `launch_at_login`, `webhook_url`, `notify.{approval,question,finished,danger,secret,task,budget,compaction,idle_minutes,quiet_from,quiet_to,compaction_share}`, `budget.{day_usd,week_usd}`, `archive_days`, `archive_max_mb`, `archive.keep_projects`, `rules.*`, `claims.enabled` and the other `WatchConfig::is_key` keys, `pane:<id>`, `follow.lock`/`follow.last`/`ON_NEW_SESSION`/`ON_SESSION_END` (debug header only).
- **Store functions the hub calls** (STO): `settings::{get_all, put, recording_change, launch_at_login_change, keep_projects, record_approval, suggest}`, `notes::{notes_get, notes_set, marks, set_marks, replace_marks}`, `layouts::{list, get, put, delete}`, `search::{search, sessions, days, stats, history, spend, local_day_start, local_week_start, iso}`, `archive::{Recorder, clean_archive, delete_session, set_kept, mark_kept, archive_bytes, write_atomic}`, `change::change`, `query::{open_readonly, query_readonly}`, `db::{open, vacuum}`.
- **Follower API the hub depends on** (FOL): `Follower::{new, with_tailer, catch_up, poll (Batch{events, deltas, replay, reset}), history, kept, dropped, events_of_turn, reread_plan, read_bytes, live, doing, waiting_on, replaying, replay_turn, replay_state, set_paused, set_speed, seek, session, adapter, state, state_mut, watchers_mut}`, `Tailer::paced`, `Locator::{new, poll}`, `recent_projects`, `live_sessions`, `watch_into`, `json_size`.
- **Worker threads the hub spawns** (SYS footprint): `ccboard-history`, `ccboard-follow`, `ccboard-record`, `ccboard-git`, `ccboard-vacuum`, plus an unnamed one per `webhook_test`.

#### STO
- **Under the hub lock:** `Recorder::poll(db)` after every follower poll (`hub.rs:1658-1661`); `clean()` on the tick (`hub.rs:1493-1498`; `CLEAN_FIRST` 120 s after the first tick, `CLEAN_EVERY` 3600 s; only while `cfg.record` and with a DB); `record_approval` (`hub.rs:1702-1711`, recording on, never a replay); `check_budget` every 60 s (`hub.rs:2168-2208`); every `requests.rs` store call (notes, marks, layouts, settings, sessions, keep, delete, approvals, stats, days, spend). **Off the lock:** `search` and `export` (`requests.rs:325` comment; `hub.rs` `receive`), `file_diff` and `file_change` (`hub.rs:487-510`; the latter since changes.md B18), `take_over` on the `ccboard-record` thread with its own connection (`hub.rs:1750-1756`; `db::open(...).ok()` — None on failure), `vacuum_later` on `ccboard-vacuum` (`requests.rs:801-813`).
- **Id validation is the hub's and, since issue 39, the hook's (one function, `paths::safe_id`; `cli.rs::the_hook_refuses_an_id_with_a_colon_or_a_leading_dot`):** `safe_id` (`hub.rs:714-719` then, `paths.rs` now: non-empty, no `.` first, no `/`, `\`, `:` or `..`; issues 37 and 39) guards `export`, `replay`, `SessionsDelete`, `SessionsKeep`; the store refuses the same names on a delete (`store/archive.rs:716`, issue 39: `tests/store.rs::deleting_a_name_that_is_not_a_sessions_id_removes_nothing`) and builds its other paths from the id unchecked; the HTTP export repeats the hub's checks (`routes.rs:211-213`); the CLI never deletes by a user-typed id.
- **For SYS (F-39):** `ccboard clean --archive-days 0|--archive-max-mb 0` removes nothing (changes.md A2: 0 is no limit in `clean_archive`, for every caller; `crates/core/tests/store.rs::a_limit_of_zero_is_no_limit_for_every_caller`).
- **For SYS (F-30):** the HTTP export (`routes.rs:222-247`) attaches no notes/bookmarks and has no `lines=`; redaction defaults on, `redact=0|false` turns it off; it does not call `safe_id` but repeats its three checks.
- **For PRO (F-29/F-52):** `sessions_reply` (`requests.rs:333-349`) calls `archive_bytes` (a full directory walk) and `mark_kept` on every sessions frame; `marks_frame` dedups turns (`requests.rs:356-358`) so duplicate bookmark rows are hidden on the wire.
- **For PAN (F-56):** a user pane with `permissions.query` reaches `query_readonly` and can `SELECT * FROM settings` — `webhook_url`, `keys`, `pane:<id>` values of other panes, `ack:` lists — and `notes`/`bookmarks`. Read-only, but a disclosure surface the pane permission text should name.
- **For FOL/F-08:** the hook never opens the debug log (`main.rs:151-153`) and opens the DB with a 200 ms busy wait (`hook.rs:236`); it uses `notes_get`/`notes_set` only.
- **For SYS/F-36:** `paths::debug_log` → `diag::prune_logs` → `diag::retention` → `db::open` (read-write, migrations, 5 s busy) runs before the subscriber logs anything, for every command with the flag on.
- **For ADP:** `parse_ms` (`adapter/claude/time.rs:5-21`) accepts no milliseconds, 1–3 fraction digits, `Z`/`z`/`±HH:MM`/`±HHMM`, and a space instead of `T`; the store and exports depend on exactly this (`updated`, `spend`, `local_day`, `add_turns`, `utc`). `Transcript::load`, `parse_with_watchers`, `resume` and `change` each create a fresh `ClaudeAdapter` and re-read the whole log: an adapter change changes the index, the exports and the diffs together.
- **For STA (F-04/F-60/F-66/F-68):** the indexer writes rows straight from `State` slices (`index.rs:70-92, 163-226`); `diffs_for`/`is_file_change`/`normalize`/`versions`/`first_originals_from_log`/`detect`/`parse_output`/`result_status` shape every export. A slice key or field change is a schema-level change for F-21 and an expected-file change for F-25.
- **For BRD (F-51):** settings keys the store knows but SPEC 12 does not list: `debug.keep_days`, `debug.keep_mb`. The board's defaults table (`Screens.tsx:76-81`) duplicates `ARCHIVE_DAYS`/`ARCHIVE_MAX_MB`/`KEEP_DAYS_DEFAULT`/`KEEP_MB_DEFAULT` by value.
- **For the docs reviewer:** SECURITY.md is generated from `footprint.rs` between its markers; EXPORT.md and SCHEMA.md are the other two generated/compared documents (`export.rs`, `query.rs` tests); drifts found are listed under F-37 and F-26.
- **Tests outside STO that pin this area's behaviour:** `crates/core/tests/hub.rs::{sessions_are_kept_and_deleted_but_never_one_followed, the_archive_is_swept_with_the_retention_settings, file_diff_writes_the_turns_or_the_sessions_diff_under_diffs, a_day_over_its_budget_notifies_once, export_refuses_a_session_id_that_leaves_the_archive, without_recording_settings_and_layouts_still_work, recording_can_be_switched_while_running, bookmarks_keep_their_line_and_label, notes_for_another_session_are_refused, bookmarks_for_another_session_are_refused, turning_recording_off_tells_the_boards_and_the_archive_stops_growing}`; `crates/cli/tests/cli.rs::{sessions_grep_stats_history_reindex, export_to_stdout_and_to_a_redacted_file, export_finds_the_folders_session, approvals_with_nothing_recorded, clean_removes_stale_locks_and_old_sessions_only_when_asked, audit_lists_the_real_paths, import_ccview_copies_the_archive_notes_marks_layouts_and_keys, query_is_read_only_and_answers_the_letter_count, config_export_then_import_into_a_fresh_data_folder, debug_on_off_and_send_work_without_the_app, debug_send_zips_no_macos_dot_underscore_files, the_debug_log_is_written_only_when_asked}`.

#### SYS

- **PRO (F-28):** the 60 s silence rule of SPEC 8 item 6 lives, if anywhere, in the hub; `routes.rs:306`'s reason text claims it. Confirm the hub drops a silent client and after how long; confirm the per-client queue bound that triggers 1013.
- **PRO (F-28/F-29):** `requests.rs:392-395` `new_window` and `:389` `open_path` are correct, but the shell they call is `WebhookShell` in both the app and `ccboard serve`; the fix is in `crates/serve/src/webhook.rs`. Suggest a core test that every `Shell` default method is overridden by `WebhookShell` (a compile-time trick: a trait without defaults, or a test shell that panics in defaults).
- **BRD (F-40/F-42/F-45):** a browser tab from Help → Open the board in your browser, from `ccboard serve`, or from `window.open` on "New window" in a tab has no `window=` param and therefore uses `main`'s scoped keys (`last`, `follow.pin`, `follow.last`): two boards fight over one layout and follow target. Say whether intended; if not, the tab could pick a label of its own (`t1`…) that the app ignores (`is_board` would reject it — fine).
- **BRD (F-40):** the token in the browser tab's address lands in browser history before `sessionStorage` takes it; the help should say so (F-35).
- **BRD (F-50):** `menu-actions.json` is the contract between `menu.rs::items` and `hash.ts`; a new menu item needs both tests updated.
- **PAN (F-56/F-80):** `/panes/<id>/…` is the server's route (`routes.rs:143`) but the CSP, `Accepted` and `panes::file` path rules are core's; the board's iframe sandbox is BRD/PAN's. The app half of the Web page pane reports no error to the board when `add_child` fails.
- **STO (F-24):** `windows.open` travels in `config export` (`config.rs:19` `kept`); decide whether a machine-local setting should.
- **STO (F-36 core):** `diag::zip` is macOS-only (`ditto`); SECURITY's "a folder elsewhere than macOS" relies on it. `debug send`'s fallback to `.` without a Desktop is the CLI's.
- **FOL (F-08 core):** `hook_menu.rs` and `init.rs` both rebuild "ours" through `hook_setup`; the app's start-up notice reads `~/.claude/settings.json` at every start (`check_moved`) — the SECURITY row says "at start and when you click", which matches.
- **DOC:** SPEC 3.6's menu list lacks six items the menu has (F-33 findings); SPEC 3.7/E.2.2's "on that session" is narrowed by a DECISIONS line (changes.md B12, F-13); SPEC 7.7's trait listing lacks `new_window`, `open_path`, `launch_at_login`, `webhook_test` (it points at the code, so acceptable); DECISIONS 2026-12-05 · 4.4's "10.13" is now wrong for `tauri.conf.json` (F-38 finding).

#### BRD-1

- **To the Strip/shell reviewer (BRD-2 / SYS, F-42, F-43, F-33):** the `live` logic (`apply.ts:139-166,355-449`) has no unit test in this area; the reconnect-while-ended gap (F-42 Not covered); `shell/Shell.tsx:46,108,517` write `subs.main.selection` for `[`/`]`/`B`/search whatever leaf is focused (note 17 gap); `shell/Strip.tsx:947-957` the paused button sends `catch_up` to every leaf (catches `s2` up too: matches the test, check against the owner's intent); the circular import `lib/replay.ts` ↔ `shell/Strip.tsx`; `lib/summary.ts:5-6` importing `shell/Strip`; the `.leaf`/`.vlist`/`[data-split]` DOM contract that `Shell.tsx:293-296,463-466`, `Strip.tsx:950-952` and `Board.tsx:37-43,151-153` share; `shell/shell.css:260-264` is where the "pulses three times" promise lives; `theme.css:81` the reduced-motion one.
- **To the panes reviewer (PAN, F-58…F-81):** the panes own the wiring of `VirtualList` (`onScrollUp`/`onBottom`/`onUserTop` → `pause`/`follow`/`place`), `useJump`/`userTop`, `useFind`/`useFindCount`, `useNewDivider`, `useCostly`, `useFileDiff`, `useAck`, `useDropped`/`useTooOld`, `TurnBar`/`TurnHead`; their tests are the only cover for those hooks in a real pane. Two VirtualList findings (scrollbar drag; re-anchor on a taller last entry) change what every reading pane does. `PaneManifest.timeline`/`tile`/`alert` drive `Board.tsx:125-129` and `edge.ts:30`. SPEC 9.2 says keys are declared in the manifest; `keys.ts` `panes` lists them instead.
- **To the user-panes/SDK reviewer (F-56):** `userPanes/index.tsx:231,261-266` subscribes to `useBoard` and reads `subOf(all, sub)` and `generation`; `transport/live.ts:65` `devPane`; `useBoard.queryReplies`/`paneReloads` written at `apply.ts:96-111`.
- **To the protocol/hub reviewers (PRO, F-28/F-29; SYS, F-30):** the board drops `PER_SUB` frames for unknown subs (`apply.ts:63-65`) and ignores `PER_SUB` frames without `sub`; `requestHistory` relies on `events {history, turn, more, sub}` (PRO-9); `error` frames carry no request id (`useFileDiff` finding); `useSubTargets` re-sends `subscribe`/`replay` on every open (and twice in dev under StrictMode); `ws.ts:59` resets the backoff on `onopen`, before `welcome`; `FRESH` assumes the hub sends `live` and `settings` on every connect (note 30, `docs/DECISIONS.md:792`).
- **To the core/state reviewer (STA, F-04):** `store/slices.ts:28-44` `SHAPES` mirrors the Rust snapshots' field names and keys (`calls` by `id`, `diffs`/`tests`/`web` by `call_id`, `background` by `task_id`, `errors`/`findings` by `id`, `turns`/`files`/`timing` as maps); a renamed field in Rust silently makes a slice empty on the board (`fromSnapshot` reads `obj[shape.field] ?? {}`/`[]`). Worth a shared fixture check (`tests/fixtures/frames/mixed.json` already is one, through `apply.test.ts`).
- **To the desktop app reviewer (F-34, F-35, F-32):** `main.tsx:21-30` sends `shell page close_all` for `<label>/all`; `main.tsx:37` uses `navigator.clipboard` in the webview; `lib/editor.ts:93` and `lib/links.ts:10` route through `shell open_url` when `inApp()`; `lib/editor.ts:31-33` Windows paths.
- **To the settings reviewer (F-24, F-51):** keys the board reads from `useBoard.settings`: `editor_url`, `outliers`, `ui_scale`, `theme`, `density`, `font_sans`, `font_mono`, `keys`, `follow.pin`, `follow.last`, `follow.*` (Strip), `ack:*`, `pane:*`, the games' scores; `followAgainSeconds` is in `useUi` (Settings → Catch up after), with the default repeated in `follow.ts:13` and `ui.ts:79`.

#### BRD-2

Things found while reading my files that live in another reviewer's area, or need one:

- **BRD-1 (`lib/subs.ts`)**: `showHere` on a leaf that already has a `sub` gives the old one up first
  (changes.md B2, F-44); `closePane` / a loaded layout dropping a leaf with
  a `sub` never unsubscribes it; `useSubTargets` (`Board.tsx:396–419`) then resubscribes the
  orphan on every reconnect.
- **BRD-1 (`lib/replay.ts`)**: a refused `replay` ends by its `req` (changes.md B5, F-27); the
  import cycle with `Strip.tsx` (`lib/replay.ts:4` ↔ `Strip.tsx:12`); `lib/summary.ts:5` imports
  from `Strip.tsx`.
- **PRO (frames)**: since changes.md B5 an `error` carries its request's `req`, which `Sessions`,
  `useFileDiff` and the replay match by; `Export` (`EXPORT_ERRORS`) still matches by code and a
  "newest error before the ask" marker, the `export` frame naming no request (issue 39); a
  `sessions` reply goes to its asker by the `req`'s prefix (changes.md B6, F-43); the `settings`
  frame carries no defaults, so `DEFAULTS` is a copy of SPEC 12 (F-51 finding).
- **PRO / F-40 (`transport/connect.ts`, not read)**: whether `settingsLoaded` and `liveKnown` are
  both reset when a connection opens; the restore effect (`Strip.tsx:420–468`) assumes both come
  fresh per connection (`liveKnown` is, per `Strip.test.tsx` "a reconnect forgets the running
  sessions…"; `settingsLoaded` is not tested).
- **STA (`store/apply.ts`)**: `keptTabs` excludes hidden ids so a hidden session that ends while
  on the board leaves the board on a tab-less session (F-42 Not covered); `endedOnArrival` is right.
- **SYS (`app/src-tauri/src/menu.rs:449`)**: reads `menu-actions.json`; the test pairs with
  `hash.test.ts`. New window: `shell new_window {session}` (`Strip.tsx:213`) and `shell save`,
  `shell open_path` (Screens) are the `shell` actions the server must keep accepting.
- **SYS / F-35**: a browser tab opened by "New window" relies on `sessionStorage` being copied by
  `window.open` for the token (`ws.ts:13–26`); "verify first" on WebKit.
- **PAN / F-56**: user panes declare no keys into `DEFAULT_KEYS`, so the keys editor's `clash()`
  cannot see them (SPEC 9.2 promise; F-50 Not covered).
- **PAN / F-46**: the "…" `more` state in `PaneFrame` outlives a view change (F-46 finding) —
  `ShowsMore` in `lib/fit.ts` is the only setter.
- **Docs**: SPEC 12 has no rows for `debug.keep_days` / `debug.keep_mb` (Settings shows them,
  `Screens.tsx:805–812`); the help's `40-screens.md` does not mention the 10 s minimum for
  "Back to the pinned tab after", nor that `follow.return*` is shared by every window while the
  pin is per window; SPEC E.6 "Resize keys… not built" is stale (E.9.3 built them).

#### PAN
- **BRD (F-45/F-46/F-48):** `Board.tsx:125-128` makes every `timeline: false` pane `atLatest: true` for ever; a user pane's manifest decides since changes.md B9 (`userPanes/index.tsx:450-452`; USER_PANES.md says so). Also: does the frame open a filter box on `/` for panes that never read `filter` (timeline, history, approvals, agents, plot, …)? `modeFor` for a user pane with `tileThreshold {0,0}` is always full — intended?
- **STA/BRD (F-41/F-31):** `system` is declared as a slice name but is not in `SLICES` (`store/types.ts:228-242`); is `sub.changed.system` ever set, so the system pane's edge lights? If not, either add it or make `useEdge` read a board-level change time for board-level panes.
- **STA (F-04):** the edge lights only from declared slices; commands reads `diffs`, notes reads `turns`, agents/tests read events — decide whether the manifests should declare them (edge noise) or the rule should allow "reads but does not watch".
- **PRO/STO (F-22/F-28):** the user-pane bridge forwards `query` SQL unchanged (`userPanes/index.tsx:177-187`); read-only enforcement and the 64 KB `pane:<id>` cap are the server's second line — confirm both are tested there. `task_output` limits (256 KB / 40 lines), `file_diff`'s `.diff` file, `project_files`' 20,000 cap and its cost when files re-asks on every new changed file (`files/index.tsx:211-215`).
- **PRO (F-29):** `Selection.call` may be `null` from errors' `stepEntry` (`errors/index.tsx:280`) and files' `showChange` (`files/index.tsx:305`); confirm the `select` frame schema accepts null.
- **SYS/F-16:** cost's `Counters` sends `spend` per cost change per cost pane (`cost/index.tsx:129-132`).
- **DOC:** SPEC 9.2's `PaneManifest`/`PaneProps` lag `types.ts` (no `size`, `zoomed`, `toggleZoom`, `setFound`, `args`, `setArgs`, `timeline`; keys are in `lib/keys.ts`, not the manifest); Appendix D's "web pane" tile wording; DECISIONS 4.3's iframe sandbox list; USER_PANES.md's "calls your listeners" on re-`init`; help's missing ↑/↓, expand-all, commands' Ctrl+O.
- **Release checklist:** `make examples` after an SDK change (the examples' `pane-sdk.js` copies are gitignored build outputs and, on this machine, older than `sdk/pane-sdk/src/index.ts`).
