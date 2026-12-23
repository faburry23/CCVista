import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import App from "./App";
import { useNotice } from "./lib/notice";
import { ANSWER_WAIT_MS } from "./lib/req";
import frames from "../../tests/fixtures/frames/mixed.json";
import {
  PRESETS,
  changeView,
  idAt,
  leaves,
  readingOrder,
  type SplitNode,
} from "./layout/tree";
import { register } from "./panes/registry";
import { PANES } from "./panes/registry";
import { BoardContext } from "./shell/context";
import { LAYOUT_WAIT_MS, Shell } from "./shell/Shell";
import { modeFor } from "./shell/PaneFrame";
import { applyFrame } from "./store/apply";
import { resetBoard, useBoard, type BoardState } from "./store/store";
import type { ClientFrame, ServerFrame } from "./store/types";
import { resetUi, setLayout, useUi } from "./store/ui";
import { attach } from "./transport/connect";
import { FakeTransport } from "./transport/fake";
import type { PaneProps } from "./panes/types";
import { setSub } from "./store/sub";

afterEach(() => {
  cleanup();
  useNotice.setState(null, true);
  resetBoard();
  resetUi();
  for (const k of Object.keys(PANES)) delete PANES[k];
  // a test that set `?app=1` and then failed would leave it for the next ones
  window.history.replaceState(null, "", "/");
});

/** A fixed "now": a test never reads the clock (CLAUDE.md; review BRD-23). */
const NOW = 1_800_000_000_000;

const applyFrameTo = (s: BoardState, f: ServerFrame) => applyFrame(s, f, NOW);

function frameViews(): string[] {
  return Array.from(document.querySelectorAll("[data-view]")).map(
    (e) => e.getAttribute("data-view") ?? "",
  );
}

test("with recorded frames: the strip and the default layout's frames", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  t.push({
    type: "status",
    sub: "main",
    state: "your_turn",
    detail: null,
    since: null,
    doing: "",
  });
  render(<App />);
  expect(screen.getByTestId("strip").textContent).toContain("YOUR TURN");
  expect(screen.getByTestId("strip").textContent).toContain("demo · turn 3");
  // a new turn reaches the strip through the turns slice
  act(() =>
    t.push({
      type: "state",
      sub: "main",
      slice: "turns",
      delta: { op: "upsert", key: "4", value: { turn: 4 } },
    }),
  );
  expect(screen.getByTestId("strip").textContent).toContain("demo · turn 4");
  expect(frameViews()).toEqual([
    "commands",
    "diffs",
    "todos",
    "messages",
    "tests",
    "cost",
  ]);
  const names = Array.from(document.querySelectorAll(".pane-name")).map(
    (e) => e.textContent,
  );
  expect(names[0]).toBe("Commands");
});

const quiet = (name: string, threshold = { w: 300, h: 200 }) => ({
  manifest: {
    id: name,
    title: name.toUpperCase(),
    kind: "passive" as const,
    slices: [],
    tileThreshold: threshold,
  },
  Tile: (p: PaneProps) => (
    <p data-testid={`${name}-tile`}>
      {p.selection ? `turn ${p.selection.turn}` : "tile"}
    </p>
  ),
  Full: (p: PaneProps) => (
    <p data-testid={`${name}-full`}>
      {p.selection ? `turn ${p.selection.turn}` : "full"}
    </p>
  ),
});

test("a list pane (tile: false) is its full view at any size (additions 9.1)", () => {
  register({
    manifest: {
      ...quiet("commands").manifest,
      tileThreshold: undefined,
      tile: false,
    },
    Full: quiet("commands").Full,
  });
  expect(modeFor("commands", { w: 10, h: 10 })).toBe("full");
});

test("tile or full by the leaf's size", () => {
  register(quiet("commands"));
  expect(modeFor("commands", { w: 299, h: 500 })).toBe("tile");
  expect(modeFor("commands", { w: 300, h: 200 })).toBe("full");
  const path = leaves(useUi.getState().tree)[0].path;
  render(<Shell sizes={{ [path]: { w: 800, h: 600 } }} />);
  expect(screen.getByTestId("commands-full")).toBeTruthy();
});

test("zoom and back keep the tree", () => {
  render(<Shell />);
  const before = useUi.getState().tree;
  act(() => void fireEvent.keyDown(window, { key: "z" }));
  const zoomed = useUi.getState().zoomed;
  expect(zoomed).toBe(useUi.getState().focused);
  const hidden = Array.from(
    document.querySelectorAll<HTMLElement>(".leaf"),
  ).filter((l) => l.style.display === "none");
  expect(hidden.length).toBe(5);
  // the zoomed leaf fills the board, and no divider is left to drag
  const leaf = document.querySelector<HTMLElement>(
    `.leaf[data-leaf="${zoomed}"]`,
  )!;
  const box = (el: HTMLElement) =>
    [el.style.left, el.style.top, el.style.width, el.style.height].join(" ");
  expect(box(leaf)).toBe("0% 0% 100% 100%");
  expect(document.querySelectorAll('[role="separator"]').length).toBe(0);
  act(() => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(useUi.getState().zoomed).toBeNull();
  expect(useUi.getState().tree).toBe(before);
  // back: the leaf has its own part of the board again, the dividers are there
  expect(box(leaf)).not.toBe("0% 0% 100% 100%");
  expect(document.querySelectorAll('[role="separator"]').length).toBe(5);
});

test("focus moves with Alt+arrows", () => {
  render(<Shell />);
  const tree = useUi.getState().tree;
  const path = (v: string) => leaves(tree).find((l) => l.leaf.view === v)!.id;
  act(
    () => void fireEvent.keyDown(window, { key: "ArrowRight", altKey: true }),
  );
  expect(useUi.getState().focused).toBe(path("diffs"));
  act(() => void fireEvent.keyDown(window, { key: "ArrowDown", altKey: true }));
  expect(useUi.getState().focused).toBe(path("tests"));
});

test("while zoomed, Alt+arrows move the zoom, and the title row's list picks a pane", () => {
  render(<Shell />);
  const tree = useUi.getState().tree;
  const path = (v: string) => leaves(tree).find((l) => l.leaf.view === v)!.id;
  act(() => void fireEvent.keyDown(window, { key: "z" }));
  expect(useUi.getState().zoomed).toBe(path("commands"));
  // zoomed, the arrows step through the panes in reading order, 1 to n and around
  const order = readingOrder(tree).map((at) => idAt(tree, at));
  expect(order[0]).toBe(path("commands"));
  act(
    () => void fireEvent.keyDown(window, { key: "ArrowRight", altKey: true }),
  );
  expect(useUi.getState().zoomed).toBe(order[1]);
  expect(useUi.getState().focused).toBe(order[1]);
  act(() => void fireEvent.keyDown(window, { key: "ArrowLeft", altKey: true }));
  act(() => void fireEvent.keyDown(window, { key: "ArrowUp", altKey: true }));
  expect(useUi.getState().zoomed).toBe(order[order.length - 1]); // around
  act(() => void fireEvent.keyDown(window, { key: "ArrowDown", altKey: true }));
  expect(useUi.getState().zoomed).toBe(order[0]);
  // one list, in the zoomed pane's title row, with every pane numbered in that order
  const picks = document.querySelectorAll(".pane-zoom-pick");
  expect(picks.length).toBe(1);
  const pick = picks[0] as HTMLSelectElement;
  expect(pick.options.length).toBe(leaves(tree).length);
  expect(pick.options[0].textContent).toMatch(/^1 · [Cc]ommands$/); // the test registry has no titles
  fireEvent.change(pick, { target: { value: path("tests") } });
  expect(useUi.getState().zoomed).toBe(path("tests"));
  act(() => void fireEvent.keyDown(window, { key: "z" }));
  expect(useUi.getState().zoomed).toBeNull();
  expect(document.querySelector(".pane-zoom-pick")).toBeNull();
});

test("in the app, Cmd+ and Cmd- scale the board and save it; Cmd+0 resets", () => {
  window.history.replaceState(null, "", "/?app=1");
  const sent: ClientFrame[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  act(() => void fireEvent.keyDown(window, { key: "=", metaKey: true }));
  expect(useUi.getState().scale).toBe(1.1);
  expect(document.documentElement.style.zoom).toBe("1.1");
  expect(sent.pop()).toEqual({
    type: "settings_put",
    values: { ui_scale: 1.1 },
  });
  act(() => void fireEvent.keyDown(window, { key: "-", metaKey: true }));
  act(() => void fireEvent.keyDown(window, { key: "-", metaKey: true }));
  expect(useUi.getState().scale).toBe(0.9);
  act(() => void fireEvent.keyDown(window, { key: "0", metaKey: true }));
  expect(useUi.getState().scale).toBe(1);
  expect(document.documentElement.style.zoom).toBe("");
});

test("keys typed in an editable element stay there (review B.14)", () => {
  render(<Shell />);
  const box = document.createElement("div");
  box.setAttribute("contenteditable", "true");
  const inner = document.createElement("span");
  box.appendChild(inner);
  document.body.appendChild(box);
  // a letter: Alt+arrow, the key this test pressed before, is one of the chords that
  // now act from a field (shell/keys-fields.test.tsx)
  act(() => void fireEvent.keyDown(inner, { key: "z" }));
  expect(useUi.getState().zoomed).toBeNull();
  box.setAttribute("contenteditable", "false");
  act(() => void fireEvent.keyDown(inner, { key: "z" }));
  expect(useUi.getState().zoomed).not.toBeNull();
  box.remove();
});

test("Ctrl+Alt+arrows resize the focused pane by 5 % (additions 9.3)", () => {
  useUi.setState({ tree: PRESETS.two, focused: "l1" });
  render(<Shell />);
  const right = { key: "ArrowRight", altKey: true, ctrlKey: true };
  act(() => void fireEvent.keyDown(window, right));
  expect((useUi.getState().tree as SplitNode).size).toBe(0.55);
  act(() => void fireEvent.keyDown(window, { ...right, key: "ArrowLeft" }));
  expect((useUi.getState().tree as SplitNode).size).toBe(0.5);
  expect(useUi.getState().focused).toBe("l1"); // not a focus move
});

test("Ctrl+Alt+arrows stop at the 120 px a divider keeps (review B.5)", () => {
  useUi.setState({ tree: PRESETS.two, focused: "l1" });
  render(<Shell />);
  // the root split is 400 px wide on screen: a pane keeps at least 120 px, a share of 0.3
  const split = document.querySelector('[data-split=""]') as HTMLElement;
  split.getBoundingClientRect = () => ({ width: 400, height: 300 }) as DOMRect;
  const left = { key: "ArrowLeft", altKey: true, ctrlKey: true };
  for (let i = 0; i < 10; i++) act(() => void fireEvent.keyDown(window, left));
  expect((useUi.getState().tree as SplitNode).size).toBe(0.3);
});

test("a selection reaches every pane", () => {
  register(quiet("commands", { w: 0, h: 0 }));
  register(quiet("diffs", { w: 0, h: 0 }));
  render(<Shell />);
  act(() => setSub("main", { selection: { turn: 2, origin: "c3" } }));
  expect(screen.getByTestId("commands-full").textContent).toBe("turn 2");
  expect(screen.getByTestId("diffs-full").textContent).toBe("turn 2");
});

// React rethrows a render error on the window, and jsdom prints every one nobody marked
// handled, stack and all: in `make test` that reads like a failure. These panes throw on
// purpose, so the test marks those errors handled, and only those: any other error still
// prints and fails as before.
const THROWN_ON_PURPOSE = new Set(["boom", "counter boom"]);
function quietWindowErrors() {
  const hush = (e: ErrorEvent) => {
    if (THROWN_ON_PURPOSE.has((e.error as Error | undefined)?.message ?? ""))
      e.preventDefault();
  };
  window.addEventListener("error", hush);
  return () => window.removeEventListener("error", hush);
}

test("a pane that throws is isolated", () => {
  const spy = console.error;
  console.error = () => {};
  const unquiet = quietWindowErrors();
  register({
    ...quiet("commands", { w: 0, h: 0 }),
    Full: () => {
      throw new Error("boom");
    },
  });
  register(quiet("diffs", { w: 0, h: 0 }));
  render(<Shell />);
  console.error = spy;
  unquiet();
  expect(
    document.querySelector('[data-view="commands"] .pane-failed')?.textContent,
  ).toContain("failed");
  expect(screen.getByTestId("diffs-full")).toBeTruthy();
});

test("a failed pane recovers when its view changes; a counter that throws is isolated (BRD-17)", () => {
  const spy = console.error;
  console.error = () => {};
  const unquiet = quietWindowErrors();
  try {
    register({
      ...quiet("commands", { w: 0, h: 0 }),
      Full: () => {
        throw new Error("boom");
      },
    });
    register({
      ...quiet("diffs", { w: 0, h: 0 }),
      Counters: () => {
        throw new Error("counter boom");
      },
    });
    register(quiet("turns", { w: 0, h: 0 }));
    render(<Shell />);
    // the board stands: diffs' body draws though its counter threw
    expect(screen.getByTestId("diffs-full")).toBeTruthy();
    expect(
      document.querySelector('[data-view="commands"] .pane-failed'),
    ).not.toBeNull();
    // Change pane to… on the failed one: the new view draws, not "failed"
    const at = leaves(useUi.getState().tree).find(
      (l) => l.leaf.view === "commands",
    )!.path;
    act(() => setLayout(changeView(useUi.getState().tree, at, "turns")));
    expect(screen.getByTestId("turns-full")).toBeTruthy();
    expect(document.querySelector(".pane-failed")).toBeNull();
  } finally {
    console.error = spy;
    unquiet();
  }
});

test("the saved layout is loaded and changes are saved as last", async () => {
  const t = new FakeTransport();
  attach(t);
  t.connect();
  render(<Shell />);
  act(() =>
    t.push({
      type: "layout",
      name: "last",
      tree: {
        split: "right",
        size: 0.5,
        first: { view: "commands" },
        second: { view: "cost" },
      },
    }),
  );
  expect(frameViews()).toEqual(["commands", "cost"]);
});

test("the edge: accent for 5 s after live data, red on alert, unread dot", () => {
  // the edge reads Date.now() against the frames' NOW: the clock set to NOW, or the test
  // passes only while NOW is more than a timer's 24.8 days away (failed 2026-12-21)
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
  try {
    let alarm = false;
    register({
      ...quiet("commands"),
      manifest: { ...quiet("commands").manifest, slices: ["calls"] },
      alert: () => alarm,
    });
    render(<Shell />);
    const pane = () => document.querySelector('[data-view="commands"]')!;
    expect(pane().className).toContain("edge-quiet");
    // a snapshot is history: no accent
    act(() =>
      useBoard.setState((s) =>
        applyFrameTo(s, {
          type: "state",
          sub: "main",
          slice: "calls",
          snapshot: { calls: [] },
        }),
      ),
    );
    expect(pane().className).toContain("edge-quiet");
    act(() =>
      useBoard.setState((s) =>
        applyFrameTo(s, {
          type: "state",
          sub: "main",
          slice: "calls",
          delta: { op: "upsert", key: "a", value: { id: "a" } },
        }),
      ),
    );
    expect(pane().className).toContain("edge-recent");
    act(() => void vi.advanceTimersByTime(5001));
    expect(pane().className).toContain("edge-quiet");
    alarm = true;
    act(() => setSub("main", { status: null }));
    expect(pane().className).toContain("edge-alert");
    // the pane is focused at the start, so nothing is unread; focus another one
    act(() => useUi.setState({ focused: "l4" })); // messages
    // after the pane was last seen (NOW), at the clock's time
    act(() =>
      useBoard.setState((s) =>
        applyFrame(
          s,
          {
            type: "state",
            sub: "main",
            slice: "calls",
            delta: { op: "upsert", key: "b", value: { id: "b" } },
          },
          NOW + 5001,
        ),
      ),
    );
    expect(pane().querySelector(".unread-dot")).toBeTruthy();
    act(() => useUi.setState({ focused: leaves(useUi.getState().tree)[0].id }));
    expect(pane().querySelector(".unread-dot")).toBeNull();
  } finally {
    vi.useRealTimers();
  }
});

test("disconnected: the strip says so with the last update", () => {
  // the strip reads Date.now(): a fixed one, or a slow run says "13s" (review BRD-23)
  vi.useFakeTimers({
    now: NOW,
    toFake: ["Date", "setInterval", "clearInterval"],
  });
  try {
    render(<Shell />);
    act(() =>
      useBoard.setState({ connection: "open", lastUpdate: NOW - 12_000 }),
    );
    act(() => useBoard.setState({ connection: "closed" }));
    expect(screen.getByTestId("strip").textContent).toContain(
      "disconnected · last update 12s ago",
    );
    act(() => useBoard.setState({ connection: "open" }));
    expect(screen.getByTestId("strip").textContent).not.toContain(
      "disconnected",
    );
  } finally {
    vi.useRealTimers();
  }
});

test("[ and ] move the selection and tell the server", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  const sent: unknown[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  // with no selection, [ goes to the last turn (the reference)
  act(() => void fireEvent.keyDown(window, { key: "[" }));
  expect(useBoard.getState().subs.main.selection?.turn).toBe(3);
  act(() => void fireEvent.keyDown(window, { key: "[" }));
  expect(useBoard.getState().subs.main.selection?.turn).toBe(2);
  act(() => void fireEvent.keyDown(window, { key: "]" }));
  act(() => void fireEvent.keyDown(window, { key: "]" }));
  expect(useBoard.getState().subs.main.selection?.turn).toBe(3);
  expect(sent.filter((f) => (f as { type: string }).type === "select")).toEqual(
    [3, 2, 3, 3].map((turn) => ({
      type: "select",
      sub: "main",
      turn,
      src: "turns",
    })),
  );
});

test("a turn the session does not have says so", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  render(<Shell />);
  act(() => setSub("main", { selection: { turn: 12, origin: "c2" } }));
  expect(screen.getByTestId("strip").textContent).toContain(
    "turn 12 is not in this session",
  );
});

test("an unknown view shows an empty frame that says so", () => {
  useUi.setState({ tree: { view: "nope" }, focused: "" });
  render(<Shell />);
  expect(document.querySelector(".pane-name")?.textContent).toBe(
    "unknown pane: nope",
  );
});

test("a view named like an Object property is an unknown pane, not a blank board (issue 33)", () => {
  for (const view of ["constructor", "toString", "__proto__"]) {
    useUi.setState({ tree: { view }, focused: "" });
    const { unmount } = render(<Shell />);
    expect(document.querySelector(".pane-name")?.textContent).toBe(
      `unknown pane: ${view}`,
    );
    unmount();
  }
});

test("b bookmarks the selected entry with a label, B lands on the next one", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  const sent: { type: string }[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f as { type: string }),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  expect(sent.map((f) => f.type)).toContain("marks_get");
  // the server's answer: no bookmarks yet
  act(() => t.push({ type: "marks", sub: "main", turns: [], marks: [] }));
  // the sed command (line 42) selected, then turn 1 with no entry
  act(() =>
    setSub("main", { selection: { turn: 3, seq: 42, origin: "here" } }),
  );
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  // "bookmarked" is said when the server has answered with the bookmarks, not as the
  // frame is sent (the review of 2026-12-23)
  const strip = () => screen.getByTestId("strip").textContent;
  expect(strip()).not.toContain("bookmarked");
  const sed = {
    turn: 3,
    line: 42,
    label: "$ sed -i '' 's/hello/hi/' hello.py",
  };
  act(() => t.push({ type: "marks", sub: "main", turns: [3], marks: [sed] }));
  expect(strip()).toContain("bookmarked: turn 3");
  act(() => setSub("main", { selection: { turn: 1, origin: "here" } }));
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  expect(strip()).not.toContain("bookmarked: turn 1");
  expect(useBoard.getState().subs.main.marks).toEqual([1, 3]);
  expect(sent.filter((f) => f.type === "marks_set").pop()).toEqual({
    type: "marks_set",
    sub: "main",
    session: "mixed",
    req: expect.any(String),
    turns: [1, 3],
    marks: [
      { turn: 1, line: null, label: "" },
      { turn: 3, line: 42, label: "$ sed -i '' 's/hello/hi/' hello.py" },
    ],
  });
  act(() =>
    t.push({
      type: "marks",
      sub: "main",
      turns: [1, 3],
      marks: [{ turn: 1, line: null, label: "" }, sed],
    }),
  );
  expect(strip()).toContain("bookmarked: turn 1");
  // with no connection: said so, and the star is there all the same
  act(() => t.close());
  act(() => setSub("main", { selection: { turn: 2, origin: "here" } }));
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  expect(useBoard.getState().subs.main.marks).toEqual([1, 2, 3]);
  expect(strip()).toContain("bookmarked: turn 2 · not saved yet: disconnected");
  // removed again, and connected again, for what follows
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  expect(strip()).toContain(
    "bookmark removed: turn 2 · not saved yet: disconnected",
  );
  act(() => useBoard.setState({ connection: "open" }));
  act(() => setSub("main", { selection: { turn: 1, origin: "here" } }));
  // B after turn 1: the sed command's bookmark, with its line
  act(() => void fireEvent.keyDown(window, { key: "B", shiftKey: true }));
  expect(useBoard.getState().subs.main.selection).toMatchObject({
    turn: 3,
    seq: 42,
    src: "marks",
  });
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  expect(useBoard.getState().subs.main.marks).toEqual([1]);
});

test("b with no answer from the server says not saved after the wait; two quick b presses each get their notice", () => {
  // the server answers nothing when its write fails: b was silent, the star drawn all
  // the same; and a second b ended the first one's wait, whose notice was never said
  vi.useFakeTimers();
  try {
    const t = new FakeTransport(frames as ServerFrame[]);
    attach(t);
    t.connect();
    const sent: { type: string }[] = [];
    render(
      <BoardContext.Provider
        value={{
          send: (f) => void sent.push(f as { type: string }),
          copy: () => {},
          history: async () => [],
        }}
      >
        <Shell />
      </BoardContext.Provider>,
    );
    act(() => t.push({ type: "marks", sub: "main", turns: [], marks: [] }));
    const said: string[] = [];
    const off = useNotice.subscribe((n) => void (n && said.push(n.text)));
    const b = (turn: number) => {
      act(() => setSub("main", { selection: { turn, origin: "here" } }));
      act(() => void fireEvent.keyDown(window, { key: "b" }));
    };
    const mark = (turn: number) => ({ turn, line: null, label: "" });
    const answer = (...turns: number[]) =>
      act(() =>
        t.push({ type: "marks", sub: "main", turns, marks: turns.map(mark) }),
      );
    b(3);
    act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS - 1));
    expect(said).toEqual([]);
    act(() => void vi.advanceTimersByTime(1));
    expect(said).toEqual(["bookmarked: turn 3 · not saved: no answer"]);
    // a late answer is not said twice, and nothing more comes of the wait
    answer(3);
    act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS));
    expect(said.length).toBe(1);
    // two presses before either answer: each has its own wait and its own notice
    said.length = 0;
    b(1);
    b(2);
    expect(said).toEqual([]);
    answer(1, 3);
    expect(said).toEqual(["bookmarked: turn 1"]);
    answer(1, 2, 3);
    expect(said).toEqual(["bookmarked: turn 1", "bookmarked: turn 2"]);
    // one answered, one not
    said.length = 0;
    b(1);
    b(2);
    answer(2, 3);
    act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS));
    expect(said).toEqual([
      "bookmark removed: turn 1",
      "bookmark removed: turn 2 · not saved: no answer",
    ]);
    off();
  } finally {
    vi.useRealTimers();
  }
});

test("b the server answers with an error for its req says not saved and why, at once; an answer with its req says bookmarked", () => {
  // the bookmarks carry a `req`: the error for a write the server refused comes back
  // with it, where b waited and said "no answer"
  vi.useFakeTimers();
  try {
    const t = new FakeTransport(frames as ServerFrame[]);
    attach(t);
    t.connect();
    const sent: { type: string; req?: string }[] = [];
    render(
      <BoardContext.Provider
        value={{
          send: (f) => void sent.push(f as { type: string }),
          copy: () => {},
          history: async () => [],
        }}
      >
        <Shell />
      </BoardContext.Provider>,
    );
    act(() => t.push({ type: "marks", sub: "main", turns: [], marks: [] }));
    const said: string[] = [];
    const off = useNotice.subscribe((n) => void (n && said.push(n.text)));
    const b = (turn: number) => {
      act(() => setSub("main", { selection: { turn, origin: "here" } }));
      act(() => void fireEvent.keyDown(window, { key: "b" }));
      return sent.filter((f) => f.type === "marks_set").pop()!.req!;
    };
    const mark = (turn: number) => ({ turn, line: null, label: "" });
    const refuse = (req: string) =>
      act(() =>
        t.push({
          type: "error",
          code: "write_failed",
          message: "the bookmarks could not be saved (see the debug log)",
          sub: "main",
          req,
        }),
      );
    const first = b(3);
    expect(first).toBeTruthy();
    // an error for another request is not this press's
    act(() =>
      t.push({ type: "error", code: "no_such_file", message: "x", req: "d1" }),
    );
    expect(said).toEqual([]);
    refuse(first);
    const failed =
      "bookmarked: turn 3 · not saved: the bookmarks could not be saved (see the debug log)";
    expect(said).toEqual([failed]);
    // said once: the wait for an answer ended with it
    act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS + 1));
    expect(said).toEqual([failed]);
    // two presses: the first refused, the second answered; each gets its own notice
    said.length = 0;
    const one = b(1);
    const two = b(2);
    expect(new Set([first, one, two]).size).toBe(3);
    refuse(one);
    expect(said).toEqual([
      "bookmarked: turn 1 · not saved: the bookmarks could not be saved (see the debug log)",
    ]);
    // the answer with the press's req says it, in whatever form the server holds the
    // list (here without the turn the first press could not save)
    act(() =>
      t.push({
        type: "marks",
        sub: "main",
        turns: [2, 3],
        marks: [mark(2), mark(3)],
        req: two,
      }),
    );
    expect(said.length).toBe(2);
    expect(said[1]).toBe("bookmarked: turn 2");
    act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS + 1));
    expect(said.length).toBe(2);
    off();
  } finally {
    vi.useRealTimers();
  }
});

test("after a session switch, b waits for that session's bookmarks (review PAN-27)", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  const sent: ClientFrame[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  const marks = (turn: number) => ({
    type: "marks" as const,
    sub: "main",
    turns: [turn],
    marks: [{ turn, line: null, label: "" }],
  });
  act(() => t.push(marks(2)));
  const first = frames.find((f) => f.type === "session") as {
    session: Record<string, unknown>;
  };
  // the board follows another session; its bookmarks are not here yet
  act(() =>
    t.push({
      ...first,
      session: { ...first.session, id: "other" },
      switched: true,
    } as unknown as ServerFrame),
  );
  expect(useBoard.getState().subs.main.marks).toEqual([]);
  act(() => setSub("main", { selection: { turn: 1, origin: "here" } }));
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  expect(sent.filter((f) => f.type === "marks_set")).toEqual([]);
  expect(screen.getByTestId("strip").textContent).toContain(
    "bookmarks are still loading",
  );
  // they arrive: b adds to them, for that session, never with the old session's turn 2
  act(() => t.push(marks(3)));
  act(() => setSub("main", { selection: { turn: 1, origin: "here" } }));
  act(() => void fireEvent.keyDown(window, { key: "b" }));
  expect(sent.filter((f) => f.type === "marks_set").pop()).toMatchObject({
    session: "other",
    turns: [1, 3],
  });
});

test("the saved layout is asked for once connected, and never overwritten before", () => {
  vi.useFakeTimers();
  try {
    const sent: { type: string; tree?: unknown }[] = [];
    render(
      <BoardContext.Provider
        value={{
          send: (f) => void sent.push(f as { type: string }),
          copy: () => {},
          history: async () => [],
        }}
      >
        <Shell />
      </BoardContext.Provider>,
    );
    act(() => void vi.advanceTimersByTime(2000));
    expect(
      sent.map((f) => f.type).filter((t) => t.startsWith("layout")),
    ).toEqual([]); // not connected: nothing sent, nothing saved
    act(() => useBoard.setState({ connection: "open" }));
    expect(
      sent.map((f) => f.type).filter((t) => t.startsWith("layout")),
    ).toEqual(["layout_get"]);
    act(() => void vi.advanceTimersByTime(2000));
    expect(
      sent.map((f) => f.type).filter((t) => t.startsWith("layout")),
    ).toEqual(["layout_get"]); // still not read: no save
    const saved = {
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "cost" },
    };
    act(() => useBoard.setState({ layout: { name: "last", tree: saved } }));
    expect(frameViews()).toEqual(["commands", "cost"]);
    act(() => useUi.setState({ focused: "l2" }));
    act(() => void vi.advanceTimersByTime(600));
    // what is saved is what was read, each leaf now with its id
    expect(sent.filter((f) => f.type === "layout_put").pop()?.tree).toEqual({
      ...saved,
      first: { view: "commands", id: "l1" },
      second: { view: "cost", id: "l2" },
    });
    // the server's echo of a save does not move the focus back
    act(() => useBoard.setState({ layout: { name: "last", tree: saved } }));
    expect(useUi.getState().focused).toBe("l2");
  } finally {
    vi.useRealTimers();
  }
});

test("a reconnect waits for the saved layout; the old one is not applied again (BRD-13)", () => {
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  const saved = {
    split: "right",
    size: 0.5,
    first: { view: "commands" },
    second: { view: "cost" },
  };
  act(() => useBoard.setState({ connection: "open" }));
  act(() => useBoard.setState({ layout: { name: "last", tree: saved } }));
  act(() => useUi.setState({ focused: "l2" }));
  // the connection drops and comes back: the focus stays until the answer
  act(() => useBoard.setState({ connection: "closed" }));
  act(() => useBoard.setState({ connection: "open" }));
  expect(useUi.getState().focused).toBe("l2");
  expect(useBoard.getState().layout).toBeNull();
  // the answer, changed meanwhile in another window, is the one shown
  const changed = { ...saved, second: { view: "turns" } };
  act(() => useBoard.setState({ layout: { name: "last", tree: changed } }));
  expect(frameViews()).toEqual(["commands", "turns"]);
});

/** A board of two panes (commands `l1`, cost `l2`: the ids a layout saved without them
 * gets, the same each time it is read) whose connection dropped and came back. Returns a function that
 * gives the board the server's `last` for the new connection and says where the focus
 * and the zoom are then. */
function reconnected(ui: { focused: string; zoomed: string | null }) {
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  const saved = {
    split: "right",
    size: 0.5,
    first: { view: "commands" },
    second: { view: "cost" },
  };
  act(() => useBoard.setState({ connection: "open" }));
  act(() => useBoard.setState({ layout: { name: "last", tree: saved } }));
  act(() => useUi.setState(ui));
  act(() => useBoard.setState({ connection: "closed" }));
  act(() => useBoard.setState({ connection: "open" }));
  return (tree: unknown = saved) => {
    act(() => useBoard.setState({ layout: { name: "last", tree } }));
    return [useUi.getState().focused, useUi.getState().zoomed];
  };
}

test("after a reconnect the focus stays on the pane the user was in, and its zoom with it", () => {
  expect(reconnected({ focused: "l2", zoomed: null })()).toEqual(["l2", null]);
  cleanup();
  resetUi();
  resetBoard();
  expect(reconnected({ focused: "l2", zoomed: "l2" })()).toEqual(["l2", "l2"]);
  cleanup();
  resetUi();
  resetBoard();
  // the layout came back changed in another window: the pane is elsewhere in it, and
  // still the one with the focus and the zoom
  const moved = {
    split: "down",
    size: 0.5,
    first: { view: "cost", id: "l2" },
    second: { view: "commands", id: "l1" },
  };
  expect(reconnected({ focused: "l2", zoomed: "l2" })(moved)).toEqual([
    "l2",
    "l2",
  ]);
});

test("after a reconnect a pane that is gone gives the focus to the first, and no zoom stays on a pane without it", () => {
  // the layout that came back (changed in another window) has no pane `l2`
  const answer = reconnected({ focused: "l2", zoomed: "l2" });
  expect(answer({ view: "turns" })).toEqual(["l1", null]);
});

/** The board at startup as the app starts it: waiting for the saved layout. */
function waitingBoard() {
  register(quiet("commands", { w: 0, h: 0 }));
  register(quiet("cost", { w: 0, h: 0 }));
  for (const l of leaves(PRESETS.default)) register(quiet(l.leaf.view));
  useUi.setState({ layoutWait: true });
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  act(() => useBoard.setState({ connection: "open" }));
}

test("at startup no pane draws before the saved layout; then the saved one first (owner, 8b)", () => {
  waitingBoard();
  expect(frameViews()).toEqual([]); // no default pane drawn, none subscribed
  expect(screen.getByTestId("strip")).toBeTruthy();
  const saved = {
    split: "right",
    size: 0.5,
    first: { view: "commands" },
    second: { view: "cost" },
  };
  act(() => useBoard.setState({ layout: { name: "last", tree: saved } }));
  expect(frameViews()).toEqual(["commands", "cost"]);
});

test("at startup the server's no saved layout draws the default at once (owner, 8b)", () => {
  waitingBoard();
  act(() => useBoard.setState({ layout: { name: "last", tree: null } }));
  expect(frameViews()).toEqual(leaves(PRESETS.default).map((l) => l.leaf.view));
});

test("at startup with no answer the default draws after a while (owner, 8b)", () => {
  vi.useFakeTimers();
  try {
    waitingBoard();
    act(() => void vi.advanceTimersByTime(LAYOUT_WAIT_MS - 1));
    expect(frameViews()).toEqual([]);
    act(() => void vi.advanceTimersByTime(1));
    expect(frameViews()).toEqual(
      leaves(PRESETS.default).map((l) => l.leaf.view),
    );
  } finally {
    vi.useRealTimers();
  }
});

test("End makes the focused pane follow again", () => {
  register(quiet("commands"));
  render(<Shell />);
  const leaf = document.querySelector('.leaf[data-path="ff"]')!;
  const got: string[] = [];
  leaf.addEventListener("ccboard-key", (e) =>
    got.push(String((e as CustomEvent).detail)),
  );
  act(() => useUi.setState({ focused: "l1" }));
  act(() => void fireEvent.keyDown(window, { key: "End" }));
  expect(got).toEqual(["catch_up"]);
});

test("#sessions in the address opens the sessions screen (the tray's menu)", () => {
  render(<Shell />);
  act(() => {
    window.location.hash = "sessions";
    window.dispatchEvent(new HashChangeEvent("hashchange"));
  });
  expect(useUi.getState().screen).toBe("sessions");
  expect(window.location.hash).toBe("");
});

test("notices: zoom and copy say what happened, then go after 3 s", async () => {
  vi.useFakeTimers();
  // "copied" is said once the clipboard took the text (issue 39); jsdom has none
  Object.defineProperty(navigator, "clipboard", {
    value: { writeText: () => Promise.resolve() },
    configurable: true,
  });
  try {
    register({
      ...quiet("commands"),
      Tile: (p: PaneProps) => (
        <button type="button" data-testid="cp" onClick={() => p.copy("a\nb")}>
          copy
        </button>
      ),
    });
    render(<Shell />);
    act(() => void fireEvent.keyDown(window, { key: "z" }));
    expect(screen.getByTestId("strip").textContent).toContain(
      "zoomed · z shows every pane",
    );
    act(() => void fireEvent.keyDown(window, { key: "z" }));
    expect(screen.getByTestId("strip").textContent).toContain("every pane");
    await act(async () => void fireEvent.click(screen.getByTestId("cp")));
    expect(screen.getByTestId("strip").textContent).toContain("copied 2 lines");
    act(() => void vi.advanceTimersByTime(3001));
    expect(screen.getByTestId("strip").textContent).not.toContain("copied");
  } finally {
    delete (navigator as { clipboard?: unknown }).clipboard;
    vi.useRealTimers();
  }
});

test("a click on a tile never zooms; a double-click on its title row does", () => {
  register(quiet("commands"));
  render(<Shell />);
  act(() => void fireEvent.click(screen.getByTestId("commands-tile")));
  expect(useUi.getState().zoomed).toBeNull();
  act(
    () =>
      void fireEvent.doubleClick(
        document.querySelector('[data-view="commands"] .pane-title')!,
      ),
  );
  expect(useUi.getState().zoomed).toBe(leaves(useUi.getState().tree)[0].id);
});

test("a second window reads and saves its own layout, last:w2 (note 10)", () => {
  vi.useFakeTimers();
  window.history.replaceState(null, "", "/?window=w2");
  try {
    const sent: { type: string; name?: string; tree?: unknown }[] = [];
    render(
      <BoardContext.Provider
        value={{
          send: (f) => void sent.push(f as { type: string }),
          copy: () => {},
          history: async () => [],
        }}
      >
        <Shell />
      </BoardContext.Provider>,
    );
    act(() => useBoard.setState({ connection: "open" }));
    expect(sent.find((f) => f.type === "layout_get")?.name).toBe("last:w2");
    const saved = {
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "cost" },
    };
    // the main window's layout is not this one's
    act(() => useBoard.setState({ layout: { name: "last", tree: saved } }));
    expect(frameViews()).not.toEqual(["commands", "cost"]);
    act(() => useBoard.setState({ layout: { name: "last:w2", tree: saved } }));
    expect(frameViews()).toEqual(["commands", "cost"]);
    act(() => useUi.setState({ focused: "l2" }));
    act(() => void vi.advanceTimersByTime(600));
    expect(sent.filter((f) => f.type === "layout_put").pop()?.name).toBe(
      "last:w2",
    );
  } finally {
    vi.useRealTimers();
    window.history.replaceState(null, "", "/");
  }
});
