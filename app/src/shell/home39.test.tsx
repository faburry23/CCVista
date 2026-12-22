// Issue 39: Home's "Ended today" goes by when a session ended, not when it started.
import { act, render, screen, within } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import { reset } from "../test/board";
import { useBoard } from "../store/store";
import { useUi } from "../store/ui";
import { BoardContext } from "./context";
import { Home } from "./Home";

afterEach(() => {
  reset();
  vi.useRealTimers();
});

/** A fixed "now", three in the afternoon where the test runs (as Home.test.tsx): an
 * hour ago is today and 26 hours ago is yesterday in every time zone. */
const NOW = new Date(2026, 11, 10, 15, 0, 0).getTime();
const HOUR = 3_600_000;
const iso = (ms: number) => new Date(ms).toISOString();
const row = (id: string, started: number, last: number | null) => ({
  id,
  started: iso(started),
  last_update: last == null ? null : iso(last),
  project: "/Users/dev/docs",
  title: `${id}'s title`,
  turns: 2,
  cost: 0.25,
  size: 1024,
});

test("a session that started yesterday and ended today is under Ended today (issue 39)", () => {
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  useUi.setState({ home: true });
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Home />
    </BoardContext.Provider>,
  );
  act(() =>
    useBoard.setState({
      homeSessions: [
        row("today", NOW - 2 * HOUR, NOW - HOUR),
        row("overnight", NOW - 26 * HOUR, NOW - HOUR),
        row("yesterday", NOW - 50 * HOUR, NOW - 26 * HOUR),
        // a row with no last line's time goes by its start, as before
        row("untimed", NOW - 2 * HOUR, null),
      ],
    }),
  );
  const ended = within(screen.getByRole("region", { name: "Ended today" }));
  expect(ended.getByText("today's title")).toBeTruthy();
  expect(ended.getByText("untimed's title")).toBeTruthy();
  expect(ended.queryByText("yesterday's title")).toBeNull();
  expect(ended.queryByText("overnight's title")).not.toBeNull();
});
