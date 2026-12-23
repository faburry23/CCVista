// The board at scale, in counts (never times): how often Markdown runs and what an opened
// long body draws. The test DOM has no layout, so VirtualList draws every row here (in
// the app: the rows on screen and 8 around them); the count per row is what carries over.
import { act, fireEvent, render } from "@testing-library/react";
import Markdown from "react-markdown";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { BoardContext } from "../shell/context";
import { Shell, paneAction } from "../shell/Shell";
import { FULL, reset, showPane } from "../test/board";
import type { BoardEvent, ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { OPEN_LINES } from "./diffs";

// counted: the Markdown renderer
vi.mock("react-markdown", async (original) => {
  const m = await original<typeof import("react-markdown")>();
  return { ...m, default: vi.fn(m.default) };
});
const markdown = vi.mocked(Markdown);

beforeEach(() => {
  markdown.mockClear();
});
afterEach(reset);

const event = (seq: number, more: object): BoardEvent =>
  ({
    turn: 1,
    seq,
    ts: null,
    sidechain: false,
    uuid: null,
    ...more,
  }) as BoardEvent;

const events = (list: BoardEvent[]): ServerFrame =>
  ({ type: "events", sub: "main", events: list }) as ServerFrame;

const push = (t: { push(f: ServerFrame): void }, f: ServerFrame) =>
  act(() => t.push(f));

const message = (i: number): BoardEvent =>
  i % 2
    ? event(6000 + i, {
        kind: "AssistantText",
        text: `## Answer ${i}\n\nSome **bold** text and\n\n- one\n- two`,
        final: true,
        is_error: false,
      })
    : event(6000 + i, {
        kind: "UserPrompt",
        text: `Question ${i} with *emphasis*`,
        queued: false,
        images: 0,
      });

test("messages: Markdown runs once per message, and again only for a text that changed", () => {
  const t = showPane("messages", FULL, [
    events(Array.from({ length: 60 }, (_, i) => message(i))),
  ]);
  const drawn = document.querySelectorAll(".message .md").length;
  expect(drawn).toBeGreaterThanOrEqual(60);
  // was twice per message: the pane draws twice as it starts
  expect(markdown.mock.calls.length).toBe(drawn);
  markdown.mockClear();
  // an event that is no message (a tool's result: most of a working session's events)
  push(
    t,
    events([
      event(9000, {
        kind: "ToolResult",
        tool_use_id: "none",
        content: "x",
        is_error: false,
      }),
    ]),
  );
  expect(markdown.mock.calls.length).toBe(0); // was every message, twice
  // a click selects the message's turn: every row is drawn again, no Markdown is
  fireEvent.click(document.querySelector(".message.you")!);
  expect(document.querySelector(".message.you.selected")).not.toBeNull();
  expect(markdown.mock.calls.length).toBe(0);
  // one more message: its own Markdown, nobody else's
  push(t, events([message(61)]));
  expect(document.querySelectorAll(".message .md").length).toBe(drawn + 1);
  expect(markdown.mock.calls.length).toBe(1);
});

const state = (slice: string, body: object): ServerFrame =>
  ({ type: "state", sub: "main", slice, ...body }) as ServerFrame;

const lines = (n: number) =>
  Array.from({ length: n }, (_, i) => `line ${i + 1}`);

/** One pane fed the recorded frames and `more`; what it copies is kept. */
function showCopying(view: string, more: ServerFrame[]): string[] {
  const copied: string[] = [];
  const t = new FakeTransport([...(frames as ServerFrame[]), ...more]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view }, focused: "" });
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
  return copied;
}

const filterFor = (needle: string) =>
  act(() => useUi.setState({ filters: { "": needle }, filterOpen: "" }));

/** One change of `n` lines to one file, removed and added in turn. */
const diff = (n: number): ServerFrame =>
  state("diffs", {
    snapshot: {
      diffs: [
        {
          call_id: "big",
          tool: "Edit",
          turn: 1,
          seq: 2000,
          running: false,
          failed: false,
          user_modified: false,
          more_files: 0,
          files: [
            {
              path: "/Users/dev/demo/big.py",
              kind: "edit",
              hunks: [
                {
                  old_start: 1,
                  new_start: 1,
                  lines: lines(n).map((l, i) => (i % 2 ? "+" : "-") + l),
                },
              ],
              content: null,
              approximate: false,
              added: n / 2,
              removed: n / 2,
            },
          ],
        },
      ],
      dropped: 0,
    },
  });

test("diffs: an opened 10,000-line change draws 1,000 lines", () => {
  const copied = showCopying("diffs", [diff(10000)]);
  const block = () => document.querySelector('[data-call="big"]')!;
  const drawn = () => block().querySelectorAll(".dl").length;
  expect(drawn()).toBe(24);
  fireEvent.click(block());
  act(() => paneAction("expand", ""));
  expect(drawn()).toBe(OPEN_LINES); // was 10,001: every line and the hunk's rule
  expect(block().querySelectorAll("*").length).toBeLessThan(
    2 * OPEN_LINES + 20,
  );
  expect(block().textContent).toContain(
    "… 9001 more lines · Enter to show all",
  );
  // the diff copied is the whole one
  act(() => paneAction("copy_more", ""));
  expect(copied[0].split("\n").length).toBe(10003);
  // side by side: the same bound, in rows
  act(() => paneAction("diff_side", ""));
  expect(block().querySelectorAll(".sd-row").length).toBe(OPEN_LINES);
  act(() => paneAction("diff_side", ""));
});

test("diffs: Enter on an open long change shows all, then closes; a match past the lines shown is said, and a step to it shows all", () => {
  showCopying("diffs", [diff(1500)]);
  const block = () => document.querySelector('[data-call="big"]')!;
  const drawn = () => block().querySelectorAll(".dl").length;
  fireEvent.doubleClick(block());
  expect(drawn()).toBe(OPEN_LINES);
  // Enter again: all of it; once more: closed
  act(() => paneAction("expand", ""));
  expect(drawn()).toBe(1501);
  expect(block().textContent).not.toContain("more lines");
  act(() => paneAction("expand", ""));
  expect(drawn()).toBe(24);
  // and open again starts at the first 1,000
  act(() => paneAction("expand", ""));
  expect(drawn()).toBe(OPEN_LINES);
  filterFor("line 1250");
  // as in a collapsed block: the last line shown gives way to the first match, counted
  expect(block().querySelector(".match-line")?.textContent).toBe(
    "… +line 1250",
  );
  expect(block().querySelector(".match-count")?.textContent).toContain(
    "1 match",
  );
  // one match, already drawn in that line: the step marks it there
  act(() => paneAction("find_next", ""));
  expect(block().querySelector("mark.match.current")?.textContent).toBe(
    "line 1250",
  );
  expect(drawn()).toBe(OPEN_LINES);
  // matches shown and matches left out: a step past the ones shown shows all the lines
  filterFor("line 125");
  expect(block().querySelectorAll("mark.match").length).toBe(1);
  act(() => paneAction("find_next", ""));
  expect(drawn()).toBe(OPEN_LINES);
  act(() => paneAction("find_next", ""));
  expect(drawn()).toBe(1501);
  expect(block().querySelectorAll("mark.match").length).toBe(11);
  expect(
    block().querySelector("mark.match.current")?.closest(".dl")?.textContent,
  ).toContain("line 1250");
});
