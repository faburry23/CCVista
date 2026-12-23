// The board's keys while the keyboard is in a text field: letters type; Escape always
// leaves (the field, then the usual back order); Alt+arrows and the board's Ctrl chords
// act from a one-line field too. In a multi-line editor (the notes editor) only Escape
// leaves: every other key is the editor's.
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { startReplay } from "../lib/replay";
import { useBoard } from "../store/store";
import type { ClientFrame, ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { BoardContext } from "./context";
import { Shell } from "./Shell";
import "../panes";

afterEach(reset);

const SIZE = { w: 600, h: 500 };

function board(first = "commands", second = "turns") {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: first },
      second: { view: second },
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
const press = (
  key: string,
  more: { ctrlKey?: boolean; altKey?: boolean } = {},
  on: Element | Window = window,
) => act(() => void fireEvent.keyDown(on, { key, ...more }));
const notesArea = () =>
  document.querySelector<HTMLTextAreaElement>('[aria-label="notes"]')!;

test("Escape leaves Home with the keyboard in Home's search box", () => {
  board();
  press("h");
  expect(useUi.getState().home).toBe(true);
  const box = document.querySelector<HTMLInputElement>(
    '[aria-label="search older sessions"]',
  )!;
  act(() => box.focus());
  press("Escape", {}, box);
  expect(useUi.getState().home).toBe(false);
});

test("Escape leaves the zoom with the keyboard in the notes editor, and the editor lets the keyboard go", () => {
  board("notes");
  press("z");
  expect(useUi.getState().zoomed).toBe("f");
  const area = notesArea();
  act(() => area.focus());
  press("Escape", {}, area);
  expect(useUi.getState().zoomed).toBeNull();
  expect(document.activeElement).not.toBe(area);
});

test("a letter typed in a field is the field's: z in the notes editor zooms nothing, Option+[ moves no turn", () => {
  const t = board("notes");
  const area = notesArea();
  act(() => area.focus());
  press("z", {}, area);
  // a Spanish Mac types [ as Option+`: the character, not a chord
  press("[", { altKey: true }, area);
  expect(useUi.getState().zoomed).toBeNull();
  expect(t.sent.filter((f) => f.type === "select")).toEqual([]);
  expect(document.activeElement).toBe(area);
});

test("Alt+arrow and the board's Ctrl chords act from a one-line field", () => {
  board();
  press("/");
  const box = document.querySelector<HTMLInputElement>(".filter-box")!;
  act(() => box.focus());
  press("ArrowRight", { altKey: true }, box);
  expect(useUi.getState().focused).toBe("s");
  press("p", { ctrlKey: true }, box);
  expect(useUi.getState().menu).toBe(true);
});

test("in the notes editor every chord is the editor's: Option+arrow moves the caret, Ctrl+p, Ctrl+y and Ctrl+w do nothing on the board", () => {
  const t = board("notes");
  const area = notesArea();
  act(() => area.focus());
  const before = useUi.getState().tree;
  // fireEvent returns false when the default was prevented: the editor must get the key
  const chord = (
    key: string,
    more: { ctrlKey?: boolean; altKey?: boolean },
  ) => {
    let passed = false;
    act(() => void (passed = fireEvent.keyDown(area, { key, ...more })));
    return passed;
  };
  for (const key of ["ArrowRight", "ArrowLeft", "ArrowUp", "ArrowDown"])
    expect(chord(key, { altKey: true }), `Alt+${key}`).toBe(true);
  for (const key of ["p", "y", "w"])
    expect(chord(key, { ctrlKey: true }), `Ctrl+${key}`).toBe(true);
  const ui = useUi.getState();
  expect([ui.focused, ui.menu, ui.tree]).toEqual(["f", false, before]);
  expect(t.sent.filter((f) => f.type === "select")).toEqual([]);
  expect(document.activeElement).toBe(area);
});

test("an editable element keeps its chords as the notes editor does", () => {
  board();
  const div = document.createElement("div");
  div.setAttribute("contenteditable", "true");
  document.body.appendChild(div);
  let passed = false;
  act(
    () =>
      void (passed = fireEvent.keyDown(div, {
        key: "ArrowRight",
        altKey: true,
      })),
  );
  div.remove();
  expect(passed).toBe(true);
  expect(useUi.getState().focused).toBe("f");
});

test("the notes editor's own new-entry key still works in the editor", () => {
  board("notes");
  const area = notesArea();
  act(() => area.focus());
  let passed = true;
  act(
    () => void (passed = fireEvent.keyDown(area, { key: "n", ctrlKey: true })),
  );
  // the editor took it (the pane's handler prevents the default)
  expect(passed).toBe(false);
});

test("Escape in the filter box of a zoomed pane clears the filter and stays zoomed", () => {
  board();
  press("z");
  press("/");
  const box = document.querySelector<HTMLInputElement>(".filter-box")!;
  act(() => void fireEvent.change(box, { target: { value: "npm" } }));
  expect(useUi.getState().filters.f).toBe("npm");
  press("Escape", {}, box);
  const ui = useUi.getState();
  expect([ui.filters.f, ui.filterOpen, ui.zoomed]).toEqual(["", null, "f"]);
});

test("after Enter in the replay bar's go-to field the keyboard is the board's again: space pauses", () => {
  const t = board();
  act(() => startReplay("mixed", 1, (f) => t.send(f), "demo"));
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 1,
      paused: false,
      done: false,
      turn: 1,
      turns_total: 3,
    } as ServerFrame),
  );
  expect(useBoard.getState().subs.main.replaying?.paused).toBe(false);
  const field = document.querySelector<HTMLInputElement>(
    '[aria-label="go to turn"]',
  )!;
  act(() => field.focus());
  // while a turn is typed, space is the field's
  press(" ", {}, field);
  expect(t.sent.filter((f) => f.type === "replay_pause")).toHaveLength(0);
  act(() => void fireEvent.change(field, { target: { value: "2" } }));
  press("Enter", {}, field);
  expect(t.sent.some((f) => f.type === "replay_seek")).toBe(true);
  expect(document.activeElement).not.toBe(field);
  press(" ", {}, document.activeElement ?? document.body);
  expect(t.sent.filter((f) => f.type === "replay_pause")).toHaveLength(1);
});

test("a turn the replay cannot go to keeps the keyboard in the go-to field", () => {
  const t = board();
  act(() => startReplay("mixed", 1, (f) => t.send(f), "demo"));
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 1,
      paused: false,
      done: false,
      turn: 2,
      turns_total: 3,
    } as ServerFrame),
  );
  const field = document.querySelector<HTMLInputElement>(
    '[aria-label="go to turn"]',
  )!;
  act(() => field.focus());
  act(() => void fireEvent.change(field, { target: { value: "1" } }));
  press("Enter", {}, field);
  expect(t.sent.some((f) => f.type === "replay_seek")).toBe(false);
  expect(document.activeElement).toBe(field);
});

test("Escape closes the pin's pop-up with the keyboard in its seconds field", () => {
  const t = board();
  const row = (id: string, cwd: string) => ({
    id,
    cwd,
    pid: id.length,
    state: "working",
    since: 1,
    started: 1,
    log: true,
  });
  act(() =>
    t.push({
      type: "live",
      sessions: [row("mixed", "/Users/dev/demo"), row("other", "/Users/dev/x")],
    } as unknown as ServerFrame),
  );
  act(() => useBoard.setState({ pinned: "other" }));
  act(() => useUi.setState({ pinPop: true }));
  const seconds = document.querySelector<HTMLInputElement>(
    '.pin-pop [aria-label="seconds"]',
  );
  expect(seconds).not.toBeNull();
  act(() => seconds!.focus());
  press("Escape", {}, seconds!);
  expect(useUi.getState().pinPop).toBe(false);
});

// a key pressed while an input method composes (Japanese, Chinese, Korean): the event
// says so with `isComposing`, or with keyCode 229 where it does not
const COMPOSING = [{ isComposing: true }, { keyCode: 229 }];

test("Escape that cancels an input method's composition in the notes editor leaves neither the editor nor the zoom", () => {
  board("notes");
  press("z");
  const area = notesArea();
  act(() => area.focus());
  for (const how of COMPOSING) {
    act(() => void fireEvent.keyDown(area, { key: "Escape", ...how }));
    expect(document.activeElement).toBe(area);
    expect(useUi.getState().zoomed).toBe("f");
  }
  // the next Escape, with nothing composing, is the board's again
  press("Escape", {}, area);
  expect(useUi.getState().zoomed).toBeNull();
});

test("Escape and Enter of a composition in the filter box are the input method's: the filter stays, the box stays open", () => {
  board();
  press("/");
  const box = document.querySelector<HTMLInputElement>(".filter-box")!;
  act(() => box.focus());
  fireEvent.change(box, { target: { value: "にほ" } });
  for (const how of COMPOSING)
    for (const key of ["Escape", "Enter"]) {
      let passed = false;
      act(() => void (passed = fireEvent.keyDown(box, { key, ...how })));
      expect(passed, key).toBe(true);
      expect(useUi.getState().filterOpen).toBe("f");
      expect(box.value).toBe("にほ");
      expect(document.activeElement).toBe(box);
    }
  press("Escape", {}, box);
  expect(useUi.getState().filterOpen).toBeNull();
});

test("in the pane menu's filter, Enter and Escape of a composition pick nothing and close nothing", () => {
  board();
  press("p", { ctrlKey: true });
  const box = document.querySelector<HTMLInputElement>(".menu-filter")!;
  act(() => box.focus());
  const before = useUi.getState().tree;
  for (const how of COMPOSING)
    for (const key of ["Enter", "Escape", "ArrowDown"]) {
      let passed = false;
      act(() => void (passed = fireEvent.keyDown(box, { key, ...how })));
      expect(passed, key).toBe(true);
      expect(useUi.getState().menu).toBe(true);
      expect(useUi.getState().tree).toBe(before);
    }
  expect(document.querySelector(".menu-items li.selected")).toBe(
    document.querySelector(".menu-items li"),
  );
});

test("the web page pane's address bar is a one-line field as the filter box is: Alt+arrow moves the pane focus from it (the owner, 2026-12-23)", () => {
  board("turns", "page");
  act(() => useUi.setState({ focused: "s" }));
  const bar = document.querySelector<HTMLInputElement>(
    '[aria-label="address"]',
  )!;
  act(() => bar.focus());
  press("ArrowLeft", { altKey: true }, bar);
  expect(useUi.getState().focused).toBe("f");
});
