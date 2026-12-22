// Board keys that belong to something else (issue 34): a button focused with the
// keyboard keeps Enter and Space; with a screen open the panes behind it get no key.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import type { ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { Shell } from "./Shell";
import "../panes";

afterEach(reset);

function board() {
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
    focused: "f",
  });
  render(<Shell sizes={{ f: { w: 600, h: 500 }, s: { w: 600, h: 500 } }} />);
}

test("Enter and Space on a button focused with the keyboard are the button's (issue 34)", () => {
  board();
  const home = document.querySelector<HTMLElement>(
    ".strip button, .tabs button",
  )!;
  home.focus();
  expect(home.matches(":focus-visible")).toBe(true);
  // not prevented: the browser turns the key into the button's click
  expect(fireEvent.keyDown(home, { key: "Enter" })).toBe(true);
  expect(fireEvent.keyDown(home, { key: " " })).toBe(true);
  // any other key on it is still the board's
  expect(fireEvent.keyDown(home, { key: "z" })).toBe(false);
  expect(useUi.getState().zoomed).not.toBeNull();
});

test("with a screen open the panes behind it take no key; Escape and the screens' keys still work (issue 34)", () => {
  board();
  act(() => void fireEvent.keyDown(window, { key: "," }));
  expect(useUi.getState().screen).toBe("settings");
  const tree = useUi.getState().tree;
  for (const key of ["z", "j", "k", "/"])
    act(() => void fireEvent.keyDown(window, { key }));
  act(() => void fireEvent.keyDown(window, { key: "w", ctrlKey: true }));
  const ui = useUi.getState();
  expect([ui.zoomed, ui.filterOpen, ui.tree]).toEqual([null, null, tree]);
  // another screen's key swaps the screen; Escape closes it
  act(() => void fireEvent.keyDown(window, { key: "?" }));
  expect(useUi.getState().screen).toBe("help");
  act(() => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(useUi.getState().screen).toBeNull();
});
