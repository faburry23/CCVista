// A pane stays the pane it was while the layout changes around it: a split, a close, a
// move of another pane, or of itself, never mounts it again. Before leaves had ids the
// board knew a pane by its place in the tree, so each of these threw away what the pane
// held: its open entries, its scroll, a game, a loaded page.
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { useEffect, useState } from "react";
import { afterEach, expect, test } from "vitest";

import { Board } from "./Board";
import {
  leaves,
  parse,
  pathOf,
  removeLeaf,
  splitLeaf,
  swapLeaves,
  withSize,
  type LayoutNode,
} from "./tree";
import { PANES, register } from "../panes/registry";
import { BoardContext } from "../shell/context";
import { Shell } from "../shell/Shell";
import { resetBoard, useBoard } from "../store/store";
import { resetUi, setLayout, useUi } from "../store/ui";

afterEach(() => {
  cleanup();
  resetBoard();
  resetUi();
  for (const k of Object.keys(PANES)) delete PANES[k];
});

const lived = { mounts: 0, unmounts: 0 };

/** A pane that holds something of its own: a count, kept in its state. */
function Keeper() {
  const [count, setCount] = useState(0);
  useEffect(() => {
    lived.mounts++;
    return () => void lived.unmounts++;
  }, []);
  return (
    <button data-testid="keeper" onClick={() => setCount(count + 1)}>
      count {count}
    </button>
  );
}

const plain = (id: string) => ({
  manifest: {
    id,
    title: id,
    kind: "passive" as const,
    slices: [],
    tile: false as const,
  },
  Full: id === "keeper" ? Keeper : () => <p>{id}</p>,
});

/** keeper (l1) on the left; commands (l2) over diffs (l3) on the right. */
function three(): LayoutNode {
  lived.mounts = 0;
  lived.unmounts = 0;
  for (const id of ["keeper", "commands", "diffs", "todos", "cost"])
    register(plain(id));
  const tree = parse({
    split: "right",
    size: 0.5,
    first: { view: "keeper" },
    second: {
      split: "down",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "diffs" },
    },
  })!;
  useUi.setState({ layoutWait: false });
  setLayout(tree, "test");
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Board />
    </BoardContext.Provider>,
  );
  return tree;
}

const at = (id: string) => pathOf(useUi.getState().tree, id)!;
const change = (to: (tree: LayoutNode) => LayoutNode) =>
  act(() => setLayout(to(useUi.getState().tree)));
const views = () => leaves(useUi.getState().tree).map((l) => l.leaf.view);

test("a pane keeps what it holds through a split, a close and a move, of another pane or of itself", () => {
  three();
  const node = screen.getByTestId("keeper");
  fireEvent.click(node);
  expect(node.textContent).toBe("count 1");
  const same = () => {
    expect(lived).toEqual({ mounts: 1, unmounts: 0 });
    expect(screen.getByTestId("keeper")).toBe(node);
    expect(node.textContent).toBe("count 1");
  };
  // another pane is split: todos under commands
  change((t) => splitLeaf(t, at("l2"), "down", "todos").tree);
  expect(views()).toEqual(["keeper", "commands", "todos", "diffs"]);
  same();
  // the pane itself is split: cost on its left, the pane one level deeper
  change((t) => splitLeaf(t, at("l1"), "left", "cost").tree);
  expect(views()).toEqual(["cost", "keeper", "commands", "todos", "diffs"]);
  same();
  // another pane is closed: its neighbours move up a level
  change((t) => removeLeaf(t, at("l3"))!);
  expect(views()).toEqual(["cost", "keeper", "commands", "todos"]);
  same();
  // the pane's own neighbour is closed: the pane moves up a level
  change((t) => removeLeaf(t, at("l5"))!);
  expect(views()).toEqual(["keeper", "commands", "todos"]);
  same();
  // two other panes change places
  change((t) => swapLeaves(t, at("l2"), at("l4")));
  expect(views()).toEqual(["keeper", "todos", "commands"]);
  same();
  // the pane itself is moved: it changes places with another
  change((t) => swapLeaves(t, at("l1"), at("l2")));
  expect(views()).toEqual(["commands", "todos", "keeper"]);
  same();
});

test("each pane is drawn where the layout puts it, each divider where its split is", () => {
  three();
  const box = (el: Element | null) => {
    const s = (el as HTMLElement).style;
    return [s.left, s.top, s.width, s.height].join(" ");
  };
  const leaf = (path: string) =>
    document.querySelector(`.leaf[data-path="${path}"]`);
  const split = (path: string) =>
    document.querySelector<HTMLElement>(`[data-split="${path}"]`)!;
  expect(["f", "sf", "ss"].map((p) => box(leaf(p)))).toEqual([
    "0% 0% 50% 100%",
    "50% 0% 50% 50%",
    "50% 50% 50% 50%",
  ]);
  // a split is the box its divider moves in: the divider is at the first part's share
  expect([box(split("")), box(split("s"))]).toEqual([
    "0% 0% 100% 100%",
    "50% 0% 50% 100%",
  ]);
  const divider = (path: string) =>
    split(path).querySelector<HTMLElement>('[role="separator"]')!;
  expect([divider("").style.left, divider("s").style.top]).toEqual([
    "50%",
    "50%",
  ]);
  // a resize moves the leaves and the divider with it
  act(() => useUi.setState((s) => ({ tree: withSize(s.tree, "", 0.25) })));
  expect([box(leaf("f")), box(leaf("sf")), divider("").style.left]).toEqual([
    "0% 0% 25% 100%",
    "25% 0% 75% 50%",
    "25%",
  ]);
});

test("a move leaves every pane's element where it is in the page: only its place on screen changes", () => {
  // an element taken out and put back (a reorder) loads a frame inside it again
  three();
  const elements = () => Array.from(document.querySelectorAll(".leaf"));
  const before = elements();
  change((t) => swapLeaves(t, at("l1"), at("l3")));
  expect(views()).toEqual(["diffs", "commands", "keeper"]);
  expect(elements()).toEqual(before);
  expect(elements().every((el, i) => el === before[i])).toBe(true);
});

test("a reconnect's answer and a save's echo mount no pane again; a pane the answer does not have takes its filter with it", () => {
  lived.mounts = 0;
  lived.unmounts = 0;
  for (const id of ["keeper", "commands", "diffs"]) register(plain(id));
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  // saved before leaves had ids: keeper becomes l1, commands l2, each time it is read
  const saved = {
    split: "right",
    size: 0.5,
    first: { view: "keeper" },
    second: { view: "commands" },
  };
  const answer = (tree: unknown) =>
    act(() => useBoard.setState({ layout: { name: "last", tree } }));
  const reconnect = () => {
    act(() => useBoard.setState({ connection: "closed" }));
    act(() => useBoard.setState({ connection: "open" }));
  };
  act(() => useBoard.setState({ connection: "open" }));
  answer(saved);
  const node = screen.getByTestId("keeper");
  fireEvent.click(node);
  const same = () => {
    expect(lived).toEqual({ mounts: 1, unmounts: 0 });
    expect(screen.getByTestId("keeper")).toBe(node);
    expect(node.textContent).toBe("count 1");
  };
  // the echo of a save, as the board wrote it: with the ids
  answer(JSON.parse(JSON.stringify(useUi.getState().tree)));
  same();
  // the connection drops and comes back; the server still has the layout without ids
  reconnect();
  answer(saved);
  same();
  // again, and the answer was changed in another window: the pane is elsewhere in it,
  // commands is gone and diffs has its id
  act(() => useUi.setState({ filters: { l1: "mine", l2: "make" } }));
  reconnect();
  answer({
    split: "down",
    size: 0.3,
    first: { view: "diffs", id: "l2" },
    second: { view: "keeper", id: "l1" },
  });
  expect(views()).toEqual(["diffs", "keeper"]);
  same();
  expect(useUi.getState().filters).toEqual({ l1: "mine" });
});
