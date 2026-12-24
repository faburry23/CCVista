import { expect, test, vi } from "vitest";

import {
  ASK_MS,
  EVENTS_MAX,
  LimitError,
  connect,
  render,
  windowChannel,
} from "../src/index";
import { fakeBoard } from "./fake";

test("connect says hello, resolves on init, answers pings", async () => {
  const board = fakeBoard();
  const waiting = connect(board.channel);
  expect(board.sent).toEqual([{ ccvista: 1, type: "hello" }]);
  board.init();
  const pane = await waiting;
  expect(pane.id).toBe("letter-count");
  expect(pane.props.mode).toBe("full");
  expect(pane.slices.turns).toEqual({ entries: [{ turn: 1 }] });
  expect(pane.status?.state).toBe("working");
  board.say({ type: "ping" });
  expect(board.sent.at(-1)).toEqual({ ccvista: 1, type: "pong" });
});

test("props, slices, events and status reach their callbacks; messages of others do not", async () => {
  const board = fakeBoard();
  const waiting = connect(board.channel);
  board.init();
  const pane = await waiting;
  const seen: string[] = [];
  pane.onProps((p) => seen.push(`props ${p.mode}`));
  pane.onSlice<{ entries: unknown[] }>("turns", (t) => seen.push(`turns ${t?.entries.length}`));
  pane.onEvents((e) => seen.push(`events ${e.length}`));
  const off = pane.onStatus((s) => seen.push(`status ${s?.state}`));
  expect(pane.props.size).toEqual({ w: 600, h: 400 }); // 9.8: the pane's size
  board.say({ type: "props", props: { ...pane.props, mode: "tile" } });
  board.say({ type: "slice", name: "turns", value: { entries: [1, 2] } });
  board.say({ type: "slice", name: "cost", value: {} });
  board.say({ type: "events", events: [{ kind: "UserPrompt", turn: 2, seq: 9 }] });
  board.say({ type: "status", status: { state: "your_turn", doing: "" } });
  off();
  board.say({ type: "status", status: { state: "working", doing: "" } });
  board.say({ type: "props" }); // no props: ignored
  expect(seen).toEqual([
    "props tile",
    "turns 2",
    "events 1",
    "status your_turn",
  ]);
  expect(pane.events.length).toBe(1);
  expect(pane.slices.cost).toEqual({});
});

test("calls: select and found are sent; copy, history, query and settings wait for the reply", async () => {
  const board = fakeBoard();
  const waiting = connect(board.channel);
  board.init();
  const pane = await waiting;
  pane.select({ turn: 3 });
  pane.found({ index: -1, total: 4 });
  pane.found(null);
  expect(board.sent.slice(1)).toEqual([
    { ccvista: 1, type: "select", sel: { turn: 3 } },
    { ccvista: 1, type: "found", found: { index: -1, total: 4 } },
    { ccvista: 1, type: "found", found: null },
  ]);
  // copy waits for the board's answer: taken, or refused with the board's reason
  const copied = pane.copy("hi");
  const c = board.sent.at(-1)!;
  expect(c.req).toEqual(expect.any(Number));
  expect(c).toEqual({ ccvista: 1, type: "copy", text: "hi", req: c.req });
  board.say({ type: "reply", req: c.req, value: true });
  expect(await copied).toBeUndefined();
  const tooLong = pane.copy("x");
  board.say({
    type: "reply",
    req: board.sent.at(-1)!.req,
    error: "copy takes 1,048,576 characters at most",
  });
  await expect(tooLong).rejects.toThrow("copy takes 1,048,576 characters at most");
  // a refusal for one of the board's limits is a LimitError that names the limit
  const flood = pane.copy("y");
  board.say({
    type: "reply",
    req: board.sent.at(-1)!.req,
    error: "too many copy in one second (3 at most)",
    limit: "copy",
  });
  const refusal = await flood.catch((e: unknown) => e);
  expect(refusal).toBeInstanceOf(LimitError);
  expect(refusal).toMatchObject({
    name: "LimitError",
    limit: "copy",
    message: "too many copy in one second (3 at most)",
  });
  // any other error is a plain Error
  const other = pane.copy("z");
  board.say({ type: "reply", req: board.sent.at(-1)!.req, error: "copy needs a text" });
  expect(await other.catch((e: unknown) => e)).not.toBeInstanceOf(LimitError);
  const rows = pane.query("SELECT 1", [], 5);
  const q = board.sent.at(-1)!;
  expect(q).toMatchObject({ type: "query", sql: "SELECT 1", limit: 5 });
  board.say({ type: "reply", req: q.req, value: { columns: ["1"], rows: [[1]] } });
  expect(await rows).toEqual({ columns: ["1"], rows: [[1]] });
  const refused = pane.query("SELECT 2");
  board.say({ type: "reply", req: board.sent.at(-1)!.req, error: "no permission" });
  await expect(refused).rejects.toThrow("no permission");
  const saved = pane.settings.set("color", "red");
  board.say({ type: "reply", req: board.sent.at(-1)!.req, value: true });
  await saved;
  expect(board.sent.at(-1)).toMatchObject({ type: "settings.set", key: "color", value: "red" });
  const color = pane.settings.get<string>("color");
  board.say({ type: "reply", req: board.sent.at(-1)!.req, value: "red" });
  expect(await color).toBe("red");
});

test("render draws the view for the mode, again after a change, once per burst", async () => {
  // issue 39 (the SDK review, C6): the redraw was queued as a microtask. In a browser
  // each message is its own task and microtasks run between tasks, so every message
  // of a burst drew; this test passed because the fake sent all five within one task
  vi.useFakeTimers();
  try {
    const board = fakeBoard();
    const waiting = connect(board.channel);
    board.init();
    const pane = await waiting;
    const root = document.createElement("div");
    let draws = 0;
    const stop = render(
      pane,
      {
        tile: (el) => void (el.textContent = `tile ${++draws}`),
        full: (el) => void (el.textContent = `full ${++draws}`),
      },
      root,
    );
    expect(root.textContent).toBe("full 1");
    // one message per task, as the browser delivers them: the microtasks run after each
    const message = async (m: Record<string, unknown>) => {
      board.say(m);
      await Promise.resolve();
      await Promise.resolve();
    };
    for (let i = 0; i < 5; i++)
      await message({ type: "events", events: [{ kind: "x", turn: 1, seq: i }] });
    expect(draws).toBe(1); // none yet: the draw waits for the burst to end
    await vi.advanceTimersByTimeAsync(0);
    expect(root.textContent).toBe("full 2");
    await message({ type: "props", props: { ...pane.props, mode: "tile" } });
    await vi.advanceTimersByTimeAsync(0);
    expect(root.textContent).toBe("tile 3");
    // redraw() is drawn with the burst too
    stop.redraw();
    stop.redraw();
    await vi.advanceTimersByTimeAsync(0);
    expect(draws).toBe(4);
    // stop() with a draw queued: it is not drawn, and no timer is left
    await message({ type: "events", events: [] });
    stop();
    expect(vi.getTimerCount()).toBe(0);
    await vi.advanceTimersByTimeAsync(0);
    await message({ type: "events", events: [] });
    await vi.advanceTimersByTimeAsync(0);
    expect(draws).toBe(4);
  } finally {
    vi.useRealTimers();
  }
});

test("a pane keeps the newest EVENTS_MAX events, as the board does (PAN-16)", async () => {
  const board = fakeBoard();
  const waiting = connect(board.channel);
  board.init();
  const pane = await waiting;
  const batch = (from: number) =>
    Array.from({ length: 1000 }, (_, i) => ({ kind: "Notice", turn: 1, seq: from + i }));
  for (let k = 0; k < 7; k++) board.say({ type: "events", events: batch(k * 1000) });
  expect(pane.events.length).toBe(EVENTS_MAX);
  expect(pane.events[0].seq).toBe(2000);
  expect(pane.events.at(-1)?.seq).toBe(6999);
});

test("the page's channel hears the board only, not another frame or window (PAN-25)", () => {
  const parent = {} as Window;
  const page = new EventTarget() as EventTarget & { parent: Window };
  page.parent = parent;
  const heard: unknown[] = [];
  const off = windowChannel(page as unknown as Window).listen((m) => heard.push(m));
  const from = (source: unknown, data: unknown) =>
    page.dispatchEvent(new MessageEvent("message", { data, source: source as Window }));
  from({} as Window, { ccvista: 1, type: "ping" }); // another frame
  from(null, { ccvista: 1, type: "ping" }); // the page itself
  from(parent, { ccvista: 1, type: "ping" }); // the board
  off();
  from(parent, { ccvista: 1, type: "ping" }); // after off: nothing
  expect(heard).toEqual([{ ccvista: 1, type: "ping" }]);
});

test("a call the board never answers is rejected after 30 s, or after the time connect was given (issue 39)", async () => {
  // `ask` had no timeout: a message the bridge left unanswered, or a query sent while
  // the board was disconnected, was a promise that never settled
  vi.useFakeTimers();
  try {
    expect(ASK_MS).toBe(30_000);
    const board = fakeBoard();
    const waiting = connect(board.channel);
    board.init();
    const pane = await waiting;
    const said: string[] = [];
    const hear = (name: string, p: Promise<unknown>) =>
      void p.then(
        () => said.push(`${name} answered`),
        (e: Error) => said.push(`${name}: ${e.message}`),
      );
    hear("history", pane.history(2));
    const req = board.sent.at(-1)!.req;
    await vi.advanceTimersByTimeAsync(10_000);
    hear("query", pane.query("SELECT 1"));
    const answered = board.sent.at(-1)!.req;
    await vi.advanceTimersByTimeAsync(19_999);
    expect(said).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(said).toEqual(["history: no answer from the board after 30 s"]);
    // an answer in time settles it and leaves no timer; one after the time is ignored
    board.say({ type: "reply", req: answered, value: { columns: [], rows: [] } });
    board.say({ type: "reply", req, value: [] });
    await vi.advanceTimersByTimeAsync(0);
    expect(said).toEqual([
      "history: no answer from the board after 30 s",
      "query answered",
    ]);
    expect(vi.getTimerCount()).toBe(0);
    // the time is connect's to give
    const other = fakeBoard();
    const second = connect(other.channel, { timeout: 50 });
    other.init();
    hear("settings", (await second).settings.all());
    await vi.advanceTimersByTimeAsync(49);
    expect(said.length).toBe(2);
    await vi.advanceTimersByTimeAsync(1);
    expect(said.at(-1)).toBe("settings: no answer from the board after 0.05 s");
  } finally {
    vi.useRealTimers();
  }
});

test("connect outside the board is rejected at once, with what to do (issue 39)", async () => {
  // the SDK review, B1: opened by itself (a file, a tab) the page is its own parent: it
  // posted `hello` to itself and waited for ever, saying nothing
  const said: string[] = [];
  void connect().then(
    () => said.push("connected"),
    (e: Error) => said.push(e.message),
  );
  await Promise.resolve();
  await Promise.resolve();
  expect(said).toEqual([
    "this page is not inside the CCVista board: open the pane through `ccvista panes dev <its folder>`",
  ]);
  // in a frame, the page's channel is the board's
  const framed = { parent: {}, addEventListener() {}, removeEventListener() {} };
  expect(windowChannel(framed as unknown as Window).outside).toBe(false);
  expect(windowChannel().outside).toBe(true);
});

test("two connects in one page do not share request numbers: a reply settles one call (issue 39)", async () => {
  // the SDK review, B9: each `connect()` numbered its requests from 1 and both heard
  // every reply, so the answer to one pane's first call settled the other's too
  const board = fakeBoard();
  const first = connect(board.channel);
  const second = connect(board.channel);
  board.init();
  const [a, b] = await Promise.all([first, second]);
  const said: string[] = [];
  void a.history(1).then((events) => said.push(`a: ${events.length} events`));
  const reqA = board.sent.at(-1)!.req;
  void b.query("SELECT 1").then((rows) => said.push(`b: ${rows.columns.join()}`));
  const reqB = board.sent.at(-1)!.req;
  expect(reqB).not.toBe(reqA);
  board.say({ type: "reply", req: reqA, value: [] });
  await Promise.resolve();
  expect(said).toEqual(["a: 0 events"]);
  board.say({ type: "reply", req: reqB, value: { columns: ["1"], rows: [[1]] } });
  await Promise.resolve();
  expect(said).toEqual(["a: 0 events", "b: 1"]);
});
