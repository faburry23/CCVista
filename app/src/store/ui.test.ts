import { afterEach, expect, test } from "vitest";

import {
  changeView,
  parse,
  pathOf,
  removeLeaf,
  splitLeaf,
  swapLeaves,
  type LayoutNode,
} from "../layout/tree";
import { resetUi, setLayout, useUi } from "./ui";

afterEach(resetUi);

/** Commands (l1) on the left, diffs (l2) on the right; "make" filters commands. */
function start(): LayoutNode {
  const tree = parse({
    split: "right",
    size: 0.5,
    first: { view: "commands" },
    second: { view: "diffs" },
  })!;
  setLayout(tree, "test");
  useUi.setState({ filters: { l1: "make" }, filterOpen: "l1" });
  return tree;
}

test("move a pane: its filter is still its own (BRD-3)", () => {
  const tree = start();
  setLayout(swapLeaves(tree, "f", "s"), undefined, "l1");
  // commands is now on the right, the same pane, with its filter and its open box
  expect(pathOf(useUi.getState().tree, "l1")).toBe("s");
  expect(useUi.getState().filters).toEqual({ l1: "make" });
  expect(useUi.getState().filterOpen).toBe("l1");
  expect(useUi.getState().focused).toBe("l1");
});

test("change a pane's view: the new view starts without the filter (BRD-3)", () => {
  const tree = start();
  setLayout(changeView(tree, "f", "messages"));
  expect(useUi.getState().filters).toEqual({});
  expect(useUi.getState().filterOpen).toBeNull();
});

test("close a pane: its neighbour does not take its filter (BRD-3)", () => {
  const tree = start();
  setLayout(removeLeaf(tree, "f")!);
  // diffs now fills the board: it had no filter and has none
  expect(useUi.getState().filters).toEqual({});
  expect(useUi.getState().filterOpen).toBeNull();
  expect(useUi.getState().focused).toBe("l2");
});

test("close a pane: the one that stays keeps its filter, though it moved up a level", () => {
  const tree = start();
  setLayout(removeLeaf(tree, "s")!);
  expect(pathOf(useUi.getState().tree, "l1")).toBe("");
  expect(useUi.getState().filters).toEqual({ l1: "make" });
  expect(useUi.getState().filterOpen).toBe("l1");
});

test("split a pane: the filter stays with the pane in its half (BRD-3)", () => {
  const tree = start();
  const next = splitLeaf(tree, "f", "left", "turns");
  setLayout(next.tree, undefined, next.id);
  // commands moved from "f" to "fs"; the new turns pane (l3) at "ff" has no filter
  expect(pathOf(useUi.getState().tree, "l1")).toBe("fs");
  expect(useUi.getState().filters).toEqual({ l1: "make" });
  expect(useUi.getState().filterOpen).toBe("l1");
  expect(useUi.getState().focused).toBe("l3");
});

test("another layout: a filter stays only where the same leaf shows the same view", () => {
  // the ids of two layouts say nothing about each other: `l1` is commands in both of
  // these (the pane stays, and its filter), `l2` is diffs in one and cost in the other
  start();
  useUi.setState({ filters: { l1: "make", l2: "src" }, filterOpen: "l2" });
  setLayout(
    parse({
      split: "down",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "cost" },
    })!,
    "other",
  );
  expect(useUi.getState().filters).toEqual({ l1: "make" });
  expect(useUi.getState().filterOpen).toBeNull();
});

test("two panes of one view: each keeps its own filter where it stays (BRD-3)", () => {
  const tree: LayoutNode = {
    split: "right",
    size: 0.5,
    first: { view: "commands" },
    second: {
      split: "down",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "diffs" },
    },
  };
  setLayout(tree, "test");
  // a tree written by hand: its leaves are known by their paths
  useUi.setState({ filters: { f: "make", sf: "test" }, filterOpen: null });
  setLayout(changeView(tree, "ss", "turns"));
  expect(useUi.getState().filters).toEqual({ f: "make", sf: "test" });
});
