// The keyboard's focus in a screen or a menu drawn over the board: it goes in when the
// thing opens, Tab stays inside while it is open, and it goes back where it was when the
// thing closes. The board's keys are read from `window` whatever has the focus, so this
// changes no key: it is for who follows the focus (a screen reader, Tab).
import { useEffect, useRef, type RefObject } from "react";

import { useUi } from "../store/ui";

const STOPS =
  'a[href], button, input:not([type="hidden"]), select, textarea, [tabindex]';

/** What Tab stops at inside `box`, in the page's order. */
export function tabStops(box: HTMLElement): HTMLElement[] {
  return Array.from(box.querySelectorAll<HTMLElement>(STOPS)).filter(
    (el) =>
      !el.hasAttribute("disabled") &&
      el.getAttribute("tabindex") !== "-1" &&
      el.closest("[hidden]") == null,
  );
}

/** Where the focus goes back to: where it was, except a button a click left it on (some
 * browsers focus a clicked button). Given back after a key closed the screen, that button
 * would show the keyboard's ring and take Enter and Space, which it did not before. */
function backTo(at: Element | null): Element | null {
  if (!at?.matches("button, a[href], [role=button]")) return at;
  try {
    return at.matches(":focus-visible") ? at : null;
  } catch {
    return null; // a browser without the selector
  }
}

/** Keep the focus in `box` while `open`. `box` needs `tabIndex={-1}`: it takes the focus
 * itself when nothing inside did (a field with `autoFocus` does). `step` is whatever
 * names the content (the screen, the menu's step): when it changes and the focus was
 * lost with the old content, it goes in again. */
export function useDialogFocus(
  box: RefObject<HTMLElement | null>,
  open: boolean,
  step: unknown = null,
): void {
  // where the focus was: read while rendering, because a field with `autoFocus` has it
  // before any effect runs
  const opener = useRef<Element | null>(null);
  const was = useRef(false);
  if (open && !was.current) opener.current = backTo(document.activeElement);
  was.current = open;
  useEffect(() => {
    if (!open) return;
    const el = box.current;
    if (el && !el.contains(document.activeElement)) el.focus();
  }, [box, open, step]);
  useEffect(() => {
    if (!open) return;
    let tabbed: "on" | "back" | null = null;
    const edge = (back: boolean): HTMLElement | null => {
      const el = box.current;
      if (!el) return null;
      const stops = tabStops(el);
      return (back ? stops[stops.length - 1] : stops[0]) ?? el;
    };
    const onKey = (e: KeyboardEvent) => {
      tabbed = e.key === "Tab" ? (e.shiftKey ? "back" : "on") : null;
      const el = box.current;
      if (tabbed == null || !el) return;
      const at = document.activeElement;
      const from = edge(!e.shiftKey); // the stop Tab would leave the box from
      if (el.contains(at) && at !== from && !(e.shiftKey && at === el)) return;
      e.preventDefault();
      edge(e.shiftKey)?.focus();
    };
    // a browser whose Tab skips some of the stops above (Safari skips buttons unless
    // told otherwise) leaves from another one: the focus that lands outside comes back
    const onFocus = (e: FocusEvent) => {
      const el = box.current;
      if (tabbed == null || !el || el.contains(e.target as Node | null)) return;
      edge(tabbed === "back")?.focus();
    };
    const onMouse = () => (tabbed = null);
    // on the document, not the window: a key the key editor is waiting for (it listens
    // on the window, first) is that editor's, Tab included
    document.addEventListener("keydown", onKey, true);
    document.addEventListener("focusin", onFocus);
    document.addEventListener("mousedown", onMouse, true);
    return () => {
      document.removeEventListener("keydown", onKey, true);
      document.removeEventListener("focusin", onFocus);
      document.removeEventListener("mousedown", onMouse, true);
      // closed: back where it was, unless the focus is somewhere on purpose already
      const back = opener.current;
      opener.current = null;
      const at = document.activeElement;
      const lost = at == null || at === document.body || !at.isConnected;
      if (!lost || !(back instanceof HTMLElement) || !back.isConnected) return;
      // not into a pane the board's focus has left meanwhile (the pane menu added or
      // changed one): a field there would take the keys meant for the pane now focused
      const leaf = back.closest<HTMLElement>(".leaf");
      if (leaf && leaf.dataset.leaf !== useUi.getState().focused) return;
      back.focus();
    };
  }, [box, open]);
}
