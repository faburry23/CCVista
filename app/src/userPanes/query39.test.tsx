// Issue 39: a `query` answer that no frame waits for is not kept in the store.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { PANES } from "../panes/registry";
import { BoardContext } from "../shell/context";
import { Shell } from "../shell/Shell";
import { useBoard } from "../store/store";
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

const letters: UserPaneInfo = {
  manifest: {
    id: "letters",
    title: "Letters",
    kind: "passive",
    slices: ["turns"],
    version: "1.0.0",
    entry: "index.html",
    permissions: { query: true, network: [] },
  },
  accepted: { query: true, network: [] },
};

/** The letters pane on the board, and what its frame is told. */
function board() {
  const sent: ClientFrame[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  act(() => t.push({ type: "panes", panes: [letters] }));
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
  const iframe =
    document.querySelector<HTMLIFrameElement>(".user-pane iframe")!;
  const got: Record<string, unknown>[] = [];
  vi.spyOn(iframe.contentWindow!, "postMessage").mockImplementation(
    (m: unknown) => void got.push(m as Record<string, unknown>),
  );
  /** The frame asks; the number the board sent the question under. */
  const ask = (req: number): number => {
    act(() => {
      window.dispatchEvent(
        new MessageEvent("message", {
          data: { ccvista: 1, type: "query", req, sql: "select 1" },
          source: iframe.contentWindow,
        }),
      );
    });
    const asked = sent.filter((f) => f.type === "query").pop();
    return (asked as unknown as { req: number }).req;
  };
  const answer = (req: number) =>
    act(() =>
      t.push({
        type: "query",
        pane: "letters",
        req,
        result: { columns: ["1"], rows: [[1]] },
      }),
    );
  const replies = () => got.filter((m) => m.type === "reply");
  return { iframe, ask, answer, replies };
}

test("the answer to a query of a pane closed meanwhile is not kept (issue 39)", () => {
  const { ask, answer, replies } = board();
  const first = ask(1);
  answer(first);
  // the test's own check: an answer waited for is delivered and forgotten
  expect(replies().length).toBe(1);
  expect(useBoard.getState().queryReplies).toEqual({});
  const second = ask(2);
  // the pane is closed before its answer comes
  act(() => useUi.setState({ tree: { view: "turns" } }));
  expect(document.querySelector(".user-pane iframe")).toBeNull();
  answer(second);
  expect(useBoard.getState().queryReplies).toEqual({});
});

test("the answer to a query asked before the frame's reload is not kept (issue 39)", () => {
  const { iframe, ask, answer, replies } = board();
  fireEvent.load(iframe); // the pane's own page
  const wire = ask(1);
  act(() => void fireEvent.load(iframe)); // a load the board did not ask for: failed
  fireEvent.click(document.querySelector(".user-pane-failed")!); // reload
  expect(document.querySelector(".user-pane iframe")).not.toBe(iframe);
  answer(wire);
  expect(replies()).toEqual([]); // the new frame did not ask
  expect(useBoard.getState().queryReplies).toEqual({});
  // an answer no frame ever asked for is not kept either
  answer(987654);
  expect(useBoard.getState().queryReplies).toEqual({});
});
