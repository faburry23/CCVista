// What the board keeps for a pane (its filter, the open filter box, the focus, the zoom)
// stays with that pane when the layout changes, also where two panes show the same view:
// it is kept under the leaf's id. Kept under the leaf's place it was put back by a guess
// (by view where one pane showed it, else by place), and a pane moved beside another of
// its view left its filter behind for the other.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { Shell } from "../shell/Shell";
import type { ServerFrame } from "../store/types";
import { setLayout, useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { parse, removeLeaf, splitLeaf, swapLeaves } from "./tree";
import "../panes";

afterEach(reset);

const leafAt = (path: string) =>
  document.querySelector<HTMLElement>(`.leaf[data-path="${path}"]`)!;
const whole = (el: HTMLElement) =>
  [el.style.left, el.style.top, el.style.width, el.style.height].join(" ") ===
  "0% 0% 100% 100%";

test("two panes of one view: a filter, the focus and the zoom stay with the pane that had them through a move, a split and a close", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  setLayout(
    parse({
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "commands" },
    })!,
    "test",
  );
  render(<Shell sizes={{ f: { w: 600, h: 500 }, s: { w: 600, h: 500 } }} />);
  // the pane on the right gets the focus (a click), a filter, and keeps its box open
  const mine = leafAt("s");
  const other = leafAt("f");
  act(() => void fireEvent.mouseDown(mine.querySelector(".pane")!));
  act(() => void fireEvent.keyDown(window, { key: "/" }));
  const box = mine.querySelector<HTMLInputElement>(".filter-box")!;
  fireEvent.change(box, { target: { value: "make" } });
  const kept = () => {
    expect(mine.querySelector<HTMLInputElement>(".filter-box")?.value).toBe(
      "make",
    );
    expect(other.querySelector(".filter-box")).toBeNull();
    expect(mine.querySelector(".pane")!.className).toContain("focused");
    expect(other.querySelector(".pane")!.className).not.toContain("focused");
  };
  kept();
  // moved: the two panes change places
  act(() =>
    setLayout(
      swapLeaves(useUi.getState().tree, "f", "s"),
      undefined,
      useUi.getState().focused,
    ),
  );
  expect([leafAt("f"), leafAt("s")]).toEqual([mine, other]);
  kept();
  // a third pane beside it: it goes a level down
  act(() =>
    setLayout(
      splitLeaf(useUi.getState().tree, "f", "up", "turns").tree,
      undefined,
      useUi.getState().focused,
    ),
  );
  expect(leafAt("fs")).toBe(mine);
  kept();
  // the other pane closed: it goes a level up
  act(() =>
    setLayout(
      removeLeaf(useUi.getState().tree, "s")!,
      undefined,
      useUi.getState().focused,
    ),
  );
  expect(leafAt("s")).toBe(mine);
  kept();
  // z zooms the focused pane: this one
  act(() => box.blur());
  act(() => void fireEvent.keyDown(window, { key: "z" }));
  expect(whole(mine)).toBe(true);
  expect(mine.style.display).not.toBe("none");
  expect(leafAt("f").style.display).toBe("none");
});
