// Replays of archived sessions (PLAN 3.6): started from Sessions, Home and a search hit,
// each one a tab in the strip (▶, owner's note 35). "Back to live" returns to the session
// shown when the first replay began (owner, 2026-12-09).
import { follow, followNewest, trace } from "../shell/Strip";
import { useBoard } from "../store/store";
import type { ClientFrame } from "../store/types";
import { useUi } from "../store/ui";
import { localDay, parseTs } from "./format";
import { nextReq } from "./req";
import { setSub, subPatch } from "../store/sub";

type Send = (f: ClientFrame) => void;

/** A replay tab's words: the project's folder name · the session's local day. */
export function replayLabel(
  id: string,
  project: string | null,
  started: string | null,
): string {
  const name = (project ?? "").split(/[\\/]/).filter(Boolean).pop();
  const t = parseTs(started);
  return `${name || id.slice(0, 8)}${t == null ? "" : ` · ${localDay(t)}`}`;
}

/** Whether a replay at `speed` starts paused at its first turn: at full speed it would be
 * done on arrival, its controls greyed (issue 2; the owner's choice, 2026-12-22). */
export const startsPaused = (speed: number): boolean => speed === 0;

/** Replay session `id` at `speed` (0 = at once) on the board, over any screen or Home; its
 * tab goes to the end of the strip's row. The hub starts a replay over on each request:
 * coming back to a replay tab starts it again (owner's note 35). With `paused` it waits at
 * its first turn's prompt, the rest to come (issue 2). */
export function startReplay(
  id: string,
  speed: number,
  send: Send,
  label: string,
  sub = "main",
  paused = false,
): void {
  if (sub !== "main") {
    // a leaf's own subscription (note 17): no tab, the strip and the screens stay
    setSub(sub, { replaying: { session: id, speed } });
    send({ type: "replay", sub, session: id, speed });
    return;
  }
  // the id pairs a refusal (`error` with this `req`) with this ask (changes.md B5)
  const req = nextReq();
  send({
    type: "replay",
    sub: "main",
    session: id,
    speed,
    ...(paused ? { paused } : {}),
    req,
  });
  useBoard.setState((s) => ({
    ...subPatch(s, "main", {
      replaying: { session: id, speed },
      returnTo: s.subs.main.replaying
        ? s.subs.main.returnTo
        : (s.subs.main.session?.id ?? null),
    }),
    replayReq: { req, session: id },
    replayError: null,
    replayTabs: [
      ...s.replayTabs.filter((r) => r.session !== id),
      { session: id, label, speed },
    ],
  }));
  useUi.setState({ screen: null, home: false });
}

/** Leave the replay for the session shown before it, even ended; else the newest (owner,
 * 2026-12-09: it went to the hub's pick, which stays where it started). The tab stays. */
export function backToLive(send: Send): void {
  const back = useBoard.getState().subs.main.returnTo;
  trace(send, "back to live", { to: back });
  setSub("main", { replaying: null, returnTo: null });
  if (back) follow(back, send, "back to live");
  else followNewest(send);
}

/** × on a replay tab: it goes; the one on the board goes back to live. */
export function closeReplayTab(id: string, send: Send): void {
  const s = useBoard.getState();
  useBoard.setState({
    replayTabs: s.replayTabs.filter((r) => r.session !== id),
  });
  if (s.subs.main.replaying?.session === id) backToLive(send);
}
