# Issues

> **Live detail.** Status is in [TODO.md](../../TODO.md) (Known issues); this file keeps what
> was seen, found and fixed. An issue closes only when the owner confirms it gone.

Problems seen while using ccboard, kept here until the owner confirms them gone. A fix
in the code does not close an issue: the owner's check does.

Closed ones: [archive/issues.md](../archive/issues.md).

## 2. A replay from Home opens already finished, its controls greyed (2026-12-12)

- **Seen (owner, testing the build of pull request #28):** Sessions (`s`) → a row opens a
  replay whose controls work. Home → Replay on a card opens one that shows "replay done":
  pause, next turn and end greyed, as if it had finished.
- **Why (read in the code, not yet confirmed in the app):** Home's Replay starts at speed
  0, "at once" (`app/src/shell/Home.tsx` `ArchivedCard`, `startReplay(r.id, 0, …)`), as
  phase 3's step 3.3 asked, before the replay controls existed (note 15, phase 5). At speed
  0 the hub hands out every line at once, so the replay is done on arrival, and the bar
  greys what a done replay cannot do (`Screens.tsx` `ReplayBar`, `disabled={done}`). The
  Sessions screen passes the speed picked in its menu.
- **Same speed 0 elsewhere:** a click on a ▶ tab to come back to it (`Strip.tsx`, the tab
  keeps the speed it was opened at but the click ignores it: a 10× replay from Sessions
  comes back done); a search hit (`Search.tsx` `openHit`: at once on purpose, to reach the
  hit's turn); the pane menu's "Replay an archived session…" (`PaneMenu.tsx`).
- **Workaround, to try:** in the bar, pick a speed in its menu (still enabled), then ⏮
  start again: the replay should restart at that speed.
- **To decide (the owner):** which speed these entry points use: the Sessions screen's
  last choice, a fixed one (1× or 10×), or full speed then paused at turn 1. Search could
  now replay paced and jump to its hit with `replay_seek` (note 15) instead of full speed.

