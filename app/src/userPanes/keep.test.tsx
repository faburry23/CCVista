// A user pane's frame and a web page's frame are the same element, never taken out of
// the page, while the layout changes around them: a frame that is mounted again, or
// only taken out and put back, loads its page from the start.
import { act, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import {
  parse,
  pathOf,
  removeLeaf,
  splitLeaf,
  swapLeaves,
  type LayoutNode,
} from "../layout/tree";
import { PANES } from "../panes/registry";
import { BoardContext } from "../shell/context";
import { Shell } from "../shell/Shell";
import type { ServerFrame, UserPaneInfo } from "../store/types";
import { setLayout, useUi } from "../store/ui";
import { FULL, reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import "../panes";

afterEach(() => {
  reset();
  delete PANES["letters"];
});

const letters: UserPaneInfo = {
  manifest: {
    id: "letters",
    title: "Letters",
    kind: "passive",
    slices: ["turns"],
    version: "1.0.0",
    entry: "index.html",
    permissions: { query: false, network: [] },
  },
  accepted: { query: false, network: [] },
};

/** The first pane (l1) on the left; commands (l2) over diffs (l3) on the right. */
function board(first: object) {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  act(() => t.push({ type: "panes", panes: [letters] }));
  setLayout(
    parse({
      split: "right",
      size: 0.5,
      first,
      second: {
        split: "down",
        size: 0.5,
        first: { view: "commands" },
        second: { view: "diffs" },
      },
    })!,
    "test",
  );
  const all = Object.fromEntries(
    ["f", "ff", "fs", "s", "sf", "ss", "sff", "sfs"].map((p) => [p, FULL]),
  );
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Shell sizes={all} />
    </BoardContext.Provider>,
  );
}

const at = (id: string) => pathOf(useUi.getState().tree, id)!;
const change = (to: (tree: LayoutNode) => LayoutNode) =>
  act(() => setLayout(to(useUi.getState().tree)));

/** Change the layout every way the pane menu can, around the frame and with it; says
 * whether the frame, or anything it is in, was ever taken out of the page. */
function everyChange(frame: HTMLIFrameElement): boolean {
  let removed = false;
  const watch = new MutationObserver((records) => {
    for (const r of records)
      for (const n of r.removedNodes) if (n.contains(frame)) removed = true;
  });
  watch.observe(document.body, { childList: true, subtree: true });
  const see = () => {
    for (const r of watch.takeRecords())
      for (const n of r.removedNodes) if (n.contains(frame)) removed = true;
  };
  // a split elsewhere, a split of the pane itself, a close, two moves
  change((t) => splitLeaf(t, at("l2"), "down", "todos").tree);
  see();
  change((t) => splitLeaf(t, at("l1"), "left", "cost").tree);
  see();
  change((t) => removeLeaf(t, at("l3"))!);
  see();
  change((t) => swapLeaves(t, at("l2"), at("l4")));
  see();
  change((t) => swapLeaves(t, at("l1"), at("l2")));
  see();
  watch.disconnect();
  return removed;
}

test("a user pane's frame is the same element, never out of the page, through every change of the layout", () => {
  board({ view: "letters" });
  const frame = document.querySelector<HTMLIFrameElement>(".user-pane iframe")!;
  expect(frame).not.toBeNull();
  expect(everyChange(frame)).toBe(false);
  expect(document.querySelector(".user-pane iframe")).toBe(frame);
  expect(document.querySelectorAll(".user-pane iframe").length).toBe(1);
  // it went where the layout put its pane
  expect(frame.closest(".leaf")?.getAttribute("data-path")).toBe(at("l1"));
});

test("a web page's frame is the same element, never out of the page, through every change of the layout", () => {
  board({ view: "page", args: { url: "https://example.com/" } });
  const frame = document.querySelector<HTMLIFrameElement>(".page-slot iframe")!;
  expect(frame).not.toBeNull();
  expect(everyChange(frame)).toBe(false);
  expect(document.querySelector(".page-slot iframe")).toBe(frame);
  expect(frame.closest(".leaf")?.getAttribute("data-path")).toBe(at("l1"));
});
