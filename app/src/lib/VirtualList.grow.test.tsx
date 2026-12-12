// While following, the list keeps its end in view when the last row grows without a row
// being added (a running command's output): SPEC E.4's last rule (changes.md B1,
// 2026-12-11). The virtualizer is stood in for, so the measured total is set by hand.
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

const scrollToIndex = vi.fn();
let total = 100;
vi.mock("@tanstack/react-virtual", () => ({
  useVirtualizer: () => ({
    getVirtualItems: () => [],
    getTotalSize: () => total,
    scrollOffset: 0,
    measureElement: () => {},
    scrollToIndex,
    getVirtualItemForOffset: () => undefined,
  }),
}));

afterEach(cleanup);

test("a taller last row re-anchors the end while following", async () => {
  const { VirtualList } = await import("./VirtualList");
  const items = ["a", "b", "c"];
  const el = (atLatest: boolean) => (
    <VirtualList
      items={items}
      keyOf={(it) => it}
      render={(it) => <div>{it}</div>}
      atLatest={atLatest}
      dividerAt={null}
      onScrollUp={() => {}}
      onBottom={() => {}}
    />
  );
  const { rerender } = render(el(true));
  expect(scrollToIndex).toHaveBeenCalledTimes(1);
  expect(scrollToIndex).toHaveBeenLastCalledWith(2, { align: "end" });
  // the same rows, the last one taller: anchored again
  total = 160;
  act(() => rerender(el(true)));
  expect(scrollToIndex).toHaveBeenCalledTimes(2);
  // paused: a growing row moves nothing
  total = 220;
  act(() => rerender(el(false)));
  expect(scrollToIndex).toHaveBeenCalledTimes(2);
});
