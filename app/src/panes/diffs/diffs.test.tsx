import { act, fireEvent, render, screen } from "@testing-library/react";

import frames from "../../../../tests/fixtures/frames/mixed.json";
import { BoardContext } from "../../shell/context";
import { Shell, paneAction } from "../../shell/Shell";
import { afterEach, expect, test, vi } from "vitest";

import { FULL, TILE, counted, reset, showPane, texts } from "../../test/board";
import type { ClientFrame, ServerFrame } from "../../store/types";
import { useBoard } from "../../store/store";
import { useUi } from "../../store/ui";
import { useNotice } from "../../lib/notice";
import { attach } from "../../transport/connect";
import { FakeTransport } from "../../transport/fake";
import { setSub } from "../../store/sub";

afterEach(reset);

const running = (lines: number): ServerFrame => ({
  type: "state",
  sub: "main",
  slice: "diffs",
  delta: {
    op: "upsert",
    key: "toolu_live",
    value: {
      call_id: "toolu_live",
      tool: "Write",
      turn: 4,
      seq: 700,
      running: true,
      failed: false,
      user_modified: true,
      more_files: 0,
      files: [
        {
          path: "/Users/dev/demo/src/app/big.py",
          kind: "create",
          hunks: [],
          content: Array.from({ length: lines }, (_, i) => `x = ${i}`).join(
            "\n",
          ),
          approximate: false,
          added: lines,
          removed: 0,
        },
      ],
    },
  },
});

test("at tile size: the full view, diffs under turn bars (additions 9.1)", () => {
  showPane("diffs", TILE);
  expect(document.querySelector(".pane")?.getAttribute("data-mode")).toBe(
    "full",
  );
  expect(texts(".turn-bar")).toEqual([
    "turn 1 Fix the greeting and run the tests",
    "turn 3 also update the README",
  ]);
  expect(document.querySelector(".pane-counters")?.textContent).toBe("2 files");
});

test("full: unified diffs by line under turn bars, expand, running and user marks", () => {
  const t = showPane("diffs", FULL);
  expect(texts(".turn-bar")).toEqual([
    "turn 1 Fix the greeting and run the tests",
    "turn 3 also update the README",
  ]);
  const edit = document.querySelector('[data-call="toolu_edit1"]')!;
  expect(edit.querySelector(".diff-head")?.textContent).toContain("✎ edit");
  expect(
    Array.from(edit.querySelectorAll(".dl")).map((e) => e.className),
  ).toEqual(["dl hunk", "dl ctx", "dl del", "dl add"]);
  expect(edit.querySelector(".dl.add")?.textContent).toBe(
    "        2 + print('hello')",
  );
  const sed = document.querySelector('[data-call="toolu_sed"]')!;
  expect(sed.textContent).toContain("$ via bash");
  expect(sed.textContent).toContain("$ sed -i '' 's/hello/hi/' hello.py");
  act(() => t.push(running(30)));
  const big = () => document.querySelector('[data-call="toolu_live"]')!;
  expect(big().textContent).toContain("◐ running");
  expect(big().textContent).toContain(
    "you changed this file after Claude's edit",
  );
  expect(big().querySelectorAll(".dl").length).toBe(24);
  expect(big().textContent).toContain("… 6 more lines · Enter to expand");
  fireEvent.doubleClick(big());
  expect(big().querySelectorAll(".dl").length).toBe(30);
  // the button opens and closes every block
  fireEvent.doubleClick(big());
  expect(big().querySelectorAll(".dl").length).toBe(24);
  fireEvent.click(screen.getByText("expand all"));
  expect(big().querySelectorAll(".dl").length).toBe(30);
  fireEvent.click(screen.getByText("collapse all"));
  expect(big().querySelectorAll(".dl").length).toBe(24);
});

test("a file selected elsewhere highlights every change of that file", () => {
  showPane("diffs", FULL);
  act(() =>
    setSub("main", {
      selection: {
        turn: 3,
        file: "/Users/dev/demo/hello.py",
        call: "toolu_sed",
        origin: "leaf:x",
      },
    }),
  );
  const selected = Array.from(
    document.querySelectorAll(".diff-block.selected"),
  ).map((e) => e.getAttribute("data-call"));
  expect(selected).toEqual(["toolu_edit1", "toolu_sed"]);
});

test("v shows the changes side by side and back; the choice is kept with the leaf (phase 9.4c)", async () => {
  const { useUi } = await import("../../store/ui");
  showPane("diffs", FULL);
  expect(document.querySelector(".diff-lines.side")).toBeNull();
  act(() => void fireEvent.keyDown(window, { key: "v" }));
  expect(document.querySelector(".diff-lines.side")).toBeTruthy();
  expect(
    document.querySelector(".sd-row.change, .sd-row.add, .sd-row.del"),
  ).toBeTruthy();
  expect(document.querySelector(".pane-counters")?.textContent).toContain(
    "side by side",
  );
  expect(useUi.getState().tree).toMatchObject({ args: { side: true } });
  act(() => void fireEvent.keyDown(window, { key: "v" }));
  expect(document.querySelector(".diff-lines.side")).toBeNull();
  expect(document.querySelector(".pane-counters")?.textContent).not.toContain(
    "side by side",
  );
});

test("the counter counts the marks: short path, lines without their sign, both sides (PAN-6)", () => {
  showPane("diffs", FULL, [
    {
      type: "state",
      sub: "main",
      slice: "diffs",
      delta: {
        op: "upsert",
        key: "toolu_dz",
        value: {
          call_id: "toolu_dz",
          tool: "Edit",
          turn: 9,
          seq: 900,
          running: false,
          failed: false,
          user_modified: false,
          more_files: 0,
          files: [
            {
              // drawn as "…/demo/src/app/zork.py": the first "zork" is cut off
              path: "/Users/zork/demo/src/app/zork.py",
              kind: "edit",
              hunks: [
                {
                  old_start: 1,
                  new_start: 1,
                  lines: [" zork context", "-old zork", "+new zork"],
                },
              ],
              content: null,
              approximate: false,
              added: 1,
              removed: 1,
            },
          ],
        },
      },
    } as ServerFrame,
  ]);
  let c = counted("zork");
  expect(c.box).toBe("4 matches");
  expect(c.box).toBe(c.marks);
  // side by side, the context line is drawn on both sides
  act(() => paneAction("diff_side", ""));
  c = counted("zork");
  expect(c.box).toBe("5 matches");
  expect(c.box).toBe(c.marks);
});

/** The diffs pane with the frames it sends recorded. */
function board(editor = "") {
  const sent: ClientFrame[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState({ tree: { view: "diffs" }, focused: "" });
  if (editor) useBoard.setState({ settings: { editor_url: editor } });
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
  return { t, sent };
}

test("Ctrl+O offers the file or its diff; 2 asks for this change's diff and opens it (note 11)", () => {
  const { t, sent } = board("vscode://file/{path}:{line}");
  const block = document.querySelector('.diff-block[data-call="toolu_edit1"]')!;
  act(() => void fireEvent.click(block));
  act(() => void fireEvent.keyDown(window, { key: "o", ctrlKey: true }));
  const menu = screen.getByRole("menu", { name: "open in editor" });
  expect(
    Array.from(menu.querySelectorAll("[role=menuitem]")).map(
      (e) => e.textContent,
    ),
  ).toEqual([
    "1 Open the file at this line",
    "2 Diff of this change",
    "3 Diff of the session's changes to this file",
  ]);
  // the menu sits in the entry it is about
  expect(block.contains(menu)).toBe(true);
  act(() => void fireEvent.keyDown(menu, { key: "2" }));
  expect(screen.queryByRole("menu", { name: "open in editor" })).toBeNull();
  expect(sent.filter((f) => f.type === "file_diff")).toEqual([
    {
      type: "file_diff",
      sub: "main",
      path: "/Users/dev/demo/hello.py",
      scope: "turn",
      turn: 1,
      req: expect.any(String),
    },
  ]);
  const asked = sent.find((f) => f.type === "file_diff") as unknown as {
    req: string;
  };
  const open = vi.spyOn(window, "open").mockImplementation(() => null);
  try {
    act(() =>
      t.push({
        type: "file_diff",
        sub: "main",
        path: "/Users/dev/demo/hello.py",
        file: "/app/diffs/s1-_Users_dev_demo_hello.py.diff",
        note: "",
        req: asked.req,
      }),
    );
    expect(open).toHaveBeenCalledWith(
      "vscode://file/app/diffs/s1-_Users_dev_demo_hello.py.diff:1",
    );
    // the reply is used once
    act(() => void fireEvent.keyDown(window, { key: "o", ctrlKey: true }));
    act(
      () =>
        void fireEvent.keyDown(
          screen.getByRole("menu", { name: "open in editor" }),
          {
            key: "Escape",
          },
        ),
    );
    expect(screen.queryByRole("menu", { name: "open in editor" })).toBeNull();
    expect(open).toHaveBeenCalledTimes(1);
  } finally {
    open.mockRestore();
  }
});

test("Ctrl+O with no editor set says so and sends nothing; Enter on line 3 asks for the session's diff (note 11)", () => {
  const { t, sent } = board();
  const block = document.querySelector('.diff-block[data-call="toolu_edit1"]')!;
  act(() => void fireEvent.click(block));
  act(() => void fireEvent.keyDown(window, { key: "o", ctrlKey: true }));
  let menu = screen.getByRole("menu", { name: "open in editor" });
  expect(menu.textContent).toContain("no editor set");
  act(() => void fireEvent.keyDown(menu, { key: "2" }));
  expect(sent.filter((f) => f.type === "file_diff")).toEqual([]);
  act(() => void fireEvent.keyDown(menu, { key: "Escape" }));
  act(() =>
    useBoard.setState({
      settings: { editor_url: "vscode://file/{path}:{line}" },
    }),
  );
  act(() => void fireEvent.keyDown(window, { key: "o", ctrlKey: true }));
  menu = screen.getByRole("menu", { name: "open in editor" });
  act(() => void fireEvent.keyDown(menu, { key: "ArrowDown" }));
  act(() => void fireEvent.keyDown(menu, { key: "ArrowDown" }));
  act(() => void fireEvent.keyDown(menu, { key: "Enter" }));
  expect(sent.filter((f) => f.type === "file_diff")).toEqual([
    {
      type: "file_diff",
      sub: "main",
      path: "/Users/dev/demo/hello.py",
      scope: "session",
      req: expect.any(String),
    },
  ]);
  // a file the session did not change: the answer is an error, shown as a notice; an
  // error of another ask is not (changes.md B5)
  const asked = sent
    .filter((f) => f.type === "file_diff")
    .pop() as unknown as unknown as { req: string };
  act(() =>
    t.push({
      type: "error",
      code: "no_such_file",
      message: "another's",
      req: "zz",
    }),
  );
  expect(useNotice.getState()?.text).not.toBe("another's");
  act(() =>
    t.push({
      type: "error",
      code: "no_such_file",
      message: "no change to that file there",
      req: asked.req,
    }),
  );
  expect(useNotice.getState()?.text).toBe("no change to that file there");
});
