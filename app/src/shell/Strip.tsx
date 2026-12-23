// The strip across the top (PLAN 3.2): the state's icon and word in its colour, how
// long in that state, what Claude is doing, the project and the turn. Idle looks idle:
// nothing moves unless Claude is working. While a running Claude Code session is not the
// one on the board, one row per running session below it; a click on a row puts that
// session on the board, and 📌 pins it (owner, 2026-12-09; the lock of FLW-4 is gone).
import { useEffect, useRef, useState } from "react";

import { hint } from "../lib/keys";
import { notify, useCurrentNotice } from "../lib/notice";
import { sendPaneKey } from "../lib/paneKeys";
import { useUi } from "../store/ui";
import { closeReplayTab, startReplay, startsPaused } from "../lib/replay";
import { copyResume } from "../lib/resume";
import { scoped } from "../lib/window";
import { entries } from "../store/slices";
import { useBoard } from "../store/store";
import {
  hasLog,
  type ClientFrame,
  type LiveSession,
  type LiveState,
} from "../store/types";
import { followsAny, inApp, liveSubscribe } from "../transport/live";
import { storedToken } from "../transport/ws";
import { useBoardApi } from "./context";
import { setSub, subPatch } from "../store/sub";

export const WORDS: Record<LiveState, [string, string]> = {
  working: ["◐", "WORKING"],
  your_turn: ["✓", "YOUR TURN"],
  needs_approval: ["⚠", "NEEDS APPROVAL"],
  needs_input: ["▣", "NEEDS INPUT"],
  not_running: ["○", "NOT RUNNING"],
};

export function elapsed(since: number | null | undefined, now: number): string {
  if (since == null) return "";
  const s = Math.max(0, Math.floor((now - since) / 1000));
  if (s < 60) return `${s}s`;
  if (s < 3600)
    return `${Math.floor(s / 60)}m${String(s % 60).padStart(2, "0")}s`;
  return `${Math.floor(s / 3600)}h${String(Math.floor((s % 3600) / 60)).padStart(2, "0")}m`;
}

/** The last part of a folder: the project's name. */
export const projectOf = (cwd: string | null | undefined) =>
  (cwd ?? "").split("/").filter(Boolean).pop() ?? "";

/** What the window does when a session starts or the one on the board ends (FLW-5;
 * crates/core follow::ON_NEW_SESSION, ON_SESSION_END). Both default to `ask`. */
export const ON_NEW_SESSION = "follow.on_new_session";
export const ON_SESSION_END = "follow.on_session_end";
export const FOLLOW_CHOICES = ["switch", "ask", "stay"] as const;
export type FollowChoice = (typeof FOLLOW_CHOICES)[number];

/** A follow setting's value, `ask` when unset or unknown. */
export function followChoice(
  settings: Record<string, unknown>,
  key: string,
): FollowChoice {
  const v = settings[key];
  return (FOLLOW_CHOICES as readonly unknown[]).includes(v)
    ? (v as FollowChoice)
    : "ask";
}

/** A line for the debug log (owner's note 20): why the window followed a session, asked,
 * or let go. Ids, counts and yes/no only, never a folder or a session's content; the
 * hub keeps it short and plain and writes it only while the debug log is on. */
export function trace(
  send: (f: ClientFrame) => void,
  what: string,
  data: Record<string, unknown> = {},
): void {
  send({ type: "log", what, data });
}

/** The setting that keeps the pinned tab across restarts (owner, 2026-12-09: the tab the
 * owner keeps watching; the window comes back to it). A setting, not `localStorage`: the
 * app's server takes a free port at each start, so the page's origin, and its storage,
 * change every time (Decisions log). `follow.lock`, the toggle before it, is ignored. */
export const PIN_KEY = "follow.pin";
/** How long the board may show another session, with no click, key or scroll on it,
 * before the window goes back to the pinned tab. */
export const RETURN_KEY = "follow.return_seconds";
export const RETURN_DEFAULT = 60;
/** Whether the window comes back to the pinned tab at all (owner, 2026-12-09: the pop-up's
 * checkbox); off, the pin still marks the tab, opens it at a restart and moves with a
 * continuation. Turned back on in Settings. */
export const RETURN_ON_KEY = "follow.return";

/** The return's settings: on (the default) and how many seconds. */
export function returnSettings(settings: Record<string, unknown>): {
  on: boolean;
  seconds: number;
} {
  const n = Number(settings[RETURN_KEY]);
  return {
    on: settings[RETURN_ON_KEY] !== false,
    seconds: Number.isFinite(n) && n > 0 ? n : RETURN_DEFAULT,
  };
}
/** The session the window last showed: a restart reopens on it while it runs, pinned or
 * not (owner, 2026-12-09). */
export const LAST_KEY = "follow.last";

const savedOf = (settings: Record<string, unknown>, key: string) =>
  typeof settings[key] === "string" ? (settings[key] as string) : null;
/** The pinned session, if any. */
export const pinOf = (settings: Record<string, unknown>) =>
  savedOf(settings, scoped(PIN_KEY));
/** The session last shown, if any. */
export const lastOf = (settings: Record<string, unknown>) =>
  savedOf(settings, scoped(LAST_KEY));

/** Keep `id` (or nothing) under `key`, here at once and in the settings. */
function save(
  key: string,
  id: string | null,
  send: (f: ClientFrame) => void,
): void {
  const settings = useBoard.getState().settings;
  if (savedOf(settings, key) === id) return;
  const next = { ...settings };
  if (id == null) delete next[key];
  else next[key] = id;
  useBoard.setState({ settings: next });
  send({ type: "settings_put", values: { [key]: id } });
}

const savePin = (id: string | null, send: (f: ClientFrame) => void) =>
  save(scoped(PIN_KEY), id, send);

/** Put a session on the board: a tab, Follow, Switch, go to, `F`, a continuation, the
 * restart, the return to the pin. The pin stays where it is (owner, 2026-12-09). */
export function follow(
  id: string,
  send: (f: ClientFrame) => void,
  why: string,
): void {
  trace(send, "follow", { id, why });
  // shown again: a tab hidden with × comes back (owner's note 35)
  useBoard.setState((s) => ({
    ...subPatch(s, "main", { replaying: null }),
    hiddenTabs: s.hiddenTabs.filter((h) => h !== id),
  }));
  save(scoped(LAST_KEY), id, send);
  send({
    type: "subscribe",
    sub: "main",
    project: null,
    session: id,
    history: "all",
  });
}

/** 📌 pins the session on the board: the tab the window comes back to (one per window;
 * pinning another moves it). It never moves the window itself. */
export function pinHere(send: (f: ClientFrame) => void): void {
  const id = useBoard.getState().subs.main.session?.id;
  if (!id) return;
  trace(send, "pin", { id });
  useBoard.setState({ pinned: id });
  savePin(id, send);
}

/** 📌 again, `F`, or × on the pinned tab: no pin; the window stays where it is. */
export function unpin(send: (f: ClientFrame) => void): void {
  trace(send, "unpin", { id: useBoard.getState().pinned });
  useBoard.setState({ pinned: null });
  savePin(null, send);
}

/** A continuation of the window's session (FLW-5b) is followed whatever the settings;
 * the pin moves with it when it was on the session carried on, and so does the way back
 * from a replay. */
function carryOn(
  from: string | null,
  to: string,
  send: (f: ClientFrame) => void,
): void {
  const { pinned } = useBoard.getState();
  const { replaying, returnTo } = useBoard.getState().subs.main;
  if (pinned != null && pinned === from) {
    useBoard.setState({ pinned: to });
    savePin(to, send);
  }
  if (replaying) {
    if (returnTo === from) setSub("main", { returnTo: to });
    return;
  }
  follow(to, send, "continuation");
}

/** The question's third answer, "New window" (owner's notes 10 and 18): a window of its
 * own on the new session. */
export const NEW_WINDOW = true;

export type NewAnswer = "switch" | "stay" | "window";

/** The answer to "New session in <project>" (FLW-5c). */
export function answerNew(
  id: string,
  answer: NewAnswer,
  send: (f: ClientFrame) => void,
): void {
  trace(send, "answer", { id, answer });
  useBoard.setState({ asking: null });
  if (answer === "switch") follow(id, send, "answer: switch");
  // a window of its own on that session (note 10); this one stays, as on Stay. The app
  // opens it (the board never does); a browser tab opens its own address on it
  if (answer === "window") {
    if (inApp())
      send({ type: "shell", action: "new_window", args: { session: id } });
    else {
      // the token went from the address to sessionStorage at load: put it back, so the
      // tab opened works whether or not the browser copies the opener's storage; the
      // opener's window label is not the new tab's (changes.md B17, 2026-12-11)
      const url = new URL(window.location.href);
      url.searchParams.set("session", id);
      url.searchParams.delete("window");
      const token = storedToken();
      if (token) url.searchParams.set("token", token);
      window.open(url.toString());
    }
  }
}

/** A session started that does not carry on this window's (FLW-5c): `on_new_session`
 * says what to do, pinned or not (the pin only brings the window back later). A replay
 * or an empty board does nothing. The newest one asks, replacing an older
 * question. */
function started(added: string[], send: (f: ClientFrame) => void): string {
  const s = useBoard.getState();
  const id = added[added.length - 1];
  if (id == null) return "none started";
  if (s.subs.main.replaying) return "nothing: a replay";
  if (!s.subs.main.session) return "nothing: no session on the board";
  const choice = followChoice(s.settings, ON_NEW_SESSION);
  if (choice === "stay") return "nothing: stay";
  if (choice === "switch") {
    follow(id, send, "setting: switch");
    return "switched";
  }
  useBoard.setState({ asking: id });
  return "asked";
}

/** The session on the board ended in a `live` list (FLW-5d). `switch` moves to the
 * running one most recently active, saying so for a few seconds; `ask` and `stay` leave
 * the board on it (the banner asks or only says so), pinned or not. Nothing else
 * running: every setting stays. */
function endedOnBoard(id: string, send: (f: ClientFrame) => void): boolean {
  const s = useBoard.getState();
  if (followChoice(s.settings, ON_SESSION_END) !== "switch") return false;
  const next = newestRunning(s.live, id);
  if (!next) return false;
  useBoard.setState({ ended: null });
  follow(next.id, send, "end: switch");
  const name = (cwd: string | null | undefined, x: string) =>
    projectOf(cwd) || x.slice(0, 8);
  notify(
    `${name(s.subs.main.session?.cwd, id)} ended, now ${name(next.cwd, next.id)}`,
  );
  return true;
}

/** What the window does when the running sessions change (FLW-5). */
export function useFollowPolicy(): void {
  const change = useBoard((s) => s.liveChange);
  const known = useBoard((s) => s.liveKnown);
  const api = useBoardApi();
  // the connection's first list is what runs, not what started (FLW-5b): say which it
  // was, the baseline every later change is measured against (owner's note 22)
  // what the board holds once a session has arrived (owner's note 33: an empty board at
  // some starts): the session, still loading or not, how many events
  const shownId = useBoard((s) => s.subs.main.session?.id ?? null);
  const loading = useBoard((s) => s.subs.main.loading);
  useEffect(() => {
    if (shownId == null) return;
    const s = useBoard.getState();
    trace(api.send, "shows", {
      session: shownId,
      loading,
      events: s.subs.main.events.length,
      replaying: s.subs.main.replaying != null,
    });
  }, [shownId, loading, api]);
  useEffect(() => {
    if (!known) return;
    const s = useBoard.getState();
    trace(api.send, "first list", {
      sessions: s.live.map((r) => r.id),
      board: s.subs.main.session?.id ?? null,
      pinned: s.pinned,
    });
  }, [known, api]);
  useEffect(() => {
    if (!change) return;
    const s = useBoard.getState();
    const facts = {
      added: change.added,
      continued: change.continued,
      ended: change.ended,
      ...change.why,
      pinned: s.pinned,
      on_new_session: followChoice(s.settings, ON_NEW_SESSION),
      on_session_end: followChoice(s.settings, ON_SESSION_END),
    };
    if (change.continued)
      carryOn(change.why?.board ?? null, change.continued, api.send);
    // moved on: the sessions that started are not asked about in the same breath
    if (change.ended && endedOnBoard(change.ended, api.send)) {
      trace(api.send, "live change", { ...facts, outcome: "moved on: ended" });
      return;
    }
    const outcome = started(change.added, api.send);
    trace(api.send, "live change", { ...facts, outcome });
  }, [change, api]);
}

/** "New session in <project> · Switch · Stay" (FLW-5c), in the strip line. */
function NewSessionQuestion() {
  const asked = useBoard((s) => s.live.find((r) => r.id === s.asking) ?? null);
  const api = useBoardApi();
  if (!asked) return null;
  const answer = (a: NewAnswer) => answerNew(asked.id, a, api.send);
  return (
    <span className="strip-question" role="status">
      New session in {projectOf(asked.cwd) || asked.id.slice(0, 8)} ·{" "}
      <button type="button" onClick={() => answer("switch")}>
        Switch
      </button>{" "}
      ·{" "}
      <button type="button" onClick={() => answer("stay")}>
        Stay
      </button>
      {NEW_WINDOW ? (
        <>
          {" "}
          ·{" "}
          <button type="button" onClick={() => answer("window")}>
            New window
          </button>
        </>
      ) : null}
    </span>
  );
}

/** The running session started last. */
export function newestStarted(live: LiveSession[]): LiveSession | null {
  return live
    .filter(hasLog)
    .reduce<LiveSession | null>(
      (best, r) =>
        best == null || (r.started ?? 0) > (best.started ?? 0) ? r : best,
      null,
    );
}

/** "Follow newest" (`F`): the board picks the running session started last itself and
 * follows it, and unpins. Never the hub's `any`, which picks once at start and
 * stays (FLW-3): asking it went back to that pick, even ended (owner's test,
 * 2026-12-09). With no running session listed, the hub's pick is all there is. */
export function followNewest(send: (f: ClientFrame) => void): void {
  const s = useBoard.getState();
  const newest = newestStarted(s.live);
  trace(send, "follow newest", { had_pin: s.pinned, to: newest?.id ?? null });
  if (s.pinned != null) unpin(send);
  if (newest) follow(newest.id, send, "newest");
  else {
    setSub("main", { replaying: null });
    send(liveSubscribe(null));
  }
  notify("following the newest session");
}

/** The app's window's first subscribe on a connection (note 30): nothing was subscribed
 * at open, so one subscribe, by id: the pin while it runs, else the session last shown
 * while it runs, else the running session started last; the hub's `any` only when none
 * runs. One follower per session at start, not a second one on the `any` pick. */
function firstSubscribe(
  saved: string | null,
  pin: string | null,
  live: LiveSession[],
  send: (f: ClientFrame) => void,
): void {
  if (saved != null) {
    const how = saved === pin ? "pin" : "last";
    trace(send, "first subscribe", { how, id: saved });
    follow(saved, send, "restore");
    return;
  }
  const newest = newestStarted(live);
  if (newest) {
    trace(send, "first subscribe", { how: "newest", id: newest.id });
    follow(newest.id, send, "newest");
    return;
  }
  trace(send, "first subscribe", { how: "any", id: null });
  send(liveSubscribe(null));
}

/** The rows' order: oldest on the left, a new session added on the right, like tabs
 * (owner, 2026-12-08; the hub lists the newest first). */
export const byStart = (live: LiveSession[]) =>
  [...live].sort((a, b) => (a.started ?? 0) - (b.started ?? 0));

/** Rows show while a running session is not the one on the board (FLW-4). */
export const showsRows = (live: LiveSession[], current: string | null) =>
  live.some((r) => r.id !== current);

/** One row per running session while one of them is not on the board (3.2, FLW-4): its
 * state, how long, its project. The one on the board is marked; a click on another locks
 * the window onto it. */
export function SessionRows({ now }: { now: number }) {
  const live = useBoard((s) => s.live);
  const endedTabs = useBoard((s) => s.endedTabs);
  const current = useBoard((s) => s.subs.main.session?.id ?? null);
  const pinned = useBoard((s) => s.pinned);
  const home = useUi((s) => s.home);
  const hiddenTabs = useBoard((s) => s.hiddenTabs);
  const replayTabs = useBoard((s) => s.replayTabs);
  const replaying = useBoard((s) => s.subs.main.replaying?.session ?? null);
  const api = useBoardApi();
  const known = useBoard((s) => s.liveKnown && s.settingsLoaded);
  const restored = useRef(false);
  // at start and after a reconnect the page goes back to the session it last showed
  // while that runs, and its lock with it when it was locked (owner, 2026-12-09); a saved
  // lock whose session no longer runs is forgotten. A browser tab otherwise keeps the
  // hub's pick; the app's window subscribes here for the first time (note 30). Once per
  // connection, when both the first list and the settings have come
  useEffect(() => {
    if (!known) {
      restored.current = false;
      return;
    }
    if (restored.current) return;
    restored.current = true;
    const s = useBoard.getState();
    if (s.subs.main.replaying) return;
    const runs = (id: string | null) =>
      id != null && s.live.some((r) => r.id === id);
    const pin = pinOf(s.settings);
    // the pinned session while it runs, else the last shown, else the hub's pick (owner,
    // 2026-12-09); followed by its id even when the hub picked it already: the owner's
    // board stayed empty on the hub's pick at some starts and showed at once by id
    const saved = [pin, lastOf(s.settings)].find((id) => runs(id)) ?? null;
    // the session this window was opened on, while it runs (note 10); taken once
    const start = useUi.getState().startSession;
    if (start != null) useUi.setState({ startSession: null });
    // a pin whose session no longer runs is forgotten at a restart: its ENDED tab does
    // not outlive the app, and coming back to it would land on a session with no tab
    if (pin != null && runs(pin)) {
      trace(api.send, "pin restored", { id: pin });
      useBoard.setState({ pinned: pin });
    } else if (pin != null) {
      trace(api.send, "pin forgotten: not running", { id: pin });
      savePin(null, api.send);
    }
    if (start != null && runs(start)) {
      trace(api.send, "first subscribe", { how: "window", id: start });
      follow(start, api.send, "window");
      return;
    }
    if (followsAny()) {
      firstSubscribe(saved, pin, s.live, api.send);
      return;
    }
    // a browser tab subscribed its project at open: the hub's pick is what it wants
    const target = saved ?? s.subs.main.session?.id ?? null;
    if (target == null) return;
    follow(target, api.send, saved ? "restore" : "start");
  }, [known, api]);
  // a running session gets a tab once it has a conversation (owner's note 34)
  const tabs = byStart([...live.filter(hasLog), ...endedTabs]).filter(
    (r) => !hiddenTabs.includes(r.id),
  );
  const show = (r: LiveSession) => {
    useUi.setState({ home: false });
    // also the session being replayed: its own tab leaves the replay for the live
    // session (the click did nothing, the id being the one on the board)
    if (r.id !== current || replaying != null) follow(r.id, api.send, "tab");
  };
  const toHome = () => useUi.setState({ home: true });
  return (
    <div className="strip-rows" role="group" aria-label="running sessions">
      <button
        type="button"
        className={`strip-row home${home ? " current" : ""}`}
        aria-current={home ? "true" : undefined}
        title="Home: every session"
        onClick={toHome}
      >
        🏠 Home
      </button>
      {tabs.map((r) => {
        const over = endedTabs.some((t) => t.id === r.id);
        const [icon, word] = over
          ? ["○", "ENDED"]
          : (WORDS[r.state] ?? WORDS.not_running);
        // during a replay the board shows the replay's tab, not this one
        const here = r.id === current && !home && replaying == null;
        const isPin = r.id === pinned;
        const row = (
          <button
            type="button"
            key={r.id}
            className={`strip-row state-${r.state}${here ? " current" : ""}${over ? " ended" : ""}`}
            aria-current={here ? "true" : undefined}
            data-session={r.id}
            title={here ? "on the board" : "show this session on the board"}
            onClick={() => show(r)}
          >
            <span className="strip-state">
              {icon} {word}
            </span>
            {r.state === "working" && r.since ? (
              <span className="strip-time"> · {elapsed(r.since, now)}</span>
            ) : null}
            <span className="strip-row-where">
              {" "}
              · {projectOf(r.cwd) || r.id.slice(0, 8)}
            </span>
            {here ? <span className="dim"> · on the board</span> : null}
            {isPin ? (
              <span className="strip-row-lock" title="the pinned tab">
                {" "}
                📌
              </span>
            ) : null}
          </button>
        );
        const name = projectOf(r.cwd) || r.id.slice(0, 8);
        // an ended session's tab stays until closed (owner's note 24); a running one's ×
        // hides it until Home opens it again (owner's note 35)
        return (
          <span className="strip-tab" key={r.id}>
            {row}
            <button
              type="button"
              className="strip-close"
              aria-label={over ? `close ${name}` : `hide ${name}`}
              title={
                over ? "close this tab" : "hide this tab (Home still lists it)"
              }
              onClick={() =>
                over ? closeTab(r.id, api.send) : hideTab(r.id, api.send)
              }
            >
              ×
            </button>
            {over ? (
              <button
                type="button"
                className="strip-close"
                aria-label={`copy the resume command of ${name}`}
                title="Copy resume command"
                onClick={() => copyResume(r.cwd, r.id, api.copy)}
              >
                ⧉
              </button>
            ) : null}
          </span>
        );
      })}
      {replayTabs.map((r) => {
        const here = replaying === r.session && !home;
        return (
          <span className="strip-tab" key={`replay:${r.session}`}>
            <button
              type="button"
              className={`strip-row replay${here ? " current" : ""}`}
              aria-current={here ? "true" : undefined}
              data-replay={r.session}
              title={
                here
                  ? "this replay is on the board"
                  : "replay this session again, from its first turn"
              }
              onClick={() => {
                // at the speed it was opened with; full speed waits at turn 1 (issue 2)
                if (!here)
                  startReplay(
                    r.session,
                    r.speed,
                    api.send,
                    r.label,
                    "main",
                    startsPaused(r.speed),
                  );
                else useUi.setState({ home: false });
              }}
            >
              ▶ {r.label}
            </button>
            <button
              type="button"
              className="strip-close"
              aria-label={`close the replay of ${r.label.split(" · ")[0]}`}
              title="close this replay"
              onClick={() => closeReplayTab(r.session, api.send)}
            >
              ×
            </button>
          </span>
        );
      })}
      <button
        type="button"
        className="strip-plus"
        title="Home"
        aria-label="Home"
        onClick={toHome}
      >
        +
      </button>
    </div>
  );
}

/** × on an ended session's tab (owner's note 24): the tab goes; when it was the one on
 * the board, the newest running session takes its place (none running: the board stays). */
export function closeTab(id: string, send: (f: ClientFrame) => void): void {
  const s = useBoard.getState();
  trace(send, "close tab", { id, on_board: s.subs.main.session?.id === id });
  useBoard.setState({ endedTabs: s.endedTabs.filter((t) => t.id !== id) });
  if (s.pinned === id) unpin(send); // the pinned tab closed: no pin (owner, 2026-12-09)
  if (s.subs.main.session?.id !== id) return;
  const next = newestStarted(s.live);
  if (next) follow(next.id, send, "tab closed");
}

/** × on a running session's tab (owner's note 35): the tab goes until Home opens the
 * session again. The one on the board gives way to the newest other running session, or
 * to Home when none is left. */
export function hideTab(id: string, send: (f: ClientFrame) => void): void {
  const s = useBoard.getState();
  const hidden = [...s.hiddenTabs, id];
  trace(send, "hide tab", { id, on_board: s.subs.main.session?.id === id });
  useBoard.setState({ hiddenTabs: hidden });
  // the pinned tab hidden: no pin, as for a closed one (changes.md B3, 2026-12-11: the
  // return to the pin brought the hidden tab back within a minute)
  if (s.pinned === id) unpin(send);
  if (s.subs.main.session?.id !== id) return;
  const next = newestStarted(s.live.filter((r) => !hidden.includes(r.id)));
  if (next) follow(next.id, send, "tab hidden");
  else useUi.setState({ home: true });
}

/** The running session most recently active (its state's start), not `but`. */
export function newestRunning(
  live: LiveSession[],
  but: string | null,
): LiveSession | null {
  const when = (r: LiveSession) => r.since ?? r.started ?? 0;
  return live
    .filter((r) => r.id !== but && hasLog(r))
    .reduce<LiveSession | null>(
      (best, r) => (best == null || when(r) > when(best) ? r : best),
      null,
    );
}

/** "This session ended" when the session on the board stops running (FLW-4b): go to the
 * running one most recently active (locking onto it), or stay. With none running, or
 * under `stay`, the words alone; under `switch` the window has moved (FLW-5d). */
export function EndedBanner() {
  // not again for a session the user already said "stay" to: its tab says ENDED
  const ended = useBoard((s) =>
    s.ended != null &&
    s.ended === s.subs.main.session?.id &&
    !s.subs.main.replaying &&
    !s.stayed.includes(s.ended)
      ? s.ended
      : null,
  );
  const live = useBoard((s) => s.live);
  // `stay` says so quietly, no question (FLW-5d, note 19); `switch` has moved already
  const asks = useBoard(
    (s) => followChoice(s.settings, ON_SESSION_END) !== "stay",
  );
  const api = useBoardApi();
  if (ended == null) return null;
  const next = asks ? newestRunning(live, ended) : null;
  return (
    <div className="strip-ended" role="status">
      This session ended
      {next ? (
        <>
          {" · "}
          <button
            type="button"
            onClick={() => {
              useBoard.setState({ ended: null });
              follow(next.id, api.send, "go to");
            }}
          >
            go to {projectOf(next.cwd) || next.id.slice(0, 8)}
          </button>
          {" · "}
          <button
            type="button"
            onClick={() => {
              trace(api.send, "ended: stay", { id: ended });
              useBoard.setState((s) => ({
                ended: null,
                stayed: [...s.stayed, ended],
              }));
            }}
          >
            stay
          </button>
        </>
      ) : null}
    </div>
  );
}

/** 📌 before the project (owner, 2026-12-09): pins the session on the board, the tab the
 * window comes back to after a while elsewhere; again, unpins. Dim when the session shown
 * is not the pinned one. */
function PinButton() {
  const shown = useBoard((s) =>
    s.subs.main.session && !s.subs.main.replaying
      ? s.subs.main.session.id
      : null,
  );
  const pinnedHere = useBoard((s) => s.pinned != null && s.pinned === shown);
  const home = useUi((s) => s.home); // Home cannot be pinned (owner's note 35)
  const api = useBoardApi();
  if (shown == null || home) return null;
  return (
    <button
      type="button"
      className={`strip-lock${pinnedHere ? " locked" : ""}`}
      aria-label={pinnedHere ? "pinned tab" : "pin this tab"}
      aria-pressed={pinnedHere}
      title={
        pinnedHere
          ? "Pinned: after a while on another tab the window comes back here. Click to unpin."
          : "Pin this tab: after a while on another tab, the window comes back here."
      }
      onClick={() => (pinnedHere ? unpin(api.send) : pinHere(api.send))}
    >
      📌
    </button>
  );
}

/** The return to the pinned tab (owner, 2026-12-09): while the board shows another
 * session and the return is on, the window goes back to the pinned one after
 * `follow.return_seconds` (60) with no click, key or scroll on the board; not during a
 * replay, nor while a screen, the pane menu or the pin's pop-up is open (the count stays
 * where it was). The count is kept in `returnLeft`, so the strip shows the very seconds
 * the return fires on; one tick a second, only while it counts. */
function usePinReturn(send: (f: ClientFrame) => void): void {
  const pinned = useBoard((s) => s.pinned);
  const shown = useBoard((s) => s.subs.main.session?.id ?? null);
  const replaying = useBoard((s) => s.subs.main.replaying != null);
  const on = useBoard((s) => returnSettings(s.settings).on);
  const seconds = useBoard((s) => returnSettings(s.settings).seconds);
  const covered = useUi((s) => s.menu || s.screen != null || s.pinPop);
  const away = on && pinned != null && shown != null && shown !== pinned;
  // the latest send, without restarting the count at every render (a live frame re-renders)
  const sendRef = useRef(send);
  sendRef.current = send;
  // a new count when the board leaves the pinned tab, when the seconds change, after a
  // replay; kept while covered
  useEffect(() => {
    useUi.setState({ returnLeft: away && !replaying ? seconds : null });
  }, [away, replaying, seconds, pinned]);
  useEffect(() => {
    if (!away || replaying || covered || pinned == null) return;
    const tick = window.setInterval(() => {
      const left = (useUi.getState().returnLeft ?? seconds) - 1;
      if (left > 0) {
        useUi.setState({ returnLeft: left });
        return;
      }
      useUi.setState({ returnLeft: null });
      follow(pinned, sendRef.current, "return");
    }, 1000);
    const again = () => useUi.setState({ returnLeft: seconds });
    const kinds = ["pointerdown", "keydown", "wheel"] as const;
    kinds.forEach((k) => window.addEventListener(k, again, true));
    return () => {
      window.clearInterval(tick);
      kinds.forEach((k) => window.removeEventListener(k, again, true));
    };
  }, [away, replaying, covered, pinned, seconds]);
}

/** "📌 back to <pinned> in 45 s" while the board shows another tab and the return is on
 * (owner, 2026-12-09); a click opens the pin's pop-up. Hidden in a replay or with a screen
 * open. */
function ReturnCountdown() {
  const left = useUi((s) => s.returnLeft);
  const hidden = useUi((s) => s.menu || s.screen != null);
  const target = useBoard((s) => {
    const all = [...s.live, ...s.endedTabs];
    const r = all.find((x) => x.id === s.pinned);
    return r ? projectOf(r.cwd) || r.id.slice(0, 8) : (s.pinned ?? "");
  });
  if (left == null || hidden) return null;
  return (
    <button
      type="button"
      className="strip-return"
      aria-label="back to the pinned tab"
      title="Settings → Back to the pinned tab after; click for the options"
      onClick={() => useUi.setState((u) => ({ pinPop: !u.pinPop }))}
    >
      📌 back to {target} in {left} s
    </button>
  );
}

/** The pin's pop-up, under the strip (owner, 2026-12-09): the return on or off, its
 * seconds, and "Go back now". The same settings as the Settings screen's rows. Escape or a
 * click outside closes it; while open, the count waits. */
function PinPopup() {
  const open = useUi((s) => s.pinPop);
  const on = useBoard((s) => returnSettings(s.settings).on);
  const seconds = useBoard((s) => returnSettings(s.settings).seconds);
  const pinned = useBoard((s) => s.pinned);
  const api = useBoardApi();
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      const at = e.target as Node | null;
      if (box.current?.contains(at)) return;
      if ((at as HTMLElement | null)?.closest?.(".strip-return")) return;
      useUi.setState({ pinPop: false });
    };
    window.addEventListener("pointerdown", outside, true);
    return () => window.removeEventListener("pointerdown", outside, true);
  }, [open]);
  if (!open) return null;
  const put = (values: Record<string, unknown>) => {
    useBoard.setState((s) => ({ settings: { ...s.settings, ...values } }));
    api.send({ type: "settings_put", values });
  };
  return (
    <div
      className="pin-pop"
      ref={box}
      role="dialog"
      aria-label="the pinned tab"
    >
      <label>
        <input
          type="checkbox"
          checked={on}
          onChange={(e) => {
            put({ [RETURN_ON_KEY]: e.target.checked });
            if (!e.target.checked) useUi.setState({ pinPop: false });
          }}
        />{" "}
        Come back to the pinned tab
      </label>
      <label>
        after{" "}
        <input
          key={seconds}
          type="number"
          aria-label="seconds"
          min={10}
          step={1}
          defaultValue={seconds}
          onBlur={(e) => {
            const n = Number(e.target.value);
            if (Number.isInteger(n) && n >= 10) {
              if (n !== seconds) put({ [RETURN_KEY]: n });
            } else e.target.value = String(seconds);
          }}
          onKeyDown={(e) => {
            // typing is not board keys (the shell leaves a field its keys); Escape
            // is: the field is left, which takes what was typed as a click outside
            // does, and the pop-up closes
            if (e.key === "Enter") e.currentTarget.blur();
          }}
        />{" "}
        seconds
      </label>
      <button
        type="button"
        onClick={() => {
          useUi.setState({ pinPop: false, returnLeft: null });
          if (pinned) follow(pinned, api.send, "go back now");
        }}
      >
        Go back now
      </button>
    </div>
  );
}

export function Strip() {
  useFollowPolicy();
  usePinReturn(useBoardApi().send);
  const status = useBoard((s) => s.subs.main.status);
  const session = useBoard((s) => s.subs.main.session);
  const meta = useBoard((s) => s.subs.main.meta);
  const none = useBoard((s) => s.subs.main.none);
  const notice = useCurrentNotice();
  // one place in time for the board (owner's note 38): the strip is its one marker
  const paused = useUi((s) => s.follow.main?.paused ?? false);
  const pausedLeft = useUi((s) => s.follow.main?.left ?? 0);
  const keys = useUi((s) => s.keys);
  const lastTurn = useBoard((s) =>
    Math.max(
      0,
      ...entries<{ turn?: number }>(s.subs.main.slices.turns ?? null).map(
        (t) => t.turn ?? 0,
      ),
    ),
  );
  const connection = useBoard((s) => s.connection);
  const noStore = useBoard((s) => s.noStore);
  // read only while offline: it changes with every frame
  const lastUpdate = useBoard((s) =>
    s.connection === "open" ? null : s.lastUpdate,
  );
  const offline = connection !== "open";
  const state: LiveState = status?.state ?? "not_running";
  const working = state === "working";
  // rows shown: a working one in them ticks too
  const rowsWorking = useBoard(
    (s) =>
      showsRows(s.live, s.subs.main.session?.id ?? null) &&
      s.live.some((r) => r.state === "working"),
  );
  const ticking =
    working ||
    rowsWorking ||
    (offline && connection !== "refused" && connection !== "outdated");
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!ticking) return; // idle looks idle: no timer
    setNow(Date.now());
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, [ticking]);
  const [icon, word] = WORDS[state];
  const project = (session?.cwd ?? "").split("/").filter(Boolean).pop() ?? "";
  // the session's meta is sent once; the turns slice grows as turns start
  const turns = Math.max(
    typeof meta.turns === "number" ? meta.turns : 0,
    lastTurn,
  );
  return (
    <>
      <div className={`strip state-${state}`} data-testid="strip">
        <span className="strip-state" role="status">
          {icon} {word}
        </span>
        {working && status?.since ? (
          <span className="strip-time"> · {elapsed(status.since, now)}</span>
        ) : null}
        {status?.doing && (working || state === "needs_approval") ? (
          <span className="strip-doing" title={status.doing}>
            {" "}
            · {status.doing}
          </span>
        ) : null}
        {offline ? (
          <span className="strip-offline">
            {" "}
            {connection === "refused"
              ? " · refused: open the address the server printed"
              : connection === "outdated"
                ? " · this page is from another version of ccboard: reload"
                : " · disconnected"}
            {lastUpdate ? ` · last update ${elapsed(lastUpdate, now)} ago` : ""}
          </span>
        ) : null}
        {noStore && !offline ? (
          // the server runs without its database (a data folder a newer ccboard wrote):
          // settings, layouts, notes and the index are not there, and the reason says
          // what to do
          <span className="strip-offline"> · no database: {noStore}</span>
        ) : null}
        {paused ? (
          <button
            type="button"
            className="strip-paused"
            onClick={() =>
              document
                .querySelectorAll(".leaf")
                .forEach((leaf) => sendPaneKey(leaf, "catch_up"))
            }
          >
            ⏸ paused · catching up in {pausedLeft} s · {hint("catch_up", keys)}{" "}
            to catch up
          </button>
        ) : null}
        <ReturnCountdown />
        <NewSessionQuestion />
        {notice ? (
          // said by the shell's live region (Announcer.tsx), which is on the page before
          // the words are: a region that arrives with its words is often not read, and
          // two regions would say it twice
          <span className="strip-notice">{notice}</span>
        ) : null}
        <span className="strip-where">
          <PinButton />
          {none
            ? // the app installs the hook from its menu; a browser tab has the command
              // (README "Getting started", 2026-12-12)
              inApp()
              ? "No Claude Code session found in a project yet. Start Claude Code; Help → Install hook… shows a new session at once."
              : "No Claude Code session found in a project yet. Run `ccboard init` to install the hook, or start Claude Code."
            : project
              ? `${project} · turn ${turns}`
              : ""}
        </span>
      </div>
      <PinPopup />
      <EndedBanner />
      <SessionRows now={now} />
    </>
  );
}
