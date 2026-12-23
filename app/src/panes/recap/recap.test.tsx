import { act, fireEvent } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import risky from "../../../../tests/fixtures/frames/risky.json";
import { useBoard } from "../../store/store";
import type { ServerFrame } from "../../store/types";
import { FULL, TILE, counted, reset, showPane, texts } from "../../test/board";

afterEach(reset);

test("at tile size: the full view, a card per turn", () => {
  showPane("recap", TILE);
  expect(document.querySelector(".pane")?.getAttribute("data-mode")).toBe(
    "full",
  );
  expect(texts(".recap-card strong")).toEqual(["turn 1", "turn 2", "turn 3"]);
});

test("full: a card per turn with counts, files, tests and flags; click selects", () => {
  const t = showPane("recap", FULL);
  expect(texts(".recap-card strong")).toEqual(["turn 1", "turn 2", "turn 3"]);
  const one = () => document.querySelector('.recap-card[data-turn="1"]')!;
  expect(one().textContent).toContain("$5 ✗1 failed");
  expect(one().textContent).toContain("hello.py +1 −1, test_hello.py +2 −0");
  expect(one().textContent).toContain("tests: 1 passed");
  expect(one().className).toContain("errors");
  // the findings slice as the server sends it (recorded from risky.jsonl)
  const findings = (risky as ServerFrame[]).find(
    (f) => f.type === "state" && f.slice === "findings",
  )!;
  act(() => t.push(findings));
  const two = document.querySelector('.recap-card[data-turn="1"]')!;
  expect(two.textContent).toContain(
    "☠ force-push rewrites the remote's history",
  );
  fireEvent.click(document.querySelector('.recap-card[data-turn="2"]')!);
  expect(useBoard.getState().subs.main.selection?.turn).toBe(2);
});

test("a test run nobody knows the result of is neither green nor red", () => {
  showPane("recap", FULL, [
    {
      type: "state",
      sub: "main",
      slice: "turns",
      delta: {
        op: "upsert",
        key: "9",
        value: {
          turn: 9,
          prompt: "run them",
          preview: "run them",
          commands: 1,
          failed: 0,
          errors: 0,
          running: 0,
          files: {},
          // `cargo test | tail -5`: exit 0 is `tail`'s, and no summary was read
          tests: "result not known",
          tests_ok: null,
          questions: 0,
          output_tokens: 0,
        },
      },
    } as ServerFrame,
  ]);
  const tests = Array.from(
    document.querySelectorAll('.recap-card[data-turn="9"] span'),
  ).find((s) => s.textContent === "tests: result not known")!;
  expect(tests.className).toBe("dim");
});

test("the counter counts the marks: the preview and the files listed (PAN-6)", () => {
  const files = Object.fromEntries(
    Array.from({ length: 6 }, (_, i) => [
      `/Users/dev/demo/zork${i}.py`,
      [1, 0] as [number, number],
    ]),
  );
  showPane("recap", FULL, [
    {
      type: "state",
      sub: "main",
      slice: "turns",
      delta: {
        op: "upsert",
        key: "9",
        value: {
          turn: 9,
          prompt: `zork first ${"y ".repeat(200)} zork last`,
          preview: "zork first y y y…",
          commands: 0,
          failed: 0,
          errors: 0,
          running: 0,
          files,
          questions: 0,
          output_tokens: 0,
        },
      },
    } as ServerFrame,
  ]);
  const c = counted("zork");
  // the preview once, four of the six files
  expect(c.box).toBe("5 matches");
  expect(c.box).toBe(c.marks);
});

test("a costly turn's cost bit is amber with ⬆; none with the setting off (9.12)", async () => {
  const { costlyTurns } = await import("../../test/costly");
  showPane("recap", FULL, costlyTurns);
  const card = (n: number) =>
    Array.from(document.querySelectorAll(".recap-card")).find((c) =>
      c.textContent?.includes(`turn ${n}`),
    )!;
  expect(card(16).querySelector(".costly")?.textContent).toContain("≈$1.84 ⬆");
  expect(card(15).querySelector(".costly")).toBeNull();
  act(() =>
    useBoard.setState((s) => ({
      settings: { ...s.settings, outliers: false },
    })),
  );
  expect(card(16).querySelector(".costly")).toBeNull();
});
