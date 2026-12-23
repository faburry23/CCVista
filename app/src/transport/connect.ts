// Wire a transport to the store: every frame goes through applyFrame.
import { applyFrame } from "../store/apply";
import { type BoardState, useBoard } from "../store/store";
import type { Transport } from "./transport";
import { subPatch } from "../store/sub";

/** A new connection subscribes again: a browser tab at once, the app's window once the
 * strip knows what to follow (note 30; the strip puts the window's saved pin back once its
 * session is listed, FLW-4); the hub sends the running sessions right after its welcome,
 * an empty list when none runs (review BRD-12, note 30). Reset here, as
 * the connection opens and before any of its frames: done in Shell's effect, it ran after
 * the hub's first list had arrived and wiped it, so the next list, with a new session in
 * it, became the baseline and nothing asked (owner's note 22). */
const FRESH: Partial<BoardState> = {
  pinned: null,
  ended: null,
  live: [],
  liveKnown: false,
  liveChange: null,
  asking: null,
  settingsLoaded: false,
  noStore: null,
};

export function attach(t: Transport, now: () => number = Date.now): () => void {
  const offFrame = t.onFrame((frame) =>
    useBoard.setState((s) => {
      const next = applyFrame(s, frame, now());
      // with no database the hub answers `settings_get` with the error `no_store`
      // and never with the settings: that is "the settings came, empty", or the
      // app's window, which waits for them, never subscribes by itself
      // and its message is why, kept for the strip to say: nothing is saved meanwhile
      return frame.type === "error" && frame.code === "no_store"
        ? { ...next, settingsLoaded: true, noStore: frame.message }
        : next;
    }),
  );
  const offState = t.onState((connection) =>
    useBoard.setState((s) =>
      connection === "open"
        ? {
            connection,
            ...FRESH,
            // the strip's replay and its way back (other subscriptions are sent again
            // as the connection opens and refill as their frames come: note 17)
            ...subPatch(s, "main", { replaying: null, returnTo: null }),
          }
        : { connection },
    ),
  );
  return () => {
    offFrame();
    offState();
  };
}
