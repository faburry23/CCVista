// What "live" means for this page. In a browser tab: the session of the server's project
// folder. In the desktop app, which has no folder of its own, the window's address says
// `follow=any`: the newest live session anywhere (Decisions log, step 4.1). The app's
// address also says `app=1`: links and saved files then go through the server's `shell`
// frame (the system browser, a save dialog), because the app's webview opens neither.
import type { ClientFrame } from "../store/types";

// A window locked onto a session (FLW-4) goes back to that one, ended or not.
export function liveSubscribe(
  lock: string | null,
  loc: Location = window.location,
): ClientFrame {
  if (lock != null)
    return {
      type: "subscribe",
      sub: "main",
      project: null,
      session: lock,
      history: "all",
    };
  const any = new URL(loc.href).searchParams.get("follow") === "any";
  return any
    ? {
        type: "subscribe",
        sub: "main",
        project: null,
        any: true,
        history: "all",
      }
    : { type: "subscribe", sub: "main", project: null, history: "all" };
}

/** The page follows the newest session anywhere: the desktop app's window. */
export function followsAny(loc: Location = window.location): boolean {
  return new URL(loc.href).searchParams.get("follow") === "any";
}

/** What a new connection subscribes as it opens. A browser tab: its project, the hub's
 * pick being what it wants. The app's window: nothing yet; the strip subscribes once, by
 * id, when the running sessions and the settings have come (note 30). */
export function openingSubscribe(
  loc: Location = window.location,
): ClientFrame | null {
  return followsAny(loc) ? null : liveSubscribe(null, loc);
}

/** The session a window was opened on (`session` in its address, owner's note 10), taken
 * out of the address so a reload or a reconnect goes where the user went since. */
export function takeSession(loc: Location = window.location): string | null {
  const url = new URL(loc.href);
  const id = url.searchParams.get("session");
  if (!id) return null;
  url.searchParams.delete("session");
  window.history.replaceState(null, "", url.pathname + url.search + url.hash);
  return id;
}

/** The page is the desktop app's window. */
export function inApp(loc: Location = window.location): boolean {
  return new URL(loc.href).searchParams.get("app") === "1";
}

/** `ccboard pane dev` opens the board with `pane=<id>`: that pane alone, and the saved
 * layout left as it was (step 8.2). */
export function devPane(loc: Location = window.location): string | null {
  return new URL(loc.href).searchParams.get("pane");
}
