// Short notices in the strip (additions.md section 6, the reference's toasts): one line,
// shown for 3 s, the newest replacing the one before. "copied command (3 lines)",
// "turn 12 is not in this session", "zoomed · z shows every pane".
import { useEffect, useState } from "react";
import { create } from "zustand";

export const NOTICE_MS = 3000;

export const useNotice = create<{ text: string; at: number } | null>(
  () => null,
);

export function notify(text: string, now: number = Date.now()): void {
  useNotice.setState({ text, at: now }, true);
}

/** The notice to show now; its own timer hides it (no timer when there is none). */
export function useCurrentNotice(): string | null {
  const notice = useNotice();
  const [shown, setShown] = useState<string | null>(null);
  useEffect(() => {
    if (!notice) return;
    setShown(notice.text);
    const t = setTimeout(() => setShown(null), NOTICE_MS);
    return () => clearTimeout(t);
  }, [notice]);
  return shown;
}

/** What the board's `copy` gives: whether the clipboard took the text. A stand-in that
 * gives nothing (a test's `copy: () => {}`) counts as taken. */
export type Copied = Promise<boolean> | void;

export const NOT_COPIED = "not copied";

/** Put `text` on the clipboard: false when the browser refused the write (the window
 * not focused, no user action) or has no clipboard. */
export function toClipboard(text: string): Promise<boolean> {
  try {
    const write = navigator.clipboard?.writeText(text);
    return write
      ? write.then(
          () => true,
          () => false,
        )
      : Promise.resolve(false);
  } catch {
    return Promise.resolve(false);
  }
}

/** Run `then` once the copy succeeded; say "not copied" when it was refused (issue 39:
 * "copied" was said whether or not the clipboard took the text). */
export function whenCopied(done: Copied, then: () => void): void {
  const settle = (ok: boolean) => (ok ? then() : notify(NOT_COPIED));
  if (done instanceof Promise) void done.then(settle, () => settle(false));
  else then();
}

/** "copied 3 lines". */
export function copied(text: string): string {
  const lines = text.split("\n").length;
  return `copied ${lines} line${lines === 1 ? "" : "s"}`;
}
