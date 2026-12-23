// The layout on screen: splits with draggable dividers (8 px hit area, leaves at least
// 120 × 80 px), leaves with their pane frames, and zoom. Nothing moves by itself.
//
// The leaves are one flat list, each keyed by its id and placed by the rectangle the tree
// gives it; a split is drawn only as the box its divider moves in. A tree of elements
// shaped like the layout mounted a pane again whenever its depth changed (a split of it,
// a close beside it), whatever its key: with it went its open entries, its scroll, a
// game, a loaded page. The list is in the order of the ids, not of the tree, so a leaf
// that stays is never taken out of the page and put back (a frame loads again when it is).
import { useCallback, useEffect, useRef, useState } from "react";

import { useEdge } from "../lib/edge";
import { foundText, Needle, type Found } from "../lib/find";
import { driveSub, drivesSub, followSub, pauseSub } from "../lib/follow";
import { composing } from "../lib/keys";
import { copied, notify, whenCopied } from "../lib/notice";
import { LeafArgs, LeafContext, PANE_KEY, sendPaneKey } from "../lib/paneKeys";
import { dropUnshown } from "../lib/subs";
import { PANES } from "../panes/registry";
import { Home } from "../shell/Home";
import { PaneFrame, modeFor } from "../shell/PaneFrame";
import { useBoardApi } from "../shell/context";
import { useBoard, type Selection } from "../store/store";
import { toggleZoom, useUi } from "../store/ui";
import {
  byId,
  isSplit,
  leaves,
  nodeAt,
  pathOf,
  rects,
  replaceAt,
  splitRects,
  withSize,
  type LeafId,
  type Path,
  type Rect,
} from "./tree";
import { SubContext, getSub, setSub, subOf } from "../store/sub";

export const MIN_LEAF = { w: 120, h: 80 };

/** The smallest share a split's first or second part may have on screen: MIN_LEAF over the
 * split's own size (0 when the split is not on screen, as in tests). Used by a divider drag
 * and by the resize keys alike. */
export function splitMin(at: Path, axis: "right" | "down"): number {
  const el = document.querySelector(`[data-split="${at}"]`);
  const box = el?.getBoundingClientRect();
  const total = axis === "right" ? (box?.width ?? 0) : (box?.height ?? 0);
  if (total <= 0) return 0;
  return (axis === "right" ? MIN_LEAF.w : MIN_LEAF.h) / total;
}

/** An element's size, kept current with ResizeObserver where there is one. A hidden
 * element (a leaf zoomed away, `display: none`) measures 0 × 0: that is not a size, so
 * the last real one is kept and the pane does not fall to its tile and back. */
export function useSize<T extends HTMLElement>(): [
  React.RefObject<T | null>,
  { w: number; h: number },
] {
  const ref = useRef<T>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () =>
      setSize((was) => {
        const now = { w: el.clientWidth, h: el.clientHeight };
        return now.w === 0 && now.h === 0 && (was.w || was.h) ? was : now;
      });
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return [ref, size];
}

const NO_ARGS: Record<string, unknown> = Object.freeze({});

function Leaf({
  path,
  id,
  view,
  args = NO_ARGS,
  sub,
  box,
  sizeOverride,
}: {
  /** Where the leaf is in the tree now: it changes when the layout does. */
  path: Path;
  /** What the leaf is known by, wherever it is: the focus, the zoom, its filter, the
   * selections it made and its following are kept under it. */
  id: LeafId;
  view: string;
  args?: Record<string, unknown>;
  /** The subscription the leaf shows (note 17): its pane reads that session. */
  sub: string;
  /** Where the leaf is on the board, in shares of it. */
  box: Rect;
  sizeOverride?: { w: number; h: number };
}) {
  const [ref, measured] = useSize<HTMLDivElement>();
  const size = sizeOverride ?? measured;
  const focused = useUi((s) => s.focused === id);
  const zoomed = useUi((s) => s.zoomed === id);
  // under a zoom, or while Home shows: hidden, still mounted (owner's note 35)
  const hidden = useUi((s) => (s.zoomed != null && s.zoomed !== id) || s.home);
  const windowVisible = useUi((s) => s.windowVisible);
  // a session switch starts every pane afresh, as the reference does (additions 6
  // "Session switch"; review PAN-7): no entry stays open by a seq of the old session
  // the leaf names its subscription: read here by name (the provider is below)
  const generation = useBoard((s) => subOf(s, sub).generation);
  const filterOpen = useUi((s) => s.filterOpen === id);
  const selection = useBoard((s) => subOf(s, sub).selection);
  const targeted = useBoard((s) => sub === "main" || sub in s.subTargets);
  const api = useBoardApi();
  const filter = useUi((s) => s.filters[id] ?? "");
  // the filter box's counter, as the pane reports it (9.9b)
  const [found, setFound] = useState<Found | null>(null);
  // the leaf's subscription's following (notes 38 and 17): every reading pane on it pauses
  // and catches up together
  const paused = useUi((s) => s.follow[sub]?.paused ?? false);
  const [target] = useState(() => new EventTarget());
  const filtering = useRef(false);
  filtering.current = filter !== "";
  useEffect(() => {
    // the shell sends keys to the leaf's element; the pane listens on its context
    const el = ref.current;
    if (!el) return;
    const relay = (e: Event) =>
      target.dispatchEvent(
        new CustomEvent(PANE_KEY, { detail: (e as CustomEvent).detail }),
      );
    el.addEventListener(PANE_KEY, relay);
    return () => el.removeEventListener(PANE_KEY, relay);
  }, [ref, target]);
  const me = `leaf:${id}`;
  const timeline = PANES[view]?.manifest.timeline !== false;
  const tile = modeFor(view, size) === "tile";
  // tiles and the panes of one current state stay at the latest (owner's note 38)
  const linked = timeline && !tile;
  const atLatest = linked ? !paused : true;
  // a filter pauses nothing: its pane shows what matches, nearest the board's place
  const pause = useCallback(() => {
    if (linked && !filtering.current) pauseSub(sub);
  }, [linked, sub]);
  // the pane's own follow (its list's bottom, a "back to the newest" note): only the pane
  // being read, or any while none is, catches the board up
  const follow = useCallback(() => {
    if (linked && drivesSub(sub, me)) followSub(sub);
  }, [linked, sub, me]);
  // the selection this leaf has answered: the one it was drawn with is not news (a pane
  // added, changed or moved after a click on a turn paused the board again: issue 35)
  const answered = useRef(selection);
  useEffect(() => {
    // a selection made elsewhere: this pane shows it, so it stops following; a pane that
    // shows one current state has nothing to show for it and keeps following
    if (answered.current === selection) return;
    answered.current = selection;
    if (selection && selection.origin !== me && timeline) pause();
  }, [selection, me, pause, timeline]);
  useEffect(() => {
    // f (End: the focused leaf) catches the board up, then every list goes to its newest;
    // a filtered pane keeps its matches
    const on = (e: Event) => {
      if ((e as CustomEvent).detail !== "catch_up") return;
      followSub(sub);
      if (filtering.current) return;
      ref.current
        ?.querySelectorAll(".vlist")
        .forEach((l) => l.scrollTo?.({ top: l.scrollHeight }));
    };
    target.addEventListener(PANE_KEY, on);
    return () => target.removeEventListener(PANE_KEY, on);
  }, [target, sub, ref]);
  const select = useCallback(
    (sel: Omit<Selection, "origin">) => {
      const full = { src: view, ...sel };
      setSub(sub, { selection: { ...full, origin: me } });
      // the frame's own type and subscription last: nothing in a selection replaces
      // them (issue 39)
      api.send({ ...full, type: "select", sub });
    },
    [api, me, view, sub],
  );
  const place = useCallback(
    (turn: number) => {
      driveSub(sub, me);
      if (getSub(sub).selection?.turn === turn) return;
      setSub(sub, { selection: { turn, soft: true, src: view, origin: me } });
    },
    [me, view, sub],
  );
  const setFilter = (text: string) =>
    useUi.setState((s) => ({ filters: { ...s.filters, [id]: text } }));
  const { edge, unread } = useEdge(PANES[view], focused || zoomed);
  return (
    <div
      ref={ref}
      className="leaf"
      data-path={path}
      data-leaf={id}
      style={hidden ? { display: "none" } : cssBox(box)}
    >
      <LeafContext.Provider value={target}>
        <SubContext.Provider value={sub}>
          <LeafArgs.Provider value={args}>
            <Needle.Provider value={filter}>
              {targeted ? (
                <PaneFrame
                  key={generation}
                  view={view}
                  size={size}
                  edge={edge}
                  unread={unread}
                  onFocus={() => useUi.setState({ focused: id })}
                  onTitleDoubleClick={() => toggleZoom(id)}
                  onTitleContextMenu={() =>
                    useUi.setState({ focused: id, menu: true })
                  }
                  pane={{
                    size,
                    visible: !hidden && windowVisible,
                    focused,
                    zoomed,
                    toggleZoom: () => toggleZoom(id),
                    selection,
                    select,
                    place,
                    copy: (text: string) => {
                      whenCopied(api.copy(text), () => notify(copied(text)));
                    },
                    requestHistory: (turn: number) => api.history(turn, sub),
                    filter,
                    setFound,
                    atLatest,
                    pause,
                    follow,
                    args,
                    setArgs: (next: Record<string, unknown>) =>
                      useUi.setState((s) => {
                        // the leaf as it is now, wherever it is: all it has stays
                        // (its id, its subscription) but the options
                        const at = pathOf(s.tree, id);
                        const old = at == null ? null : nodeAt(s.tree, at);
                        if (at == null || !old || isSplit(old)) return {};
                        return {
                          tree: replaceAt(s.tree, at, { ...old, args: next }),
                        };
                      }),
                  }}
                />
              ) : (
                // a subscription the board no longer follows (a layout saved with one)
                <div className="pane-empty dim">
                  Show another session here… in the pane menu
                </div>
              )}
            </Needle.Provider>
            {filterOpen ? (
              <div className="filter-bar">
                <input
                  className="filter-box"
                  autoFocus
                  aria-label="filter"
                  value={filter}
                  onChange={(e) => setFilter(e.target.value)}
                  onKeyDown={(e) => {
                    if (composing(e.nativeEvent)) return;
                    if (e.key === "Escape") {
                      // the box's own Escape, and only that: the board's would go on
                      // to leave the zoom
                      e.stopPropagation();
                      setFilter("");
                      useUi.setState({ filterOpen: null });
                    } else if (e.key === "Enter") {
                      // like an editor's find: Enter the next match, Shift+Enter the previous
                      e.preventDefault();
                      sendPaneKey(
                        target,
                        e.shiftKey ? "find_prev" : "find_next",
                      );
                    }
                  }}
                />
                {filter && found ? (
                  <>
                    <span className="find-count" aria-label="matches">
                      {foundText(found)}
                    </span>
                    {found.steps !== false && found.total > 0 ? (
                      <>
                        <button
                          type="button"
                          className="find-step"
                          title="previous match (Shift+Enter)"
                          aria-label="previous match"
                          onClick={() => sendPaneKey(target, "find_prev")}
                        >
                          ↑
                        </button>
                        <button
                          type="button"
                          className="find-step"
                          title="next match (Enter)"
                          aria-label="next match"
                          onClick={() => sendPaneKey(target, "find_next")}
                        >
                          ↓
                        </button>
                      </>
                    ) : null}
                  </>
                ) : null}
              </div>
            ) : null}
            {filter && !tile ? (
              // the one marker a pane keeps: the strip says when the board is paused
              <span className="paused-marker">
                ⏸ paused · filter active, Esc
              </span>
            ) : null}
          </LeafArgs.Provider>
        </SubContext.Provider>
      </LeafContext.Provider>
    </div>
  );
}

function Divider({
  path,
  direction,
  size,
}: {
  path: Path;
  direction: "right" | "down";
  /** The first part's share: where the divider is in its split's box. */
  size: number;
}) {
  const onPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    const parent = e.currentTarget.parentElement;
    if (!parent) return;
    // the pointer stays the divider's until it is released, wherever it goes: over a web
    // page pane's native webview or outside the window the `pointerup` came to nobody and
    // the divider followed the mouse until the next click; no text is selected meanwhile
    // (changes.md B4, 2026-12-11)
    e.preventDefault();
    e.currentTarget.setPointerCapture?.(e.pointerId);
    const box = parent.getBoundingClientRect();
    const move = (ev: PointerEvent) => {
      const total = direction === "right" ? box.width : box.height;
      const pos =
        direction === "right" ? ev.clientX - box.left : ev.clientY - box.top;
      const min =
        (direction === "right" ? MIN_LEAF.w : MIN_LEAF.h) / Math.max(total, 1);
      const share = Math.min(1 - min, Math.max(min, pos / Math.max(total, 1)));
      useUi.setState((s) => ({ tree: withSize(s.tree, path, share) }));
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", up);
  };
  return (
    <div
      className={`divider divider-${direction}`}
      style={direction === "right" ? { left: pct(size) } : { top: pct(size) }}
      onPointerDown={onPointerDown}
      role="separator"
      aria-orientation={direction === "right" ? "vertical" : "horizontal"}
    />
  );
}

/** A rectangle of the unit square as CSS: shares of the board. */
const pct = (n: number) => `${Math.round(n * 1e6) / 1e4}%`;
const cssBox = (r: Rect) => ({
  left: pct(r.x),
  top: pct(r.y),
  width: pct(r.w),
  height: pct(r.h),
});
const WHOLE: Rect = { x: 0, y: 0, w: 1, h: 1 };

/** Each subscription but `main` follows its target again on every new connection (the
 * server forgets a client's subscriptions when it goes; note 17). */
function useSubTargets(): void {
  const api = useBoardApi();
  const open = useBoard((s) => s.connection === "open");
  useEffect(() => {
    if (!open) return;
    for (const [sub, target] of Object.entries(useBoard.getState().subTargets))
      api.send(
        "session" in target
          ? {
              type: "subscribe",
              sub,
              project: null,
              session: target.session,
              history: "all",
            }
          : {
              type: "replay",
              sub,
              session: target.replay,
              speed: target.speed,
            },
      );
  }, [open, api]);
}

/** The board's panes. `sizes` fixes leaf sizes (tests). */
/** A subscription other than `main` asks for its session's bookmarks and notes as main
 * does (Shell): once its session is known, and again on each switch and each connection.
 * Without them a notes pane on its leaf showed no notes, and its first save replaced that
 * session's (issue 39). */
function SubSaved({ sub }: { sub: string }) {
  const api = useBoardApi();
  const session = useBoard((s) => s.subs[sub]?.session?.id ?? null);
  const switches = useBoard((s) => s.subs[sub]?.generation ?? 0);
  const open = useBoard((s) => s.connection === "open");
  useEffect(() => {
    if (!session || !open) return;
    api.send({ type: "marks_get", sub });
    api.send({ type: "notes_get", sub });
  }, [api, sub, session, switches, open]);
  return null;
}

export function Board({
  sizes,
}: {
  sizes?: Record<Path, { w: number; h: number }>;
}) {
  const tree = useUi((s) => s.tree);
  const zoomed = useUi((s) => s.zoomed);
  const home = useUi((s) => s.home);
  useSubTargets();
  // a subscription whose last leaf went with a layout change is given up (issue 39).
  // On the layout alone: a session shown here is followed a moment before its leaf
  // carries its name (showHere)
  const api = useBoardApi();
  useEffect(() => dropUnshown(api.send), [tree, api]);
  // a string: a new array on every read would draw the board again each time
  const others = useBoard((s) =>
    Object.keys(s.subs)
      .filter((n) => n !== "main")
      .join(" "),
  );
  // a zoom on a leaf the layout does not have hides nothing
  const zoomedOn = zoomed != null && pathOf(tree, zoomed) != null;
  const boxes = rects(tree);
  const list = leaves(tree).sort((a, b) => byId(a.id, b.id));
  return (
    <div
      className={`board${zoomedOn ? " zoomed" : ""}${home ? " home-on" : ""}`}
      data-testid="board"
    >
      {home ? <Home /> : null}
      {others
        ? others.split(" ").map((sub) => <SubSaved key={sub} sub={sub} />)
        : null}
      {list.map(({ path, leaf, id }) => (
        <Leaf
          key={id}
          path={path}
          id={id}
          view={leaf.view}
          args={leaf.args}
          sub={leaf.sub ?? "main"}
          // zoomed: the leaf fills the board (the others hide themselves)
          box={zoomed === id ? WHOLE : boxes.get(path)!}
          sizeOverride={sizes?.[path]}
        />
      ))}
      {zoomedOn
        ? null // zoomed there is nothing to drag
        : splitRects(tree).map(({ path, rect, split, size }) => (
            <div
              key={path}
              className="split-box"
              data-split={path}
              style={cssBox(rect)}
            >
              <Divider path={path} direction={split} size={size} />
            </div>
          ))}
    </div>
  );
}
