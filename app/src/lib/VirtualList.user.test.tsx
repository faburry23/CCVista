// A user's scroll (wheel, touch, a key in the list) is told from one the list makes itself
// (a reveal, following): only the user's reports its top row and pauses (owner's note 38,
// step 3.11). The virtualizer is stood in for, so the row at an offset is known.
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

const ROW = 50;
const virtualizer = {
  getVirtualItems: () => [],
  getTotalSize: () => 0,
  scrollOffset: 0,
  measureElement: () => {},
  scrollToIndex: () => {},
  getVirtualItemForOffset: (offset: number) => {
    const index = Math.floor(offset / ROW);
    return { index, start: index * ROW, end: (index + 1) * ROW };
  },
};
vi.mock("@tanstack/react-virtual", () => ({
  useVirtualizer: () => virtualizer,
}));

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const items = Array.from({ length: 50 }, (_, i) => `row ${i}`);

async function list(reveal: number | null = null, revealKey: unknown = null) {
  const { VirtualList } = await import("./VirtualList");
  const calls = { top: [] as number[], up: 0, bottom: 0 };
  const el = (r: number | null, k: unknown) => (
    <VirtualList
      items={items}
      keyOf={(it) => it}
      render={(it) => <div>{it}</div>}
      atLatest={false}
      dividerAt={null}
      onScrollUp={() => void calls.up++}
      onBottom={() => void calls.bottom++}
      onUserTop={(i) => void calls.top.push(i)}
      reveal={r}
      revealKey={k}
    />
  );
  const r = render(el(reveal, revealKey));
  const node = screen.getByTestId("vlist");
  Object.defineProperty(node, "scrollHeight", { value: 2500 });
  Object.defineProperty(node, "clientHeight", { value: 200 });
  const scrollTo = (top: number) => {
    node.scrollTop = top;
    fireEvent.scroll(node);
  };
  return {
    calls,
    node,
    scrollTo,
    rerender: (k: unknown) => r.rerender(el(10, k)),
  };
}

test("a wheel then a scroll up reports the top row and pauses", async () => {
  const { calls, node, scrollTo } = await list();
  scrollTo(1000); // the list's own scroll: nothing
  expect(calls).toEqual({ top: [], up: 0, bottom: 0 });
  fireEvent.wheel(node);
  scrollTo(400);
  expect(calls.top).toEqual([8]);
  expect(calls.up).toBe(1);
});

test("a reveal's scroll reports nothing, even right after a wheel", async () => {
  const { calls, node, scrollTo, rerender } = await list();
  fireEvent.wheel(node);
  rerender({ turn: 3 }); // a selection elsewhere: the list scrolls itself
  scrollTo(500);
  expect(calls).toEqual({ top: [], up: 0, bottom: 0 });
});

test("250 ms after the last wheel the scroll is the list's again", async () => {
  vi.useFakeTimers();
  const { calls, node, scrollTo } = await list();
  fireEvent.wheel(node);
  act(() => void vi.advanceTimersByTime(250));
  scrollTo(400);
  expect(calls).toEqual({ top: [], up: 0, bottom: 0 });
  // a key inside the list is the user's too
  fireEvent.keyDown(node, { key: "PageUp" });
  scrollTo(300);
  expect(calls.top).toEqual([6]);
});
