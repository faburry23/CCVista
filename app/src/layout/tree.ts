// The layout tree (PLAN 9.3), in the reference's format so saved layouts keep working:
//   {"split": "right"|"down", "size": 0.6, "first": <node>, "second": <node>}
//   {"view": "commands", "args": {}}
// `right` puts first on the left, `down` first on top; `size` is the first child's share.
// A leaf also carries `id`, its name within the layout (`l1`, `l2`…): the same through a
// split, a close, a swap and a resize, and saved with the layout. A layout saved without
// them (before 2026-12-23, or by a board that old) is given them when it is loaded.

export interface LeafNode {
  view: string;
  args?: Record<string, unknown>;
  /** The subscription this leaf shows, `s2`, `s3`…; absent: `main`, the strip's (note 17). */
  sub?: string;
  /** The leaf's name within its layout: what the board knows the pane by, wherever it
   * goes. Every leaf of a loaded layout, a preset or a split has one; only a tree written
   * by hand (a test) has none, and such a leaf is known by its path (`idOf`). */
  id?: LeafId;
}

export interface SplitNode {
  split: "right" | "down";
  size: number;
  first: LayoutNode;
  second: LayoutNode;
}

export type LayoutNode = LeafNode | SplitNode;

/** A node's place: "f" and "s" steps from the root ("" is the root). */
export type Path = string;

/** A leaf's name within its layout. */
export type LeafId = string;

/** What a saved id may be; anything else is replaced when the layout is loaded. */
const ID = /^[A-Za-z0-9_-]{1,32}$/;

export const isSplit = (n: LayoutNode): n is SplitNode => "split" in n;

/** `ccview todos --bell` (a layout saved by the previous tool) → its view and flags. */
function fromCommand(run: string): LeafNode | null {
  const words = run.trim().split(/\s+/);
  if (words.length < 2 || words[0] !== "ccview") return null;
  const flags: Record<string, string> = {
    "--bell": "bell",
    "--tail": "tail",
    "--no-status": "no_status",
  };
  const args: Record<string, unknown> = {};
  for (let i = 2; i < words.length; i++) {
    if (words[i] === "--idle" && i + 1 < words.length) {
      const n = Number(words[++i]);
      if (Number.isFinite(n)) args.idle = n;
    } else if (flags[words[i]]) args[flags[words[i]]] = true;
  }
  return Object.keys(args).length
    ? { view: words[1], args }
    : { view: words[1] };
}

/** A tree from JSON, or null when it is not one. Sizes are kept between 0.05 and 0.95.
 * Every leaf comes out with an id: its saved one, or a new one when it had none, one that
 * is not an id, or one another leaf of the tree has already (`withIds`).
 * Leaves saved by the previous tool are converted: `{"run": "ccview <view> ..."}` becomes
 * that view; a `{"claude": true}` leaf (its terminal) is dropped with its split. */
export function parse(raw: unknown): LayoutNode | null {
  const tree = parseNode(raw);
  return tree && withIds(tree);
}

function parseNode(raw: unknown): LayoutNode | null {
  if (!raw || typeof raw !== "object") return null;
  const o = raw as Record<string, unknown>;
  if (typeof o.view === "string") {
    const args =
      o.args && typeof o.args === "object"
        ? (o.args as Record<string, unknown>)
        : undefined;
    const sub =
      typeof o.sub === "string" && /^s\d+$/.test(o.sub) ? o.sub : undefined;
    const id = typeof o.id === "string" && ID.test(o.id) ? o.id : undefined;
    return {
      view: o.view,
      ...(args ? { args } : {}),
      ...(sub ? { sub } : {}),
      ...(id ? { id } : {}),
    };
  }
  if (typeof o.run === "string") return fromCommand(o.run);
  if (o.split !== "right" && o.split !== "down") return null;
  const first = parseNode(o.first);
  const second = parseNode(o.second);
  if (!first || !second) return first ?? second;
  const size =
    typeof o.size === "number" && Number.isFinite(o.size)
      ? Math.min(0.95, Math.max(0.05, o.size))
      : 0.5;
  return { split: o.split, size, first, second };
}

/** What the board knows a leaf by: its id, or its path when it has none. */
export const idOf = (leaf: LeafNode, path: Path): LeafId => leaf.id ?? path;

/** Every leaf with its path and what it is known by, first parts first. */
export function leaves(
  n: LayoutNode,
  path: Path = "",
): { path: Path; leaf: LeafNode; id: LeafId }[] {
  if (!isSplit(n)) return [{ path, leaf: n, id: idOf(n, path) }];
  return [...leaves(n.first, path + "f"), ...leaves(n.second, path + "s")];
}

/** Where the leaf known by `id` is, or null when the tree has none. */
export const pathOf = (n: LayoutNode, id: LeafId): Path | null =>
  leaves(n).find((l) => l.id === id)?.path ?? null;

/** What the leaf at `path` is known by, or null when there is no leaf there. */
export function idAt(n: LayoutNode, path: Path): LeafId | null {
  const at = nodeAt(n, path);
  return at && !isSplit(at) ? idOf(at, path) : null;
}

/** An id no leaf of the tree has: `l` and one more than the highest number in use. It
 * depends on the tree alone, so the same layout loaded twice gets the same ids. */
export function nextId(n: LayoutNode): LeafId {
  let max = 0;
  for (const { leaf } of leaves(n)) {
    const m = /^l(\d+)$/.exec(leaf.id ?? "");
    if (m) max = Math.max(max, Number(m[1]));
  }
  return `l${max + 1}`;
}

/** The tree with an id on every leaf, each one once: a leaf without one, or with one an
 * earlier leaf has, gets the next free one (`l1`, `l2`… in the order of `leaves` for a
 * tree that had none). The same tree when there was nothing to do. */
export function withIds(n: LayoutNode): LayoutNode {
  const seen = new Set<LeafId>();
  const lacking: Path[] = [];
  for (const { path, leaf } of leaves(n)) {
    if (leaf.id == null || seen.has(leaf.id)) lacking.push(path);
    else seen.add(leaf.id);
  }
  let tree = n;
  for (const path of lacking) {
    const old = nodeAt(tree, path) as LeafNode;
    // the leaf's own id is out of the way first: a second `l2` must not count as taken
    const { id: _was, ...rest } = old;
    void _was;
    const bare = replaceAt(tree, path, rest);
    tree = replaceAt(bare, path, { ...rest, id: nextId(bare) });
  }
  return tree;
}

export function nodeAt(n: LayoutNode, path: Path): LayoutNode | null {
  let cur: LayoutNode = n;
  for (const step of path) {
    if (!isSplit(cur)) return null;
    cur = step === "f" ? cur.first : cur.second;
  }
  return cur;
}

/** The tree with one split's size changed. */
export function withSize(n: LayoutNode, path: Path, size: number): LayoutNode {
  if (!isSplit(n)) return n;
  if (path === "") return { ...n, size: Math.min(0.95, Math.max(0.05, size)) };
  const [step, rest] = [path[0], path.slice(1)];
  return step === "f"
    ? { ...n, first: withSize(n.first, rest, size) }
    : { ...n, second: withSize(n.second, rest, size) };
}

/** The focused leaf grows by `delta` along an axis (the reference's `resize`, adapted to
 * `size` being the first child's share): the nearest split above the leaf on that axis
 * moves its divider. Sizes stay between 0.1 and 0.9, and between `minOf(split)` and
 * `1 - minOf(split)` when given (the 120 × 80 px a divider drag keeps, as a share of that
 * split on screen; review B.5). No such split, or no room: the same tree. */
export function resizeLeaf(
  n: LayoutNode,
  path: Path,
  axis: "right" | "down",
  delta: number,
  minOf: (split: Path) => number = () => 0,
): LayoutNode {
  for (let i = path.length - 1; i >= 0; i--) {
    const at = path.slice(0, i);
    const split = nodeAt(n, at);
    if (!split || !isSplit(split) || split.split !== axis) continue;
    const grow = path[i] === "f" ? delta : -delta;
    const size = Math.round((split.size + grow) * 1000) / 1000;
    const min = Math.max(0.1, minOf(at));
    const max = Math.min(0.9, 1 - minOf(at));
    if (min > max) return n; // the split is too small for two panes: leave it
    const clamped = Math.min(max, Math.max(min, size));
    return clamped === split.size ? n : withSize(n, at, clamped);
  }
  return n;
}

const leaf = (view: string): LeafNode => ({ view });
const row = (views: string[]): LayoutNode =>
  views.length === 1
    ? leaf(views[0])
    : {
        split: "right",
        size: 1 / views.length,
        first: leaf(views[0]),
        second: row(views.slice(1)),
      };
const rows = (grid: string[][]): LayoutNode =>
  grid.length === 1
    ? row(grid[0])
    : {
        split: "down",
        size: 1 / grid.length,
        first: row(grid[0]),
        second: rows(grid.slice(1)),
      };

const split = (
  direction: "right" | "down",
  size: number,
  first: LayoutNode,
  second: LayoutNode,
): LayoutNode => ({ split: direction, size, first, second });

const SHIPPED: Record<string, LayoutNode> = {
  one: leaf("commands"),
  two: row(["commands", "diffs"]),
  four: rows([
    ["commands", "diffs"],
    ["messages", "todos"],
  ]),
  eight: rows([
    ["commands", "diffs", "todos", "questions"],
    ["messages", "tests", "cost", "errors"],
  ]),
  // the owner's layout (2026-12-12): three columns of four, three and three panes, the
  // reading panes in the middle, the sizes as the owner left them, rounded
  ten: split(
    "right",
    0.7,
    split(
      "right",
      0.375,
      split(
        "down",
        0.2,
        leaf("todos"),
        split(
          "down",
          0.75,
          split("down", 0.47, leaf("tasks"), leaf("notes")),
          leaf("errors"),
        ),
      ),
      split(
        "down",
        0.2,
        leaf("turns"),
        split("down", 0.75, leaf("messages"), leaf("system")),
      ),
    ),
    split(
      "down",
      0.2,
      leaf("diffs"),
      split("down", 0.75, leaf("commands"), leaf("context")),
    ),
  ),
  twelve: rows([
    ["commands", "diffs", "todos", "questions"],
    ["messages", "tests", "cost", "errors"],
    ["turns", "files", "tasks", "context"],
  ]),
  default: rows([
    ["commands", "diffs", "todos"],
    ["messages", "tests", "cost"],
  ]),
};

/** The layouts that ship with the board, their leaves `l1`, `l2`… in the order of
 * `leaves`. */
export const PRESETS: Record<string, LayoutNode> = Object.fromEntries(
  Object.entries(SHIPPED).map(([name, tree]) => [name, withIds(tree)]),
);

/** Whether `name` is a preset: one of its own keys, not "constructor" or "__proto__",
 * which `in` also finds (review BRD-14: `#layout/constructor` broke the board). */
export const isPreset = (name: string): boolean =>
  Object.prototype.hasOwnProperty.call(PRESETS, name);

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Each leaf's rectangle in a unit square, for moving focus between neighbours. */
export function rects(
  n: LayoutNode,
  r: Rect = { x: 0, y: 0, w: 1, h: 1 },
  path: Path = "",
): Map<Path, Rect> {
  if (!isSplit(n)) return new Map([[path, r]]);
  const [a, b]: [Rect, Rect] =
    n.split === "right"
      ? [
          { ...r, w: r.w * n.size },
          { ...r, x: r.x + r.w * n.size, w: r.w * (1 - n.size) },
        ]
      : [
          { ...r, h: r.h * n.size },
          { ...r, y: r.y + r.h * n.size, h: r.h * (1 - n.size) },
        ];
  return new Map([
    ...rects(n.first, a, path + "f"),
    ...rects(n.second, b, path + "s"),
  ]);
}

/** Each split's rectangle in a unit square, with its direction and its first part's
 * share: where its divider is drawn. */
export function splitRects(
  n: LayoutNode,
  r: Rect = { x: 0, y: 0, w: 1, h: 1 },
  path: Path = "",
): { path: Path; rect: Rect; split: "right" | "down"; size: number }[] {
  if (!isSplit(n)) return [];
  const [a, b]: [Rect, Rect] =
    n.split === "right"
      ? [
          { ...r, w: r.w * n.size },
          { ...r, x: r.x + r.w * n.size, w: r.w * (1 - n.size) },
        ]
      : [
          { ...r, h: r.h * n.size },
          { ...r, y: r.y + r.h * n.size, h: r.h * (1 - n.size) },
        ];
  return [
    { path, rect: r, split: n.split, size: n.size },
    ...splitRects(n.first, a, path + "f"),
    ...splitRects(n.second, b, path + "s"),
  ];
}

/** Ids in an order that depends on nothing but the ids: `l1`, `l2`… by number, any other
 * after them by name. The board lists its leaves in it, so a leaf that stays is never
 * taken out of the page and put back when another moves. */
export function byId(a: LeafId, b: LeafId): number {
  const n = (id: LeafId) => {
    const m = /^l(\d+)$/.exec(id);
    return m ? Number(m[1]) : Infinity;
  };
  const [x, y] = [n(a), n(b)];
  return x !== y ? (x < y ? -1 : 1) : a < b ? -1 : a > b ? 1 : 0;
}

/** Every leaf in reading order: row by row from the top, left to right. */
export function readingOrder(n: LayoutNode): Path[] {
  const all = [...rects(n)];
  const row = (r: Rect) => Math.round((r.y + r.h / 2) * 1000);
  return all
    .sort(([, a], [, b]) => row(a) - row(b) || a.x - b.x)
    .map(([path]) => path);
}

/** Where the focus goes from `from` in a direction: the leaf beside it, and with none
 * there (an edge of the board) on in reading order, right and down to the next pane, left
 * and up to the previous one, around the board, so one arrow held down visits every pane
 * (the owner, 2026-12-01: a custom layout left panes unreachable). Moving a pane uses
 * `neighbour`, which stays strict. */
export function focusFrom(
  n: LayoutNode,
  from: Path,
  dir: "left" | "right" | "up" | "down",
): Path {
  const beside = neighbour(n, from, dir);
  if (beside !== from) return beside;
  const order = readingOrder(n);
  const i = order.indexOf(from);
  if (i < 0 || order.length < 2) return from;
  const step = dir === "right" || dir === "down" ? 1 : -1;
  return order[(i + step + order.length) % order.length];
}

/** The leaf next to `from` in a direction, or `from` when there is none. */
export function neighbour(
  n: LayoutNode,
  from: Path,
  dir: "left" | "right" | "up" | "down",
): Path {
  const all = rects(n);
  const me = all.get(from);
  if (!me) return leaves(n)[0]?.path ?? "";
  const [cx, cy] = [me.x + me.w / 2, me.y + me.h / 2];
  let best: [number, Path] | null = null;
  for (const [path, r] of all) {
    if (path === from) continue;
    const [x, y] = [r.x + r.w / 2, r.y + r.h / 2];
    const ok =
      dir === "left"
        ? r.x + r.w <= me.x + 1e-9
        : dir === "right"
          ? r.x >= me.x + me.w - 1e-9
          : dir === "up"
            ? r.y + r.h <= me.y + 1e-9
            : r.y >= me.y + me.h - 1e-9;
    if (!ok) continue;
    const d = Math.hypot(x - cx, y - cy);
    if (!best || d < best[0]) best = [d, path];
  }
  return best ? best[1] : from;
}

export type Side = "left" | "right" | "up" | "down";

/** The tree with the node at `path` replaced. */
export function replaceAt(
  n: LayoutNode,
  path: Path,
  node: LayoutNode,
): LayoutNode {
  if (path === "") return node;
  if (!isSplit(n)) return n;
  const [step, rest] = [path[0], path.slice(1)];
  return step === "f"
    ? { ...n, first: replaceAt(n.first, rest, node) }
    : { ...n, second: replaceAt(n.second, rest, node) };
}

/** Halve the leaf at `path`: a new pane with `view` goes on `side` of it (the reference's
 * `split_leaf`). Returns the tree and the new leaf's path and id; the leaf that was
 * there keeps its own. */
export function splitLeaf(
  n: LayoutNode,
  path: Path,
  side: Side,
  view: string,
): { tree: LayoutNode; path: Path; id: LeafId } {
  const old = nodeAt(n, path);
  if (!old || isSplit(old)) return { tree: n, path, id: path };
  const fresh: LeafNode = { view, id: nextId(n) };
  const split = side === "left" || side === "right" ? "right" : "down";
  const before = side === "left" || side === "up";
  const node: SplitNode = before
    ? { split, size: 0.5, first: fresh, second: old }
    : { split, size: 0.5, first: old, second: fresh };
  return {
    tree: replaceAt(n, path, node),
    path: path + (before ? "f" : "s"),
    id: fresh.id!,
  };
}

/** The tree without the leaf at `path`: its sibling takes the split's place (the
 * reference's `remove_leaf`). Null when it was the last leaf. */
export function removeLeaf(n: LayoutNode, path: Path): LayoutNode | null {
  if (path === "") return null;
  const parentPath = path.slice(0, -1);
  const parent = nodeAt(n, parentPath);
  if (!parent || !isSplit(parent)) return n;
  const sibling = path.endsWith("f") ? parent.second : parent.first;
  return replaceAt(n, parentPath, sibling);
}

/** The leaf at `path` showing subscription `sub` (`main`: none named; note 17). */
export function setLeafSub(n: LayoutNode, path: Path, sub: string): LayoutNode {
  const old = nodeAt(n, path);
  if (!old || isSplit(old)) return n;
  const { sub: _was, ...rest } = old;
  void _was;
  return replaceAt(n, path, sub === "main" ? rest : { ...rest, sub });
}

/** The leaf at `path` showing another view, its options starting fresh: it is another
 * pane, so it gets a new id, and nothing kept for the old one (a filter) comes along. */
export function changeView(
  n: LayoutNode,
  path: Path,
  view: string,
): LayoutNode {
  const old = nodeAt(n, path);
  if (!old || isSplit(old)) return n;
  // the leaf keeps the session it shows (note 17)
  const id = nextId(n);
  return replaceAt(
    n,
    path,
    old.sub ? { view, sub: old.sub, id } : { view, id },
  );
}

/** The two leaves exchanged, each whole, its id with it (the reference's `swap`). */
export function swapLeaves(n: LayoutNode, a: Path, b: Path): LayoutNode {
  const la = nodeAt(n, a);
  const lb = nodeAt(n, b);
  if (!la || !lb || isSplit(la) || isSplit(lb) || a === b) return n;
  return replaceAt(replaceAt(n, a, lb), b, la);
}
