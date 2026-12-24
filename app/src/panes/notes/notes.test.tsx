import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import frames from "../../../../tests/fixtures/frames/mixed.json";
import { BoardContext } from "../../shell/context";
import { Shell, paneAction } from "../../shell/Shell";
import { useBoard } from "../../store/store";
import type { ClientFrame, ServerFrame } from "../../store/types";
import { useUi } from "../../store/ui";
import { FULL, TILE, reset, showPane } from "../../test/board";
import { attach } from "../../transport/connect";
import { FakeTransport } from "../../transport/fake";
import { ANSWER_WAIT_MS } from "../../lib/req";
import { stamp } from ".";
import { setSub } from "../../store/sub";
import { showHere } from "../../lib/subs";

afterEach(() => {
  vi.useRealTimers();
  reset();
});

const notes: ServerFrame = {
  type: "notes",
  sub: "main",
  text: "first idea\n\n## 10:02 · turn 2\n\nthe login expired",
};

test("tile: the last entry's first line and the bookmark count", () => {
  showPane("notes", TILE, [
    notes,
    { type: "marks", sub: "main", turns: [1, 3] },
  ]);
  expect(
    Array.from(document.querySelectorAll(".notes-tile > div")).map(
      (d) => d.textContent,
    ),
  ).toEqual(["10:02 · turn 2", "the login expired", "2 bookmarks"]);
});

function editor(): { sent: ClientFrame[]; t: FakeTransport } {
  const sent: ClientFrame[] = [];
  const t = new FakeTransport([...(frames as ServerFrame[]), notes]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "notes" }, focused: "" });
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": FULL }} />
    </BoardContext.Provider>,
  );
  return { sent, t };
}

test("full: the saved notes, autosave a second after typing, the notes are asked for", () => {
  vi.useFakeTimers();
  const { sent } = editor();
  expect(sent.map((f) => f.type)).toContain("notes_get");
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  expect(area.value).toBe(notes.type === "notes" ? notes.text : "");
  fireEvent.change(area, { target: { value: "first idea, changed" } });
  expect(document.querySelector(".notes-head")?.textContent).toContain(
    "saving…",
  );
  act(() => void vi.advanceTimersByTime(999));
  expect(sent.filter((f) => f.type === "notes_set")).toEqual([]);
  act(() => void vi.advanceTimersByTime(2));
  expect(sent.filter((f) => f.type === "notes_set")).toEqual([
    {
      type: "notes_set",
      sub: "main",
      session: "mixed",
      text: "first idea, changed",
      req: expect.any(String),
    },
  ]);
});

const head = () => document.querySelector(".notes-head")?.textContent ?? "";

test("the editor says saved once the server has answered with the text, saving… until then", () => {
  // the review of 2026-12-23: "saved" was said as the frame was sent. A data folder
  // that cannot be written answers nothing, and the editor said "saved" all the same
  vi.useFakeTimers();
  const { sent, t } = editor();
  expect(head()).toMatch(/· saved$/);
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  fireEvent.change(area, { target: { value: "remember" } });
  act(() => void vi.advanceTimersByTime(1001));
  expect(sent.filter((f) => f.type === "notes_set").length).toBe(1);
  expect(head()).toMatch(/· saving…$/);
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS - 1));
  expect(head()).toMatch(/· saving…$/);
  // an answer with another text (to a `notes_get` asked before the save) is not this
  // save's, and does not take what was typed out of the editor
  act(() => t.push(notes));
  expect(area.value).toBe("remember");
  expect(head()).toMatch(/· saving…$/);
  act(() => t.push({ type: "notes", sub: "main", text: "remember" }));
  expect(head()).toMatch(/· saved$/);
  expect(area.value).toBe("remember");
  // saved and answered: the server's text is shown again when it changes
  act(() => t.push({ type: "notes", sub: "main", text: "from elsewhere" }));
  expect(area.value).toBe("from elsewhere");
  expect(head()).toMatch(/· saved$/);
});

test("typed with no connection: the editor says not saved yet, keeps the text, and says saved after the answer", () => {
  vi.useFakeTimers();
  const { sent, t } = editor();
  act(() => t.close()); // the connection is lost
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  fireEvent.change(area, { target: { value: "typed offline" } });
  expect(head()).toMatch(/· not saved yet: disconnected$/);
  act(() => void vi.advanceTimersByTime(1001));
  // handed to the transport, which holds it (ws.test.ts)
  expect(sent.filter((f) => f.type === "notes_set").length).toBe(1);
  expect(head()).toMatch(/· not saved yet: disconnected$/);
  // connected again: the session is greeted and its notes, the older ones, come first
  act(() => t.connect());
  expect(area.value).toBe("typed offline");
  expect(head()).toMatch(/· saving…$/);
  act(() => t.push({ type: "notes", sub: "main", text: "typed offline" }));
  expect(head()).toMatch(/· saved$/);
});

test("full: Ctrl+n adds a timestamped entry; bookmarks are listed and select", () => {
  const at = new Date(2026, 10, 28, 14, 5); // the time the entry is stamped with
  // local, not UTC: the tests' time zone is three hours behind (vite.config.ts), so a
  // stamp made from the UTC hour would say 17:05 (issue 36)
  expect(at.getTimezoneOffset()).toBe(180);
  vi.useFakeTimers();
  vi.setSystemTime(at);
  editor();
  act(() =>
    setSub("main", {
      marks: [2],
      markList: [{ turn: 2, line: 33, label: "Login expired" }],
    }),
  );
  act(() => paneAction("new_entry", ""));
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  expect(area.value.endsWith(`\n\n${stamp(at, 3)}\n\n`)).toBe(true);
  expect(stamp(at, 3)).toBe("## 14:05 · turn 3");
  expect(document.querySelector(".notes-mark")?.textContent).toBe(
    "★ turn 2 Login expired",
  );
  fireEvent.click(document.querySelector(".notes-mark")!);
  expect(useBoard.getState().subs.main.selection).toMatchObject({
    turn: 2,
    seq: 33,
  });
});

test("in the editor the new-entry key is the one set in Settings, not always Ctrl+n; a plain key types", () => {
  editor();
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  const head = () => document.querySelector(".notes-head")?.textContent;
  const before = area.value;
  const press = (key: string, ctrlKey = false) =>
    act(() => void fireEvent.keyDown(area, { key, ctrlKey }));
  act(() => useUi.setState({ keys: { new_entry: "Ctrl+e" } }));
  expect(head()).toContain("Ctrl+e new entry");
  act(() => area.focus());
  press("n", true);
  expect(area.value).toBe(before); // Ctrl+n is no longer the key
  press("e", true);
  expect(area.value).not.toBe(before);
  // a key with no Ctrl, Cmd or Alt is typed in the editor: it is the pane's key only
  // with the keyboard out of the editor
  act(() => useUi.setState({ keys: { new_entry: "N" } }));
  const now = area.value;
  press("N");
  expect(area.value).toBe(now);
});

test("what was typed in the last second is saved when the editor goes away (issue 35)", () => {
  vi.useFakeTimers();
  const { sent } = editor();
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  fireEvent.change(area, {
    target: { value: "typed, then the pane was swapped" },
  });
  act(() => void vi.advanceTimersByTime(500));
  // the pane is replaced (the same as leaving its zoom) before the save's second is up
  act(() => useUi.setState({ tree: { view: "turns" } }));
  expect(document.querySelector(".notes-editor")).toBeNull();
  const saves = () => sent.filter((f) => f.type === "notes_set");
  expect(saves()).toEqual([
    {
      type: "notes_set",
      sub: "main",
      session: "mixed",
      text: "typed, then the pane was swapped",
      req: expect.any(String),
    },
  ]);
  // once: the timer that was pending is gone
  act(() => void vi.advanceTimersByTime(2_000));
  expect(saves().length).toBe(1);
});

test("a switch inside the save window writes nothing to the new session (review PAN-1)", () => {
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = () =>
    document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  fireEvent.change(area(), { target: { value: "typed in mixed" } });
  act(() => void vi.advanceTimersByTime(500));
  // the board follows another session before the save goes out
  const session = (frames as ServerFrame[]).find((f) => f.type === "session")!;
  act(() =>
    t.push({
      ...session,
      session: { ...(session as { session: object }).session, id: "other" },
      switched: true,
    } as ServerFrame),
  );
  act(() => void vi.advanceTimersByTime(2_000));
  expect(sent.filter((f) => f.type === "notes_set")).toEqual([]);
  expect(sent.filter((f) => f.type === "notes_get").length).toBe(2);
  // the new session's notes replace the old text, which is no edit in progress
  act(() => t.push({ type: "notes", sub: "main", text: "other's notes" }));
  expect(area().value).toBe("other's notes");
  expect(document.querySelector(".notes-head")?.textContent).toContain("saved");
});

test("a session switch during the autosave saves the text to neither session (PAN-25)", () => {
  vi.useFakeTimers();
  try {
    const { sent, t } = editor();
    const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
    fireEvent.change(area, { target: { value: "typed for mixed" } });
    // the board moves to another session before the save
    act(() =>
      t.push({
        type: "session",
        sub: "main",
        switched: true,
        session: { id: "other", path: "other.jsonl", cwd: "/Users/dev/api" },
        meta: {},
      } as unknown as ServerFrame),
    );
    act(() => void vi.advanceTimersByTime(5000));
    expect(
      sent.filter(
        (f) =>
          f.type === "notes_set" &&
          (f as { text?: string }).text === "typed for mixed",
      ),
    ).toEqual([]);
  } finally {
    vi.useRealTimers();
  }
});

test("a leaf on another session asks for that session's notes and saves nothing before they come (issue 39)", () => {
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = () =>
    document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  const of = (type: string) =>
    sent.filter((f) => f.type === type && (f as { sub?: string }).sub === "s2");
  // the pane menu's "Show another session here…"
  act(() => void showHere("", { session: "other" }, (f) => void sent.push(f)));
  expect(area().value).toBe("");
  // nothing is asked before the subscription has its session: the server answers
  // only for a session the subscription follows
  expect([...of("notes_get"), ...of("marks_get")]).toEqual([]);
  const session = (frames as ServerFrame[]).find((f) => f.type === "session")!;
  act(() =>
    t.push({
      ...session,
      sub: "s2",
      session: { ...(session as { session: object }).session, id: "other" },
    } as ServerFrame),
  );
  expect(of("notes_get")).toEqual([{ type: "notes_get", sub: "s2" }]);
  expect(of("marks_get")).toEqual([{ type: "marks_get", sub: "s2" }]);
  // typed before the saved notes arrive: not taken, not saved
  fireEvent.change(area(), { target: { value: "typed too early" } });
  act(() => void vi.advanceTimersByTime(5_000));
  expect(sent.filter((f) => f.type === "notes_set")).toEqual([]);
  expect(document.querySelector(".notes-head")?.textContent).toContain(
    "loading…",
  );
  // the saved notes show; an edit after them is saved to that session
  act(() => t.push({ type: "notes", sub: "s2", text: "other's notes" }));
  expect(area().value).toBe("other's notes");
  fireEvent.change(area(), { target: { value: "other's notes, more" } });
  act(() => void vi.advanceTimersByTime(1_001));
  expect(sent.filter((f) => f.type === "notes_set")).toEqual([
    {
      type: "notes_set",
      sub: "s2",
      session: "other",
      text: "other's notes, more",
      req: expect.any(String),
    },
  ]);
});

test("the pane swapped before another session's notes came saves nothing (issue 39)", () => {
  vi.useFakeTimers();
  const { sent, t } = editor();
  act(() => void showHere("", { session: "other" }, (f) => void sent.push(f)));
  const session = (frames as ServerFrame[]).find((f) => f.type === "session")!;
  act(() =>
    t.push({
      ...session,
      sub: "s2",
      session: { ...(session as { session: object }).session, id: "other" },
    } as ServerFrame),
  );
  fireEvent.change(document.querySelector(".notes-editor")!, {
    target: { value: "typed too early" },
  });
  act(() =>
    useUi.setState((u) => ({ tree: { ...u.tree, view: "turns" } as never })),
  );
  expect(document.querySelector(".notes-editor")).toBeNull();
  act(() => void vi.advanceTimersByTime(5_000));
  expect(sent.filter((f) => f.type === "notes_set")).toEqual([]);
});

test("with no database the editor says the notes cannot be read, not loading… (issue 39)", () => {
  // the review of 2026-12-22, finding 7: the server answers `notes_get` with the error
  // `no_store` and never a `notes` frame, and the pane said "loading…" for good
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "notes" }, focused: "" });
  render(<Shell sizes={{ "": FULL }} />);
  const head = () => document.querySelector(".notes-head")?.textContent;
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  expect(head()).toContain("loading…");
  // another request's error is not about the notes
  act(() =>
    t.push({ type: "error", code: "no_session", message: "no such session" }),
  );
  expect(head()).toContain("loading…");
  act(() =>
    t.push({
      type: "error",
      code: "no_store",
      message: "the database could not be opened (see the debug log)",
    }),
  );
  expect(head()).toContain("notes cannot be read");
  expect(head()).not.toContain("loading…");
  // still nothing is typed over notes that never came
  expect(area.readOnly).toBe(true);
  // notes that do come after all are shown, and the editor is the user's
  act(() => t.push(notes));
  expect(head()).toContain("saved");
  expect(head()).not.toContain("notes cannot be read");
  expect(area.readOnly).toBe(false);
});

test("the editor left and shown again before the answer still holds what was typed, not saved yet", () => {
  // what was sent and not answered lived in the editor alone: shown again it had the
  // server's older notes, said "saved", and the next save replaced the one held
  vi.useFakeTimers();
  const { t } = editor();
  act(() => t.close());
  const type = (value: string) =>
    fireEvent.change(document.querySelector(".notes-editor")!, {
      target: { value },
    });
  const again = () => {
    act(() => useUi.setState({ tree: { view: "turns" } }));
    act(() => useUi.setState({ tree: { view: "notes" } }));
    return document.querySelector<HTMLTextAreaElement>(".notes-editor")!.value;
  };
  type("typed offline");
  act(() => void vi.advanceTimersByTime(1001));
  expect(again()).toBe("typed offline");
  expect(head()).toMatch(/· not saved yet: disconnected$/);
  // left inside the save's second: sent as the editor goes, and not answered either
  type("typed offline, and more");
  expect(again()).toBe("typed offline, and more");
  expect(head()).toMatch(/· not saved yet: disconnected$/);
  // a refused connection sends nothing more: not "yet"
  act(() => useBoard.setState({ connection: "refused" }));
  expect(head()).toMatch(/· not saved: refused$/);
  act(() => useBoard.setState({ connection: "open" }));
  act(() =>
    t.push({ type: "notes", sub: "main", text: "typed offline, and more" }),
  );
  expect(head()).toMatch(/· saved$/);
  expect(useBoard.getState().subs.main.notesSent).toBeNull();
});

test("an answer that comes while the editor is not shown still ends the wait: shown again, the editor has the notes as they are now", () => {
  // the sent text was let go of only by an editor on the screen: answered while the
  // pane was swapped away, it stayed, and the editor shown again held the old text over
  // notes changed since in another window, said "saving…", and saved it over them
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = () =>
    document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  fireEvent.change(area(), { target: { value: "mine" } });
  // the pane is swapped inside the save's second: the edit is sent as it goes
  act(() => useUi.setState({ tree: { view: "turns" } }));
  expect(sent.filter((f) => f.type === "notes_set").length).toBe(1);
  // notes that are not the answer (a `notes_get` asked before) end no wait
  act(() => t.push(notes));
  expect(useBoard.getState().subs.main.notesSent?.text).toBe("mine");
  act(() => t.push({ type: "notes", sub: "main", text: "mine" }));
  expect(useBoard.getState().subs.main.notesSent).toBeNull();
  // changed in another window, and read again here
  act(() => t.push({ type: "notes", sub: "main", text: "theirs" }));
  act(() => useUi.setState({ tree: { view: "notes" } }));
  expect(area().value).toBe("theirs");
  expect(head()).toMatch(/· saved$/);
  act(() => void vi.advanceTimersByTime(60_000));
  expect(sent.filter((f) => f.type === "notes_set").length).toBe(1);
});

test("notes sent and not answered on an open connection: not saved, no answer, after the wait; the next keystroke sends again, and a late answer says saved", () => {
  // the server answers nothing when its write fails, and an answer can be lost with
  // its connection: the head said "saving…" for good, with nothing in flight
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  const sets = () => sent.filter((f) => f.type === "notes_set");
  fireEvent.change(area, { target: { value: "one" } });
  act(() => void vi.advanceTimersByTime(1001));
  expect(sets().length).toBe(1);
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS - 1));
  expect(head()).toMatch(/· saving…$/);
  act(() => void vi.advanceTimersByTime(1));
  expect(head()).toMatch(/· not saved: no answer$/);
  // what was typed stays, and nothing is sent again on its own
  act(() => void vi.advanceTimersByTime(60_000));
  expect(area.value).toBe("one");
  expect(sets().length).toBe(1);
  // the next keystroke is saved as any other, with its own wait
  fireEvent.change(area, { target: { value: "one, two" } });
  expect(head()).toMatch(/· saving…$/);
  act(() => void vi.advanceTimersByTime(1001));
  expect(sets().map((f) => f.text)).toEqual(["one", "one, two"]);
  expect(head()).toMatch(/· saving…$/);
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS));
  expect(head()).toMatch(/· not saved: no answer$/);
  // an answer that comes after all
  act(() => t.push({ type: "notes", sub: "main", text: "one, two" }));
  expect(head()).toMatch(/· saved$/);
});

test("notes not answered are sent again when the connection comes back; the editor shown again waits once more", () => {
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = () =>
    document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  const sets = () => sent.filter((f) => f.type === "notes_set");
  fireEvent.change(area(), { target: { value: "one" } });
  act(() => void vi.advanceTimersByTime(1001));
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS));
  expect(head()).toMatch(/· not saved: no answer$/);
  // left and shown again: the text is kept, and said not saved after another wait
  act(() => useUi.setState({ tree: { view: "turns" } }));
  act(() => useUi.setState({ tree: { view: "notes" } }));
  expect(area().value).toBe("one");
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS));
  expect(head()).toMatch(/· not saved: no answer$/);
  expect(sets().length).toBe(1);
  // the connection is lost and comes back: sent again, and waited for again
  act(() => t.close());
  expect(head()).toMatch(/· not saved yet: disconnected$/);
  act(() => t.connect());
  expect(sets().map((f) => f.text)).toEqual(["one", "one"]);
  expect(area().value).toBe("one");
  expect(head()).toMatch(/· saving…$/);
  act(() => t.push({ type: "notes", sub: "main", text: "one" }));
  expect(head()).toMatch(/· saved$/);
  // answered: a later reconnect sends nothing
  act(() => t.close());
  act(() => t.connect());
  expect(sets().length).toBe(2);
});

test("notes the server answers with an error for their req: not saved and why, at once; the text stays, and the next save's answer says saved", () => {
  // a write the database refused was answered by nothing: the head waited, then said
  // "no answer". The save carries a `req` now, and the error for it comes back with it
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  const sets = () => sent.filter((f) => f.type === "notes_set");
  const refuse = (req: unknown) =>
    act(() =>
      t.push({
        type: "error",
        code: "write_failed",
        message: "the notes could not be saved (see the debug log)",
        sub: "main",
        req: String(req),
      }),
    );
  fireEvent.change(area, { target: { value: "one" } });
  act(() => void vi.advanceTimersByTime(1001));
  expect(sets().length).toBe(1);
  expect(typeof sets()[0].req).toBe("string");
  expect(head()).toMatch(/· saving…$/);
  // an error for another request is not these notes'
  act(() =>
    t.push({ type: "error", code: "no_such_file", message: "x", req: "d1" }),
  );
  expect(head()).toMatch(/· saving…$/);
  refuse(sets()[0].req);
  expect(head()).toMatch(
    /· not saved: the notes could not be saved \(see the debug log\)$/,
  );
  // it stays said past the wait for an answer, and the text stays in the editor
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS + 1));
  expect(head()).toMatch(/· not saved: the notes could not be saved/);
  expect(area.value).toBe("one");
  // the next keystroke is saved as any other, under another req
  fireEvent.change(area, { target: { value: "one, two" } });
  act(() => void vi.advanceTimersByTime(1001));
  expect(sets().length).toBe(2);
  expect(sets()[1].req).not.toBe(sets()[0].req);
  expect(head()).toMatch(/· saving…$/);
  // the first save's error, late: the second's answer is still awaited
  refuse(sets()[0].req);
  expect(head()).toMatch(/· saving…$/);
  act(() =>
    t.push({
      type: "notes",
      sub: "main",
      text: "one, two",
      req: String(sets()[1].req),
    }),
  );
  expect(head()).toMatch(/· saved$/);
});

test("a server that sends no req back: saved is said by the text, and no answer after the wait, as before", () => {
  // an older `ccvista serve` ignores the `req` of a `notes_set`: its answer has none,
  // and a failed write is answered by nothing
  vi.useFakeTimers();
  const { sent, t } = editor();
  const area = document.querySelector<HTMLTextAreaElement>(".notes-editor")!;
  fireEvent.change(area, { target: { value: "one" } });
  act(() => void vi.advanceTimersByTime(1001));
  expect(sent.filter((f) => f.type === "notes_set").pop()?.req).toBeTruthy();
  act(() => t.push({ type: "notes", sub: "main", text: "one" }));
  expect(head()).toMatch(/· saved$/);
  fireEvent.change(area, { target: { value: "two" } });
  act(() => void vi.advanceTimersByTime(1001));
  act(() => void vi.advanceTimersByTime(ANSWER_WAIT_MS));
  expect(head()).toMatch(/· not saved: no answer$/);
});
