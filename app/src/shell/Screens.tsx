// The screens over the board (PLAN 3.6): settings (with the keys editor), sessions
// (archived sessions, opened as a replay), export. Escape or the key that opened one
// closes it. They talk to the server through the shell's BoardApi, like the shell.
import {
  Component,
  Suspense,
  lazy,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";

import {
  DEFAULT_KEYS,
  changesToStore,
  checkedKeys,
  clash,
  composing,
  current,
  defOf,
  hint,
  keyName,
  migrateKeys,
  shown,
} from "../lib/keys";
import { useDialogFocus } from "../lib/dialog";
import { localTime, money, parseTs, size } from "../lib/format";
import { notify, whenCopied } from "../lib/notice";
import {
  backToLive,
  replayLabel,
  startReplay,
  startsPaused,
} from "../lib/replay";
import { copyResume } from "../lib/resume";
import type { ThemeChoice } from "../lib/theme";
import { useBoard } from "../store/store";
import { useUi } from "../store/ui";
import { inApp } from "../transport/live";
import { storedToken } from "../transport/ws";
import { useBoardApi } from "./context";
import { EDITORS } from "../lib/editor";
import { ChoiceMenu } from "../lib/OpenMenu";
import { nextReq } from "../lib/req";
import { Search } from "./Search";
import {
  FOLLOW_CHOICES,
  ON_NEW_SESSION,
  ON_SESSION_END,
  RETURN_DEFAULT,
  RETURN_KEY,
  RETURN_ON_KEY,
  follow,
} from "./Strip";
import { DayView, type DayRow } from "./DayView";

/** PLAN section 12: the settings and their defaults. */
export const DEFAULTS: Record<string, unknown> = {
  theme: "system",
  density: "comfortable",
  font_sans: "",
  font_mono: "",
  ui_scale: 1,
  follow_again_seconds: 20,
  [ON_NEW_SESSION]: "ask",
  [ON_SESSION_END]: "ask",
  [RETURN_KEY]: RETURN_DEFAULT,
  [RETURN_ON_KEY]: true,
  "notify.approval": true,
  "notify.question": true,
  "notify.finished": true,
  "notify.danger": true,
  "notify.secret": true,
  "notify.idle_minutes": 0,
  "notify.task": true,
  "notify.budget": true,
  "notify.compaction": true,
  "notify.compaction_share": 0.85,
  outliers: true,
  "budget.day_usd": 0,
  "budget.week_usd": 0,
  "notify.sound": "default",
  "notify.quiet_from": "",
  "notify.quiet_to": "",
  editor_url: "",
  webhook_url: "",
  launch_at_login: false,
  recording: true,
  archive_days: 90,
  archive_max_mb: 2000,
  "debug.keep_days": 7,
  "debug.keep_mb": 50,
  keys: {},
};

/** A setting's value now: what the server holds, else the default. */
export function setting<T>(values: Record<string, unknown>, key: string): T {
  return (key in values ? values[key] : DEFAULTS[key]) as T;
}

/** The board's own settings applied to the page (theme, density, follow, keys). */
export function applySettings(values: Record<string, unknown>): void {
  useUi.setState({
    theme: setting<ThemeChoice>(values, "theme"),
    density: setting<"comfortable" | "compact">(values, "density"),
    fontSans: String(setting(values, "font_sans") ?? ""),
    fontMono: String(setting(values, "font_mono") ?? ""),
    scale: clampScale(Number(setting(values, "ui_scale")) || 1),
    followAgainSeconds: Number(setting(values, "follow_again_seconds")) || 20,
    keys: savedKeys(values).keys,
  });
}

/** The key changes the settings hold, renamed ids moved, and checked: they were used as
 * they came, and two actions could end on one key (zoom saved on e: export had none). */
function savedKeys(values: Record<string, unknown>) {
  return checkedKeys(
    migrateKeys(
      (setting<Record<string, string>>(values, "keys") ?? {}) as Record<
        string,
        string
      >,
    ),
  );
}

/** The id of the words beside a setting's control (its row's heading): the control is
 * named by them, and keeps its key in the settings file as its `name`. */
const lab = (key: string) => `set-${key}`;

function useSave() {
  const api = useBoardApi();
  return (values: Record<string, unknown>) =>
    api.send({ type: "settings_put", values });
}

function KeysEditor() {
  const keys = useUi((s) => s.keys);
  const save = useSave();
  const [waiting, setWaiting] = useState<string | null>(null);
  const [why, setWhy] = useState<string | null>(null);
  // the changes saved (or imported) that clash and are not used, until the next change
  // made here is saved in their place
  const values = useBoard((s) => s.settings);
  const lost = useMemo(() => savedKeys(values).lost, [values]);
  const setKeys = (next: Record<string, string>) => {
    useUi.setState({ keys: next });
    // here as well as on the server: what was saved and clashed is replaced now
    useBoard.setState((s) => ({ settings: { ...s.settings, keys: next } }));
    save({ keys: next });
  };
  useEffect(() => {
    if (!waiting) return;
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") {
        setWaiting(null);
        return;
      }
      if (["Shift", "Control", "Alt", "Meta"].includes(e.key)) return;
      const name = keyName(e);
      const reason = clash(waiting, name, keys);
      if (reason) {
        setWhy(reason);
      } else {
        const next = changesToStore({ ...keys, [waiting]: name });
        useUi.setState({ keys: next });
        useBoard.setState((s) => ({ settings: { ...s.settings, keys: next } }));
        save({ keys: next });
        setWhy(null);
      }
      setWaiting(null);
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [waiting, keys, save]);
  return (
    <div className="keys-editor">
      <h3>
        Keys{" "}
        {Object.keys(keys).length || lost.length ? (
          // no check: with every key at its default nothing clashes (rule 4; keys.test.ts)
          <button
            type="button"
            onClick={() => {
              setWhy(null);
              setKeys({});
            }}
          >
            all to defaults
          </button>
        ) : null}
      </h3>
      {why ? (
        <div className="status-error keys-why" role="alert">
          {why}
        </div>
      ) : null}
      {lost.map((l) => (
        <div key={l.id} className="status-error keys-lost">
          {l.id} is not on {shown(l.key)}, as saved: {l.why}. It keeps its
          default, {shown(defOf(l.id)?.key ?? "")}
        </div>
      ))}
      <table>
        <tbody>
          {DEFAULT_KEYS.map((d) => (
            <tr key={d.id} data-key={d.id}>
              <td>{d.what}</td>
              <td className="dim">{d.scope}</td>
              <td>
                {d.fixed ? (
                  <kbd>{shown(current(d.id, keys))}</kbd>
                ) : (
                  // named with its action: 37 buttons that say "z", "[", "f" and no
                  // more tell a screen reader nothing
                  <button
                    type="button"
                    aria-label={
                      waiting === d.id
                        ? `${d.what}: press a key…`
                        : `${d.what}: ${shown(current(d.id, keys))}, change`
                    }
                    onClick={() => setWaiting(d.id)}
                  >
                    {waiting === d.id
                      ? "press a key…"
                      : shown(current(d.id, keys))}
                  </button>
                )}
                {!d.fixed && d.id in keys ? (
                  <button
                    type="button"
                    className="key-default"
                    aria-label={`${d.what}: default (${shown(d.key)})`}
                    onClick={() => {
                      const rest = { ...keys };
                      delete rest[d.id];
                      // while this one was changed, another action may have taken
                      // its default key (zoom on q, export then on z), and two
                      // would end on one key: that one goes back to its default
                      // too, and is named. Refused, a swap had no way back
                      const { keys: next, lost: also } = checkedKeys(rest);
                      setWhy(
                        also.length
                          ? also
                              .map(
                                (l) =>
                                  `${l.id} is back on its default ${shown(defOf(l.id)?.key ?? "")} too: ${l.why}`,
                              )
                              .join("; ")
                          : null,
                      );
                      setKeys(next);
                    }}
                  >
                    default ({shown(d.key)})
                  </button>
                ) : null}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** The fonts (the owner, 2026-12-01): the bundled one, the system's, or any font installed
 * on the machine by name. The value is a CSS font-family list; "" is the default. */
export const FONTS: Record<"sans" | "mono", Record<string, string>> = {
  sans: {
    "Inter (bundled)": "",
    System: "system-ui, -apple-system, sans-serif",
  },
  mono: {
    "JetBrains Mono (bundled)": "",
    "System (SF Mono, Menlo)": "ui-monospace, Menlo, monospace",
  },
};

function FontPicker({
  kind,
  value,
  onChange,
}: {
  kind: "sans" | "mono";
  value: string;
  onChange(v: string): void;
}) {
  const presets = FONTS[kind];
  const named = Object.entries(presets).find(([, v]) => v === value)?.[0];
  const [custom, setCustom] = useState(named == null);
  const shown = custom ? "custom" : named;
  return (
    <>
      <select
        name={`font_${kind}`}
        aria-labelledby={lab(`font_${kind}`)}
        value={shown}
        onChange={(e) => {
          const v = e.target.value;
          setCustom(v === "custom");
          if (v !== "custom") onChange(presets[v]);
        }}
      >
        {[...Object.keys(presets), "custom"].map((k) => (
          <option key={k}>{k}</option>
        ))}
      </select>
      {shown === "custom" ? (
        <TextField
          name={`font_${kind}_custom`}
          row={`font_${kind}`}
          word="custom font"
          placeholder={
            kind === "sans"
              ? "a font installed here, e.g. Avenir"
              : "e.g. Fira Code"
          }
          value={value}
          onSave={onChange}
        />
      ) : null}
    </>
  );
}

/** The editor for "open in editor" (phase 9.4b): a preset, or a template of your own. */
function EditorPicker({
  value,
  onChange,
}: {
  value: string;
  onChange(v: string): void;
}) {
  const preset =
    value === ""
      ? "off"
      : (Object.entries(EDITORS).find(([, t]) => t === value)?.[0] ?? "custom");
  const [custom, setCustom] = useState(preset === "custom");
  const shown = custom ? "custom" : preset;
  return (
    <>
      <select
        name="editor"
        aria-labelledby={lab("editor_url")}
        value={shown}
        onChange={(e) => {
          const v = e.target.value;
          setCustom(v === "custom");
          if (v === "off") onChange("");
          else if (v !== "custom") onChange(EDITORS[v]);
        }}
      >
        {["off", ...Object.keys(EDITORS), "custom"].map((k) => (
          <option key={k}>{k}</option>
        ))}
      </select>
      {shown === "custom" ? (
        <TextField
          name="editor_url"
          row="editor_url"
          word="custom address"
          placeholder="vscode://file/{path}:{line}"
          value={value}
          onSave={onChange}
        />
      ) : null}
    </>
  );
}

/** A text setting, saved when the field is left (or Enter) and changed, trimmed: as
 * `NumberField`, not a `settings_put` per keystroke (review BRD-29). */
function TextField({
  name,
  row,
  word,
  value,
  placeholder,
  onSave,
}: {
  name: string;
  /** The setting whose row this field is in, and this field's own word after the row's. */
  row: string;
  word: string;
  value: string;
  placeholder: string;
  onSave(v: string): void;
}) {
  return (
    <input
      key={value} // a value changed elsewhere shows
      name={name}
      id={`in-${name}`}
      aria-label={word}
      aria-labelledby={`${lab(row)} in-${name}`}
      placeholder={placeholder}
      defaultValue={value}
      onBlur={(e) => {
        const v = e.target.value.trim();
        if (v !== value) onSave(v);
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter" && !composing(e.nativeEvent))
          e.currentTarget.blur();
      }}
    />
  );
}

/** Whether a setting travels in the settings file (as crates/core store::config::kept). */
export const keptSetting = (k: string) =>
  !k.startsWith("pane:") &&
  !k.startsWith("ack:") &&
  !(k.startsWith("games.") && k.endsWith(".best"));

/** Save `content` as `name`: the app's save dialog, or a download in a browser tab. */
function saveAs(
  api: ReturnType<typeof useBoardApi>,
  name: string,
  content: string,
) {
  if (inApp()) {
    api.send({ type: "shell", action: "save", args: { name, content } });
    notify(`saving ${name}: choose where`);
  } else download(name, content);
}

/** A picked file's text (FileReader: every browser and the test DOM have it). */
function readText(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result ?? ""));
    r.onerror = () => reject(r.error);
    r.readAsText(file);
  });
}

/** Settings and saved layouts as a file (phase 9.5b): Export… builds it from the settings
 * and each layout (layouts_list, then layout_get for each name); Import… reads the file
 * you pick, here in the page, lists what it would change and, after "Import these", sends
 * settings_put and layout_put. */
/** How long Export… waits for the layouts it asked for: one that does not come (an error
 * for its name, a lost connection) left the button on "exporting…" (review BRD-22). */
export const EXPORT_WAIT_MS = 5000;

function ConfigFile() {
  const api = useBoardApi();
  const names = useBoard((s) => s.layouts);
  const layout = useBoard((s) => s.layout);
  const [want, setWant] = useState<string[] | null>(null);
  const got = useRef<Record<string, unknown>>({});
  const asked = useRef(false);
  /** What a picked file would change, waiting for the yes. */
  const [plan, setPlan] = useState<{
    settings: [string, unknown][];
    layouts: [string, unknown][];
  } | null>(null);
  const finish = (trees: Record<string, unknown>) => {
    const values = Object.fromEntries(
      Object.entries(useBoard.getState().settings).filter(([k]) =>
        keptSetting(k),
      ),
    );
    const file = { ccvista: 1, settings: values, layouts: trees };
    saveAs(api, "ccvista-settings.json", JSON.stringify(file, null, 2) + "\n");
    setWant(null);
  };
  useEffect(() => {
    if (!asked.current) return;
    asked.current = false;
    got.current = {};
    if (names.length === 0) finish({});
    else {
      setWant(names);
      for (const name of names) api.send({ type: "layout_get", name });
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [names]);
  useEffect(() => {
    if (!want) return;
    const t = setTimeout(() => {
      const missing = want.filter((n) => !(n in got.current)).length;
      notify(
        `${missing} layout${missing === 1 ? "" : "s"} did not come: exported without`,
      );
      finish(got.current);
    }, EXPORT_WAIT_MS);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [want]);
  useEffect(() => {
    if (!want || !layout || !want.includes(layout.name)) return;
    got.current[layout.name] = layout.tree;
    if (want.every((n) => n in got.current)) finish(got.current);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [layout, want]);
  const pick = async (file: File | undefined) => {
    if (!file) return;
    let data: {
      ccvista?: number;
      ccboard?: number; // the app's name until 2026-12-24: an older export
      settings?: Record<string, unknown>;
      layouts?: Record<string, unknown>;
    };
    try {
      data = JSON.parse(await readText(file));
    } catch {
      notify("that file is not JSON");
      return;
    }
    if ((data?.ccvista ?? data?.ccboard) !== 1) {
      notify('not a CCVista settings file (no "ccvista": 1)');
      return;
    }
    const values = Object.fromEntries(
      Object.entries(data.settings ?? {}).filter(([k]) => keptSetting(k)),
    );
    // only what the file would change is listed and, after the yes, sent (issue 39,
    // the owner 2026-12-22: a file applied at once could set a webhook address or the
    // archive's limits unseen; `ccvista config import` lists and asks, and so does this)
    const now = useBoard.getState().settings;
    const same = (a: unknown, b: unknown) =>
      JSON.stringify(a) === JSON.stringify(b);
    const changed = Object.entries(values).filter(([k, v]) => !same(now[k], v));
    const trees = Object.entries(data.layouts ?? {});
    if (changed.length === 0 && trees.length === 0) {
      notify("nothing to change: these settings are already here");
      return;
    }
    setPlan({ settings: changed, layouts: trees });
  };
  const apply = () => {
    if (!plan) return;
    const values = Object.fromEntries(plan.settings);
    if (plan.settings.length) {
      api.send({ type: "settings_put", values });
      const next = { ...useBoard.getState().settings, ...values };
      applySettings(next);
      useBoard.setState({ settings: next });
    }
    for (const [name, tree] of plan.layouts)
      api.send({ type: "layout_put", name, tree });
    notify(
      `imported ${plan.settings.length} settings and ${plan.layouts.length} layouts`,
    );
    setPlan(null);
  };
  const shown = (v: unknown) =>
    v === undefined ? "(unset)" : JSON.stringify(v);
  return (
    <p>
      Settings and layouts as a file:{" "}
      <button
        type="button"
        disabled={want != null}
        onClick={() => {
          asked.current = true;
          api.send({ type: "layouts_list" });
        }}
      >
        {want ? "exporting…" : "Export…"}
      </button>{" "}
      <label className="file-button">
        Import…{" "}
        <input
          type="file"
          accept="application/json,.json"
          aria-label="import settings"
          onChange={(e) => {
            void pick(e.target.files?.[0]);
            // the same file picked again asks again
            e.target.value = "";
          }}
        />
      </label>
      {plan && (
        <span role="group" aria-label="import these?" className="import-plan">
          <br />
          This file would change:
          {plan.settings.map(([k, v]) => (
            <span key={`s:${k}`}>
              <br />
              <code>{k}</code>: {shown(useBoard.getState().settings[k])} →{" "}
              {shown(v)}
            </span>
          ))}
          {plan.layouts.map(([name]) => (
            <span key={`l:${name}`}>
              <br />
              layout <code>{name}</code>:{" "}
              {names.includes(name) ? "replaced" : "added or replaced"}
            </span>
          ))}
          <br />
          <button type="button" onClick={apply}>
            Import these
          </button>{" "}
          <button type="button" onClick={() => setPlan(null)}>
            Cancel
          </button>
        </span>
      )}
    </p>
  );
}

/** The text size stays between 50 % and 200 %, in whole tenths. */
export function clampScale(x: number): number {
  return Math.round(Math.min(2, Math.max(0.5, x)) * 10) / 10;
}

/** A whole-number setting, saved when the field is left (or Enter) with a whole number
 * of at least `min`; anything else puts the value back (review BRD-20: every keystroke
 * saved, and an emptied field saved 0, "no limit" for the archive). */
function NumberField({
  name,
  value,
  min,
  onSave,
  cents = false,
  disabled = false,
}: {
  name: string;
  value: number;
  min: number;
  onSave(n: number): void;
  /** Money: two decimals allowed (9.10c). */
  cents?: boolean;
  disabled?: boolean;
}) {
  return (
    <input
      key={value} // a value changed elsewhere shows
      type="number"
      name={name}
      aria-labelledby={lab(name)}
      min={min}
      step={cents ? 0.01 : 1}
      disabled={disabled}
      defaultValue={value}
      onBlur={(e) => {
        const text = e.target.value.trim();
        const n = Number(text);
        const whole = cents ? Number.isFinite(n) : Number.isInteger(n);
        if (text !== "" && whole && n >= min) {
          if (n !== value) onSave(n);
        } else e.target.value = String(value);
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter") e.currentTarget.blur();
      }}
    />
  );
}

function Settings() {
  const keys = useUi((s) => s.keys);
  // why this session's archive stopped growing, from the `recorder` frame (review PRO-20)
  const stopped = useBoard((s) => s.subs.main.recording?.stopped);
  const scale = useUi((s) => s.scale);
  const values = useBoard((s) => s.settings);
  const save = useSave();
  const api = useBoardApi();
  // Send a test (owner's note 31): the address typed, saved or not
  const webhookBox = useRef<HTMLInputElement>(null);
  const [webhookRefused, setWebhookRefused] = useState(false);
  const tested = useBoard((s) => s.webhookTest);
  const [testing, setTesting] = useState(false);
  useEffect(() => {
    if (tested) setTesting(false);
  }, [tested]);
  // issue 13: the address with the token, for the owner to copy (the address bar never
  // shows the token: it is taken from it at load)
  const token = storedToken();
  const [addressCopied, setAddressCopied] = useState(false);
  const set = (key: string, value: unknown) => {
    const next = { ...values, [key]: value };
    applySettings(next);
    useBoard.setState({ settings: next });
    save({ [key]: value });
  };
  const choice = (key: string, options: string[]) => (
    <select
      value={String(setting(values, key))}
      onChange={(e) => set(key, e.target.value)}
      name={key}
      aria-labelledby={lab(key)}
    >
      {options.map((o) => (
        <option key={o}>{o}</option>
      ))}
    </select>
  );
  const toggle = (key: string) => (
    <input
      type="checkbox"
      name={key}
      aria-labelledby={lab(key)}
      checked={Boolean(setting(values, key))}
      onChange={(e) => set(key, e.target.checked)}
    />
  );
  const number = (key: string, min = 0) => (
    <NumberField
      name={key}
      value={Number(setting(values, key))}
      min={min}
      onSave={(n) => set(key, n)}
    />
  );
  // phase 9.10c: the budgets, and the spend they are checked against (from the index,
  // so nothing while recording is off)
  const recording = setting(values, "recording") !== false;
  const spent = useBoard((s) => s.spend);
  useEffect(() => {
    api.send({ type: "spend" });
  }, [api]);
  const money = (key: string) => (
    <NumberField
      name={key}
      value={Number(setting(values, key) ?? 0)}
      min={0}
      cents
      disabled={!recording}
      onSave={(n) => set(key, n)}
    />
  );
  // two in one row: the row's words, then this one's own
  const time = (key: string, word: string, row: string) => (
    <input
      type="time"
      name={key}
      id={`in-${key}`}
      aria-label={word}
      aria-labelledby={`${lab(row)} in-${key}`}
      value={String(setting(values, key) ?? "")}
      onChange={(e) => set(key, e.target.value)}
    />
  );
  return (
    <div className="screen-body settings">
      <table>
        <tbody>
          <tr>
            <th id={lab("theme")}>Theme</th>
            <td>{choice("theme", ["system", "dark", "light"])}</td>
          </tr>
          <tr>
            <th id={lab("density")}>Density</th>
            <td>{choice("density", ["comfortable", "compact"])}</td>
          </tr>
          <tr>
            <th id={lab("outliers")}>
              Mark costly turns (⬆ in turns, recap and cost)
            </th>
            <td>{toggle("outliers")}</td>
          </tr>
          <tr>
            <th>Text size</th>
            <td>
              <button
                type="button"
                aria-label="smaller text"
                onClick={() => set("ui_scale", clampScale(scale - 0.1))}
              >
                −
              </button>{" "}
              {Math.round(scale * 100)} %{" "}
              <button
                type="button"
                aria-label="bigger text"
                onClick={() => set("ui_scale", clampScale(scale + 0.1))}
              >
                +
              </button>
              <span className="dim">
                {" "}
                · in the desktop app also Cmd+ and Cmd-, Cmd+0 resets
              </span>
            </td>
          </tr>
          <tr>
            <th id={lab("font_sans")}>Font (text)</th>
            <td>
              <FontPicker
                kind="sans"
                value={String(setting(values, "font_sans") ?? "")}
                onChange={(v) => set("font_sans", v)}
              />
            </td>
          </tr>
          <tr>
            <th id={lab("font_mono")}>Font (code)</th>
            <td>
              <FontPicker
                kind="mono"
                value={String(setting(values, "font_mono") ?? "")}
                onChange={(v) => set("font_mono", v)}
              />
            </td>
          </tr>
          <tr>
            <th id={lab("follow_again_seconds")}>Catch up after (s)</th>
            <td>{number("follow_again_seconds", 1)}</td>
          </tr>
          <tr>
            <th id={lab(RETURN_ON_KEY)}>Come back to the pinned tab</th>
            <td>{toggle(RETURN_ON_KEY)}</td>
          </tr>
          <tr>
            <th id={lab(RETURN_KEY)}>Back to the pinned tab after (s)</th>
            <td>{number(RETURN_KEY, 10)}</td>
          </tr>
          <tr>
            <th id={lab(ON_NEW_SESSION)}>When a new session starts</th>
            <td>{choice(ON_NEW_SESSION, [...FOLLOW_CHOICES])}</td>
          </tr>
          <tr>
            <th id={lab(ON_SESSION_END)}>When the session on the board ends</th>
            <td>{choice(ON_SESSION_END, [...FOLLOW_CHOICES])}</td>
          </tr>
          <tr>
            <th id={lab("notify.approval")}>Notify: needs approval</th>
            <td>{toggle("notify.approval")}</td>
          </tr>
          <tr>
            <th id={lab("notify.question")}>Notify: a question</th>
            <td>{toggle("notify.question")}</td>
          </tr>
          <tr>
            <th id={lab("notify.finished")}>Notify: finished</th>
            <td>{toggle("notify.finished")}</td>
          </tr>
          <tr>
            <th id={lab("notify.danger")}>Notify: a dangerous command</th>
            <td>{toggle("notify.danger")}</td>
          </tr>
          <tr>
            <th id={lab("notify.secret")}>Notify: a secret in the log</th>
            <td>{toggle("notify.secret")}</td>
          </tr>
          <tr>
            <th id={lab("notify.task")}>Notify: a background task ended</th>
            <td>{toggle("notify.task")}</td>
          </tr>
          <tr>
            <th id={lab("notify.budget")}>Notify: a budget passed</th>
            <td>{toggle("notify.budget")}</td>
          </tr>
          <tr>
            <th id={lab("notify.compaction")}>Notify: context nearly full</th>
            <td>{toggle("notify.compaction")}</td>
          </tr>
          <tr>
            <th id={lab("notify.sound")}>Notification sound</th>
            <td>{choice("notify.sound", ["default", "none"])}</td>
          </tr>
          <tr>
            <th id={lab("notify.quiet")}>
              Quiet hours (local; findings still notify)
            </th>
            <td>
              {time("notify.quiet_from", "from", "notify.quiet")} to{" "}
              {time("notify.quiet_to", "to", "notify.quiet")}
            </td>
          </tr>
          <tr>
            <th id={lab("notify.idle_minutes")}>
              Remind me after Claude waited (min, 0: never)
            </th>
            <td>{number("notify.idle_minutes")}</td>
          </tr>
          <tr>
            <th id={lab("budget.day_usd")}>Daily budget (USD, 0: none)</th>
            <td>{money("budget.day_usd")}</td>
          </tr>
          <tr>
            <th id={lab("budget.week_usd")}>Weekly budget (USD, 0: none)</th>
            <td>{money("budget.week_usd")}</td>
          </tr>
          <tr>
            <th></th>
            <td className="dim" aria-label="spend">
              {!recording
                ? "needs Recording on"
                : spent
                  ? `today ≈ $${spent.day.toFixed(2)} · this week ≈ $${spent.week.toFixed(2)}`
                  : "…"}
            </td>
          </tr>
          <tr>
            <th id={lab("editor_url")}>
              Open in editor ({hint("open_editor", keys)})
            </th>
            <td>
              <EditorPicker
                value={String(setting(values, "editor_url") ?? "")}
                onChange={(v) => set("editor_url", v)}
              />
            </td>
          </tr>
          <tr>
            <th id={lab("webhook_url")}>Webhook URL</th>
            <td>
              <input
                ref={webhookBox}
                type="url"
                name="webhook_url"
                aria-labelledby={lab("webhook_url")}
                aria-invalid={webhookRefused ? true : undefined}
                aria-describedby={webhookRefused ? "webhook-why" : undefined}
                placeholder="https://… (empty: none)"
                defaultValue={String(setting(values, "webhook_url") ?? "")}
                onBlur={(e) => {
                  const url = e.target.value.trim();
                  const ok = url === "" || /^https?:\/\//.test(url);
                  // another address stays in the field and is not saved: say so, or
                  // it looks saved (the review of 2026-12-23, F-1)
                  setWebhookRefused(!ok);
                  if (ok) set("webhook_url", url);
                }}
              />
              {webhookRefused ? (
                <>
                  {" "}
                  <span id="webhook-why" className="status-error" role="alert">
                    not saved: a webhook address starts with http:// or https://
                  </span>
                </>
              ) : null}
              <button
                type="button"
                disabled={testing}
                onClick={() => {
                  const url = webhookBox.current?.value.trim() ?? "";
                  if (url === "") return;
                  useBoard.setState({ webhookTest: null });
                  setTesting(true);
                  api.send({ type: "webhook_test", url });
                }}
              >
                Send a test
              </button>
              {(testing || tested) && (
                <span
                  className={tested && !tested.ok ? "test-failed" : "dim"}
                  role="status"
                  aria-label="webhook test"
                >
                  {" "}
                  {tested ? tested.message : "sending…"}
                </span>
              )}
              <span className="dim">
                {" "}
                every notification, posted as JSON: the state only, never the
                session's content
              </span>
            </td>
          </tr>
          <tr>
            <th>This board in a browser</th>
            <td>
              <button
                type="button"
                disabled={token === ""}
                onClick={() => {
                  whenCopied(
                    api.copy(
                      `${window.location.origin}/?token=${encodeURIComponent(token)}&follow=any`,
                    ),
                    () => setAddressCopied(true),
                  );
                }}
              >
                Copy the board's address with its token
              </button>
              {addressCopied && (
                <span className="dim" role="status" aria-label="board address">
                  {" "}
                  copied
                </span>
              )}
              <span className="dim setting-note">
                {" "}
                Anyone with this address can read your sessions: paste it only
                where you trust. It works on this Mac only; for your other
                devices, see ccvista serve --tailscale. The token changes each
                time CCVista starts.
              </span>
            </td>
          </tr>
          <tr>
            <th id={lab("launch_at_login")}>Launch at login (desktop app)</th>
            <td>{toggle("launch_at_login")}</td>
          </tr>
          <tr>
            <th id={lab("recording")}>Recording (archive and index)</th>
            <td>
              {toggle("recording")}
              {stopped && (
                <span className="dim">
                  {" "}
                  stopped for this session: {stopped}
                </span>
              )}
            </td>
          </tr>
          <tr>
            <th id={lab("archive_days")}>Keep the archive (days)</th>
            <td>{number("archive_days")}</td>
          </tr>
          <tr>
            <th id={lab("archive_max_mb")}>Keep the archive (MB)</th>
            <td>{number("archive_max_mb")}</td>
          </tr>
          <tr>
            <th id={lab("debug.keep_days")}>
              Keep debug logs (days; the current run is always kept)
            </th>
            <td>{number("debug.keep_days", 1)}</td>
          </tr>
          <tr>
            <th id={lab("debug.keep_mb")}>Keep debug logs (MB)</th>
            <td>{number("debug.keep_mb", 1)}</td>
          </tr>
        </tbody>
      </table>
      <p className="dim">
        Notifications and launch at login act in the desktop app. The archive
        limits are applied about once an hour while recording is on (0 means no
        limit for that one); a session used in the last 24 hours is never
        removed, and notes and bookmarks always stay. Recording acts at once and
        the tray's Recording item follows it; <code>ccvista serve</code> starts
        with it, unless it was started with <code>--no-record</code>.
      </p>
      <RiskRules values={values} set={set} />
      <WatcherSwitches values={values} set={set} />
      <ConfigFile />
      <KeysEditor />
    </div>
  );
}

/** Settings → Advanced, the risk rules (owner's note 7): the whole set on or off, each
 * built-in rule's level and whether it notifies, and the user's own rules file. */
function RiskRules({
  values,
  set,
}: {
  values: Record<string, unknown>;
  set(key: string, value: unknown): void;
}) {
  const api = useBoardApi();
  const rules = useBoard((s) => s.rules);
  // Edit rules…: the `rules_init` asked, by its id; its own `rules` answer opens the file
  // (changes.md B5: before, any `rules` reply did)
  const [opening, setOpening] = useState<string | null>(null);
  useEffect(() => {
    api.send({ type: "rules" });
  }, [api]);
  useEffect(() => {
    if (!opening || rules?.req !== opening) return;
    setOpening(null);
    api.send({
      type: "shell",
      action: "open_path",
      args: { path: rules.path },
    });
  }, [opening, rules, api]);
  const edit = () => {
    const req = nextReq();
    api.send({ type: "rules_init", req });
    if (inApp()) setOpening(req);
  };
  const on = values["rules.enabled"] !== false;
  return (
    <section className="risk-rules" aria-label="risk rules">
      <h3>Advanced: risk rules</h3>
      <label>
        <input
          type="checkbox"
          name="rules.enabled"
          checked={on}
          onChange={(e) => set("rules.enabled", e.target.checked)}
        />{" "}
        Risk rules (marks dangerous commands; off, none is marked)
      </label>
      {rules ? (
        <table className={on ? undefined : "dim"}>
          <thead>
            <tr>
              <th>rule</th>
              <th>what it catches</th>
              <th id="rules-level">level</th>
              <th id="rules-notify">notify</th>
            </tr>
          </thead>
          <tbody>
            {rules.builtin.map((r) => {
              const level = `rules.${r.name}.level`;
              const notify = `rules.${r.name}.notify`;
              return (
                <tr key={r.name}>
                  <td id={`rule-${r.name}`}>
                    <code>{r.name}</code>
                  </td>
                  <td>{r.reason}</td>
                  <td>
                    <select
                      name={level}
                      aria-labelledby={`rule-${r.name} rules-level`}
                      value={
                        typeof values[level] === "string"
                          ? String(values[level])
                          : ""
                      }
                      onChange={(e) => set(level, e.target.value || null)}
                    >
                      <option value="">
                        default ({r.level ?? "per command"})
                      </option>
                      <option value="off">off</option>
                      <option value="caution">caution</option>
                      <option value="danger">danger</option>
                    </select>
                  </td>
                  <td>
                    <input
                      type="checkbox"
                      name={notify}
                      aria-labelledby={`rule-${r.name} rules-notify`}
                      checked={values[notify] !== false}
                      onChange={(e) => set(notify, e.target.checked)}
                    />
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      ) : (
        <div className="dim">…</div>
      )}
      <div aria-label="your rules">
        Your own rules: <code>rules.toml</code>{" "}
        {rules?.error ? (
          <span className="status-error">{rules.error}</span>
        ) : rules && rules.user.length ? (
          rules.user.map((u) => (
            <span key={u.name}>
              {" "}
              <code>{u.name}</code> ({u.level}
              {u.notify ? "" : ", marked only"})
            </span>
          ))
        ) : (
          <span className="dim">none</span>
        )}{" "}
        <button type="button" onClick={edit}>
          Edit rules…
        </button>
        {!inApp() && rules ? (
          <span className="dim"> open {rules.path} in an editor</span>
        ) : null}
      </div>
    </section>
  );
}

/** The other watchers, each on or off (owner's note 7). */
const WATCHERS: [string, string][] = [
  ["secrets.enabled", "Secrets (marks a secret in the log)"],
  [
    "claims.enabled",
    "Claims (marks a claim of success with nothing to show for it)",
  ],
  ["loops.enabled", "Loops (marks Claude going round in circles)"],
];

/** Settings → Advanced, under the risk rules: the secrets, claims and loops watchers on
 * or off (owner's note 7). */
function WatcherSwitches({
  values,
  set,
}: {
  values: Record<string, unknown>;
  set(key: string, value: unknown): void;
}) {
  return (
    <section aria-label="watchers">
      <h3>Advanced: the other watchers</h3>
      {WATCHERS.map(([k, text]) => (
        <div key={k}>
          <label>
            <input
              type="checkbox"
              name={k}
              checked={values[k] !== false}
              onChange={(e) => set(k, e.target.checked)}
            />{" "}
            {text}
          </label>
        </div>
      ))}
    </section>
  );
}

export interface SessionRow {
  id: string;
  started: string | null;
  last_update: string | null;
  project: string | null;
  title: string | null;
  turns: number;
  cost: number | null;
  size: number;
  /** Kept from the retention, the session or its folder (owner's note 16). */
  kept?: boolean;
  project_kept?: boolean;
}

export const SPEEDS = [1, 2, 10, 60, 0];

/** The sessions screen's request ids: `sessions-<n>` (changes.md B6). */
const mine = () => `sessions-${nextReq()}`;

function Sessions() {
  const api = useBoardApi();
  const rows = useBoard((s) => s.sessions as SessionRow[]);
  const [query, setQuery] = useState("");
  const [speed, setSpeed] = useState(10);
  const [day, setDay] = useState<string | null>(null);
  const days = useBoard((s) => s.days as DayRow[] | null);
  useEffect(() => {
    api.send(
      day
        ? { type: "sessions", query: query || null, day, req: mine() }
        : { type: "sessions", query: query || null, req: mine() },
    );
  }, [api, query, day]);
  useEffect(() => {
    api.send({ type: "days", since: 366 });
  }, [api]);
  const open = (r: SessionRow) =>
    startReplay(r.id, speed, api.send, replayLabel(r.id, r.project, r.started));
  // a running session is followed live (FLW-4c, note 13: it was replayed); every row
  // can still be replayed
  const live = useBoard((s) => s.live);
  const runs = (id: string) => live.some((r) => r.id === id);
  const followRow = (id: string) => {
    follow(id, api.send, "sessions");
    useUi.setState({ screen: null });
  };
  const button = (label: string, act: () => void, name?: string) => (
    <button
      type="button"
      aria-label={name}
      onClick={(e) => {
        e.stopPropagation(); // the row's own click would act too
        act();
      }}
    >
      {label}
    </button>
  );
  // owner's note 16: rows picked (Shift+click a range), a row's menu, and Delete… asked
  // in place; the answers keep the table's filter
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [lastPick, setLastPick] = useState<string | null>(null);
  const [menuOn, setMenuOn] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<string[] | null>(null);
  const [withNotes, setWithNotes] = useState(false);
  const total = useBoard((s) => s.sessionsTotal);
  // the screen's own asks, told from Home's and the pane menu's (changes.md B6)
  const filter = () => ({
    query: query || null,
    ...(day ? { day } : {}),
    req: mine(),
  });
  const pick = (id: string, range: boolean) => {
    const next = new Set(picked);
    const on = !picked.has(id);
    const ids = rows.map((r) => r.id);
    const from = lastPick != null && range ? ids.indexOf(lastPick) : -1;
    const span =
      from < 0
        ? [id]
        : ids.slice(
            Math.min(from, ids.indexOf(id)),
            Math.max(from, ids.indexOf(id)) + 1,
          );
    for (const s of span) {
      if (on) next.add(s);
      else next.delete(s);
    }
    setPicked(next);
    setLastPick(id);
  };
  // the rows a menu acts on: every picked one when the row is picked, else the row
  const targets = (r: SessionRow) =>
    picked.has(r.id) ? rows.filter((x) => picked.has(x.id)) : [r];
  const errors = useBoard((s) => s.errors);
  const answered = useBoard((s) => s.sessionsReq);
  // the delete asked, by its id (changes.md B5): the refusals that carry it are said,
  // and its own `sessions` answer ends the ask
  const [askedDelete, setAskedDelete] = useState<string | null>(null);
  useEffect(() => {
    if (!askedDelete) return;
    const refused = errors.filter((e) => e.req === askedDelete);
    if (refused.length)
      notify(`not deleted: ${refused.map((e) => e.message).join("; ")}`);
    if (refused.length || answered === askedDelete) setAskedDelete(null);
  }, [askedDelete, errors, answered]);
  // the question has the focus while it is asked (on Cancel, so that Enter is safe);
  // answered, the focus goes to the ⋯ of the row it was asked from, or to the table when
  // that row is going or gone
  const askedFrom = useRef<string | null>(null);
  const table = useRef<HTMLTableElement>(null);
  const answerTo = useRef<"row" | "table" | null>(null);
  const cancel = useCallback(() => {
    answerTo.current = "row";
    setDeleting(null);
  }, []);
  useEffect(() => {
    const to = answerTo.current;
    if (deleting || to == null) return;
    answerTo.current = null;
    const more =
      to === "row" && askedFrom.current != null
        ? Array.from(
            table.current?.querySelectorAll<HTMLElement>("tr[data-session]") ??
              [],
          )
            .find((tr) => tr.dataset.session === askedFrom.current)
            ?.querySelector<HTMLElement>('button[aria-label="more"]')
        : null;
    (more ?? table.current)?.focus();
  }, [deleting]);
  const asking = deleting != null;
  useEffect(() => {
    if (!asking) return;
    // Escape closes the question, not the screen under it: read before the board does
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || composing(e)) return;
      e.preventDefault();
      e.stopPropagation();
      cancel();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [asking, cancel]);
  const remove = () => {
    if (!deleting) return;
    const ask = filter();
    setAskedDelete(ask.req);
    api.send({
      type: "sessions_delete",
      ids: deleting,
      notes: withNotes,
      ...ask,
    });
    answerTo.current = "table";
    setDeleting(null);
    setPicked(new Set());
  };
  const menuFor = (r: SessionRow) => {
    const on = targets(r);
    const ids = on.map((x) => x.id);
    const n = on.length > 1 ? ` ${on.length} sessions` : "";
    const allKept = on.every((x) => x.kept);
    const choices = [
      {
        label: `${allKept ? "Unkeep" : "Keep"}${n}`,
        run: () =>
          api.send({
            type: "sessions_keep",
            ids,
            keep: !allKept,
            ...filter(),
          }),
      },
      ...(r.project
        ? [
            {
              label: r.project_kept
                ? "Stop keeping this project's sessions"
                : "Keep this project's sessions",
              run: () =>
                api.send({
                  type: "sessions_keep_project",
                  project: r.project,
                  keep: !r.project_kept,
                  ...filter(),
                }),
            },
          ]
        : []),
      // issue 17: one session with its folder; a running one is resumed already
      ...(on.length === 1 && r.project && !runs(r.id)
        ? [
            {
              label: "Copy resume command",
              run: () => copyResume(r.project ?? "", r.id, api.copy),
            },
          ]
        : []),
      {
        label: `Delete${n}…`,
        run: () => {
          setWithNotes(false);
          askedFrom.current = r.id;
          setDeleting(ids);
        },
      },
    ];
    return (
      <ChoiceMenu
        label="session menu"
        choices={choices}
        onClose={() => setMenuOn(null)}
      />
    );
  };
  return (
    <div className="screen-body sessions">
      <div className="sessions-bar">
        <input
          autoFocus
          aria-label="search sessions"
          placeholder="search: project or title"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />{" "}
        replay at{" "}
        <select
          aria-label="speed"
          value={speed}
          onChange={(e) => setSpeed(Number(e.target.value))}
        >
          {SPEEDS.map((s) => (
            <option key={s} value={s}>
              {s === 0 ? "at once" : `${s}×`}
            </option>
          ))}
        </select>
      </div>
      {days ? <DayView rows={days} picked={day} onPick={setDay} /> : null}
      {deleting ? (
        <div
          className="sessions-confirm"
          role="alertdialog"
          aria-label="delete sessions"
        >
          Delete {deleting.length} session{deleting.length === 1 ? "" : "s"} ·{" "}
          <label>
            <input
              type="checkbox"
              aria-label="their notes and bookmarks too"
              checked={withNotes}
              onChange={(e) => setWithNotes(e.target.checked)}
            />{" "}
            their notes and bookmarks too
          </label>{" "}
          · <button onClick={remove}>Delete</button>{" "}
          <button autoFocus onClick={cancel}>
            Cancel
          </button>
        </div>
      ) : null}
      <table
        ref={table}
        className="sessions-table"
        aria-label="archived sessions"
        tabIndex={-1}
      >
        <thead>
          <tr>
            <th></th>
            <th>date</th>
            <th>project</th>
            <th>title</th>
            <th>turns</th>
            <th>cost</th>
            <th>size</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr
              key={r.id}
              data-session={r.id}
              className={runs(r.id) ? "running" : undefined}
              onClick={() => (runs(r.id) ? followRow(r.id) : open(r))}
              onContextMenu={(e) => {
                e.preventDefault();
                setMenuOn(r.id);
              }}
            >
              <td onClick={(e) => e.stopPropagation()}>
                <input
                  type="checkbox"
                  aria-label={`pick ${r.id}`}
                  checked={picked.has(r.id)}
                  onChange={(e) =>
                    pick(r.id, (e.nativeEvent as MouseEvent).shiftKey)
                  }
                />
              </td>
              <td className="sessions-date">
                {r.started ? localTime(parseTs(r.started) ?? 0) : ""}
              </td>
              <td>{(r.project ?? "").split("/").filter(Boolean).pop()}</td>
              <td>
                {r.kept || r.project_kept ? (
                  <span
                    title={
                      r.kept
                        ? "kept: retention skips it"
                        : "its project is kept: retention skips it"
                    }
                  >
                    🔒{" "}
                  </span>
                ) : null}
                {r.title ?? ""}
              </td>
              <td>{r.turns}</td>
              <td>{money(r.cost)}</td>
              <td>{size(r.size)}</td>
              <td className="sessions-actions">
                {runs(r.id) ? button("Follow", () => followRow(r.id)) : null}
                {button("Replay", () => open(r))}
                {button("⋯", () => setMenuOn(r.id), "more")}
                {menuOn === r.id ? menuFor(r) : null}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {rows.length === 0 ? (
        <div className="dim">No archived sessions match.</div>
      ) : null}
      {total ? (
        <div className="dim sessions-total" aria-label="sizes">
          archive {size(total.archive_bytes) || "0B"} · index{" "}
          {size(total.db_bytes) || "0B"}
        </div>
      ) : null}
    </div>
  );
}

export const FORMATS = ["md", "html", "json", "review"];

/** Hand `content` to the browser as a file download. */
export function download(name: string, content: string): void {
  const url = URL.createObjectURL(
    new Blob([content], { type: "text/plain;charset=utf-8" }),
  );
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** The error codes the server answers an `export` with (crates/core requests.rs). */
const EXPORT_ERRORS = ["no_session", "bad_format", "no_store"];

/** The id of the last `export` asked for; its answer carries it, and only that answer
 * is saved. Not the screen's state: the screen closed and opened again must still know
 * which answer is the last click's (issue 39). */
let exportReq: string | null = null;

function Export() {
  const api = useBoardApi();
  const session = useBoard((s) => s.subs.main.session?.id ?? null);
  const exported = useBoard((s) => s.exported);
  const [format, setFormat] = useState("md");
  const [redact, setRedact] = useState(true);
  const [full, setFull] = useState(false);
  const [asked, setAsked] = useState(false);
  // phase 9.3d: only the selected turn, ticked by default when a turn is selected
  const selected = useBoard((s) => s.subs.main.selection?.turn ?? null);
  const [oneTurn, setOneTurn] = useState(selected != null);
  // an answer that came with no screen open (asked for, then Esc) is not this screen's:
  // it may have been asked for without redaction (issue 39)
  useEffect(() => useBoard.setState({ exported: null }), []);
  useEffect(() => {
    if (!asked || !exported || exported.session !== session) return;
    // an earlier click's answer that comes after a later click (the server renders off
    // its lock) is not the later click's: it may not be redacted (issue 39)
    if (exportReq == null || exported.req !== exportReq) return;
    exportReq = null;
    if (inApp()) {
      // the app's webview does not download: the server opens a save dialog
      api.send({
        type: "shell",
        action: "save",
        args: { name: exported.name, content: exported.content },
      });
      notify(`saving ${exported.name}: choose where`);
    } else download(exported.name, exported.content);
    useBoard.setState({ exported: null });
    setAsked(false);
  }, [api, asked, exported, session]);
  // an error answer or a lost connection ends the wait (it said "exporting…" for good);
  // errors come with no request id: only the export's own codes, after the ask, count
  const errors = useBoard((s) => s.errors);
  const connection = useBoard((s) => s.connection);
  const newestBefore = useRef<(typeof errors)[number] | null>(null);
  useEffect(() => {
    if (!asked) return;
    if (connection !== "open") {
      setAsked(false);
      return;
    }
    const failed = errors
      .slice(errors.indexOf(newestBefore.current!) + 1)
      .find((e) => EXPORT_ERRORS.includes(e.code));
    if (failed) {
      setAsked(false);
      notify(`export failed: ${failed.message}`);
    }
  }, [asked, errors, connection]);
  if (!session)
    return <div className="screen-body dim">No session to export.</div>;
  return (
    <div className="screen-body export">
      <table>
        <tbody>
          <tr>
            <th>Format</th>
            <td>
              <select
                aria-label="format"
                value={format}
                onChange={(e) => setFormat(e.target.value)}
              >
                {FORMATS.map((f) => (
                  <option key={f}>{f}</option>
                ))}
              </select>
            </td>
          </tr>
          <tr>
            <th>Redact secrets</th>
            <td>
              <input
                type="checkbox"
                aria-label="redact"
                checked={redact}
                onChange={(e) => setRedact(e.target.checked)}
              />
            </td>
          </tr>
          {selected != null ? (
            <tr>
              <th>Only turn {selected}</th>
              <td>
                <input
                  type="checkbox"
                  aria-label="only this turn"
                  checked={oneTurn}
                  onChange={(e) => setOneTurn(e.target.checked)}
                />
              </td>
            </tr>
          ) : null}
          <tr>
            <th>Full outputs</th>
            <td>
              <input
                type="checkbox"
                aria-label="full"
                checked={full}
                onChange={(e) => setFull(e.target.checked)}
              />
            </td>
          </tr>
        </tbody>
      </table>
      {!redact ? (
        <p className="status-input">
          Without redaction the file may hold secrets from command output.
        </p>
      ) : null}
      <button
        type="button"
        onClick={() => {
          const known = useBoard.getState().errors;
          newestBefore.current = known[known.length - 1] ?? null;
          // only an answer that comes after this click is saved (issue 39)
          useBoard.setState({ exported: null });
          setAsked(true);
          const req = `export-${nextReq()}`;
          exportReq = req;
          api.send(
            oneTurn && selected != null
              ? {
                  type: "export",
                  session,
                  format,
                  redact,
                  full,
                  turn: selected,
                  req,
                }
              : { type: "export", session, format, redact, full, req },
          );
        }}
      >
        {asked ? "exporting…" : "Export"}
      </button>
    </div>
  );
}

const TITLES = {
  settings: "Settings",
  sessions: "Sessions",
  export: "Export",
  help: "Help",
  search: "Search",
};

/** The help screen and its pages, a file of its own loaded when first opened (owner's
 * note 1): the main file is smaller by about 45 kB. */
const Help = lazy(() => import("./Help").then((m) => ({ default: m.Help })));

/** A help file that did not load says so, instead of taking the board down with it. */
class HelpBoundary extends Component<
  { children: ReactNode },
  { failed: boolean }
> {
  state = { failed: false };
  static getDerivedStateFromError() {
    return { failed: true };
  }
  render() {
    return this.state.failed ? (
      <div className="screen-body dim">
        The help could not be loaded: reload the board.
      </div>
    ) : (
      this.props.children
    );
  }
}

/** The open screen, over the board. */
export function Screens() {
  const screen = useUi((s) => s.screen);
  const body = useMemo(
    () =>
      screen === "settings" ? (
        <Settings />
      ) : screen === "sessions" ? (
        <Sessions />
      ) : screen === "export" ? (
        <Export />
      ) : screen === "help" ? (
        <HelpBoundary>
          <Suspense
            fallback={<div className="screen-body dim">loading help…</div>}
          >
            <Help />
          </Suspense>
        </HelpBoundary>
      ) : screen === "search" ? (
        <Search />
      ) : null,
    [screen],
  );
  // the focus goes in as a screen opens (on the screen itself when no field of it took
  // it: a field would keep the letters that open and close screens), Tab stays in, and
  // the focus goes back where it was as the screen closes
  const box = useRef<HTMLDivElement>(null);
  useDialogFocus(box, screen != null, screen);
  if (!screen) return null;
  return (
    <div
      ref={box}
      className="screen"
      role="dialog"
      aria-modal="true"
      aria-label={TITLES[screen]}
      tabIndex={-1}
    >
      <header className="screen-title">
        <strong>{TITLES[screen]}</strong>
        <button
          type="button"
          className="screen-close"
          onClick={() => useUi.setState({ screen: null })}
        >
          Esc · close
        </button>
      </header>
      {body}
    </div>
  );
}

/** "replaying <id> at 10× · back to live" while a replay is on the board. */
export function ReplayBar() {
  const api = useBoardApi();
  const replaying = useBoard((s) => s.subs.main.replaying);
  const shown = useBoard((s) => s.subs.main.session);
  const keys = useUi((s) => s.keys);
  const [goTo, setGoTo] = useState("");
  if (!replaying) return null;
  const { session, speed, paused, done } = replaying;
  const turn = replaying.turn ?? 0;
  const total = replaying.turns_total;
  const send = api.send;
  // owner's note 15: a replay only goes forward; ⏮ starts it again
  const seek = (): boolean => {
    const n = Number.parseInt(goTo, 10);
    if (!Number.isFinite(n)) return false;
    if (n <= turn) {
      notify("replay only goes forward · ⏮ restarts");
      return false;
    }
    send({ type: "replay_seek", sub: "main", to: { turn: n } });
    setGoTo("");
    return true;
  };
  return (
    <div className="replay-bar">
      {done ? "replay done" : paused ? "⏸ replay paused" : "▶ replay"}{" "}
      {session.slice(0, 8)} at {speed === 0 ? "full speed" : `${speed}×`} ·
      read-only
      {done
        ? ""
        : ` · ${hint("replay_pause", keys)} ${paused ? "resumes" : "pauses"}`}{" "}
      <span className="replay-controls">
        <button
          type="button"
          aria-label="start again"
          title="start again"
          onClick={() =>
            send({
              type: "replay",
              sub: "main",
              session,
              speed,
              // at full speed it would be done at once again (issue 2)
              ...(startsPaused(speed) ? { paused: true } : {}),
            })
          }
        >
          ⏮
        </button>
        <button
          type="button"
          aria-label={paused ? "resume" : "pause"}
          title={`${paused ? "resume" : "pause"} (${hint("replay_pause", keys)})`}
          disabled={done}
          onClick={() =>
            send({ type: "replay_pause", sub: "main", paused: !paused })
          }
        >
          {paused ? "▶" : "⏸"}
        </button>
        <button
          type="button"
          aria-label="next turn"
          title={`next turn (${hint("replay_step", keys)})`}
          disabled={done}
          onClick={() => send({ type: "replay_step", sub: "main" })}
        >
          ⏭
        </button>
        <button
          type="button"
          aria-label="to the end"
          title={`to the end (${hint("replay_end", keys)})`}
          disabled={done}
          onClick={() => send({ type: "replay_seek", sub: "main", to: "end" })}
        >
          ⏩
        </button>{" "}
        <select
          aria-label="replay speed"
          value={speed}
          onChange={(e) =>
            send({
              type: "replay_speed",
              sub: "main",
              speed: Number(e.target.value),
            })
          }
        >
          {SPEEDS.map((s) => (
            <option key={s} value={s}>
              {s === 0 ? "full speed" : `${s}×`}
            </option>
          ))}
        </select>{" "}
        turn {turn}
        {total != null ? ` of ${total}` : ""} · go to{" "}
        <input
          type="number"
          min={1}
          aria-label="go to turn"
          className="replay-turn"
          value={goTo}
          onChange={(e) => setGoTo(e.target.value)}
          onKeyDown={(e) => {
            // gone there, the keyboard is the board's again: the field kept it, and
            // space typed a blank in place of pausing
            if (e.key === "Enter" && seek()) e.currentTarget.blur();
          }}
        />
      </span>{" "}
      {/* issue 17: the replayed session's own folder, once its `session` frame is in */}
      {shown?.id === session && shown.cwd ? (
        <button
          type="button"
          aria-label="copy resume command"
          title="copy the command that resumes this session in a Terminal"
          onClick={() => copyResume(shown.cwd ?? "", session, api.copy)}
        >
          ⧉ resume
        </button>
      ) : null}{" "}
      <button type="button" onClick={() => backToLive(api.send)}>
        back to live
      </button>
    </div>
  );
}
