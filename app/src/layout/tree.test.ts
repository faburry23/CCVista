import { expect, test } from "vitest";

import {
  resizeLeaf,
  PRESETS,
  changeView,
  idAt,
  leaves,
  focusFrom,
  neighbour,
  readingOrder,
  nodeAt,
  parse,
  pathOf,
  removeLeaf,
  splitLeaf,
  swapLeaves,
  withIds,
  withSize,
  type LayoutNode,
  type SplitNode,
} from "./tree";

/** A tree as written before leaves had ids: the same, without them. */
const bare = (n: LayoutNode | null): unknown =>
  JSON.parse(JSON.stringify(n), (k, v) => (k === "id" ? undefined : v));
const ids = (n: LayoutNode) => leaves(n).map((l) => l.leaf.id);

test("the owner's layout loads and saves unchanged, but for the ids its leaves get", () => {
  const owner = {
    split: "right",
    size: 0.6,
    first: { view: "commands" },
    second: {
      split: "down",
      size: 0.5,
      first: { view: "diffs" },
      second: { view: "todos", args: {} },
    },
  };
  const tree = parse(owner);
  expect(bare(tree)).toEqual(owner);
  expect(ids(tree!)).toEqual(["l1", "l2", "l3"]);
  // saved and loaded again: the same tree, the same ids
  expect(parse(JSON.parse(JSON.stringify(tree)))).toEqual(tree);
  // loaded twice without ids: the same ids both times
  expect(parse(owner)).toEqual(tree);
  expect(leaves(tree!).map((l) => [l.path, l.leaf.view])).toEqual([
    ["f", "commands"],
    ["sf", "diffs"],
    ["ss", "todos"],
  ]);
});

test("bad trees are refused and sizes are kept sane", () => {
  expect(
    parse({ split: "sideways", first: { view: "a" }, second: { view: "b" } }),
  ).toBeNull();
  // a split with one usable side is that side (as the previous tool did)
  expect(parse({ split: "down", first: { view: "a" } })).toEqual({
    view: "a",
    id: "l1",
  });
  expect(parse(null)).toBeNull();
  expect(
    parse({
      split: "down",
      size: 7,
      first: { view: "a" },
      second: { view: "b" },
    }),
  ).toMatchObject({ size: 0.95 });
  expect(withSize(PRESETS.two, "", 0.3)).toMatchObject({ size: 0.3 });
});

test("presets", () => {
  const count = (name: string) => leaves(PRESETS[name]).length;
  expect([
    count("one"),
    count("two"),
    count("four"),
    count("eight"),
    count("ten"),
    count("twelve"),
    count("default"),
  ]).toEqual([1, 2, 4, 8, 10, 12, 6]);
  // the owner's three columns (2026-12-12), in reading order
  expect(leaves(PRESETS.ten).map((l) => l.leaf.view)).toEqual([
    "todos",
    "tasks",
    "notes",
    "errors",
    "turns",
    "messages",
    "system",
    "diffs",
    "commands",
    "context",
  ]);
  expect(leaves(PRESETS.default).map((l) => l.leaf.view)).toEqual([
    "commands",
    "diffs",
    "todos",
    "messages",
    "tests",
    "cost",
  ]);
});

test("focus moves to the neighbour", () => {
  const t = PRESETS.default;
  const path = (view: string) =>
    leaves(t).find((l) => l.leaf.view === view)!.path;
  expect(neighbour(t, path("commands"), "right")).toBe(path("diffs"));
  expect(neighbour(t, path("commands"), "down")).toBe(path("messages"));
  expect(neighbour(t, path("cost"), "up")).toBe(path("todos"));
  expect(neighbour(t, path("commands"), "left")).toBe(path("commands"));
  // the focus, at an edge, goes on in reading order, around the board
  const order = readingOrder(t);
  expect(order[0]).toBe(path("commands"));
  expect(focusFrom(t, path("commands"), "right")).toBe(path("diffs"));
  expect(focusFrom(t, path("commands"), "left")).toBe(order[order.length - 1]);
  expect(focusFrom(t, order[order.length - 1], "right")).toBe(order[0]);
  // right, held down, visits every pane once
  const seen: string[] = [];
  let at = order[0];
  for (let i = 0; i < order.length; i++) {
    seen.push(at);
    at = focusFrom(t, at, "right");
  }
  expect([...seen].sort()).toEqual([...order].sort());
  expect(at).toBe(order[0]);
});

test("leaves saved by the previous tool are converted", () => {
  expect(
    parse({ run: "ccview commands --tail --idle 7 --no-status --project x" }),
  ).toEqual({
    view: "commands",
    args: { tail: true, idle: 7, no_status: true },
    id: "l1",
  });
  expect(parse({ run: "htop" })).toBeNull();
  expect(
    parse({
      split: "right",
      first: { claude: true },
      second: { view: "diffs" },
    }),
  ).toEqual({ view: "diffs", id: "l1" });
});

test("add, change, move and close panes (the pane menu)", () => {
  const two = PRESETS.two; // commands | diffs
  const { tree: three, path } = splitLeaf(two, "s", "down", "todos");
  expect(path).toBe("ss");
  expect(leaves(three).map((l) => l.leaf.view)).toEqual([
    "commands",
    "diffs",
    "todos",
  ]);
  expect(nodeAt(three, "s")).toMatchObject({ split: "down", size: 0.5 });
  // the new pane left of a leaf comes first
  expect(splitLeaf(two, "f", "left", "cost").path).toBe("ff");
  expect(leaves(splitLeaf(two, "f", "up", "cost").tree)[0].leaf.view).toBe(
    "cost",
  );
  // another view is another pane: a new id, the others keep theirs
  expect(bare(changeView(three, "ss", "tests"))).toEqual(
    bare(splitLeaf(two, "s", "down", "tests").tree),
  );
  expect(ids(changeView(three, "ss", "tests"))).toEqual(["l1", "l2", "l4"]);
  expect(leaves(swapLeaves(three, "f", "ss")).map((l) => l.leaf.view)).toEqual([
    "todos",
    "diffs",
    "commands",
  ]);
  // closing a leaf gives its place to the sibling; the last leaf cannot go
  expect(removeLeaf(three, "ss")).toEqual(two);
  expect(removeLeaf(three, "f")).toEqual({
    split: "down",
    size: 0.5,
    first: { view: "diffs", id: "l2" },
    second: { view: "todos", id: "l3" },
  });
  expect(removeLeaf({ view: "commands" }, "")).toBeNull();
  // a split path is left alone
  expect(splitLeaf(three, "s", "right", "x").tree).toBe(three);
  expect(changeView(three, "s", "x")).toBe(three);
});

test("keyboard resize: the focused pane grows on its axis (additions 9.3)", () => {
  const t = PRESETS.two; // commands | diffs, size 0.5
  const size = (n: LayoutNode) => (n as SplitNode).size;
  expect(size(resizeLeaf(t, "f", "right", 0.05))).toBe(0.55);
  expect(size(resizeLeaf(t, "s", "right", 0.05))).toBe(0.45);
  let big = t;
  for (let i = 0; i < 20; i++) big = resizeLeaf(big, "f", "right", 0.05);
  expect(size(big)).toBe(0.9);
  expect(resizeLeaf(t, "f", "down", 0.05)).toBe(t); // no split on that axis
  // review B.5: the on-screen minimum (120 px of a 400 px split = 0.3) clamps both ways
  const min = () => 0.3;
  let grown = t;
  for (let i = 0; i < 20; i++)
    grown = resizeLeaf(grown, "f", "right", 0.05, min);
  expect(size(grown)).toBe(0.7);
  let shrunk = t;
  for (let i = 0; i < 20; i++)
    shrunk = resizeLeaf(shrunk, "f", "right", -0.05, min);
  expect(size(shrunk)).toBe(0.3);
  // a split too small for two panes is left alone
  expect(resizeLeaf(t, "f", "right", 0.05, () => 0.6)).toBe(t);
  // four: rows of columns; Down on a leaf in the first row moves the row divider
  const four = PRESETS.four;
  expect(size(resizeLeaf(four, "ff", "down", 0.05))).toBe(0.55);
  expect(size((resizeLeaf(four, "ff", "right", 0.05) as SplitNode).first)).toBe(
    0.55,
  );
});

test("a leaf keeps the subscription it names; anything else is dropped (note 17)", () => {
  expect(parse({ view: "commands", sub: "s2" })).toEqual({
    view: "commands",
    sub: "s2",
    id: "l1",
  });
  expect(bare(parse({ view: "commands", sub: 3 }))).toEqual({
    view: "commands",
  });
  expect(bare(parse({ view: "commands", sub: "main" }))).toEqual({
    view: "commands",
  });
});

test("every leaf of a preset has an id, each once", () => {
  for (const tree of Object.values(PRESETS)) {
    const all = ids(tree);
    expect(all.every((id) => typeof id === "string")).toBe(true);
    expect(new Set(all).size).toBe(all.length);
  }
  expect(ids(PRESETS.default)).toEqual(["l1", "l2", "l3", "l4", "l5", "l6"]);
});

test("a leaf keeps its id through a split, a close, a move and a resize", () => {
  const two = PRESETS.two; // commands l1 | diffs l2
  const { tree: three, id } = splitLeaf(two, "f", "left", "todos");
  // the new pane has a new id; commands went from "f" to "fs" with its own
  expect(id).toBe("l3");
  expect([
    pathOf(three, "l3"),
    pathOf(three, "l1"),
    pathOf(three, "l2"),
  ]).toEqual(["ff", "fs", "s"]);
  expect(idAt(three, "fs")).toBe("l1");
  expect(idAt(three, "f")).toBeNull(); // a split
  // a move: the two leaves change places, each with its id
  const moved = swapLeaves(three, "fs", "s");
  expect([pathOf(moved, "l1"), pathOf(moved, "l2")]).toEqual(["s", "fs"]);
  // a close: the others keep theirs, wherever they end up
  const closed = removeLeaf(three, "ff")!;
  expect([pathOf(closed, "l1"), pathOf(closed, "l2")]).toEqual(["f", "s"]);
  expect(ids(resizeLeaf(three, "fs", "right", 0.05))).toEqual(ids(three));
  expect(ids(withSize(three, "", 0.3))).toEqual(ids(three));
  // an id is not given twice while its leaf is there: the next split gets l4
  expect(splitLeaf(three, "s", "down", "cost").id).toBe("l4");
});

test("a loaded layout keeps the ids it was saved with; a missing, bad or repeated one is replaced", () => {
  const saved = {
    split: "right",
    size: 0.5,
    first: { view: "commands", id: "l7" },
    second: {
      split: "down",
      size: 0.5,
      first: { view: "diffs", id: "l7" }, // twice: the second gets another
      second: {
        split: "down",
        size: 0.5,
        first: { view: "todos", id: 4 }, // not a string
        second: {
          split: "down",
          size: 0.5,
          first: { view: "cost", id: "a b" }, // not an id
          second: { view: "turns", id: "mine_1" }, // any short name is kept
        },
      },
    },
  };
  const all = ids(parse(saved)!);
  expect(all[0]).toBe("l7");
  expect(all[4]).toBe("mine_1");
  expect(new Set(all).size).toBe(5);
  expect(all.every((id) => /^[A-Za-z0-9_-]+$/.test(id!))).toBe(true);
  // nothing to do: the same tree, not a copy
  const tree = parse(saved)!;
  expect(withIds(tree)).toBe(tree);
});

test("a tree written by hand has no ids: its leaves are known by their paths", () => {
  const tree: LayoutNode = {
    split: "right",
    size: 0.5,
    first: { view: "commands" },
    second: { view: "diffs" },
  };
  expect(leaves(tree).map((l) => l.id)).toEqual(["f", "s"]);
  expect([pathOf(tree, "s"), idAt(tree, "s")]).toEqual(["s", "s"]);
  expect(pathOf(tree, "l1")).toBeNull();
});
