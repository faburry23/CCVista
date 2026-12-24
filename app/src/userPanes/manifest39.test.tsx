// Issue 39 (the SDK review, C2): the board asked for the pane list only when the
// connection opened, so a manifest changed under `ccvista panes dev` printed "reloaded"
// and the board went on with the old slices, entry, title and database permission.
import { act, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { PANES } from "../panes/registry";
import { BoardContext } from "../shell/context";
import { Shell } from "../shell/Shell";
import type { ClientFrame, ServerFrame, UserPaneInfo } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import "../panes";
import "./index";

afterEach(() => {
  reset();
  delete PANES["letters"];
  vi.restoreAllMocks();
});

const letters = (
  change: Partial<UserPaneInfo["manifest"]> = {},
  query = false,
): UserPaneInfo => ({
  manifest: {
    id: "letters",
    title: "Letters",
    kind: "passive",
    slices: ["turns"],
    version: "1.0.0",
    entry: "index.html",
    permissions: { query, network: [] },
    ...change,
  },
  accepted: { query, network: [] },
});

/** The frame on screen, what it is sent from here on, and a way to speak as its page. */
function frame() {
  const iframe =
    document.querySelector<HTMLIFrameElement>(".user-pane iframe")!;
  const got: Record<string, unknown>[] = [];
  vi.spyOn(iframe.contentWindow!, "postMessage").mockImplementation(
    (m: unknown) => void got.push(m as Record<string, unknown>),
  );
  const say = (m: Record<string, unknown>) =>
    act(() => {
      window.dispatchEvent(
        new MessageEvent("message", {
          data: { ccvista: 1, ...m },
          source: iframe.contentWindow,
        }),
      );
    });
  return { iframe, got, say };
}

test("a pane_reload asks for the panes again, and a changed manifest takes effect at once", () => {
  const sent: ClientFrame[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  act(() => t.push({ type: "panes", panes: [letters()] }));
  useUi.setState({ tree: { view: "letters" }, focused: "" });
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": { w: 800, h: 500 } }} />
    </BoardContext.Provider>,
  );
  const asked = () => sent.filter((f) => f.type === "panes").length;
  expect(asked()).toBe(1); // when the connection opened
  const before = frame();
  before.say({ type: "hello" });
  const first = before.got.find((m) => m.type === "init") as {
    slices: Record<string, unknown>;
  };
  expect(Object.keys(first.slices)).toEqual(["turns"]);
  before.say({ type: "query", req: 1, sql: "SELECT 1" });
  expect(before.got[before.got.length - 1]).toMatchObject({
    type: "reply",
    req: 1,
    error: expect.stringContaining("may not query") as string,
  });

  // `ccvista panes dev`: a file of the folder changed (manifest.json, this time)
  act(() => t.push({ type: "pane_reload", id: "letters" }));
  expect(asked()).toBe(2);
  // a reload of another pane asks too: the list is the server's to give
  act(() => t.push({ type: "pane_reload", id: "other" }));
  expect(asked()).toBe(3);

  // the server's answer: more slices, another page and title, the database allowed
  act(() =>
    t.push({
      type: "panes",
      panes: [
        letters(
          {
            slices: ["turns", "cost"],
            entry: "other.html",
            title: "Letters 2",
          },
          true,
        ),
      ],
    }),
  );
  expect(asked()).toBe(3); // the answer itself asks nothing
  const after = frame();
  expect(after.iframe).not.toBe(before.iframe);
  expect(after.iframe.getAttribute("src")).toBe("/panes/letters/other.html");
  expect(after.iframe.title).toBe("Letters 2");
  after.say({ type: "hello" });
  const second = after.got.find((m) => m.type === "init") as {
    slices: Record<string, unknown>;
  };
  expect(Object.keys(second.slices)).toEqual(["turns", "cost"]);
  after.say({ type: "query", req: 1, sql: "SELECT 1" });
  expect(after.got.some((m) => m.type === "reply")).toBe(false);
  expect(sent[sent.length - 1]).toMatchObject({
    type: "query",
    pane: "letters",
  });
});
