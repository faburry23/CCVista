// Issue 39 (sweep 4, finding 3): a subscription no leaf shows any more is given up: a
// pane closed, a preset or a loaded layout left it followed until the page was reloaded.
import { act, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { backToMain, showHere } from "../lib/subs";
import { BoardContext } from "../shell/context";
import { Shell, runHashAction } from "../shell/Shell";
import { useBoard } from "../store/store";
import type { ClientFrame, ServerFrame } from "../store/types";
import { closePane, useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { setLeafSub } from "./tree";

afterEach(reset);

const SIZE = { w: 600, h: 500 };

/** Two panes, the second focused and shown the session `other` on its own subscription. */
function board() {
  const sent: ClientFrame[] = [];
  const send = (f: ClientFrame) => void sent.push(f);
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "commands" },
      second: { view: "turns" },
    },
    focused: "s",
  });
  render(
    <BoardContext.Provider
      value={{ send, copy: () => {}, history: async () => [] }}
    >
      <Shell sizes={{ "": SIZE, f: SIZE, s: SIZE }} />
    </BoardContext.Provider>,
  );
  let sub = "";
  act(() => void (sub = showHere("s", { session: "other" }, send)));
  const unsubscribed = () => sent.filter((f) => f.type === "unsubscribe");
  const followed = () => ({
    targets: Object.keys(useBoard.getState().subTargets),
    subs: Object.keys(useBoard.getState().subs),
  });
  return { t, sent, send, sub, unsubscribed, followed };
}

test("a pane closed while it shows another session gives that subscription up (issue 39)", () => {
  const { sub, unsubscribed, followed } = board();
  // shown, it is followed and nothing gives it up
  expect(sub).toBe("s2");
  expect(unsubscribed()).toEqual([]);
  expect(followed()).toEqual({ targets: ["s2"], subs: ["main", "s2"] });
  act(() => closePane());
  expect(unsubscribed()).toEqual([{ type: "unsubscribe", sub: "s2" }]);
  expect(followed()).toEqual({ targets: [], subs: ["main"] });
});

test("a preset that drops the leaf gives its subscription up (issue 39)", () => {
  const { send, unsubscribed, followed } = board();
  act(() => runHashAction({ kind: "layout", preset: "one" }, send));
  expect(unsubscribed()).toEqual([{ type: "unsubscribe", sub: "s2" }]);
  expect(followed()).toEqual({ targets: [], subs: ["main"] });
});

test("a loaded layout without the leaf gives its subscription up (issue 39)", () => {
  const { t, unsubscribed, followed } = board();
  act(() => useUi.setState({ pendingLayout: "mine" }));
  act(() => t.push({ type: "layout", name: "mine", tree: { view: "turns" } }));
  expect(useUi.getState().tree).toEqual({ view: "turns", id: "l1" });
  expect(unsubscribed()).toEqual([{ type: "unsubscribe", sub: "s2" }]);
  expect(followed()).toEqual({ targets: [], subs: ["main"] });
});

test("a subscription another leaf still shows stays when one of its panes closes (issue 39)", () => {
  const { send, unsubscribed, followed } = board();
  act(() => useUi.setState((u) => ({ tree: setLeafSub(u.tree, "f", "s2") })));
  act(() => closePane());
  expect(useUi.getState().tree).toEqual({ view: "commands", sub: "s2" });
  expect(unsubscribed()).toEqual([]);
  expect(followed()).toEqual({ targets: ["s2"], subs: ["main", "s2"] });
  // the last leaf on it back to the strip's session: given up, once
  act(() => backToMain("", send));
  expect(unsubscribed()).toEqual([{ type: "unsubscribe", sub: "s2" }]);
});
