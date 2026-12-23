// What the board says to a screen reader. The board's focus (which pane) and its
// selection (which entry) are in the store, not in the browser's focus, so a screen
// reader hears nothing of them: they are said in one live region instead (shell/
// Announcer.tsx), which is on the page from the start and only ever changes its words.
import { create } from "zustand";

/** How long the board waits before saying where the keys ended: a held key (↓ ↓ ↓, an
 * arrow through the panes) says its last stop, not every one. */
export const ANNOUNCE_MS = 150;

/** How long the words stay in the region: after it they are gone, so that the same
 * words said again are a change again, and nobody reading the page finds old ones. */
export const SAID_MS = 3000;

/** The longest line said of an entry. */
export const SAID_MAX = 120;

/** `n` counts what was said: the same words twice are two things said. */
export const useSaid = create<{ text: string; n: number }>(() => ({
  text: "",
  n: 0,
}));

export function say(text: string): void {
  useSaid.setState((s) => ({ text, n: s.n + 1 }));
}

/** One line of an element's words, as short as a thing said should be. */
export function lineOf(text: string): string {
  return text.replace(/\s+/g, " ").trim().slice(0, SAID_MAX);
}
