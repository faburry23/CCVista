// @ccvista/pane-sdk: the bridge between your pane's page and the CCVista board, typed
// (docs/USER_PANES.md). `connect()` says hello, waits for the board's `init`, answers its
// pings, and gives you a `Pane`: the props and data now, callbacks when they change, and
// the calls (select, copy, history, query, settings).

/** The events a pane keeps, the newest first to go: as many as the board keeps. */
export const EVENTS_MAX = 5000;

/** How long a call (history, query, settings, copy) waits for the board's answer before
 * its promise is rejected, in ms. */
export const ASK_MS = 30_000;

/**
 * The board's limits on what one frame may ask, so a pane cannot flood it. A frame the
 * board made anew (a reload) starts its own count.
 *
 * | Call | Limit | Past it |
 * |---|---|---|
 * | `select` | 50 a second | left out: no error, nothing is told |
 * | `found` | 50 a second | left out: no error, nothing is told |
 * | `copy` | 3 a second; 1,048,576 characters | rejects with a `LimitError`, `limit: "copy"` |
 * | `history` | 4 open at once | rejects with a `LimitError`, `limit: "history"` |
 * | `query` | 4 open at once | rejects with a `LimitError`, `limit: "query"` |
 * | `settings.get`, `settings.all` | 20 a second together | rejects with a `LimitError`, `limit: "settings.get"` |
 * | `settings.set` | 10 a second; 64 KB in all | rejects with a `LimitError`, `limit: "settings.set"` |
 *
 * The board sends one frame 20 errors a second at most: a call refused after those gets
 * no answer, and rejects after ASK_MS with "no answer from the board" (a plain Error).
 */
export type Limit = "copy" | "history" | "query" | "settings.get" | "settings.set";

/** A call the board refused for one of its limits (the table at `Limit`): `name` is
 * "LimitError", `limit` the call the limit is of, `message` the board's sentence, such
 * as "too many copy in one second (3 at most)". Any other refusal is a plain Error. */
export class LimitError extends Error {
  readonly limit: Limit;
  constructor(message: string, limit: Limit) {
    super(message);
    this.name = "LimitError";
    this.limit = limit;
  }
}

/** Claude's state (PLAN Appendix B). */
export type LiveState =
  | "working"
  | "your_turn"
  | "needs_approval"
  | "needs_input"
  | "not_running";

export interface Status {
  state: LiveState;
  detail?: string | null;
  since?: number | null;
  doing: string;
}

/** What is selected on the board (a turn, and maybe the entry in it). */
export interface Selection {
  turn: number;
  call?: string | null;
  file?: string | null;
  seq?: number | null;
  src?: string | null;
  origin?: string;
  /** Set by a user's scroll in a reading pane, not a click: the board's place in time
   * (SDK 0.2.1). */
  soft?: boolean;
}

/** The board's PaneProps as data (PLAN 9.2). */
export interface Props {
  mode: "tile" | "full";
  /** The pane's size in CSS px, its title row included (9.8). */
  size: { w: number; h: number };
  visible: boolean;
  focused: boolean;
  zoomed: boolean;
  selection: Selection | null;
  filter: string;
  /** The pane shows the latest entries (not paused); `following` before 0.2.0. */
  atLatest: boolean;
}

/**
 * One event (PLAN Appendix A): the common fields, `kind` (the variant's name, such as
 * "Notice"), and the variant's fields. A variant's own kind is `<variant>_kind`:
 * `notice_kind`, `context_kind`, `background_kind`, `finding_kind`.
 */
export interface BoardEvent {
  kind: string;
  turn: number;
  seq: number;
  ts?: string | null;
  [field: string]: unknown;
}

export interface SessionInfo {
  id: string;
  path?: string;
  cwd?: string | null;
  project?: string | null;
  title?: string | null;
  [field: string]: unknown;
}

/** A list slice as a pane gets it: its entries in order and its other fields. */
export interface ListSlice<T = Record<string, unknown>> {
  entries: T[];
  [field: string]: unknown;
}

/** The answer to `query`. */
export interface Rows {
  columns: string[];
  rows: unknown[][];
}

/** How the SDK talks to the board: in a page, `parent.postMessage` and `message` events.
 * Tests pass a fake. */
export interface Channel {
  post(message: Record<string, unknown>): void;
  listen(handler: (message: unknown) => void): () => void;
  /** True when there is no board on the other end: the page was opened by itself (a
   * file, a tab), not in the board's frame. `connect` then rejects at once. */
  outside?: boolean;
}

/** The page's own channel to the board. */
export function windowChannel(win: Window = window): Channel {
  return {
    // opened by itself, a page is its own parent
    outside: win.parent === win,
    post: (m) => win.parent.postMessage(m, "*"),
    listen: (handler) => {
      const on = (e: MessageEvent) => {
        if (e.source === win.parent) handler(e.data);
      };
      win.addEventListener("message", on);
      return () => win.removeEventListener("message", on);
    },
  };
}

type Handler<T> = (value: T) => void;

/** What `select` takes: the fields of a selection the board passes on. */
export type Selected = Pick<Selection, "turn" | "seq" | "call" | "file">;

export interface Pane {
  /** The pane's id. */
  readonly id: string;
  /** The props now. */
  readonly props: Props;
  /** The slices now, by name (only those the manifest lists). */
  readonly slices: Record<string, unknown>;
  /** The events so far, the newest EVENTS_MAX of them (when the manifest lists
   * `events`). */
  readonly events: BoardEvent[];
  readonly status: Status | null;
  readonly session: SessionInfo | null;
  /** Called when the props change (mode, visibility, selection...). Returns an unsubscribe. */
  onProps(cb: Handler<Props>): () => void;
  /** Called with a slice's new value whenever it changes: `null` while the board does
   * not have the slice (no session yet, or a session without it). */
  onSlice<T = unknown>(name: string, cb: Handler<T | null>): () => void;
  /** Called with new events as they arrive. */
  onEvents(cb: Handler<BoardEvent[]>): () => void;
  onStatus(cb: Handler<Status | null>): () => void;
  /** Called after any change at all (props, a slice, events, status). */
  onChange(cb: () => void): () => void;
  /** Select something in every pane: a turn, and maybe the entry in it (`seq`, a log
   * line; `call`, a tool call's id; `file`, a path). The board passes on these four and
   * nothing else. It takes 50 a second: a further one is left out, and nothing says
   * so. */
  select(sel: Selected): void;
  /** Ask the board to copy the text to the clipboard. Resolves when the board took the
   * text (whether the clipboard did, the board's notice tells the user, not the pane).
   * Rejects when the board refused it. With a `LimitError` (`limit: "copy"`): a text
   * over 1,048,576 characters ("copy takes 1,048,576 characters at most"), a fourth
   * copy in one second ("too many copy in one second (3 at most)"). With a plain Error:
   * a pane the user is not in ("copy is taken only from the focused pane (click in the
   * pane first)"): the board takes a copy from the pane focused on the board, or from
   * a frame that has the keyboard focus (a click inside the pane gives it). `copy`
   * returned nothing before it returned a promise: a call whose promise nobody
   * catches is an unhandled rejection when it is refused. A board from before these
   * limits (CCVista 0.2.0) never answers a copy: the promise rejects with "no answer
   * from the board" although the text was copied. */
  copy(text: string): Promise<void>;
  /** What the filter box's counter shows: the match you show as current (0-based, -1 for
   * none) of how many your pane holds for `props.filter`; null for no counter. The
   * board takes 50 a second: a further one is left out, and nothing says so. */
  found(found: { index: number; total: number } | null): void;
  /** The events of an older turn. Four may be open at once: a fifth rejects with a
   * `LimitError` (`limit: "history"`). */
  history(turn: number): Promise<BoardEvent[]>;
  /** Read-only SQL on the database (needs `permissions.query`, accepted at install).
   * Every parameter is bound as text, a number too. Compared with a column of numbers
   * (`turn = ?`) SQLite reads it as a number; against an expression it stays text, and
   * no number is greater than text, so `length(text) > ?` is never true: write
   * `CAST(? AS INTEGER)` there. Four may be open at once: a fifth rejects with a
   * `LimitError` (`limit: "query"`). */
  query(
    sql: string,
    params?: (string | number)[],
    limit?: number,
  ): Promise<Rows>;
  /** This pane's own settings, 64 KB in all. `get` and `all` are answered 20 times a
   * second together, `set` is taken 10 times a second: a further one, and a `set` that
   * would pass the 64 KB, rejects with a `LimitError` (`limit: "settings.get"` or
   * `"settings.set"`). */
  settings: {
    get<T = unknown>(key: string): Promise<T | undefined>;
    all(): Promise<Record<string, unknown>>;
    set(key: string, value: unknown): Promise<void>;
  };
}

export interface ConnectOptions {
  /** How long a call waits for the board's answer, in ms (ASK_MS when left out). */
  timeout?: number;
}

/** The number of the next request, for the whole page: two `connect()` calls hear the
 * same replies, so they must not both send a request 1. */
let nextReq = 1;

/** Connect to the board: resolves when the board answered with `init`. Outside the board
 * (the page opened by itself, with no frame around it) it rejects at once. */
export function connect(
  channel: Channel = windowChannel(),
  options: ConnectOptions = {},
): Promise<Pane> {
  const timeout = options.timeout ?? ASK_MS;
  if (channel.outside)
    return Promise.reject(
      new Error(
        "this page is not inside the CCVista board: open the pane through `ccvista panes dev <its folder>`",
      ),
    );
  return new Promise((resolve) => {
    const listeners = {
      props: new Set<Handler<Props>>(),
      events: new Set<Handler<BoardEvent[]>>(),
      status: new Set<Handler<Status | null>>(),
      change: new Set<() => void>(),
      slice: new Map<string, Set<Handler<unknown>>>(),
    };
    const waiting = new Map<
      number,
      {
        ok: (v: unknown) => void;
        fail: (e: Error) => void;
        timer: ReturnType<typeof setTimeout>;
      }
    >();
    const send = (m: Record<string, unknown>) =>
      channel.post({ ccvista: 1, ...m });
    const ask = <T>(m: Record<string, unknown>): Promise<T> =>
      new Promise<T>((ok, fail) => {
        const req = nextReq++;
        // a board that never answers (a message it could not read, a query sent
        // while it was disconnected) is a rejection, not a promise that hangs
        const timer = setTimeout(() => {
          waiting.delete(req);
          fail(new Error(`no answer from the board after ${timeout / 1000} s`));
        }, timeout);
        waiting.set(req, { ok: ok as (v: unknown) => void, fail, timer });
        send({ ...m, req });
      });
    const on = <T>(set: Set<Handler<T>>, cb: Handler<T>) => {
      set.add(cb);
      return () => void set.delete(cb);
    };
    const changed = () => listeners.change.forEach((cb) => cb());

    let pane: Pane | null = null;
    const state: {
      id: string;
      props: Props;
      slices: Record<string, unknown>;
      events: BoardEvent[];
      status: Status | null;
      session: SessionInfo | null;
    } = {
      id: "",
      props: {
        mode: "full",
        size: { w: 0, h: 0 },
        visible: true,
        focused: false,
        zoomed: false,
        selection: null,
        filter: "",
        atLatest: true,
      },
      slices: {},
      events: [],
      status: null,
      session: null,
    };

    channel.listen((raw) => {
      const m = raw as Record<string, unknown> | null;
      if (!m || m.ccvista !== 1) return;
      switch (m.type) {
        case "ping":
          send({ type: "pong" });
          return;
        case "init":
          state.id = String(m.pane ?? "");
          state.props = m.props as Props;
          state.slices = (m.slices ?? {}) as Record<string, unknown>;
          state.events = (m.events ?? []) as BoardEvent[];
          state.status = (m.status ?? null) as Status | null;
          state.session = (m.session ?? null) as SessionInfo | null;
          if (!pane) {
            pane = makePane();
            resolve(pane);
          } else {
            // the board said hello again (a reload, another session): every listener
            // hears the new state, not only onChange (changes.md B9, 2026-12-11)
            listeners.props.forEach((cb) => cb(state.props));
            for (const [name, set] of listeners.slice)
              set.forEach((cb) => cb(state.slices[name]));
            listeners.events.forEach((cb) => cb(state.events));
            listeners.status.forEach((cb) => cb(state.status));
            changed();
          }
          return;
        case "props":
          if (!m.props || typeof m.props !== "object") return;
          state.props = { ...state.props, ...(m.props as Props) };
          listeners.props.forEach((cb) => cb(state.props));
          break;
        case "slice": {
          const name = String(m.name);
          state.slices = { ...state.slices, [name]: m.value };
          listeners.slice.get(name)?.forEach((cb) => cb(m.value));
          break;
        }
        case "events": {
          const fresh = (m.events ?? []) as BoardEvent[];
          // the newest EVENTS_MAX, as the board keeps (review PAN-16: every event of a
          // day, copied on each message); a new array, so a pane may compare it
          state.events = [...state.events, ...fresh].slice(-EVENTS_MAX);
          listeners.events.forEach((cb) => cb(fresh));
          break;
        }
        case "status":
          state.status = (m.status ?? null) as Status | null;
          listeners.status.forEach((cb) => cb(state.status));
          break;
        case "reply": {
          const w = waiting.get(Number(m.req));
          if (!w) return;
          waiting.delete(Number(m.req));
          clearTimeout(w.timer);
          if (m.error)
            w.fail(
              typeof m.limit === "string"
                ? new LimitError(String(m.error), m.limit as Limit)
                : new Error(String(m.error)),
            );
          else w.ok(m.value);
          return;
        }
        default:
          return;
      }
      changed();
    });

    function makePane() {
      return {
        get id() {
          return state.id;
        },
        get props() {
          return state.props;
        },
        get slices() {
          return state.slices;
        },
        get events() {
          return state.events;
        },
        get status() {
          return state.status;
        },
        get session() {
          return state.session;
        },
        onProps: (cb: Handler<Props>) => on(listeners.props, cb),
        onEvents: (cb: Handler<BoardEvent[]>) => on(listeners.events, cb),
        onStatus: (cb: Handler<Status | null>) => on(listeners.status, cb),
        onChange: (cb: () => void) => {
          listeners.change.add(cb);
          return () => void listeners.change.delete(cb);
        },
        onSlice<T>(name: string, cb: Handler<T | null>) {
          const set = listeners.slice.get(name) ?? new Set();
          listeners.slice.set(name, set);
          return on(set as Set<Handler<T | null>>, cb);
        },
        select: (sel: Selected) => send({ type: "select", sel }),
        copy: (text: string) => ask<boolean>({ type: "copy", text }).then(() => undefined),
        found: (found: { index: number; total: number } | null) =>
          send({ type: "found", found }),
        history: (turn: number) => ask<BoardEvent[]>({ type: "history", turn }),
        query: (sql: string, params: (string | number)[] = [], limit?: number) =>
          ask<Rows>({ type: "query", sql, params, limit }),
        settings: {
          get: <T>(key: string) => ask<T | undefined>({ type: "settings.get", key }),
          all: () => ask<Record<string, unknown>>({ type: "settings.get" }),
          set: (key: string, value: unknown) =>
            ask<boolean>({ type: "settings.set", key, value }).then(() => undefined),
        },
      };
    }

    send({ type: "hello" });
  });
}

/** Views for the two sizes. Each gets the element to fill and the pane; it is called again
 * after every change, and when the mode changes the element is emptied first. With React,
 * render into the element (`createRoot(el).render(...)`) from these. */
export interface Views {
  tile(el: HTMLElement, pane: Pane): void;
  full(el: HTMLElement, pane: Pane): void;
}

/** What `render` returns: call it to stop; `redraw()` after your own data changed (an
 * answer to `query`, a timer). */
export type Rendering = (() => void) & { redraw(): void };

/** Draw the pane with plain DOM: the tile or the full view by the board's `mode`, at once,
 * and again after a change: once for a burst of messages, in a task of its own after
 * them (`setTimeout(…, 0)`), so the board's ten messages in a row are one draw. Calling
 * what it returns stops it, a draw that was waiting included. */
export function render(pane: Pane, views: Views, root: HTMLElement): Rendering {
  let mode: Props["mode"] | null = null;
  let queued: ReturnType<typeof setTimeout> | null = null;
  const draw = () => {
    queued = null;
    if (pane.props.mode !== mode) {
      root.replaceChildren();
      mode = pane.props.mode;
    }
    (mode === "tile" ? views.tile : views.full)(root, pane);
  };
  // many messages in a row (a burst of events) draw once. A task, not a microtask: each
  // message of the board is a task of its own, and microtasks run after every one
  const later = () => {
    if (queued === null) queued = setTimeout(draw, 0);
  };
  draw();
  const off = pane.onChange(later);
  const stop = () => {
    off();
    if (queued !== null) clearTimeout(queued);
    queued = null;
  };
  return Object.assign(stop, { redraw: later });
}
