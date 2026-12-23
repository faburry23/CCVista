// Issue 39: a board key that comes from the menu bar or the tray (`#key/…`) is silent
// behind a screen or Home, as the same key pressed is (issues 34 and 39).
import { act, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { PANE_KEY } from "../lib/paneKeys";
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
/** The keys the menu bar sends (menu-actions.json), but Home. */
const MENU_KEYS = [
  "zoom",
  "pane_menu",
  "catch_up",
  "follow_newest",
  "copy_board",
];

/** Two panes, the first focused: what a `#key/<id>` does, and what it left behind. */
function board() {
  const sent: ClientFrame[] = [];
  const copied: string[] = [];
  const send = (f: ClientFrame) => void sent.push(f);
  const copy = (text: string) => void copied.push(text);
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
  render(
    <BoardContext.Provider value={{ send, copy, history: async () => [] }}>
      <Shell sizes={{ f: SIZE, s: SIZE }} />
    </BoardContext.Provider>,
  );
  const told: string[] = [];
  document
    .querySelectorAll(".leaf")
    .forEach((leaf) =>
      leaf.addEventListener(PANE_KEY, (e) =>
        told.push((e as CustomEvent).detail),
      ),
    );
  const key = (id: string) =>
    act(() => runHashAction({ kind: "key", id }, send, copy));
  /** What the keys could have changed. */
  const seen = () => {
    const ui = useUi.getState();
    return {
      told: [...told],
      zoomed: ui.zoomed,
      menu: ui.menu,
      home: ui.home,
      screen: ui.screen,
      copied: copied.length,
      sent: sent.length,
    };
  };
  return { key, seen };
}

test("with nothing over the board the menu bar's keys act (the test's own check)", () => {
  const { key, seen } = board();
  const before = seen();
  key("catch_up");
  key("copy_board");
  key("follow_newest");
  key("zoom");
  const after = seen();
  expect(after).toEqual({
    ...before,
    told: ["catch_up", "catch_up"], // every pane catches up
    zoomed: "f",
    copied: 1,
    sent: after.sent,
  });
  expect(after.sent).toBeGreaterThan(before.sent); // follow newest asked the hub
  key("pane_menu");
  expect(seen().menu).toBe(true);
});

test("behind a screen the menu bar's keys are silent; the ones that open a screen act (issue 39)", () => {
  const { key, seen } = board();
  key("settings");
  const before = seen();
  expect(before.screen).toBe("settings");
  for (const id of [...MENU_KEYS, "home", "close_pane", "filter"]) key(id);
  expect(seen()).toEqual(before);
  expect(useUi.getState().filterOpen).toBeNull();
  // another screen, and the way out
  key("search");
  expect(seen().screen).toBe("search");
  key("back");
  expect(seen().screen).toBeNull();
});

test("behind Home the menu bar's keys are silent; Home's own and the screens' act (issue 39)", () => {
  const { key, seen } = board();
  key("home");
  const before = seen();
  expect(before.home).toBe(true);
  for (const id of [...MENU_KEYS, "close_pane", "filter"]) key(id);
  expect(seen()).toEqual(before);
  expect(useUi.getState().filterOpen).toBeNull();
  key("sessions");
  expect(seen().screen).toBe("sessions");
  key("back");
  expect([seen().screen, seen().home]).toEqual([null, true]);
  key("home");
  expect(seen().home).toBe(false);
});

test("with the pane menu open the menu bar's keys are silent, as z typed in the menu is; Pane menu… closes it", () => {
  const { key, seen } = board();
  key("pane_menu");
  const open = seen();
  expect(open.menu).toBe(true);
  for (const id of ["zoom", "catch_up", "follow_newest", "copy_board", "home"])
    key(id);
  expect(seen()).toEqual(open);
  key("pane_menu");
  expect(seen().menu).toBe(false);
});
