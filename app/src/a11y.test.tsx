// What a screen reader is given, asked for the way it asks: by role and by name. A class
// or a colour says nothing to it, and neither does a `title` or an `aria-label` on an
// element that has no role.
import { act, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import { notify } from "./lib/notice";
import { FULL, reset, showPane } from "./test/board";

afterEach(reset);

const statuses = () =>
  screen.queryAllByRole("status").map((e) => e.textContent ?? "");

test("a notice in the strip is a status region: its words are there for a polite announcement", () => {
  showPane("commands", FULL);
  expect(statuses()).not.toContain("copied 3 lines");
  act(() => notify("copied 3 lines"));
  expect(statuses()).toContain("copied 3 lines");
});
