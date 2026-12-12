import { expect, test } from "vitest";

import { resumeCommand } from "./resume";

test("the resume command: cd to the folder, then claude --resume the id (note 35)", () => {
  expect(resumeCommand("/Users/dev/my app", "abc-123")).toBe(
    "cd '/Users/dev/my app' && claude --resume abc-123",
  );
});

test("a folder's name never runs as a command when the line is pasted (CodeQL)", () => {
  // in single quotes a POSIX shell expands nothing; a ' is closed, escaped, reopened
  expect(resumeCommand("/w/demo$(touch pwned)", "s1")).toBe(
    "cd '/w/demo$(touch pwned)' && claude --resume s1",
  );
  expect(resumeCommand("/w/a`id`b", "s1")).toBe(
    "cd '/w/a`id`b' && claude --resume s1",
  );
  expect(resumeCommand("/w/ends\\", "s1")).toBe(
    "cd '/w/ends\\' && claude --resume s1",
  );
  expect(resumeCommand('/w/say "hi"', "s1")).toBe(
    `cd '/w/say "hi"' && claude --resume s1`,
  );
  expect(resumeCommand("/w/it's", "s1")).toBe(
    "cd '/w/it'\\''s' && claude --resume s1",
  );
});

test("an id that is not a session id is left out: --resume alone asks", () => {
  expect(resumeCommand("/w", "s1; rm -rf ~")).toBe(
    "cd '/w' && claude --resume",
  );
  expect(resumeCommand("/w", "")).toBe("cd '/w' && claude --resume");
});
