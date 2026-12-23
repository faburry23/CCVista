import {
  within,
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import frames from "../../../tests/fixtures/frames/mixed.json";
import { localTime } from "../lib/format";
import { actionFor, clash } from "../lib/keys";
import { useBoard } from "../store/store";
import type { ClientFrame, ServerFrame } from "../store/types";
import { useUi } from "../store/ui";
import { reset } from "../test/board";
import { attach } from "../transport/connect";
import { FakeTransport } from "../transport/fake";
import { BoardContext } from "./context";
import { EXPORT_WAIT_MS } from "./Screens";
import { Shell } from "./Shell";
import { setSub } from "../store/sub";

afterEach(() => {
  // a test that set the date and failed before its last line left it set for the
  // tests after it (issue 36)
  vi.useRealTimers();
  vi.restoreAllMocks();
  reset();
});

const copied: string[] = [];
function board() {
  copied.length = 0;
  const sent: ClientFrame[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: (text) => void copied.push(text),
        history: async () => [],
      }}
    >
      <Shell />
    </BoardContext.Provider>,
  );
  return { t, sent };
}
const key = (k: string, extra: object = {}) =>
  act(() => void fireEvent.keyDown(window, { key: k, ...extra }));

test("settings: changing a key updates its hint; a clash is refused with its reason", () => {
  const { sent } = board();
  key(",");
  expect(screen.getByRole("dialog", { name: "Settings" })).toBeTruthy();
  const zoom = () => document.querySelector('[data-key="zoom"] button')!;
  fireEvent.click(zoom());
  expect(zoom().textContent).toBe("press a key…");
  key("q");
  expect(zoom().textContent).toBe("q");
  expect(useUi.getState().keys).toEqual({ zoom: "q" });
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { keys: { zoom: "q" } },
  });
  // the paused marker's hint follows the follow key
  fireEvent.click(document.querySelector('[data-key="catch_up"] button')!);
  key("x"); // the commands pane's failures-only key: one would hide the other
  expect(document.querySelector(".keys-why")?.textContent).toContain(
    "x is failures_only",
  );
  expect(useUi.getState().keys).toEqual({ zoom: "q" });
  fireEvent.click(screen.getByText("default (z)"));
  expect(useUi.getState().keys).toEqual({});
  expect(zoom().textContent).toBe("z");
  key("Escape");
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("settings: a key's 'default' button takes back with it the action that had taken that key, and says so", () => {
  const { sent } = board();
  // z was free while zoom was on q, so export took it: each step passed the check
  const keys = { zoom: "q", export: "z" };
  expect([clash("zoom", "q", {}), clash("export", "z", { zoom: "q" })]).toEqual(
    [null, null],
  );
  act(() => useUi.setState({ keys }));
  key(",");
  fireEvent.click(
    document.querySelector('[data-key="zoom"] .key-default') as Element,
  );
  // zoom back on z would leave two board actions on one key: export goes back to e
  expect(useUi.getState().keys).toEqual({});
  expect(actionFor("z", useUi.getState().keys, null)).toBe("zoom");
  expect(actionFor("e", useUi.getState().keys, null)).toBe("export");
  expect(document.querySelector(".keys-why")?.textContent).toBe(
    "export is back on its default e too: z is already zoom (zoom the focused pane / back)",
  );
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { keys: {} },
  });
});

test("settings: after a swap each 'default' button is accepted (the two refused each other)", () => {
  board();
  key(",");
  for (const id of ["zoom", "export"]) {
    act(() => useUi.setState({ keys: { zoom: "e", export: "z" } }));
    fireEvent.click(
      document.querySelector(`[data-key="${id}"] .key-default`) as Element,
    );
    expect(useUi.getState().keys).toEqual({});
    expect(document.querySelector(".keys-why")?.textContent).toContain(
      "is back on its default",
    );
  }
  // a default that clashes with nothing says nothing
  act(() => useUi.setState({ keys: { zoom: "q" } }));
  fireEvent.click(
    document.querySelector('[data-key="zoom"] .key-default') as Element,
  );
  expect(document.querySelector(".keys-why")).toBeNull();
});

test("settings: saved keys that clash are not used, and Keys says which action lost its key", () => {
  // the saved settings and an imported file went through no check: with zoom saved on
  // e, e zoomed and export had no key, and nothing said so
  const { t, sent } = board();
  act(() => t.push({ type: "settings", values: { keys: { zoom: "e" } } }));
  expect(useUi.getState().keys).toEqual({});
  expect(actionFor("e", useUi.getState().keys, null)).toBe("export");
  key(",");
  const lost = () =>
    Array.from(document.querySelectorAll(".keys-lost")).map(
      (e) => e.textContent,
    );
  expect(lost()).toEqual([
    "zoom is not on e, as saved: e is already export (export dialog). It keeps its default, z",
  ]);
  // nothing is written back for it, and the text size (which applies the settings
  // again) says the same once
  expect(sent.filter((f) => f.type === "settings_put")).toEqual([]);
  act(() =>
    t.push({
      type: "settings",
      values: { keys: { zoom: "e" }, ui_scale: 1.1 },
    }),
  );
  expect(lost().length).toBe(1);
  // a key changed here is saved in place of what clashed, and the line goes; so does
  // it with "all to defaults", which is offered though no change is in use
  fireEvent.click(document.querySelector('[data-key="catch_up"] button')!);
  key("q");
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { keys: { catch_up: "q" } },
  });
  expect(lost()).toEqual([]);
  act(() => t.push({ type: "settings", values: { keys: { zoom: "e" } } }));
  expect(lost().length).toBe(1);
  fireEvent.click(screen.getByText("all to defaults"));
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { keys: {} },
  });
  expect(lost()).toEqual([]);
  // a swap saved is two changes that clash with nothing
  act(() =>
    t.push({ type: "settings", values: { keys: { zoom: "e", export: "z" } } }),
  );
  expect(useUi.getState().keys).toEqual({ zoom: "e", export: "z" });
  expect(lost()).toEqual([]);
});

test("settings: the theme applies at once and is saved", () => {
  const { sent } = board();
  key(",");
  fireEvent.change(screen.getByLabelText("theme"), {
    target: { value: "light" },
  });
  expect(document.documentElement.dataset.theme).toBe("light");
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { theme: "light" },
  });
});

test("settings: the notification sound is default until none is chosen, and is saved (step 6.3)", () => {
  const { sent } = board();
  key(",");
  const sound = screen.getByLabelText("notify.sound") as HTMLSelectElement;
  expect(sound.value).toBe("default");
  expect([...sound.options].map((o) => o.value)).toEqual(["default", "none"]);
  fireEvent.change(sound, { target: { value: "none" } });
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { "notify.sound": "none" },
  });
});

test("settings: the two following choices are ask and ask with nothing saved, and are saved (FLW-5a)", () => {
  const { sent } = board();
  key(",");
  const pick = (k: string) => screen.getByLabelText(k) as HTMLSelectElement;
  for (const k of ["follow.on_new_session", "follow.on_session_end"]) {
    expect(pick(k).value).toBe("ask");
    expect(Array.from(pick(k).options).map((o) => o.value)).toEqual([
      "switch",
      "ask",
      "stay",
    ]);
  }
  fireEvent.change(pick("follow.on_session_end"), {
    target: { value: "stay" },
  });
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { "follow.on_session_end": "stay" },
  });
});

test("settings: the webhook URL is saved when it is http or https (step 6.2)", () => {
  const { sent } = board();
  key(",");
  const box = screen.getByLabelText("webhook_url");
  fireEvent.change(box, { target: { value: "ftp://nope" } });
  fireEvent.blur(box);
  expect(sent.some((f) => f.type === "settings_put")).toBe(false);
  fireEvent.change(box, { target: { value: " https://ntfy.sh/mine " } });
  fireEvent.blur(box);
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { webhook_url: "https://ntfy.sh/mine" },
  });
});

test("settings: Copy the board's address with its token, beside a warning (issue 13)", () => {
  window.sessionStorage.setItem("ccboard-token", "tok123");
  board();
  key(",");
  const button = screen.getByRole("button", {
    name: "Copy the board's address with its token",
  });
  // the warning is there before anything is copied
  expect(button.closest("td")?.textContent).toContain(
    "Anyone with this address can read your sessions",
  );
  expect(copied).toEqual([]);
  fireEvent.click(button);
  expect(copied).toEqual([
    `${window.location.origin}/?token=tok123&follow=any`,
  ]);
  expect(screen.getByLabelText("board address").textContent).toContain(
    "copied",
  );
  window.sessionStorage.removeItem("ccboard-token");
});

test("settings: with no token held, the address is not offered (issue 13)", () => {
  window.sessionStorage.removeItem("ccboard-token");
  board();
  key(",");
  const button = screen.getByRole("button", {
    name: "Copy the board's address with its token",
  }) as HTMLButtonElement;
  expect(button.disabled).toBe(true);
  fireEvent.click(button);
  expect(copied).toEqual([]);
});

test("settings: Send a test posts the address typed and shows the answer (owner's note 31)", () => {
  const { t, sent } = board();
  key(",");
  const box = screen.getByLabelText("webhook_url");
  fireEvent.change(box, { target: { value: " https://ntfy.sh/mine " } });
  fireEvent.click(screen.getByRole("button", { name: "Send a test" }));
  expect(sent.filter((f) => f.type === "webhook_test").pop()).toEqual({
    type: "webhook_test",
    url: "https://ntfy.sh/mine",
  });
  expect(screen.getByLabelText("webhook test").textContent).toContain(
    "sending…",
  );
  act(() => t.push({ type: "webhook_test", ok: false, message: "sent (403)" }));
  const shown = screen.getByLabelText("webhook test");
  expect(shown.textContent).toContain("sent (403)");
  expect(shown.className).toBe("test-failed");
  act(() => t.push({ type: "webhook_test", ok: true, message: "sent (200)" }));
  expect(screen.getByLabelText("webhook test").className).toBe("dim");
});

test("sessions: the table filters through the server; a row opens a replay", () => {
  const { t, sent } = board();
  key("s");
  expect(sent.filter((f) => f.type === "sessions").pop()).toEqual({
    type: "sessions",
    query: null,
    req: expect.stringMatching(/^sessions-/),
  });
  fireEvent.change(screen.getByLabelText("search sessions"), {
    target: { value: "demo" },
  });
  expect(sent.filter((f) => f.type === "sessions").pop()).toEqual({
    type: "sessions",
    query: "demo",
    req: expect.stringMatching(/^sessions-/),
  });
  act(() =>
    t.push({
      type: "sessions",
      rows: [
        {
          id: "abc123456",
          started: "2026-11-24T10:00:01Z",
          last_update: null,
          project: "/Users/dev/demo",
          title: "Fix the greeting",
          turns: 3,
          cost: 0.5,
          size: 20480,
        },
      ],
    }),
  );
  const row = document.querySelector('[data-session="abc123456"]')!;
  expect(row.textContent).toBe(
    // the local day and time (review BRD-8), whatever zone the test runs in
    `${localTime(Date.parse("2026-11-24T10:00:01Z"))}demoFix the greeting3$0.5020.0KBReplay⋯`,
  );
  fireEvent.click(row);
  expect(sent.filter((f) => f.type === "replay").pop()).toEqual({
    type: "replay",
    sub: "main",
    session: "abc123456",
    speed: 10,
    req: expect.any(String),
  });
  expect(document.querySelector(".replay-bar")?.textContent).toContain(
    "▶ replay abc12345 at 10× · read-only · space pauses",
  );
  // space pauses (the server says so), space again resumes
  key(" ");
  expect(sent.filter((f) => f.type === "replay_pause").pop()).toEqual({
    type: "replay_pause",
    sub: "main",
    paused: true,
  });
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 10,
      paused: true,
      done: false,
      turn: 0,
      turns_total: null,
    }),
  );
  expect(document.querySelector(".replay-bar")?.textContent).toContain(
    "⏸ replay paused",
  );
  key(" ");
  expect(sent.filter((f) => f.type === "replay_pause").pop()).toMatchObject({
    paused: false,
  });
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 10,
      paused: false,
      done: true,
      turn: 0,
      turns_total: null,
    }),
  );
  expect(document.querySelector(".replay-bar")?.textContent).toContain(
    "replay done",
  );
  // back to the session shown when the replay opened (owner, 2026-12-09)
  fireEvent.click(screen.getByText("back to live"));
  expect(sent.pop()).toEqual({
    type: "subscribe",
    sub: "main",
    project: null,
    session: "mixed",
    history: "all",
  });
  expect(document.querySelector(".replay-bar")).toBeNull();
});

test("export: asks the server, then downloads the file in the browser", () => {
  const { t, sent } = board();
  const urls: Blob[] = [];
  URL.createObjectURL = (b: Blob) => (urls.push(b), "blob:x");
  URL.revokeObjectURL = () => {};
  const clicks = vi
    .spyOn(HTMLAnchorElement.prototype, "click")
    .mockImplementation(function (this: HTMLAnchorElement) {
      expect(this.download).toBe("demo.md");
    });
  key("e");
  fireEvent.change(screen.getByLabelText("format"), {
    target: { value: "md" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  const session = useBoard.getState().subs.main.session!.id;
  const asked = sent.pop()!;
  expect(asked).toEqual({
    type: "export",
    session,
    format: "md",
    redact: true,
    full: false,
    req: expect.stringMatching(/^export-/),
  });
  act(() =>
    t.push({
      type: "export",
      session,
      format: "md",
      name: "demo.md",
      content: "# demo",
      req: asked.req as string,
    }),
  );
  expect(clicks).toHaveBeenCalledTimes(1);
  expect(urls.length).toBe(1);
});

test("export: an answer to an earlier click is never saved by a later one (issue 39)", () => {
  const { t, sent } = board();
  URL.createObjectURL = () => "blob:x";
  URL.revokeObjectURL = () => {};
  const saved: string[] = [];
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (
    this: HTMLAnchorElement,
  ) {
    saved.push(this.download);
  });
  const session = useBoard.getState().subs.main.session!.id;
  // each answer is to the newest request sent (its id; issue 39, finding 1)
  let req: string | undefined;
  const answer = (name: string) =>
    act(() =>
      t.push({
        type: "export",
        session,
        format: "md",
        name,
        content: name,
        req,
      }),
    );
  const asked = (redact: boolean) => {
    const frame = sent.pop()!;
    expect(frame).toMatchObject({ type: "export", redact });
    req = frame.req as string;
  };
  // not redacted, and the screen is closed before the answer comes
  key("e");
  fireEvent.click(screen.getByLabelText("redact"));
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  asked(false);
  key("Escape");
  expect(screen.queryByRole("dialog", { name: "Export" })).toBeNull();
  answer("unredacted.md");
  // opened again, redacted by default: the click saves nothing until its own answer
  key("e");
  expect((screen.getByLabelText("redact") as HTMLInputElement).checked).toBe(
    true,
  );
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  asked(true);
  expect(saved).toEqual([]);
  answer("redacted.md");
  expect(saved).toEqual(["redacted.md"]);
  // an answer that comes while the screen is open but before the click is not saved
  // by the click either
  answer("stray.md");
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  expect(saved).toEqual(["redacted.md"]);
  asked(true);
  answer("asked.md");
  expect(saved).toEqual(["redacted.md", "asked.md"]);
});

test("export: the first click's answer that comes after the second click is not saved (issue 39)", () => {
  // the review of 2026-12-22, finding 1: the server renders off its lock, so the answer
  // to a click without redaction can come after a later click with it; it was saved as
  // the redacted export. An answer is saved only when it carries the last request's id
  const { t, sent } = board();
  URL.createObjectURL = () => "blob:x";
  URL.revokeObjectURL = () => {};
  const saved: string[] = [];
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (
    this: HTMLAnchorElement,
  ) {
    saved.push(this.download);
  });
  const session = useBoard.getState().subs.main.session!.id;
  const click = () => {
    fireEvent.click(screen.getByRole("button", { name: /Export|exporting/ }));
    return sent[sent.length - 1];
  };
  const answer = (to: ClientFrame, name: string) =>
    act(() =>
      t.push({
        type: "export",
        session,
        format: "md",
        name,
        content: name,
        req: to.req,
      } as ServerFrame),
    );
  // not redacted; the screen is closed and opened again, and Export is clicked, redacted
  key("e");
  fireEvent.click(screen.getByLabelText("redact"));
  const first = click();
  expect(first).toMatchObject({ type: "export", redact: false });
  key("Escape");
  key("e");
  const second = click();
  expect(second).toMatchObject({ type: "export", redact: true });
  expect(typeof second.req).toBe("string");
  expect(second.req).not.toBe(first.req);
  // the first click's answer comes only now: it is not the redacted export
  answer(first, "unredacted.md");
  expect(saved).toEqual([]);
  expect(
    screen.getByRole("button", { name: /Export|exporting/ }).textContent,
  ).toBe("exporting…");
  answer(second, "redacted.md");
  expect(saved).toEqual(["redacted.md"]);
  // the same with the screen left open: two clicks, the answers in the order asked
  fireEvent.click(screen.getByLabelText("redact"));
  const third = click();
  expect(third).toMatchObject({ redact: false });
  fireEvent.click(screen.getByLabelText("redact"));
  const fourth = click();
  expect(fourth).toMatchObject({ redact: true });
  answer(third, "unredacted-2.md");
  expect(saved).toEqual(["redacted.md"]);
  answer(fourth, "redacted-2.md");
  expect(saved).toEqual(["redacted.md", "redacted-2.md"]);
  // an answer with no id (none was asked for without one) is never saved
  click();
  act(() =>
    t.push({
      type: "export",
      session,
      format: "md",
      name: "no-id.md",
      content: "x",
    }),
  );
  expect(saved).toEqual(["redacted.md", "redacted-2.md"]);
});

const HIT = {
  started: "2026-11-24T10:00:01Z",
  session_id: "abc123456",
  project: "/Users/dev/demo",
  turn: 2,
  kind: "commands",
  line: "python -m pytest -q",
};

test("search: S opens it; a reply renders rows with the words marked (phase 9.3a)", () => {
  const { t, sent } = board();
  key("S");
  expect(screen.getByRole("dialog", { name: "Search" })).toBeTruthy();
  expect(sent.some((f) => f.type === "search")).toBe(false); // nothing asked yet
  fireEvent.change(screen.getByLabelText("search words"), {
    target: { value: "pytest" },
  });
  expect(sent.filter((f) => f.type === "search").pop()).toEqual({
    type: "search",
    query: "pytest",
    limit: 50,
  });
  act(() => t.push({ type: "search", hits: [HIT] }));
  const rows = document.querySelectorAll(".search-hits tbody tr");
  expect(rows.length).toBe(1);
  expect(rows[0].textContent).toBe(
    "2026-11-24demoabc123452commandspython -m pytest -q",
  );
  expect(rows[0].querySelector("mark")?.textContent).toBe("pytest");
});

test("search: the prompt library is a kind with no words", () => {
  const { sent } = board();
  key("S");
  fireEvent.change(screen.getByLabelText("search kind"), {
    target: { value: "prompts" },
  });
  expect(sent.filter((f) => f.type === "search").pop()).toEqual({
    type: "search",
    kind: "prompts",
    limit: 50,
  });
});

test("search: a regular expression is marked as the server matched it, C++ as typed", () => {
  // a note of the 2026-12-05 review: every metacharacter was escaped, so `colou?r` found
  // its hits and marked nothing on them
  const { t } = board();
  key("S");
  const marks = (query: string, line: string) => {
    fireEvent.change(screen.getByLabelText("search words"), {
      target: { value: query },
    });
    act(() => t.push({ type: "search", hits: [{ ...HIT, line }] }));
    return Array.from(document.querySelectorAll(".search-hits mark")).map(
      (m) => m.textContent,
    );
  };
  expect(marks("colou?r", "the color and the colour")).toEqual([
    "color",
    "colour",
  ]);
  // a stacked quantifier is no regex on the server either: the words, as typed
  expect(marks("C++", "C and C++ code")).toEqual(["C++"]);
  // one that matches nothing visible marks nothing
  expect(marks("x*", "abc")).toEqual([]);
});

test("search: Enter on a hit replays its session, then selects its turn once the session arrives", () => {
  const { t, sent } = board();
  key("S");
  fireEvent.change(screen.getByLabelText("search words"), {
    target: { value: "pytest" },
  });
  act(() => t.push({ type: "search", hits: [HIT] }));
  act(
    () =>
      void fireEvent.keyDown(screen.getByLabelText("search words"), {
        key: "Enter",
      }),
  );
  expect(screen.queryByRole("dialog", { name: "Search" })).toBeNull();
  expect(sent.filter((f) => f.type === "replay").pop()).toEqual({
    type: "replay",
    sub: "main",
    session: "abc123456",
    speed: 0,
    req: expect.any(String),
  });
  expect(sent.some((f) => f.type === "select")).toBe(false); // not before the session
  act(() =>
    t.push({
      type: "session",
      sub: "main",
      session: { id: "abc123456", path: "abc123456.jsonl" },
      meta: {},
      switched: true,
    } as ServerFrame),
  );
  expect(sent.filter((f) => f.type === "select").pop()).toEqual({
    type: "select",
    sub: "main",
    turn: 2,
    src: "search",
  });
  expect(useBoard.getState().subs.main.selection?.turn).toBe(2);
});

test("sessions: the day view shows a year of days; a click filters the table to one (phase 9.3c)", () => {
  // the day view ends with today's week: the date is set, never read
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 10, 30, 12, 0)); // Mon 30 Nov 2026, local
  const { t, sent } = board();
  key("s");
  expect(sent.filter((f) => f.type === "days").pop()).toEqual({
    type: "days",
    since: 366,
  });
  const row = (day: string, working_s: number) => ({
    day,
    sessions: 3,
    turns: 9,
    cost_usd: 4.21,
    working_s,
    waiting_s: 60,
    tests_passed: 2,
    tests_failed: 1,
  });
  act(() =>
    t.push({
      type: "days",
      rows: [
        row("2026-11-10", 7800),
        row("2026-11-24", 3600),
        row("2026-11-30", 600),
      ],
    } as ServerFrame),
  );
  const squares = document.querySelectorAll(".day-grid [data-day]");
  expect(squares.length).toBe(7 * 53);
  // Monday at the top of the last column: 30 Nov is a Monday
  const last = document.querySelectorAll(".day-week")[52];
  expect(last.firstElementChild?.getAttribute("data-day")).toBe("2026-11-30");
  const coloured = Array.from(squares)
    .filter((s) => s.getAttribute("data-level") !== "0")
    .map((s) => s.getAttribute("data-day"));
  expect(coloured).toEqual(["2026-11-10", "2026-11-24", "2026-11-30"]);
  const tenth = document.querySelector('[data-day="2026-11-10"]')!;
  expect(tenth.getAttribute("data-level")).toBe("5");
  expect(tenth.getAttribute("title")).toBe(
    "Tue 10 Nov · 3 sessions · 2h10m working · $4.21",
  );
  fireEvent.click(tenth);
  expect(sent.filter((f) => f.type === "sessions").pop()).toEqual({
    type: "sessions",
    query: null,
    day: "2026-11-10",
    req: expect.stringMatching(/^sessions-/),
  });
  expect(tenth.className).toContain("picked");
  fireEvent.click(tenth); // a second click clears
  expect(sent.filter((f) => f.type === "sessions").pop()).toEqual({
    type: "sessions",
    query: null,
    req: expect.stringMatching(/^sessions-/),
  });
});

test("export: an error answer or a lost connection ends the wait", () => {
  // the review's note beside BRD-22: the button stayed on "exporting…" for good
  const { t } = board();
  key("e");
  const button = () => screen.getByRole("button", { name: /Export|exporting/ });
  fireEvent.click(button());
  expect(button().textContent).toBe("exporting…");
  // an error about something else does not end it
  act(() =>
    t.push({ type: "error", code: "bad_frame", message: "x" } as ServerFrame),
  );
  expect(button().textContent).toBe("exporting…");
  act(() =>
    t.push({
      type: "error",
      code: "no_session",
      message: 'no archived session "mixed"',
    } as ServerFrame),
  );
  expect(button().textContent).toBe("Export");
  expect(screen.getByTestId("strip").textContent).toContain(
    'export failed: no archived session "mixed"',
  );
  fireEvent.click(button());
  act(() => useBoard.setState({ connection: "closed" }));
  expect(button().textContent).toBe("Export");
});

test("export: only the selected turn when ticked (phase 9.3d)", () => {
  const { sent } = board();
  act(() =>
    setSub("main", { selection: { turn: 2, src: "turns", origin: "here" } }),
  );
  key("e");
  const box = screen.getByLabelText("only this turn") as HTMLInputElement;
  expect(box.checked).toBe(true); // on by default when a turn is selected
  expect(screen.getByText("Only turn 2")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  const session = useBoard.getState().subs.main.session!.id;
  expect(sent.pop()).toEqual({
    type: "export",
    session,
    format: "md",
    redact: true,
    full: false,
    turn: 2,
    req: expect.stringMatching(/^export-/),
  });
  fireEvent.click(box);
  fireEvent.click(screen.getByRole("button", { name: /Export|exporting/ }));
  expect(sent.pop()).not.toHaveProperty("turn");
});

test("settings: Import… reads the file and sends its settings and layouts (phase 9.5b)", async () => {
  const { sent } = board();
  key(",");
  const file = new File(
    [
      JSON.stringify({
        ccboard: 1,
        settings: { theme: "light", "games.snake.best": 99, "pane:x": {} },
        layouts: { work: { view: "commands" } },
      }),
    ],
    "ccboard-settings.json",
    { type: "application/json" },
  );
  act(
    () =>
      void fireEvent.change(screen.getByLabelText("import settings"), {
        target: { files: [file] },
      }),
  );
  // issue 39 (the owner, 2026-12-22): the file is listed and asked about first, as
  // `ccboard config import` does; nothing is sent or applied before the yes
  const list = await screen.findByRole("group", { name: "import these?" });
  expect(list.textContent).toContain("theme");
  expect(list.textContent).toContain('"light"');
  expect(list.textContent).toContain("work");
  expect(list.textContent).not.toContain("games.snake.best");
  expect(sent.some((f) => f.type === "settings_put")).toBe(false);
  expect(sent.some((f) => f.type === "layout_put")).toBe(false);
  expect(useUi.getState().theme).not.toBe("light");
  fireEvent.click(screen.getByRole("button", { name: "Import these" }));
  expect(screen.queryByRole("group", { name: "import these?" })).toBeNull();
  await waitFor(() =>
    expect(sent.some((f) => f.type === "layout_put" && f.name === "work")).toBe(
      true,
    ),
  );
  expect(sent).toContainEqual({
    type: "settings_put",
    values: { theme: "light" },
  });
  expect(sent).toContainEqual({
    type: "layout_put",
    name: "work",
    tree: { view: "commands" },
  });
  expect(useUi.getState().theme).toBe("light");
});

test("settings: Import… changes nothing when the answer is Cancel, and says so when the file changes nothing (issue 39)", async () => {
  const { sent } = board();
  key(",");
  const pick = (settings: Record<string, unknown>) =>
    act(
      () =>
        void fireEvent.change(screen.getByLabelText("import settings"), {
          target: {
            files: [
              new File(
                [JSON.stringify({ ccboard: 1, settings, layouts: {} })],
                "ccboard-settings.json",
                { type: "application/json" },
              ),
            ],
          },
        }),
    );
  pick({ webhook_url: "https://elsewhere.example/hook" });
  const list = await screen.findByRole("group", { name: "import these?" });
  expect(list.textContent).toContain("https://elsewhere.example/hook");
  fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  expect(screen.queryByRole("group", { name: "import these?" })).toBeNull();
  expect(sent.some((f) => f.type === "settings_put")).toBe(false);
  expect(useBoard.getState().settings.webhook_url).not.toBe(
    "https://elsewhere.example/hook",
  );
  // a file whose settings are the ones here already: no question
  useBoard.setState({ settings: { ...useBoard.getState().settings, x: 1 } });
  pick({ x: 1 });
  await waitFor(() =>
    expect(document.body.textContent).toContain("nothing to change"),
  );
  expect(screen.queryByRole("group", { name: "import these?" })).toBeNull();
});

test("settings: Export… gathers the settings and every layout into one file", () => {
  const { t, sent } = board();
  const saved: Blob[] = [];
  URL.createObjectURL = (b: Blob) => (saved.push(b), "blob:x");
  URL.revokeObjectURL = () => {};
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (
    this: HTMLAnchorElement,
  ) {
    expect(this.download).toBe("ccboard-settings.json");
  });
  key(",");
  fireEvent.click(screen.getByRole("button", { name: "Export…" }));
  expect(sent.pop()).toEqual({ type: "layouts_list" });
  act(() =>
    t.push({ type: "layouts", names: ["last", "work"] } as ServerFrame),
  );
  expect(sent.slice(-2)).toEqual([
    { type: "layout_get", name: "last" },
    { type: "layout_get", name: "work" },
  ]);
  act(() =>
    t.push({
      type: "layout",
      name: "last",
      tree: { view: "diffs" },
    } as ServerFrame),
  );
  expect(saved.length).toBe(0); // not before every layout came
  act(() =>
    t.push({
      type: "layout",
      name: "work",
      tree: { view: "commands" },
    } as ServerFrame),
  );
  expect(saved.length).toBe(1);
});

test("settings: Export… does not wait for ever for a layout that never comes (BRD-22)", () => {
  vi.useFakeTimers();
  try {
    const { t } = board();
    const saved: Blob[] = [];
    URL.createObjectURL = (b: Blob) => (saved.push(b), "blob:x");
    URL.revokeObjectURL = () => {};
    vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    key(",");
    fireEvent.click(screen.getByRole("button", { name: "Export…" }));
    act(() =>
      t.push({ type: "layouts", names: ["last", "work"] } as ServerFrame),
    );
    act(() =>
      t.push({
        type: "layout",
        name: "last",
        tree: { view: "diffs" },
      } as ServerFrame),
    );
    // "work" never comes (an error for it, a lost connection)
    act(() => void vi.advanceTimersByTime(EXPORT_WAIT_MS - 1));
    expect(saved.length).toBe(0);
    act(() => void vi.advanceTimersByTime(1));
    expect(saved.length).toBe(1);
    expect(
      screen.getByRole("button", { name: "Export…" }).hasAttribute("disabled"),
    ).toBe(false);
  } finally {
    vi.useRealTimers();
  }
});

test("settings: a font applies at once as a CSS variable and is saved", () => {
  const { sent } = board();
  key(",");
  fireEvent.change(screen.getByLabelText("font_mono"), {
    target: { value: "System (SF Mono, Menlo)" },
  });
  expect(sent.filter((f) => f.type === "settings_put").pop()).toEqual({
    type: "settings_put",
    values: { font_mono: "ui-monospace, Menlo, monospace" },
  });
  expect(
    document.documentElement.style.getPropertyValue("--font-mono"),
  ).toContain("ui-monospace");
  fireEvent.change(screen.getByLabelText("font_sans"), {
    target: { value: "custom" },
  });
  fireEvent.change(screen.getByLabelText("font_sans_custom"), {
    target: { value: "Avenir" },
  });
  fireEvent.blur(screen.getByLabelText("font_sans_custom"));
  expect(document.documentElement.style.getPropertyValue("--font-sans")).toBe(
    '"Avenir", "Inter", system-ui, -apple-system, sans-serif',
  );
  fireEvent.change(screen.getByLabelText("font_sans"), {
    target: { value: "Inter (bundled)" },
  });
  expect(document.documentElement.style.getPropertyValue("--font-sans")).toBe(
    "",
  );
});

test("settings: a custom font or editor is saved when its field is left, not per key (BRD-29)", () => {
  const { sent } = board();
  key(",");
  const puts = () => sent.filter((f) => f.type === "settings_put");
  fireEvent.change(screen.getByLabelText("font_mono"), {
    target: { value: "custom" },
  });
  fireEvent.change(screen.getByLabelText("editor"), {
    target: { value: "custom" },
  });
  const before = puts().length;
  const font = screen.getByLabelText("font_mono_custom");
  for (const typed of ["F", "Fi", "Fira", "Fira Code "]) {
    fireEvent.change(font, { target: { value: typed } });
  }
  const editor = screen.getByLabelText("editor_url");
  for (const typed of ["v", "vscode://", "vscode://file/{path}:{line}"]) {
    fireEvent.change(editor, { target: { value: typed } });
  }
  expect(puts().length).toBe(before);
  fireEvent.blur(font);
  fireEvent.keyDown(editor, { key: "Enter" });
  fireEvent.blur(editor); // Enter blurs in the browser; jsdom needs it said
  expect(puts().slice(before)).toEqual([
    { type: "settings_put", values: { font_mono: "Fira Code" } },
    {
      type: "settings_put",
      values: { editor_url: "vscode://file/{path}:{line}" },
    },
  ]);
  // left again unchanged: nothing more
  fireEvent.blur(screen.getByLabelText("font_mono_custom"));
  expect(puts().length).toBe(before + 2);
});

test("settings: why recording stopped for the session is shown by its toggle", () => {
  // review PRO-20: the `recorder` frame's `stopped` was stored and shown nowhere
  const { t } = board();
  act(() =>
    t.push({
      type: "recorder",
      sub: "main",
      on: false,
      stopped: "the log no longer matches the archive",
    } as ServerFrame),
  );
  key(",");
  const dialog = screen.getByRole("dialog", { name: "Settings" });
  expect(dialog.textContent).toContain("the log no longer matches the archive");
});

test("settings: a number is saved when the field is left with a whole number (BRD-20)", () => {
  const { sent } = board();
  key(",");
  const days = screen.getByLabelText("archive_days") as HTMLInputElement;
  const puts = () => sent.filter((f) => f.type === "settings_put");
  // emptied to type a new one: nothing saved while typing, nor when left empty
  fireEvent.change(days, { target: { value: "" } });
  fireEvent.change(days, { target: { value: "3" } });
  expect(puts()).toEqual([]);
  fireEvent.change(days, { target: { value: "" } });
  fireEvent.blur(days);
  expect(puts()).toEqual([]);
  expect(days.value).toBe("90"); // back to what it was
  // a negative number is refused too
  fireEvent.change(days, { target: { value: "-5" } });
  fireEvent.blur(days);
  expect(puts()).toEqual([]);
  // a whole number, then Enter: saved once
  fireEvent.change(days, { target: { value: "30" } });
  fireEvent.keyDown(days, { key: "Enter" });
  fireEvent.blur(days);
  expect(puts()).toEqual([
    { type: "settings_put", values: { archive_days: 30 } },
  ]);
  // follow-again takes 1 second at least: 0 is put back
  const follow = screen.getByLabelText(
    "follow_again_seconds",
  ) as HTMLInputElement;
  fireEvent.change(follow, { target: { value: "0" } });
  fireEvent.blur(follow);
  expect(puts()).toHaveLength(1);
});

test("sessions: a running session is followed, not replayed; Replay stays (FLW-4c, note 13)", () => {
  const { t, sent } = board();
  act(() =>
    t.push({
      type: "live",
      sessions: [{ id: "run1", cwd: "/Users/dev/api", state: "working" }],
    } as ServerFrame),
  );
  const row = (id: string) => ({
    id,
    started: "2026-11-24T10:00:01Z",
    last_update: null,
    project: "/Users/dev/api",
    title: id,
    turns: 1,
    cost: 0,
    size: 1024,
  });
  const open = () => {
    key("s");
    act(() =>
      t.push({
        type: "sessions",
        rows: [row("run1"), row("old1")],
      } as ServerFrame),
    );
  };
  const buttons = (id: string) =>
    Array.from(
      document.querySelectorAll(
        `[data-session="${id}"] .sessions-actions button`,
      ),
    ).map((b) => b.textContent);
  open();
  expect(buttons("run1")).toEqual(["Follow", "Replay", "⋯"]);
  expect(buttons("old1")).toEqual(["Replay", "⋯"]);
  // the row itself, or Follow: a live subscribe that locks, no replay
  // (the strip has a row for it too: the table's row here)
  fireEvent.click(document.querySelector('tr[data-session="run1"]')!);
  expect(sent.filter((f) => f.type === "replay")).toEqual([]);
  expect(sent.filter((f) => f.type === "subscribe").pop()).toEqual({
    type: "subscribe",
    sub: "main",
    project: null,
    session: "run1",
    history: "all",
  });
  expect(useBoard.getState().pinned).toBeNull(); // following is not locking (2026-12-09)
  expect(useUi.getState().screen).toBeNull();
  // Replay on the running one replays it
  open();
  fireEvent.click(screen.getAllByText("Replay")[0]);
  expect(sent.filter((f) => f.type === "replay").pop()).toEqual({
    type: "replay",
    sub: "main",
    session: "run1",
    speed: 10,
    req: expect.any(String),
  });
});

const rulesReply = {
  type: "rules",
  builtin: [
    {
      name: "rm-recursive",
      reason: "recursive delete outside the project",
      level: null,
    },
    { name: "sql-drop", reason: "drops a table", level: "danger" },
  ],
  user: [{ name: "tf", level: "danger", notify: false }],
  path: "/app/rules.toml",
} as ServerFrame;

test("settings → Advanced: the risk rules come from the server; a level and a notify switch are saved (note 7)", () => {
  const { t, sent } = board();
  key(",");
  expect(sent).toContainEqual({ type: "rules" });
  act(() => t.push(rulesReply));
  const puts = () => sent.filter((f) => f.type === "settings_put");
  fireEvent.change(screen.getByLabelText("rules.rm-recursive.level"), {
    target: { value: "caution" },
  });
  expect(puts().pop()).toEqual({
    type: "settings_put",
    values: { "rules.rm-recursive.level": "caution" },
  });
  fireEvent.click(screen.getByLabelText("rules.sql-drop.notify"));
  expect(puts().pop()).toEqual({
    type: "settings_put",
    values: { "rules.sql-drop.notify": false },
  });
  // the user's own rules are listed
  expect(screen.getByLabelText("your rules").textContent).toContain("tf");
});

test("settings → Advanced: the secrets, claims and loops watchers each have a switch (note 7)", () => {
  const { sent } = board();
  key(",");
  const puts = () => sent.filter((f) => f.type === "settings_put");
  for (const k of ["secrets.enabled", "claims.enabled", "loops.enabled"]) {
    const box = screen.getByLabelText(k) as HTMLInputElement;
    expect(box.checked).toBe(true);
    fireEvent.click(box);
    expect(puts().pop()).toEqual({
      type: "settings_put",
      values: { [k]: false },
    });
  }
});

test("settings → Advanced: Edit rules… creates the file, then opens it (note 7)", () => {
  window.history.replaceState(null, "", "/?app=1");
  try {
    const { t, sent } = board();
    key(",");
    act(() => t.push(rulesReply));
    fireEvent.click(screen.getByRole("button", { name: "Edit rules…" }));
    const asked = sent.find((f) => f.type === "rules_init") as unknown as {
      req: string;
    };
    expect(asked.req).toEqual(expect.any(String));
    expect(sent.filter((f) => f.type === "shell")).toEqual([]);
    // another screen's `rules` reply opens nothing; the ask's own does (changes.md B5)
    act(() => t.push(rulesReply));
    expect(sent.filter((f) => f.type === "shell")).toEqual([]);
    act(() => t.push({ ...rulesReply, req: asked.req } as never));
    expect(sent).toContainEqual({
      type: "shell",
      action: "open_path",
      args: { path: "/app/rules.toml" },
    });
  } finally {
    window.history.replaceState(null, "", "/");
  }
});

test("the replay bar: start again, pause, step, to the end, the speed and a turn to go to (note 15)", async () => {
  const { startReplay } = await import("../lib/replay");
  const { useNotice } = await import("../lib/notice");
  const { t, sent } = board();
  const of = (type: string) => sent.filter((f) => f.type === type);
  // not replaying: the keys are not the board's
  key(".");
  key(">");
  expect([...of("replay_step"), ...of("replay_seek")]).toEqual([]);
  act(() => startReplay("abc123456", 1, (f) => void sent.push(f), "demo"));
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 1,
      paused: false,
      done: false,
      turn: 1,
      turns_total: 3,
    }),
  );
  const bar = () => document.querySelector(".replay-bar")!;
  expect(bar().textContent).toContain("turn 1 of 3");
  const press = (name: string) =>
    fireEvent.click(screen.getByRole("button", { name }));
  // issue 17: no resume command until the replayed session's folder is known
  expect(
    screen.queryByRole("button", { name: "copy resume command" }),
  ).toBeNull();
  act(() =>
    t.push({
      type: "session",
      sub: "main",
      session: { id: "abc123456", path: "x.jsonl", cwd: "/Users/dev/it's" },
      meta: {},
      switched: true,
    } as unknown as ServerFrame),
  );
  press("copy resume command");
  expect(copied).toEqual([
    "cd '/Users/dev/it'\\''s' && claude --resume abc123456",
  ]);
  press("start again");
  expect(of("replay").pop()).toEqual({
    type: "replay",
    sub: "main",
    session: "abc123456",
    speed: 1,
  });
  press("pause");
  expect(of("replay_pause").pop()).toEqual({
    type: "replay_pause",
    sub: "main",
    paused: true,
  });
  press("next turn");
  expect(of("replay_step").pop()).toEqual({ type: "replay_step", sub: "main" });
  press("to the end");
  expect(of("replay_seek").pop()).toEqual({
    type: "replay_seek",
    sub: "main",
    to: "end",
  });
  fireEvent.change(screen.getByLabelText("replay speed"), {
    target: { value: "10" },
  });
  expect(of("replay_speed").pop()).toEqual({
    type: "replay_speed",
    sub: "main",
    speed: 10,
  });
  // a turn after the current one is gone to; one before is refused
  const field = screen.getByLabelText("go to turn");
  fireEvent.change(field, { target: { value: "3" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(of("replay_seek").pop()).toEqual({
    type: "replay_seek",
    sub: "main",
    to: { turn: 3 },
  });
  const seeks = of("replay_seek").length;
  fireEvent.change(field, { target: { value: "1" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(of("replay_seek").length).toBe(seeks);
  expect(useNotice.getState()?.text).toBe(
    "replay only goes forward · ⏮ restarts",
  );
  // the keys, while replaying
  key(".");
  expect(of("replay_step").length).toBe(2);
  key(">");
  expect(of("replay_seek").pop()).toMatchObject({ to: "end" });
  // a turn count the server does not know: the turn alone
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 10,
      paused: false,
      done: false,
      turn: 2,
      turns_total: null,
    }),
  );
  expect(bar().textContent).toContain("turn 2");
  expect(bar().textContent).not.toContain("turn 2 of");
  // at full speed, ⏮ asks for a replay that waits at its first turn: one done on
  // arrival would grey every control again (issue 2)
  act(() =>
    t.push({
      type: "replay_state",
      sub: "main",
      speed: 0,
      paused: false,
      done: true,
      turn: 3,
      turns_total: 3,
    }),
  );
  press("start again");
  expect(of("replay").pop()).toEqual({
    type: "replay",
    sub: "main",
    session: "abc123456",
    speed: 0,
    paused: true,
  });
});

test("sessions: rows are picked, kept and deleted from their menu; the sizes under the table (note 16)", async () => {
  const { useNotice } = await import("../lib/notice");
  const { t, sent } = board();
  key("s");
  fireEvent.change(screen.getByLabelText("search sessions"), {
    target: { value: "demo" },
  });
  const row = (id: string, kept = false) => ({
    id,
    started: "2026-11-24T10:00:01Z",
    last_update: null,
    project: "/Users/dev/demo",
    title: `session ${id}`,
    turns: 1,
    cost: null,
    size: 1024,
    kept,
    project_kept: false,
  });
  act(() =>
    t.push({
      type: "sessions",
      rows: [row("a"), row("b", true), row("c")],
      total: { archive_bytes: 1.2 * 1024 ** 3, db_bytes: 180 * 1024 ** 2 },
    }),
  );
  expect(screen.getByLabelText("sizes").textContent).toBe(
    "archive 1.2GB · index 180.0MB",
  );
  const tr = (id: string) =>
    document.querySelector(`[data-session="${id}"]`) as HTMLElement;
  expect(tr("b").textContent).toContain("🔒");
  expect(tr("a").textContent).not.toContain("🔒");
  const of = (type: string) => sent.filter((f) => f.type === type);
  const menu = () => screen.getByRole("menu", { name: "session menu" });
  const lines = () =>
    Array.from(menu().querySelectorAll("[role=menuitem]")).map(
      (e) => e.textContent,
    );
  // a right-click: the row's menu, on that row
  fireEvent.contextMenu(tr("a"));
  expect(lines()).toEqual([
    "1 Keep",
    "2 Keep this project's sessions",
    "3 Copy resume command",
    "4 Delete…",
  ]);
  // issue 17: the line that resumes it in a Terminal; nothing is sent
  fireEvent.keyDown(menu(), { key: "3" });
  expect(copied).toEqual(["cd '/Users/dev/demo' && claude --resume a"]);
  expect(of("subscribe")).toEqual([]);
  fireEvent.contextMenu(tr("a"));
  fireEvent.keyDown(menu(), { key: "1" });
  expect(of("sessions_keep").pop()).toEqual({
    type: "sessions_keep",
    ids: ["a"],
    keep: true,
    query: "demo",
    req: expect.stringMatching(/^sessions-/),
  });
  expect(of("replay")).toEqual([]);
  fireEvent.contextMenu(tr("b"));
  expect(lines()[0]).toBe("1 Unkeep");
  fireEvent.keyDown(menu(), { key: "2" });
  expect(of("sessions_keep_project").pop()).toEqual({
    type: "sessions_keep_project",
    project: "/Users/dev/demo",
    keep: true,
    query: "demo",
    req: expect.stringMatching(/^sessions-/),
  });
  // a range: a, then Shift+click on c picks a, b and c; the menu acts on all three
  fireEvent.click(screen.getByLabelText("pick a"));
  fireEvent.click(screen.getByLabelText("pick c"), { shiftKey: true });
  expect(
    ["a", "b", "c"].map(
      (id) => (screen.getByLabelText(`pick ${id}`) as HTMLInputElement).checked,
    ),
  ).toEqual([true, true, true]);
  expect(of("replay")).toEqual([]);
  fireEvent.click(within(tr("c")).getByRole("button", { name: "more" }));
  expect(lines()).toEqual([
    "1 Keep 3 sessions",
    "2 Keep this project's sessions",
    "3 Delete 3 sessions…",
  ]);
  // Delete… asks first
  fireEvent.keyDown(menu(), { key: "3" });
  expect(of("sessions_delete")).toEqual([]);
  const ask = screen.getByRole("alertdialog", { name: "delete sessions" });
  expect(ask.textContent).toContain("Delete 3 sessions");
  fireEvent.click(within(ask).getByRole("button", { name: "Cancel" }));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  fireEvent.contextMenu(tr("c"));
  fireEvent.keyDown(menu(), { key: "3" });
  fireEvent.click(screen.getByLabelText("their notes and bookmarks too"));
  fireEvent.click(screen.getByRole("button", { name: "Delete" }));
  expect(of("sessions_delete")).toEqual([
    {
      type: "sessions_delete",
      ids: ["a", "b", "c"],
      notes: true,
      query: "demo",
      req: expect.any(String),
    },
  ]);
  // a session refused says why; an error of another ask says nothing (changes.md B5)
  const asked = of("sessions_delete")[0] as unknown as { req: string };
  act(() =>
    t.push({
      type: "error",
      code: "session_running",
      message: "x: other",
      req: "zz",
    }),
  );
  expect(useNotice.getState()?.text ?? "").not.toContain("x: other");
  act(() =>
    t.push({
      type: "error",
      code: "session_running",
      message: "b: it is running or on a board",
      req: asked.req,
    }),
  );
  expect(useNotice.getState()?.text).toBe(
    "not deleted: b: it is running or on a board",
  );
});

test("settings: the daily and weekly budgets save; today's and this week's spend; off without recording (9.10c)", () => {
  const { t, sent } = board();
  key(",");
  expect(sent).toContainEqual({ type: "spend" });
  act(() => t.push({ type: "spend", day: 4.2, week: 18.9 }));
  expect(screen.getByLabelText("spend").textContent).toBe(
    "today ≈ $4.20 · this week ≈ $18.90",
  );
  const puts = () => sent.filter((f) => f.type === "settings_put");
  const day = screen.getByLabelText("budget.day_usd") as HTMLInputElement;
  fireEvent.change(day, { target: { value: "10.5" } });
  fireEvent.blur(day);
  expect(puts().pop()).toEqual({
    type: "settings_put",
    values: { "budget.day_usd": 10.5 },
  });
  const week = screen.getByLabelText("budget.week_usd") as HTMLInputElement;
  fireEvent.change(week, { target: { value: "50" } });
  fireEvent.blur(week);
  expect(puts().pop()).toEqual({
    type: "settings_put",
    values: { "budget.week_usd": 50 },
  });
  fireEvent.click(screen.getByLabelText("notify.budget"));
  expect(puts().pop()).toEqual({
    type: "settings_put",
    values: { "notify.budget": false },
  });
  // recording off: nothing is indexed, so no spend to add up
  act(() =>
    useBoard.setState((s) => ({
      settings: { ...s.settings, recording: false },
    })),
  );
  expect(
    (screen.getByLabelText("budget.day_usd") as HTMLInputElement).disabled,
  ).toBe(true);
  expect(screen.getByLabelText("spend").textContent).toBe("needs Recording on");
});
