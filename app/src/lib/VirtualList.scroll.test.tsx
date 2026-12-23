// Following pauses when the user scrolls up and follows again at the bottom (step 3.3's
// test, found missing by the re-read of 2026-12-10). The test DOM has no layout, so the
// list's heights are set by hand.
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";

import { VirtualList } from "./VirtualList";

afterEach(cleanup);

test("scrolling up pauses; scrolling back to the bottom follows again", () => {
  const onScrollUp = vi.fn();
  const onBottom = vi.fn();
  const items = Array.from({ length: 50 }, (_, i) => `row ${i}`);
  render(
    <VirtualList
      items={items}
      keyOf={(it) => it}
      render={(it) => <div>{it}</div>}
      atLatest={false}
      dividerAt={null}
      onScrollUp={onScrollUp}
      onBottom={onBottom}
    />,
  );
  const list = screen.getByTestId("vlist");
  Object.defineProperty(list, "scrollHeight", { value: 1000 });
  Object.defineProperty(list, "clientHeight", { value: 200 });
  // the user's scroll (a wheel first): one the list makes itself pauses nothing (3.11)
  const scrollTo = (top: number) => {
    fireEvent.wheel(list);
    list.scrollTop = top;
    fireEvent.scroll(list);
  };
  scrollTo(800); // the bottom
  expect(onBottom).toHaveBeenCalledTimes(1);
  expect(onScrollUp).not.toHaveBeenCalled();
  scrollTo(500); // up
  expect(onScrollUp).toHaveBeenCalledTimes(1);
  // down while paused, not at the bottom: the user reads on, the pause starts over
  // (it said "nothing" here, and the board caught up under a reader going downward)
  scrollTo(600);
  expect(onScrollUp).toHaveBeenCalledTimes(2);
  expect(onBottom).toHaveBeenCalledTimes(1);
  scrollTo(800); // the bottom again
  expect(onBottom).toHaveBeenCalledTimes(2);
});

test("a list that follows is not paused by a scroll down that stops short of the bottom", () => {
  const onScrollUp = vi.fn();
  const items = Array.from({ length: 50 }, (_, i) => `row ${i}`);
  render(
    <VirtualList
      items={items}
      keyOf={(it) => it}
      render={(it) => <div>{it}</div>}
      atLatest={true}
      dividerAt={null}
      onScrollUp={onScrollUp}
      onBottom={() => {}}
    />,
  );
  const list = screen.getByTestId("vlist");
  Object.defineProperty(list, "scrollHeight", { value: 1000 });
  Object.defineProperty(list, "clientHeight", { value: 200 });
  fireEvent.wheel(list);
  list.scrollTop = 300;
  fireEvent.scroll(list);
  expect(onScrollUp).not.toHaveBeenCalled();
});

test("a scrollbar drag is the user's scroll too (changes.md B1)", () => {
  const onScrollUp = vi.fn();
  const onBottom = vi.fn();
  const items = Array.from({ length: 50 }, (_, i) => `row ${i}`);
  render(
    <VirtualList
      items={items}
      keyOf={(it) => it}
      render={(it) => <div>{it}</div>}
      atLatest={false}
      dividerAt={null}
      onScrollUp={onScrollUp}
      onBottom={onBottom}
    />,
  );
  const list = screen.getByTestId("vlist");
  Object.defineProperty(list, "scrollHeight", { value: 1000 });
  Object.defineProperty(list, "clientHeight", { value: 200 });
  list.scrollTop = 800;
  fireEvent.scroll(list); // the list's own scroll: nothing
  expect(onBottom).not.toHaveBeenCalled();
  fireEvent.pointerDown(list); // the thumb grabbed
  list.scrollTop = 500;
  fireEvent.scroll(list);
  expect(onScrollUp).toHaveBeenCalledTimes(1);
  fireEvent.pointerUp(window); // released: the next scroll is the list's again
  list.scrollTop = 300;
  fireEvent.scroll(list);
  expect(onScrollUp).toHaveBeenCalledTimes(1);
});
