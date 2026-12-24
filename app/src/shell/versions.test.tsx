// A page from another version of CCVista says so on the strip (the architecture review of
// 2026-12-23, change 1): "outdated" is what the transport ends in when the server speaks
// another protocol version. And a data folder the server could not open (a newer
// CCVista's) is said there too, with the server's sentence, for as long as it is so.
import { act, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import { Shell } from "./Shell";
import { useBoard } from "../store/store";
import type { ServerFrame } from "../store/types";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { reset } from "../test/board";
import "../panes/index";

afterEach(() => reset());

test("outdated: the strip says the page is from another version and to reload", () => {
  render(<Shell />);
  act(() => useBoard.setState({ connection: "open", lastUpdate: null }));
  act(() => useBoard.setState({ connection: "outdated" }));
  const strip = screen.getByTestId("strip").textContent;
  expect(strip).toContain(
    "this page is from another version of CCVista: reload",
  );
  expect(strip).not.toContain("disconnected");
});

test("no database: the strip says the server's reason until a connection has one", () => {
  const t = new FakeTransport();
  const detach = attach(t);
  t.connect();
  render(<Shell />);
  const strip = () => screen.getByTestId("strip").textContent;
  expect(strip()).not.toContain("no database");
  const why =
    "this data folder was written by a newer CCVista (schema 3; this one knows 2): update CCVista, or point CCVISTA_DIR at another folder";
  act(() =>
    t.push({ type: "error", code: "no_store", message: why } as ServerFrame),
  );
  expect(strip()).toContain(`no database: ${why}`);
  // other errors since do not take it away
  act(() => {
    for (let i = 0; i < 25; i++)
      t.push({ type: "error", code: "bad_frame", message: "?" } as ServerFrame);
  });
  expect(strip()).toContain(`no database: ${why}`);
  // a new connection (the server started again, on a folder it can open) starts clean
  act(() => t.connect());
  expect(strip()).not.toContain("no database");
  detach();
});
