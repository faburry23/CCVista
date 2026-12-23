// Issue 39: the panes hidden behind Home take no key, as behind a screen (issue 34);
// End is one of those keys, behind Home and behind a screen.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { PANE_KEY } from "../lib/paneKeys";
import type { ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { Shell } from "./Shell";
import "../panes";

afterEach(reset);

/** Two panes, the first focused; what the focused leaf is told, as it comes. */
function board(first = "commands") {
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
  render(<Shell sizes={{ f: { w: 600, h: 500 }, s: { w: 600, h: 500 } }} />);
  const told: string[] = [];
  document
    .querySelector('.leaf[data-path="f"]')!
    .addEventListener(PANE_KEY, (e) => told.push((e as CustomEvent).detail));
  return told;
}
const press = (key: string, more: { ctrlKey?: boolean } = {}) => {
  let passed = true;
  act(() => void (passed = fireEvent.keyDown(window, { key, ...more })));
  return passed;
};

test("the keys reach the focused pane with nothing over it (the test's own check)", () => {
  const told = board();
  expect(press("End")).toBe(false);
  press("ArrowDown");
  press("Enter");
  expect(told).toEqual(["catch_up", "next_entry", "expand"]);
});

test("behind Home the panes take no key; h, Escape and the screens' keys still work (issue 39)", () => {
  const told = board();
  press("h");
  expect(useUi.getState().home).toBe(true);
  const tree = useUi.getState().tree;
  for (const key of ["z", "ArrowDown", "Enter", "/", "End"]) press(key);
  press("w", { ctrlKey: true });
  const ui = useUi.getState();
  expect(told).toEqual([]);
  expect([ui.zoomed, ui.filterOpen, ui.tree]).toEqual([null, null, tree]);
  // a screen opens over Home and closes back to it; h and Escape leave Home
  press(",");
  expect(useUi.getState().screen).toBe("settings");
  press("Escape");
  expect([useUi.getState().screen, useUi.getState().home]).toEqual([
    null,
    true,
  ]);
  press("h");
  expect(useUi.getState().home).toBe(false);
  press("h");
  press("Escape");
  expect(useUi.getState().home).toBe(false);
});

test("on Home h leaves it even when the focused pane has its own h (issue 39)", () => {
  // in a focused files pane h is the file's versions (note 35); Home covers that pane
  const told = board("files");
  press("h");
  expect(told).toEqual(["files_history"]);
  act(() => useUi.setState({ home: true }));
  press("h");
  expect(told).toEqual(["files_history"]);
  expect(useUi.getState().home).toBe(false);
});

test("with a screen open End is the screen's, not the pane's behind it (issue 39)", () => {
  const told = board();
  press(",");
  expect(useUi.getState().screen).toBe("settings");
  // not prevented: the screen scrolls to its end
  expect(press("End")).toBe(true);
  expect(told).toEqual([]);
});

test("with the pane menu open, z, Ctrl+w, End and a screen's key do nothing to the panes behind it; Ctrl+p and Escape close it", () => {
  const told = board();
  press("p", { ctrlKey: true });
  expect(useUi.getState().menu).toBe(true);
  const tree = useUi.getState().tree;
  // the focus left the menu's box (a click on the menu's own padding): the keys come
  // from the page, not from the input
  const onPage = (key: string, more: { ctrlKey?: boolean } = {}) => {
    let passed = true;
    act(
      () => void (passed = fireEvent.keyDown(document.body, { key, ...more })),
    );
    return passed;
  };
  onPage("z");
  onPage("w", { ctrlKey: true });
  onPage("s");
  expect(onPage("End")).toBe(true); // not taken: no pane caught up
  const ui = useUi.getState();
  expect([ui.menu, ui.zoomed, ui.tree, ui.screen, told]).toEqual([
    true,
    null,
    tree,
    null,
    [],
  ]);
  onPage("p", { ctrlKey: true });
  expect(useUi.getState().menu).toBe(false);
  onPage("p", { ctrlKey: true });
  onPage("Escape");
  expect(useUi.getState().menu).toBe(false);
});

test("with CapsLock on, f catches up: it does not follow the newest session and unpin", () => {
  const told = board();
  act(
    () => void fireEvent.keyDown(window, { key: "F", modifierCapsLock: true }),
  );
  expect(told).toEqual(["catch_up"]);
});
