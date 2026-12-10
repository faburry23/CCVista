// Starting a replay of an archived session (PLAN 3.6): from Sessions, Home and a search
// hit. "Back to live" returns to the session shown when the first replay began (owner,
// 2026-12-09).
import type { BoardApi } from "../shell/context";
import { useBoard } from "../store/store";
import { useUi } from "../store/ui";

/** Replay session `id` at `speed` (0 = at once) on the board, over any screen or Home. */
export function startReplay(id: string, speed: number, api: BoardApi): void {
  api.send({ type: "replay", sub: "main", session: id, speed });
  useBoard.setState((s) => ({
    replaying: { session: id, speed },
    returnTo: s.replaying ? s.returnTo : (s.session?.id ?? null),
  }));
  useUi.setState({ screen: null, home: false });
}
