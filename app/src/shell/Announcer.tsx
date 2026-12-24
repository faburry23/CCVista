// The board's one live region, and what feeds it (lib/announce.ts): the pane the keys
// now go to, and the entry now selected, each only when a key or a click of the person
// at this board caused it. What arrives from the server (new entries, another window's
// selection, a saved layout) is never said: a session that streams would not stop.
// The strip's notices are said here too, and the connection when it is lost and when it
// is back.
import { useEffect } from "react";

import { leaves } from "../layout/tree";
import { ANNOUNCE_MS, SAID_MS, lineOf, say, useSaid } from "../lib/announce";
import { useNotice } from "../lib/notice";
import { PANES } from "../panes/registry";
import { useBoard, type Selection } from "../store/store";
import { useUi } from "../store/ui";

/** The selected entry in the words its line shows, read from the pane the selection was
 * made in (else the focused one); when that pane draws no selected line, the first line
 * of the entry in the log; when there is none either, its turn. */
function entryWords(sub: string, sel: Selection): string {
  const leaf = sel.origin.startsWith("leaf:")
    ? sel.origin.slice("leaf:".length)
    : useUi.getState().focused;
  const drawn = Array.from(document.querySelectorAll<HTMLElement>(".leaf"))
    .find((l) => l.dataset.leaf === leaf)
    ?.querySelector(".selected");
  const words = lineOf(drawn?.textContent ?? "");
  if (words) return words;
  const e =
    sel.seq == null
      ? undefined
      : useBoard.getState().subs[sub]?.events.find((x) => x.seq === sel.seq);
  const first = lineOf(
    String(e?.summary ?? e?.text ?? "")
      .trim()
      .split("\n")[0],
  );
  return first ? `turn ${sel.turn}: ${first}` : `turn ${sel.turn}`;
}

function paneWords(id: string): string | null {
  const view = leaves(useUi.getState().tree).find((l) => l.id === id)?.leaf
    .view;
  return view == null ? null : `${PANES[view]?.manifest.title ?? view} pane`;
}

export function Announcer() {
  const { text, n } = useSaid();
  useEffect(() => {
    if (!text) return;
    const t = setTimeout(() => useSaid.setState({ text: "" }), SAID_MS);
    return () => clearTimeout(t);
  }, [text, n]);
  useEffect(() => {
    // whether a key or a click of this window is being handled now: the store changes
    // inside the handler, and a frame from the server never arrives inside one
    let acting = false;
    let done: ReturnType<typeof setTimeout> | undefined;
    const act = () => {
      acting = true;
      clearTimeout(done);
      done = setTimeout(() => (acting = false), 0);
    };
    const acts = ["keydown", "mousedown", "click", "change"];
    for (const a of acts) window.addEventListener(a, act, true);
    let pane: string | null = null;
    let entry: { sub: string; sel: Selection } | null = null;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const later = () => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        const parts = [
          pane == null ? null : paneWords(pane),
          entry == null ? null : entryWords(entry.sub, entry.sel),
        ].filter((p) => p != null);
        pane = null;
        entry = null;
        if (parts.length) say(parts.join(": "));
      }, ANNOUNCE_MS);
    };
    const offUi = useUi.subscribe((s, was) => {
      if (!acting || s.focused === was.focused) return;
      pane = s.focused;
      later();
    });
    const offBoard = useBoard.subscribe((s, was) => {
      if (!acting || s.subs === was.subs) return;
      for (const [sub, now] of Object.entries(s.subs)) {
        const sel = now.selection;
        // a scroll places the board in time without selecting (`soft`); another
        // window's selection carries that window's id
        if (!sel || sel === was.subs[sub]?.selection || sel.soft) continue;
        if (sel.origin !== "here" && !sel.origin.startsWith("leaf:")) continue;
        entry = { sub, sel };
        later();
      }
    });
    // a notice (the strip's line, 3 s) is said as it is shown, whatever caused it: it is
    // the board's answer to something, and it is one line
    const offNotice = useNotice.subscribe((notice) => {
      if (notice) say(notice.text);
    });
    // the connection: lost is said once, back is said once. The strip's own line counts
    // the seconds and the transport tries again and again: neither is said
    let everOpen = useBoard.getState().connection === "open";
    let lost: string | null = null;
    const offConnection = useBoard.subscribe((s, was) => {
      if (s.connection === was.connection) return;
      if (s.connection === "open") {
        if (lost != null) say("connected again");
        lost = null;
        everOpen = true;
        return;
      }
      const words =
        s.connection === "refused"
          ? "connection refused: open the address the server printed"
          : s.connection === "outdated"
            ? "this page is from another version of CCVista: reload"
            : everOpen
              ? "disconnected"
              : null; // not connected yet: the board is starting
      if (words == null || words === lost) return;
      lost = words;
      say(words);
    });
    return () => {
      offNotice();
      offConnection();
      for (const a of acts) window.removeEventListener(a, act, true);
      clearTimeout(done);
      clearTimeout(timer);
      offUi();
      offBoard();
      useSaid.setState({ text: "", n: 0 });
    };
  }, []);
  return (
    <div className="visually-hidden" role="status" aria-live="polite">
      {/* a new element each time: the same words said twice are said twice */}
      <span key={n}>{text}</span>
    </div>
  );
}
