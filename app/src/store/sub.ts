// Which subscription a pane reads (owner's note 17): a leaf names one, `main` by default.
// `main`'s session is the store's top-level fields until step 4.16; another's is in `subs`.
import { createContext, useContext } from "react";

import { emptySub, useBoard, type BoardState, type SubState } from "./store";

/** The subscription of the leaf a component is drawn in. */
export const SubContext = createContext("main");

/** The current subscription's name. */
export const useSubName = (): string => useContext(SubContext);

const EMPTY: SubState = emptySub();

/** Subscription `name`'s session in a state of the store (a `subscribe` callback's). */
export const subOf = (s: BoardState, name: string): SubState =>
  name === "main" ? s : (s.subs[name] ?? EMPTY);

/** A field of the current subscription's session, as `useBoard` reads the store. */
export function useSub<T>(selector: (s: SubState) => T): T {
  const name = useSubName();
  return useBoard((s) => selector(subOf(s, name)));
}

/** A subscription's session now, outside a component's render. */
export const getSub = (name: string): SubState =>
  subOf(useBoard.getState(), name);
