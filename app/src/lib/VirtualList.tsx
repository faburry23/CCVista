// A long list that renders only the rows on screen (@tanstack/react-virtual) and keeps
// the scroll at the bottom while following. Scrolling up pauses (and so does scrolling
// on down a paused list, which starts the pause over); reaching the bottom follows again: only a scroll the user makes (wheel, touch, a key in the list, a pointer
// held on it: the scrollbar), never one
// the list makes itself (a reveal, following), so a reveal never loops back as a pause or
// a place (owner's note 38). Rows before `dividerAt` and after are split by "── new ──".
import { useVirtualizer } from "@tanstack/react-virtual";
import { useEffect, useRef, type ReactNode } from "react";

/** How long after the last wheel, touch or key a scroll is still the user's. */
const USER_MS = 250;

/** In a browser the list is virtual; the test DOM has no layout (and no ResizeObserver),
 * so there every row is drawn. */
const VIRTUAL = typeof ResizeObserver !== "undefined";

export interface VirtualListProps<T> {
  items: T[];
  render: (item: T, index: number) => ReactNode;
  keyOf: (item: T, index: number) => string;
  atLatest: boolean;
  dividerAt: number | null;
  /** The user scrolled up, or went on scrolling down a paused list without reaching its
   * bottom: the pane pauses, and a pause starts its countdown over. */
  onScrollUp(): void;
  onBottom(): void;
  estimate?: number;
  /** Bring this row into view (a selection made in another pane). */
  reveal?: number | null;
  /** What asked for the reveal (the selection): a new one scrolls again even to the same
   * row, which the user may have scrolled away from (review BRD-4). */
  revealKey?: unknown;
  /** This row flashes (the target of that selection). */
  flash?: number | null;
  /** Told the index of the first row on screen whenever it changes (a sticky turn head). */
  onTop?: (index: number) => void;
  /** Told the index of the first row on screen when the user scrolled it there (the
   * board's place in time, owner's note 38); never for a scroll the list makes. */
  onUserTop?: (index: number) => void;
  /** Where the revealed row goes: the top (a jump from another pane), or just into view
   * (stepping with the arrows). */
  revealAlign?: "start" | "auto";
}

export function VirtualList<T>({
  items,
  render,
  keyOf,
  atLatest,
  dividerAt,
  onScrollUp,
  onBottom,
  estimate = 48,
  reveal = null,
  revealKey,
  flash = null,
  onTop,
  onUserTop,
  revealAlign = "start",
}: VirtualListProps<T>) {
  const parent = useRef<HTMLDivElement>(null);
  const last = useRef(0);
  // a scroll is the user's for USER_MS after a wheel, touch or key in the list
  const userScroll = useRef(false);
  const userTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const userTop = useRef<number | null>(null);
  const notUser = () => {
    userScroll.current = false;
    if (userTimer.current != null) clearTimeout(userTimer.current);
    userTimer.current = null;
  };
  const byUser = () => {
    notUser();
    userScroll.current = true;
    userTimer.current = setTimeout(notUser, USER_MS);
  };
  // a scrollbar drag fires no wheel, touch or key: a pointer held down on the list is the
  // user's until it is released (changes.md B1, 2026-12-11)
  const dragging = useRef(false);
  const onPointerDown = () => {
    dragging.current = true;
    const done = () => {
      dragging.current = false;
      window.removeEventListener("pointerup", done);
      window.removeEventListener("pointercancel", done);
    };
    window.addEventListener("pointerup", done);
    window.addEventListener("pointercancel", done);
  };
  useEffect(() => notUser, []);
  // eslint-disable-next-line react-hooks/incompatible-library -- @tanstack/react-virtual's virtualizer is a mutable instance by design
  const v = useVirtualizer({
    count: items.length,
    getScrollElement: () => parent.current,
    estimateSize: () => estimate,
    overscan: 8,
  });
  // while following, the end is kept in view when a row is added and when the last row
  // grows (a running command's output, a test run's counts; SPEC E.4; changes.md B1):
  // the measured total moves then, the count does not
  const total = v.getTotalSize();
  useEffect(() => {
    if (atLatest && items.length > 0) {
      notUser();
      v.scrollToIndex(items.length - 1, { align: "end" });
    }
  }, [atLatest, items.length, total, v]);
  useEffect(() => {
    if (reveal != null && reveal >= 0) {
      notUser();
      v.scrollToIndex(reveal, { align: revealAlign });
    }
  }, [reveal, revealKey, revealAlign, v]);
  const onScroll = () => {
    const el = parent.current;
    if (!el) return;
    const atBottom = el.scrollTop + el.clientHeight >= el.scrollHeight - 4;
    if (userScroll.current || dragging.current) {
      // up pauses; down while paused, short of the bottom, is the user reading on:
      // the pause starts over (the board caught up under a reader going downward). A
      // list that follows is not paused by a scroll down: a wheel at its end, as a row
      // arrives, stops short of the new bottom
      const up = el.scrollTop < last.current;
      const on = el.scrollTop > last.current && !atLatest;
      if (atBottom) onBottom();
      else if (up || on) onScrollUp();
      const first = v.getVirtualItemForOffset(el.scrollTop)?.index;
      if (first != null && first !== userTop.current) {
        userTop.current = first;
        onUserTop?.(first);
      }
    }
    last.current = el.scrollTop;
  };
  // A hidden leaf (zoomed away, display: none) measures 0 high and the virtualizer
  // yields no rows: keep the rows it last gave, so nothing is drawn or laid out while
  // hidden, and nothing has to be torn down when the leaf comes back. (Drawing every
  // row there, as before, made un-zooming a long session wait seconds for the layout
  // of thousands of hidden rows.)
  const live = v.getVirtualItems();
  const kept = useRef<{ rows: typeof live; total: number }>({
    rows: live,
    total: 0,
  });
  if (live.length > 0 || !VIRTUAL)
    kept.current = { rows: live, total: v.getTotalSize() };
  // the items may have shrunk while hidden (a session switch): no row past the end
  const rows = kept.current.rows.filter((r) => r.index < items.length);
  // the first row actually on screen: `rows` starts with the overscan above it (the
  // owner, 2026-12-01: the turn head lagged a few entries behind)
  const offset = v.scrollOffset ?? 0;
  const top = (rows.find((r) => r.end > offset) ?? rows[0])?.index;
  useEffect(() => {
    if (top != null) onTop?.(top);
  }, [top, onTop]);
  // without layout at all (the test DOM) every row is drawn
  const all = !VIRTUAL && rows.length === 0 && items.length > 0;
  const row = (item: T, i: number) => (
    <div
      key={keyOf(item, i)}
      data-index={i}
      className={i === flash ? "flash" : undefined}
      ref={all ? undefined : v.measureElement}
    >
      {dividerAt === i ? <div className="new-divider">── new ──</div> : null}
      {render(item, i)}
    </div>
  );
  return (
    <div
      ref={parent}
      className="vlist"
      onScroll={onScroll}
      onWheel={byUser}
      onTouchMove={byUser}
      onKeyDown={byUser}
      onPointerDown={onPointerDown}
      data-testid="vlist"
    >
      {all ? (
        items.map(row)
      ) : (
        <div
          style={{
            // no spacer once the items are gone (a session switch while hidden)
            height: items.length ? kept.current.total : 0,
            position: "relative",
          }}
        >
          <div style={{ transform: `translateY(${rows[0]?.start ?? 0}px)` }}>
            {rows.map((r) => row(items[r.index], r.index))}
          </div>
        </div>
      )}
    </div>
  );
}
