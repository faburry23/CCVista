// Turn-cost outliers (phase 9.12): a turn that cost far more than the session's usual one
// is worth a look (a runaway loop, a huge file read twice). For looking back: no
// notification. The turns, recap and cost panes mark them; the setting `outliers` turns
// the marks off.
import { useMemo } from "react";

import { useEntries } from "./slice";
import { useBoard } from "../store/store";

/** The median of the costed turns; null with none. */
function median(costs: (number | null | undefined)[]): number | null {
  const sorted = costs
    .filter((c): c is number => c != null)
    .sort((a, b) => a - b);
  if (!sorted.length) return null;
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/** The indexes of `costs` at least `factor` times the median of the costed turns and at
 * least `min` dollars (so cheap sessions never flag); with fewer than 5 costed turns,
 * none. A null is a turn without a cost: skipped. */
export function outliers(
  costs: (number | null | undefined)[],
  factor = 3,
  min = 0.25,
): Set<number> {
  const out = new Set<number>();
  const m = median(costs);
  if (m == null || costs.filter((c) => c != null).length < 5) return out;
  costs.forEach((c, i) => {
    if (c != null && c >= min && c >= factor * m) out.add(i);
  });
  return out;
}

/** The session's costly turns: turn → how many times the usual turn it cost. Empty with
 * the setting `outliers` off. */
export function useCostly(): Map<number, number> {
  const turns = useEntries<{ turn: number; cost_usd?: number | null }>("turns");
  const on = useBoard((s) => s.settings.outliers !== false);
  return useMemo(() => {
    const out = new Map<number, number>();
    if (!on) return out;
    const costs = turns.map((t) => t.cost_usd);
    const m = median(costs) ?? 0;
    for (const i of outliers(costs))
      out.set(turns[i].turn, m > 0 ? Math.round((costs[i] ?? 0) / m) : 0);
    return out;
  }, [turns, on]);
}

/** The mark's title: "about 9× this session's usual turn". */
export const costlyTitle = (times: number): string =>
  `about ${times}× this session's usual turn`;
