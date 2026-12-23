// Which panes have a filter: `/` opens the box only in a pane whose manifest says so
// (the eleven help 20 lists, and the user's own panes); in the others it says the pane
// has none, and no "paused · filter active" marker can show there.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { useNotice } from "../lib/notice";
import { PANES } from "../panes/registry";
import type { ClientFrame, ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { BoardContext } from "./context";
import { Shell, runHashAction } from "./Shell";
import "../panes";

afterEach(reset);

const SIZE = { w: 600, h: 500 };

function board(first: string) {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: first },
      second: { view: "turns" },
    },
    focused: "f",
  });
  render(
    <BoardContext.Provider
      value={{
        send: (f: ClientFrame) => t.send(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": SIZE, f: SIZE, s: SIZE }} />
    </BoardContext.Provider>,
  );
  return t;
}
const press = (key: string) =>
  act(() => void fireEvent.keyDown(window, { key }));
const box = () => document.querySelector(".filter-box");

test("the panes with a filter are the ones the help lists (help 20, its first paragraph)", () => {
  const filtering = Object.values(PANES)
    .filter((p) => p.manifest.filter === true)
    .map((p) => p.manifest.id)
    .sort();
  expect(filtering).toEqual(
    [
      // the box counts the matches and steps through them
      "commands",
      "diffs",
      "messages",
      "errors",
      "turns",
      // it counts them
      "tasks",
      "todos",
      "files",
      "recap",
      "web",
      "tests",
    ].sort(),
  );
});

test("/ opens the filter box in a pane that has a filter (the test's own check)", () => {
  board("commands");
  press("/");
  expect(box()).not.toBeNull();
});

test("timeline has no filter (help 20): / opens no filter box there, and says so", () => {
  board("timeline");
  press("/");
  expect(box()).toBeNull();
  expect(useUi.getState().filterOpen).toBeNull();
  expect(useNotice.getState()?.text).toBe("Timeline has no filter");
});

test("a state pane with no filter (cost) shows no 'paused · filter active' marker", () => {
  board("cost");
  press("/");
  expect(box()).toBeNull();
  expect(document.querySelector(".paused-marker")).toBeNull();
});

test("the menu bar's filter key opens no box in a pane with no filter either", () => {
  const t = board("git");
  act(() => runHashAction({ kind: "key", id: "filter" }, (f) => t.send(f)));
  expect(box()).toBeNull();
});
