// The WebSocket transport: the token from the page's URL (moved to sessionStorage and
// taken out of the address bar), hello, subscribe, ping every 20 s, and reconnect with
// backoff (1, 2, 4, 8, 15 s).
import type { Connection } from "../store/store";
import {
  PROTOCOL_VERSION,
  type ClientFrame,
  type ServerFrame,
} from "../store/types";
import type { Transport } from "./transport";

export const BACKOFF = [1000, 2000, 4000, 8000, 15000];
export const PING_EVERY = 20_000;
const TOKEN_KEY = "ccvista-token";

/** The token this page holds, for an address it opens itself (a browser tab's "New window",
 * changes.md B17): the one taken from the address at load. */
export function storedToken(store: Storage = window.sessionStorage): string {
  try {
    return store.getItem(TOKEN_KEY) ?? "";
  } catch {
    return "";
  }
}

/** The token: from `?token=` (then removed from the address bar), else from sessionStorage. */
export function takeToken(
  loc: Location = window.location,
  store: Storage = window.sessionStorage,
): string {
  const url = new URL(loc.href);
  const fromUrl = url.searchParams.get("token");
  if (fromUrl) {
    store.setItem(TOKEN_KEY, fromUrl);
    url.searchParams.delete("token");
    window.history.replaceState(null, "", url.pathname + url.search + url.hash);
    return fromUrl;
  }
  return store.getItem(TOKEN_KEY) ?? "";
}

export interface WsOptions {
  url: string;
  token: string;
  /** Sent on every connection, after hello; none in the app's window (note 30). */
  subscribe: ClientFrame | null;
  /** Frames sent after subscribe on every connection (the app: close stale page webviews). */
  then?: ClientFrame[];
  /** For tests: a WebSocket class and timers. */
  socket?: typeof WebSocket;
  setTimer?: (fn: () => void, ms: number) => unknown;
  clearTimer?: (t: unknown) => void;
}

/** A save the server takes only for the session its subscription follows. */
const ofSession = (f: ClientFrame): boolean =>
  f.type === "notes_set" || f.type === "marks_set";

/** Two saves of the same thing: the kind, the subscription, the session. */
const same = (a: ClientFrame, b: ClientFrame): boolean =>
  a.type === b.type && a.sub === b.sub && a.session === b.session;

export class WsTransport implements Transport {
  private ws: WebSocket | null = null;
  private frames = new Set<(f: ServerFrame) => void>();
  private states = new Set<(s: Connection) => void>();
  private attempt = 0;
  private stopped = false;
  private ping: unknown = null;
  private retry: unknown = null;
  /** The server's welcome named another protocol version than this page's. */
  private outdated = false;
  /** What the user saved while there was no connection (a layout, settings): sent as
   * the next one opens, before the board reads the server's (issue 35). One layout
   * per name, the newest, and the settings as one frame: the board saves its layout
   * after every change, and each one was kept (issue 39). A session's notes and
   * bookmarks too, the newest per subscription and session: these wait for the server
   * to say the subscription follows that session, because it saves them for no other
   * and answers nothing before the subscription follows one. */
  private held: ClientFrame[] = [];
  /** The session each subscription follows on this connection, as the server said. */
  private follows = new Map<string, string>();

  constructor(private o: WsOptions) {}

  connect(): void {
    if (this.stopped) return;
    const Socket = this.o.socket ?? WebSocket;
    this.emitState("connecting");
    const ws = new Socket(this.o.url);
    this.ws = ws;
    ws.onopen = () => {
      ws.send(
        JSON.stringify({
          type: "hello",
          v: PROTOCOL_VERSION,
          token: this.o.token,
          client: "board",
        }),
      );
      if (this.o.subscribe) ws.send(JSON.stringify(this.o.subscribe));
      for (const f of this.o.then ?? []) ws.send(JSON.stringify(f));
      const [wait, now] = [this.held.filter(ofSession), this.held];
      this.held = wait;
      for (const f of now) if (!ofSession(f)) ws.send(JSON.stringify(f));
      this.emitState("open");
      this.schedulePing();
    };
    ws.onmessage = (m) => {
      try {
        const frame = JSON.parse(String(m.data)) as ServerFrame;
        if (frame && typeof frame.type === "string") {
          // a server of another protocol version (an older `ccvista serve`, which does
          // not check `hello.v` itself): its frames are not this page's to read. None
          // is passed on, this one included, and nothing connects again
          if (this.outdated) return;
          if (
            frame.type === "welcome" &&
            typeof frame.v === "number" &&
            frame.v !== PROTOCOL_VERSION
          ) {
            this.outdated = true;
            this.lost(4426);
            ws.close();
            return;
          }
          // the server accepted this connection: the next failure starts the backoff
          // over. Not on `open`: a socket the server accepts and closes at once (an
          // origin refused after the upgrade, a hub stuck) was retried every second for
          // ever (changes.md B8, 2026-12-11)
          this.attempt = 0;
          if (frame.type === "session")
            this.followed(frame.sub, frame.session.id);
          this.frames.forEach((cb) => cb(frame));
        }
      } catch {
        // not JSON: ignored, like an unknown frame
      }
    };
    ws.onclose = (e) => this.lost(e.code);
    ws.onerror = () => ws.close();
  }

  private timer(fn: () => void, ms: number): unknown {
    return (this.o.setTimer ?? ((f, t) => setTimeout(f, t)))(fn, ms);
  }

  private clear(t: unknown): void {
    if (t != null) (this.o.clearTimer ?? ((x) => clearTimeout(x as number)))(t);
  }

  private schedulePing(): void {
    this.clear(this.ping);
    this.ping = this.timer(() => {
      this.send({ type: "ping" });
      this.schedulePing();
    }, PING_EVERY);
  }

  private lost(code?: number): void {
    this.clear(this.ping);
    this.ws = null;
    this.follows.clear();
    if (code === 4403 || code === 4426 || this.outdated) {
      // 4403: the token is wrong for good (the server restarted). 4426, or a welcome
      // that said so: the server speaks another protocol version than this page.
      // Retrying cannot help either
      this.stopped = true;
      // nothing is sent from here on: what is held is dropped (issue 39)
      this.held = [];
      this.emitState(code === 4403 ? "refused" : "outdated");
      return;
    }
    this.emitState("closed");
    if (this.stopped) return;
    const wait = BACKOFF[Math.min(this.attempt, BACKOFF.length - 1)];
    this.attempt += 1;
    this.retry = this.timer(() => this.connect(), wait);
  }

  send(frame: ClientFrame): void {
    const open = this.ws && this.ws.readyState === 1;
    // notes and bookmarks sent before the server's greeting wait for it; once it
    // follows a session they go at once, for another session too (the server refuses
    // those, as before)
    if (open && (!ofSession(frame) || this.follows.has(String(frame.sub)))) {
      // the one held for the same session is older: sent later, it would undo this one
      if (ofSession(frame))
        this.held = this.held.filter((h) => !same(h, frame));
      this.ws!.send(JSON.stringify(frame));
    } else if (!this.stopped) this.hold(frame);
  }

  /** The server greeted `sub` with `session`: what is held for the two goes out, before
   * the board hears of the session and asks for its notes and bookmarks. What is held
   * for another session stays: the board may follow that one a moment later (its pin). */
  private followed(sub: string, session: string): void {
    this.follows.set(sub, session);
    const due = (h: ClientFrame) =>
      ofSession(h) && h.sub === sub && h.session === session;
    const now = this.held.filter(due);
    this.held = this.held.filter((h) => !due(h));
    for (const f of now) this.ws?.send(JSON.stringify(f));
  }

  /** Keeps a layout, settings, notes or bookmarks saved with no connection, in place
   * of the one held for the same layout's name or the same subscription and session, or
   * merged into the settings held. */
  private hold(frame: ClientFrame): void {
    if (
      frame.type !== "layout_put" &&
      frame.type !== "settings_put" &&
      !ofSession(frame)
    )
      return;
    const at = this.held.findIndex((h) =>
      ofSession(frame)
        ? same(h, frame)
        : h.type === frame.type &&
          (frame.type === "settings_put" || h.name === frame.name),
    );
    if (at < 0) this.held.push(frame);
    else if (frame.type !== "settings_put") this.held[at] = frame;
    else
      this.held[at] = {
        ...frame,
        values: {
          ...(this.held[at].values as object),
          ...(frame.values as object),
        },
      };
  }

  onFrame(cb: (f: ServerFrame) => void): () => void {
    this.frames.add(cb);
    return () => this.frames.delete(cb);
  }

  onState(cb: (s: Connection) => void): () => void {
    this.states.add(cb);
    return () => this.states.delete(cb);
  }

  private emitState(s: Connection): void {
    this.states.forEach((cb) => cb(s));
  }

  close(): void {
    this.stopped = true;
    this.clear(this.ping);
    this.clear(this.retry);
    this.ws?.close();
  }
}

/** The server's WebSocket address for the page it served. */
export function wsUrl(loc: Location = window.location): string {
  const scheme = loc.protocol === "https:" ? "wss:" : "ws:";
  return `${scheme}//${loc.host}/ws`;
}
