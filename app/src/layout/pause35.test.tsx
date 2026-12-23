// A pane does not pause the board by being drawn (issue 35): only a selection made
// elsewhere pauses. A clicked turn stays selected after the board caught up, and every
// pane added, changed to a reading pane or moved after that paused the board again.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { Shell } from "../shell/Shell";
import { useBoard } from "../store/store";
import type { ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import type { LayoutNode } from "./tree";
import "../panes";

afterEach(reset);

const SIZES = {
  f: { w: 600, h: 500 },
  s: { w: 600, h: 500 },
  sf: { w: 600, h: 250 },
  ss: { w: 600, h: 250 },
};
const two = (second: LayoutNode): LayoutNode => ({
  split: "right",
  size: 0.5,
  first: { view: "turns" },
  second,
});
const paused = () => useUi.getState().follow.main?.paused ?? false;

/** Turns and `other` side by side; a turn clicked (the board pauses), then `f`. */
function clickedThenCaughtUp(other: string) {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: two({ view: other }), focused: "f" });
  render(<Shell sizes={SIZES} />);
  fireEvent.click(document.querySelector(".turn-line")!);
  expect(paused()).toBe(true);
  act(() => void fireEvent.keyDown(window, { key: "f" }));
  expect(paused()).toBe(false);
  // a clicked turn is the user's choice: it stays selected
  expect(useBoard.getState().subs.main.selection?.soft).toBeFalsy();
  expect(useBoard.getState().subs.main.selection).not.toBeNull();
  return t;
}

test("a pane added after a click on a turn does not pause the board (issue 35)", () => {
  clickedThenCaughtUp("commands");
  act(() =>
    useUi.setState({
      tree: two({
        split: "down",
        size: 0.5,
        first: { view: "commands" },
        second: { view: "messages" },
      }),
    }),
  );
  expect(document.querySelectorAll(".leaf").length).toBe(3);
  expect(paused()).toBe(false);
});

test("a pane changed to a reading pane after a click on a turn does not pause the board (issue 35)", () => {
  clickedThenCaughtUp("cost");
  act(() => useUi.setState({ tree: two({ view: "commands" }) }));
  expect(paused()).toBe(false);
});

test("a selection made in another window still pauses the board", () => {
  const t = clickedThenCaughtUp("commands");
  act(() =>
    t.push({
      type: "select",
      sub: "main",
      turn: 2,
      src: "turns",
      origin: "elsewhere",
    }),
  );
  expect(paused()).toBe(true);
});
