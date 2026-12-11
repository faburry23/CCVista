// Which subscription a pane reads (owner's note 17): a leaf names one, `main` by default.
// Each one's session is in the store's `subs`.
import { createContext, useContext } from "react";

import { emptySub, useBoard, type BoardState, type SubState } from "./store";

/** The subscription of the leaf a component is drawn in. */
export const SubContext = createContext("main");

/** The current subscription's name. */
export const useSubName = (): string => useContext(SubContext);

const EMPTY: SubState = emptySub();

/** Subscription `name`'s session in a state of the store (a `subscribe` callback's). */
export const subOf = (s: BoardState, name: string): SubState =>
  s.subs[name] ?? EMPTY;

/** A field of the current subscription's session, as `useBoard` reads the store. */
export function useSub<T>(selector: (s: SubState) => T): T {
  const name = useSubName();
  return useBoard((s) => selector(subOf(s, name)));
}

/** A subscription's session now, outside a component's render. */
export const getSub = (name: string): SubState =>
  subOf(useBoard.getState(), name);

/** The store change that sets `patch` on subscription `name`'s session, to spread into a
 * `setState` that may change board-wide fields in the same call (one call: the user-pane
 * bridge's subscription sees no half-state). */
export const subPatch = (
  s: BoardState,
  name: string,
  patch: Partial<SubState>,
): Pick<BoardState, "subs"> => ({
  subs: { ...s.subs, [name]: { ...subOf(s, name), ...patch } },
});

/** Set `patch` on subscription `name`'s session. */
export const setSub = (name: string, patch: Partial<SubState>): void =>
  useBoard.setState((s) => subPatch(s, name, patch));
