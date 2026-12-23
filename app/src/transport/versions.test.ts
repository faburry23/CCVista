// The protocol version is read (the architecture review of 2026-12-23, change 1): a
// server that speaks another one, or says so in its welcome, ends in "outdated", and
// none of its frames reaches the store.
import { expect, test } from "vitest";

import type { ClientFrame, ServerFrame } from "../store/types";
import { PROTOCOL_VERSION } from "../store/types";
import { WsTransport } from "./ws";

/** A WebSocket stand-in the test drives by hand (as ws.test.ts). */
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
  say(frame: unknown) {
    this.onmessage?.({ data: JSON.stringify(frame) });
  }
  send(text: string) {
    this.sent.push(text);
  }
  close(code = 1006) {
    this.readyState = 3;
    this.onclose?.({ code });
  }
}

function setup() {
  FakeSocket.made = [];
  const timers: { fn: () => void; ms: number }[] = [];
  const t = new WsTransport({
    url: "ws://127.0.0.1:1/ws",
    token: "tok",
    subscribe: null,
    socket: FakeSocket as unknown as typeof WebSocket,
    setTimer: (fn, ms) => timers.push({ fn, ms }),
    clearTimer: () => {},
  });
  const states: string[] = [];
  const frames: ServerFrame[] = [];
  t.onState((s) => states.push(s));
  t.onFrame((f) => frames.push(f));
  t.connect();
  const ws = FakeSocket.made[0];
  ws.open();
  return { t, ws, timers, states, frames };
}

const welcome = (v: number) => ({
  type: "welcome",
  v,
  server: { version: "9.9.9", pid: 1, started: "" },
});

test("hello says the board's protocol version", () => {
  const { ws } = setup();
  expect(JSON.parse(ws.sent[0])).toMatchObject({
    type: "hello",
    v: PROTOCOL_VERSION,
  });
});

test("a welcome of another protocol version: outdated, no frame applied, no reconnect", () => {
  const { t, ws, timers, states, frames } = setup();
  ws.say(welcome(PROTOCOL_VERSION + 1));
  // what the other version sends next is not this board's to read
  ws.say({ type: "settings", values: { theme: "from the future" } });
  expect(frames).toEqual([]);
  expect(states[states.length - 1]).toBe("outdated");
  expect(ws.readyState).toBe(3); // closed by the board
  expect(timers.filter((x) => x.ms !== 20_000)).toEqual([]);
  expect(FakeSocket.made.length).toBe(1);
  // and nothing is held for a connection that will not come
  const layout: ClientFrame = { type: "layout_put", name: "default", tree: {} };
  t.send(layout);
  expect(ws.sent.map((s) => JSON.parse(s).type)).toEqual(["hello"]);
});

test("a welcome of the board's protocol version goes through", () => {
  const { ws, states, frames } = setup();
  ws.say(welcome(PROTOCOL_VERSION));
  ws.say({ type: "pong" });
  expect(frames.map((f) => f.type)).toEqual(["welcome", "pong"]);
  expect(states[states.length - 1]).toBe("open");
});

test("a server that refuses the board's protocol version (4426): outdated, no reconnect", () => {
  const { ws, timers, states } = setup();
  ws.close(4426);
  expect(states[states.length - 1]).toBe("outdated");
  expect(timers.filter((x) => x.ms !== 20_000)).toEqual([]);
});
