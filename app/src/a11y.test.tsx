// What a screen reader is given, asked for the way it asks: by role and by name. A class
// or a colour says nothing to it, and neither does a `title` or an `aria-label` on an
// element that has no role.
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import { ANNOUNCE_MS, SAID_MS, useSaid } from "./lib/announce";
import { notify } from "./lib/notice";
import { PaneFrame } from "./shell/PaneFrame";
import { useBoard } from "./store/store";
import type { ServerFrame } from "./store/types";
import { useUi } from "./store/ui";
import { FULL, reset, showPane } from "./test/board";
import { attach } from "./transport/connect";
import { FakeTransport } from "./transport/fake";
import frames from "../../tests/fixtures/frames/mixed.json";
import { Shell } from "./shell/Shell";

afterEach(() => {
  vi.useRealTimers();
  reset();
});

const key = (k: string) =>
  act(() => void fireEvent.keyDown(window, { key: k }));

// what the board says to a screen reader: the one live region, always on the page
const said = () =>
  screen
    .getAllByRole("status")
    .find((e) => e.classList.contains("visually-hidden"))?.textContent;

const statuses = () =>
  screen.queryAllByRole("status").map((e) => e.textContent ?? "");

test("a notice is said in the live region that was there before it, once: the line in the strip is no region of its own", () => {
  showPane("commands", FULL);
  expect(said()).toBe("");
  act(() => notify("copied 3 lines"));
  expect(document.querySelector(".strip-notice")?.textContent).toBe(
    "copied 3 lines",
  );
  expect(said()).toBe("copied 3 lines");
  // one region holds it: two would say it twice
  expect(statuses().filter((s) => s === "copied 3 lines")).toHaveLength(1);
});

test("a lost connection is said once, and its return once: not at each try", () => {
  showPane("commands", FULL);
  expect(said()).toBe("");
  const all: (string | undefined)[] = [];
  const now = (connection: string) => {
    act(() => useBoard.setState({ connection } as never));
    all.push(said());
  };
  now("closed");
  now("connecting");
  now("closed");
  now("connecting");
  now("open");
  now("refused");
  expect(all).toEqual([
    "disconnected",
    "disconnected",
    "disconnected",
    "disconnected",
    "connected again",
    "connection refused: open the address the server printed",
  ]);
  // the same words stayed in place through the tries: nothing was said again
  expect(useSaid.getState().n).toBe(3);
});

test("the session's state in the strip is a status region, and nothing that ticks is inside one", () => {
  showPane("commands", FULL);
  const state = document.querySelector(".strip > .strip-state")!;
  expect(screen.getAllByRole("status")).toContain(state);
  // the elapsed time, the offline line and the countdowns change every second: a live
  // region around them would speak every second
  act(() => useBoard.setState({ connection: "closed", lastUpdate: 1 }));
  act(() => useUi.setState({ follow: { main: { paused: true, left: 12 } } }));
  expect(document.querySelector(".strip-offline")).toBeTruthy();
  expect(document.querySelector(".strip-paused")).toBeTruthy();
  for (const ticking of [".strip-time", ".strip-offline", ".strip-paused"])
    for (const el of document.querySelectorAll(ticking))
      expect(el.closest('[role="status"], [aria-live]')).toBeNull();
});

test("a refused address and a refused key are alerts, and the address field says it is invalid", () => {
  showPane("page", FULL);
  const box = screen.getByLabelText("address");
  fireEvent.change(box, { target: { value: "javascript:alert(1)" } });
  fireEvent.submit(box.closest("form")!);
  expect(screen.getByRole("alert").textContent).toMatch(
    /not an http or https address/,
  );
  expect(box.getAttribute("aria-invalid")).toBe("true");
  fireEvent.change(box, { target: { value: "example.com" } });
  expect(box.getAttribute("aria-invalid")).toBeNull();
  reset();
  showPane("commands", FULL);
  key(",");
  fireEvent.click(document.querySelector('[data-key="catch_up"] button')!);
  key("x"); // the commands pane's failures-only key
  expect(screen.getByRole("alert").textContent).toContain("x is failures_only");
});

test("a pane is a region named by its title; the tabs are a named group", () => {
  showPane("commands", FULL);
  const pane = screen.getByRole("region", { name: "Commands" });
  expect(pane.getAttribute("data-view")).toBe("commands");
  const tabs = screen.getByRole("group", { name: "running sessions" });
  expect(tabs.className).toBe("strip-rows");
});

test("the dot for news in a pane has a name", () => {
  render(
    <PaneFrame
      view="not-a-pane"
      size={FULL}
      edge="quiet"
      unread
      pane={{} as never}
    />,
  );
  expect(
    screen.getByRole("img", { name: "new since you last looked" }).className,
  ).toBe("unread-dot");
});

test("the focused pane and the tab on the board say they are the current ones", () => {
  showPane("commands", FULL);
  const pane = screen.getByRole("region", { name: "Commands" });
  expect(pane.getAttribute("aria-current")).toBe("true");
  act(() => useUi.setState({ focused: "another" }));
  expect(pane.getAttribute("aria-current")).toBeNull();
  const home = screen.getByRole("button", { name: "🏠 Home" });
  expect(home.getAttribute("aria-current")).toBeNull();
  act(() => useUi.setState({ home: true }));
  expect(home.getAttribute("aria-current")).toBe("true");
});

test("a divider says which way it lies", () => {
  showPane("commands", FULL);
  act(() =>
    useUi.setState({
      tree: {
        split: "right",
        size: 0.5,
        first: { view: "commands" },
        second: {
          split: "down",
          size: 0.5,
          first: { view: "turns" },
          second: { view: "git" },
        },
      } as never,
    }),
  );
  const lie = screen
    .getAllByRole("separator")
    .map((d) => `${d.className} ${d.getAttribute("aria-orientation")}`);
  expect(lie.sort()).toEqual([
    "divider divider-down horizontal",
    "divider divider-right vertical",
  ]);
});

// a key pressed where the focus is, as a person presses it (the board listens on the
// window; `key` above goes straight there and says nothing about the focus)
const press = (k: string, extra: object = {}) =>
  act(
    () =>
      void fireEvent.keyDown(document.activeElement ?? document.body, {
        key: k,
        ...extra,
      }),
  );

const open = (name: "settings" | "export" | "search" | "help" | "sessions") =>
  act(() => useUi.setState({ screen: name }));

test("a screen is a modal dialog that takes the focus as it opens: itself, or its search field", () => {
  showPane("commands", FULL);
  expect(document.activeElement).toBe(document.body);
  press(",");
  const settings = screen.getByRole("dialog", { name: "Settings" });
  expect(settings.getAttribute("aria-modal")).toBe("true");
  expect(document.activeElement).toBe(settings);
  // the focus is on the dialog, not in a field: the board's keys still act
  press(",");
  expect(screen.queryByRole("dialog")).toBeNull();
  press(",");
  press("s");
  expect(screen.getByRole("dialog", { name: "Sessions" })).toBeTruthy();
  expect(document.activeElement).toBe(screen.getByLabelText("search sessions"));
  press("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
  open("export");
  expect(document.activeElement).toBe(
    screen.getByRole("dialog", { name: "Export" }),
  );
  open("search");
  expect(document.activeElement).toBe(screen.getByLabelText("search words"));
});

test("the help takes the focus too: the screen while it loads, then its filter", async () => {
  showPane("commands", FULL);
  open("help");
  expect(document.activeElement).toBe(
    screen.getByRole("dialog", { name: "Help" }),
  );
  // it loads when first opened, and drawing its pages can pass the default wait under
  // the whole suite's load (Help.test.tsx): the wait ends as soon as it is there
  const filter = await screen.findByLabelText(
    "help filter",
    {},
    { timeout: 10_000 },
  );
  expect(document.activeElement).toBe(filter);
}, 15_000);

test("Tab stays in an open screen, and the focus goes back where it was when the screen closes", () => {
  showPane("commands", FULL);
  const home = screen.getByRole("button", { name: "🏠 Home" });
  home.focus();
  press(",");
  const settings = screen.getByRole("dialog", { name: "Settings" });
  const stops = Array.from(
    settings.querySelectorAll<HTMLElement>("button, input, select"),
  ).filter((el) => !el.hasAttribute("disabled"));
  const first = stops[0];
  const last = stops[stops.length - 1];
  // jsdom moves no focus on Tab: only the two ends, which the screen moves itself, show
  press("Tab", { shiftKey: true });
  expect(document.activeElement).toBe(last);
  press("Tab");
  expect(document.activeElement).toBe(first);
  press("Tab", { shiftKey: true });
  expect(document.activeElement).toBe(last);
  // a browser that left the screen all the same (its Tab skips some controls): back in
  press("Tab");
  act(() => home.focus());
  expect(document.activeElement).toBe(first);
  press("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(home);
});

test("the pane menu is a modal dialog: the focus in its field, Tab kept there, and back where it was after", () => {
  showPane("commands", FULL);
  const home = screen.getByRole("button", { name: "🏠 Home" });
  home.focus();
  press("p", { ctrlKey: true });
  const menu = screen.getByRole("dialog", { name: "Pane menu" });
  expect(menu.getAttribute("aria-modal")).toBe("true");
  const field = screen.getByLabelText("menu filter");
  expect(document.activeElement).toBe(field);
  press("Tab");
  expect(document.activeElement).toBe(field);
  act(() => home.focus());
  expect(document.activeElement).toBe(field);
  press("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(home);
});

const archived = (id: string) => ({
  id,
  started: "2026-11-28T10:00:00Z",
  last_update: null,
  project: "/Users/dev/demo",
  title: `session ${id}`,
  turns: 1,
  cost: null,
  size: 1024,
  kept: false,
  project_kept: false,
});

test("the delete question takes the focus on Cancel, Escape closes it alone, and the focus goes back to the row", () => {
  const t = showPane("commands", FULL);
  press("s");
  act(() =>
    t.push({
      type: "sessions",
      rows: [archived("a"), archived("b")],
    } as ServerFrame),
  );
  const row = (id: string) =>
    document.querySelector(`[data-session="${id}"]`) as HTMLElement;
  const more = (id: string) =>
    within(row(id)).getByRole("button", { name: "more" });
  const ask = () =>
    screen.queryByRole("alertdialog", { name: "delete sessions" });
  const choose = (id: string) => {
    act(() => more(id).focus());
    fireEvent.click(more(id));
    const menu = screen.getByRole("menu", { name: "session menu" });
    expect(document.activeElement).toBe(menu);
    return menu;
  };
  // Escape on the row's menu: the menu goes, the focus is on ⋯ again
  choose("b");
  press("Escape");
  expect(screen.queryByRole("menu")).toBeNull();
  expect(document.activeElement).toBe(more("b"));
  // Delete…: the question, the focus on the safe answer
  choose("b");
  press("4");
  expect(ask()).toBeTruthy();
  expect(document.activeElement).toBe(
    within(ask()!).getByRole("button", { name: "Cancel" }),
  );
  // Escape: the question only
  press("Escape");
  expect(ask()).toBeNull();
  expect(screen.getByRole("dialog", { name: "Sessions" })).toBeTruthy();
  expect(document.activeElement).toBe(more("b"));
  // Cancel: the same
  choose("b");
  press("4");
  fireEvent.click(within(ask()!).getByRole("button", { name: "Cancel" }));
  expect(document.activeElement).toBe(more("b"));
  // Delete: the row is going, the focus is on the list
  choose("b");
  press("4");
  fireEvent.click(within(ask()!).getByRole("button", { name: "Delete" }));
  expect(ask()).toBeNull();
  expect(document.activeElement).toBe(
    screen.getByRole("table", { name: "archived sessions" }),
  );
  // and Escape closes the screen again
  press("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
});

const wait = (ms: number) => act(() => void vi.advanceTimersByTime(ms));

test("the focused pane and the selected entry are said in one live region, after a key or a click only", () => {
  vi.useFakeTimers();
  const t = showPane("commands", FULL);
  act(() =>
    useUi.setState({
      tree: {
        split: "right",
        size: 0.5,
        first: { view: "commands" },
        second: { view: "turns" },
      } as never,
      focused: "f",
    }),
  );
  // there before anything is said, empty: a region that comes with its words is missed
  expect(said()).toBe("");
  // Alt+→: the pane the keys now go to
  press("ArrowRight", { altKey: true });
  expect(said()).toBe(""); // not yet: a held key says its last stop only
  wait(ANNOUNCE_MS);
  expect(said()).toBe("Turns pane");
  press("ArrowLeft", { altKey: true });
  press("ArrowRight", { altKey: true });
  press("ArrowLeft", { altKey: true });
  wait(ANNOUNCE_MS);
  expect(said()).toBe("Commands pane");
  // ↓: the entry now selected, in the words its line shows, cut to 120 characters
  press("ArrowDown");
  wait(ANNOUNCE_MS);
  const line = document.querySelector('.leaf[data-leaf="f"] .selected')!;
  const words = line.textContent!.replace(/\s+/g, " ").trim();
  expect(words.length).toBeGreaterThan(0);
  expect(said()).toBe(words.slice(0, 120));
  expect(said()!.length).toBeLessThanOrEqual(120);
  // a click on a line of the other pane: the pane, then the line
  const turn = document.querySelector<HTMLElement>(
    '.leaf[data-leaf="s"] .turn-line',
  )!;
  fireEvent.mouseDown(turn);
  fireEvent.click(turn);
  wait(ANNOUNCE_MS);
  expect(said()).toBe(
    `Turns pane: ${turn.textContent!.replace(/\s+/g, " ").trim().slice(0, 120)}`,
  );
  // what is said goes after a while, so the same words can be said again
  wait(SAID_MS);
  expect(said()).toBe("");
  // a selection another window made, and a layout that arrives, say nothing
  act(() =>
    t.push({
      type: "select",
      sub: "main",
      turn: 1,
      src: "turns",
      origin: "c2",
    } as ServerFrame),
  );
  act(() => useUi.setState({ focused: "f" }));
  wait(ANNOUNCE_MS);
  expect(said()).toBe("");
});

test("a webhook address that is not saved says so: the field is invalid and described by the reason", () => {
  showPane("commands", FULL);
  press(",");
  const box = screen.getByRole("textbox", { name: /webhook/i });
  expect(box.getAttribute("aria-invalid")).toBeNull();
  expect(screen.queryByRole("alert")).toBeNull();
  fireEvent.change(box, { target: { value: "ftp://x" } });
  fireEvent.blur(box);
  expect(useBoard.getState().settings.webhook_url ?? "").toBe("");
  expect(box.getAttribute("aria-invalid")).toBe("true");
  const why = screen.getByRole("alert");
  expect(why.textContent).toBe(
    "not saved: a webhook address starts with http:// or https://",
  );
  expect(box.getAttribute("aria-describedby")).toBe(why.id);
  // put right and left again: saved, and nothing is wrong any more
  fireEvent.change(box, { target: { value: "https://ntfy.sh/mine" } });
  fireEvent.blur(box);
  expect(useBoard.getState().settings.webhook_url).toBe("https://ntfy.sh/mine");
  expect(box.getAttribute("aria-invalid")).toBeNull();
  expect(box.getAttribute("aria-describedby")).toBeNull();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("a control in Settings is named by the words beside it, not by its key in the settings file", () => {
  showPane("commands", FULL);
  press(",");
  const settings = screen.getByRole("dialog", { name: "Settings" });
  const named = (role: string, name: string) =>
    screen.getByRole(role, { name }).getAttribute("name");
  expect(named("checkbox", "Notify: needs approval")).toBe("notify.approval");
  expect(named("spinbutton", "Catch up after (s)")).toBe(
    "follow_again_seconds",
  );
  expect(named("combobox", "Theme")).toBe("theme");
  expect(named("combobox", "Font (text)")).toBe("font_sans");
  expect(named("spinbutton", "Daily budget (USD, 0: none)")).toBe(
    "budget.day_usd",
  );
  expect(named("textbox", "Webhook URL")).toBe("webhook_url");
  expect(named("checkbox", "Recording (archive and index)")).toBe("recording");
  // two fields in one row: the row's words, then each one's own
  // (it names itself last, by its own aria-label: Testing Library does not follow
  // that, so the name is put together here as the rule for names does)
  const nameOf = (el: Element) =>
    (el.getAttribute("aria-labelledby") ?? "")
      .split(" ")
      .map((id) =>
        id === el.id
          ? el.getAttribute("aria-label")
          : document.getElementById(id)?.textContent,
      )
      .join(" ");
  const quiet = "Quiet hours (local; findings still notify)";
  expect(
    ["notify.quiet_from", "notify.quiet_to"].map((k) =>
      nameOf(settings.querySelector(`[name="${k}"]`)!),
    ),
  ).toEqual([`${quiet} from`, `${quiet} to`]);
  // and none is left with a key for a name, or named by words that are not there
  const missing = (el: Element) =>
    (el.getAttribute("aria-labelledby") ?? "")
      .split(" ")
      .filter(
        (id) =>
          id !== "" &&
          id !== el.id &&
          !document.getElementById(id)?.textContent,
      );
  const keyed = Array.from(
    settings.querySelectorAll("input[name], select[name], textarea[name]"),
  );
  expect(keyed.length).toBeGreaterThan(30);
  expect(
    keyed
      .filter(
        (el) =>
          el.getAttribute("aria-label") === el.getAttribute("name") ||
          !(el.hasAttribute("aria-labelledby") || el.closest("label")) ||
          missing(el).length > 0,
      )
      .map((el) => el.getAttribute("name")),
  ).toEqual([]);
});

test("a key's button in Settings says which action it is for, its key, and that it changes it", () => {
  showPane("commands", FULL);
  press(",");
  const zoom = screen.getByRole("button", {
    name: "zoom the focused pane / back: z, change",
  });
  expect(zoom.textContent).toBe("z");
  expect(zoom.closest("[data-key]")?.getAttribute("data-key")).toBe("zoom");
  // none is named by its key alone
  const buttons = Array.from(
    document.querySelectorAll(".keys-editor td button:not(.key-default)"),
  );
  expect(buttons.length).toBeGreaterThan(30);
  expect(
    buttons.filter(
      (b) => !/^.+: .+, change$/.test(b.getAttribute("aria-label") ?? ""),
    ),
  ).toEqual([]);
  // waiting for the new key, it says that
  fireEvent.click(zoom);
  expect(
    screen.getByRole("button", {
      name: "zoom the focused pane / back: press a key…",
    }).textContent,
  ).toBe("press a key…");
  press("q");
  expect(
    screen.getByRole("button", {
      name: "zoom the focused pane / back: q, change",
    }),
  ).toBeTruthy();
  // back to its default: named for what it does to which action
  expect(
    screen.getByRole("button", {
      name: "zoom the focused pane / back: default (z)",
    }),
  ).toBeTruthy();
});

const run = (call_id: string, more: object): ServerFrame =>
  ({
    type: "state",
    sub: "main",
    slice: "tests",
    delta: {
      op: "upsert",
      key: call_id,
      value: {
        call_id,
        turn: 9,
        seq: 900,
        command: "cargo test",
        framework: "cargo",
        passed: 0,
        failed: 0,
        skipped: 0,
        errors: 0,
        failing: [],
        parsed: false,
        ok: true,
        is_error: false,
        ...more,
      },
    },
  }) as ServerFrame;

test("the trend of test runs says each run's result in words, not only in green and red", () => {
  showPane("tests", FULL, [
    run("failed", { ok: false, is_error: true, exit_code: 2, seq: 901 }),
    run("unknown", { ok: null, command: "cargo test | tail -5", seq: 902 }),
  ]);
  expect(
    screen.getByRole("img", {
      name: "recent runs: passed, failed, not known",
    }).className,
  ).toBe("trend");
});

test("the focus does not go back into a pane the board's focus has left: its field would take the next pane's keys", () => {
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({
    tree: {
      split: "right",
      size: 0.5,
      first: { view: "page", id: "l1" },
      second: { view: "commands", id: "l2" },
    } as never,
    focused: "l1",
  });
  render(<Shell sizes={{ f: FULL, s: FULL }} />);
  const address = screen.getByLabelText("address");
  act(() => address.focus());
  // Ctrl+p acts from a one-line field; closed with Escape, the focus is in it again
  press("p", { ctrlKey: true });
  expect(document.activeElement).toBe(screen.getByLabelText("menu filter"));
  press("Escape");
  expect(document.activeElement).toBe(address);
  // closed by an action that moved the board's focus to another pane (Add pane…): not
  press("p", { ctrlKey: true });
  act(() => useUi.setState({ focused: "l2", menu: false }));
  expect(address.isConnected).toBe(true);
  expect(document.activeElement).toBe(document.body);
});
