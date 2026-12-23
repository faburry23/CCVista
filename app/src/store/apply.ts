// What each frame does to the store. Pure: (state, frame) → the fields that change.
import {
  EVENTS_MAX,
  SYSTEM_MAX,
  type BoardState,
  type LiveChange,
  type SubState,
} from "./store";
import { applyDelta, fromSnapshot } from "./slices";
import { unknown } from "./unknown";
import {
  SERVER_FRAME_TYPES,
  SLICES,
  hasLog,
  type BoardEvent,
  type LiveSession,
  type ServerFrame,
  type SliceName,
} from "./types";

const isSlice = (name: string): name is SliceName =>
  (SLICES as readonly string[]).includes(name);

const KNOWN_FRAMES = new Set<string>(SERVER_FRAME_TYPES);

/** The frames that name a subscription: they change that subscription's session. */
const PER_SUB = new Set<string>([
  "session",
  "none",
  "snapshot",
  "events",
  "state",
  "status",
  "select",
  "recorder",
  "skipped",
  "notes",
  "marks",
  "task_output",
  "replay_state",
  "project_files",
  "file",
  "file_change",
  "file_diff",
  "file_history",
  "approvals",
]);

function withEvents(events: BoardEvent[], more: BoardEvent[]): BoardEvent[] {
  const all = events.concat(more);
  return all.length > EVENTS_MAX ? all.slice(all.length - EVENTS_MAX) : all;
}

/** The changes one frame makes. `now` is ms since 1970 (for "last update"). */
export function applyFrame(
  s: BoardState,
  f: ServerFrame,
  now: number,
): Partial<BoardState> {
  // a frame type or a slice this board does not know (a newer server's): nothing is
  // written for it, not even the time (the architecture review of 2026-12-23)
  if (!KNOWN_FRAMES.has(f.type)) {
    unknown("frame type", f.type);
    return {};
  }
  if (f.type === "state" && !isSlice(f.slice)) {
    unknown("slice", f.slice);
    return {};
  }
  const touched = { lastUpdate: now };
  // a frame for one subscription changes that subscription's session (owner's note 17);
  // one for a subscription gone (a late frame after it closed) changes nothing
  if (PER_SUB.has(f.type) && "sub" in f && typeof f.sub === "string") {
    const cur = s.subs[f.sub];
    if (!cur) return touched;
    const sub = applySub(cur, f, now);
    // a new session on the strip's subscription: the board's ended banner and question
    const board =
      f.type === "session" &&
      f.sub === "main" &&
      (f.switched || cur.session?.id !== f.session.id)
        ? {
            ended: endedOnArrival(s, f.session.id),
            asking: s.asking === f.session.id ? null : s.asking,
          }
        : {};
    return {
      ...touched,
      ...board,
      subs: { ...s.subs, [f.sub]: { ...cur, ...sub } },
    };
  }
  switch (f.type) {
    case "system":
      // the machine's sample, whichever subscription asked for it (note 17)
      return {
        ...touched,
        system: f.sample,
        systemHistory: [...s.systemHistory, f.sample].slice(-SYSTEM_MAX),
        // a sample a second is not news: no accent edge, no unread dot for it
      };
    case "settings":
      return { ...touched, settings: f.values, settingsLoaded: true };
    case "panes":
      return { ...touched, userPanes: f.panes };
    case "pane_reload":
      return {
        ...touched,
        paneReloads: {
          ...s.paneReloads,
          [f.id]: (s.paneReloads[f.id] ?? 0) + 1,
        },
      };
    case "query":
      return {
        ...touched,
        queryReplies: {
          ...s.queryReplies,
          [`${f.pane}:${f.req}`]: { result: f.result, error: f.error },
        },
      };
    case "spend":
      return { ...touched, spend: { day: f.day, week: f.week } };
    case "sessions": {
      // the asker is the req's prefix (changes.md B6); a reply without one is everyone's
      const asker = f.req?.split("-")[0];
      const home = !asker || asker === "home";
      const menu = !asker || asker === "menu";
      const screen = !asker || (asker !== "home" && asker !== "menu");
      return {
        ...touched,
        ...(home ? { homeSessions: f.rows } : {}),
        ...(menu ? { menuSessions: f.rows } : {}),
        ...(screen ? { sessions: f.rows, sessionsTotal: f.total ?? null } : {}),
        sessionsReq: f.req ?? null,
      };
    }
    case "search":
      return { ...touched, searchHits: f.hits };
    case "days":
      return { ...touched, days: f.rows };
    case "export":
      return {
        ...touched,
        exported: {
          session: f.session,
          format: f.format,
          name: f.name,
          content: f.content,
          ...(f.req ? { req: f.req } : {}),
        },
      };
    case "layouts":
      return { ...touched, layouts: f.names };
    case "layout":
      return { ...touched, layout: { name: f.name, tree: f.tree } };
    case "error": {
      const errors = [
        ...s.errors.slice(-19),
        { code: f.code, message: f.message, ...(f.req ? { req: f.req } : {}) },
      ];
      // the strip's replay refused (changes.md B5): back to the session shown before,
      // the tab gone, the shell says why
      if (s.replayReq && f.req === s.replayReq.req) {
        const { session } = s.replayReq;
        return {
          ...touched,
          errors,
          replayReq: null,
          replayError: { session, message: f.message },
          replayTabs: s.replayTabs.filter((r) => r.session !== session),
          subs: {
            ...s.subs,
            main: { ...s.subs.main, replaying: null, returnTo: null },
          },
        };
      }
      // a leaf's own replay refused (issue 39; the fourth sweep, finding 12): it is
      // asked without a `req`, the frame names its subscription. It replays nothing
      // any more and the shell says why, as for the strip's; it stayed "replaying",
      // an empty pane with no word
      const own = f.sub != null && f.sub !== "main" ? s.subs[f.sub] : undefined;
      if (f.code === "no_archive" && f.sub != null && own?.replaying)
        return {
          ...touched,
          errors,
          replayError: { session: own.replaying.session, message: f.message },
          subs: { ...s.subs, [f.sub]: { ...own, replaying: null } },
        };
      // the notes sent under this `req` were not saved: the notes pane says why at
      // once, where it waited for an answer that never came. Only the newest save's
      // error counts: an older one's `req` is no longer the one awaited
      const unsaved =
        f.req != null
          ? Object.keys(s.subs).find((k) => s.subs[k].notesSent?.req === f.req)
          : undefined;
      if (unsaved != null) {
        const at = s.subs[unsaved];
        return {
          ...touched,
          errors,
          subs: {
            ...s.subs,
            [unsaved]: {
              ...at,
              notesSent: { ...at.notesSent!, failed: f.message },
            },
          },
        };
      }
      return { ...touched, errors };
    }
    case "live": {
      const change = liveChange(s, f.sessions);
      // a continuation is not an end: the window moves on (FLW-5b)
      const ended = change?.continued ? null : endedNow(s, f.sessions);
      // ended in this very list: `on_session_end` acts on it (FLW-5d)
      const endedHere = ended != null && ended !== s.ended ? ended : null;
      return {
        ...touched,
        live: f.sessions,
        liveKnown: true,
        liveChange:
          change || endedHere
            ? {
                added: change?.added ?? [],
                continued: change?.continued ?? null,
                why: change?.why,
                ended: endedHere,
              }
            : null,
        asking: f.sessions.some((r) => r.id === s.asking) ? s.asking : null,
        ended,
        endedTabs: keptTabs(s, f.sessions, change),
        endedSeen: seenEnded(s, f.sessions, change, now),
        // a hidden session that ended is gone: hidden stays hidden (no ENDED tab)
        hiddenTabs: s.hiddenTabs.filter((id) =>
          f.sessions.some((r) => r.id === id),
        ),
      };
    }
    case "rules":
      return {
        ...touched,
        rules: {
          builtin: f.builtin,
          user: f.user,
          error: f.error,
          path: f.path,
          ...(f.req ? { req: f.req } : {}),
        },
      };
    case "webhook_test":
      return { ...touched, webhookTest: { ok: f.ok, message: f.message } };
    default:
      return touched; // welcome, pong, replies a screen asked for
  }
}

/** The changes a frame makes to one subscription's session. */
function applySub(s: SubState, f: ServerFrame, now: number): Partial<SubState> {
  switch (f.type) {
    case "session":
      if (f.switched || s.session?.id !== f.session.id) {
        return {
          session: f.session,
          meta: f.meta,
          none: null,
          slices: {},
          changed: {},
          project: null,
          file: null,
          events: [],
          olderEvents: 0,
          loading: true,
          selection: null,
          taskOutput: {},
          // the new session's counts and recorder come after its greeting (review PRO-1)
          skipped: {},
          skippedShapes: {},
          recording: null,
          // the old session's bookmarks, sent as this one's, would replace them (PAN-27)
          marks: [],
          markList: [],
          marksLoaded: false,
          // and its notes, saved as this one's, would replace this one's (issue 39)
          notes: "",
          notesLoaded: false,
          generation: s.generation + 1,
        };
      }
      return {
        session: f.session,
        meta: f.meta,
        none: null,
        loading: true,
        events: [],
        olderEvents: 0,
      };
    case "none":
      return {
        none: { project: f.project, recent: f.recent },
        session: null,
        status: null, // no session: the strip says NOT RUNNING, not the last state
        slices: {},
        events: [],
        loading: false,
        selection: null, // the old session's turn is nobody's now (changes.md B11)
      };
    case "snapshot":
      return {
        events: withEvents(s.events, f.events),
        // the last chunk says how many older events the first page left out (9.7b)
        olderEvents: f.before ?? s.olderEvents,
        loading: f.more,
      };
    case "events":
      if (f.history) return {}; // a history answer goes to the pane that asked
      return {
        events: withEvents(s.events, f.events),
        changed: f.replay ? s.changed : { ...s.changed, events: now },
      };
    case "state": {
      if (!isSlice(f.slice)) return {};
      // one change (`delta`), or a tick's changes to the slice in order (`deltas`)
      const ops = f.deltas ?? (f.delta ? [f.delta] : null);
      const slice = f.slice;
      const before = s.slices[slice] ?? null;
      const next = ops
        ? ops.reduce((v, op) => applyDelta(slice, v, op), before)
        : fromSnapshot(slice, f.snapshot);
      // deltas that changed nothing (ops this board does not know): nothing arrived
      if (ops && next === before) return {};
      return {
        slices: { ...s.slices, [slice]: next },
        // a snapshot is the past; only a delta is something that just arrived
        changed: ops ? { ...s.changed, [slice]: now } : s.changed,
      };
    }
    case "status": {
      const status = {
        state: f.state,
        detail: f.detail,
        since: f.since,
        doing: f.doing,
      };
      // the server repeats the status every 5 s: an unchanged one re-renders nothing
      const same =
        s.status != null &&
        (Object.keys(status) as (keyof typeof status)[]).every(
          (k) => s.status?.[k] === status[k],
        );
      return same ? {} : { status };
    }
    case "select":
      return {
        selection: {
          turn: f.turn,
          call: f.call,
          file: f.file,
          seq: f.seq,
          src: f.src,
          origin: f.origin,
        },
      };
    case "recorder":
      return { recording: { on: f.on, stopped: f.stopped } };
    case "skipped":
      return { skipped: f.counts, skippedShapes: f.shapes ?? {} };
    case "notes":
      // the answer to the notes sent ends their wait here, an editor on the screen or
      // not; notes with another text (an older `notes_get`'s) leave it
      return {
        notes: f.text,
        notesLoaded: true,
        // by its `req` when the server sends one back, else by the text (an older one)
        ...(s.notesSent?.text === f.text ||
        (f.req != null && s.notesSent?.req === f.req)
          ? { notesSent: null }
          : {}),
      };
    case "marks":
      return {
        marks: f.turns,
        markList: f.marks ?? f.turns.map((turn) => ({ turn })),
        marksLoaded: true,
        marksReq: f.req ?? null,
      };
    case "task_output":
      return {
        taskOutput: {
          ...s.taskOutput,
          [f.task_id]: { lines: f.lines, note: f.note },
        },
      };
    case "replay_state":
      return s.replaying
        ? {
            replaying: {
              ...s.replaying,
              speed: f.speed,
              paused: f.paused,
              done: f.done,
              turn: f.turn,
              turns_total: f.turns_total,
            },
          }
        : {};
    case "approvals":
      return { approvals: f.rows };
    case "project_files":
      return {
        project: { root: f.root, paths: f.paths, truncated: f.truncated },
      };
    case "file":
      return {
        file: { path: f.path, content: f.content, note: f.note },
      };
    case "file_change":
      return {
        fileChange: {
          session: f.session,
          call_id: f.call_id,
          path: f.path,
          files: f.files,
          note: f.note,
        },
      };
    case "file_diff":
      return {
        fileDiff: { path: f.path, file: f.file, note: f.note, req: f.req },
      };
    case "file_history":
      return { fileHistory: { path: f.path, rows: f.rows } };
    default:
      return {};
  }
}

/** The session on the board (the strip's, `main`'s: note 17) ended when the list named
 * it and this one does not (a replay is not live); it stops being ended when it runs
 * again (a resume; FLW-4b). The list emptied on a reconnect is not a frame, so it never
 * counts. */
function endedNow(s: BoardState, now: LiveSession[]): string | null {
  const id = s.subs.main.session?.id ?? null;
  const runs = (list: LiveSession[], x: string | null) =>
    x != null && list.some((r) => r.id === x);
  if (!s.subs.main.replaying && runs(s.live, id) && !runs(now, id)) return id;
  return runs(now, s.ended) ? null : s.ended;
}

/** A session put on the board while it does not run (back to live to a session that
 * ended meanwhile, a tab of one just closed): ended, so the banner says so. Not for a
 * replay's own session, nor before the running sessions are known (an older Claude Code
 * writes no live files). */
function endedOnArrival(s: BoardState, id: string): string | null {
  if (s.subs.main.replaying || !s.liveKnown) return null;
  return s.live.some((r) => r.id === id) ? null : id;
}

/** What this list changed (FLW-5); null for the first list of a connection (what runs,
 * not what started) and when nothing started. The window's session is the one on the
 * board, or during a replay the lock. It carries on in a new session with its process
 * (`/clear`, a resume: it left the list in this same frame), or in a new session in its
 * folder while it does not run (`/exit`, then `claude` there again). */
function liveChange(s: BoardState, now: LiveSession[]): LiveChange | null {
  if (!s.liveKnown) return null;
  // new to the list at all (a /clear's new id counts at once), and new with a log: a
  // session is "started" when it has a conversation (owner's note 34)
  const freshAll = now.filter((r) => !s.live.some((p) => p.id === r.id));
  const wasLogged = (id: string) =>
    s.live.some((p) => p.id === id && hasLog(p));
  const freshLogged = now.filter((r) => hasLog(r) && !wasLogged(r.id));
  if (freshAll.length === 0 && freshLogged.length === 0) return null;
  const mine = s.subs.main.replaying
    ? s.pinned
    : (s.subs.main.session?.id ?? null);
  const before = s.live.find((r) => r.id === mine);
  const running = mine != null && now.some((r) => r.id === mine);
  const cwd =
    before?.cwd ??
    (s.subs.main.session?.id === mine ? s.subs.main.session?.cwd : null);
  const byPid =
    before?.pid != null
      ? freshAll.find((r) => r.pid === before.pid)
      : undefined;
  // the same folder only with a log: `claude --resume`'s picker there is not the work
  // carrying on (owner's note 34, the advisor's reading of the log)
  const byDir = cwd ? freshLogged.find((r) => r.cwd === cwd) : undefined;
  const continued =
    mine != null && !running ? ((byPid ?? byDir)?.id ?? null) : null;
  return {
    added: freshLogged
      .map((r) => r.id)
      .filter((id) => id !== continued && id !== s.subs.main.session?.id),
    continued,
    ended: null,
    why: {
      board: mine,
      board_running: running,
      same_pid: byPid != null,
      same_folder: byDir != null,
      folder_known: Boolean(cwd),
    },
  };
}

/** The sessions that left the running list with this one, marked not running: not one
 * that never had a conversation, nor one whose process goes on under another id (a
 * /clear or a resume, for any tab: owner's note 34; a continuation's old id: the work
 * carries on in the new one). */
function leftNow(
  s: BoardState,
  now: LiveSession[],
  change: LiveChange | null,
): LiveSession[] {
  const runs = (id: string) => now.some((r) => r.id === id);
  const carried = change?.continued ? change.why?.board : null;
  const goesOn = (r: LiveSession) =>
    r.pid != null && now.some((n) => n.pid === r.pid);
  return s.live
    .filter((r) => !runs(r.id) && r.id !== carried && hasLog(r) && !goesOn(r))
    .map((r) => ({ ...r, state: "not_running" as const }));
}

/** Home's ended sessions after this list (issue 5): every one that left it, its tab
 * hidden or not, until it runs again; `since` is when it was seen to end (`at`), so Home
 * lists it under "Ended today" that day only. */
function seenEnded(
  s: BoardState,
  now: LiveSession[],
  change: LiveChange | null,
  at: number,
): LiveSession[] {
  const runs = (id: string) => now.some((r) => r.id === id);
  const left = leftNow(s, now, change).map((r) => ({ ...r, since: at }));
  const kept = s.endedSeen.filter(
    (t) => !runs(t.id) && !left.some((r) => r.id === t.id),
  );
  return kept.length === s.endedSeen.length && left.length === 0
    ? s.endedSeen
    : [...kept, ...left];
}

/** The ended sessions' tabs after this list (owner's note 24): a session that left it
 * stays as a tab, marked not running, until closed; one running again (a resume) is a
 * live tab again. A hidden tab leaves none. */
function keptTabs(
  s: BoardState,
  now: LiveSession[],
  change: LiveChange | null,
): LiveSession[] {
  const runs = (id: string) => now.some((r) => r.id === id);
  const left = leftNow(s, now, change).filter(
    (r) => !s.hiddenTabs.includes(r.id),
  );
  const kept = s.endedTabs.filter(
    (t) => !runs(t.id) && !left.some((r) => r.id === t.id),
  );
  return kept.length === s.endedTabs.length && left.length === 0
    ? s.endedTabs
    : [...kept, ...left];
}
