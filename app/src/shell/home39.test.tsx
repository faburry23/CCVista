// Issue 39: Home's "Ended today" goes by when a session ended, not when it started.
import { act, fireEvent, render, screen, within } from "@testing-library/react";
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

test("an Ended today card prints when the session ended, not when it started (issue 39)", () => {
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  useUi.setState({ home: true });
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Home />
    </BoardContext.Provider>,
  );
  // local times, set explicitly: started 23:10 the day before, ended 00:40 today
  const started = new Date(2026, 11, 9, 23, 10, 0).getTime();
  const last = new Date(2026, 11, 10, 0, 40, 0).getTime();
  act(() =>
    useBoard.setState({
      homeSessions: [
        row("overnight", started, last),
        // no last line's time: its start, as the list goes by
        row("untimed", new Date(2026, 11, 10, 9, 5, 0).getTime(), null),
      ],
    }),
  );
  const text = (id: string) =>
    document.querySelector(`.home-card[data-session="${id}"]`)?.textContent ??
    "no card";
  expect(text("overnight")).toContain("2026-12-10 00:40");
  expect(text("overnight")).not.toContain("23:10");
  expect(text("untimed")).toContain("2026-12-10 09:05");
});

test("an Older card still prints when the session started (issue 39)", () => {
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  useUi.setState({ home: true });
  render(
    <BoardContext.Provider
      value={{ send: () => {}, copy: () => {}, history: async () => [] }}
    >
      <Home />
    </BoardContext.Provider>,
  );
  fireEvent.change(screen.getByLabelText("search older sessions"), {
    target: { value: "docs" },
  });
  act(() =>
    useBoard.setState({
      homeSessions: [
        row(
          "old",
          new Date(2026, 10, 3, 23, 10, 0).getTime(),
          new Date(2026, 10, 4, 0, 40, 0).getTime(),
        ),
      ],
    }),
  );
  const card = document.querySelector('.home-card[data-session="old"]');
  expect(card?.textContent ?? "no card").toContain("2026-11-03 23:10");
});
