// The contract between the Rust side and the board (the architecture review of
// 2026-12-23, change 6): the names and numbers both sides write down, compared here so
// one cannot change without the other. Two ways of reading the Rust side:
//   - its source as text, where the fact is a plain list or constant (as
//     store/unknown.test.ts and panes/builtin.test.ts do);
//   - tests/fixtures/contract.json, where it is not (a serde name, a computed number, a
//     function's answer). The core's test crates/core/tests/contract.rs fails when that
//     file is stale, so it is the Rust code's word.
// The SDK (sdk/pane-sdk) and docs/USER_PANES.md are read as text too: another package
// and a document, neither of which the board imports.
// @ts-expect-error the app has no @types/node (as vite.config.ts)
import { readFileSync, readdirSync } from "node:fs";
// @ts-expect-error the same
import { join } from "node:path";
// @ts-expect-error the same
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { PRESETS } from "./layout/tree";
import { EDITORS, EDITOR_SCHEMES } from "./lib/editor";
import { GLYPH } from "./panes/commands/data";
import { AUTOCOMPACT_SHARE, COMPACTION_SHARE } from "./panes/cost/index";
import { GROUP_ORDER, KINDS as ERROR_KINDS } from "./panes/errors/index";
import { SHOW_RESULTS } from "./panes/web/index";
import { parseHash } from "./shell/hash";
import { VIEW_HELP } from "./shell/PaneMenu";
import { DEFAULTS, FORMATS } from "./shell/Screens";
import { KINDS as SEARCH_KINDS } from "./shell/Search";
import { ON_NEW_SESSION, ON_SESSION_END, WORDS } from "./shell/Strip";
import { SHAPES, applyDelta, fromSnapshot } from "./store/slices";
import { EVENTS_MAX } from "./store/store";
import {
  PROTOCOL_VERSION,
  SLICES,
  type DeltaOp,
  type SliceName,
} from "./store/types";
import { forgetUnknown } from "./store/unknown";
import { PING_EVERY } from "./transport/ws";
import { LIMITS, settingsKey } from "./userPanes/index";

// from this file up to the repository: the file, src, app
const ROOT: string = join(fileURLToPath(import.meta.url), "../../..");
const read = (path: string): string => readFileSync(join(ROOT, path), "utf8");

/** The words in double quotes, in order. */
const quoted = (text: string): string[] =>
  [...text.matchAll(/"([^"\n]*)"/g)].map((m) => m[1]);

/** A Rust `const NAME: [&str; N] = [...]`: its N strings. */
function rustList(path: string, name: string): string[] {
  const m = new RegExp(
    `const ${name}: \\[&str; (\\d+)\\] = \\[([^\\]]*)\\];`,
  ).exec(read(path));
  expect(m, `${name} is a [&str; N] in ${path}`).not.toBeNull();
  const all = quoted(m![2]);
  expect(all.length, `${name} holds as many as it declares`).toBe(
    Number(m![1]),
  );
  expect(all.length).toBeGreaterThan(0);
  return all;
}

/** A Rust `const NAME: &str = "…"`. */
function rustStr(path: string, name: string): string {
  const m = new RegExp(`const ${name}: &str = "([^"]*)";`).exec(read(path));
  expect(m, `${name} is a &str in ${path}`).not.toBeNull();
  return m![1];
}

/** A Rust `const NAME: <number type> = …`: whole numbers, `_` in them, `*` and `<<`. */
function rustNum(path: string, name: string): number {
  const m = new RegExp(`const ${name}: [iu](?:\\d+|size) = ([^;]+);`).exec(
    read(path),
  );
  expect(m, `${name} is a number in ${path}`).not.toBeNull();
  const text = m![1].replace(/_/g, "").trim();
  expect(text, `${name} is whole numbers, * and <<`).toMatch(
    /^\d+(\s*(\*|<<)\s*\d+)*$/,
  );
  const shift = text.split("<<").map((part) =>
    part
      .split("*")
      .map((n) => Number(n.trim()))
      .reduce((a, b) => a * b, 1),
  );
  return shift.slice(1).reduce((a, b) => a * 2 ** b, shift[0]);
}

interface Contract {
  protocol_version: number;
  delta_ops: string[];
  live_states: string[];
  call_statuses: string[];
  finding_kinds: string[];
  finding_levels: string[];
  pane_slices: string[];
  cost_totals_key: string;
  tests_run: {
    fields: string[];
    left_out_when_none: string[];
    ok_when_unknown: unknown;
  };
  settings: {
    defaults: Record<string, unknown>;
    notify: string[];
    follow: string[];
    pane_prefix: string;
  };
  limits: Record<string, number>;
}
const contract = JSON.parse(read("tests/fixtures/contract.json")) as Contract;

/** The board's own source files (no tests, no test helpers): path from the repository
 * and text. */
function boardSources(): [string, string][] {
  const out: [string, string][] = [];
  const walk = (dir: string) => {
    for (const e of readdirSync(join(ROOT, dir), { withFileTypes: true }) as {
      name: string;
      isDirectory(): boolean;
    }[]) {
      const path = `${dir}/${e.name}`;
      if (e.isDirectory()) {
        if (path !== "app/src/test") walk(path);
      } else if (
        /\.tsx?$/.test(e.name) &&
        !/\.test\.tsx?$/.test(e.name) &&
        e.name !== "fake.ts" &&
        e.name !== "test-setup.ts"
      )
        out.push([path, read(path)]);
    }
  };
  walk("app/src");
  expect(out.length).toBeGreaterThan(50);
  return out;
}

const sorted = (list: Iterable<string>) => [...list].sort();

const FRAMES = "crates/core/src/protocol/frames.rs";
const REQUESTS = "crates/core/src/protocol/requests.rs";
const USER_PANES = "docs/USER_PANES.md";
const SDK = "sdk/pane-sdk/src/index.ts";
const HOST = "app/src/userPanes/index.tsx";

let warn: ReturnType<typeof vi.spyOn>;
beforeEach(() => {
  forgetUnknown();
  warn = vi.spyOn(console, "warn").mockImplementation(() => {});
});
afterEach(() => warn.mockRestore());

// ---- the wire: version, frames, slices, deltas, errors, close codes ----

test("the protocol version is the server's", () => {
  const m = /pub const VERSION: u32 = (\d+);/.exec(read(FRAMES));
  expect(m, "VERSION is in frames.rs").not.toBeNull();
  expect(PROTOCOL_VERSION).toBe(Number(m![1]));
  expect(PROTOCOL_VERSION).toBe(contract.protocol_version);
});

test("every frame the board sends is one the server reads", () => {
  const client = rustList(FRAMES, "CLIENT_TYPES");
  // the frames written where they are sent: `send({ type: "…"`. One built elsewhere and
  // handed to `send` is not seen here
  const sent = new Map<string, string>();
  for (const [path, text] of boardSources())
    for (const m of text.matchAll(/\bsend\(\s*\{\s*type: "([a-z_.]+)"/g))
      sent.set(m[1], path);
  expect(sent.size).toBeGreaterThan(25);
  const strangers = [...sent].filter(([type]) => !client.includes(type));
  expect(strangers).toEqual([]);
});

test("the slices are the server's, in its order", () => {
  expect([...SLICES]).toEqual(
    rustList("crates/core/src/state/mod.rs", "SLICES"),
  );
});

test("each slice holds its entries where the board looks for them", () => {
  // the server's own snapshots (tests/fixtures/frames, which a CLI test keeps fresh):
  // the container is there and is the kind SHAPES says, and every entry has its key
  const seen = new Set<string>();
  const withEntries = new Set<string>();
  const dir = "tests/fixtures/frames";
  const files = (readdirSync(join(ROOT, dir)) as string[]).filter((f) =>
    f.endsWith(".json"),
  );
  expect(files.length).toBeGreaterThan(0);
  for (const file of files) {
    const frames = JSON.parse(read(`${dir}/${file}`)) as {
      type: string;
      slice?: string;
      snapshot?: Record<string, unknown> | null;
    }[];
    for (const f of frames) {
      if (f.type !== "state" || f.snapshot == null) continue;
      const name = f.slice as SliceName;
      const shape = SHAPES[name];
      expect(
        shape,
        `${name} (${file}) is a slice the board knows`,
      ).toBeDefined();
      seen.add(name);
      if (shape.kind === "whole") continue;
      const inner = f.snapshot[shape.field];
      const where = `${name}.${shape.field} in ${file}`;
      expect(inner, where).toBeDefined();
      if (shape.kind === "listIn") {
        expect(Array.isArray(inner), `${where} is a list`).toBe(true);
        const list = inner as Record<string, unknown>[];
        const keys = list.map((e, i) => shape.key(e, i));
        expect(keys, `${where}: every entry has its key`).not.toContain(
          "undefined",
        );
        expect(new Set(keys).size, `${where}: no key twice`).toBe(keys.length);
        if (list.length) withEntries.add(name);
      } else {
        expect(
          typeof inner === "object" && !Array.isArray(inner),
          `${where} is a map`,
        ).toBe(true);
        if (shape.kind === "parts")
          // the other fields travel under the totals key, so they are beside the map
          expect(Object.keys(f.snapshot).length).toBeGreaterThan(1);
        if (Object.keys(inner as object).length) withEntries.add(name);
      }
    }
  }
  expect(sorted(seen)).toEqual(sorted(SLICES));
  // the lists no fixture has an entry of: their key field is not checked here
  const lists = SLICES.filter((n) => SHAPES[n].kind === "listIn");
  expect(lists.filter((n) => !withEntries.has(n))).toEqual([]);
});

test("the cost slice's other fields travel under the server's key", () => {
  const shape = SHAPES.cost;
  expect(shape.kind).toBe("parts");
  expect(shape.kind === "parts" && shape.rest).toBe(contract.cost_totals_key);
  expect(contract.cost_totals_key).toBe(
    rustStr("crates/core/src/state/cost.rs", "TOTALS_KEY"),
  );
});

test("the board applies every delta op the server sends", () => {
  expect(contract.delta_ops.length).toBeGreaterThan(0);
  const before = fromSnapshot("calls", { calls: [{ id: "c1" }] });
  for (const op of contract.delta_ops) {
    applyDelta("calls", before, {
      op,
      key: "c1",
      value: { calls: [] },
    } as unknown as DeltaOp);
    expect(warn, `"${op}" is an op the board knows`).not.toHaveBeenCalled();
  }
  // and no other: the store's own list is these three (store/slices.ts)
  expect(sorted(contract.delta_ops)).toEqual(["remove", "set", "upsert"]);
});

test("every error code the board acts on is one the server sends", () => {
  const sent = new Set<string>();
  for (const path of [REQUESTS, "crates/core/src/protocol/hub.rs"])
    for (const m of read(path).matchAll(/\b(?:error|refused)\(\s*"([a-z_]+)"/g))
      sent.add(m[1]);
  expect(sent.size).toBeGreaterThan(5);
  const acted = new Map<string, string>();
  for (const [path, text] of boardSources()) {
    for (const m of text.matchAll(/\bcode === "([a-z_]+)"/g))
      acted.set(m[1], path);
    const list = /const EXPORT_ERRORS = \[([^\]]*)\]/.exec(text);
    for (const code of quoted(list?.[1] ?? "")) acted.set(code, path);
  }
  // no_store (connect, notes), no_archive (apply), and the export screen's three
  expect(acted.size).toBeGreaterThanOrEqual(4);
  expect([...acted].filter(([code]) => !sent.has(code))).toEqual([]);
});

test("the close codes the board tells apart are the server's", () => {
  const server = new Set(
    [...read("crates/serve/src/routes.rs").matchAll(/\bcode: (\d{4}),/g)].map(
      (m) => Number(m[1]),
    ),
  );
  const board = new Set(
    [
      ...read("app/src/transport/ws.ts").matchAll(
        /(?:code === |lost\()(4\d{3})\b/g,
      ),
    ].map((m) => Number(m[1])),
  );
  // refused (a wrong token) and outdated (another protocol version)
  expect(sorted([...board].map(String))).toEqual(["4403", "4426"]);
  for (const code of board)
    expect(server.has(code), `the server closes with ${code}`).toBe(true);
});

test("the board pings well inside the server's silence limit", () => {
  // twice at least before the server drops a silent client
  expect(PING_EVERY * 2).toBeLessThanOrEqual(contract.limits.silence_max_ms);
});

test("the board keeps at least the first page of events the server sends", () => {
  expect(EVENTS_MAX).toBeGreaterThanOrEqual(contract.limits.first_page);
});

// ---- names inside the frames: states, statuses, kinds ----

test("Claude's states are the server's", () => {
  expect(Object.keys(WORDS)).toEqual(contract.live_states);
  const sdk = /export type LiveState =([^;]+);/.exec(read(SDK));
  expect(quoted(sdk?.[1] ?? "")).toEqual(contract.live_states);
  // and docs/USER_PANES.md's sentence about `status`
  const doc = /\*\*`status`\*\* is Claude's state[^]*?\n\n/.exec(
    read(USER_PANES),
  );
  for (const state of contract.live_states)
    expect(doc?.[0], `USER_PANES.md names ${state}`).toContain(`\`${state}\``);
});

test("a call's statuses are the server's", () => {
  expect(Object.keys(GLYPH)).toEqual(contract.call_statuses);
});

test("a finding's levels and kinds are the server's", () => {
  // a call's `risk` is a level, as it is serialized (commands/data.ts)
  const risk = /risk\?: ([^;]+);/.exec(read("app/src/panes/commands/data.ts"));
  expect(quoted(risk?.[1] ?? "")).toEqual(contract.finding_levels);
  // the errors slice names a finding by its kind in small letters, a caution apart
  for (const kind of contract.finding_kinds)
    expect(Object.keys(ERROR_KINDS)).toContain(kind.toLowerCase());
  expect(contract.finding_kinds.length).toBeGreaterThan(0);
});

test("the errors pane has a label for every kind the errors slice makes", () => {
  const rust = read("crates/core/src/state/errors.rs");
  const made = new Set<string>();
  // `=> "kind",` in the two matches, and `self.add(event, "kind", …)`
  for (const m of rust.matchAll(/=> "([a-z-]+)",/g)) made.add(m[1]);
  for (const m of rust.matchAll(/self\.add\(\s*event,\s*"([a-z-]+)"/g))
    made.add(m[1]);
  expect(made.size).toBeGreaterThan(8);
  const labelled = Object.keys(ERROR_KINDS);
  expect([...made].filter((k) => !labelled.includes(k))).toEqual([]);
  // `format` is the board's own (the drift line), no kind of an entry
  expect(labelled.filter((k) => !made.has(k))).toEqual(["format"]);
  expect(sorted(GROUP_ORDER)).toEqual(sorted(labelled));
  // docs/USER_PANES.md lists them for a pane's author
  const doc = /\| `kind` \| (`denied`[^|]*) \|/.exec(read(USER_PANES));
  expect(sorted(doc?.[1].match(/[a-z-]+/g) ?? [])).toEqual(sorted(made));
});

test("a test run has the fields the tests slice sends", () => {
  const run = /export interface Run \{([^}]*)\}/.exec(
    read("app/src/panes/tests/index.tsx"),
  );
  expect(run, "Run is in panes/tests/index.tsx").not.toBeNull();
  const fields = [...run![1].matchAll(/^\s*(\w+)(\??): ([^;]+);/gm)].map(
    (m) => ({ name: m[1], optional: m[2] === "?", type: m[3] }),
  );
  expect(fields.map((f) => f.name)).toEqual(contract.tests_run.fields);
  // nobody knows how the run went: `ok` is null, and a field left out may be absent
  expect(contract.tests_run.ok_when_unknown).toBeNull();
  expect(fields.find((f) => f.name === "ok")?.type).toBe("boolean | null");
  expect(contract.tests_run.left_out_when_none).toEqual(["exit_code"]);
  for (const name of contract.tests_run.left_out_when_none)
    expect(fields.find((f) => f.name === name)?.optional, name).toBe(true);
});

// ---- settings ----

test("the settings the server reads are settings the board has", () => {
  const { defaults, notify, follow } = contract.settings;
  expect(notify.length).toBeGreaterThan(8);
  for (const key of [...notify, ...follow])
    expect(Object.keys(DEFAULTS), key).toContain(key);
  expect([ON_NEW_SESSION, ON_SESSION_END]).toEqual(follow);
  // the watchers' switches are in the settings screen's own list, not in DEFAULTS
  const switches = rustList("crates/core/src/watch/mod.rs", "SWITCH_KEYS");
  const screen = /const WATCHERS: \[string, string\]\[\] = \[([^;]*)\];/.exec(
    read("app/src/shell/Screens.tsx"),
  );
  expect(
    quoted(screen?.[1] ?? "").filter((s) => s.endsWith(".enabled")),
  ).toEqual(switches);
  // a setting unset is the same value on both sides
  const both = Object.keys(defaults).filter((k) => !switches.includes(k));
  expect(both.length).toBeGreaterThan(3);
  for (const key of both) expect(DEFAULTS[key], key).toBe(defaults[key]);
  for (const key of switches) expect(defaults[key], key).toBe(true);
  expect(COMPACTION_SHARE).toBe(defaults["notify.compaction_share"]);
});

// ---- lists both sides offer ----

test("the export formats are the server's", () => {
  expect(FORMATS).toEqual(rustList("crates/core/src/export/mod.rs", "FORMATS"));
});

test("the search kinds are the server's, and all", () => {
  const m = /pub const KINDS: \[\(&str, &str\); (\d+)\] = \[([^;]*)\];/.exec(
    read("crates/core/src/store/search.rs"),
  );
  expect(m, "KINDS is in store/search.rs").not.toBeNull();
  const kinds = quoted(m![2]).filter((_, i) => i % 2 === 0);
  expect(kinds.length).toBe(Number(m![1]));
  expect(sorted(SEARCH_KINDS)).toEqual(sorted(["all", ...kinds]));
});

test("the editors' schemes are ones the server opens", () => {
  const open = rustList(REQUESTS, "OPEN_SCHEMES");
  expect(EDITOR_SCHEMES).toEqual(
    open.filter((s) => s !== "http" && s !== "https"),
  );
  for (const template of Object.values(EDITORS))
    expect(open).toContain(template.split("://")[0]);
});

test("the desktop menu's items are actions the board knows", () => {
  const menu = read("app/src-tauri/src/menu.rs");
  const layouts = rustList("app/src-tauri/src/menu.rs", "LAYOUTS");
  expect(sorted(layouts)).toEqual(sorted(Object.keys(PRESETS)));
  const lists = (name: string) =>
    quoted(new RegExp(`for ${name} in \\[([^\\]]*)\\]`).exec(menu)?.[1] ?? "");
  const hashes = [
    ...[...menu.matchAll(/"(#[a-z_/]+)"\.into\(\)/g)].map((m) => m[1]),
    ...layouts.map((l) => `#layout/${l}`),
    ...lists("theme").map((t) => `#theme/${t}`),
    ...lists("density").map((d) => `#density/${d}`),
  ];
  expect(hashes.length).toBeGreaterThan(20);
  expect(hashes.filter((h) => parseHash(h) === null)).toEqual([]);
});

test("the pane menu describes the built-in panes the core lists", () => {
  expect(sorted(Object.keys(VIEW_HELP))).toEqual(
    sorted(rustList("crates/core/src/panes.rs", "BUILT_IN")),
  );
});

// ---- numbers the panes repeat ----

test("the numbers the panes repeat are the core's", () => {
  expect(AUTOCOMPACT_SHARE).toBe(contract.limits.autocompact_share);
  expect(SHOW_RESULTS).toBe(contract.limits.web_show_results);
  const lines = /const COMMAND_LINES = (\d+);/.exec(
    read("app/src/panes/commands/Full.tsx"),
  );
  expect(Number(lines?.[1])).toBe(contract.limits.command_lines);
});

// ---- user panes: the core, the board's host, the SDK, the document ----

test("a pane's settings: the key and the size are the server's", () => {
  expect(settingsKey("letters")).toBe(
    `${contract.settings.pane_prefix}letters`,
  );
  expect(contract.settings.pane_prefix).toBe(
    rustStr(REQUESTS, "PANE_SETTINGS"),
  );
  expect(LIMITS["settings.set"].bytes).toBe(
    rustNum(REQUESTS, "PANE_SETTINGS_MAX"),
  );
});

test("a pane's queries fit what the server runs", () => {
  // one frame's open queries can all run at once, and one the board no longer counts
  // is one the server has stopped
  expect(LIMITS.query.open).toBeLessThanOrEqual(
    contract.limits.max_pane_queries,
  );
  expect(LIMITS.query.waitMs).toBeGreaterThanOrEqual(
    contract.limits.query_time_ms,
  );
});

test("the slices a pane may list are the ones the board hands out", () => {
  // the board treats two names apart (the event stream, Claude's state) and reads
  // every other from the store's slices
  expect(contract.pane_slices).toEqual([...SLICES, "events", "status"]);
  const host = read(HOST);
  for (const special of ["events", "status"])
    expect(host).toContain(`n === "${special}"`);
  // docs/USER_PANES.md: one heading for each, and which arrive as lists
  const doc = read(USER_PANES);
  const section = doc.slice(doc.indexOf("## The slices and their fields"));
  const headings = [...section.matchAll(/^\*\*`([a-z]+)`\*\*/gm)].map(
    (m) => m[1],
  );
  expect(headings).toEqual(contract.pane_slices);
  const names = (sentence: RegExp) =>
    [...(sentence.exec(section)?.[1] ?? "").matchAll(/`([a-z]+)`/g)].map(
      (m) => m[1],
    );
  const whole = (n: SliceName) =>
    SHAPES[n].kind === "whole" || SHAPES[n].kind === "parts";
  expect(names(/\*\*A list slice\*\*.*beside `entries`:\s*([^.]*)\./)).toEqual(
    SLICES.filter((n) => !whole(n)),
  );
  expect(names(/\*\*The others\*\* arrive as one object:\s*([^.]*)\./)).toEqual(
    SLICES.filter(whole),
  );
});

/** The message types of the bridge, as each side has them. */
function bridge() {
  const sdk = read(SDK);
  const host = read(HOST);
  const doc = read(USER_PANES);
  const section = doc.slice(doc.indexOf("## The bridge"));
  const table = (after: string) => {
    const rows = section.slice(section.indexOf(after)).split("\n\n")[1];
    return [...rows.matchAll(/^\| `([a-z.]+)` \|/gm)].map((m) => m[1]);
  };
  const all = (text: string, re: RegExp) =>
    sorted(new Set([...text.matchAll(re)].map((m) => m[1])));
  return {
    // pane → board
    sdkSends: all(sdk, /\b(?:send|ask)\b[^(\n]*\(\{\s*type: "([a-z.]+)"/g),
    hostTakes: all(
      host.slice(host.indexOf("// pane → board")),
      /case "([a-z.]+)":/g,
    ),
    docFromPage: sorted(table("From the page:")),
    // board → pane
    hostPosts: all(host, /\bpost(?:Ref\.current)?\(\{\s*type: "([a-z.]+)"/g),
    sdkTakes: all(sdk, /case "([a-z.]+)":/g),
    docFromBoard: sorted(table("From the board:")),
  };
}

test("the SDK and the board's pane host know the same messages", () => {
  const b = bridge();
  expect(b.sdkSends.length).toBeGreaterThan(5);
  expect(b.hostPosts.length).toBeGreaterThan(5);
  // `pong` has no case of its own: any message from the frame is a sign of life
  expect(sorted([...b.hostTakes, "pong"])).toEqual(b.sdkSends);
  expect(b.sdkTakes).toEqual(b.hostPosts);
  // and docs/USER_PANES.md ("The bridge") for a pane written without the SDK
  expect(b.docFromPage).toEqual(b.sdkSends);
  expect(b.docFromBoard).toEqual(b.hostPosts);
});

test("the SDK reads the fields the board's pane host sends", () => {
  const sdk = read(SDK);
  const host = read(HOST);
  const between = (text: string, from: string, to: string) => {
    const start = text.indexOf(from);
    expect(start, from).toBeGreaterThanOrEqual(0);
    const end = text.indexOf(to, start + from.length);
    expect(end, to).toBeGreaterThan(start);
    return text.slice(start, end);
  };
  const words = (text: string, re: RegExp) =>
    sorted(new Set([...text.matchAll(re)].map((m) => m[1])));
  // the props: what `propsData` hands over is what the SDK's `Props` declares
  const given = words(
    between(host, "function propsData(", "\n}\n"),
    /^\s+(\w+): p\./gm,
  );
  const declared = words(
    between(sdk, "export interface Props {", "\n}\n"),
    /^ {2}(\w+)\??:/gm,
  );
  expect(given.length).toBeGreaterThan(5);
  expect(declared).toEqual(given);
  // `init`: each field the host posts is one the SDK reads off the message
  const posted = words(
    between(host, 'postRef.current({\n      type: "init",', "});"),
    /^\s+(\w+):/gm,
  ).filter((field) => field !== "type");
  const readOff = words(
    between(sdk, 'case "init":', 'case "props":'),
    /\bm\.(\w+)/g,
  );
  expect(posted.length).toBeGreaterThan(4);
  expect(readOff).toEqual(posted);
  // `reply`: req, value, error, and the limit an error is of
  const reply = /postRef\.current\(\{ type: "reply", ([^}]*) \}\)/.exec(host);
  expect(reply, "the host's reply to a request").not.toBeNull();
  expect(
    words(between(sdk, 'case "reply":', "default:"), /\bm\.(\w+)/g),
  ).toEqual(sorted(reply![1].split(", ")));
});

test("the SDK repeats the board's limits", () => {
  const sdk = read(SDK);
  const num = (name: string) =>
    Number(
      new RegExp(`export const ${name} = ([\\d_]+);`)
        .exec(sdk)?.[1]
        .replace(/_/g, ""),
    );
  expect(num("EVENTS_MAX")).toBe(EVENTS_MAX);
  // a query the SDK has given up on is one the board no longer counts
  expect(num("ASK_MS")).toBe(LIMITS.query.waitMs);
  // the limits a reply can name: every message with a `req` to answer
  const names = quoted(/export type Limit =([^;]+);/.exec(sdk)?.[1] ?? "");
  const answered = Object.keys(LIMITS).filter(
    (k) => !["hello", "select", "found", "errors"].includes(k),
  );
  expect(sorted(names)).toEqual(sorted(answered));
  // the table in the SDK's comment at `Limit`
  const row = (call: string) => {
    const m = new RegExp(`^ \\* \\| \`${call}\`[^|]*\\| ([^|]+) \\|`, "m").exec(
      sdk,
    );
    expect(m, `the SDK's table has a row for ${call}`).not.toBeNull();
    return m![1];
  };
  const n = (text: string, re: RegExp) =>
    Number(re.exec(text)?.[1].replace(/,/g, ""));
  expect(n(row("select"), /^(\d+) a second/)).toBe(LIMITS.select.perSecond);
  expect(n(row("found"), /^(\d+) a second/)).toBe(LIMITS.found.perSecond);
  expect(n(row("copy"), /^(\d+) a second/)).toBe(LIMITS.copy.perSecond);
  expect(n(row("copy"), /([\d,]+) characters/)).toBe(LIMITS.copy.chars);
  expect(n(row("history"), /^(\d+) open at once/)).toBe(LIMITS.history.open);
  expect(n(row("query"), /^(\d+) open at once/)).toBe(LIMITS.query.open);
  expect(n(row("settings.get"), /^(\d+) a second/)).toBe(
    LIMITS["settings.get"].perSecond,
  );
  expect(n(row("settings.set"), /^(\d+) a second/)).toBe(
    LIMITS["settings.set"].perSecond,
  );
  expect(n(row("settings.set"), /(\d+) KB in all/) * 1024).toBe(
    LIMITS["settings.set"].bytes,
  );
  expect(n(sdk, /sends one frame (\d+) errors a second at most/)).toBe(
    LIMITS.errors.perSecond,
  );
});

test("docs/USER_PANES.md says the limits the code has", () => {
  // the document as one line of text, so a sentence may wrap
  const doc = read(USER_PANES).replace(/\s+/g, " ");
  const en = (n: number) => n.toLocaleString("en-US");
  const l = contract.limits;
  const sentences = [
    // the board's (userPanes/index.tsx LIMITS), as its own error texts say them
    `too many history requests at once (${LIMITS.history.open} at most)`,
    `too many queries at once (${LIMITS.query.open} at most)`,
    `too many settings.set in one second (${LIMITS["settings.set"].perSecond} at most)`,
    `a pane's settings hold ${LIMITS["settings.set"].bytes / 1024} KB at most`,
    `not answered for ${LIMITS.query.waitMs / 1000} s no longer counts`,
    `a \`file\` over ${en(LIMITS.select.chars)} characters`,
    `the last ${en(EVENTS_MAX)} at most`,
    // the core's
    `Rows: ${l.query_default_rows} when \`limit\` is left out, ${en(l.query_max_rows)} at most`,
    `stopped after ${l.query_time_ms / 1000} seconds`,
    `may hold ${l.query_max_bytes / 1024 / 1024} MiB together`,
    `a folder of more than ${l.pane_folder_max_bytes / 1024 / 1024} MB`,
    `keep their newest ${en(l.slice_max_entries)} entries`,
    `its first ${en(l.prompt_max)} characters`,
    `on one line (${l.preview_max} characters)`,
    `uncommitted files, ${en(l.git_max_dirty)} at most`,
    `(the newest ${l.questions_risks_max})`,
  ];
  expect(sentences.filter((s) => !doc.includes(s))).toEqual([]);
});
