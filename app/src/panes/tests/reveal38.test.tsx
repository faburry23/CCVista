// The tests pane goes back to a turn's run when that turn is selected again (issue 38):
// the list was given the row to reveal but not what asked for it (`revealKey`), so a
// second click on the same turn, after the user scrolled away, moved nothing.
import { act } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import claims from "../../../../tests/fixtures/frames/claims.json";
import type { ServerFrame } from "../../store/types";
import { FULL, reset, showPane } from "../../test/board";

const scrolls: number[] = [];
// one instance for every render, as the real hook keeps (VirtualList.reveal.test.tsx)
const virtualizer = {
  getVirtualItems: () => [],
  getTotalSize: () => 0,
  scrollOffset: 0,
  measureElement: () => {},
  scrollToIndex: (i: number) => void scrolls.push(i),
};
vi.mock("@tanstack/react-virtual", () => ({
  useVirtualizer: () => virtualizer,
}));

afterEach(() => {
  reset();
  scrolls.length = 0;
});

test("the same turn selected again elsewhere reveals its run again (issue 38)", () => {
  const t = showPane("tests", FULL, claims as ServerFrame[]);
  // the runs are in turns 2 and 3: following keeps row 1 in view, turn 2's run is row 0
  const select = () =>
    act(() =>
      t.push({
        type: "select",
        sub: "main",
        turn: 2,
        src: "turns",
        origin: "elsewhere",
      }),
    );
  select();
  expect(scrolls.filter((i) => i === 0)).toEqual([0]);
  select(); // a new click on turn 2 in the turns pane, after a scroll away here
  expect(scrolls.filter((i) => i === 0)).toEqual([0, 0]);
});
