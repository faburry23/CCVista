// A page from another version of ccboard says so on the strip (the architecture review of
// 2026-12-23, change 1): "outdated" is what the transport ends in when the server speaks
// another protocol version.
import { act, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import { Shell } from "./Shell";
import { useBoard } from "../store/store";
import { reset } from "../test/board";
import "../panes/index";

afterEach(() => reset());

test("outdated: the strip says the page is from another version and to reload", () => {
  render(<Shell />);
  act(() => useBoard.setState({ connection: "open", lastUpdate: null }));
  act(() => useBoard.setState({ connection: "outdated" }));
  const strip = screen.getByTestId("strip").textContent;
  expect(strip).toContain(
    "this page is from another version of ccboard: reload",
  );
  expect(strip).not.toContain("disconnected");
});
