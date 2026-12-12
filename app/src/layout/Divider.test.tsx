// A divider drag ends on `pointerup` and on `pointercancel` (changes.md B4, 2026-12-11):
// before, a drag released where no `pointerup` reached the window kept the divider
// following the mouse until the next click.
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import { Board } from "./Board";
import { nodeAt } from "./tree";
import { BoardContext } from "../shell/context";
import { resetBoard } from "../store/store";
import { initialUi, useUi } from "../store/ui";

afterEach(() => {
  cleanup();
  resetBoard();
  useUi.setState(initialUi());
});

const size = () => {
  const n = nodeAt(useUi.getState().tree, "");
  return n && "size" in n ? n.size : null;
};

test("a cancelled drag stops moving the divider", () => {
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "turns" },
    },
    layoutWait: false,
  });
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Board sizes={{ f: { w: 400, h: 300 }, s: { w: 400, h: 300 } }} />
    </BoardContext.Provider>,
  );
  const divider = document.querySelector('[role="separator"]')!;
  const parent = divider.parentElement!;
  parent.getBoundingClientRect = () =>
    ({ left: 0, top: 0, width: 800, height: 300 }) as DOMRect;
  act(() => void fireEvent.pointerDown(divider, { pointerId: 1 }));
  act(() => void fireEvent.pointerMove(window, { clientX: 200, clientY: 10 }));
  expect(size()).toBeCloseTo(0.25, 2);
  act(() => void fireEvent.pointerCancel(window));
  act(() => void fireEvent.pointerMove(window, { clientX: 600, clientY: 10 }));
  expect(size()).toBeCloseTo(0.25, 2);
});
