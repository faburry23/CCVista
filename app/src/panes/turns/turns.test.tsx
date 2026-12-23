import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../../tests/fixtures/frames/mixed.json";
import { BoardContext } from "../../shell/context";
import { Shell } from "../../shell/Shell";
import { useBoard } from "../../store/store";
import type { ServerFrame } from "../../store/types";
import { useUi } from "../../store/ui";
import { attach } from "../../transport/connect";
import { FakeTransport } from "../../transport/fake";
import { FULL, TILE, counted, reset, showPane } from "../../test/board";

afterEach(reset);

const counts = (sel: string) =>
  Array.from(document.querySelectorAll(`${sel} > span:not(.dim):not(.star)`))
    .map((e) => (e.textContent ?? "").trim())
    .filter(Boolean);

test("at tile size: the full view; a click on a turn selects it", () => {
  showPane("turns", TILE);
  expect(document.querySelector(".pane")?.getAttribute("data-mode")).toBe(
    "full",
  );
  expect(counts('.turn-line[data-turn="1"]')).toEqual(["$5", "✎2", "✗2"]);
  fireEvent.click(document.querySelector('.turn-line[data-turn="2"]')!);
  expect(useBoard.getState().subs.main.selection?.turn).toBe(2);
});

test("full: one line per turn with the reference's counts; bookmarks; click selects", () => {
  const t = showPane("turns", FULL);
  const line = (n: number) => `.turn-line[data-turn="${n}"]`;
  // the reference's counts for mixed.jsonl: $5 ✎2 •1 ✗2 10.0s / •1 7.1s / $1 3.3s
  expect(counts(line(1))).toEqual(["$5", "✎2", "✗2"]);
  expect(document.querySelector(line(1))?.textContent).toContain("•1");
  expect(document.querySelector(line(1))?.textContent).toContain("10.0s");
  expect(document.querySelector(line(2))?.textContent).toContain("7.1s");
  expect(document.querySelector(line(3))?.textContent).toContain("3.3s");
  act(() => t.push({ type: "marks", sub: "main", turns: [2] }));
  expect(document.querySelector(`${line(2)} .star`)?.textContent).toBe("★");
  fireEvent.click(document.querySelector(line(1))!);
  expect(useBoard.getState().subs.main.selection?.turn).toBe(1);
});

test("the counter counts the marks: the preview, not the whole prompt (PAN-6)", () => {
  showPane("turns", FULL, [
    {
      type: "state",
      sub: "main",
      slice: "turns",
      delta: {
        op: "upsert",
        key: "9",
        value: {
          turn: 9,
          prompt: `zork first ${"y ".repeat(200)} zork last`,
          preview: "zork first y y y…",
          commands: 0,
          failed: 0,
          edits: 0,
          tools: 0,
          errors: 0,
          running: 0,
        },
      },
    } as ServerFrame,
  ]);
  const c = counted("zork");
  expect(c.box).toBe("1 match");
  expect(c.box).toBe(c.marks);
});

test("a costly turn ends with its cost and ⬆; none with the setting off (9.12)", async () => {
  const { costlyTurns } = await import("../../test/costly");
  showPane("turns", FULL, costlyTurns);
  const mark = (n: number) =>
    document.querySelector(`.turn-line[data-turn="${n}"] .costly`);
  expect(mark(16)?.textContent).toBe("$1.84 ⬆");
  expect(mark(16)?.getAttribute("title")).toBe(
    "about 9× this session's usual turn",
  );
  expect(mark(15)).toBeNull();
  act(() =>
    useBoard.setState((s) => ({
      settings: { ...s.settings, outliers: false },
    })),
  );
  expect(mark(16)).toBeNull();
});

test("y copies the selected turn's prompt (SPEC 3.3; changes.md B10)", () => {
  const copied: string[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "turns" }, focused: "" });
  render(
    <BoardContext.Provider
      value={{
        send: () => {},
        copy: (text) => void copied.push(text),
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": FULL }} />
    </BoardContext.Provider>,
  );
  const line = document.querySelector('.turn-line[data-turn="2"]')!;
  fireEvent.click(line);
  fireEvent.keyDown(window, { key: "y" });
  expect(copied).toEqual([line.querySelector("em")?.textContent]);
});

test("a turn's line is cut where the pane ends: the whole preview is its title", () => {
  showPane("turns", FULL);
  const preview = document.querySelector('.turn-line[data-turn="1"] em');
  expect(preview?.textContent).not.toBe("");
  expect(preview?.getAttribute("title")).toBe(preview?.textContent);
});
