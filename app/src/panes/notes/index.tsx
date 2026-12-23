// Notes (Appendix D; the reference's notes pane): the user's own notes for this session,
// sent to the server a second after the last keystroke (notes_set) and "saved" once it
// has answered with them, with timestamped
// entries (the new-entry key) and the bookmarks listed. Tile: the last entry's first line and the
// bookmark count. Full: the editor and the bookmarks.
import { useCallback, useEffect, useRef, useState } from "react";

import { fit, ShowsMore } from "../../lib/fit";
import { current, hint, keyName } from "../../lib/keys";
import { usePaneKey } from "../../lib/paneKeys";
import { ANSWER_WAIT_MS, nextReq } from "../../lib/req";
import { useBoardApi } from "../../shell/context";
import { useBoard } from "../../store/store";
import { useUi } from "../../store/ui";
import { definePane } from "../definePane";
import type { PaneManifest, PaneProps } from "../types";
import type { ClientFrame } from "../../store/types";
import { getSub, setSub, useSub, useSubName } from "../../store/sub";

/** The text sent for the session `sub` shows and not answered yet. */
function unanswered(sub: string): string | null {
  const s = getSub(sub);
  return s.notesSent?.session === s.session?.id
    ? (s.notesSent?.text ?? null)
    : null;
}

/** Sends `text` as the notes of `session`, under a request id of its own: unanswered
 * from then on, unless the server's notes are that text. The server's answer comes
 * back with the id, and so does its error when it saved nothing (the store pairs
 * both); a server that sends no id back is answered by the text, as before. */
function save(
  send: (f: ClientFrame) => void,
  sub: string,
  session: string,
  text: string,
): void {
  const req = nextReq();
  send({ type: "notes_set", sub, session, text, req });
  setSub(sub, {
    notesSent: text === getSub(sub).notes ? null : { session, text, req },
  });
}

/** Saved this long after the last change. */
export const SAVE_AFTER_MS = 1000;

const manifest: PaneManifest = {
  timeline: false,
  id: "notes",
  title: "Notes",
  kind: "passive",
  slices: ["session"],
  tileThreshold: { w: 380, h: 220 },
};

/** "## 14:05 · turn 7", the head of a new entry. */
export function stamp(now: Date, turn: number): string {
  const hh = String(now.getHours()).padStart(2, "0");
  const mm = String(now.getMinutes()).padStart(2, "0");
  return `## ${hh}:${mm} · turn ${turn}`;
}

/** The newest turn (the turns slice grows live). */
function useTurn(): number {
  return useSub((s) => {
    const t = (s.slices.turns as { order?: string[] } | undefined)?.order ?? [];
    return t.reduce(
      (m, k) => Math.max(m, Number(k) || 0),
      Number(s.meta.turns ?? 0),
    );
  });
}

function Tile() {
  const notes = useSub((s) => s.notes);
  const marks = useSub((s) => s.marks);
  const lines = notes.split("\n").filter((l) => l.trim());
  const lastHead = [...lines].reverse().find((l) => l.startsWith("## "));
  const body = lastHead
    ? lines[lines.indexOf(lastHead) + 1]
    : lines[lines.length - 1];
  return (
    <div className="notes-tile">
      <ShowsMore when />
      {lines.length === 0 ? <div className="dim">No notes yet</div> : null}
      {lastHead ? <div className="dim">{lastHead.slice(3)}</div> : null}
      {body ? <div>{body}</div> : null}
      <div className="dim">
        {marks.length} bookmark{marks.length === 1 ? "" : "s"}
      </div>
    </div>
  );
}

function Full(props: PaneProps) {
  const api = useBoardApi();
  const saved = useSub((s) => s.notes);
  // nothing is typed or saved before the session's notes have come: what was typed
  // over an empty editor would replace them (issue 39)
  const loaded = useSub((s) => s.notesLoaded);
  // with no database the server answers `notes_get` with the error `no_store` and never
  // with the notes: said, where "loading…" stayed for good (issue 39). The error names
  // no subscription and no request, so any `no_store` among the newest errors counts
  const noStore = useBoard((s) => s.errors.some((e) => e.code === "no_store"));
  const session = useSub((s) => s.session?.id ?? null);
  const open = useBoard((s) => s.connection === "open");
  // a refused connection sends nothing more, what was held included
  const refused = useBoard((s) => s.connection === "refused");
  const sub = useSubName();
  const marks = useSub((s) => s.marks);
  const markList = useSub((s) => s.markList);
  const keys = useUi((s) => s.keys);
  const turn = useTurn();
  const [text, setText] = useState(() => unanswered(sub) ?? saved);
  const [state, setState] = useState<"saved" | "editing">("saved");
  const area = useRef<HTMLTextAreaElement>(null);
  const editing = useRef(false);
  // the session the text in the editor was typed for (review PAN-1)
  const editFor = useRef(session);
  // the server's text replaces ours unless the user is typing; a switch drops the edit:
  // its save would go to the session the board follows now, which the server refuses
  // the edit not saved yet, with the session it was typed for: sent when the editor
  // goes away before its second is up (a zoom left, the pane swapped), which used to
  // lose it (issue 35)
  const unsaved = useRef<{ session: string; text: string } | null>(null);
  // the text sent and not answered yet: "saved" is said when the server's notes are
  // that text (its answer to `notes_set`), not as the frame is sent; with no
  // connection, or a data folder that cannot be written, no answer comes. Until it
  // does the server's notes are older than the editor's and do not replace them. Kept
  // in the store: an editor left and shown again starts from it
  useEffect(() => {
    if (editFor.current !== session) {
      editFor.current = session;
      editing.current = false;
      unsaved.current = null;
      setSub(sub, { notesSent: null });
      setState("saved");
    }
    if (unanswered(sub) === saved) setSub(sub, { notesSent: null });
    if (!editing.current && unanswered(sub) === null) setText(saved);
  }, [saved, session, sub]);
  // sent, the connection open, and no answer after the wait: said, where "saving…"
  // stayed for good with nothing in flight. The text stays in the editor; the next
  // keystroke sends again, and so does a connection that comes back
  const pending = useSub((s) =>
    s.notesSent?.session === s.session?.id ? s.notesSent : null,
  );
  const [noAnswer, setNoAnswer] = useState<typeof pending>(null);
  useEffect(() => {
    // an error for them has come: said at once, there is no answer to wait for
    if (!pending || pending.failed != null || !open) return;
    const t = setTimeout(() => setNoAnswer(pending), ANSWER_WAIT_MS);
    return () => clearTimeout(t);
  }, [pending, open]);
  const wasOpen = useRef(open);
  useEffect(() => {
    const back = open && !wasOpen.current;
    wasOpen.current = open;
    const again = unanswered(sub);
    if (!back || again == null || !session) return;
    save(api.send, sub, session, again);
  }, [open, api, sub, session]);
  useEffect(() => {
    if (state !== "editing" || !session || editFor.current !== session) return;
    const t = setTimeout(() => {
      save(api.send, sub, session, text);
      editing.current = false;
      unsaved.current = null;
      setState("saved");
    }, SAVE_AFTER_MS);
    return () => clearTimeout(t);
  }, [text, state, session, api, sub]);
  const out = useRef({ send: api.send, sub });
  out.current = { send: api.send, sub };
  useEffect(
    () => () => {
      const edit = unsaved.current;
      // only while the board still shows that session: after a switch the server
      // refuses the save, and the edit is dropped as before (review PAN-1)
      if (edit && getSub(out.current.sub).session?.id === edit.session) {
        save(out.current.send, out.current.sub, edit.session, edit.text);
      }
    },
    [],
  );
  const change = useCallback(
    (next: string) => {
      if (!loaded) return;
      editing.current = true;
      editFor.current = session;
      unsaved.current = session ? { session, text: next } : null;
      setText(next);
      setState("editing");
    },
    [session, loaded],
  );
  const newEntry = useCallback(() => {
    const head = stamp(new Date(), turn);
    const next = text.trim()
      ? `${text.replace(/\n*$/, "")}\n\n${head}\n\n`
      : `${head}\n\n`;
    change(next);
    requestAnimationFrame(() => {
      const el = area.current;
      if (!el) return;
      el.focus();
      el.setSelectionRange(next.length, next.length);
    });
  }, [text, turn, change]);
  usePaneKey("new_entry", newEntry);
  // 9.8c: the editor fills what is there; the bookmarks below it only when 120 px remain
  const blocks = [
    { key: "editor", h: 20 + 80 },
    { key: "marks", h: 120 },
  ];
  const shown = new Set(fit(props.size, blocks));
  return (
    <div className="notes-full">
      <ShowsMore when={shown.size < blocks.length} />
      <div className="dim notes-head">
        notes · {hint("new_entry", keys)} new entry ·{" "}
        {loaded
          ? state === "saved" && text === saved
            ? "saved"
            : open
              ? state === "saved" && pending?.failed != null
                ? `not saved: ${pending.failed}`
                : state === "saved" && pending != null && noAnswer === pending
                  ? "not saved: no answer"
                  : "saving…"
              : refused
                ? "not saved: refused"
                : "not saved yet: disconnected"
          : noStore
            ? "notes cannot be read"
            : "loading…"}
      </div>
      <textarea
        ref={area}
        className="notes-editor"
        aria-label="notes"
        value={text}
        readOnly={!loaded}
        onChange={(e) => change(e.target.value)}
        onKeyDown={(e) => {
          // the board leaves a text field its keys; this one is the pane's own: the
          // key set in Settings (it was always Ctrl+n, whatever the head said), when
          // it is a chord. A plain key is typed here, and is the pane's outside
          const key = current("new_entry", keys);
          if (/^(Cmd|Ctrl|Alt)\+/.test(key) && keyName(e.nativeEvent) === key) {
            e.preventDefault();
            newEntry();
          }
        }}
      />
      {shown.has("marks") ? (
        <div className="notes-marks" data-block="marks">
          {marks.length === 0 ? (
            <span className="dim">
              bookmarks: none yet ({hint("mark", keys)} on a turn;{" "}
              {hint("next_mark", keys)} jumps to the next)
            </span>
          ) : (
            <>
              <strong>
                bookmarks · {hint("next_mark", keys)} jumps to the next
              </strong>
              {markList.map((m) => (
                <div
                  key={`${m.turn}:${m.line ?? ""}`}
                  className="notes-mark"
                  onClick={() =>
                    props.select({ turn: m.turn, seq: m.line ?? null })
                  }
                >
                  ★ turn {m.turn}
                  {m.label ? <span className="dim"> {m.label}</span> : null}
                </div>
              ))}
            </>
          )}
        </div>
      ) : null}
    </div>
  );
}

export default definePane({ manifest, Tile, Full });
