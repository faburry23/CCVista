import { afterEach, expect, test } from "vitest";

import type { ClientFrame, ServerFrame } from "../store/types";
import { BACKOFF, WsTransport, takeToken } from "./ws";

// the token test changes the address and the session's storage
afterEach(() => {
  window.history.replaceState(null, "", "/");
  window.sessionStorage.clear();
});

/** A WebSocket stand-in the test drives by hand. */
class FakeSocket {
  static made: FakeSocket[] = [];
  readyState = 0;
  sent: string[] = [];
  onopen: (() => void) | null = null;
  onmessage: ((m: { data: string }) => void) | null = null;
  onclose: ((e: { code: number }) => void) | null = null;
  onerror: (() => void) | null = null;
  constructor(public url: string) {
    FakeSocket.made.push(this);
  }
  open() {
    this.readyState = 1;
    this.onopen?.();
  }
  send(text: string) {
    this.sent.push(text);
  }
  close(code = 1006) {
    this.readyState = 3;
    this.onclose?.({ code });
  }
}

function setup(
  subscribe: ClientFrame | null = {
    type: "subscribe",
    sub: "main",
    project: null,
    history: "all",
  },
  then: ClientFrame[] = [],
) {
  FakeSocket.made = [];
  const timers: { fn: () => void; ms: number }[] = [];
  const t = new WsTransport({
    url: "ws://127.0.0.1:1/ws",
    token: "tok",
    subscribe,
    then,
    socket: FakeSocket as unknown as typeof WebSocket,
    setTimer: (fn, ms) => timers.push({ fn, ms }),
    clearTimer: () => {},
  });
  return { t, timers };
}

test("hello and subscribe go first; frames come through", () => {
  const { t } = setup();
  const got: ServerFrame[] = [];
  t.onFrame((f) => got.push(f));
  t.connect();
  const ws = FakeSocket.made[0];
  ws.open();
  expect(ws.sent.map((s) => JSON.parse(s).type)).toEqual([
    "hello",
    "subscribe",
  ]);
  expect(JSON.parse(ws.sent[0])).toEqual({
    type: "hello",
    v: 1,
    token: "tok",
    client: "board",
  });
  ws.onmessage?.({ data: '{"type": "pong"}' });
  ws.onmessage?.({ data: "not json" });
  expect(got).toEqual([{ type: "pong" }]);
});

test("with no subscribe at open (the app's window, note 30): hello, then the other frames", () => {
  const { t } = setup(null, [{ type: "ping" }]);
  t.connect();
  const ws = FakeSocket.made[0];
  ws.open();
  expect(ws.sent.map((s) => JSON.parse(s).type)).toEqual(["hello", "ping"]);
});

test("a closed socket reconnects with backoff", () => {
  const { t, timers } = setup();
  const states: string[] = [];
  t.onState((s) => states.push(s));
  t.connect();
  FakeSocket.made[0].close();
  expect(states).toEqual(["connecting", "closed"]);
  expect(timers.map((x) => x.ms)).toEqual([BACKOFF[0]]);
  timers[0].fn();
  expect(FakeSocket.made.length).toBe(2);
  FakeSocket.made[1].close();
  expect(timers.map((x) => x.ms)).toEqual([BACKOFF[0], BACKOFF[1]]);
  timers[1].fn();
  FakeSocket.made[2].open();
  expect(states[states.length - 1]).toBe("open");
  const ping = timers.find((x) => x.ms === 20_000);
  expect(ping).toBeDefined();
  ping?.fn();
  expect(FakeSocket.made[2].sent.map((s) => JSON.parse(s).type)).toEqual([
    "hello",
    "subscribe",
    "ping",
  ]);
  t.close();
  expect(FakeSocket.made.length).toBe(3);
});

test("a socket closed before any frame keeps backing off (changes.md B8)", () => {
  const { t, timers } = setup();
  t.connect();
  FakeSocket.made[0].open();
  FakeSocket.made[0].close(); // accepted, then closed with nothing said
  expect(timers.filter((x) => x.ms !== 20_000).map((x) => x.ms)).toEqual([
    BACKOFF[0],
  ]);
  timers[timers.length - 1].fn();
  FakeSocket.made[1].open();
  FakeSocket.made[1].close();
  expect(timers.filter((x) => x.ms !== 20_000).map((x) => x.ms)).toEqual([
    BACKOFF[0],
    BACKOFF[1],
  ]);
  // a frame heard: the count starts over
  timers[timers.length - 1].fn();
  FakeSocket.made[2].open();
  FakeSocket.made[2].onmessage?.({ data: JSON.stringify({ type: "welcome" }) });
  FakeSocket.made[2].close();
  expect(
    timers
      .filter((x) => x.ms !== 20_000)
      .map((x) => x.ms)
      .pop(),
  ).toBe(BACKOFF[0]);
  t.close();
});

test("a refused token (4403) stops reconnecting", () => {
  const { t, timers } = setup();
  const states: string[] = [];
  t.onState((s) => states.push(s));
  t.connect();
  FakeSocket.made[0].close(4403);
  expect(states).toEqual(["connecting", "refused"]);
  expect(timers.filter((x) => x.ms !== 20_000)).toEqual([]);
});

test("the token moves from the address to sessionStorage", () => {
  window.history.replaceState(null, "", "/?token=abc&x=1");
  const store = window.sessionStorage;
  store.clear();
  expect(takeToken(window.location, store)).toBe("abc");
  expect(window.location.search).toBe("?x=1");
  expect(takeToken(window.location, store)).toBe("abc");
});

test("a layout or a setting saved while disconnected goes out when the connection is back (issue 35)", () => {
  const { t, timers } = setup();
  t.connect();
  FakeSocket.made[0].open();
  FakeSocket.made[0].close();
  // the board saves as if connected: these were dropped, and the server's older layout
  // and settings, read on the new connection, replaced the user's
  t.send({ type: "layout_put", name: "last", tree: { view: "turns" } });
  t.send({ type: "settings_put", values: { theme: "light" } });
  t.send({ type: "replay_step", sub: "main" }); // anything else is dropped as before
  timers.find((x) => x.ms === BACKOFF[0])?.fn();
  const ws = FakeSocket.made[1];
  const states: string[] = [];
  // sent before the board hears "open" and asks for the layout and the settings
  t.onState((s) => states.push(`${s} after ${ws.sent.length}`));
  ws.open();
  expect(ws.sent.map((s) => JSON.parse(s))).toEqual([
    { type: "hello", v: 1, token: "tok", client: "board" },
    { type: "subscribe", sub: "main", project: null, history: "all" },
    { type: "layout_put", name: "last", tree: { view: "turns" } },
    { type: "settings_put", values: { theme: "light" } },
  ]);
  expect(states).toEqual(["open after 4"]);
  // once sent they are not sent again
  ws.close();
  timers[timers.length - 1].fn();
  FakeSocket.made[2].open();
  expect(FakeSocket.made[2].sent.map((s) => JSON.parse(s).type)).toEqual([
    "hello",
    "subscribe",
  ]);
  t.close();
});

test("held while disconnected: one layout per name, the newest; the settings as one frame (issue 39)", () => {
  // the review of 2026-12-22, finding 5: the board saves `last` half a second after
  // every change of the layout, and each one was kept and sent, a write each
  const { t, timers } = setup();
  t.connect();
  FakeSocket.made[0].open();
  FakeSocket.made[0].close();
  t.send({ type: "layout_put", name: "last", tree: { view: "turns" } });
  t.send({ type: "settings_put", values: { theme: "light", density: "cosy" } });
  t.send({ type: "layout_put", name: "work", tree: { view: "files" } });
  t.send({ type: "layout_put", name: "last", tree: { view: "commands" } });
  t.send({ type: "settings_put", values: { theme: "dark", ui_scale: 1.1 } });
  timers.find((x) => x.ms === BACKOFF[0])?.fn();
  const ws = FakeSocket.made[1];
  ws.open();
  expect(ws.sent.map((s) => JSON.parse(s)).slice(2)).toEqual([
    { type: "layout_put", name: "last", tree: { view: "commands" } },
    {
      type: "settings_put",
      values: { theme: "dark", density: "cosy", ui_scale: 1.1 },
    },
    { type: "layout_put", name: "work", tree: { view: "files" } },
  ]);
  t.close();
});

test("a refused connection drops what was held and holds nothing more (issue 39)", () => {
  // after `refused` nothing is ever sent: what was held, and every save after it, stayed
  // in memory for as long as the page was open
  const { t, timers } = setup();
  const held = () => (t as unknown as { held: ClientFrame[] }).held;
  t.connect();
  FakeSocket.made[0].open();
  FakeSocket.made[0].close();
  t.send({ type: "layout_put", name: "last", tree: { view: "turns" } });
  expect(held().length).toBe(1);
  timers.find((x) => x.ms === BACKOFF[0])?.fn();
  FakeSocket.made[1].close(4403);
  expect(held()).toEqual([]);
  t.send({ type: "layout_put", name: "last", tree: { view: "files" } });
  t.send({ type: "settings_put", values: { theme: "light" } });
  expect(held()).toEqual([]);
});

/** The server's word that `sub` follows the session `id` (its greeting after a subscribe). */
function greets(ws: FakeSocket, sub: string, id: string): void {
  ws.onmessage?.({
    data: JSON.stringify({
      type: "session",
      sub,
      session: { id },
      meta: {},
      switched: false,
    }),
  });
}

const after = (ws: FakeSocket, n: number) =>
  ws.sent.slice(n).map((s) => JSON.parse(s));

test("notes and bookmarks saved while disconnected go out once the server says the subscription follows their session again", () => {
  // the review of 2026-12-23: both were dropped, and the board had said "saved" and
  // "bookmarked". Not as the connection opens, as a layout is: the server saves them only
  // for the session the subscription follows, and answers nothing before it follows one
  const { t, timers } = setup(null);
  t.connect();
  FakeSocket.made[0].open();
  greets(FakeSocket.made[0], "main", "s1");
  FakeSocket.made[0].close(); // the network dropped
  const note: ClientFrame = {
    type: "notes_set",
    sub: "main",
    session: "s1",
    text: "remember",
  };
  const mark: ClientFrame = {
    type: "marks_set",
    sub: "main",
    session: "s1",
    turns: [3],
  };
  t.send(note);
  t.send(mark);
  t.send({ type: "layout_put", name: "last", tree: { view: "cost" } });
  timers.find((x) => x.ms === BACKOFF[0])?.fn();
  const ws = FakeSocket.made[1];
  ws.open();
  expect(after(ws, 1).map((f) => f.type)).toEqual(["layout_put"]);
  // the board subscribes again; the server greets with another session first
  greets(ws, "main", "s2");
  greets(ws, "side", "s1");
  expect(after(ws, 2)).toEqual([]);
  const seen: string[] = [];
  // sent before the board hears of the session and asks for its notes
  t.onFrame((f) => seen.push(`${f.type} after ${ws.sent.length}`));
  greets(ws, "main", "s1");
  expect(after(ws, 2)).toEqual([note, mark]);
  expect(seen).toEqual(["session after 4"]);
  // once
  greets(ws, "main", "s1");
  expect(ws.sent.length).toBe(4);
  t.close();
});

test("held notes and bookmarks: one per kind, subscription and session, the newest", () => {
  const { t, timers } = setup(null);
  const held = () => (t as unknown as { held: ClientFrame[] }).held;
  t.connect();
  FakeSocket.made[0].open();
  FakeSocket.made[0].close();
  const note = (session: string, text: string, sub = "main"): ClientFrame => ({
    type: "notes_set",
    sub,
    session,
    text,
  });
  const mark = (turns: number[]): ClientFrame => ({
    type: "marks_set",
    sub: "main",
    session: "s1",
    turns,
  });
  // the editor saves a second after every pause in the typing: each one was a frame
  t.send(note("s1", "r"));
  t.send(mark([3]));
  t.send(note("s1", "remember"));
  t.send(note("s2", "another session's"));
  t.send(note("s1", "a leaf's", "side"));
  t.send(mark([3, 5]));
  expect(held()).toEqual([
    note("s1", "remember"),
    mark([3, 5]),
    note("s2", "another session's"),
    note("s1", "a leaf's", "side"),
  ]);
  timers.find((x) => x.ms === BACKOFF[0])?.fn();
  const ws = FakeSocket.made[1];
  ws.open();
  greets(ws, "main", "s1");
  expect(after(ws, 1)).toEqual([note("s1", "remember"), mark([3, 5])]);
  // a newer save for a session, sent with the connection open, replaces the one held
  // for it: the held one, sent later, would put the older text back
  t.send(note("s2", "newer, and refused: main follows s1"));
  expect(held()).toEqual([note("s1", "a leaf's", "side")]);
  // a refused token: nothing is sent from here on
  ws.close(4403);
  expect(held()).toEqual([]);
  t.send(note("s1", "never"));
  expect(held()).toEqual([]);
});

test("notes saved on a new connection before the server's greeting wait for it", () => {
  // the app's window subscribes a moment after the connection opens: a save in between
  // reached a server that followed nothing for it, which saved nothing and said nothing
  const { t } = setup(null);
  t.connect();
  const ws = FakeSocket.made[0];
  ws.open();
  const note: ClientFrame = {
    type: "notes_set",
    sub: "main",
    session: "s1",
    text: "early",
  };
  t.send(note);
  expect(after(ws, 1)).toEqual([]);
  greets(ws, "main", "s1");
  expect(after(ws, 1)).toEqual([note]);
  // from then on at once
  t.send({ ...note, text: "later" });
  expect(after(ws, 2)).toEqual([{ ...note, text: "later" }]);
  t.close();
});

test("notes held while disconnected go out with their req, and the answer with it comes through", () => {
  // the board pairs the answer, or the error, with the save by the `req` it gave: the
  // transport sends what it held as it is. The ids are the page's (lib/req.ts), not
  // the connection's, so one held across a reconnect is still no other request's
  const { t, timers } = setup(null);
  t.connect();
  FakeSocket.made[0].open();
  greets(FakeSocket.made[0], "main", "s1");
  FakeSocket.made[0].close();
  const note: ClientFrame = {
    type: "notes_set",
    sub: "main",
    session: "s1",
    text: "remember",
    req: "r7",
  };
  t.send(note);
  timers.find((x) => x.ms === BACKOFF[0])?.fn();
  const ws = FakeSocket.made[1];
  ws.open();
  greets(ws, "main", "s1");
  expect(after(ws, 1)).toEqual([note]);
  const seen: ServerFrame[] = [];
  t.onFrame((f) => seen.push(f));
  const answer = { type: "notes", sub: "main", text: "remember", req: "r7" };
  ws.onmessage?.({ data: JSON.stringify(answer) });
  expect(seen).toEqual([answer]);
  t.close();
});
