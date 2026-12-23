import { act, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import claims from "../../../../tests/fixtures/frames/claims.json";
import frames from "../../../../tests/fixtures/frames/mixed.json";
import { BoardContext } from "../../shell/context";
import { Shell, paneAction } from "../../shell/Shell";
import type { ServerFrame } from "../../store/types";
import { useUi } from "../../store/ui";
import { attach } from "../../transport/connect";
import { FakeTransport } from "../../transport/fake";
import { FULL, TILE, counted, reset, showPane, texts } from "../../test/board";

afterEach(reset);

test("at tile size: the full view, the head; the title's counter", () => {
  showPane("tests", TILE, claims as ServerFrame[]);
  expect(document.querySelector(".pane")?.getAttribute("data-mode")).toBe(
    "full",
  );
  expect(document.querySelector(".tests-head")?.textContent).toContain(
    "last: 8 passed · 2 runs, 1 green",
  );
  expect(document.querySelector(".pane-counters")?.textContent).toBe("8 ✓");
});

test("full: head, a block per run with failing names, expand", () => {
  showPane("tests", FULL, claims as ServerFrame[]);
  expect(document.querySelector(".tests-head")?.textContent).toContain(
    "last: 8 passed · 2 runs, 1 green",
  );
  const failed = () => document.querySelector(".run-block.bad")!;
  expect(failed().textContent).toContain("pytest 5 passed 3 failed 1.0s");
  expect(failed().textContent).toContain("$ uv run pytest -q");
  expect(failed().textContent).toContain("✗ tests/test_a.py::test_x");
  fireEvent.doubleClick(failed());
  expect(failed().querySelector(".call-output")?.textContent).toContain(
    "failed",
  );
  expect(texts(".turn-bar")).toEqual(["turn 2", "turn 3"]);
});

test("full: the newest claim shows while its turn is the current one", () => {
  const t = showPane("tests", FULL, claims as ServerFrame[]);
  expect(document.querySelector(".tests-head")?.textContent).not.toContain(
    "last claim",
  );
  act(() =>
    t.push({
      type: "state",
      sub: "main",
      slice: "turns",
      delta: { op: "remove", key: "4" },
    }),
  );
  act(() =>
    t.push({
      type: "state",
      sub: "main",
      slice: "turns",
      delta: { op: "remove", key: "3" },
    }),
  );
  expect(document.querySelector(".tests-head")?.textContent).toContain(
    "last claim: unverified · claims tests pass · last run failed: 3 failed (heuristic)",
  );
});

/** A run as the tests slice sends it. */
const run = (call_id: string, more: object): ServerFrame =>
  ({
    type: "state",
    sub: "main",
    slice: "tests",
    delta: {
      op: "upsert",
      key: call_id,
      value: {
        call_id,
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
const block = (id: string) => document.querySelector(`[data-call="${id}"]`)!;
/** The run's first line: the framework, then what it says of the result. */
const line = (id: string) => block(id).firstElementChild!;
/** The text drawn green in the run's first line. */
const green = (id: string) =>
  Array.from(line(id).querySelectorAll(".diff-plus"), (e) => e.textContent);

test("a run that stopped says so, and its counts are not green", () => {
  const stopped = {
    parsed: true,
    passed: 5,
    ok: false,
    is_error: true,
    exit_code: 101,
  };
  showPane("tests", FULL, [
    run("stopped", stopped),
    // an older log line may carry no exit code
    run("stopped_bare", { ...stopped, exit_code: undefined, seq: 901 }),
  ]);
  expect(line("stopped").textContent).toBe(
    "cargo stopped: exit 101 · 5 passed before it stopped",
  );
  expect(green("stopped")).toEqual([]);
  expect(block("stopped").className).toContain("bad");
  expect(line("stopped_bare").textContent).toBe(
    "cargo stopped · 5 passed before it stopped",
  );
  // the newest run with counts is this one: the head and the counter say it too
  expect(document.querySelector(".tests-head")?.textContent).toContain(
    "last: stopped, 5 passed before it stopped · 3 runs, 1 green",
  );
  expect(
    document.querySelectorAll(".tests-head > div:first-child .diff-plus"),
  ).toHaveLength(0);
  expect(document.querySelector(".pane-counters")?.textContent).toBe(
    "5 ✓ stopped ✗",
  );
  expect(document.querySelectorAll(".pane-counters .diff-plus")).toHaveLength(
    0,
  );
});

test("a run whose tests failed keeps its passed count green", () => {
  showPane("tests", FULL, [
    run("some", { parsed: true, passed: 5, failed: 3, ok: false }),
  ]);
  expect(document.querySelector(".pane-counters")?.textContent).toBe("5 ✓ 3 ✗");
  expect(document.querySelector(".pane-counters .diff-plus")?.textContent).toBe(
    "5 ✓",
  );
  expect(green("some")).toEqual(["5 passed"]);
});

test("a run with no summary: passed, failed, or not known, in words", () => {
  showPane("tests", FULL, [
    run("passed", { command: "make test", framework: "make" }),
    run("failed", { ok: false, is_error: true, exit_code: 2, seq: 901 }),
    run("failed_bare", { ok: false, is_error: true, seq: 902 }),
    // `cargo test | tail -5`: the exit status is `tail`'s
    run("unknown", { ok: null, command: "cargo test | tail -5", seq: 903 }),
  ]);
  expect(line("passed").textContent).toBe("make passed (no counts read)");
  expect(green("passed")).toEqual(["passed"]);
  expect(line("failed").textContent).toBe("cargo failed (exit 2)");
  expect(line("failed_bare").textContent).toBe("cargo failed");
  expect(block("failed").className).toContain("bad");
  expect(line("unknown").textContent).toBe(
    "cargo ran; result not known (exit status hidden)",
  );
  expect(green("unknown")).toEqual([]);
  expect(block("unknown").className).not.toMatch(/\b(bad|ok)\b/);
  expect(line("unknown").querySelector(".status-error")).toBeNull();
});

test("the head, the trend and the counter describe the last run, whatever its kind", () => {
  const head = () => document.querySelector(".tests-head > div:first-child")!;
  const trend = () =>
    Array.from(
      document.querySelectorAll(".tests-head .trend span"),
      (e) => e.className,
    );
  const counter = () => document.querySelector(".pane-counters")!;
  const green = { parsed: true, passed: 5 };
  // the fixture's own run passed; after it a green one, then one nobody knows about
  showPane("tests", FULL, [
    run("green", green),
    run("unknown", { ok: null, command: "cargo test | tail -5", seq: 901 }),
  ]);
  expect(head().textContent).toBe(
    "last: ran; result not known (exit status hidden) · 3 runs, 2 green",
  );
  expect(head().querySelector(".diff-plus, .status-error")).toBeNull();
  expect(trend()).toEqual(["diff-plus", "diff-plus", "dim"]);
  expect(counter().textContent).toBe("?");
  expect(counter().querySelector(".diff-plus, .status-error")).toBeNull();
  reset();
  // a failure with no summary: the exit status is all there is
  showPane("tests", FULL, [
    run("green", green),
    run("failed", { ok: false, is_error: true, exit_code: 2, seq: 901 }),
  ]);
  expect(head().textContent).toBe("last: failed (exit 2) · 3 runs, 2 green");
  expect(head().querySelector(".diff-plus")).toBeNull();
  expect(trend()).toEqual(["diff-plus", "diff-plus", "status-error"]);
  expect(counter().textContent).toBe("failed ✗");
  expect(counter().querySelector(".diff-plus")).toBeNull();
  reset();
  // a pass with no summary
  showPane("tests", FULL, [
    run("failed", { ok: false, is_error: true, exit_code: 2 }),
    run("passed", { command: "make test", framework: "make", seq: 901 }),
  ]);
  expect(head().textContent).toBe(
    "last: passed (no counts read) · 3 runs, 2 green",
  );
  expect(trend()).toEqual(["diff-plus", "status-error", "diff-plus"]);
  expect(counter().textContent).toBe("passed ✓");
  expect(counter().querySelector(".diff-plus")?.textContent).toBe("passed ✓");
});

test("the filter marks and counts what a run shows (PAN-15)", () => {
  showPane("tests", FULL, [
    {
      type: "state",
      sub: "main",
      slice: "tests",
      delta: {
        op: "upsert",
        key: "toolu_tz",
        value: {
          call_id: "toolu_tz",
          turn: 9,
          seq: 900,
          // the second line of the command is never drawn
          command: "pytest zork\necho zork",
          framework: "pytest",
          passed: 1,
          failed: 7,
          skipped: 0,
          errors: 0,
          // five names show until the run opens
          failing: Array.from({ length: 7 }, (_, i) =>
            i === 0 || i === 6 ? `test_zork_${i}` : `test_${i}`,
          ),
          parsed: true,
          ok: false,
          is_error: false,
        },
      },
    } as ServerFrame,
  ]);
  let c = counted("zork");
  expect(c.box).toBe("2 matches");
  expect(c.box).toBe(c.marks);
  act(
    () =>
      void fireEvent.doubleClick(
        document.querySelector('[data-call="toolu_tz"]')!,
      ),
  );
  c = counted("zork");
  expect(c.box).toBe("3 matches");
  expect(c.box).toBe(c.marks);
});

test("an old run opened reads its output from the log; Y copies it (PAN-9)", async () => {
  const asked: number[] = [];
  const copied: string[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "tests" }, focused: "" });
  render(
    <BoardContext.Provider
      value={{
        send: () => {},
        copy: (text) => void copied.push(text),
        history: async (turn) => {
          asked.push(turn);
          return [
            {
              kind: "ToolResult",
              turn: 4,
              seq: 901,
              tool_use_id: "toolu_old",
              content: "collected 3 items\n3 passed in 0.2s",
            },
          ];
        },
      }}
    >
      <Shell sizes={{ "": FULL }} />
    </BoardContext.Provider>,
  );
  // a run whose result is older than the board's events
  act(() =>
    t.push({
      type: "state",
      sub: "main",
      slice: "tests",
      delta: {
        op: "upsert",
        key: "toolu_old",
        value: {
          call_id: "toolu_old",
          turn: 4,
          seq: 900,
          command: "pytest",
          framework: "pytest",
          passed: 3,
          failed: 0,
          skipped: 0,
          errors: 0,
          failing: [],
          parsed: true,
          ok: true,
          is_error: false,
        },
      },
    } as ServerFrame),
  );
  const block = () => document.querySelector('[data-call="toolu_old"]')!;
  fireEvent.doubleClick(block());
  await waitFor(() =>
    expect(block().querySelector(".call-output")?.textContent).toContain(
      "3 passed in 0.2s",
    ),
  );
  expect(asked).toEqual([4]);
  fireEvent.click(block());
  act(() => paneAction("copy_more", ""));
  expect(copied).toEqual(["collected 3 items\n3 passed in 0.2s"]);
});
