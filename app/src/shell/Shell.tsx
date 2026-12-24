// The whole window: the strip, the board, the board's keys, and saving the layout.
import { useEffect, useRef, useState } from "react";

import { Board, splitMin } from "../layout/Board";
import {
  PRESETS,
  focusFrom,
  idAt,
  leaves,
  parse,
  pathOf,
  readingOrder,
  resizeLeaf,
} from "../layout/tree";
import {
  actionFor,
  composing,
  defOf,
  hint,
  keyName,
  type Changes,
} from "../lib/keys";
import { notify, whenCopied, type Copied } from "../lib/notice";
import { ANSWER_WAIT_MS, nextReq } from "../lib/req";
import { boardText } from "../lib/summary";
import { scoped } from "../lib/window";
import { sendPaneKey } from "../lib/paneKeys";
import { applyFonts, applyTheme } from "../lib/theme";
import { PANES } from "../panes/registry";
import { entries } from "../store/slices";
import { useBoard } from "../store/store";
import type { ClientFrame } from "../store/types";
import {
  closePane,
  keptFilters,
  setLayout,
  toggleZoom,
  useUi,
  type Screen,
} from "../store/ui";
import { devPane, inApp } from "../transport/live";
import { registerUserPanes } from "../userPanes";
import { Announcer } from "./Announcer";
import { useBoardApi } from "./context";
import { type HashAction, parseHash } from "./hash";
import { PaneMenu } from "./PaneMenu";
import { ReplayBar, Screens, applySettings, clampScale } from "./Screens";
import { Strip, followNewest } from "./Strip";
import { setSub } from "../store/sub";

/** How long the board waits at startup for the saved layout before it draws the
 * default one (no server yet, or a slow one). */
export const LAYOUT_WAIT_MS = 2000;

function moveTurn(step: number, send: (f: ClientFrame) => void): void {
  const last = lastTurn();
  if (!last) return;
  // with no selection yet, [ goes to the last turn and ] stays there (the reference)
  const cur =
    useBoard.getState().subs.main.selection?.turn ??
    (step < 0 ? last + 1 : last);
  const turn = Math.min(Math.max(1, cur + step), last);
  // the start of the turn in every pane, like a click on a turn line
  setSub("main", { selection: { turn, src: "turns", origin: "here" } });
  send({ type: "select", sub: "main", turn, src: "turns" }); // other clients follow
}

/** What a bookmark is about: the first line of the selected entry (the command, the
 * prompt, the answer), read from the events the board holds. */
function labelOf(seq: number | null | undefined): string {
  if (seq == null) return "";
  const e = useBoard.getState().subs.main.events.find((x) => x.seq === seq);
  const text = String(e?.summary ?? e?.text ?? "");
  return text.trim().split("\n")[0].slice(0, 120);
}

/** `b`: bookmark the selected entry's turn and line, with a label (the newest turn when
 * nothing is selected), or remove the turn's bookmark (additions.md 5). */
function toggleMark(send: (f: ClientFrame) => void): void {
  const s = useBoard.getState();
  const session = s.subs.main.session?.id;
  const turn = s.subs.main.selection?.turn ?? lastTurn();
  if (!session || !turn) return;
  // the list sent replaces every bookmark: made before this session's arrive, it would
  // wipe them (review PAN-27)
  if (!s.subs.main.marksLoaded) {
    notify("bookmarks are still loading");
    return;
  }
  const had = s.subs.main.markList.some((m) => m.turn === turn);
  const seq =
    s.subs.main.selection?.turn === turn ? s.subs.main.selection.seq : null;
  const markList = had
    ? s.subs.main.markList.filter((m) => m.turn !== turn)
    : [
        ...s.subs.main.markList,
        { turn, line: seq ?? null, label: labelOf(seq) },
      ].sort((a, b) => a.turn - b.turn);
  const marks = [...new Set(markList.map((m) => m.turn))];
  madeHere.add(markList);
  setSub("main", { marks, markList });
  // the server's answer, or its error when it saved nothing, comes back with this id
  const req = nextReq();
  send({
    type: "marks_set",
    sub: "main",
    session,
    req,
    turns: marks,
    marks: markList.map((m) => ({
      turn: m.turn,
      line: m.line ?? null,
      label: m.label ?? "",
    })),
  });
  const said = `${had ? "bookmark removed" : "bookmarked"}: turn ${turn}`;
  // said when the server has answered with these bookmarks, not as the frame is sent;
  // with no connection the transport holds the frame, and the notice says so
  if (s.connection !== "open") {
    notify(
      `${said} · not saved${s.connection === "refused" ? ": refused" : " yet: disconnected"}`,
    );
    return;
  }
  // each press waits for its own answer (a second `b` ended the first one's wait, and
  // its notice was never said), and for no longer than the wait: the server answers
  // nothing when its write fails, and `b` was silent
  const end = () => {
    off();
    clearTimeout(timer);
  };
  const timer = setTimeout(() => {
    off();
    notify(`${said} · not saved: no answer`);
  }, ANSWER_WAIT_MS);
  const off = useBoard.subscribe((now) => {
    const main = now.subs.main;
    // the server's error for this press: said at once, with its reason
    const failed = now.errors.find((e) => e.req === req);
    if (failed) {
      end();
      notify(`${said} · not saved: ${failed.message}`);
      return;
    }
    // a list made here (this press's, a later one's) is no answer: a `marks` frame's
    // is another array, and so is a new session's
    if (madeHere.has(main.markList)) return;
    if (main.session?.id !== session) end();
    // the answer with this press's id; from a server that sends none back, the
    // answer that holds this press's list
    else if (
      main.marksLoaded &&
      (main.marksReq === req || String(main.marks) === String(marks))
    ) {
      end();
      notify(said);
    }
  });
}

/** The bookmark lists `b` put in the store, not yet the server's. */
const madeHere = new WeakSet<object>();

/** `B`: the first bookmark after the selected turn, wrapping; the panes land on its entry. */
function nextMark(send: (f: ClientFrame) => void): void {
  const { markList, selection } = useBoard.getState().subs.main;
  if (markList.length === 0) {
    const keys = useUi.getState().keys;
    notify(`no bookmarks yet: ${hint("mark", keys)} marks the selected entry`);
    return;
  }
  const cur = selection?.turn ?? 0;
  const m = markList.find((x) => x.turn > cur) ?? markList[0];
  const sel = { turn: m.turn, seq: m.line ?? null, src: "marks" };
  setSub("main", { selection: { ...sel, origin: "here" } });
  send({ type: "select", sub: "main", ...sel });
}

/** The newest turn: the turns slice grows live, the session meta does not. */
function lastTurn(): number {
  const s = useBoard.getState();
  return entries<{ turn?: number }>(s.subs.main.slices.turns ?? null).reduce(
    (m, t) => Math.max(m, t.turn ?? 0),
    Number(s.subs.main.meta.turns ?? 0),
  );
}

/** What a board-level key does. True when it was handled. */
/** The actions that still act while a screen is open: leaving it, and opening another. */
const OVER_A_SCREEN = new Set([
  "back",
  "settings",
  "sessions",
  "export",
  "help",
  "search",
]);

/** Whether a board or pane action is silent now, however it came (a key pressed, the
 * menu bar's or the tray's `#key/…`). A screen covers the panes: they take no key behind
 * it (Ctrl+w closed one, z zoomed, j and k moved, / opened a filter: issue 34); Escape
 * and the keys that open a screen still act, the rest is the screen's own. Home hides
 * the panes too (issue 39): the same keys act, and the one that leaves Home. The open
 * pane menu covers them as well (z and Ctrl+w pressed on the page, the menu bar's Zoom
 * pane, acted on the pane behind it): only Escape and the menu's own key act, and no
 * screen opens under it. */
function covered(
  action: string,
  ui: { screen: Screen | null; home: boolean; menu: boolean },
): boolean {
  if (ui.menu) return action !== "back" && action !== "pane_menu";
  if (OVER_A_SCREEN.has(action)) return false;
  return ui.screen != null || (ui.home && action !== "home");
}

/** What a text field keeps even when a board action is on it. */
const EDITING = new Set(["Ctrl+a", "Ctrl+c", "Ctrl+v", "Ctrl+x", "Ctrl+z"]);

/** Whether a key pressed in a one-line field is the board's all the same: a chord with Ctrl
 * or Alt (Alt+arrow, Ctrl+p, Ctrl+w; not Cmd, not the field's own editing chords) that
 * is a board action. A letter types, and so does a character typed with Option
 * (`keyName` gives the character); a pane's own chord stays the field's. A multi-line
 * editor is never asked: there only Escape is the board's (the notes editor reads its
 * new-entry key itself). */
function actsFromField(e: KeyboardEvent, keys: Changes): boolean {
  if (e.metaKey || !(e.ctrlKey || e.altKey)) return false;
  const name = keyName(e);
  if (!/^(Ctrl|Alt)\+/.test(name) || EDITING.has(name)) return false;
  const action = actionFor(name, keys, null);
  return action != null && defOf(action)?.scope === "board";
}

/** Whether `el` is a button or a link that has the keyboard's focus ring. */
function keyboardFocused(el: HTMLElement | null): boolean {
  const control = el?.closest?.("button, a[href], [role=button]");
  if (!control) return false;
  try {
    return control.matches(":focus-visible");
  } catch {
    return false; // a browser without the selector: the keys stay the board's
  }
}

export function boardKey(
  action: string | null,
  send: (f: ClientFrame) => void = () => {},
  copy: (text: string) => Copied = () => {},
): boolean {
  const ui = useUi.getState();
  const dirs: Record<string, "left" | "right" | "up" | "down"> = {
    focus_left: "left",
    focus_right: "right",
    focus_up: "up",
    focus_down: "down",
  };
  const resize: Record<string, ["right" | "down", number]> = {
    resize_left: ["right", -0.05],
    resize_right: ["right", 0.05],
    resize_up: ["down", -0.05],
    resize_down: ["down", 0.05],
  };
  if (action && action in resize) {
    // additions.md 9.3; zoomed there is nothing to resize. `last` is saved like a drag.
    const here = pathOf(ui.tree, ui.focused);
    if (ui.zoomed == null && here != null) {
      const [axis, delta] = resize[action];
      useUi.setState({
        tree: resizeLeaf(ui.tree, here, axis, delta, (at) =>
          splitMin(at, axis),
        ),
      });
    }
    return true;
  }
  switch (action) {
    case "zoom":
      toggleZoom();
      return true;
    case "pane_menu":
      useUi.setState({ menu: !ui.menu });
      return true;
    case "close_pane":
      closePane();
      return true;
    case "back":
      if (ui.pinPop) useUi.setState({ pinPop: false });
      else if (ui.menu) useUi.setState({ menu: false });
      else if (ui.screen != null) useUi.setState({ screen: null });
      else if (ui.home) useUi.setState({ home: false });
      else if (ui.zoomed != null) useUi.setState({ zoomed: null });
      else {
        // the focused pane's filter, and the open filter box with its pane's filter:
        // a box that lost the keyboard's focus (a click on the pane) stayed open, and
        // only Escape typed in it closed it (issue 34)
        const filters = { ...ui.filters, [ui.focused]: "" };
        if (ui.filterOpen != null) filters[ui.filterOpen] = "";
        useUi.setState({ filters, filterOpen: null });
      }
      return true;
    case "prev_turn":
      moveTurn(-1, send);
      return true;
    case "next_turn":
      moveTurn(1, send);
      return true;
    case "settings":
    case "sessions":
    case "export":
    case "help":
    case "search":
      useUi.setState({
        screen: ui.screen === action ? null : action,
        helpAt: null,
      });
      return true;
    case "replay_pause": {
      // only while a replay is on the board; otherwise space is not the board's
      const r = useBoard.getState().subs.main.replaying;
      if (!r || r.done) return false;
      send({ type: "replay_pause", sub: "main", paused: !r.paused });
      return true;
    }
    case "replay_step":
    case "replay_end": {
      // only while a replay is on the board and not done (owner's note 15)
      const r = useBoard.getState().subs.main.replaying;
      if (!r || r.done) return false;
      send(
        action === "replay_step"
          ? { type: "replay_step", sub: "main" }
          : { type: "replay_seek", sub: "main", to: "end" },
      );
      return true;
    }
    case "mark":
      toggleMark(send);
      return true;
    case "follow_newest":
      followNewest(send);
      return true;
    case "home":
      useUi.setState({ home: !ui.home });
      return true;
    case "copy_board": {
      // phase 9.4d: the board as plain text, for a chat
      const text = boardText(useBoard.getState(), Date.now());
      whenCopied(copy(text), () =>
        notify(`copied board (${text.split("\n").length} lines)`),
      );
      return true;
    }
    case "next_mark":
      nextMark(send);
      return true;
    default:
      if (action && action in dirs) {
        // the focus is kept by id; its neighbours are found by where it is
        const here = pathOf(ui.tree, ui.focused) ?? "";
        if (ui.zoomed != null) {
          // zoomed there is no geometry on screen: the arrows step through the panes in
          // reading order, 1 to n and around (the owner, 2026-12-01); right and down go
          // forward, left and up back; the zoom moves with the focus
          const order = readingOrder(ui.tree);
          const i = Math.max(0, order.indexOf(here));
          const step =
            dirs[action] === "right" || dirs[action] === "down" ? 1 : -1;
          const next = idAt(
            ui.tree,
            order[(i + step + order.length) % order.length],
          );
          if (next != null) useUi.setState({ focused: next, zoomed: next });
          return true;
        }
        const next = idAt(ui.tree, focusFrom(ui.tree, here, dirs[action]));
        if (next != null) useUi.setState({ focused: next });
        return true;
      }
      return false;
  }
}

/** Do what a #fragment asked for (the desktop app's menu bar and tray, PLAN 9.1). */
export function runHashAction(
  action: HashAction,
  send: (f: ClientFrame) => void,
  copy: (text: string) => Copied = () => {},
): void {
  switch (action.kind) {
    case "screen":
      useUi.setState({
        screen: action.screen,
        helpAt: action.section ?? null,
        menu: false,
      });
      return;
    case "key":
      // from the menu bar or the tray it went past what a pressed key is held to: Zoom
      // pane, Catch up and Copy board acted on panes behind a screen or Home (issue 39)
      if (covered(action.id, useUi.getState())) return;
      if (!boardKey(action.id, send, copy))
        paneAction(action.id, useUi.getState().focused);
      return;
    case "layout":
      setLayout(PRESETS[action.preset], action.preset);
      notify(`layout: ${action.preset}`);
      return;
    case "menu":
      useUi.setState({ menu: true, menuStep: action.step, screen: null });
      return;
    case "theme":
    case "density": {
      const values = {
        ...useBoard.getState().settings,
        [action.kind]: action.value,
      };
      applySettings(values);
      useBoard.setState({ settings: values });
      send({ type: "settings_put", values: { [action.kind]: action.value } });
      return;
    }
  }
}

/** Hand an action to the focused pane, named by its leaf's id (or, for follow, to every
 * pane). */
export function paneAction(action: string, focused: string): void {
  if (action === "filter") {
    // only a pane that filters gets the box: in the others it filtered nothing and the
    // pane said "paused · filter active" (timeline, cost, git, the games…)
    const view = leaves(useUi.getState().tree).find((l) => l.id === focused)
      ?.leaf.view;
    const pane = view != null ? PANES[view] : undefined;
    if (pane?.manifest.filter === true) useUi.setState({ filterOpen: focused });
    else if (pane) notify(`${pane.manifest.title} has no filter`);
    return;
  }
  const selector =
    action === "catch_up" ? ".leaf" : `.leaf[data-leaf="${focused}"]`;
  document
    .querySelectorAll(selector)
    .forEach((leaf) => sendPaneKey(leaf, action));
}

export function Shell({
  sizes,
}: {
  sizes?: Parameters<typeof Board>[0]["sizes"];
}) {
  const api = useBoardApi();
  const theme = useUi((s) => s.theme);
  const density = useUi((s) => s.density);
  // the installed user panes (step 8.1): asked for on each connection, and again at each
  // `pane_reload` (`ccvista panes dev` saw a file change, which may be manifest.json:
  // issue 39), registered when the list changed
  const userPanes = useBoard((s) => s.userPanes);
  const online = useBoard((s) => s.connection === "open");
  const paneReloads = useBoard((s) => s.paneReloads);
  useEffect(() => {
    if (online) api.send({ type: "panes" });
  }, [online, api, paneReloads]);
  const registered = useRef("");
  const panesKey = JSON.stringify(userPanes);
  if (registered.current !== panesKey) {
    registered.current = panesKey;
    registerUserPanes(userPanes); // before the leaves render
  }
  const tree = useUi((s) => s.tree);
  const layout = useBoard((s) => s.layout);
  useEffect(() => applyTheme(theme, density), [theme, density]);
  const fontSans = useUi((s) => s.fontSans);
  const fontMono = useUi((s) => s.fontMono);
  useEffect(() => applyFonts(fontSans, fontMono), [fontSans, fontMono]);
  const scale = useUi((s) => s.scale);
  useEffect(() => {
    // the whole board, like a browser's zoom (the webview's own hotkeys need Tauri IPC,
    // which the board does not use)
    document.documentElement.style.zoom = scale === 1 ? "" : String(scale);
  }, [scale]);
  const sessionId = useBoard((s) => s.subs.main.session?.id ?? null);
  const selection = useBoard((s) => s.subs.main.selection);
  useEffect(() => {
    // a turn this session does not have (another client, an old bookmark)
    const last = lastTurn();
    if (selection && last && (selection.turn < 1 || selection.turn > last))
      notify(`turn ${selection.turn} is not in this session`);
  }, [selection]);
  const connection = useBoard((s) => s.connection);
  // "last" is read once per connection, and saved only after it was read: a frame
  // sent before the socket opens is dropped, and saving first would overwrite it
  const [layoutRead, setLayoutRead] = useState(false);
  useEffect(() => {
    if (connection !== "open") return;
    setLayoutRead(false);
    const dev = devPane();
    if (dev)
      useUi.setState({ tree: { view: dev }, focused: "", layoutWait: false });
    else api.send({ type: "layout_get", name: scoped("last") });
    api.send({ type: "settings_get" });
    // the layout read is this connection's answer, not the frame kept from the last
    // save's echo, applied at once (review BRD-13: the focus moved, a change made in
    // another window was lost). What follows the sessions is reset by the transport as
    // the connection opens (connect.ts), before this effect could wipe the hub's first
    // list (owner's note 22)
    useBoard.setState({ layout: null });
  }, [api, connection]);
  const settings = useBoard((s) => s.settings);
  useEffect(() => applySettings(settings), [settings]);
  // a switch to the same session again empties them too: asked again (issue 39)
  const switches = useBoard((s) => s.subs.main.generation);
  useEffect(() => {
    // the session's bookmarks (turns stars them; b and B use them) and notes
    if (sessionId && connection === "open") {
      api.send({ type: "marks_get", sub: "main" });
      api.send({ type: "notes_get", sub: "main" });
    }
  }, [api, sessionId, connection, switches]);
  // system samples only while a pane that shows them is on screen (PLAN 2.2)
  const zoomed = useUi((s) => s.zoomed);
  const windowVisible = useUi((s) => s.windowVisible);
  const home = useUi((s) => s.home);
  const wantSystem =
    windowVisible &&
    !home &&
    leaves(tree).some(
      ({ id, leaf }) =>
        (zoomed == null || zoomed === id) &&
        (PANES[leaf.view]?.manifest.slices.includes("system") ?? false),
    );
  const systemOn = useRef(false); // what the server was told on this connection
  useEffect(() => {
    if (connection !== "open") {
      systemOn.current = false;
      return;
    }
    if (wantSystem === systemOn.current) return;
    systemOn.current = wantSystem;
    api.send({ type: wantSystem ? "system_on" : "system_off", sub: "main" });
  }, [api, connection, wantSystem]);
  useEffect(() => {
    if (layoutRead || layout?.name !== scoped("last")) return;
    setLayoutRead(true);
    const saved = parse(layout.tree);
    // the board draws now: the saved layout, or the default when there is none
    if (saved)
      useUi.setState((ui) => {
        // the pane the user was in keeps the focus while the layout still has that
        // pane, by its id (after a reconnect it jumped to the first); a zoom stays only
        // on the focused pane, never on one that is gone or hidden behind another
        const focused = leaves(saved).some((l) => l.id === ui.focused)
          ? ui.focused
          : leaves(saved)[0].id;
        return {
          tree: saved,
          focused,
          zoomed: ui.zoomed === focused ? ui.zoomed : null,
          // a pane that is not in the answer takes its filter with it
          ...keptFilters(ui, saved),
          layoutWait: false,
        };
      });
    else useUi.setState({ layoutWait: false });
  }, [layout, layoutRead]);
  // no answer (no server yet, a slow one): the default after a while
  const layoutWait = useUi((s) => s.layoutWait);
  useEffect(() => {
    if (!layoutWait) return;
    const t = setTimeout(
      () => useUi.setState({ layoutWait: false }),
      LAYOUT_WAIT_MS,
    );
    return () => clearTimeout(t);
  }, [layoutWait]);
  useEffect(() => {
    // a saved layout picked in the pane menu, now here
    const pending = useUi.getState().pendingLayout;
    if (!layout || pending == null || layout.name !== pending) return;
    useUi.setState({ pendingLayout: null });
    const saved = parse(layout.tree);
    if (saved) {
      setLayout(saved, pending);
      notify(`layout: ${pending}`);
    } else notify(`no layout named ${pending}`);
  }, [layout]);
  useEffect(() => {
    if (!layoutRead || devPane()) return;
    const t = setTimeout(
      () => api.send({ type: "layout_put", name: scoped("last"), tree }),
      500,
    );
    return () => clearTimeout(t);
  }, [tree, api, layoutRead]);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (composing(e)) return; // the input method's key, Escape included
      const target = e.target as HTMLElement | null;
      // text fields and any editable element keep their keys (review B.14)
      // a multi-line editor (a textarea, an editable element: the notes editor) keeps
      // every key but Escape (the owner, 2026-12-23: Option+arrows move the caret by a
      // word there, Ctrl+p, Ctrl+y and Ctrl+w are the person's who types)
      const editor =
        target != null &&
        (target.tagName === "TEXTAREA" ||
          target.closest?.(
            '[contenteditable]:not([contenteditable="false"])',
          ) != null);
      const typing =
        editor ||
        (target != null && ["INPUT", "SELECT"].includes(target.tagName));
      const ui = useUi.getState();
      if (typing) {
        // Escape always leaves: the field lets the keyboard go, then the usual order
        // (the notes editor zoomed, Home's search box, the replay bar's field kept
        // every key, Escape included). Under a screen or the pane menu the field goes
        // with it, unblurred, as before: its edit is dropped
        if (e.key === "Escape") {
          if (ui.screen == null && !ui.menu) target.blur?.();
        } else if (editor || !actsFromField(e, ui.keys)) return;
      }
      // Home covers the panes: the focused one's own keys are not read (in a files pane
      // h is the file's versions, and h did not leave Home there: issue 39)
      const view = ui.home
        ? null
        : (leaves(ui.tree).find((l) => l.id === ui.focused)?.leaf.view ?? null);
      const name = keyName(e);
      // Enter and Space on a button or a link focused with the keyboard are its own
      // (a Home card, a strip tab, "Esc · close"): the board took them and the button
      // did nothing (issue 34). One focused by a click is not: the keys after a click
      // in a pane stay the pane's
      if (name === "Enter" || e.key === " ") {
        // a button left behind an open screen with the focus still on it, however it
        // got it (Tab to Home, Settings from the menu bar, Space: Home opened behind
        // it, seen in the app 2026-12-22; a click may leave the focus on a button
        // too, on Windows and Linux, not checked there): that press is taken and does nothing
        const control = target?.closest?.("button, a[href], [role=button]");
        if (ui.screen != null && control && !control.closest(".screen")) {
          e.preventDefault();
          return;
        }
        if (keyboardFocused(target)) return;
      }
      if (inApp() && (e.metaKey || e.ctrlKey) && !e.altKey) {
        // Cmd+ / Cmd- / Cmd+0: the text size, saved with the settings (the owner,
        // 2026-12-01); a browser tab has its own zoom for this
        const step = { "=": 0.1, "+": 0.1, "-": -0.1, "0": 0 }[e.key];
        if (step != null) {
          const next = step === 0 ? 1 : clampScale(ui.scale + step);
          const values = { ...useBoard.getState().settings, ui_scale: next };
          applySettings(values);
          useBoard.setState({ settings: values });
          api.send({ type: "settings_put", values: { ui_scale: next } });
          notify(`text ${Math.round(next * 100)} %`);
          e.preventDefault();
          return;
        }
      }
      if (name === "End") {
        // behind a screen, Home or the pane menu the pane is not the one in front: End
        // stays the browser's (the screen scrolls to its end; issue 39)
        if (ui.screen != null || ui.home || ui.menu) return;
        // End (fixed): the focused pane catches up (f does every pane)
        document
          .querySelectorAll(`.leaf[data-leaf="${ui.focused}"]`)
          .forEach((leaf) => sendPaneKey(leaf, "catch_up"));
        e.preventDefault();
        return;
      }
      const action =
        name === "Escape" ? "back" : actionFor(name, ui.keys, view);
      // behind a screen or Home the panes take no key (issues 34 and 39)
      if (action != null && covered(action, ui)) return;
      if (boardKey(action, api.send, api.copy)) e.preventDefault();
      else if (action) {
        paneAction(action, ui.focused);
        e.preventDefault();
      }
    };
    // the desktop app's tray and menu bar act by the address's #fragment (PLAN 9.1)
    const onHash = () => {
      if (!window.location.hash) return;
      const action = parseHash(window.location.hash);
      history.replaceState(
        null,
        "",
        window.location.pathname + window.location.search,
      );
      if (action) runHashAction(action, api.send, api.copy);
    };
    onHash();
    window.addEventListener("hashchange", onHash);
    const onVisibility = () =>
      useUi.setState({ windowVisible: document.visibilityState !== "hidden" });
    window.addEventListener("keydown", onKey);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      window.removeEventListener("keydown", onKey);
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener("hashchange", onHash);
    };
  }, [api]);
  // a search hit opened: once its replay's session is on the board, select the turn so
  // every pane lands there (phase 9.3a); its own session frame, not the session the
  // board already showed (review BRD-6)
  const jump = useUi((s) => s.jumpTo);
  // a replay the server refused (changes.md B5): say why once; a search hit waiting for
  // it stops waiting
  const refused = useBoard((s) => s.replayError);
  useEffect(() => {
    if (!refused) return;
    notify(`replay refused: ${refused.message}`);
    useBoard.setState({ replayError: null });
    useUi.setState((u) =>
      u.jumpTo?.session === refused.session ? { jumpTo: null } : {},
    );
  }, [refused]);
  const onBoard = useBoard((s) => s.subs.main.session?.id);
  const replayed = useBoard((s) => s.subs.main.replaying?.session);
  const generation = useBoard((s) => s.subs.main.generation);
  useEffect(() => {
    if (
      !jump ||
      generation <= jump.after ||
      onBoard !== jump.session ||
      replayed !== jump.session
    )
      return;
    setSub("main", {
      selection: { turn: jump.turn, src: "search", origin: "here" },
    });
    api.send({ type: "select", sub: "main", turn: jump.turn, src: "search" });
    useUi.setState({ jumpTo: null });
  }, [jump, onBoard, replayed, generation, api]);
  return (
    <div className="shell">
      <Strip />
      <ReplayBar />
      {layoutWait ? (
        <div className="board" data-testid="board" aria-busy="true" />
      ) : (
        <Board sizes={sizes} />
      )}
      <Screens />
      <PaneMenu />
      <Announcer />
    </div>
  );
}
