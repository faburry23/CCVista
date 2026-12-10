import { expect, test } from "vitest";

import { resumeCommand } from "./resume";

test("the resume command: cd to the folder, then claude --resume the id (note 35)", () => {
  expect(resumeCommand("/Users/dev/my app", "abc-123")).toBe(
    'cd "/Users/dev/my app" && claude --resume abc-123',
  );
});

test("a quote in the folder is escaped", () => {
  expect(resumeCommand('/Users/dev/say "hi"', "s1")).toBe(
    'cd "/Users/dev/say \\"hi\\"" && claude --resume s1',
  );
});
