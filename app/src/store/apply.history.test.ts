import { expect, test } from "vitest";

import { applyFrame } from "./apply";
import { initialState, type BoardState } from "./store";
import type { BoardEvent, ServerFrame } from "./types";

const ev = (seq: number, turn = 1): BoardEvent => ({
  kind: "UserPrompt",
  turn,
  seq,
  text: `p${seq}`,
});

const events = (
  seqs: number[],
  history: boolean,
  now: number,
): [ServerFrame, number] => [
  {
    type: "events",
    sub: "main",
    events: seqs.map((n) => ev(n)),
    replay: false,
    history,
  },
  now,
];

test("a history answer between live events leaves the live events as they were", () => {
  // a history answer goes to the pane that asked; the store's events are the live ones,
  // each once and in the order they came. The ring here is far from full: on a full
  // one a page added in front or behind is cut off again and the length says nothing.
  const frames: [ServerFrame, number][] = [
    [
      {
        type: "snapshot",
        sub: "main",
        events: [ev(1), ev(2)],
        more: false,
        tail_seq: 2,
      },
      1000,
    ],
    events([3], false, 2000),
    events([1, 2], true, 3000), // the page of turn 1, asked for by a pane
    events([4], false, 4000),
  ];
  let s: BoardState = initialState();
  const seen = frames.map(([f, now]) => {
    const before = s.subs.main.events;
    s = { ...s, ...applyFrame(s, f, now) };
    return {
      seqs: s.subs.main.events.map((e) => e.seq),
      changed: s.subs.main.changed.events,
      sameList: s.subs.main.events === before,
    };
  });
  expect(seen.map((x) => x.seqs)).toEqual([
    [1, 2],
    [1, 2, 3],
    [1, 2, 3], // the history page: nothing added, nothing twice
    [1, 2, 3, 4], // and the next live event goes after the last live one
  ]);
  // a history answer is not live data: the events' "last update" does not move, and
  // the list is the same object, so nothing draws again for it
  expect(seen.map((x) => x.changed)).toEqual([undefined, 2000, 2000, 4000]);
  expect(seen.map((x) => x.sameList)).toEqual([false, false, true, false]);
});
