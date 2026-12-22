# The tests' own review, 2026-12-22 (read-only agent; nothing was run)

Kept from the session of 2026-12-22 for the owner to triage (never a status). Fixed the
same day: 1 (`Env::archive` writes the file). Everything else is open.

## A. Can fail falsely (most likely first)

1. `crates/cli/tests/cli.rs` `clean_removes_stale_locks_and_old_sessions_only_when_asked`:
   a copied fixture's mtime against the real clock; would fail on the owner's Mac from
   2027-01-02. **Fixed 2026-12-22.** `Env::log` still copies.
2. `crates/core/tests/hub.rs` `an_archived_session_replays_at_its_pace_times_the_speed`:
   at 100x the whole of `mixed.jsonl` is due 263 ms after the tailer is made; a stall
   that long gives `first == all`. Fix: start at speed 1, assert, then `replay_speed`.
3. `crates/core/tests/hub_slow_history.rs` (`Release::drop`): the non-blocking writer
   open succeeds only if the reader is already in `open`; else the release is lost and
   the test times out. Fix: retry until the open succeeds, as `hub_slow_export.rs`
   `writer_once_read` does.
4. `crates/serve/tests/server.rs` `HELLO` = 1 s for every socket test: a stall over 1 s
   gives 4408 for 4403. Fix: 10 s by default, 1 s only in the 4408 test.
5. `hub.rs` `a_heavy_pane_query_never_holds_the_other_clients`: silence < 1 s. Fix: 3 s.
6. `hub.rs` two tests with `pongs >= MANY_PONGS`: a count that depends on the machine.
   Fix: `pong_times` and `longest_silence`.
7. The 3 s deadlines for "session b's frame" in `hub_slow_history.rs`, `hub_slow_git.rs`,
   `hub_slow_listing.rs`, `hub_slow_export.rs`, and `health_within(port, 3 s)` in
   `crates/serve/tests/slow_hub.rs` and `held_hub.rs`. Fix: 10 s.
8. `cli.rs` `init_changes_nothing_when_the_settings_cannot_be_read`: `chmod 000` does not
   stop root. Fix: return early when the file can still be read.
9. `hub.rs` `a_day_over_its_budget_notifies_once`: two ticks across local midnight
   (microseconds). Nothing needed.

## B. Cannot fail, or prove less than they say

10. `hub.rs` `a_replay_pauses_and_resumes`: the pace reads `Instant::now()` itself, so
    `tick_at(now + 5 s)` proves nothing; a broken pause passes. Fix: after the pause
    send `replay_speed` 0 and tick.
11. `cli.rs` `carry_over_of_a_20_mb_log_is_fast`: its 50 ms runs nowhere (debug build;
    `make bench` does not name it). Fix: add it to `make bench`. The owner's call.
12. `hub_slow_history.rs` `a_history_answer_that_comes_after_the_subscription_moved_on_is_dropped`:
    with 3's lost release it passes without testing the drop. Fix as 3.
13. `hub_slow_listing.rs`: "three ticks" before `fake_git` are not a wait; the real git
    may still run and meet `started` early. Fix: wait on `!hub.git_pending()`.
14. `.github/workflows/bench.yml` paths leave out `crates/core/src/store/**`,
    `crates/cli/src/hook.rs`, `crates/core/tests/store.rs`, `crates/cli/tests/cli.rs`:
    two ignored budgets never run for the code they measure.
15. `crates/core/tests/memory_owners.rs`: ignored, run by nothing; say it is a printout
    or add it to `bench`.
16. `hub.rs` `history_and_state_on_demand`: `all(|e| e["turn"] == 2)` passes on an empty
    answer. Fix: assert it is not empty.
17. `app/src/lib/format.test.ts` and `notes.test.tsx` "local, not UTC": cannot fail on
    CI (UTC). Fix: `TZ` in the test set-up, as Home's tests (issue 36).

## C. Leave something behind

18. `cli.rs` `serve_stops_cleanly_on_sigterm`, `panes_dev_stops_cleanly_on_sigterm`: a
    failed assertion leaves the child running. Fix: a guard whose `Drop` kills and waits.
19. `app/src/shell/Screens.test.tsx` (day view): the fake `Date` is undone on the last
    line only. Fix: `vi.useRealTimers()` in the file's `afterEach`.
20. `app/src-tauri/src/tray.rs` test: `PATH` changed in a binary with about 20 other
    tests, never restored. Fix: its own test binary.
21. Temp folders named by pid only (`paths.rs`, `hook_menu.rs`), removed after the
    assertions. Fix: remove before creating.

## What was read

Fully: `crates/core/tests/hub.rs`, the four `hub_slow_*.rs`, `common/mod.rs`,
`crates/serve/tests/stop_signals.rs`, `app/src/test/board.tsx`, `test-setup.ts`,
`format.test.ts`. In large part: `cli.rs`, `server.rs`, `slow_hub.rs`, `held_hub.rs`,
`follower.rs`. Grepped only: the other core tests, the board's tests, the SDK's. Not
looked at: `adapter.rs`, `adapter_part3.rs`, `frames.rs`, `model.rs`, `panes.rs`,
`state.rs`, about 25 `#[cfg(test)]` modules.
