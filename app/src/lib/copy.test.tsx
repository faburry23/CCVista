// "copied" is said only when the clipboard took the text (issue 39, the third sweep's
// finding 13): the board said it whether or not the write was refused (the window not
// focused, no user action, as when a user pane calls `copy` by itself).
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import { register } from "../panes/registry";
import type { PaneProps } from "../panes/types";
import { BoardContext, type BoardApi } from "../shell/context";
import { Shell } from "../shell/Shell";
import { reset } from "../test/board";
import { useNotice } from "./notice";
import { copyResume } from "./resume";

afterEach(() => {
  reset();
  useNotice.setState(null, true);
  delete (navigator as { clipboard?: unknown }).clipboard;
});

/** jsdom has no clipboard: give it one, or none. */
const clipboard = (value: unknown) =>
  Object.defineProperty(navigator, "clipboard", { value, configurable: true });

/** A pane whose button copies two lines. */
const copier = () =>
  register({
    manifest: {
      id: "commands",
      title: "COMMANDS",
      kind: "passive" as const,
      slices: [],
      tileThreshold: { w: 300, h: 200 },
    },
    Tile: (p: PaneProps) => (
      <button type="button" data-testid="cp" onClick={() => p.copy("a\nb")}>
        copy
      </button>
    ),
    Full: () => null,
  });
const strip = () => screen.getByTestId("strip").textContent;
/** Click the pane's button and let the clipboard's answer arrive. */
const press = () =>
  act(async () => void fireEvent.click(screen.getByTestId("cp")));

test("a pane's copy says copied when the clipboard took the text, not copied when it refused (issue 39)", async () => {
  copier();
  let took = false;
  const api: BoardApi = {
    send: () => {},
    copy: () => Promise.resolve(took),
    history: async () => [],
  };
  render(
    <BoardContext.Provider value={api}>
      <Shell />
    </BoardContext.Provider>,
  );
  await press();
  expect(strip()).toContain("not copied");
  expect(strip()).not.toContain("copied 2 lines");
  took = true;
  await press();
  expect(strip()).toContain("copied 2 lines");
  expect(strip()).not.toContain("not copied");
});

test("the board's own copy asks the clipboard: a refusal, or no clipboard at all, is not copied (issue 39)", async () => {
  // no provider: the context's own copy, which is what main.tsx gives the board
  copier();
  render(<Shell />);
  const writeText = vi.fn((text: string) =>
    text ? Promise.reject(new Error("NotAllowedError")) : Promise.resolve(),
  );
  clipboard({ writeText });
  await press();
  expect(writeText).toHaveBeenCalledWith("a\nb");
  expect(strip()).toContain("not copied");
  writeText.mockImplementation(() => Promise.resolve());
  await press();
  expect(strip()).toContain("copied 2 lines");
  clipboard(undefined);
  await press();
  expect(strip()).toContain("not copied");
});

test("the resume command is said to be copied only when it was (issue 39)", async () => {
  const text = () => useNotice.getState()?.text;
  await act(async () =>
    copyResume("/w/demo", "s1", () => Promise.resolve(false)),
  );
  expect(text()).toBe("not copied");
  await act(async () =>
    copyResume("/w/demo", "s1", () => Promise.resolve(true)),
  );
  expect(text()).toBe("resume command copied");
  // a stand-in that gives nothing (the tests' `copy: () => {}`) says so at once
  useNotice.setState(null, true);
  copyResume("/w/demo", "s1", () => {});
  expect(text()).toBe("resume command copied");
});
