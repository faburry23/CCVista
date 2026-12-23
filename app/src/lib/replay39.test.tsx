// Issue 39 (sweep 4, finding 12): a leaf's own replay that the server refuses is no
// longer "replaying", and the strip says why.
import { act, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { BoardContext } from "../shell/context";
import { Shell } from "../shell/Shell";
import { useBoard } from "../store/store";
import type { ClientFrame, ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { useNotice } from "./notice";
import { showHere } from "./subs";

afterEach(reset);

const SIZE = { w: 600, h: 500 };
// the hub's refusal (crates/core/src/protocol/hub.rs, `replay`): the subscription's
// name, and no `req` (a leaf's replay is asked without one)
const refusal = (sub: string): ServerFrame => ({
  type: "error",
  code: "no_archive",
  message: "no archived session with that id",
  sub,
});

/** Two panes, the second on a replay of the archived session `gone`, at once. */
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
  act(() => void showHere("s", { replay: "gone", speed: 0 }, send));
  const replaying = () => useBoard.getState().subs.s2?.replaying ?? null;
  const notice = () => useNotice.getState()?.text ?? "no notice";
  return { t, sent, replaying, notice };
}

test("a leaf's replay the server refuses stops replaying and the strip says why (issue 39)", () => {
  const { t, sent, replaying, notice } = board();
  expect(sent).toContainEqual({
    type: "replay",
    sub: "s2",
    session: "gone",
    speed: 0,
  });
  expect(replaying()).toEqual({ session: "gone", speed: 0 });
  act(() => t.push(refusal("s2")));
  expect(replaying()).toBeNull();
  expect(notice()).toBe("replay refused: no archived session with that id");
});

test("another error for the leaf's subscription leaves its replay as it is (issue 39)", () => {
  const { t, replaying, notice } = board();
  act(() =>
    t.push({ type: "error", code: "bad_frame", message: "x", sub: "s2" }),
  );
  // a refusal for a subscription that replays nothing says nothing either
  act(() => t.push(refusal("s3")));
  expect(replaying()).toEqual({ session: "gone", speed: 0 });
  expect(notice()).toBe("no notice");
});
