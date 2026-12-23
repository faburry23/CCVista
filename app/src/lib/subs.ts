// The subscriptions a leaf can show besides the strip's (owner's note 17): a running
// session, or a replay of an archived one, in a pane of its own.
import { leaves, pathOf, setLeafSub, type LeafId } from "../layout/tree";
import { emptySub, useBoard } from "../store/store";
import type { ClientFrame } from "../store/types";
import { useUi } from "../store/ui";
import { followSub } from "./follow";
import { startReplay } from "./replay";

type Send = (f: ClientFrame) => void;
type Target = { session: string } | { replay: string; speed: number };

/** The lowest `sN` (N from 2) not followed yet. */
export function nextSub(taken: Record<string, unknown>): string {
  for (let n = 2; ; n++) if (!(`s${n}` in taken)) return `s${n}`;
}

/** Show `target` in the leaf `id`: a new subscription, its empty session made before
 * its first frame can come (a frame for an unknown subscription is dropped). */
export function showHere(
  id: LeafId,
  target: Target,
  send: Send,
  label = "",
): string {
  // a leaf already on another session gives that one up first (changes.md B2, 2026-12-11:
  // the previous subscription stayed followed with no leaf on it)
  if (leaves(useUi.getState().tree).find((l) => l.id === id)?.leaf.sub)
    backToMain(id, send);
  // a name a leaf still carries (a layout saved with one, reopened) is not reused: that
  // leaf would show a session the user did not put there
  const named = leaves(useUi.getState().tree).flatMap((l) =>
    l.leaf.sub ? [[l.leaf.sub, true] as const] : [],
  );
  const sub = nextSub({
    ...useBoard.getState().subTargets,
    ...Object.fromEntries(named),
  });
  useBoard.setState((s) => ({
    subTargets: { ...s.subTargets, [sub]: target },
    subs: { ...s.subs, [sub]: emptySub() },
  }));
  if ("session" in target)
    send({
      type: "subscribe",
      sub,
      project: null,
      session: target.session,
      history: "all",
    });
  else startReplay(target.replay, target.speed, send, label, sub);
  // no leaf moves: the zoom, the focus and the filters stay as they are
  useUi.setState((u) => {
    const at = pathOf(u.tree, id);
    return at == null ? {} : { tree: setLeafSub(u.tree, at, sub) };
  });
  return sub;
}

/** The leaf `id` back on the strip's session; its subscription ends when no other
 * leaf shows it. */
export function backToMain(id: LeafId, send: Send): void {
  const ui = useUi.getState();
  const here = leaves(ui.tree).find((l) => l.id === id);
  const sub = here?.leaf.sub;
  if (!here || !sub) return;
  const tree = setLeafSub(ui.tree, here.path, "main");
  useUi.setState({ tree });
  if (leaves(tree).some((l) => l.leaf.sub === sub)) return;
  endSub(sub, send);
}

/** Give up every subscription no leaf shows any more: a pane closed, a preset or a loaded
 * layout dropped its leaf, and the hub and the board went on following it until the page
 * was reloaded (issue 39; the fourth sweep, finding 3). The board calls it when its
 * layout changes. */
export function dropUnshown(send: Send): void {
  const shown = new Set(leaves(useUi.getState().tree).map((l) => l.leaf.sub));
  for (const sub of Object.keys(useBoard.getState().subTargets))
    if (!shown.has(sub)) endSub(sub, send);
}

/** The subscription `sub` ends: unfollowed at the hub, forgotten here. */
function endSub(sub: string, send: Send): void {
  // its following ends with it: the countdown stops and the name is clean for the next
  // session shown (changes.md B2: a session shown within 20 s inherited the pause)
  followSub(sub);
  useUi.setState((u) => {
    const follow = { ...u.follow };
    delete follow[sub];
    return { follow };
  });
  send({ type: "unsubscribe", sub });
  useBoard.setState((s) => {
    const subTargets = { ...s.subTargets };
    const subs = { ...s.subs };
    delete subTargets[sub];
    delete subs[sub];
    return { subTargets, subs };
  });
}
