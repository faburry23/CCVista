// A leaf on another session (owner's note 17): the subscription it leaves is closed whole,
// its following with it, and a leaf re-targeted gives its previous session up first
// (changes.md B2, 2026-12-11).
import { afterEach, expect, test, vi } from "vitest";

import { pauseSub, resetFollow } from "./follow";
import { backToMain, showHere } from "./subs";
import { resetBoard, useBoard } from "../store/store";
import type { ClientFrame } from "../store/types";
import { initialUi, useUi } from "../store/ui";

afterEach(() => {
  vi.useRealTimers();
  resetFollow();
  resetBoard();
  useUi.setState(initialUi());
});

const split = {
  split: "right" as const,
  size: 0.5,
  first: { view: "commands" },
  second: { view: "turns" },
};

test("back to main stops the subscription's countdown and clears its following", () => {
  vi.useFakeTimers();
  useUi.setState({ tree: split });
  const sent: ClientFrame[] = [];
  const sub = showHere("s", { session: "other" }, (f) => void sent.push(f));
  expect(sub).toBe("s2");
  pauseSub(sub);
  expect(useUi.getState().follow[sub]?.paused).toBe(true);
  backToMain("s", (f) => void sent.push(f));
  expect(useUi.getState().follow[sub]).toBeUndefined();
  expect(sent.pop()).toEqual({ type: "unsubscribe", sub });
  // the timers are gone with it: nothing writes the name back later
  vi.advanceTimersByTime(25_000);
  expect(useUi.getState().follow).toEqual({});
  // the next session shown gets the name clean
  const again = showHere("s", { session: "third" }, (f) => void sent.push(f));
  expect(again).toBe("s2");
  expect(useUi.getState().follow[again]).toBeUndefined();
});

test("a leaf shown another session gives its previous one up first", () => {
  useUi.setState({ tree: split });
  const sent: ClientFrame[] = [];
  const send = (f: ClientFrame) => void sent.push(f);
  showHere("s", { session: "other" }, send);
  expect(Object.keys(useBoard.getState().subTargets)).toEqual(["s2"]);
  const next = showHere("s", { session: "third" }, send);
  expect(sent.map((f) => f.type)).toEqual([
    "subscribe",
    "unsubscribe",
    "subscribe",
  ]);
  expect(Object.keys(useBoard.getState().subTargets)).toEqual([next]);
  expect(useBoard.getState().subTargets[next]).toEqual({ session: "third" });
});
