# docs/FEATURES.md review (read-only), snapshot a42b6b9

Checked against a `git archive` of a42b6b9. HEAD moved during the review (8c7dfba, 998fe5e landed after; neither touched FEATURES.md) and the tree had uncommitted work in background.rs, project.rs, store/index.rs, tests/store.rs. Nothing in the repository was changed. Stopped at the deadline: see "Completeness" at the end.

## Main finding
The 20 fix commits of 2026-12-11/12 (changes.md A2–A6, B1–B18) changed code and added tests without touching FEATURES.md (A1's commit only added a space before the title on line 1). So the map still lists as open ("Should fix", "Blocks v1", "untested") things fixed and tested 11 days ago. The 2026-12-22 commits mostly added a new line per issue but left the older contradicting notes in place.

## 1. Tests the map names that do not exist (complete)
740 Rust references (`path.rs::name`, `::name`, `{a, b}` lists) all resolve: 0 missing, 0 moved. About 610 TS references (`› "name"`): these are wrong:
- L5180 `lib/resume.test.ts` › "a quote in the folder is escaped" — no such test. The file has "a folder's name never runs as a command when the line is pasted (CodeQL)" and "an id that is not a session id is left out: --resume alone asks" (both unmentioned).
- L4092 `Home.test.tsx` "an ended session the archive already lists has one card, not two (issue 5)" — renamed by 6bc54c6 to "…not two; one that ended on an earlier day has none (issue 5)".
- L1325 `webhook.rs::every_shell_method_reaches_the_host` "eight methods … `new_window` and `open_path` are not in the list" — the test now calls ten, both included (A1).
- L3102 `the_app_side_items_send_no_hash` "the eight `APP_SIDE` ids" — `APP_SIDE: [&str; 9]` now (todo_menu's id); L3085's id list lacks `menu:todo-tools`.
- L3142 keys34.test.tsx: both names lack their " (issue 34)" ending. L2661 "the replay bar…" is an abbreviation of "the replay bar: start again, pause, step, …(note 15)".
Checked and cleared: L3959, 3965, 3974, 4636 (template names), L4434–4436, 4744 ("pane ›" shorthand).

## 2. Names that are gone or elsewhere (2,641 names in 1,210 "path + name" bullets checked against the named file; 7,610 identifier tokens checked for "exists anywhere")
Gone from the code:
- `DELETE_ERRORS` (L4942, 4993 "`app/src/shell/Screens.tsx:1008` `DELETE_ERRORS`", 4994, 5028) — removed by a6802ff (B5, request ids).
- `DIFF_ERRORS` (L2481 "`lib/OpenMenu.tsx:26` `DIFF_ERRORS = […]`", 2491, 2504, 2538) — same commit.
- `until_stopped` (L2932, L3647) — now `ccboard_serve::Stop` `watch`/`wait` (8b55ecd); L2908 has the new one.
- `TauriShell` (L7368, 7391) — the type is `AppShell` (app/src-tauri/src/shell.rs:22).
- `settings_set`, `layout_set` (L2168, 2169, 2176) — frames are `settings_put`, `layout_put`.
- `Batch{events, replay, status, state_deltas}` (L671) — the field is `deltas`.
- `BackgroundTask.task_id` (L6381) — the type is `state::background::Task`.
- L4577 `app/src/lib/older.ts` — the file is `older.tsx`.
Not errors (proposals in the text): `clampShare`, `store_failed`, `conflicts_with`, `scrollend`.

## 3. Stale "Should fix / Not covered / untested" notes (partial: found by keyword per fix, about 80 of 1,149 note bullets read; evidence is the commit body plus the test present, code read where marked ✓)
Blocks v1 / should fix, already fixed:
- L1345, 2474, 3231, 3244 webhook lacks `new_window`/`open_path` — fixed A1 ✓ (webhook.rs:89, :92).
- L1747, 1755, 7609 `clean --archive-days 0` deletes the archive — A2, `store.rs::a_limit_of_zero_is_no_limit_for_every_caller`.
- L2285, 2289 HTML export loads images — A3, `export.rs::html_exports_load_no_image`.
- L729, 738, 1006 `Follower::restart` drops overrides — A5, `watchers.rs::a_rule_turned_off_stays_off_after_the_log_is_replaced`.
- L2826, 2834, 2835 Build-race leak, dropped `switched` — A6, `hub.rs::a_client_gone_while_its_session_is_read_leaves_no_follower_behind`, `::none_subscribers_are_greeted_when_another_clients_subscribe_finds_the_session`.
- L2504, 2538, 2728, 5014, 5027, 5028 no request id / `askedDelete` / no replay error path — B5, `frames.rs::a_request_id_rides_on_the_frames_that_take_one`, `hub.rs::a_request_id_comes_back_on_the_answer_and_on_the_error`, apply.test "an error with the replay's request id ends the replay and its tab (changes.md B5)".
- L4103, 5013 Home and Sessions share one `sessions` field — B6 (`homeSessions`, `menuSessions`).
- L4653, 4660, 4661 scrollbar drag, taller last row — B1, VirtualList.scroll.test "a scrollbar drag is the user's scroll too (changes.md B1)", VirtualList.grow.test "a taller last row re-anchors the end while following".
- L4149, 4154, 4157, 4195, 4654, 4662, 7648 `backToMain`/`showHere` leaks, "have no unit test", "`unsubscribe` frame is never asserted" — B2, lib/subs.test.ts (2 tests, asserts `unsubscribe`).
- L4039, 4050 hiding the pinned tab — B3, Strip.test "× on the pinned tab unpins before hiding it (changes.md B3)".
- L4255 "`Divider` has no test", L4261 — B4, Divider.test.tsx "a cancelled drag stops moving the divider".
- L3767 backoff reset in `onopen` — B8, ws.test "a socket closed before any frame keeps backing off (changes.md B8)".
- L3819 (selection part), 3828 — B11, apply.test "none clears the selection with the session (changes.md B11)".
- L2508 `encodePath` Windows — B14, editor.test "a Windows path keeps its drive and turns its backslashes (changes.md B14)".
- L5357, 5358, 5364 user panes never see a pause; SDK second init — B9, userPanes.test "a user pane is linked to the board's place unless its manifest says timeline false (changes.md B9)" (SDK half has no test).
- L4598, 5844, 6836 agents `timeline: false` — B10 ✓ (agents/index.tsx:126). L5778, 5781 turns has no `y` — B10 ✓, turns.test "y copies the selected turn's prompt (SPEC 3.3; changes.md B10)". L6421 and the tasks half of L4601 — ✓ `exact[0] ?? cursor ?? …` (history's `rows[0]` half still true). L6140 `project_files` per file — ✓ 2 s debounce. L4600 stale `sub` — ✓ commands/data.ts deps.
- L1196 notifiers never pruned; L2129, 2133 `settings_put` not broadcast — B12, `hub.rs::a_sessions_notifier_goes_with_its_last_entry`, `::a_settings_change_reaches_every_other_client`. L1230 SPEC 3.7 "on that session" — narrowed in DECISIONS (B12).
- L3233 a bad `windows.open` aborts setup ✓ (lib.rs:68-77 warns); L2176 "`windows.open` … travel" ✓ (`config.rs::tests::a_machines_own_settings_stay_out_of_the_file`); L2327 silent failed save ✓ (shell.rs:103-107); L3704, 3714 `ps --kill` fixed 1 s ✓ (ps.rs polls up to 5 s) — all B13.
- L3304 browser "New window" keeps `?window=` ✓ (Strip.tsx:221 deletes it); L2395 one `.diff` per (session, path) — B17 (scope in the name; "never cleaned up" still true).
- L861, 870 unknown hook event writes a pointer ✓ (hook.rs:56); L6748, 6750 `file_change` under the lock ✓ (hub.rs:491) — B18.
Stale because of 2026-12-22:
- L998 "Not covered: a heredoc's body is still read as commands …; `rm -rf ../..` and `./*`" — `watchers.rs::heredoc_bodies_and_climbing_deletes_are_classified` (named at L973).
- L1183 "Not reached: notices held for quiet hours by an entry that switched…", L1262 "No hub-level test of quiet hours", L1263 "the hub path cannot be tested without the clock", L1265 — a42b6b9: `Hub::set_minute_for_test`, `release_held`, `hub.rs::notices_held_for_quiet_hours_are_summed_up_after_the_entry_left_their_session` (idle-reminder half of L1262 still true at hub level). L1191 "never removed" is wrong since B12 / issue 27.
- L3667 "Not reached: the app's Install hook… still goes through `merge`" — 74727c7, `a_settings_file_whose_hooks_is_not_an_object_is_left_as_it_is` (named at L908).
- L3234 "w2 hidden + New Window opens `w3` … Right" — issue 16: a hidden window is shown first (`windows::tests::new_window_shows_a_hidden_window_before_it_makes_one`, L3199).
- L6384 task `output_path` "trusted as Claude Code wrote it" — issue 24: only a `.output` file (`a_task_output_is_never_read_from_a_file_that_is_not_an_output_file`, L2387).
- L4256 `isPreset` (`constructor`, `__proto__`) untested — issue 33 test named at L2389 (not read; likely stale).
After the snapshot: L6582 "`self.calls.clear()` at every prompt … Nice to have" — fixed by 998fe5e (`a_call_running_when_a_queued_prompt_starts_the_next_turn_keeps_its_time`); L2835 "greeted twice" touched by 8c7dfba (`a_replay_asked_for_again_is_greeted_once`); L399 `output_file` and L1390's "Not reached" are being changed by uncommitted work (not checked).

## 4. Tests the map does not mention (complete at a42b6b9: 1,069 tests found by text, 599 Rust + 470 TS; 33 unmentioned in 20 files)
- crates/core/tests/hub.rs (12-22): a_client_gone_while_its_session_is_read_leaves_no_follower_behind; none_subscribers_are_greeted_when_another_clients_subscribe_finds_the_session; notices_held_for_quiet_hours_are_summed_up_after_the_entry_left_their_session; a_sessions_notifier_goes_with_its_last_entry; a_settings_change_reaches_every_other_client; a_request_id_comes_back_on_the_answer_and_on_the_error
- crates/core/tests/store.rs: a_limit_of_zero_is_no_limit_for_every_caller
- app/src/userPanes/userPanes.test.tsx: "a user pane is linked to the board's place unless its manifest says timeline false (changes.md B9)"
- app/src-tauri/src/todo_menu.rs (L888 describes, does not name): the_label_follows_the_setting; on_writes_the_one_line_and_off_takes_it_out_again; what_the_user_wrote_is_left_byte_for_byte; the_question_shows_the_exact_line_and_the_file
- app/src/shell/keys34.test.tsx: 2 (naming drift only, see 1)
- crates/core/tests/watchers.rs: a_rule_turned_off_stays_off_after_the_log_is_replaced
- app/src/shell/Home.test.tsx: 1 (the rename, see 1)
- app/src/shell/Strip.test.tsx: "× on the pinned tab unpins before hiding it (changes.md B3)"; "with no session yet the strip says how to start: the menu in the app, the command in a tab"
- crates/core/tests/frames.rs: a_request_id_rides_on_the_frames_that_take_one
- app/src/lib/resume.test.ts: the two named in 1
- crates/core/src/store/config.rs: a_machines_own_settings_stay_out_of_the_file
- app/src/lib/editor.test.ts: "a Windows path keeps its drive and turns its backslashes (changes.md B14)"
- app/src/store/apply.test.ts: "an error with the replay's request id ends the replay and its tab (changes.md B5)"; "none clears the selection with the session (changes.md B11)"
- app/src/panes/turns/turns.test.tsx: "y copies the selected turn's prompt (SPEC 3.3; changes.md B10)"
- app/src/transport/ws.test.ts: "a socket closed before any frame keeps backing off (changes.md B8)"
- app/src/layout/Divider.test.tsx: "a cancelled drag stops moving the divider"
- app/src/lib/subs.test.ts: "back to main stops the subscription's countdown and clears its following"; "a leaf shown another session gives its previous one up first"
- app/src/lib/VirtualList.scroll.test.tsx: "a scrollbar drag is the user's scroll too (changes.md B1)"; VirtualList.grow.test.tsx: "a taller last row re-anchors the end while following"
- crates/core/tests/export.rs: html_exports_load_no_image
After the snapshot, also unmentioned: a_replay_asked_for_again_is_greeted_once, a_call_running_when_a_queued_prompt_starts_the_next_turn_keeps_its_time, and (uncommitted) a_named_pipe_is_not_opened.

## 5. The six features of 2026-12-22 (complete)
- todo_menu.rs: entry at L888 (under F-08; code and tests in one bullet, unit tests unnamed). F-33 not updated (L3085 ids, L3102 "eight").
- Settings row "This board in a browser": no Code bullet; only inside a Tests bullet at L4923 (F-51).
- `ccboard_serve::Stop`: entry at L2908 with its test; L2932 and L3647 still say `until_stopped`; L3381 names `StopSignals` (exists).
- `Hub::set_minute_for_test` (and `release_held`, its test): no entry anywhere.
- `project::preview`'s `never`: L7425 only (Appendix G, with its test); L7132 and L7424 not updated.
- `paneSelection`: entry at L5314 with its test.

## Completeness
1 complete. 2: path-anchored bullets and a whole-document "gone" check; a name moved to another file but cited without a path is not caught. 3 partial: about 80 of 1,149 notes read, chosen by keywords from each fix commit; docs/plans/issues.md was not read; a mechanical cross of all notes was not run. 4 complete at a42b6b9. 5 complete.
