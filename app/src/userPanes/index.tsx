// User panes (step 8.1): an installed pane's page runs in an iframe sandboxed with
// `allow-scripts` only (no `allow-same-origin`: it cannot reach the board, its storage or
// the token), served by the server under its own Content-Security-Policy. The board talks
// to it over postMessage (the bridge, docs/USER_PANES.md):
//
//   board → pane   {ccvista: 1, type: "init", pane, props, slices, events, status, session}
//                  {ccvista: 1, type: "props", props}
//                  {ccvista: 1, type: "slice", name, value}      the slice whenever it changes
//                  {ccvista: 1, type: "events", events}          new events
//                  {ccvista: 1, type: "status", status}
//                  {ccvista: 1, type: "reply", req, value?, error?, limit?}
//                    `limit`: the error is one of LIMITS, named by its message
//                  {ccvista: 1, type: "ping"}
//   pane → board   {ccvista: 1, type: "hello"}
//                  {ccvista: 1, type: "select", sel} · "pong"
//                  {ccvista: 1, type: "copy", req?, text}   answered when it has a `req`
//                  {ccvista: 1, type: "found", found: {index, total} | null}  (9.9b)
//                  {ccvista: 1, type: "history", req, turn}
//                  {ccvista: 1, type: "query", req, sql, params?, limit?}
//                  {ccvista: 1, type: "settings.get", req, key?}
//                  {ccvista: 1, type: "settings.set", req, key, value}
//
// One iframe for both sizes: the pane is told its `mode`. A pane that does not answer
// pings for 10 s shows "failed · reload" in its frame.
import { useEffect, useRef, useState } from "react";

import { register, PANES } from "../panes/registry";
import type { PaneModule, PaneProps } from "../panes/types";
import { useBoardApi } from "../shell/context";
import { entries, type Keyed } from "../store/slices";
import { useBoard, type SubState } from "../store/store";
import { getSub, subOf, useSubName } from "../store/sub";
import type { BoardEvent, SliceName, UserPaneInfo } from "../store/types";

/**
 * What one frame may ask of the board, in one place (issue 39). A frame the board made
 * anew (a reload, an active pane shown again) starts its own count. docs/USER_PANES.md
 * ("The board limits what one frame may ask") and the SDK's comments repeat these
 * numbers.
 *
 * `perSecond`: how many of the message are taken in one second. `open`: how many
 * requests may wait for their answer at once. Past either, a message with a `req` is
 * answered with an error that names the limit (`limit` in the reply: the SDK's
 * `LimitError`); one without a `req` (hello, select, found) is left out.
 */
export const LIMITS = {
  /** Each answer is an `init`: every kept event and slice. The SDK sends one. */
  hello: { perSecond: 2 },
  /** Each changes the board's selection and is a frame to the server and to every
   * board on the session; a key held down repeats about thirty times a second.
   * `chars`: the most a `call` or a `file` may carry, or it is left out. */
  select: { perSecond: 50, chars: 4096 },
  /** Each redraws the filter box's counter; a pane sends one per draw. */
  found: { perSecond: 50 },
  /** Each puts the pane's text over whatever the user had on the clipboard. `chars`:
   * far past anything a person copies from a pane, and the clipboard is not handed
   * 64 MB. */
  copy: { perSecond: 3, chars: 1024 * 1024 },
  /** Each costs the server a thread and a read of the log. */
  history: { open: 4 },
  /** Each is a query of up to 5 s on a thread of the server. `waitMs`: an open query
   * the server has not answered for this long no longer counts (one sent while the
   * board was disconnected never is), or four of them would refuse the pane's queries
   * until it is reloaded. */
  query: { open: 4, waitMs: 30_000 },
  /** Each answer is all of the pane's settings, up to 64 KB; the examples ask once,
   * when they start. */
  "settings.get": { perSecond: 20 },
  /** Each is a store update and a frame of up to 64 KB to the server. `bytes`: the
   * most a pane's settings may hold (the server refuses more too). */
  "settings.set": { perSecond: 10, bytes: 64 * 1024 },
  /** The errors a frame is sent, whatever they are for: a refusal for each of 10,000
   * messages would be 10,000 messages. A call past it gets no answer (the SDK rejects
   * it after its 30 s). */
  errors: { perSecond: 20 },
} as const;
/** The messages counted by the second. */
type Counted = {
  [K in keyof typeof LIMITS]: (typeof LIMITS)[K] extends { perSecond: number }
    ? K
    : never;
}[keyof typeof LIMITS];
/** A limit a reply can name: the message it is a limit of. */
export type Limit = Exclude<keyof typeof LIMITS, "hello" | "errors">;

/** The most characters a pane's selection may carry in `call` or in `file`: it goes to
 * the server and to every board on the session (issue 39). */
export const SELECT_TEXT_MAX = LIMITS.select.chars;

/** What a pane may select: a turn, with a log line, a call and a file. Anything else in
 * the pane's message is left out, and a value of the wrong kind or a string too long
 * with it; no whole turn
 * number, no selection (issue 39). */
export function paneSelection(
  sel: unknown,
): Parameters<PaneProps["select"]>[0] | null {
  if (!sel || typeof sel !== "object") return null;
  const { turn, seq, call, file } = sel as Record<string, unknown>;
  if (typeof turn !== "number" || !Number.isInteger(turn) || turn < 0)
    return null;
  return {
    turn,
    ...(typeof seq === "number" && Number.isInteger(seq) && seq >= 0
      ? { seq }
      : {}),
    ...(typeof call === "string" && call.length <= SELECT_TEXT_MAX
      ? { call }
      : {}),
    ...(typeof file === "string" && file.length <= SELECT_TEXT_MAX
      ? { file }
      : {}),
  };
}

export const PING_MS = 5000;
export const DEAD_MS = 10_000;

/** One second's count of a message. */
type Rate = { at: number; n: number };
/** What one frame has open and has sent of late. */
const noUse = (el: HTMLIFrameElement | null) => ({
  el,
  history: 0,
  rates: {} as Partial<Record<Counted, Rate>>,
});
/** Count one more `name` message of a frame; false when this second already holds as
 * many as LIMITS allows. */
function within(
  use: ReturnType<typeof noUse>,
  name: Counted,
  now = Date.now(),
): boolean {
  const rate = (use.rates[name] ??= { at: 0, n: 0 });
  if (now - rate.at >= 1000) {
    rate.at = now;
    rate.n = 0;
  }
  rate.n += 1;
  return rate.n <= LIMITS[name].perSecond;
}

/** The settings key a pane's own settings live under. */
export const settingsKey = (id: string) => `pane:${id}`;

/** What a pane is given of PaneProps: data only (functions become messages). */
function propsData(p: PaneProps) {
  return {
    mode: p.mode,
    size: p.size,
    visible: p.visible,
    focused: p.focused,
    zoomed: p.zoomed,
    selection: p.selection,
    filter: p.filter,
    atLatest: p.atLatest,
  };
}

/** A slice as a pane gets it: a keyed slice as `{entries, ...its other fields}`, a whole
 * slice as it is. */
function sliceData(s: SubState, name: string): unknown {
  const v = s.slices[name as SliceName];
  if (v == null) return null;
  const k = v as Keyed;
  return k.order ? { ...k.rest, entries: entries(v) } : v;
}

function readSlices(s: SubState, names: string[]): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const n of names)
    if (n !== "events" && n !== "status" && n !== "session")
      out[n] = sliceData(s, n);
  return out;
}

type Msg = { ccvista?: number; type?: string; [k: string]: unknown };

/** The number of the last query sent to the server, for every frame of the board: each
 *  frame numbers its own requests from 1, and two leaves of one pane would share a
 *  number, and so an answer (issue 35). */
let wireReq = 0;

/** The numbers of the queries a frame on the board still waits for. An answer under any
 *  other number has nobody to hear it (its pane was closed, its frame reloaded): it is
 *  dropped as it arrives, or it stayed in the store for good (issue 39). */
const waiting = new Set<number>();
useBoard.subscribe((s, before) => {
  if (s.queryReplies === before.queryReplies) return;
  const stray = Object.keys(s.queryReplies).filter(
    (k) => !waiting.has(Number(k.slice(k.lastIndexOf(":") + 1))),
  );
  if (stray.length === 0) return;
  useBoard.setState((cur) => {
    const rest = { ...cur.queryReplies };
    for (const k of stray) delete rest[k];
    return { queryReplies: rest };
  });
});

/** The bridge between the board and one pane's iframe. */
export function useBridge(
  info: UserPaneInfo,
  props: PaneProps,
  frame: React.RefObject<HTMLIFrameElement | null>,
): { failed: boolean; reload(): void; key: number; loaded(): void } {
  const api = useBoardApi();
  const { id, slices } = info.manifest;
  const [key, setKey] = useState(0);
  const [failed, setFailed] = useState(false);
  const ready = useRef(false);
  const lastPong = useRef(0); // set when the ping effect starts
  const sentSeq = useRef(0);
  // the leaf's subscription (owner's note 17): its session is what the pane gets
  const sub = useSubName();
  // the frame loaded a page the board did not ask for: a pane can set its own
  // `location` to another site (the sandbox does not stop that, and its policy does not
  // cover navigation), and that page would go on getting the session's slices and
  // events and could ask for `copy`, `settings.set`, `query`. From the second load of
  // one frame on, nothing is sent to it and nothing is taken from it, and it shows
  // "failed · reload", which makes a new frame on the pane's own page (issue 22)
  const loads = useRef(0);
  // this pane's open queries: the number sent to the server → the number the frame
  // gave, when, and which frame: one remade since (an active pane hidden and shown;
  // a reload forgets them all) neither counts them nor hears their answers
  const asked = useRef(
    new Map<
      number,
      { req: unknown; at: number; el: HTMLIFrameElement | null }
    >(),
  );
  // what the frame on screen has open and has sent this second (issue 39); a frame
  // remade (a reload, an active pane shown again) starts from nothing
  const use = useRef(noUse(null));
  const left = useRef(false);
  const counted = useRef<HTMLIFrameElement | null>(null);
  const post = (m: Record<string, unknown>) => {
    if (left.current) return;
    frame.current?.contentWindow?.postMessage({ ccvista: 1, ...m }, "*");
  };
  const postRef = useRef(post);
  postRef.current = post;
  const propsRef = useRef(props);
  propsRef.current = props;
  // everything the pane starts from: on hello, and again on a session switch (review
  // PAN-3: `sentSeq` kept the old session's last seq, so the new one's events, starting
  // low again, were dropped, and the pane never learned of the switch)
  const init = () => {
    const s = getSub(sub);
    sentSeq.current = s.events.length ? s.events[s.events.length - 1].seq : 0;
    postRef.current({
      type: "init",
      pane: id,
      props: propsData(propsRef.current),
      slices: readSlices(s, slices),
      events: slices.includes("events") ? s.events : [],
      status: s.status,
      session: s.session,
    });
  };
  const initRef = useRef(init);
  initRef.current = init;

  // pane → board
  useEffect(() => {
    const reply = (
      req: unknown,
      value?: unknown,
      error?: string,
      limit?: Limit,
    ) => {
      // an error for every message of a flood would be a flood: the first of a second
      // are sent, the calls after them get no answer
      if (error !== undefined && !within(use.current, "errors")) return;
      postRef.current({ type: "reply", req, value, error, limit });
    };
    const onMessage = (e: MessageEvent) => {
      if (!frame.current || e.source !== frame.current.contentWindow) return;
      if (left.current) return;
      const m = e.data as Msg;
      if (!m || m.ccvista !== 1) return;
      lastPong.current = Date.now();
      setFailed(false); // it answers: not failed, whatever a hidden spell said (PAN-4)
      const s = useBoard.getState();
      if (use.current.el !== frame.current) use.current = noUse(frame.current);
      const mine = use.current;
      switch (m.type) {
        case "hello": {
          // no `req` to answer: a hello over the limit is left out
          if (!within(mine, "hello")) break;
          ready.current = true;
          initRef.current();
          break;
        }
        case "select": {
          // no `req` to answer: a select over the limit is left out
          if (!within(mine, "select")) break;
          // only what a selection is made of, each of its own kind: the object went on
          // whole and was spread into the frame after its type, so a pane with no
          // permissions could send any client frame (issue 39)
          const sel = paneSelection(m.sel);
          if (sel) propsRef.current.select(sel);
          break;
        }
        case "copy": {
          // a `copy` without a `req` (a pane built before the SDK's copy asked) is held
          // to the same limits and gets no answer, as before
          const refuse = (error: string, limit?: Limit) => {
            if (m.req !== undefined) reply(m.req, undefined, error, limit);
          };
          if (typeof m.text !== "string") {
            refuse("copy needs a text");
            break;
          }
          if (m.text.length > LIMITS.copy.chars) {
            refuse(
              `copy takes ${LIMITS.copy.chars.toLocaleString("en-US")} characters at most`,
              "copy",
            );
            break;
          }
          // a pane the user is not in does not write the clipboard by itself. The
          // board cannot see a click inside the frame (the frame is another origin):
          // it knows which pane is focused on the board, and whether this frame is
          // the document's active element, which a click inside it makes it
          if (
            !propsRef.current.focused &&
            document.activeElement !== frame.current
          ) {
            refuse(
              "copy is taken only from the focused pane (click in the pane first)",
            );
            break;
          }
          if (!within(mine, "copy")) {
            refuse(
              `too many copy in one second (${LIMITS.copy.perSecond} at most)`,
              "copy",
            );
            break;
          }
          propsRef.current.copy(m.text);
          // taken by the board: whether the clipboard took it, the board's notice
          // tells the user ("not copied"), not the pane
          if (m.req !== undefined) reply(m.req, true);
          break;
        }
        case "found": {
          // no `req` to answer: a found over the limit is left out
          if (!within(mine, "found")) break;
          // the filter box's counter; a user pane counts, it does not step (9.9b)
          const f = m.found as { index?: unknown; total?: unknown } | null;
          const total = Number(f?.total);
          propsRef.current.setFound(
            f && Number.isFinite(total) && total >= 0
              ? {
                  index: Number.isFinite(Number(f.index))
                    ? Number(f.index)
                    : -1,
                  total,
                  steps: false,
                }
              : null,
          );
          break;
        }
        case "history": {
          // the answer is for the frame that asked: one remade since (a reload, an
          // active pane hidden and shown) numbers its requests from 1 again, and its
          // own request of this number would be settled with these events (issue 39)
          const from = frame.current;
          if (mine.history >= LIMITS.history.open) {
            reply(
              m.req,
              undefined,
              `too many history requests at once (${LIMITS.history.open} at most)`,
              "history",
            );
            break;
          }
          mine.history += 1;
          void propsRef.current.requestHistory(Number(m.turn)).then(
            (events) => {
              mine.history -= 1;
              if (frame.current === from) reply(m.req, events);
            },
            () => void (mine.history -= 1),
          );
          break;
        }
        case "query": {
          if (!(info.manifest.permissions?.query && info.accepted.query)) {
            reply(
              m.req,
              undefined,
              "this pane may not query the database (permissions.query)",
            );
            break;
          }
          // the server reads `req` and `limit` as whole numbers: a frame it cannot read
          // would get no answer, so the pane hears why now (review PRO-20)
          if (!Number.isSafeInteger(Number(m.req)) || Number(m.req) < 0) {
            reply(m.req, undefined, "query needs a whole-number req");
            break;
          }
          const now = Date.now();
          for (const [wire, q] of asked.current)
            if (now - q.at >= LIMITS.query.waitMs || q.el !== frame.current) {
              // nobody waits for it any more: its answer, if one comes, is dropped
              asked.current.delete(wire);
              waiting.delete(wire);
            }
          if (asked.current.size >= LIMITS.query.open) {
            reply(
              m.req,
              undefined,
              `too many queries at once (${LIMITS.query.open} at most)`,
              "query",
            );
            break;
          }
          wireReq += 1;
          asked.current.set(wireReq, {
            req: m.req,
            at: now,
            el: frame.current,
          });
          waiting.add(wireReq);
          api.send({
            type: "query",
            pane: id,
            req: wireReq,
            sql: String(m.sql ?? ""),
            params: Array.isArray(m.params) ? m.params.map(String) : [],
            limit:
              typeof m.limit === "number" && m.limit >= 0
                ? // a safe whole number: 1e300 went out as it was, the server could
                  // not read the frame, and the question stayed open (issue 39); the
                  // server gives 1,000 rows at most whatever is asked
                  Math.min(Math.floor(m.limit), Number.MAX_SAFE_INTEGER)
                : undefined,
          });
          break;
        }
        case "settings.get": {
          if (!within(mine, "settings.get")) {
            reply(
              m.req,
              undefined,
              `too many settings.get in one second (${LIMITS["settings.get"].perSecond} at most)`,
              "settings.get",
            );
            break;
          }
          const all = (s.settings[settingsKey(id)] ?? {}) as Record<
            string,
            unknown
          >;
          // the pane's own key only: `constructor` or `toString` found
          // Object.prototype's function, which postMessage cannot clone, so the
          // listener threw and the pane got no answer (issue 39)
          const own = (key: string) =>
            Object.prototype.hasOwnProperty.call(all, key)
              ? all[key]
              : undefined;
          reply(m.req, typeof m.key === "string" ? own(m.key) : all);
          break;
        }
        case "settings.set": {
          if (typeof m.key !== "string") {
            reply(m.req, undefined, "settings.set needs a key");
            break;
          }
          if (!within(mine, "settings.set")) {
            reply(
              m.req,
              undefined,
              `too many settings.set in one second (${LIMITS["settings.set"].perSecond} at most)`,
              "settings.set",
            );
            break;
          }
          const all = {
            ...((s.settings[settingsKey(id)] ?? {}) as Record<string, unknown>),
            [m.key]: m.value,
          };
          // bytes, as the server counts them (issue 38: counted in characters, a
          // value in another script was "saved" here and refused there)
          // a BigInt or a cycle: JSON.stringify threw here, before any reply
          let text: string;
          try {
            text = JSON.stringify(all);
          } catch {
            reply(m.req, undefined, "settings.set needs a value JSON can hold");
            break;
          }
          const size = new TextEncoder().encode(text).length;
          if (size > LIMITS["settings.set"].bytes) {
            reply(
              m.req,
              undefined,
              "a pane's settings hold 64 KB at most",
              "settings.set",
            );
            break;
          }
          useBoard.setState({
            settings: { ...s.settings, [settingsKey(id)]: all },
          });
          api.send({
            type: "settings_put",
            values: { [settingsKey(id)]: all },
          });
          reply(m.req, true);
          break;
        }
        default:
          break; // "pong" and anything unknown
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [api, frame, id, info, slices]);

  // the server's answers to this pane's queries
  useEffect(
    () =>
      useBoard.subscribe((s, before) => {
        if (s.queryReplies === before.queryReplies) return;
        for (const [k, v] of Object.entries(s.queryReplies)) {
          if (before.queryReplies[k] === v || !k.startsWith(`${id}:`)) continue;
          // only the frame that asked hears it, under the number it gave
          const wire = Number(k.slice(id.length + 1));
          if (!asked.current.has(wire)) continue;
          const q = asked.current.get(wire);
          asked.current.delete(wire);
          waiting.delete(wire);
          if (q?.el === frame.current)
            postRef.current({
              type: "reply",
              req: q.req,
              value: v.result,
              error: v.error,
            });
          // delivered: forget it, or a pane that asks every second grows the store all day
          useBoard.setState((cur) => {
            const rest = { ...cur.queryReplies };
            delete rest[k];
            return { queryReplies: rest };
          });
        }
      }),
    [frame, id],
  );

  // board → pane: props, slices, events, status as they change
  const data = propsData(props);
  const dataKey = JSON.stringify(data);
  useEffect(() => {
    if (ready.current)
      postRef.current({ type: "props", props: JSON.parse(dataKey) });
  }, [dataKey]);
  useEffect(
    () =>
      useBoard.subscribe((all, beforeAll) => {
        if (!ready.current) return;
        const s = subOf(all, sub);
        const before = subOf(beforeAll, sub);
        // another session: the pane starts again from it (the SDK resets on an init)
        if (s.generation !== before.generation) {
          initRef.current();
          return;
        }
        for (const n of slices) {
          if (n === "events") {
            if (s.events !== before.events) {
              const fresh = s.events.filter(
                (e: BoardEvent) => e.seq > sentSeq.current,
              );
              if (fresh.length) {
                sentSeq.current = fresh[fresh.length - 1].seq;
                postRef.current({ type: "events", events: fresh });
              }
            }
          } else if (n === "status") {
            if (s.status !== before.status)
              postRef.current({ type: "status", status: s.status });
          } else if (
            n !== "session" &&
            s.slices[n as SliceName] !== before.slices[n as SliceName]
          ) {
            postRef.current({ type: "slice", name: n, value: sliceData(s, n) });
          }
        }
      }),
    [slices, sub],
  );

  // the pane left the board: nobody waits for its open queries' answers (issue 39)
  useEffect(() => {
    const mine = asked.current;
    return () => {
      for (const wire of mine.keys()) waiting.delete(wire);
    };
  }, []);

  // ping; no answer for DEAD_MS: failed
  const active = info.manifest.kind === "active";
  useEffect(() => {
    lastPong.current = Date.now();
    setFailed(false);
    const t = setInterval(() => {
      // a hidden active pane has no iframe to answer (review PAN-4): not dead
      if (!propsRef.current.visible && active) {
        lastPong.current = Date.now();
        return;
      }
      if (left.current) return; // stays failed until reloaded
      postRef.current({ type: "ping" });
      if (Date.now() - lastPong.current > DEAD_MS) setFailed(true);
    }, PING_MS);
    return () => clearInterval(t);
  }, [key, active]);

  return {
    failed,
    key,
    reload: () => {
      // the new frame knows nothing of the questions the old one asked. Not at a load:
      // a pane's script asks before its frame's `load` event
      for (const wire of asked.current.keys()) waiting.delete(wire);
      asked.current.clear();
      ready.current = false;
      loads.current = 0;
      left.current = false;
      setKey((k) => k + 1);
    },
    loaded: () => {
      // a new frame element (the reload's, an active pane shown again) is the board's
      // own doing and starts on the pane's page: its loads count from one
      if (frame.current !== counted.current) {
        counted.current = frame.current;
        loads.current = 0;
        left.current = false;
      }
      loads.current += 1;
      if (loads.current > 1 && !left.current) {
        left.current = true;
        ready.current = false;
        setFailed(true);
      }
    },
  };
}

function makeView(info: UserPaneInfo) {
  const { id, entry } = info.manifest;
  // one component for both sizes, so the iframe stays when the leaf crosses the threshold
  return function UserPaneView(props: PaneProps) {
    const frame = useRef<HTMLIFrameElement>(null);
    const { failed, reload, key, loaded } = useBridge(info, props, frame);
    // `ccvista pane dev`: a file changed
    const reloads = useBoard((s) => s.paneReloads[id] ?? 0);
    const seen = useRef(reloads);
    useEffect(() => {
      if (reloads !== seen.current) {
        seen.current = reloads;
        reload();
      }
    }, [reloads, reload]);
    if (!props.visible && info.manifest.kind === "active") return null;
    return (
      <div className="user-pane">
        {failed ? (
          <button type="button" className="user-pane-failed" onClick={reload}>
            {id} failed · reload
          </button>
        ) : null}
        <iframe
          key={key}
          ref={frame}
          title={info.manifest.title}
          src={`/panes/${id}/${entry}`}
          sandbox="allow-scripts"
          referrerPolicy="no-referrer"
          onLoad={loaded}
        />
      </div>
    );
  };
}

/** Register the installed panes; one whose id a built-in pane has is left out. */
export function registerUserPanes(list: UserPaneInfo[]): string[] {
  const added: string[] = [];
  for (const info of list) {
    const m = info.manifest;
    const existing = PANES[m.id];
    if (existing && !(existing as PaneModule & { user?: boolean }).user)
      continue;
    const View = makeView(info);
    const module: PaneModule & { user: boolean } = {
      user: true,
      manifest: {
        id: m.id,
        title: m.title,
        kind: m.kind,
        // what it reads: its edge lights up and its unread dot shows like a built-in's
        slices: m.slices as PaneModule["manifest"]["slices"],
        tileThreshold: m.tileThreshold ?? { w: 0, h: 0 },
        // a reading pane is linked to the board's place in time like a built-in one;
        // `timeline: false` in its manifest says it shows one current state (changes.md
        // B9, 2026-12-11: every user pane was unlinked, though the SDK hands it `atLatest`)
        timeline: m.timeline !== false,
        // a user pane is handed the filter's text and may count its matches (9.9b)
        filter: true,
      },
      Tile: View,
      Full: View,
    };
    register(module);
    added.push(m.id);
  }
  return added;
}
