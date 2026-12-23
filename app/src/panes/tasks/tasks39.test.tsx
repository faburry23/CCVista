// Issue 39: a task id is not always a plain word; the pane finds its block by the id.
import { act } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import web from "../../../../tests/fixtures/frames/web.json";
import { setSub } from "../../store/sub";
import type { ServerFrame } from "../../store/types";
import { FULL, reset, showPane } from "../../test/board";

afterEach(() => {
  reset();
  vi.restoreAllMocks();
  delete (Element.prototype as { scrollIntoView?: unknown }).scrollIntoView;
});

const ID = 'say "hi"\\now';
const quoted = {
  task_id: ID,
  kind: "Bash",
  label: "A quoted id",
  command: "make quoted",
  output_path: null,
  moved: false,
  started: "2026-11-25T09:00:30.000Z",
  turn: 1,
  seq: 50,
  end_seq: null,
  end_turn: null,
  status: "running",
  ended: null,
  summary: "",
  exit_code: null,
  events: 0,
  last_event: "",
};

test("a selection landing on a task whose id holds a quote scrolls to it (issue 39)", () => {
  const t = showPane("tasks", FULL, web as ServerFrame[]);
  act(() =>
    t.push({
      type: "state",
      sub: "main",
      slice: "background",
      delta: { op: "upsert", key: ID, value: quoted },
    } as ServerFrame),
  );
  const block = () =>
    [...document.querySelectorAll(".task-block")].find(
      (b) => b.getAttribute("data-task") === ID,
    );
  expect(block()?.textContent).toContain("A quoted id");
  const scrolled: Element[] = [];
  Element.prototype.scrollIntoView = function (this: Element) {
    scrolled.push(this);
  };
  vi.spyOn(console, "error").mockImplementation(() => {});
  act(() =>
    setSub("main", {
      selection: { turn: 1, seq: 50, src: "commands", origin: "here" },
    }),
  );
  // the pane is still drawn (the selector built from the id threw), on its block
  expect(block(), "the pane is still drawn").toBeTruthy();
  expect(block()?.className).toContain("flash");
  expect(scrolled).toEqual([block()]);
});
