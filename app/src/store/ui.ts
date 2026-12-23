// The board's own state: the layout, which leaf is focused or zoomed, filters, the
// user's key changes and look. Kept apart from the session's data. A leaf is named here
// by its id (tree.ts), never by its place: what is kept for a pane goes where it goes.
import { create } from "zustand";

import {
  PRESETS,
  leaves,
  pathOf,
  removeLeaf,
  type LayoutNode,
  type LeafId,
} from "../layout/tree";
import { hint, type Changes } from "../lib/keys";
import { notify } from "../lib/notice";
import type { ThemeChoice } from "../lib/theme";

/** The screens over the board (PLAN 3.6). */
export type Screen = "settings" | "sessions" | "export" | "help" | "search";

export interface UiState {
  tree: LayoutNode;
  layoutName: string;
  zoomed: LeafId | null;
  focused: LeafId;
  filters: Record<LeafId, string>;
  /** The leaf whose filter box is open. */
  filterOpen: LeafId | null;
  followAgainSeconds: number;
  keys: Changes;
  theme: ThemeChoice;
  density: "comfortable" | "compact";
  /** The board's fonts as CSS font-family lists; "" is the bundled default. */
  fontSans: string;
  fontMono: string;
  /** The board's text size, 1 = 100 % (Cmd+ and Cmd- in the app; saved as ui_scale). */
  scale: number;
  windowVisible: boolean;
  /** Each subscription's following (owner's notes 38 and 17): paused on one place in time
   * for its reading panes, and the seconds before it catches up by itself. Absent: at the
   * latest. The strip shows `main`'s. */
  follow: Record<string, { paused: boolean; left: number }>;
  /** The screen over the board, if any (PLAN 3.6). */
  screen: Screen | null;
  /** Home (🏠) shows in place of the panes: every session as a card (owner's note 35). */
  home: boolean;
  /** The session this window was opened on (`&session=` in its address, note 10): the
   * first subscribe goes there while it runs; taken once. */
  startSession: string | null;
  /** The help section to show when the help screen opens (a heading's slug). */
  helpAt: string | null;
  /** A search hit opened: select its turn once its replay's session has arrived, which
   * is a session frame after `after` (the board's generation when the hit was opened: the
   * board may show that session already, review BRD-6). */
  jumpTo: { session: string; turn: number; after: number } | null;
  /** The pane menu is open (additions.md 6). */
  menu: boolean;
  /** The pin's pop-up is open (under the countdown; owner, 2026-12-09): the return waits. */
  pinPop: boolean;
  /** Seconds before the window goes back to the pinned tab, while it shows another and the
   * return is on; null otherwise. The strip shows it; the return fires at 0. */
  returnLeft: number | null;
  /** The step the pane menu opens at (the menu bar's Save layout as… / Load layout…). */
  menuStep: "name" | "layout" | null;
  /** A saved layout asked from the server, applied when its frame arrives. */
  pendingLayout: string | null;
  /** At startup, the board draws no pane until the saved layout ("last") has come, the
   * server said there is none, or LAYOUT_WAIT_MS passed: the default layout's panes
   * subscribed and drew for nothing, then gave way (the owner, 2026-12-03). Set by the
   * app's entry (main.tsx); off in tests unless they turn it on. */
  layoutWait: boolean;
}

export const initialUi = (): UiState => ({
  tree: PRESETS.default,
  layoutName: "default",
  zoomed: null,
  focused: leaves(PRESETS.default)[0].id,
  filters: {},
  filterOpen: null,
  followAgainSeconds: 20,
  keys: {},
  theme: "system",
  density: "comfortable",
  fontSans: "",
  fontMono: "",
  scale: 1,
  windowVisible: true,
  screen: null,
  home: false,
  startSession: null,
  helpAt: null,
  jumpTo: null,
  menu: false,
  pinPop: false,
  returnLeft: null,
  menuStep: null,
  pendingLayout: null,
  layoutWait: false,
  follow: {},
});

export const useUi = create<UiState>(() => initialUi());

export function resetUi(): void {
  useUi.setState(initialUi(), true);
}

/** Zoom the focused leaf, or back when one is zoomed. */
export function toggleZoom(id?: LeafId): void {
  const zoom = useUi.getState().zoomed == null;
  useUi.setState((s) => ({
    zoomed: s.zoomed != null ? null : (id ?? s.focused),
    focused: s.zoomed == null ? (id ?? s.focused) : s.focused,
  }));
  notify(
    zoom
      ? `zoomed · ${hint("zoom", useUi.getState().keys)} shows every pane`
      : "every pane",
  );
}

/** The filters and the open filter box of the layout in `s` that go on in `tree`. A
 * filter stays with its pane for as long as the pane itself stays: the same leaf (its
 * id) showing the same view, wherever it went (a move, a split, a close beside it). A
 * leaf that is gone, or that shows another view now (another layout loaded, whose ids
 * say nothing about this one's), takes its filter with it: an id is given again once
 * its leaf is gone, and the next pane to have it starts without a filter. */
export function keptFilters(
  s: Pick<UiState, "tree" | "filters" | "filterOpen">,
  tree: LayoutNode,
): Pick<UiState, "filters" | "filterOpen"> {
  const now = leaves(tree);
  const was = new Map(leaves(s.tree).map((l) => [l.id, l.leaf.view]));
  const stays = (id: LeafId) =>
    now.some((l) => l.id === id && l.leaf.view === was.get(id));
  return {
    filters: Object.fromEntries(
      Object.entries(s.filters).filter(([id, text]) => text && stays(id)),
    ),
    filterOpen:
      s.filterOpen != null && stays(s.filterOpen) ? s.filterOpen : null,
  };
}

/** Show `tree` as the layout: the first pane focused, nothing zoomed (the reference's
 * `_rebuild`), the leaf `focus` focused when given; the filters that go on with their
 * panes (`keptFilters`). */
export function setLayout(
  tree: LayoutNode,
  name?: string,
  focus?: LeafId,
): void {
  const now = leaves(tree);
  useUi.setState((s) => ({
    tree,
    layoutName: name ?? s.layoutName,
    zoomed: null,
    focused:
      focus != null && now.some((l) => l.id === focus) ? focus : now[0].id,
    ...keptFilters(s, tree),
  }));
}

/** Close the focused pane: its neighbour takes the room. The last pane stays. */
export function closePane(): void {
  const s = useUi.getState();
  const at = pathOf(s.tree, s.focused);
  if (at == null) return; // no pane has the focus
  const tree = removeLeaf(s.tree, at);
  if (tree == null) {
    notify(
      `the last pane stays · ${hint("pane_menu", s.keys)} changes it to another view`,
    );
    return;
  }
  setLayout(tree);
}
