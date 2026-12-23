import { describe, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { applyFrame } from "./apply";
import { EVENTS_MAX, emptySub, initialState, type BoardState } from "./store";
import { entries } from "./slices";
import type { BoardEvent, ServerFrame } from "./types";

function replay(
  list: ServerFrame[],
  start: BoardState = initialState(),
): BoardState {
  return list.reduce<BoardState>(
    (s, f) => ({ ...s, ...applyFrame(s, f, 1000) }),
    start,
  );
}

const ev = (seq: number, turn = 1): BoardEvent => ({
  kind: "UserPrompt",
  turn,
  seq,
  text: `p${seq}`,
});

test("a cost delta changes the totals or one turn, and keeps the rest", () => {
  // the core sends what an API message changed (its turn's tokens and the totals),
  // never every turn: the board puts each where the snapshot has it
  const cost = (deltas: unknown[]): ServerFrame =>
    ({ type: "state", sub: "main", slice: "cost", deltas }) as ServerFrame;
  const tokens = (output: number) => ({ output, calls: 1 });
  let s = replay([
    {
      type: "state",
      sub: "main",
      slice: "cost",
      snapshot: { total_usd: 1, context: 10, per_turn: { "1": tokens(5) } },
    },
  ]);
  s = replay(
    [
      cost([
        { op: "upsert", key: "2", value: tokens(7) },
        { op: "upsert", key: "totals", value: { total_usd: 2, context: 20 } },
      ]),
    ],
    s,
  );
  expect(s.subs.main.slices.cost).toEqual({
    total_usd: 2,
    context: 20,
    per_turn: { "1": tokens(5), "2": tokens(7) },
  });
  // the totals alone (a saved total, a compaction): every turn stays
  s = replay(
    [cost([{ op: "upsert", key: "totals", value: { total_usd: 3 } }])],
    s,
  );
  expect(s.subs.main.slices.cost).toEqual({
    total_usd: 3,
    per_turn: { "1": tokens(5), "2": tokens(7) },
  });
  // before any snapshot: the deltas alone make the slice
  const fresh = replay([
    cost([
      { op: "upsert", key: "1", value: tokens(5) },
      { op: "upsert", key: "totals", value: { total_usd: 1 } },
    ]),
  ]);
  expect(fresh.subs.main.slices.cost).toEqual({
    total_usd: 1,
    per_turn: { "1": tokens(5) },
  });
});

describe("the recorded frames of mixed.jsonl", () => {
  const s = replay(frames as ServerFrame[]);

  test("give the session, every event and every slice", () => {
    expect(s.subs.main.session?.id).toBe("mixed");
    expect(s.subs.main.loading).toBe(false);
    expect(s.subs.main.events.length).toBeGreaterThan(30);
    expect(Object.keys(s.subs.main.slices).sort()).toEqual([
      "background",
      "calls",
      "context",
      "cost",
      "diffs",
      "errors",
      "files",
      "findings",
      "git",
      "questions",
      "tests",
      "timing",
      "todos",
      "turns",
      "web",
    ]);
    const turns = entries<{ turn: number; commands: number }>(
      s.subs.main.slices.turns ?? null,
    );
    expect(turns.map((t) => [t.turn, t.commands])).toEqual([
      [1, 5],
      [2, 0],
      [3, 1],
    ]);
    const calls = entries<{ id: string; status: string }>(
      s.subs.main.slices.calls ?? null,
    );
    expect(calls.find((c) => c.id === "toolu_bash_fail")?.status).toBe("error");
  });
});

describe("each frame type", () => {
  test("session resets the panes on a switch", () => {
    const before: BoardState = {
      ...initialState(),
      subs: {
        main: {
          ...emptySub(),
          events: [ev(1)],
          generation: 3,
          slices: { cost: {} },
          taskOutput: { b1: { lines: ["old"], note: "" } },
        },
      },
    };
    const after = {
      ...before,
      ...applyFrame(
        before,
        {
          type: "session",
          sub: "main",
          session: { id: "b", path: "b.jsonl" },
          meta: {},
          switched: true,
        },
        5,
      ),
    };
    const main = after.subs.main;
    expect([
      main.events.length,
      main.generation,
      Object.keys(main.slices).length,
      main.loading,
      Object.keys(main.taskOutput).length, // review B.14: the old tasks' output goes too
    ]).toEqual([0, 4, 0, true, 0]);
  });

  test("none says there is no session yet, and forgets the last state", () => {
    const s = replay([
      {
        type: "status",
        sub: "main",
        state: "your_turn",
        detail: null,
        since: 1,
        doing: "",
      },
      { type: "none", sub: "main", project: "/p", recent: ["/q"] },
    ]);
    expect(s.subs.main.none).toEqual({ project: "/p", recent: ["/q"] });
    expect(s.subs.main.status).toBeNull();
  });

  test("snapshot and events append; the ring keeps the newest", () => {
    let s = replay([
      {
        type: "snapshot",
        sub: "main",
        events: [ev(1), ev(2)],
        more: true,
        tail_seq: 2,
      },
    ]);
    expect([
      s.subs.main.events.length,
      s.subs.main.loading,
      s.subs.main.tailSeq,
    ]).toEqual([2, true, 2]);
    expect(s.subs.main.olderEvents).toBe(0);
    s = replay(
      [
        {
          type: "snapshot",
          sub: "main",
          events: [],
          more: false,
          tail_seq: 2,
          before: 300,
        },
      ],
      s,
    );
    expect(s.subs.main.loading).toBe(false);
    // 9.7b: the last chunk says how many older events the first page left out
    expect(s.subs.main.olderEvents).toBe(300);
    const many = Array.from({ length: EVENTS_MAX + 10 }, (_, i) => ev(i + 3));
    s = replay(
      [
        {
          type: "events",
          sub: "main",
          events: many,
          replay: false,
          history: false,
        },
      ],
      s,
    );
    expect(s.subs.main.events.length).toBe(EVENTS_MAX);
    expect(s.subs.main.events[s.subs.main.events.length - 1].seq).toBe(
      EVENTS_MAX + 12,
    );
    const h = replay(
      [
        {
          type: "events",
          sub: "main",
          events: [ev(9)],
          replay: false,
          history: true,
        },
      ],
      s,
    );
    expect(h.subs.main.events.length).toBe(EVENTS_MAX);
  });

  test("a switch forgets the old session's drift counts and recording", () => {
    // review PRO-1: a switch to a log with no skipped lines sent no counts, and the
    // board kept showing the old session's
    const session = (id: string, switched: boolean): ServerFrame =>
      ({
        type: "session",
        sub: "main",
        session: { id, path: `${id}.jsonl` },
        meta: {},
        switched,
      }) as ServerFrame;
    const s = replay([
      session("old", false),
      {
        type: "skipped",
        sub: "main",
        counts: { "bad-json": 2 },
        shapes: { x: ["a"] },
      },
      { type: "recorder", sub: "main", on: true },
      session("new", true),
    ] as ServerFrame[]);
    expect(s.subs.main.skipped).toEqual({});
    expect(s.subs.main.skippedShapes).toEqual({});
    expect(s.subs.main.recording).toBeNull();
  });

  test("a switch forgets the old session's notes until the new one's come (issue 39)", () => {
    const session = (id: string, switched: boolean): ServerFrame =>
      ({
        type: "session",
        sub: "main",
        session: { id, path: `${id}.jsonl` },
        meta: {},
        switched,
      }) as ServerFrame;
    const old = replay([
      session("old", false),
      { type: "notes", sub: "main", text: "old's notes" },
    ] as ServerFrame[]);
    expect([old.subs.main.notes, old.subs.main.notesLoaded]).toEqual([
      "old's notes",
      true,
    ]);
    const s = replay([session("new", true)], old);
    expect([s.subs.main.notes, s.subs.main.notesLoaded]).toEqual(["", false]);
  });

  test("a tick's changes to a slice arrive as one frame, applied in order", () => {
    // review PRO-14
    const s = replay([
      {
        type: "state",
        sub: "main",
        slice: "calls",
        snapshot: { calls: [{ id: "a", status: "running" }] },
      },
      {
        type: "state",
        sub: "main",
        slice: "calls",
        deltas: [
          { op: "upsert", key: "b", value: { id: "b", status: "running" } },
          { op: "upsert", key: "c", value: { id: "c", status: "running" } },
          { op: "remove", key: "a" },
        ],
      },
    ]);
    expect(
      entries<{ id: string }>(s.subs.main.slices.calls ?? null).map(
        (c) => c.id,
      ),
    ).toEqual(["b", "c"]);
    expect(s.subs.main.changed.calls).toBe(1000);
  });

  test("state snapshots and deltas", () => {
    let s = replay([
      {
        type: "state",
        sub: "main",
        slice: "calls",
        snapshot: { calls: [{ id: "a", status: "running" }] },
      },
    ]);
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "calls",
          delta: { op: "upsert", key: "a", value: { id: "a", status: "ok" } },
        },
      ],
      s,
    );
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "calls",
          delta: {
            op: "upsert",
            key: "b",
            value: { id: "b", status: "running" },
          },
        },
      ],
      s,
    );
    expect(
      entries<{ id: string; status: string }>(s.subs.main.slices.calls ?? null),
    ).toEqual([
      { id: "a", status: "ok" },
      { id: "b", status: "running" },
    ]);
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "calls",
          delta: { op: "remove", key: "a" },
        },
      ],
      s,
    );
    expect(entries(s.subs.main.slices.calls ?? null).length).toBe(1);
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "turns",
          snapshot: { turns: { "1": { turn: 1 } } },
        },
      ],
      s,
    );
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "turns",
          delta: { op: "upsert", key: "2", value: { turn: 2 } },
        },
      ],
      s,
    );
    expect(
      entries<{ turn: number }>(s.subs.main.slices.turns ?? null).map(
        (t) => t.turn,
      ),
    ).toEqual([1, 2]);
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "cost",
          delta: { op: "set", value: { total_usd: 2 } },
        },
      ],
      s,
    );
    expect(s.subs.main.slices.cost).toEqual({ total_usd: 2 });
    s = replay(
      [
        {
          type: "state",
          sub: "main",
          slice: "errors",
          snapshot: {
            entries: [{ id: 0, kind: "denied", turn: 1, seq: 4 }],
            dropped: 0,
            drift: "",
          },
        },
        {
          type: "state",
          sub: "main",
          slice: "errors",
          delta: {
            op: "upsert",
            key: "1",
            value: { id: 1, kind: "failed", turn: 2, seq: 9 },
          },
        },
      ],
      s,
    );
    // a keyed list since review.md B.3: one entry per delta, not the whole slice
    expect(
      entries<{ kind: string }>(s.subs.main.slices.errors ?? null).map(
        (e) => e.kind,
      ),
    ).toEqual(["denied", "failed"]);
    s = replay(
      [{ type: "state", sub: "main", slice: "no_such_slice", snapshot: {} }],
      s,
    );
    expect("no_such_slice" in s.subs.main.slices).toBe(false);
  });

  test("status, select, recorder, skipped, system, notes, marks, settings, layouts, layout, error", () => {
    const s = replay([
      {
        type: "status",
        sub: "main",
        state: "needs_approval",
        detail: "permission prompt",
        since: 5,
        doing: "$ rm -rf build",
      },
      {
        type: "select",
        sub: "main",
        turn: 2,
        call: null,
        file: "/a.py",
        origin: "c2",
      },
      { type: "recorder", sub: "main", on: true },
      { type: "skipped", sub: "main", counts: { "bad-json": 2 } },
      { type: "system", sub: "main", sample: { load: [1, 1, 1] } },
      { type: "notes", sub: "main", text: "n" },
      { type: "marks", sub: "main", turns: [1, 3] },
      { type: "settings", values: { theme: "dark" } },
      { type: "layouts", names: ["last"] },
      { type: "layout", name: "last", tree: { view: "commands" } },
      { type: "error", code: "no_store", message: "?" },
      {
        type: "welcome",
        v: 1,
        server: { version: "0.1.0", pid: 1, started: "x" },
      },
      { type: "pong" },
      { type: "teleport" } as unknown as ServerFrame,
    ]);
    expect(s.subs.main.status).toEqual({
      state: "needs_approval",
      detail: "permission prompt",
      since: 5,
      doing: "$ rm -rf build",
    });
    expect(s.subs.main.selection).toEqual({
      turn: 2,
      call: null,
      file: "/a.py",
      origin: "c2",
    });
    expect([
      s.subs.main.recording?.on,
      s.subs.main.skipped["bad-json"],
      s.subs.main.notes,
      s.subs.main.marks,
      s.settings.theme,
      s.layouts,
      s.layout?.name,
    ]).toEqual([true, 2, "n", [1, 3], "dark", ["last"], "last"]);
    expect(s.system).toEqual({ load: [1, 1, 1] });
    expect(s.errors).toEqual([{ code: "no_store", message: "?" }]);
    expect(s.lastUpdate).toBe(1000);
  });
});

test("a repeated status keeps the same object", () => {
  const frame = {
    type: "status" as const,
    sub: "main",
    state: "your_turn" as const,
    detail: null,
    since: 5,
    doing: "",
  };
  const s1 = { ...initialState(), ...applyFrame(initialState(), frame, 1) };
  const s2 = { ...s1, ...applyFrame(s1, frame, 2) };
  expect(s2.subs.main.status).toBe(s1.subs.main.status);
  const s3 = { ...s2, ...applyFrame(s2, { ...frame, state: "working" }, 3) };
  expect(s3.subs.main.status?.state).toBe("working");
});

test("a frame for a subscription lands in its store only; an unknown one changes nothing (note 17)", () => {
  const start = initialState();
  const seeded: BoardState = {
    ...start,
    subs: { ...start.subs, s2: emptySub() },
  };
  const state = (sub: string): ServerFrame =>
    ({
      type: "state",
      sub,
      slice: "todos",
      snapshot: { items: [{ id: "1", text: "x", status: "pending" }] },
    }) as ServerFrame;
  const s = replay([state("s2")], seeded);
  expect(s.subs.s2.slices.todos).toBeTruthy();
  expect(s.subs.main.slices.todos).toBeUndefined();
  const t = replay([state("s9")], seeded);
  expect(Object.keys(t.subs).sort()).toEqual(["main", "s2"]);
  expect(t.subs.s2.slices.todos).toBeUndefined();
});

test("system samples are the board's, whatever subscription asked for them (note 17)", () => {
  const sample = (cpu: number): ServerFrame =>
    ({ type: "system", sub: "main", sample: { cpu } }) as ServerFrame;
  const s = replay([sample(10), sample(20)]);
  expect(s.system).toEqual({ cpu: 20 });
  expect(s.systemHistory).toEqual([{ cpu: 10 }, { cpu: 20 }]);
});

test("an error with the replay's request id ends the replay and its tab (changes.md B5)", () => {
  const s = initialState();
  const asked: BoardState = {
    ...s,
    replayTabs: [{ session: "arch1", label: "demo", speed: 0 }],
    replayReq: { req: "r1", session: "arch1" },
    subs: {
      main: {
        ...s.subs.main,
        replaying: { session: "arch1", speed: 0 },
        returnTo: "live1",
      },
    },
  };
  // another request's error changes nothing of the replay
  const other = applyFrame(
    asked,
    { type: "error", code: "no_such_file", message: "x", req: "r9" },
    0,
  );
  expect(other.replayReq).toBeUndefined();
  expect(other.errors?.pop()).toEqual({
    code: "no_such_file",
    message: "x",
    req: "r9",
  });
  const refused = applyFrame(
    asked,
    {
      type: "error",
      code: "no_archive",
      message: "no archived session",
      req: "r1",
    },
    0,
  );
  expect(refused.replayReq).toBeNull();
  expect(refused.replayError).toEqual({
    session: "arch1",
    message: "no archived session",
  });
  expect(refused.replayTabs).toEqual([]);
  expect(refused.subs?.main.replaying).toBeNull();
});

test("none clears the selection with the session (changes.md B11)", () => {
  const s = initialState();
  const withSel = {
    ...s,
    subs: {
      main: {
        ...s.subs.main,
        selection: { turn: 3, origin: "here" },
      },
    },
  };
  const next = applyFrame(
    withSel,
    { type: "none", sub: "main", project: "/p", recent: [] },
    0,
  );
  expect(next.subs?.main.selection).toBeNull();
});
