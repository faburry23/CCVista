// The board at scale, in counts (never times): how often Markdown runs and what an opened
// long body draws. The test DOM has no layout, so VirtualList draws every row here (in
// the app: the rows on screen and 8 around them); the count per row is what carries over.
import { act, fireEvent } from "@testing-library/react";
import Markdown from "react-markdown";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { FULL, reset, showPane } from "../test/board";
import type { BoardEvent, ServerFrame } from "../store/types";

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
