# Writing a pane

This page is about the board's built-in panes: React modules inside this repository. To
write a pane of your own without changing ccboard (a folder with a web page, run in a
sandbox), read [USER_PANES.md](USER_PANES.md) instead: what follows is for built-in
panes, and a user pane's manifest and data differ (`session` and `system` in `slices`
are refused in a user pane's manifest, for one).

A pane is one module of the board that shows one kind of information: commands, diffs,
cost and so on. Each pane lives in its own folder, `app/src/panes/<name>/`: an
`index.tsx` that exports `definePane({ manifest, Tile, Full })`, and a test
(`panes/commands/` splits the same into `index.ts`, `manifest.ts`, `Full.tsx` and
`data.ts`; a list pane, it has no tile).

A **state pane** (cost, to-dos, git) has two renderings. The **tile** is small: a few
lines, no scrolling, shown when the pane's rectangle is below the size its manifest
declares. The **full view** is large: everything, with scrolling and controls. The board
picks one by size; the user does not. A **list pane** (commands, diffs, messages) has no
tile (`tile: false`): its full view shows at every size ([SPEC](SPEC.md) Appendix E.9.1).

## The manifest

```ts
export interface PaneManifest {
  id: string;                      // "commands"
  title: string;                   // "Commands"
  kind: "passive" | "active";
  slices: (SliceName | "status" | "events" | "session" | "system")[];
                                   // what the pane reads, e.g. ["calls", "status"]
  tileThreshold?: { w: number; h: number }; // a state pane: the tile when the leaf is smaller (CSS px)
  tile?: false;                    // a list pane: no tile, the full view at every size
  timeline?: boolean;              // false for one current state (cost, to-dos): a selection
                                   // made elsewhere never pauses it; default true
  filter?: boolean;                // true for a pane that reads props.filter: only there does
                                   // the filter key open the box; elsewhere the strip says
                                   // "<title> has no filter"
}
```

A pane gives `tileThreshold` and a `Tile`, or `tile: false` and no `Tile`: `definePane`
refuses any other mix.

A **passive** pane only redraws when new data arrives and may stay visible all day. An
**active** pane (a game, an animated chart) has its own loop, which runs only while the
pane is visible and focused or zoomed.

## The props

```ts
export interface PaneProps {
  mode: "tile" | "full";
  size: { w: number; h: number };  // the leaf's CSS px, title row included (9.8); show what
                                   // fits with lib/fit's fit(size, blocks)
  visible: boolean;                // false when hidden, zoomed away, or the window is hidden
  focused: boolean;
  zoomed: boolean;                 // the leaf fills the board
  toggleZoom(): void;              // zoom it, or back (a double-click on the title row)
  selection: Selection | null;
  select(sel: Omit<Selection, "origin">): void;
  place(turn: number): void;       // a user's scroll reached this turn: the board's place,
                                   // a soft selection never sent (note 38); a reading pane
                                   // passes lib/jump's userTop(...) as its list's onUserTop
  copy(text: string): void;
  requestHistory(turn: number): Promise<BoardEvent[]>;
  filter: string;                  // current filter text for this pane ("" when none)
  setFound(found: {index: number; total: number; steps?: boolean} | null): void;
                                   // the filter box's counter ("3 of 12"; 9.9b); lib/find's
                                   // useFind steps a list pane, useFindCount counts only
  atLatest: boolean; pause(): void; follow(): void;
                                   // the board's one following state (note 38): a pause
                                   // pauses the board, a tile's never does
  args: Record<string, unknown>;   // the leaf's own settings, saved with the layout
  setArgs(args: Record<string, unknown>): void;
}
```

## Rules

- Read data **only** from the store slices listed in the manifest, with the store's
  hooks. A session's data (its slices, events, status, selection) is read with `useSub`
  (`store/sub.ts`) or `lib/slice.ts`'s hooks, never `useBoard`: they read the session of
  the leaf's subscription, which may not be the strip's (owner's note 17); `useBoard` is
  for what is the board's (the connection, the settings). Never import the transport. Never use `fetch`, `localStorage`, or any browser
  API that reaches outside the page.
- Everything a pane shows must already be in a slice. If something is missing, add it to
  the slice in the Rust core (and to the frames), not to the pane.
- An active pane starts its loop in an effect that depends on
  `visible && (focused || mode === "full" && zoomed)` and stops it in the cleanup.
- Per-entry state (expanded, selected) lives in a `Map` keyed by the entry's own key (its
  `seq`, or its `id` where entries share a line, as errors do). A session switch mounts
  every pane afresh, so nothing carries over to the next session.
- Keys are listed in `lib/keys.ts` (`DEFAULT_KEYS`): a pane key names the panes that take
  it (`panes: [...]`), and a board or entries key reaches whichever pane listens. The
  pane acts on one with `usePaneKey(id, fn)`; the keys editor and the help read the same
  list, so a new key is added there, with its default.
- A pane that throws is caught by its frame's error boundary: the frame shows
  "failed · reload" and the other panes keep running. The error and its stack go to the
  browser's console (in the desktop app: right-click → Inspect in a dev build), not to
  the debug log: the board has no Tauri IPC and sends no error text to the server. The
  server's side of things (what the hub refused, a store write that failed, a webhook
  that did not post) is in `<app dir>/debug-logs/` when ccboard runs with `CCBOARD_DEBUG=1`.
- Every pane has a test that renders its views (the tile of a state pane, the full view)
  from a fixture and checks the key facts (counts, first line, status glyph).

## An example: a pane that counts prompts

Put this in `app/src/panes/prompts/index.tsx` and add `import "./prompts";` to
`app/src/panes/index.ts`. The tile shows the count; the full view lists each prompt
and selects its turn on a click.

```tsx
import { useMemo } from "react";

import { useSub } from "../../store/sub";
import { definePane } from "../definePane";
import type { PaneProps } from "../types";

// select the store's own array, filter outside the selector: a selector that returns a
// new array each time makes zustand render without end
const usePrompts = () => {
  const events = useSub((s) => s.events);
  return useMemo(() => events.filter((e) => e.kind === "UserPrompt"), [events]);
};

function Tile() {
  return <div>{usePrompts().length} prompts</div>;
}

function Full({ select, selection }: PaneProps) {
  return (
    <ol>
      {usePrompts().map((e) => (
        <li key={e.seq} className={selection?.turn === e.turn ? "selected" : ""} onClick={() => select({ turn: e.turn })}>
          {String(e.text)}
        </li>
      ))}
    </ol>
  );
}

const manifest = { id: "prompts", title: "Prompts", kind: "passive" as const, slices: ["events" as const], tileThreshold: { w: 300, h: 200 } };
export default definePane({ manifest, Tile, Full });
```

Long lists should use `lib/VirtualList.tsx`, follow with the board's `atLatest`,
`pause()` and `follow()` (one place in time for every reading pane), pass `userTop(...)`
(`lib/jump`) as the list's `onUserTop` so a scroll sets the board's turn, and place the
"── new ──" divider with `useNewDivider`. A
pane acts on a key listed for it in `lib/keys.ts` with `usePaneKey("failures_only", fn)`;
an active pane runs its loop with `useActiveLoop(props, step)`. `panes/commands/` is the
complete example.
