// Following (PLAN 3.3): the reading panes stick to the newest entry while Claude works.
// One paused state per subscription (owner's notes 38 and 17): a scroll up, a click or a
// selection in one pane pauses every reading pane on that subscription; it follows again
// after N seconds without interaction, on End or f, on a click on the strip's words, or
// when the pane being read is scrolled to its bottom. Entries that arrive while paused
// start under a "── new ──" divider.
import { useEffect, useRef, useState } from "react";

import { useBoard } from "../store/store";
import { getSub, setSub, useSub } from "../store/sub";
import { useUi } from "../store/ui";
import { useNeedle } from "./find";

export const FOLLOW_AGAIN_SECONDS = 20;

/** The running timers of each paused subscription, and the leaf each one is read in. */
const timers = new Map<string, ReturnType<typeof setTimeout>[]>();
const drivers = new Map<string, string>();

function stop(sub: string): void {
  for (const t of timers.get(sub) ?? []) clearTimeout(t);
  timers.delete(sub);
}

const put = (sub: string, state: { paused: boolean; left: number }) =>
  useUi.setState((s) => ({ follow: { ...s.follow, [sub]: state } }));

/** Pause subscription `sub`'s reading panes on their place; each pause starts the
 * countdown over (Settings → Catch up after), at whose end it catches up. */
export function pauseSub(sub: string): void {
  stop(sub);
  const seconds = useUi.getState().followAgainSeconds || FOLLOW_AGAIN_SECONDS;
  put(sub, { paused: true, left: seconds });
  const tick = setInterval(() => {
    const now = useUi.getState().follow[sub];
    if (now?.paused)
      put(sub, { paused: true, left: Math.max(0, now.left - 1) });
  }, 1000);
  const back = setTimeout(() => followSub(sub), seconds * 1000);
  timers.set(sub, [tick, back]);
}

/** Subscription `sub`'s reading panes at their newest entries again. */
export function followSub(sub: string): void {
  stop(sub);
  drivers.delete(sub);
  if (useUi.getState().follow[sub]?.paused)
    put(sub, { paused: false, left: 0 });
  // the turn a scroll placed goes with the pause: turns kept it highlighted after `f`
  // (issue 6). A clicked turn is the user's choice and stays. Only a subscription that
  // exists: `setSub` would make one (changes.md C3).
  if (sub in useBoard.getState().subs && getSub(sub).selection?.soft)
    setSub(sub, { selection: null });
}

/** Leaf `leaf` is the one being read on `sub` (it placed the turn): its bottom catches up. */
export function driveSub(sub: string, leaf: string): void {
  drivers.set(sub, leaf);
}

/** Leaf `leaf` may catch `sub` up from its bottom: it is the one being read, or none is. */
export function drivesSub(sub: string, leaf: string): boolean {
  const d = drivers.get(sub);
  return d == null || d === leaf;
}

/** Every subscription at the latest, the timers stopped (tests; a new board). */
export function resetFollow(): void {
  for (const sub of [...timers.keys()]) stop(sub);
  drivers.clear();
  useUi.setState({ follow: {} });
}

/** Where the "── new ──" divider goes: the first entry that arrived while paused. Not
 * during a replay, and a filter that changes the list is not new entries (additions 4;
 * review BRD-11). `top` is the index of the first row on screen (VirtualList's `onTop`,
 * 0 until it reports): once the pane follows again, the divider stays until it has
 * scrolled off the top (additions 4). Required, so a pane cannot leave it out (six did;
 * review 2026-12-05). */
export function useNewDivider(
  count: number,
  atLatest: boolean,
  top: number,
): number | null {
  // entries that arrive while the window is in the background are new too (the reference)
  const away = useUi((s) => !s.windowVisible);
  const replaying = useSub((s) => s.replaying != null);
  const needle = useNeedle();
  const looking = (atLatest && !away) || replaying;
  const atPause = useRef<number | null>(null);
  const [from, setFrom] = useState<number | null>(null);
  // the divider of a pause that ended, kept while it is still on screen
  const lingering = useRef(false);
  // the filter changed: the count is of another list now, counted from here
  const lastNeedle = useRef(needle);
  useEffect(() => {
    if (lastNeedle.current === needle) return;
    lastNeedle.current = needle;
    if (atPause.current != null) atPause.current = count;
    setFrom(null);
  }, [needle, count]);
  useEffect(() => {
    if (looking) {
      atPause.current = null;
      if (from == null) return;
      // the row the divider sits before is above the first row on screen: it is gone
      if (top > from) {
        lingering.current = false;
        setFrom(null);
      } else lingering.current = true;
      return;
    }
    if (atPause.current == null) atPause.current = count;
    if (count > atPause.current && (from == null || lingering.current)) {
      lingering.current = false;
      setFrom(atPause.current);
    }
  }, [count, looking, from, top]);
  return from;
}
