// A user pane's selection: its `call` and `file` are short strings (issue 39, the review
// of 2026-12-22, finding 16). A pane with no permissions could send megabytes in either,
// which went to the server and to every board on the session.
import { expect, test } from "vitest";

import { SELECT_TEXT_MAX, paneSelection } from ".";

test("a pane's selection leaves out a call or a file over 4,096 characters (issue 39)", () => {
  expect(SELECT_TEXT_MAX).toBe(4096);
  const fits = "a".repeat(4096);
  const long = "a".repeat(4097);
  // at the limit both are kept
  expect(paneSelection({ turn: 3, call: fits, file: fits })).toEqual({
    turn: 3,
    call: fits,
    file: fits,
  });
  // one character more: left out, like a value of the wrong kind; the turn still selects
  expect(
    paneSelection({ turn: 3, seq: 2, call: long, file: "src/a.rs" }),
  ).toEqual({ turn: 3, seq: 2, file: "src/a.rs" });
  expect(paneSelection({ turn: 3, call: "toolu_1", file: long })).toEqual({
    turn: 3,
    call: "toolu_1",
  });
});
