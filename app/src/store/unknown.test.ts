// What a newer server may send that this board does not know (the architecture review of
// 2026-12-23, change 1): a delta op, a slice, a frame type. Each is left out with one
// warning; none is written into the store.
// @ts-expect-error the app has no @types/node (as vite.config.ts)
import { readFileSync } from "node:fs";
// @ts-expect-error the same
import { join } from "node:path";
// @ts-expect-error the same
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { applyFrame } from "./apply";
import { applyDelta, fromSnapshot, type Keyed } from "./slices";
import { initialState } from "./store";
import { SERVER_FRAME_TYPES, type DeltaOp, type ServerFrame } from "./types";
import { forgetUnknown } from "./unknown";

const NOW = 1_800_000_000_000;
let warn: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
  forgetUnknown();
  warn = vi.spyOn(console, "warn").mockImplementation(() => {});
});
afterEach(() => warn.mockRestore());

/** What was warned, in order. */
const said = () => warn.mock.calls.map((c: unknown[]) => c[0]);

const calls = () =>
  fromSnapshot("calls", { calls: [{ id: "c1", name: "Bash" }], total: 1 });
const op = (o: unknown) => o as DeltaOp;

test("an unknown delta op changes nothing and warns once", () => {
  const before = calls();
  const after = applyDelta(
    "calls",
    before,
    op({ op: "patch", key: "c1", value: { name: "?" } }),
  );
  expect(after).toBe(before);
  // it was applied as an upsert: an op without a key wrote an entry under "undefined"
  const keyless = applyDelta("calls", before, op({ op: "merge", value: {} }));
  expect(keyless).toBe(before);
  expect(Object.keys((keyless as Keyed).byKey)).toEqual(["c1"]);
  applyDelta("calls", before, op({ op: "patch", key: "c2", value: {} }));
  expect(said()).toEqual([
    'ccvista: unknown delta op "patch" ignored (this page may be older than the server: reload)',
    'ccvista: unknown delta op "merge" ignored (this page may be older than the server: reload)',
  ]);
});

test("an upsert or a remove without a key changes nothing", () => {
  const before = calls();
  expect(applyDelta("calls", before, op({ op: "upsert", value: {} }))).toBe(
    before,
  );
  expect(applyDelta("calls", before, op({ op: "remove" }))).toBe(before);
  // a slice in parts: the entry went into its map under "undefined"
  const cost = { totals: 1, per_turn: { "1": { cost: 2 } } };
  expect(applyDelta("cost", cost, op({ op: "upsert", value: {} }))).toBe(cost);
  // once for each: "upsert without a key", "remove without a key"
  expect(warn).toHaveBeenCalledTimes(2);
});

test("the known ops still apply", () => {
  const before = calls();
  const added = applyDelta(
    "calls",
    before,
    op({ op: "upsert", key: "c2", value: { id: "c2" } }),
  ) as Keyed;
  expect(added.order).toEqual(["c1", "c2"]);
  const removed = applyDelta("calls", added, op({ op: "remove", key: "c1" }));
  expect((removed as Keyed).order).toEqual(["c2"]);
  expect(warn).not.toHaveBeenCalled();
});

test("a state frame whose only delta is unknown leaves the slice and its changed time", () => {
  const s0 = initialState();
  const s = {
    ...s0,
    ...applyFrame(
      s0,
      {
        type: "state",
        sub: "main",
        slice: "calls",
        snapshot: { calls: [{ id: "c1" }] },
      } as ServerFrame,
      NOW,
    ),
  };
  const next = applyFrame(
    s,
    {
      type: "state",
      sub: "main",
      slice: "calls",
      delta: { op: "patch", key: "c1", value: {} },
    } as unknown as ServerFrame,
    NOW + 1,
  );
  expect(next.subs?.main.slices.calls).toBe(s.subs.main.slices.calls);
  expect(next.subs?.main.changed.calls).toBeUndefined();
});

test("an unknown slice is not written and warns once", () => {
  const s = initialState();
  const frame = {
    type: "state",
    sub: "main",
    slice: "moods",
    snapshot: { mood: "fine" },
  } as unknown as ServerFrame;
  expect(applyFrame(s, frame, NOW)).toEqual({});
  expect(applyFrame(s, frame, NOW)).toEqual({});
  expect(said()).toEqual([
    'ccvista: unknown slice "moods" ignored (this page may be older than the server: reload)',
  ]);
});

test("an unknown frame type is not written and warns once", () => {
  const s = initialState();
  const frame = { type: "teleport", sub: "main" } as unknown as ServerFrame;
  expect(applyFrame(s, frame, NOW)).toEqual({});
  expect(applyFrame(s, frame, NOW)).toEqual({});
  expect(said()).toEqual([
    'ccvista: unknown frame type "teleport" ignored (this page may be older than the server: reload)',
  ]);
  // a known one with nothing to store (welcome, pong) is still the server speaking
  expect(applyFrame(s, { type: "pong" }, NOW)).toEqual({ lastUpdate: NOW });
  expect(warn).toHaveBeenCalledTimes(1);
});

test("the board knows every frame type the server sends", () => {
  const rust: string = readFileSync(
    join(
      fileURLToPath(import.meta.url),
      "../../../../crates/core/src/protocol/frames.rs",
    ),
    "utf8",
  );
  const list = /pub const SERVER_TYPES: \[&str; \d+\] = \[([^\]]*)\]/.exec(
    rust,
  );
  const names = [...(list?.[1] ?? "").matchAll(/"([a-z_]+)"/g)].map(
    (m) => m[1],
  );
  expect(names.length).toBeGreaterThan(30);
  expect([...SERVER_FRAME_TYPES]).toEqual(names);
});
