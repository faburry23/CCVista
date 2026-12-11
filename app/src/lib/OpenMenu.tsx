// Small menus of choices in the thing they are about: Ctrl+O's in diffs and files (owner's
// note 11: open the file, or a diff of it written by the server to a `.diff` file the
// editor opens) and a sessions row's (note 16).
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";

import { openInEditor } from "./editor";
import { hint } from "./keys";
import { notify } from "./notice";
import { useBoardApi } from "../shell/context";
import { useBoard } from "../store/store";
import { setSub, useSub, useSubName } from "../store/sub";
import { useUi } from "../store/ui";

export interface Choice {
  label: string;
  run(): void;
}

/** The error codes a `file_diff` may be answered with. */
const DIFF_ERRORS = ["no_such_file", "bad_frame", "no_session"];

/** A small menu of numbered choices, in the thing it is about: the digits or Enter pick,
 * the arrows move, Escape or leaving it closes; it takes its keys before the board does.
 * With a `note`, it says that instead and offers nothing. */
export function ChoiceMenu({
  label,
  choices,
  note,
  onClose,
}: {
  label: string;
  choices: Choice[];
  note?: ReactNode;
  onClose(): void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [at, setAt] = useState(0);
  const shown = note ? [] : choices;
  useEffect(() => box.current?.focus(), []);
  const pick = (i: number) => {
    const c = shown[i];
    if (!c) return;
    onClose();
    c.run();
  };
  return (
    <div
      ref={box}
      className="open-menu"
      role="menu"
      aria-label={label}
      tabIndex={-1}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget as Node | null))
          onClose();
      }}
      onClick={(e) => e.stopPropagation()}
      onDoubleClick={(e) => e.stopPropagation()}
      onKeyDown={(e) => {
        const digit = Number(e.key);
        if (e.key === "Escape") onClose();
        else if (e.key === "ArrowDown")
          setAt(Math.min(at + 1, shown.length - 1));
        else if (e.key === "ArrowUp") setAt(Math.max(at - 1, 0));
        else if (e.key === "Enter") pick(at);
        else if (Number.isInteger(digit) && digit >= 1) pick(digit - 1);
        else return;
        // the board's own keys never see the menu's
        e.preventDefault();
        e.stopPropagation();
      }}
    >
      {note ? (
        <div className="dim">{note} · esc closes</div>
      ) : (
        <ul className="menu-items">
          {shown.map((c, i) => (
            <li
              key={c.label}
              role="menuitem"
              className={i === at ? "selected" : undefined}
              onMouseEnter={() => setAt(i)}
              onClick={() => pick(i)}
            >
              <span>
                <span className="dim">{i + 1}</span> {c.label}
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** Ctrl+O's menu, in the entry it is about. With no editor set it says so and offers
 * nothing. */
export function OpenMenu({
  choices,
  onClose,
}: {
  choices: Choice[];
  onClose(): void;
}) {
  const editor = useBoard((s) => String(s.settings.editor_url ?? "").trim());
  const keys = useUi((s) => s.keys);
  return (
    <ChoiceMenu
      label="open in editor"
      choices={choices}
      note={
        editor
          ? undefined
          : `no editor set: Settings (${hint("settings", keys)}) → Open in editor`
      }
      onClose={onClose}
    />
  );
}

/** Ask for a file's diff over a turn or the session; the answer opens it in the editor,
 * or says why there is none. Only the pane that asked acts on the answer. */
export function useFileDiff(): (
  path: string,
  scope: "turn" | "session",
  turn?: number,
) => void {
  const api = useBoardApi();
  const sub = useSubName();
  const reply = useSub((s) => s.fileDiff);
  const errors = useBoard((s) => s.errors);
  const asked = useRef(false);
  const newestBefore = useRef<(typeof errors)[number] | null>(null);
  useEffect(() => {
    if (!asked.current || !reply) return;
    asked.current = false;
    setSub(sub, { fileDiff: null });
    if (reply.file) openInEditor(api, reply.file, 1, sub);
    else notify(reply.note);
  }, [api, reply, sub]);
  useEffect(() => {
    // errors come with no request id: only a diff's own codes, after the ask, count
    if (!asked.current) return;
    const failed = errors
      .slice(errors.indexOf(newestBefore.current!) + 1)
      .find((e) => DIFF_ERRORS.includes(e.code));
    if (failed) {
      asked.current = false;
      notify(failed.message);
    }
  }, [errors]);
  return useCallback(
    (path, scope, turn) => {
      asked.current = true;
      const before = useBoard.getState().errors;
      newestBefore.current = before[before.length - 1] ?? null;
      setSub(sub, { fileDiff: null });
      api.send({
        type: "file_diff",
        sub,
        path,
        scope,
        ...(turn != null ? { turn } : {}),
      });
    },
    [api, sub],
  );
}
