// Following details (additions.md 4): a filter keeps its pane paused, f skips it; entries
// that arrive while the window is in the background get the divider; the strip counts
// paused panes and a click there follows them all.
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import frames from "../../tests/fixtures/frames/mixed.json";
import "./panes";
import { BoardContext } from "./shell/context";
import { Shell, paneAction } from "./shell/Shell";
import type { ClientFrame, ServerFrame } from "./store/types";
import { useUi } from "./store/ui";
import { reset } from "./test/board";
import { attach } from "./transport/connect";
import { FakeTransport } from "./transport/fake";

afterEach(() => {
  vi.useRealTimers();
  reset();
  window.history.replaceState(null, "", "/");
});

function commands() {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "commands" }, focused: "" });
  render(<Shell sizes={{ "": { w: 900, h: 600 } }} />);
  return t;
}
const late = (id: string, seq: number): ServerFrame => ({
  type: "state",
  sub: "main",
  slice: "calls",
  delta: {
    op: "upsert",
    key: id,
    value: {
      id,
      turn: 3,
      seq,
      name: "Bash",
      summary: "$ make",
      command: "make",
      status: "running",
      output_head: [],
      output_tail: [],
      output_lines: 0,
      output_bytes: 0,
      sidechain: false,
    },
  },
});

test("a filter keeps the pane paused past the countdown; f leaves it; Escape clears it", () => {
  vi.useFakeTimers();
  commands();
  act(() => paneAction("filter", ""));
  fireEvent.change(screen.getByLabelText("filter"), {
    target: { value: "pytest" },
  });
  expect(screen.getByText("⏸ paused · filter active, Esc")).toBeTruthy();
  act(() => void vi.advanceTimersByTime(30_000));
  expect(screen.getByText("⏸ paused · filter active, Esc")).toBeTruthy();
  act(() => paneAction("catch_up", ""));
  expect(screen.getByText("⏸ paused · filter active, Esc")).toBeTruthy();
  fireEvent.keyDown(screen.getByLabelText("filter"), { key: "Escape" });
  expect(screen.queryByText(/paused/)).toBeNull();
});

test("the strip says the board is paused, with no count; a click there catches up (note 38)", () => {
  commands();
  fireEvent.click(document.querySelector('[data-call="toolu_grep"]')!);
  const strip = screen.getByTestId("strip");
  expect(strip.textContent).toContain(
    "⏸ paused · catching up in 20 s · f to catch up",
  );
  expect(strip.textContent).not.toContain("pane");
  act(() => void fireEvent.click(strip.querySelector(".strip-paused")!));
  expect(strip.textContent).not.toContain("paused");
});

type Snap = Record<string, unknown> & {
  entries: Record<string, unknown>[];
  turns: Record<string, Record<string, unknown>>;
  runs: Record<string, unknown>[];
};
/** A copy of the recorded snapshot of `slice`. */
const recorded = (slice: string): Snap =>
  JSON.parse(
    JSON.stringify(
      (frames as { type: string; slice?: string; snapshot?: unknown }[]).find(
        (f) => f.type === "state" && f.slice === slice && f.snapshot,
      )!.snapshot,
    ),
  );
const webEntry = (seq: number) => ({
  call_id: `w${seq}`,
  tool: "WebFetch",
  turn: 3,
  seq,
  target: `https://example.org/${seq}`,
  host: "example.org",
  status: "ok",
  duration_ms: 100,
  code: 200,
  bytes: 10,
  hits: [],
});
const oneMoreTurn = (slice: string) => () => {
  const s = recorded(slice);
  s.turns["9"] = { ...s.turns["1"], turn: 9 };
  return s;
};

/** Each list pane with the divider: its slice, as recorded (or `before`), then with one
 * entry more. */
const GROWS: Record<
  string,
  { slice: string; before?: unknown; after: () => unknown }
> = {
  errors: {
    slice: "errors",
    after: () => {
      const s = recorded("errors");
      s.entries.push({ ...s.entries[0], id: 99, seq: 999 });
      return s;
    },
  },
  turns: { slice: "turns", after: oneMoreTurn("turns") },
  timeline: { slice: "timing", after: oneMoreTurn("timing") },
  recap: { slice: "turns", after: oneMoreTurn("turns") },
  tests: {
    slice: "tests",
    after: () => {
      const s = recorded("tests");
      s.runs.push({ ...s.runs[0], call_id: "toolu_new", seq: 999 });
      return s;
    },
  },
  web: {
    slice: "web",
    before: { entries: [webEntry(900)] },
    after: () => ({ entries: [webEntry(900), webEntry(901)] }),
  },
};

for (const [view, grow] of Object.entries(GROWS)) {
  test(`${view}: back in front, the divider stays while its row is on screen (BRD-11)`, () => {
    const t = new FakeTransport(frames as ServerFrame[]);
    attach(t);
    t.connect();
    useUi.setState({ tree: { view }, focused: "" });
    render(<Shell sizes={{ "": { w: 900, h: 600 } }} />);
    const push = (snapshot: unknown) =>
      act(() =>
        t.push({
          type: "state",
          sub: "main",
          slice: grow.slice,
          snapshot,
        } as ServerFrame),
      );
    if (grow.before) push(grow.before);
    act(() => useUi.setState({ windowVisible: false }));
    push(grow.after());
    expect(document.querySelector(".new-divider")).not.toBeNull();
    // following again (additions 4): it goes once its row has scrolled off the top, which
    // a test DOM never does; before, these six dropped it at once
    act(() => useUi.setState({ windowVisible: true }));
    expect(document.querySelector(".new-divider")).not.toBeNull();
  });
}

test("entries that arrive while the window is in the background go under the divider", () => {
  const t = commands();
  act(() => useUi.setState({ windowVisible: false }));
  act(() => t.push(late("late1", 900)));
  expect(document.querySelector(".new-divider")).toBeTruthy();
  act(() => useUi.setState({ windowVisible: true }));
  // back in front, the divider stays while its row is on screen (additions 4; BRD-11)
  expect(document.querySelector(".new-divider")).not.toBeNull();
});

test("a paused board does not catch up while the user scrolls down through what they read", () => {
  vi.useFakeTimers();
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
  const size = { w: 600, h: 500 };
  render(<Shell sizes={{ "": size, f: size, s: size }} />);
  const list = document.querySelector<HTMLElement>(
    '.leaf[data-path="f"] .vlist',
  )!;
  Object.defineProperty(list, "scrollHeight", { value: 5000 });
  Object.defineProperty(list, "clientHeight", { value: 400 });
  const scrollTo = (top: number) =>
    act(() => {
      fireEvent.wheel(list);
      list.scrollTop = top;
      fireEvent.scroll(list);
    });
  const paused = () => useUi.getState().follow.main?.paused;
  scrollTo(3000);
  scrollTo(1000); // up: the board pauses, 20 s to go
  expect(paused()).toBe(true);
  // reading on, downward, a wheel every 5 s, never reaching the bottom
  for (const top of [1100, 1200, 1300, 1400, 1500]) {
    act(() => void vi.advanceTimersByTime(5000));
    scrollTo(top);
  }
  // 25 s after the scroll up, 0 s after the last scroll: still paused, 20 s to go
  expect(useUi.getState().follow.main).toEqual({ paused: true, left: 20 });
  // left alone for the 20 s, it catches up by itself as before
  act(() => void vi.advanceTimersByTime(20_000));
  expect(paused()).toBe(false);
});

// Note 30: the app's window subscribes nothing until the hub's first list of running
// sessions and the settings have come, then once, by id; `any` only when nothing runs.
function appWindow() {
  window.history.replaceState(null, "", "/?follow=any&app=1");
  const t = new FakeTransport([]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "commands" }, focused: "" });
  const sent: ClientFrame[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": { w: 900, h: 600 } }} />
    </BoardContext.Provider>,
  );
  const subs = () => sent.filter((f) => f.type === "subscribe");
  return { t, sent, subs };
}
const liveList = (sessions: unknown[]): ServerFrame =>
  ({ type: "live", sessions }) as ServerFrame;
const settingsOf = (values: Record<string, unknown>): ServerFrame =>
  ({ type: "settings", values }) as ServerFrame;
const twoRunning = liveList([
  { id: "B", cwd: "/w/web", state: "working", started: 2_000 },
  { id: "A", cwd: "/w/api", state: "your_turn", started: 1_000 },
]);

test("the_app_window_subscribes_nothing_before_the_list_and_the_settings", () => {
  const { t, subs } = appWindow();
  expect(subs()).toEqual([]);
  act(() => t.push(twoRunning));
  expect(subs()).toEqual([]);
});

test("with no database the app's window still subscribes: the no_store answer counts as settings that came, empty", () => {
  const { t, sent, subs } = appWindow();
  act(() => t.push(twoRunning));
  expect(sent.some((f) => f.type === "settings_get")).toBe(true);
  expect(subs()).toEqual([]);
  // what the hub answers to settings_get (and layout_get) when it has no database
  act(() =>
    t.push({
      type: "error",
      code: "no_store",
      message: "the database could not be opened (see the debug log)",
    } as ServerFrame),
  );
  // nothing saved to go back to: the running session started last
  expect(subs()).toMatchObject([{ session: "B" }]);
  // once per connection: the answer to layout_get, the same error, asks nothing more
  act(() =>
    t.push({ type: "error", code: "no_store", message: "…" } as ServerFrame),
  );
  expect(subs()).toHaveLength(1);
});

test("another error is not the settings: the app's window goes on waiting for them", () => {
  const { t, subs } = appWindow();
  act(() => t.push(twoRunning));
  act(() =>
    t.push({ type: "error", code: "bad_frame", message: "…" } as ServerFrame),
  );
  expect(subs()).toEqual([]);
});

test("the_first_subscribe_is_by_id_when_a_session_runs", () => {
  const last = appWindow();
  act(() => last.t.push(twoRunning));
  act(() => last.t.push(settingsOf({ "follow.last": "A" })));
  expect(last.subs()).toEqual([
    {
      type: "subscribe",
      sub: "main",
      project: null,
      session: "A",
      history: "all",
    },
  ]);
  expect(last.sent).toContainEqual({
    type: "log",
    what: "first subscribe",
    data: { how: "last", id: "A" },
  });
  reset();
  const newest = appWindow();
  act(() => newest.t.push(settingsOf({})));
  act(() => newest.t.push(twoRunning));
  expect(newest.subs()).toEqual([
    {
      type: "subscribe",
      sub: "main",
      project: null,
      session: "B",
      history: "all",
    },
  ]);
  expect(newest.sent).toContainEqual({
    type: "log",
    what: "first subscribe",
    data: { how: "newest", id: "B" },
  });
});

test("the_first_subscribe_is_any_when_nothing_runs", () => {
  const { t, sent, subs } = appWindow();
  act(() => t.push(liveList([])));
  act(() => t.push(settingsOf({})));
  expect(subs()).toEqual([
    {
      type: "subscribe",
      sub: "main",
      project: null,
      any: true,
      history: "all",
    },
  ]);
  expect(sent).toContainEqual({
    type: "log",
    what: "first subscribe",
    data: { how: "any", id: null },
  });
});

test("a window opened on a session subscribes it first, once (note 10)", () => {
  useUi.setState({ startSession: "A" });
  const { t, sent, subs } = appWindow();
  act(() => t.push(settingsOf({ "follow.pin": "B" })));
  act(() => t.push(twoRunning));
  expect(subs()).toEqual([
    {
      type: "subscribe",
      sub: "main",
      project: null,
      session: "A",
      history: "all",
    },
  ]);
  expect(sent).toContainEqual({
    type: "log",
    what: "first subscribe",
    data: { how: "window", id: "A" },
  });
  expect(useUi.getState().startSession).toBeNull();
});

test("a window's first session that no longer runs gives way to the pin (note 10)", () => {
  useUi.setState({ startSession: "gone" });
  const { t, subs } = appWindow();
  act(() => t.push(settingsOf({ "follow.pin": "B" })));
  act(() => t.push(twoRunning));
  expect(subs()).toEqual([
    {
      type: "subscribe",
      sub: "main",
      project: null,
      session: "B",
      history: "all",
    },
  ]);
  expect(useUi.getState().startSession).toBeNull();
});
