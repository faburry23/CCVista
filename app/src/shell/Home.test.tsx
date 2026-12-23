// Home (owner's note 35): every session as a card; a click shows it on the board.
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import { reset } from "../test/board";
import { useBoard } from "../store/store";
import type { ClientFrame, LiveSession } from "../store/types";
import { useUi } from "../store/ui";
import { BoardContext } from "./context";
import { Home } from "./Home";

afterEach(() => {
  reset();
  vi.useRealTimers();
});

/** A fixed "now": a test never reads the clock. Three in the afternoon where the test
 * runs, so "an hour ago" is the same local day in every time zone: built from a UTC time
 * it was the next day's midnight in Tokyo, and "Ended today" was empty (issue 36). */
const NOW = new Date(2026, 11, 10, 15, 0, 0).getTime();
const iso = (ms: number) => new Date(ms).toISOString();

const running: LiveSession[] = [
  {
    id: "asks",
    cwd: "/Users/dev/api",
    state: "needs_approval",
    since: NOW - 60_000,
    turns: 3,
    cost_usd: 1.5,
    title: "Fix the login",
  },
  { id: "works", cwd: "/Users/dev/web", state: "working", since: NOW - 5_000 },
];
const row = (id: string, started: number, project: string) => ({
  id,
  started: iso(started),
  last_update: null,
  project,
  title: `${id}'s title`,
  turns: 2,
  cost: 0.25,
  size: 1024,
});
const today = row("today1", NOW - 3_600_000, "/Users/dev/docs");
const lastMonth = row("old1", NOW - 30 * 86_400_000, "/Users/dev/old");

function home() {
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  useBoard.setState({ live: running });
  useUi.setState({ home: true });
  const sent: ClientFrame[] = [];
  const copied: string[] = [];
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: (text) => void copied.push(text),
        history: async () => [],
      }}
    >
      <Home />
    </BoardContext.Provider>,
  );
  act(() => useBoard.setState({ homeSessions: [today, lastMonth] }));
  const subs = () => sent.filter((f) => f.type === "subscribe");
  return { sent, subs, copied };
}

const block = (name: string) => screen.getByRole("region", { name });

test("the running sessions as cards: one waiting stands out with its turn and cost", () => {
  const { sent } = home();
  expect(sent).toContainEqual({
    type: "sessions",
    query: null,
    req: expect.stringMatching(/^home-/),
  });
  const asks = document.querySelector('.home-card[data-session="asks"]')!;
  expect(asks.className).toContain("waiting");
  expect(asks.textContent).toContain("turn 3");
  expect(asks.textContent).toContain("$1.50");
  expect(asks.textContent).toContain("Fix the login");
  const works = document.querySelector('.home-card[data-session="works"]')!;
  expect(works.className).not.toContain("waiting");
  expect(works.textContent).not.toContain("turn");
});

test("ended today lists today's row; older lists the other after a search", () => {
  const { sent } = home();
  const ended = within(block("Ended today"));
  expect(ended.getByText("today1's title")).toBeTruthy();
  expect(ended.queryByText("old1's title")).toBeNull();
  expect(within(block("Older")).queryByText("old1's title")).toBeNull();
  fireEvent.change(screen.getByLabelText("search older sessions"), {
    target: { value: "old" },
  });
  expect(sent).toContainEqual({
    type: "sessions",
    query: "old",
    req: expect.stringMatching(/^home-/),
  });
  // the search's answer, where Home reads it (it was set on `sessions`, the Sessions
  // screen's rows, which Home never reads: the test passed on the first answer alone)
  act(() => useBoard.setState({ homeSessions: [lastMonth] }));
  const older = within(block("Older"));
  expect(older.getByText("old1's title")).toBeTruthy();
  expect(older.queryByText("Open")).toBeNull(); // Replay only
  expect(older.getByText("Replay")).toBeTruthy();
  // today's row stays while the search runs
  expect(within(block("Ended today")).getByText("today1's title")).toBeTruthy();
});

test("a click on a card shows that session on the board and leaves Home", () => {
  const { subs } = home();
  fireEvent.click(document.querySelector('.home-card[data-session="asks"]')!);
  expect(subs()).toEqual([
    {
      type: "subscribe",
      sub: "main",
      project: null,
      session: "asks",
      history: "all",
    },
  ]);
  expect(useUi.getState().home).toBe(false);
});

test("Open on an ended row keeps a tab for it and subscribes", () => {
  const { subs } = home();
  fireEvent.click(within(block("Ended today")).getByText("Open"));
  expect(useBoard.getState().endedTabs).toContainEqual({
    id: "today1",
    cwd: "/Users/dev/docs",
    state: "not_running",
    has_log: true,
  });
  expect(subs().pop()).toMatchObject({ session: "today1" });
  expect(useUi.getState().home).toBe(false);
});

test("Replay on an ended row starts at full speed, waiting at its first turn (issue 2)", () => {
  const { sent } = home();
  fireEvent.click(within(block("Ended today")).getByText("Replay"));
  expect(sent.filter((f) => f.type === "replay")).toEqual([
    {
      type: "replay",
      sub: "main",
      session: "today1",
      speed: 0,
      paused: true,
      req: expect.any(String),
    },
  ]);
  expect(useUi.getState().home).toBe(false);
});

test("a session that ended while Home was open keeps a card: ENDED, Open, Copy resume command (issue 5)", () => {
  const { copied, subs } = home();
  const gone: LiveSession = {
    id: "gone",
    cwd: "/Users/dev/api",
    state: "not_running",
    has_log: true,
    title: "The one that ended",
  };
  act(() => useBoard.setState({ endedSeen: [gone] }));
  const card = document.querySelector<HTMLElement>(
    '[aria-label="Ended today"] .home-card[data-session="gone"]',
  )!;
  expect(card.textContent).toContain("ENDED");
  expect(card.textContent).toContain("The one that ended");
  fireEvent.click(within(card).getByText("Copy resume command"));
  expect(copied).toEqual(["cd '/Users/dev/api' && claude --resume gone"]);
  fireEvent.click(within(card).getByText("Open"));
  expect(subs().pop()).toMatchObject({ session: "gone" });
  expect(useBoard.getState().endedTabs.map((t) => t.id)).toEqual(["gone"]);
  expect(useUi.getState().home).toBe(false);
});

test("an ended session the archive already lists has one card, not two; one that ended on an earlier day has none (issue 5)", () => {
  home();
  act(() =>
    useBoard.setState({
      endedSeen: [
        { id: "today1", cwd: "/Users/dev/docs", state: "not_running" },
        {
          id: "earlier",
          cwd: "/Users/dev/api",
          state: "not_running",
          since: NOW - 3 * 86_400_000,
        },
        {
          id: "justnow",
          cwd: "/Users/dev/api",
          state: "not_running",
          since: NOW - 60_000,
        },
      ],
    }),
  );
  const cards = (id: string) =>
    document.querySelectorAll(`.home-card[data-session="${id}"]`).length;
  expect([cards("today1"), cards("earlier"), cards("justnow")]).toEqual([
    1, 0, 1,
  ]);
});

test("Copy resume command on an ended card puts the line in the clipboard (note 35)", () => {
  const { copied, sent } = home();
  fireEvent.click(
    within(block("Ended today")).getByText("Copy resume command"),
  );
  expect(copied).toEqual(["cd '/Users/dev/docs' && claude --resume today1"]);
  expect(sent.filter((f) => f.type === "subscribe")).toEqual([]);
});
