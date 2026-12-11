// Panes read slices through these hooks, of their leaf's subscription (note 17).
import { entries } from "../store/slices";
import { useSub } from "../store/sub";
import type { SliceName } from "../store/types";

/** A whole slice (todos, cost, questions...), or null before its snapshot. */
export function useWhole<T>(name: SliceName): T | null {
  return useSub((s) => (s.slices[name] as T | undefined) ?? null);
}

/** A keyed slice's entries in order (calls, diffs, turns...). */
export function useEntries<T>(name: SliceName): T[] {
  return entries<T>(useSub((s) => s.slices[name] ?? null));
}

const NO_FIELDS: Record<string, unknown> = Object.freeze({});

/** A keyed slice's other fields (counts and the like). */
export function useRest(name: SliceName): Record<string, unknown> {
  return useSub(
    (s) =>
      (s.slices[name] as { rest?: Record<string, unknown> } | undefined)
        ?.rest ?? NO_FIELDS,
  );
}
