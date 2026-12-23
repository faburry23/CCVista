// The board's keys while the keyboard is in a text field: letters type; Escape always
// leaves (the field, then the usual back order); Alt+arrows and the board's Ctrl chords
// act from a field too.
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

test("Alt+arrow and the board's Ctrl chords act from a field", () => {
  board("notes");
  const area = notesArea();
  act(() => area.focus());
  press("ArrowRight", { altKey: true }, area);
  expect(useUi.getState().focused).toBe("s");
  press("p", { ctrlKey: true }, area);
  expect(useUi.getState().menu).toBe(true);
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
