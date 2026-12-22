// Board keys that belong to something else (issue 34): a button focused with the
// keyboard keeps Enter and Space; with a screen open the panes behind it get no key.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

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

test("a button behind an open screen that still has the keyboard's focus is not pressed (issue 34)", () => {
  // seen in the app, 2026-12-22: Tab to the Home button, open Settings from the menu
  // bar, press Space: Home opened behind Settings
  board();
  const behind = document.querySelector<HTMLElement>(
    ".strip button, .tabs button",
  )!;
  behind.focus();
  act(() => useUi.setState({ screen: "settings" }));
  expect(fireEvent.keyDown(behind, { key: " " })).toBe(false);
  expect(fireEvent.keyDown(behind, { key: "Enter" })).toBe(false);
  // the same for one focused by a click (Windows and Linux focus a clicked button; the
  // Mac's web view does not): the browser must not press it either
  const matches = vi.spyOn(behind, "matches").mockReturnValue(false);
  expect(fireEvent.keyDown(behind, { key: " " })).toBe(false);
  expect(fireEvent.keyDown(behind, { key: "Enter" })).toBe(false);
  matches.mockRestore();
  // a button of the screen itself keeps its keys
  const close = document.querySelector<HTMLElement>(".screen-close")!;
  close.focus();
  expect(fireEvent.keyDown(close, { key: "Enter" })).toBe(true);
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

/** `/`, a word typed, and the focus taken from the box (a click on the pane). */
function filterThenLeave(word: string) {
  act(() => void fireEvent.keyDown(window, { key: "/" }));
  const box = document.querySelector<HTMLInputElement>(".filter-box")!;
  expect(document.activeElement).toBe(box);
  fireEvent.change(box, { target: { value: word } });
  act(() => box.blur());
  expect(document.activeElement).not.toBe(box);
}

test("Escape closes a filter box that lost the keyboard's focus, and clears its filter (issue 34)", () => {
  board();
  filterThenLeave("make");
  expect(useUi.getState().filters.f).toBe("make");
  act(() => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(useUi.getState().filters.f).toBe("");
  expect(useUi.getState().filterOpen).toBeNull();
  expect(document.querySelector(".filter-box")).toBeNull();
});

test("the box of a pane the board's focus has left is closed by Escape too (issue 34)", () => {
  board();
  filterThenLeave("make");
  act(() => useUi.setState({ focused: "s" })); // a click in the other pane
  act(() => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(useUi.getState().filters.f).toBe("");
  expect(document.querySelector(".filter-box")).toBeNull();
});

test("zoomed, Escape leaves the zoom first, then closes the box (issue 34)", () => {
  board();
  filterThenLeave("make");
  act(() => void fireEvent.keyDown(window, { key: "z" }));
  expect(useUi.getState().zoomed).toBe("f");
  act(() => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(useUi.getState().zoomed).toBeNull();
  expect(document.querySelector(".filter-box")).not.toBeNull();
  act(() => void fireEvent.keyDown(window, { key: "Escape" }));
  expect(document.querySelector(".filter-box")).toBeNull();
});
