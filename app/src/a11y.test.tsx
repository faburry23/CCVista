// What a screen reader is given, asked for the way it asks: by role and by name. A class
// or a colour says nothing to it, and neither does a `title` or an `aria-label` on an
// element that has no role.
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import { notify } from "./lib/notice";
import { PaneFrame } from "./shell/PaneFrame";
import { useBoard } from "./store/store";
import { useUi } from "./store/ui";
import { FULL, reset, showPane } from "./test/board";

afterEach(reset);

const key = (k: string) =>
  act(() => void fireEvent.keyDown(window, { key: k }));

const statuses = () =>
  screen.queryAllByRole("status").map((e) => e.textContent ?? "");

test("a notice in the strip is a status region: its words are there for a polite announcement", () => {
  showPane("commands", FULL);
  expect(statuses()).not.toContain("copied 3 lines");
  act(() => notify("copied 3 lines"));
  expect(statuses()).toContain("copied 3 lines");
});

test("the session's state in the strip is a status region, and nothing that ticks is inside one", () => {
  showPane("commands", FULL);
  const state = document.querySelector(".strip > .strip-state")!;
  expect(screen.getAllByRole("status")).toContain(state);
  // the elapsed time, the offline line and the countdowns change every second: a live
  // region around them would speak every second
  act(() => useBoard.setState({ connection: "closed", lastUpdate: 1 }));
  act(() => useUi.setState({ follow: { main: { paused: true, left: 12 } } }));
  expect(document.querySelector(".strip-offline")).toBeTruthy();
  expect(document.querySelector(".strip-paused")).toBeTruthy();
  for (const ticking of [".strip-time", ".strip-offline", ".strip-paused"])
    for (const el of document.querySelectorAll(ticking))
      expect(el.closest('[role="status"], [aria-live]')).toBeNull();
});

test("a refused address and a refused key are alerts, and the address field says it is invalid", () => {
  showPane("page", FULL);
  const box = screen.getByLabelText("address");
  fireEvent.change(box, { target: { value: "javascript:alert(1)" } });
  fireEvent.submit(box.closest("form")!);
  expect(screen.getByRole("alert").textContent).toMatch(
    /not an http or https address/,
  );
  expect(box.getAttribute("aria-invalid")).toBe("true");
  fireEvent.change(box, { target: { value: "example.com" } });
  expect(box.getAttribute("aria-invalid")).toBeNull();
  reset();
  showPane("commands", FULL);
  key(",");
  fireEvent.click(document.querySelector('[data-key="catch_up"] button')!);
  key("x"); // the commands pane's failures-only key
  expect(screen.getByRole("alert").textContent).toContain("x is failures_only");
});

test("a pane is a region named by its title; the tabs are a named group", () => {
  showPane("commands", FULL);
  const pane = screen.getByRole("region", { name: "Commands" });
  expect(pane.getAttribute("data-view")).toBe("commands");
  const tabs = screen.getByRole("group", { name: "running sessions" });
  expect(tabs.className).toBe("strip-rows");
});

test("the dot for news in a pane has a name", () => {
  render(
    <PaneFrame
      view="not-a-pane"
      size={FULL}
      edge="quiet"
      unread
      pane={{} as never}
    />,
  );
  expect(
    screen.getByRole("img", { name: "new since you last looked" }).className,
  ).toBe("unread-dot");
});

test("the focused pane and the tab on the board say they are the current ones", () => {
  showPane("commands", FULL);
  const pane = screen.getByRole("region", { name: "Commands" });
  expect(pane.getAttribute("aria-current")).toBe("true");
  act(() => useUi.setState({ focused: "another" }));
  expect(pane.getAttribute("aria-current")).toBeNull();
  const home = screen.getByRole("button", { name: "🏠 Home" });
  expect(home.getAttribute("aria-current")).toBeNull();
  act(() => useUi.setState({ home: true }));
  expect(home.getAttribute("aria-current")).toBe("true");
});

test("a divider says which way it lies", () => {
  showPane("commands", FULL);
  act(() =>
    useUi.setState({
      tree: {
        split: "right",
        size: 0.5,
        first: { view: "commands" },
        second: {
          split: "down",
          size: 0.5,
          first: { view: "turns" },
          second: { view: "git" },
        },
      } as never,
    }),
  );
  const lie = screen
    .getAllByRole("separator")
    .map((d) => `${d.className} ${d.getAttribute("aria-orientation")}`);
  expect(lie.sort()).toEqual([
    "divider divider-down horizontal",
    "divider divider-right vertical",
  ]);
});
