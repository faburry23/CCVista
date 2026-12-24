// The board's one store: the derived state's slices, a bounded ring of events, the
// live status and session, the selection and the UI state. Frames change it only
// through apply.ts; panes read it with hooks and never touch the transport.
import { create } from "zustand";

import type {
  BoardEvent,
  LiveSession,
  SessionInfo,
  SliceName,
  Status,
  UserPaneInfo,
  RulesReply,
} from "./types";
import type { SliceValue } from "./slices";

/** System samples kept (one a second while a pane shows them). */
export const SYSTEM_MAX = 120;

/** Events kept in memory; older ones are fetched again through `history`. */
export const EVENTS_MAX = 5000;

export interface Selection {
  turn: number;
  call?: string | null;
  file?: string | null;
  /** The clicked entry's log line; none: the start of the turn. */
  seq?: number | null;
  /** The pane it was made in ("commands", "turns"...). */
  src?: string | null;
  /** Who made it: "here", a leaf ("leaf:<its id>") or another client's id. */
  origin: string;
  /** Set by a user's scroll, not a click (the board's place in time, owner's note 38): kept
   * on the board, never sent as a `select` frame. */
  soft?: boolean;
}

/** "refused": the server closed with 4403 (a token from before it restarted).
 * "outdated": the server speaks another protocol version than this page (it closed with
 * 4426, or its welcome said so): a tab left open across an update. Only a reload helps. */
export interface Mark {
  turn: number;
  line?: number | null;
  label?: string;
}

export type Connection =
  "connecting" | "open" | "closed" | "refused" | "outdated";

/** What a `live` list changed against the one before it (FLW-5), for the strip to act
 * on: the sessions that started, and the one that carries on the session the window
 * shows (a `/clear` keeps its process; `claude` again in its folder after it ended). */
export interface LiveChange {
  added: string[];
  continued: string | null;
  /** The session on the board, ended in this list (FLW-5d). */
  ended: string | null;
  /** Why it is a continuation or not, for the debug log (note 20): yes/no only. */
  why?: {
    board: string | null;
    board_running: boolean;
    same_pid: boolean;
    same_folder: boolean;
    folder_known: boolean;
  };
}

/** What the board holds of one session, by subscription (owner's note 17): the fields
 * set by frames that name a `sub`, and the board's own selection, replay and change
 * marks for it. */
export interface SubState {
  slices: Partial<Record<SliceName, SliceValue>>;
  events: BoardEvent[];
  /** Still receiving the history. */
  loading: boolean;
  /** Events older than the first page that the server left out (9.7b): a turn among
   * them comes back through history on demand. */
  olderEvents: number;
  /** The session shown before a replay opened: "back to live" returns there (owner,
   * 2026-12-09; it went to the hub's pick, even ended). */
  returnTo: string | null;
  session: SessionInfo | null;
  meta: Record<string, unknown>;
  /** No session yet for the project (and recent folders that have one). */
  none: { project?: string | null; recent: string[] } | null;
  status: Status | null;
  skipped: Record<string, number>;
  /** Example shapes of what the adapter did not understand, by kind (phase 9.5a). */
  skippedShapes: Record<string, string[]>;
  recording: { on: boolean; stopped?: string } | null;
  selection: Selection | null;
  /** When live data last arrived, by slice name and "events" (not history or replay). */
  changed: Record<string, number>;
  /** Bumped on a session switch: panes reset. */
  generation: number;
  notes: string;
  /** The session's notes have arrived: the notes pane saves nothing before (issue 39). */
  notesLoaded: boolean;
  /** The notes sent for a session and not answered yet (the notes pane: not "saved"). */
  notesSent: {
    session: string;
    text: string;
    /** The id the `notes_set` carried: its answer, or its error, comes back with it. */
    req?: string;
    /** The server answered that request with an error: its message. */
    failed?: string;
  } | null;
  marks: number[];
  /** The bookmarks with the entry (log line) and what it was about (additions.md 5). */
  markList: Mark[];
  /** The session's bookmarks have arrived: `b` waits for them after a switch (review PAN-27). */
  marksLoaded: boolean;
  /** The id of the `marks_set` the newest `marks` frame answered (null: a `marks_get`,
   * or a server that sends none): `b` says "bookmarked" at its own. */
  marksReq: string | null;
  /** An archived session being replayed instead of the live one. */
  replaying: {
    session: string;
    speed: number;
    paused?: boolean;
    done?: boolean;
    /** The turns read so far, and the session's (null: unknown; owner's note 15). */
    turn?: number;
    turns_total?: number | null;
  } | null;
  /** The project folder's files (reply to `project_files`). */
  project: { root: string; paths: string[]; truncated: boolean } | null;
  /** The newest file preview (reply to `file_read`). */
  file: { path: string; content: string | null; note: string } | null;
  /** Background tasks' output tails, by task id (reply to `task_output`). */
  taskOutput: Record<string, { lines: string[]; note: string }>;
  /** The newest `file_change` reply (a history row's diff). */
  fileChange: {
    session: string;
    call_id: string;
    path: string;
    files: unknown[];
    note: string;
  } | null;
  /** The newest `file_diff` reply (Ctrl+O's diff, owner's note 11). */
  fileDiff: {
    path: string;
    file: string | null;
    note: string;
    req?: string;
  } | null;
  /** The newest `file_history` reply. */
  fileHistory: { path: string; rows: unknown[] } | null;
  /** The newest reply to `approvals` (the approvals pane, phase 9.3b). */
  approvals: unknown[] | null;
}

export interface BoardState {
  /** Every Claude Code session running now (3.2): the strip's rows. */
  live: LiveSession[];
  /** The pinned tab (owner, 2026-12-09): the session the window comes back to after a
   * while on another. Kept when it ends; cleared by 📌, `F` or × on its tab. Saved as the
   * `follow.pin` setting (Strip.tsx). */
  pinned: string | null;
  /** The session on the board, when a `live` list stopped naming it while the board
   * showed it (FLW-4b): the strip's "This session ended" banner. */
  ended: string | null;
  /** A `live` list arrived on this connection: the next one's new ids started now. */
  liveKnown: boolean;
  /** The newest `live` frame's change, when it changed something (FLW-5). */
  liveChange: LiveChange | null;
  /** The risk rules for Settings → Advanced (owner's note 7); null before the reply. */
  rules: RulesReply | null;
  /** How the settings screen's "Send a test" went (owner's note 31). */
  webhookTest: { ok: boolean; message: string } | null;
  /** Tabs of sessions that ended, kept until closed with × (owner's note 24): as they
   * were last listed, `not_running`. Not reset on a reconnect. */
  endedTabs: LiveSession[];
  /** Every session seen to leave the running list since the board loaded, its tab hidden
   * or not, as last listed and `not_running`: Home's cards for them (issue 5). One that
   * runs again leaves it. Not reset on a reconnect. */
  endedSeen: LiveSession[];
  /** The ended sessions the user said "stay" to: their banner does not come back when
   * their tab is shown again (the owner's test, 2026-12-09). Kept until the app quits. */
  stayed: string[];
  /** Running sessions whose tab was hidden with × (owner's note 35): Home still lists them
   * and opening one there shows its tab again. Kept until the app quits. */
  hiddenTabs: string[];
  /** The replays opened, one tab each (▶, owner's note 35); kept until closed with ×. */
  replayTabs: { session: string; label: string; speed: number }[];
  /** This connection's settings have arrived: a restart's restore waits for them. */
  settingsLoaded: boolean;
  /** Why this connection's server has no database (its `no_store` error's message: a
   * data folder written by a newer CCVista, a file that cannot be opened): the strip
   * says it. Null when it has one, as far as this connection knows. */
  noStore: string | null;
  /** The new session the strip asks about (FLW-5c `ask`), until answered, it ends, or
   * the board shows it. One at a time. */
  asking: string | null;
  connection: Connection;
  /** When the last frame arrived (ms since 1970). */
  lastUpdate: number | null;
  settings: Record<string, unknown>;
  layouts: string[];
  /** The archived sessions (reply to `sessions`): the sessions screen's. A reply names
   * its asker in its `req` (`home-…`, `menu-…`, `sessions-…`; changes.md B6); one without
   * fills every asker's. */
  sessions: unknown[];
  /** Home's rows and the pane menu's (the same reply, each asker's own). */
  homeSessions: unknown[];
  menuSessions: unknown[];
  /** Today's and this week's spend in USD, from the index (reply to `spend`, 9.10c). */
  spend: { day: number; week: number } | null;
  /** The archive's and the database's sizes, with the sessions (owner's note 16). */
  sessionsTotal: { archive_bytes: number; db_bytes: number } | null;
  /** The newest reply to `search` (the search screen, phase 9.3a). */
  searchHits: unknown[];
  /** The newest export (reply to `export`), waiting to be saved. */
  exported: {
    session: string;
    format: string;
    name: string;
    content: string;
    /** The id of the request it answers (issue 39). */
    req?: string;
  } | null;
  /** The newest reply to `days` (the sessions screen's day view, phase 9.3c). */
  days: unknown[] | null;
  /** The installed user panes (reply to `panes`, step 8.1). */
  userPanes: UserPaneInfo[];
  /** Answers to user panes' `query`, by "<pane>:<req>". */
  queryReplies: Record<string, { result: unknown; error?: string }>;
  /** How many times each user pane was asked to reload (`ccvista pane dev`). */
  paneReloads: Record<string, number>;
  layout: { name: string; tree: unknown } | null;
  /** The newest 20 `error` frames; `req` when the request gave one (changes.md B5). */
  errors: { code: string; message: string; req?: string }[];
  /** The strip's replay asked for and not answered yet: an `error` with its `req` ends it
   * (changes.md B5). */
  replayReq: { req: string; session: string } | null;
  /** A replay the server refused, for the shell to say so once. */
  replayError: { session: string; message: string } | null;
  /** The `req` of the newest `sessions` reply, null when it had none. */
  sessionsReq: string | null;
  /** What each subscription but `main` follows (owner's note 17), sent again on every new
   * connection; not reset by one. */
  subTargets: Record<
    string,
    { session: string } | { replay: string; speed: number }
  >;
  /** The machine's newest system sample and the recent ones, oldest first (sparklines):
   * the board's, whichever subscription asked for them (note 17). */
  system: Record<string, unknown> | null;
  systemHistory: Record<string, unknown>[];
  /** Each subscription's session, by name: `main` (the strip's, the tabs') and the ones a
   * leaf names, `s2`, `s3`… (owner's note 17). */
  subs: Record<string, SubState>;
}

/** The per-session fields as they are before any frame. */
export const emptySub = (): SubState => ({
  slices: {},
  events: [],
  loading: false,
  olderEvents: 0,
  returnTo: null,
  session: null,
  meta: {},
  none: null,
  status: null,
  skipped: {},
  skippedShapes: {},
  recording: null,
  selection: null,
  changed: {},
  generation: 0,
  notes: "",
  notesLoaded: false,
  notesSent: null,
  marks: [],
  markList: [],
  marksLoaded: false,
  marksReq: null,
  fileHistory: null,
  approvals: null,
  fileChange: null,
  fileDiff: null,
  taskOutput: {},
  project: null,
  file: null,
  replaying: null,
});

export const initialState = (): BoardState => ({
  system: null,
  systemHistory: [],
  subs: { main: emptySub() },
  subTargets: {},
  live: [],
  pinned: null,
  ended: null,
  liveKnown: false,
  liveChange: null,
  webhookTest: null,
  rules: null,
  asking: null,
  settingsLoaded: false,
  noStore: null,
  endedTabs: [],
  endedSeen: [],
  stayed: [],
  hiddenTabs: [],
  replayTabs: [],
  connection: "connecting",
  lastUpdate: null,
  settings: {},
  layouts: [],
  days: null,
  userPanes: [],
  queryReplies: {},
  paneReloads: {},
  sessions: [],
  homeSessions: [],
  menuSessions: [],
  sessionsTotal: null,
  sessionsReq: null,
  replayReq: null,
  replayError: null,
  spend: null,
  searchHits: [],
  exported: null,
  layout: null,
  errors: [],
});

export const useBoard = create<BoardState>(() => initialState());

/** Reset the store (tests, and a new connection to another server). */
export function resetBoard(): void {
  useBoard.setState(initialState(), true);
}
