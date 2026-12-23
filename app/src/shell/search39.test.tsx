// Issue 39: Enter on the search screen's "more" button is the button's, not the hit's.
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import type { ClientFrame, ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { BoardContext } from "./context";
import { Shell } from "./Shell";
import "../panes";

afterEach(reset);

const hits = Array.from({ length: 50 }, (_, i) => ({
  started: null,
  session_id: "other",
  project: "/Users/dev/demo",
  turn: i + 1,
  kind: "prompt",
  line: `make it ${i}`,
}));

test('Enter on "more" loads more and opens no hit (issue 39)', () => {
  const sent: ClientFrame[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "turns" }, focused: "", screen: "search" });
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": { w: 1000, h: 700 } }} />
    </BoardContext.Provider>,
  );
  fireEvent.change(screen.getByLabelText("search words"), {
    target: { value: "make" },
  });
  act(() => t.push({ type: "search", hits } as ServerFrame));
  expect(document.querySelectorAll(".search-hits tbody tr").length).toBe(50);
  const more = screen.getByRole("button", { name: "more" });
  more.focus();
  // not prevented: the browser turns the key into the button's click
  const passed = fireEvent.keyDown(more, { key: "Enter" });
  expect(sent.filter((f) => f.type === "replay")).toEqual([]);
  expect(useUi.getState().jumpTo).toBeNull();
  expect(passed).toBe(true);
  // the click it becomes asks for the next fifty
  fireEvent.click(more);
  expect(sent.filter((f) => f.type === "search").pop()).toMatchObject({
    query: "make",
    limit: 100,
  });
  // on a hit's row Enter still opens it
  const row = document.querySelector<HTMLElement>(".search-hits tbody tr")!;
  fireEvent.keyDown(row, { key: "Enter" });
  expect(sent.filter((f) => f.type === "replay").length).toBe(1);
});
