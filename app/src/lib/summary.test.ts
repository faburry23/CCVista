import { expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { applyFrame } from "../store/apply";
import { initialState, type BoardState } from "../store/store";
import type { ServerFrame } from "../store/types";
import { MAX_LINES, boardText } from "./summary";

const board = (list: ServerFrame[]): BoardState =>
  list.reduce<BoardState>(
    (s, f) => ({ ...s, ...applyFrame(s, f, 1000) }),
    initialState(),
  );

test("the board as text: state, commands, files, tests, cost; nothing for empty slices (phase 9.4d)", () => {
  const s = board(frames as ServerFrame[]);
  const text = boardText(s, s.subs.main.status?.since ?? 0);
  const lines = text.split("\n");
  expect(lines[0]).toMatch(/^NOT RUNNING · 0s · demo · turn \d+$/);
  expect(text).toContain("Last commands:");
  // the last five Bash commands, with their status and duration
  expect(text).toContain("  ✗ $ python missing.py (300ms)");
  expect(text).toContain("  ⊘ $ rm -rf build (400ms)");
  expect(text).not.toContain("pytest -q ("); // the sixth from the end
  expect(
    lines.filter((l) => l.startsWith("  ") && l.includes("$ ")).length,
  ).toBe(5);
  expect(text).toContain("Files changed: 2");
  expect(text).toContain("  hello.py");
  expect(text).toContain("Tests (last run, pytest): 1 passed 10ms\n");
  expect(text).toContain("Cost: $0.50 · context 0%");
  // no question open, no approval, no findings in this session: those parts are left out
  expect(text).not.toMatch(/Question:|Approval needed|Findings:/);
  expect(lines.length).toBeLessThanOrEqual(MAX_LINES);
});

/** A run as the tests slice sends it, after the fixture's own. */
const run = (more: object): ServerFrame =>
  ({
    type: "state",
    sub: "main",
    slice: "tests",
    delta: {
      op: "upsert",
      key: "last",
      value: {
        call_id: "last",
        turn: 9,
        seq: 900,
        command: "cargo test",
        framework: "cargo",
        passed: 0,
        failed: 0,
        skipped: 0,
        errors: 0,
        failing: [],
        parsed: false,
        ok: true,
        is_error: false,
        ...more,
      },
    },
  }) as ServerFrame;

test("the tests line says the last run in the tests pane's words, whatever its kind", () => {
  const line = (more: object) =>
    boardText(board([...(frames as ServerFrame[]), run(more)]), 0)
      .split("\n")
      .find((l) => l.startsWith("Tests"));
  const stopped = { parsed: true, passed: 5, ok: false, is_error: true };
  expect(line({ ...stopped, exit_code: 101 })).toBe(
    "Tests (last run, cargo): stopped: exit 101 · 5 passed before it stopped",
  );
  expect(line(stopped)).toBe(
    "Tests (last run, cargo): stopped · 5 passed before it stopped",
  );
  expect(line({ framework: "make" })).toBe(
    "Tests (last run, make): passed (no counts read)",
  );
  expect(line({ ok: false, is_error: true, exit_code: 2 })).toBe(
    "Tests (last run, cargo): failed (exit 2)",
  );
  expect(line({ ok: false, is_error: true })).toBe(
    "Tests (last run, cargo): failed",
  );
  expect(line({ ok: null })).toBe(
    "Tests (last run, cargo): ran; result not known (exit status hidden)",
  );
  expect(
    line({ parsed: true, passed: 5, failed: 3, errors: 1, ok: false }),
  ).toBe("Tests (last run, cargo): 5 passed 3 failed 1 errors");
  expect(line({ parsed: true, passed: 5, skipped: 2, duration: 1.5 })).toBe(
    "Tests (last run, cargo): 5 passed 2 skipped 1.5s",
  );
});

test("an empty board is one line", () => {
  expect(boardText(initialState(), 0)).toBe("NOT RUNNING");
});
