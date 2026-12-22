// Issue 39: Enter opens the marked file only while the list still shows it; two files
// panes on one session each keep their own file's preview.
import { act, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import frames from "../../../../tests/fixtures/frames/mixed.json";
import type { LayoutNode } from "../../layout/tree";
import { BoardContext } from "../../shell/context";
import { Shell, paneAction } from "../../shell/Shell";
import type { ClientFrame, ServerFrame } from "../../store/types";
import { useUi } from "../../store/ui";
import { FULL, reset, texts } from "../../test/board";
import { attach } from "../../transport/connect";
import { FakeTransport } from "../../transport/fake";

afterEach(reset);

const D = "/Users/dev/demo";
// the server's replies (crates/core/src/protocol/frames.rs: ProjectFiles, File)
const project: ServerFrame = {
  type: "project_files",
  sub: "main",
  root: D,
  paths: [
    `${D}/README.md`,
    `${D}/hello.py`,
    `${D}/src/app/main.py`,
    `${D}/test_hello.py`,
  ],
  truncated: false,
};

function board(ui: { tree: LayoutNode; focused: string }) {
  const sent: ClientFrame[] = [];
  const t = new FakeTransport(frames as ServerFrame[]);
  attach(t);
  t.connect();
  useUi.setState(ui);
  render(
    <BoardContext.Provider
      value={{
        send: (f) => void sent.push(f),
        copy: () => {},
        history: async () => [],
      }}
    >
      <Shell sizes={{ "": FULL, f: FULL, s: FULL }} />
    </BoardContext.Provider>,
  );
  act(() => t.push(project));
  return { t, sent };
}

test("Enter does not open a marked file the list no longer shows (issue 39)", () => {
  const { sent } = board({ tree: { view: "files" }, focused: "" });
  // the mark on README.md, which Claude did not touch
  act(() => paneAction("next_entry", ""));
  act(() => paneAction("next_entry", ""));
  expect(texts(".files-file.at")).toEqual(["README.md"]);
  // t: touched files only; README.md is gone from the list, and its mark with it
  act(() => paneAction("files_touched", ""));
  expect(texts(".files-file")).not.toContain("README.md");
  expect(texts(".files-file.at")).toEqual([]);
  act(() => paneAction("expand", ""));
  expect(sent.filter((f) => f.type === "file_read")).toEqual([]);
  expect(document.querySelector(".files-detail")?.textContent).toContain(
    "pick a file",
  );
  // back in the list, the mark is where it was and Enter opens it
  act(() => paneAction("files_touched", ""));
  expect(texts(".files-file.at")).toEqual(["README.md"]);
  act(() => paneAction("expand", ""));
  expect(sent.filter((f) => f.type === "file_read")).toEqual([
    { type: "file_read", sub: "main", path: `${D}/README.md` },
  ]);
});
