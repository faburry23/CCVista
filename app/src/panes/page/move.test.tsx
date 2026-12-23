// In the desktop app a page is the app's own webview, put over the pane's place. The
// pane stays the pane it was when the layout changes, so nothing mounts it again to
// put the webview where the pane went: a move to a place of the same size changes no
// size, and the webview stayed where the pane had been, over another pane.
import { act, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import { parse, swapLeaves } from "../../layout/tree";
import { BoardContext } from "../../shell/context";
import { Shell } from "../../shell/Shell";
import { useBoard } from "../../store/store";
import type { ClientFrame } from "../../store/types";
import { setLayout, useUi } from "../../store/ui";
import { FULL, reset } from "../../test/board";
import "..";

afterEach(() => {
  reset();
  vi.useRealTimers();
  window.history.replaceState(null, "", "/");
});

test("in the app, a page pane moved to a place of the same size takes its webview along", () => {
  window.history.replaceState(null, "", "/?app=1");
  // the per-frame show: fake timers run it on demand, no waiting on the clock
  vi.useFakeTimers({
    toFake: [
      "setTimeout",
      "clearTimeout",
      "requestAnimationFrame",
      "cancelAnimationFrame",
    ],
  });
  const settle = () => act(() => void vi.runAllTimers());
  const sent: ClientFrame[] = [];
  useBoard.setState({ connection: "open" });
  setLayout(
    parse({
      split: "right",
      size: 0.5,
      first: { view: "page", args: { url: "https://example.com/" } },
      second: { view: "commands" },
    })!,
    "test",
  );
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ f: FULL, s: FULL }} />
    </BoardContext.Provider>,
  );
  // where the pane is on screen: the left half, or the right one (jsdom lays nothing out)
  const slot = document.querySelector<HTMLElement>(".page-slot")!;
  slot.getBoundingClientRect = () =>
    ({
      left: slot.closest(".leaf")?.getAttribute("data-path") === "f" ? 0 : 500,
      top: 30,
      width: 500,
      height: 400,
    }) as DOMRect;
  const shows = () =>
    sent
      .filter(
        (f) =>
          f.type === "shell" &&
          f.action === "page" &&
          (f.args as { op: string }).op === "show",
      )
      .map((f) => (f.args as { x: number }).x);
  window.dispatchEvent(new Event("resize"));
  settle();
  expect(shows().slice(-1)[0]).toBe(0);
  // the pane moves right: the same size, another place
  act(() => setLayout(swapLeaves(useUi.getState().tree, "f", "s")));
  settle();
  expect(document.querySelector(".page-slot")).toBe(slot); // the same pane
  expect(shows().slice(-1)[0]).toBe(500);
  // and nothing is shown again while nothing moves
  const count = shows().length;
  act(() => useUi.setState({ pinPop: true }));
  settle();
  expect(shows().length).toBe(count);
});
