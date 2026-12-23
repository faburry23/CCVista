import { renderHook } from "@testing-library/react";
import { type ReactNode } from "react";
import { afterEach, expect, test, vi } from "vitest";

import { resetBoard } from "../store/store";
import { resetUi, useUi } from "../store/ui";
import { Needle } from "./find";
import { followSub, pauseSub, resetFollow, useNewDivider } from "./follow";
import { setSub } from "../store/sub";

afterEach(() => {
  resetFollow();
  resetBoard();
  resetUi();
});

/** The hook in a leaf whose filter is `filter`, with `count` entries shown and `top` the
 * first row on screen (0 when a step does not say). */
function divider(top?: number) {
  return renderHook(
    ({
      count,
      atLatest,
      top,
    }: {
      count: number;
      atLatest: boolean;
      filter: string;
      top?: number;
    }) => useNewDivider(count, atLatest, top ?? 0),
    {
      initialProps: {
        count: 10,
        atLatest: true,
        filter: "",
        ...(top != null ? { top } : {}),
      } as { count: number; atLatest: boolean; filter: string; top?: number },
      wrapper: ({ children }: { children: ReactNode }) => (
        <Needle.Provider value={filterNow}>{children}</Needle.Provider>
      ),
    },
  );
}
let filterNow = "";

test("paused, a new entry gets the divider above it", () => {
  const h = divider();
  h.rerender({ count: 10, atLatest: false, filter: "" });
  h.rerender({ count: 11, atLatest: false, filter: "" });
  expect(h.result.current).toBe(10);
});

test("no divider during a replay (additions 4, BRD-11)", () => {
  setSub("main", { replaying: { session: "s1", speed: 1 } });
  const h = divider();
  h.rerender({ count: 10, atLatest: false, filter: "" });
  h.rerender({ count: 11, atLatest: false, filter: "" });
  expect(h.result.current).toBeNull();
});

test("clearing a filter is not new entries (BRD-11)", () => {
  filterNow = "make";
  const h = divider();
  h.rerender({ count: 3, atLatest: false, filter: "make" }); // filtered, paused
  filterNow = "";
  h.rerender({ count: 10, atLatest: false, filter: "" }); // Escape: the whole list
  expect(h.result.current).toBeNull();
  h.rerender({ count: 11, atLatest: false, filter: "" }); // then one really new
  expect(h.result.current).toBe(10);
  filterNow = "";
});

test("with the first row on screen known, the divider stays until it scrolls off the top (BRD-11)", () => {
  const h = divider(0);
  h.rerender({ count: 10, atLatest: false, filter: "", top: 0 });
  h.rerender({ count: 12, atLatest: false, filter: "", top: 0 });
  expect(h.result.current).toBe(10);
  // following again, the divider still on screen: it stays
  h.rerender({ count: 12, atLatest: true, filter: "", top: 3 });
  expect(h.result.current).toBe(10);
  // scrolled past it: gone
  h.rerender({ count: 12, atLatest: true, filter: "", top: 11 });
  expect(h.result.current).toBeNull();
});

test("a lingering divider gives way to the next pause's new entries (BRD-11)", () => {
  const h = divider(0);
  h.rerender({ count: 10, atLatest: false, filter: "", top: 0 });
  h.rerender({ count: 12, atLatest: false, filter: "", top: 0 });
  h.rerender({ count: 12, atLatest: true, filter: "", top: 0 }); // lingers at 10
  expect(h.result.current).toBe(10);
  h.rerender({ count: 12, atLatest: false, filter: "", top: 0 }); // paused again
  h.rerender({ count: 15, atLatest: false, filter: "", top: 0 });
  expect(h.result.current).toBe(12);
});

test("each subscription pauses and catches up on its own, with its own countdown (note 17)", () => {
  vi.useFakeTimers();
  try {
    useUi.setState({ followAgainSeconds: 5 });
    pauseSub("s2");
    expect(useUi.getState().follow.s2).toEqual({ paused: true, left: 5 });
    expect(useUi.getState().follow.main?.paused ?? false).toBe(false);
    vi.advanceTimersByTime(2000);
    expect(useUi.getState().follow.s2.left).toBe(3);
    pauseSub("main");
    expect(useUi.getState().follow.main).toEqual({ paused: true, left: 5 });
    vi.advanceTimersByTime(3000);
    // s2's five seconds are up; main has two left
    expect(useUi.getState().follow.s2.paused).toBe(false);
    expect(useUi.getState().follow.main).toEqual({ paused: true, left: 2 });
    followSub("main");
    expect(useUi.getState().follow.main.paused).toBe(false);
  } finally {
    vi.useRealTimers();
  }
});
