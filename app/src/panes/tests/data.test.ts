import { expect, test } from "vitest";
import { wording, wordingText, type Run } from "./data";

const run = (over: Partial<Run>): Run => ({
  call_id: "c",
  turn: 1,
  seq: 1,
  command: "cargo test no_such_test",
  framework: "cargo",
  passed: 0,
  failed: 0,
  skipped: 0,
  errors: 0,
  failing: [],
  parsed: true,
  ok: true,
  is_error: false,
  ...over,
});

test("a run whose summary counts no test is not drawn as passed", () => {
  // the core sends a read summary with `ok: null` when no test ran (every one filtered out)
  const r = run({ ok: null });
  expect(wordingText(r)).toBe("ran no test; result not known");
  expect(wording(r).some((p) => p.tone === "diff-plus")).toBe(false);
});

test("a run with a summary and a result keeps its counts", () => {
  expect(wordingText(run({ passed: 5 }))).toBe("5 passed");
});
