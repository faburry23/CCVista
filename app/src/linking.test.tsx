// Panes are linked (additions.md 1.3): a click in one pane lands every other pane on its
// part of that moment. Two panes side by side, both in their full view, fed with the
// recorded frames of mixed.jsonl (turn 1: a note at line 6, calls at 7…21, the answer at
// 23; turn 2 changes no file).
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import frames from "../../tests/fixtures/frames/mixed.json";
import web from "../../tests/fixtures/frames/web.json";
import "./panes";
import { BoardContext } from "./shell/context";
import { Shell, paneAction } from "./shell/Shell";
import { emptySub, useBoard } from "./store/store";
import type { ClientFrame, ServerFrame } from "./store/types";
import { useUi } from "./store/ui";
import { reset } from "./test/board";
import { attach } from "./transport/connect";
import { FakeTransport } from "./transport/fake";
import { setSub } from "./store/sub";

afterEach(() => {
  vi.useRealTimers();
  reset();
});

const FULL = { w: 900, h: 700 };

function two(left: string, right: string, more: ServerFrame[] = []) {
  const t = new FakeTransport([...(frames as ServerFrame[]), ...more]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: left },
      second: { view: right },
    },
    focused: "f",
  });
  render(<Shell sizes={{ f: FULL, s: FULL }} />);
  return t;
}
const pane = (view: string) => document.querySelector(`[data-view="${view}"]`)!;
const flashed = (view: string) =>
  Array.from(
    pane(view).querySelectorAll(
      ".flash [data-call], .flash[data-call], .flash [data-seq]",
    ),
  ).map((e) => e.getAttribute("data-call") ?? e.getAttribute("data-seq"));

test("an answer clicked in messages: commands lands on the last command before it", () => {
  vi.useFakeTimers();
  two("messages", "commands");
  fireEvent.click(pane("messages").querySelector('[data-seq="23"]')!);
  expect(useBoard.getState().subs.main.selection).toMatchObject({
    turn: 1,
    seq: 23,
    src: "messages",
  });
  expect(flashed("commands")).toEqual(["toolu_shot"]);
  act(() => void vi.advanceTimersByTime(1600));
  expect(flashed("commands")).toEqual([]);
});

test("a command clicked: messages lands on the note before it, shown though notes are off", () => {
  two("commands", "messages");
  expect(pane("messages").querySelector('[data-seq="6"]')).toBeNull(); // notes are off
  fireEvent.click(pane("commands").querySelector('[data-call="toolu_edit1"]')!);
  expect(
    pane("messages").querySelector('[data-seq="6"]')?.textContent,
  ).toContain("Let me fix the greeting.");
  expect(flashed("messages")).toEqual(["6"]);
});

test("a file clicked in files: diffs highlights every change of it; diffs back to files", () => {
  two("files", "diffs");
  fireEvent.click(
    pane("files").querySelector('[data-path="/Users/dev/demo/hello.py"]')!,
  );
  expect(
    Array.from(pane("diffs").querySelectorAll(".diff-block.selected")).map(
      (e) => e.getAttribute("data-call"),
    ),
  ).toEqual(["toolu_edit1", "toolu_sed"]);
  expect(flashed("diffs")).toEqual(["toolu_sed"]);
  // a change clicked in diffs selects its file in the files pane
  fireEvent.click(pane("diffs").querySelector('[data-call="toolu_write1"]')!);
  expect(pane("files").querySelector(".files-detail strong")?.textContent).toBe(
    "test_hello.py",
  );
});

test("a turn without file changes: diffs says so", () => {
  two("turns", "diffs");
  fireEvent.click(pane("turns").querySelector('.turn-line[data-turn="2"]')!);
  expect(screen.getByTestId("strip").textContent).toContain(
    "no file changes in turn 2",
  );
});

test("g selects the focused pane's entry like a click", () => {
  two("commands", "messages");
  act(() => paneAction("sync", "f"));
  // the newest command is toolu_sed in turn 3
  expect(useBoard.getState().subs.main.selection).toMatchObject({
    turn: 3,
    call: "toolu_sed",
    src: "commands",
  });
});

test("tasks: the task a clicked line started flashes, even when finished ones are hidden", () => {
  const t = two("tasks", "commands", web as ServerFrame[]);
  void t;
  // bg1 failed and is hidden by default; its start line is 7 in web.jsonl
  expect(pane("tasks").querySelector('[data-task="bg1"]')).toBeNull();
  act(() =>
    setSub("main", {
      selection: { turn: 1, seq: 7, origin: "leaf:s", src: "commands" },
    }),
  );
  expect(pane("tasks").querySelector('[data-task="bg1"]')?.className).toContain(
    "flash",
  );
});

test("to-dos: the items that changed in the selected turn flash", () => {
  two("turns", "todos");
  fireEvent.click(pane("turns").querySelector('.turn-line[data-turn="2"]')!);
  expect(pane("todos").querySelector(".todo")?.className).toContain("flash");
});

test("small list panes are their full view: a click on a turn selects it (additions 9.1)", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "turns" },
      second: { view: "commands" },
    },
    focused: "f",
  });
  const TILE = { w: 300, h: 150 };
  render(<Shell sizes={{ f: TILE, s: TILE }} />);
  expect(pane("commands").getAttribute("data-mode")).toBe("full");
  fireEvent.click(pane("turns").querySelector('.turn-line[data-turn="1"]')!);
  expect(useBoard.getState().subs.main.selection?.turn).toBe(1);
});

test("a click pauses the board; no pane shows a paused marker, the strip does (note 38)", () => {
  two("turns", "cost");
  fireEvent.click(pane("turns").querySelector('.turn-line[data-turn="1"]')!);
  expect(useUi.getState().follow.main?.paused ?? false).toBe(true);
  expect(document.querySelector(".paused-marker")).toBeNull();
  expect(screen.getByTestId("strip").textContent).toContain("⏸ paused");
});

test("a wheel scroll in messages sets the board's turn softly: turns highlights it, nothing is sent; a click still is (note 38)", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "messages" },
      second: { view: "turns" },
    },
    focused: "f",
  });
  const sent: ClientFrame[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ f: FULL, s: FULL }} />
    </BoardContext.Provider>,
  );
  const list = pane("messages").querySelector(".vlist")!;
  // the user scrolls messages to its last rows, turn 3's
  fireEvent.wheel(list);
  list.scrollTop = 100_000;
  fireEvent.scroll(list);
  expect(useBoard.getState().subs.main.selection).toMatchObject({
    turn: 3,
    soft: true,
    src: "messages",
  });
  expect(
    pane("turns").querySelector('.turn-line[data-turn="3"]')!.className,
  ).toContain("selected");
  expect(sent.filter((f) => f.type === "select")).toEqual([]);
  // a click is a selection the server hears of
  fireEvent.click(pane("turns").querySelector('.turn-line[data-turn="2"]')!);
  expect(sent.filter((f) => f.type === "select")).toHaveLength(1);
});

test("catching up forgets the turn a scroll placed, so turns stops highlighting it; a clicked turn stays (issue 6)", () => {
  two("messages", "turns");
  const list = pane("messages").querySelector(".vlist")!;
  fireEvent.wheel(list);
  list.scrollTop = 100_000;
  fireEvent.scroll(list);
  expect(useBoard.getState().subs.main.selection).toMatchObject({
    turn: 3,
    soft: true,
  });
  fireEvent.keyDown(window, { key: "f" });
  expect(useBoard.getState().subs.main.selection).toBeNull();
  expect(pane("turns").querySelector(".turn-line.selected")).toBeNull();
  // a click is the user's choice: catching up keeps it
  fireEvent.click(pane("turns").querySelector('.turn-line[data-turn="2"]')!);
  fireEvent.keyDown(window, { key: "f" });
  expect(useBoard.getState().subs.main.selection?.turn).toBe(2);
});

// One paused state for the board (owner's note 38, step 3.13). The test DOM has no
// layout: a list's heights are set by hand, and a scroll is the user's after a wheel.
function userScroll(view: string, top: number) {
  const list = pane(view).querySelector(".vlist") as HTMLElement;
  Object.defineProperty(list, "scrollHeight", {
    value: 2000,
    configurable: true,
  });
  Object.defineProperty(list, "clientHeight", {
    value: 200,
    configurable: true,
  });
  fireEvent.wheel(list);
  list.scrollTop = top;
  fireEvent.scroll(list);
}
const scrollUp = (view: string) => {
  userScroll(view, 1000);
  userScroll(view, 500);
};
/** The turns slice as recorded, with a turn 9 more: a new entry in the turns pane. */
function oneMoreTurn(): ServerFrame {
  const snap = JSON.parse(
    JSON.stringify(
      (frames as { type: string; slice?: string; snapshot?: unknown }[]).find(
        (f) => f.type === "state" && f.slice === "turns" && f.snapshot,
      )!.snapshot,
    ),
  );
  snap.turns["9"] = { ...snap.turns["1"], turn: 9 };
  return {
    type: "state",
    sub: "main",
    slice: "turns",
    snapshot: snap,
  } as ServerFrame;
}
const boardPaused = () => useUi.getState().follow.main?.paused ?? false;

test("a scroll up in commands pauses the board: turns stops following too; f catches up (note 38)", () => {
  const t = two("commands", "turns");
  expect(boardPaused()).toBe(false);
  scrollUp("commands");
  expect(boardPaused()).toBe(true);
  // a new turn arrives: the turns pane, paused with the board, puts it under the divider
  act(() => t.push(oneMoreTurn()));
  expect(pane("turns").querySelector(".new-divider")).not.toBeNull();
  // no pane says it is paused: the strip does
  expect(document.querySelector(".paused-marker")).toBeNull();
  act(() => void fireEvent.keyDown(window, { key: "f" }));
  expect(boardPaused()).toBe(false);
});

test("a filter typed in diffs pauses nothing; its pane says the filter is on (note 38)", () => {
  two("commands", "diffs");
  act(() => useUi.setState({ focused: "s" }));
  act(() => paneAction("filter", "s"));
  fireEvent.change(screen.getByLabelText("filter"), {
    target: { value: "hello" },
  });
  expect(boardPaused()).toBe(false);
  expect(screen.getByText("⏸ paused · filter active, Esc")).toBeTruthy();
});

test("the pane being read scrolled to its bottom catches up the board (note 38)", () => {
  two("commands", "turns");
  scrollUp("commands");
  expect(boardPaused()).toBe(true);
  userScroll("commands", 1800); // the bottom
  expect(boardPaused()).toBe(false);
});

test("the board catches up by itself after the seconds set (note 38)", () => {
  vi.useFakeTimers();
  two("commands", "turns");
  act(() => useUi.setState({ followAgainSeconds: 5 }));
  scrollUp("commands");
  expect(useUi.getState().follow.main?.left).toBe(5);
  act(() => void vi.advanceTimersByTime(4000));
  expect(useUi.getState().follow.main?.left).toBe(1);
  expect(boardPaused()).toBe(true);
  act(() => void vi.advanceTimersByTime(1000));
  expect(boardPaused()).toBe(false);
});

test("a leaf on another subscription shows its session; a click selects in it; a reconnect subscribes it again (note 17)", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useBoard.setState((s) => ({
    subTargets: { s2: { session: "web" } },
    subs: { ...s.subs, s2: emptySub() },
  }));
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "commands", sub: "s2" },
    },
    focused: "f",
  });
  const sent: ClientFrame[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ f: FULL, s: FULL }} />
    </BoardContext.Provider>,
  );
  // the other session's frames, for s2
  act(() => {
    for (const f of web as ServerFrame[])
      if ("sub" in f) t.push({ ...f, sub: "s2" } as ServerFrame);
  });
  const leaf = (path: string, call: string) =>
    document.querySelector(`.leaf[data-path="${path}"] [data-call="${call}"]`);
  expect(leaf("s", "toolu_fetch1")).not.toBeNull();
  // its title says it shows another session; main's does not
  expect(
    document.querySelector('.leaf[data-path="s"] .pane-sub'),
  ).not.toBeNull();
  expect(document.querySelector('.leaf[data-path="f"] .pane-sub')).toBeNull();
  expect(leaf("s", "toolu_grep")).toBeNull();
  expect(leaf("f", "toolu_grep")).not.toBeNull();
  expect(leaf("f", "toolu_fetch1")).toBeNull();
  fireEvent.click(leaf("s", "toolu_fetch1")!);
  expect(sent.filter((f) => f.type === "select").pop()).toMatchObject({
    sub: "s2",
  });
  expect(useBoard.getState().subs.s2.selection?.src).toBe("commands");
  expect(useBoard.getState().subs.main.selection).toBeNull();
  // a new connection: s2 is subscribed again
  const before = sent.length;
  act(() => t.close());
  act(() => t.connect());
  expect(sent.slice(before)).toContainEqual({
    type: "subscribe",
    sub: "s2",
    project: null,
    session: "web",
    history: "all",
  });
});

test("a scroll up in a pane on s2 pauses s2 only: the strip stays quiet; f catches up both (note 17)", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useBoard.setState((s) => ({
    subTargets: { s2: { session: "web" } },
    subs: { ...s.subs, s2: emptySub() },
  }));
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "commands", sub: "s2" },
    },
    focused: "f",
  });
  render(<Shell sizes={{ f: FULL, s: FULL }} />);
  act(() => {
    for (const f of web as ServerFrame[])
      if ("sub" in f) t.push({ ...f, sub: "s2" } as ServerFrame);
  });
  const scrollLeaf = (path: string, top: number) => {
    const list = document.querySelector(
      `.leaf[data-path="${path}"] .vlist`,
    ) as HTMLElement;
    Object.defineProperty(list, "scrollHeight", {
      value: 2000,
      configurable: true,
    });
    Object.defineProperty(list, "clientHeight", {
      value: 200,
      configurable: true,
    });
    fireEvent.wheel(list);
    list.scrollTop = top;
    fireEvent.scroll(list);
  };
  scrollLeaf("s", 1000);
  scrollLeaf("s", 500);
  const follow = () => useUi.getState().follow;
  expect(follow().s2?.paused).toBe(true);
  expect(follow().main?.paused ?? false).toBe(false);
  expect(screen.getByTestId("strip").querySelector(".strip-paused")).toBeNull();
  scrollLeaf("f", 1000);
  scrollLeaf("f", 500);
  expect(follow().main?.paused).toBe(true);
  expect(
    screen.getByTestId("strip").querySelector(".strip-paused"),
  ).not.toBeNull();
  act(() => void fireEvent.keyDown(window, { key: "f" }));
  expect(follow().s2?.paused).toBe(false);
  expect(follow().main?.paused).toBe(false);
});
