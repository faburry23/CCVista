# Budgets and measurements

The numbers ccboard must stay within, and what was measured. A step that asks for a
measurement is not done until its numbers are here and meet the budget.

## Budgets

Measured on the owner's Mac (Apple silicon), averaged over 60 s unless stated.

| What | Budget |
|---|---|
| One follower on a quiet log (CLI) | 0.0 % CPU, under 30 MB RSS |
| Desktop app, `twelve` layout, Claude idle | under 0.5 % CPU, under 150 MB RSS (all of the app's processes) |
| Desktop app, Claude working | under 5 % CPU |
| Replay of a 220 MB / 30k-line log | first frame under 3 s, complete under 5 s |
| First subscription to a 200 MB session (server) | under 250 MB peak RSS above idle (150 until 2026-12-03, PLAN Decisions log); first `snapshot` under 2 s (step 9.7) |
| Launch to first frame | under 0.5 s warm, 1.5 s cold |
| Eight-hour run | RSS growth under 20 % |
| Installer size, macOS | under 20 MB |
| Search over 100 sessions | under 100 ms |

## How to measure

`make measure` runs `ccboard measure [--seconds N] [--find]`. With `--find` it samples
every process whose program name (the command's file name) contains `ccboard` (the app,
the server, the command) and each live Claude Code session's process, once per second,
and prints the average and peak CPU and RSS per process. For the webview helper processes, also note
Activity Monitor's numbers.

The table ends with each process's first and last RSS and the growth between them; `--log
FILE` appends one CSV line per sample (`seconds,pid,program,cpu_percent,rss_bytes`), for a
curve. The eight-hour run (4.5):
`make measure MEASURE_ARGS="--find --seconds 28800 --interval 30 --log measure.csv"`.

Write each result below with the date, the commit, the machine, the layout, and what
Claude was doing.

## Results

### 2026-11-28 · step 1.5 · on top of ebc33a3 · Apple M1, macOS 27.0.1

| What | Measured | Budget |
|---|---|---|
| Replay of a 228 MB / 30,000-line log (generated from fixture shapes; release build) | first batch 0.11 s, complete 0.37 s | complete under 2 s (step 1.5) |
| One follower on a quiet log (`ccboard follow`, release), 60 s, one sample per second | 0.0 % avg CPU (0.1 % peak), 8.3 MB RSS | 0.0 % CPU, under 30 MB RSS |

How: `cargo test --release -p ccboard-core --test replay_speed -- --ignored --nocapture`;
`ccboard follow --session <copy of mixed.jsonl>` with `CLAUDE_CONFIG_DIR` and `CCBOARD_DIR`
pointing at empty folders, then `make measure MEASURE_ARGS="<pid> --seconds 60"`. Claude was
not involved.

### 2026-11-28 · steps 1.6, 1.8, 1.10 · Apple M1, macOS 27.0.1

(Recorded by those steps; moved here from the budgets table, where they had been pasted.)

| What | Measured | Budget |
|---|---|---|
| Same replay with the derived state (step 1.6, on top of 8540ba7) | first batch 0.15 s, complete 0.53 s | complete under 2 s |
| Search over 100 archived fixture sessions (step 1.8, `store::search`, debug build) | 2.9 ms (0.6 ms release) | under 100 ms |
| `ccboard hook` (release), 30 runs each, SessionStart and Stop | median 5.8 ms and 5.5 ms; the very first run of a new binary 242 ms (macOS checks it once) | under 50 ms |

### 2026-11-28 · audit after 3.4 · on top of 897da4e · Apple M1, macOS 27.0.1

| What | Measured | Budget |
|---|---|---|
| Replay of the 228 MB / 30,000-line log (release), before the fix | first batch 0.80 s, complete 2.57–2.66 s (3 runs) | complete under 2 s (step 1.5) |
| Same at 57b56fd (1.6) and 575abf1 (1.7) | 0.84 s and 2.66 s: the watchers of 1.7 made it slower | |
| Same after the fix (secret rules: literal prefilters, byte token scan) | first batch 0.50 s, complete 1.66–1.72 s (3 runs) | complete under 2 s |

How: `cargo test --release -p ccboard-core --test replay_speed -- --ignored --nocapture`. The
machine was also busy (load average about 3.8), so these are slower than the 1.5/1.6 rows.

### 2026-11-28 · step 3.7 · on top of 4707340 · the owner's Mac (Apple silicon)

`make measure MEASURE_ARGS="--find --seconds 600"`, 600 s, one sample a second, the `twelve`
layout open in Chrome on a live Claude Code session while Claude worked (run by the owner).

| Process | avg CPU % | max CPU % | avg RSS MB | max RSS MB |
|---|---|---|---|---|
| `ccboard serve` (the board's server) | 0.2 | 2.0 | 14.8 | 19.9 |
| `claude` | 8.4 | 49.9 | 347.3 | 479.4 |

A second `ccboard serve` (an old one left running, 0.0 % and 1.9 MB) and the measuring process
(0.0 %) are left out. Not in this table: the Chrome tab's own CPU while Claude worked, which
`make measure` does not sample (section 15: note the browser's numbers by hand). Idle, the tab
used 0 % CPU and 59 MB (step 3.2).

### 2026-11-30 · review B.14 (after B.6, B.7) · on top of 13549b4 · Apple M1, macOS 27.0

A made-up 228 MB / 30,000-line log (the replay test's shapes, 11 KB outputs) in a scratch
`CLAUDE_CONFIG_DIR`; `ccboard serve --no-record` (release) on its project; one WebSocket
client (Node) that says hello, subscribes with `history: "all"`, then asks `history` for
turn 1; `ccboard measure <pid> --seconds 12` over the same time.

| What | Measured | Budget |
|---|---|---|
| Subscribe to the first `snapshot` frame (catch-up under the hub lock) | 1.67 s | under 2 s (PLAN 1.5) |
| Subscribe to the last `snapshot` chunk | 1.91 s; 20,000 events, 151.5 MB of frames | |
| `history` for turn 1 (older than the 20,000 kept events) | 138 ms, 3 events | under 200 ms (B.7) |
| The server over those 12 s | 13.4 % avg CPU (78 % peak), 257 MB avg RSS, **701 MB peak RSS** | |
| The server afterwards, the client gone | 0.1 % CPU, 7.8 MB RSS | |

The peak is the catch-up: 20,000 kept events of 11 KB each, plus their frames on the way
out. It falls back once the board has them. Not a budget row today (section 15 has none for
a first subscription to a huge log), but the owner should know it.

### 9.7 · first subscription after the lighter first page · within budget since 2026-12-03

`make bench` now runs `a_first_subscription_to_a_220_mb_log_stays_small`: a hub on the
replay test's 228 MB log, one subscriber, the test process's RSS before, with the frames
queued and after draining. Its numbers, and Activity Monitor's peak for `ccboard-app` while
the board opens the longest archived session (Sessions → replay at 0), go here. They were
not taken when 9.7 was built (2026-12-02): the eight-hour run (4.5) was on the machine and
the owner asked for no tests until it ended. Compare with the B.14 row above (701 MB peak).

`make bench`, 2026-12-02, release build on the owner's Mac (the test FAILED):

| Measure | Value | Budget |
|---|---|---|
| Subscribe to greeted (one `tick`) | 1.23 s | first `snapshot` under 2 s |
| First page | 2,000 events (`before` set), 76.2 MB of frames | |
| Test process RSS | 8 MB before, 682 MB with the frames queued, 588 MB drained | |
| Growth | **+675 MB** | under 150 MB |
| Paced replay, 228 MB (same run) | 30,000 events in 1.22 s | under 2 s |
| `history` for turn 1 (same run) | 3 events, 22,746 bytes, 0.18 ms | under 200 ms |
| Replay, 228 MB (same run) | first batch 0.32 s, complete 1.08 s | |

The frames fell from 151.5 MB to 76.2 MB, but the growth is about the 701 MB of B.14: what
the process holds is not the first page's frames.

Sampled every 10 ms during the replay and the greeting (review FOL-11, same day): peak
716 MB, 680 MB queued, 581 MB drained, **+709 MB**. The peak is during the replay, above
what the queued and drained samples showed. Activity Monitor's peak for `ccboard-app`
is not taken yet.

Where it goes (2026-12-03, `cargo test --release -p ccboard-core --test memory_owners --
--ignored --nocapture`: a counting allocator reports the live heap and its high-water mark
at each stage, next to RSS):

| Stage | Live heap | Peak live since the last stage | RSS |
|---|---|---|---|
| baseline, the 228 MB log written | 0 MB | | 8 MB |
| poll 1 (71 MB read, 9,401 events) | 236 MB | **308 MB** | 398 MB |
| poll 1's batch dropped | 72 MB | | 396 MB |
| poll 2 | 263 MB | **335 MB** | 498 MB |
| poll 3 | 269 MB | **341 MB** | 563 MB |
| poll 4 (the last 14 MB) | 137 MB | 151 MB | 565 MB |
| caught up, the follower alone | 106 MB | | 566 MB |
| the follower dropped | 0.9 MB | | **621 MB** |
| hub: subscribed and greeted, frames queued | 226 MB | 346 MB | 413 MB |
| hub: drained | 106 MB | | 411 MB |
| hub dropped | 0.9 MB | | 480 MB |

What the caught-up follower owns (106 MB): the ring 25 MB (3,321 events, bounded as
designed), the `calls` slice **57 MB** (5,000 entries whose `output_head` holds the
result's one 11 KB line each), `turns` 3 MB, the rest small. The greeting's frames are
the same: `state calls` is one 57 MB frame; the events page is 1 MB chunks.

So, three causes, in order of size:
1. **The catch-up's poll.** Each poll reads up to 64 MB of lines into a `Vec<Vec<u8>>`,
   makes every event of them (a result holds its 11 KB output twice: `content` and
   `data.stdout`), clones every event into the ring and only then trims the ring, and
   returns the whole batch, which `Build::run` drops unread. Live heap peaks at about
   340 MB per poll, 235 MB above what is kept.
2. **The allocator keeps the peak.** After the follower is dropped the live heap is
   0.9 MB and RSS 621 MB: macOS's malloc holds what the polls' peaks used, and the
   fragmentation of a million small frees grows it poll after poll (398 → 498 → 563 MB
   for the same live peak). "580 MB drained" above was never live data.
3. **The `calls` slice keeps whole lines.** Head and tail lines are counted (3 + 5) but
   not bounded in length: 5,000 calls × an 11 KB line is 57 MB kept and 57 MB sent.

After the fixes of 2026-12-03 (the `calls` slice cuts each kept line at 1,000 characters;
the catch-up streams the log one chunk at a time and keeps no batch; the greeting
serializes each frame as it is made), the same measurement:

| Stage | Live heap | Peak live since the last stage | RSS |
|---|---|---|---|
| caught up, the follower alone | 57 MB | | |
| hub: subscribed and greeted, frames queued | 95 MB | **112 MB** (was 346) | |
| hub: drained | 58 MB | | |

What the follower owns fell from 106 to 57 MB (`calls` 57 → 6.8 MB) and the greeting's
frames from 76 to 26 MB. `make bench` (`a_first_subscription_to_a_220_mb_log_stays_small`,
release): greeted in 1.93 s; RSS 8 MB before, **330 MB peak** (was 716), 183 MB queued,
238 MB drained: **+322 MB**, still over the 150 MB budget. The live heap peaks at 112 MB;
the other 220 MB of RSS is the allocator's: freed memory it keeps, and the fragmentation
of about 30,000 lines parsed into JSON values and freed between long-lived allocations.

The allocators, back to back (2026-12-03 evening, release, `make bench` run three times in
a row with nothing else changed; each cell the run's figure):

| Allocator | Growth | First page | Paced replay | Replay complete |
|---|---|---|---|---|
| system (macOS malloc) | +337 MB | 1.91 s | 2.13 s | 1.91 s |
| mimalloc, defaults | **+187 MB** | 1.83 s | 2.00 s | 1.79 s |
| mimalloc, purging freed memory at once | +180 MB | 2.01 s | 2.07 s | 1.91 s |

mimalloc with its defaults is adopted in the two programs and the bench (PLAN section 4,
Decisions log 2026-12-03 · 9.7); the budget is **250 MB**, room for the 30 MB the runs
vary by. The purge option buys 7 MB for a slower replay and is not taken. A first
comparison against the morning's figures had read mimalloc as 70 % slower; that was the
machine's state, not the allocator: the same commit gave paced 2.19 s and replay 1.99 s in
the evening. The cause, found later that night: the Mac was on battery with **Low Power
Mode** on, which slows every timing by about 1.7× (paced replay 2.00 to 2.18 s on five runs,
over its 2 s budget; 1.24 s a minute later on AC power with the mode off; first page 1.83 s
against 1.16 s; the memory figures were the same throughout). `pmset -g | grep lowpowermode`
says 1 when it is on. Run `make bench` on power; a time over budget on battery is not a
regression until it shows on power too.

Also found: `make bench` had failed on the page count since review PRO-4 (2,001 events,
the page grown back to its turn's first event, against `FIRST_PAGE` exactly); the test
now expects the grown page and checks it starts on the prompt.

### 2026-12-15 · step 4.5 (phase 8, 8.2), a partial run · e390165 · Apple M1, macOS 27.0.1

Not the eight-hour run: the app closed by itself at about 15:23 local (issues.md 14), 1 h
34 min into it. Kept for what it shows; the run is to be done again from the start of a
day. On AC power, Low Power Mode off, the app in /Applications with the debug log on, the
`ten` layout (not `twelve`, which the idle budget names), the owner testing the app by hand
and this repository's Claude session working on its docs.
`make measure MEASURE_ARGS="--find --seconds 28800 --interval 30 --log ~/Desktop/measure.csv"`
from 13:49:30 local; the board window's WebKit processes (system XPC services, told from
other apps' by their start within two seconds of the app's) by pid with
`target/release/ccboard measure 8481 8480 8483 --interval 30 --log ~/Desktop/measure-webkit.csv`
from 14:55:08. Figures from the CSVs (the samplers were stopped, so no table of their own).

| Process | Samples | avg CPU % | max CPU % | avg RSS MB | max RSS MB | first → last RSS MB |
|---|---|---|---|---|---|---|
| `ccboard-app` (13:49–15:23) | 188 | 1.5 | 8.7 | 61.9 | 88.7 | 55.2 → 75.9 (+38 %) |
| `claude` (13:49–15:35) | 211 | 3.7 | 12.3 | 297.9 | 406.4 | 287.4 → 229.8 |
| WebKit WebContent (14:55–15:23) | 57 | 4.5 | 16.1 | 134.3 | 190.2 | 110.1 → 30.8 |
| WebKit GPU (14:55–15:23) | 57 | 1.4 | 4.6 | 28.7 | 49.8 | 25.5 → 13.3 |
| WebKit Networking (14:55–15:23) | 57 | 0.1 | 0.2 | 10.7 | 20.9 | 9.9 → 6.1 |

Read with care: the owner was going through every pane, Home, search and the menus, so
neither the CPU nor the +38 % is the idle or eight-hour figure the budgets name. Over the
28 minutes both samplers ran, all of the app's processes averaged about 236 MB (61.9 +
134.3 + 28.7 + 10.7), against the idle budget's 150 MB for `twelve`: to measure again
idle, on `twelve`. The debug log's heartbeat (the app's own RSS) was 46 to 59 MB from 10:10
to 13:45 local, before the run, with the owner away.

### 2026-12-16 · step 4.5 (phase 8, 8.2), the eight-hour run · e390165 · Apple M1, macOS 27.0.1

From 09:46:06 to 17:46 local, one sample every 30 s (960 per process), the app in
/Applications (pid 63848, opened at 09:40:19) with the debug log on, one window, the `ten`
layout. Both samplers started together under `caffeinate -di`:
`target/release/ccboard measure --find --seconds 28800 --interval 30 --log ~/Desktop/measure-1216.csv`
and, for the board window's WebKit processes (system XPC services, told from other apps'
by starting in the app's second), `… measure 63854 63853 63855 …` into
`measure-webkit-1216.csv`. AC power and Low Power Mode off, except on battery from 15:03 to
15:37 (`pmset -g log`; Low Power Mode still off). No builds or tests during the run. A
light day: the owner's own work, one `claude` session (this repository's) and another one
with agents part of the day; **the window open but covered by other apps most of the
day**, so WebKit drew little (an occluded window is throttled) while the data kept
arriving and being stored.

| Process | avg CPU % | max CPU % | avg RSS MB | max RSS MB | first → last RSS MB |
|---|---|---|---|---|---|
| `ccboard-app` | 0.84 | 5.5 | 50.0 | 117.2 | 96.3 → 33.4 (−65 %) |
| WebKit WebContent | 0.97 | 18.1 | 62.2 | 221.6 | 155.6 → 97.2 (−38 %) |
| WebKit GPU | 0.31 | 4.1 | 15.5 | 49.2 | 28.9 → 19.5 |
| WebKit Networking | 0.08 | 0.4 | 8.6 | 30.1 | 26.1 → 6.9 |
| `claude` | 1.69 | 11.9 | 200.8 | 450.3 | 275.7 → 158.1 |

| Budget | Measured | Met |
|---|---|---|
| Eight-hour run: RSS growth under 20 % | the app −65 %, its page −38 % | yes, with the caveat below |
| Desktop app, Claude working: under 5 % CPU | the app 0.84 % and its WebKit processes 1.36 % on average | yes |
| Idle, `twelve`: under 0.5 % CPU, under 150 MB (all of the app's processes) | not measured: `ten`, and not idle only (the four processes averaged about 136 MB) | not this run |

**Caveat:** a covered window draws almost nothing, so this run shows no leak in what the app
holds and receives over a working day, not what eight hours of drawing on screen do. The
partial run of the day before, with the owner testing actively, went from 55 to 76 MB in
1 h 34 min. A run with the window visible (a corner always on the Mac's own screen; not on
Sidecar, which has been unstable since macOS 27 on the owner's Mac) is optional.

### 2026-12-17 · step 4.5 (phase 8, 8.2), the eight-hour run again · e390165 · Apple M1, macOS 27.0.1

From 09:49:20 to 17:49 local, one sample every 30 s (960 per process, none missed), the
app in /Applications (the same install as 2026-12-16; pid 93800, opened at 09:43:46) with
the debug log on, one window, the `ten` layout, **visible all morning on the iPad used as
a second screen (Sidecar)**, not on the Mac's own screen. Both samplers under
`caffeinate -di`:
`target/release/ccboard measure --find --seconds 28800 --interval 30 --log ~/Desktop/measure-1217.csv`
and `… measure 93804 93806 93807 …` into `measure-webkit-1217.csv` (the WebKit processes
that started in the app's second). AC power (plugged in at 09:39:47), on battery from 14:55
to 16:48 (`pmset -g log`, which has no Low Power Mode entry). No builds or tests during the
run.
**The internet went down at about 15:00 and the owner was away until 18:30**: Claude Code
worked until then (one `claude`, this repository's) and could not after, so the last three
hours are an idle board.

| Process | avg CPU % | max CPU % | avg RSS MB | max RSS MB | first → last RSS MB |
|---|---|---|---|---|---|
| `ccboard-app` | 0.63 | 5.1 | 32.0 | 55.4 | 53.9 → 29.5 (−45 %) |
| WebKit WebContent | 0.18 | 6.0 | 23.9 | 127.1 | 106.4 → 3.2 (−97 %) |
| WebKit GPU | 0.04 | 1.7 | 6.6 | 24.9 | 20.9 → 4.6 |
| WebKit Networking | 0.04 | 0.1 | 6.6 | 9.4 | 9.4 → 4.2 |
| `claude` | 1.19 | 6.9 | 128.2 | 294.1 | 286.1 → 130.7 |

Until 15:00 alone (Claude working): the app 0.69 % CPU and 31.9 MB on average, its page
0.23 % and 25.9 MB. From about 17:00 the page drew nothing (0.00 % CPU, 3 MB).

| Budget | Measured | Met |
|---|---|---|
| Eight-hour run: RSS growth under 20 % | the app −45 %, its page −97 % | yes |
| Desktop app, Claude working: under 5 % CPU | until 15:00, the app 0.69 % and its WebKit processes 0.32 % on average | yes |
| Idle, `twelve`: under 0.5 % CPU, under 150 MB (all of the app's processes) | not measured: `ten` (the four processes averaged about 69 MB) | not this run |

**Caveats:** five hours of Claude working, not eight; the window on Sidecar, not on the
Mac's own screen. The page's memory stayed far under 2026-12-16's (24 against 62 MB on
average) although the window was visible; these figures do not say why.

### 2026-12-21 · step 4.5 (phase 8, 8.2), the eight-hour run, not counted · e390165 · Apple M1, macOS 27.0.1

From 10:05:46 to 18:05:46 local, one sample every 30 s (960 per process, none missed), the
app in /Applications (pid 34842, opened at 09:59:46, commit e390165 in its debug log) with
the debug log on, one window, the `ten` layout. Both samplers under `caffeinate -di`:
`target/release/ccboard measure --find --seconds 28800 --interval 30 --log ~/Desktop/measure-1221.csv`
and `… measure 34849 34850 34851 …` into `measure-webkit-1221.csv`. AC power, on battery for
about ten minutes from 12:44 (`pmset -g log`). No builds or tests during the run. The owner's
work: data analysis and slides in one `claude` session; this repository's session open and
mostly idle.

| Process | avg CPU % | max CPU % | avg RSS MB | max RSS MB | first → last RSS MB |
|---|---|---|---|---|---|
| `ccboard-app` | 0.81 | 3.5 | 26.6 | 45.2 | 38.0 → 29.7 (−22 %) |
| WebKit WebContent | 0.37 | 4.7 | 21.5 | 99.1 | 36.8 → 16.5 (−55 %) |
| WebKit GPU | 0.12 | 1.5 | 8.3 | 24.0 | 9.0 → 4.3 |
| WebKit Networking | 0.04 | 0.2 | 6.1 | 10.1 | 9.0 → 6.2 |
| `claude` | 1.47 | 11.4 | 125.6 | 334.2 | 312.4 → 95.5 |

**Why it does not count:** the app's debug log shows what the board followed. At 10:08 it
moved to this repository's session (a `/clear`, the same process); the owner's working
session started at 10:11, the board asked ("New session in …", `outcome="asked"`), had no
answer, and stayed. So for most of the day the board held an idle session (26 to 125
events, under 1 MB of log), while the working one grew to 7.2 MB and 1,490 events, read only
from 17:49, when the owner clicked its tab. No board was connected from 10:24:39 to 11:42:09
(the window closed; the app 0.19 % CPU and 15.8 MB, its page 1.7 MB) nor from 17:08 to
17:14. The `claude` row is this repository's process (started 2026-12-17), not the working
session's.

By stretch:

| Stretch (local) | `ccboard-app` CPU % / avg RSS MB | its page CPU % / avg RSS MB |
|---|---|---|
| 11:42 to 17:08, the board on the idle session | 0.91 / 28.5 | 0.43 / 25.3 |
| 17:49 to 18:05, the board on the working session | 1.22 / 30.8 | 0.90 / 32.9 |

Following the 7.2 MB session took the app from about 30 to 42 MB, back to about 32 MB within
a minute (the debug log's heartbeat). Memory did not grow over the day and CPU stayed low,
but this is an idle board, not a board following a day's work.

**For the next run:** before starting the samplers, put the board on the working session
(its tab, or the pin) and keep the window open (covered is fine; ⌘W disconnects the board).
Afterwards, check the debug log's `board: follow` and `heartbeat … sessions=` lines to see
which session the board held, and how big.
