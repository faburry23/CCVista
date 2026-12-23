import { describe, expect, test } from "vitest";

import {
  DEFAULT_KEYS,
  actionFor,
  changesToStore,
  checkedKeys,
  clash,
  current,
  hint,
  isFixedKey,
  keyName,
  migrateKeys,
  type KeyDef,
} from "./keys";

const defs: KeyDef[] = [
  ...DEFAULT_KEYS,
  { id: "pane_a", key: "q", what: "a", scope: "pane", panes: ["files"] },
  { id: "pane_b", key: "q", what: "b", scope: "pane", panes: ["files"] },
  { id: "entries_a", key: "w", what: "c", scope: "entries" },
];

describe("clash rules", () => {
  test("1: the same scope may not share a key", () => {
    expect(clash("catch_up", "z", {})).toMatch(/already zoom/);
    expect(clash("files_view", "t", {})).toMatch(/already files_touched/);
    expect(clash("toggle_done", "t", {})).toBeNull(); // other panes: they never have focus together
  });

  test("2: a board key may not equal a pane or entries key", () => {
    expect(clash("catch_up", "d", {})).toMatch(/would hide/);
    expect(clash("files_touched", "e", {})).toMatch(/would hide/);
    expect(clash("catch_up", "Enter", {})).toMatch(/would hide/);
  });

  test("3: an entries key may not equal a pane key", () => {
    expect(clash("expand", "n", {})).toMatch(/would hide/);
  });

  test("4: two actions both at their defaults may overlap", () => {
    expect(clash("pane_a", "q", {}, defs)).toBeNull();
    expect(clash("pane_b", "q", {}, defs)).toBeNull();
    expect(clash("pane_a", "x", {}, defs)).toBeNull(); // x is commands' and tasks', not files'
    expect(clash("pane_a", "t", {}, defs)).toMatch(/already files_touched/);
  });

  test("5: fixed keys cannot be assigned, fixed actions cannot change", () => {
    for (const key of [
      "Escape",
      "Tab",
      "Home",
      "End",
      "PageUp",
      "PageDown",
      "Ctrl+c",
      "Ctrl+q",
      "Cmd+q",
      "Cmd+w",
      "Alt+ArrowLeft",
      "ArrowUp",
      "Shift+ArrowDown",
    ]) {
      expect(isFixedKey(key)).toBe(true);
      expect(clash("catch_up", key, {})).toMatch(/kept for the board/);
    }
    expect(clash("back", "q", {})).toMatch(/cannot be changed/);
    expect(isFixedKey("z")).toBe(false);
  });

  test("a changed key frees its old one", () => {
    const changes = { zoom: "Z" };
    expect(clash("catch_up", "z", changes)).toBeNull();
    expect(clash("catch_up", "Z", changes)).toMatch(/already zoom/);
  });
});

test("current keys, hints, what is stored", () => {
  expect(current("zoom", {})).toBe("z");
  expect(current("zoom", { zoom: "Z" })).toBe("Z");
  expect(hint("focus_left", {})).toBe("Alt+←");
  expect(
    changesToStore({ zoom: "z", catch_up: "j", back: "q", nope: "x" }),
  ).toEqual({ catch_up: "j" });
});

test("key names from keyboard events and the action they trigger", () => {
  expect(keyName({ key: "z" })).toBe("z");
  expect(keyName({ key: "Y", shiftKey: true })).toBe("Y");
  expect(keyName({ key: "n", ctrlKey: true })).toBe("Ctrl+n");
  expect(keyName({ key: "ArrowLeft", altKey: true })).toBe("Alt+ArrowLeft");
  // a Spanish Mac keyboard types [ as Option+` and ] as Option++: the character, not a chord
  expect(keyName({ key: "[", altKey: true })).toBe("[");
  expect(keyName({ key: "]", altKey: true, shiftKey: true })).toBe("]");
  expect(keyName({ key: "ArrowLeft", altKey: true, ctrlKey: true })).toBe(
    "Ctrl+Alt+ArrowLeft",
  );
  expect(keyName({ key: "[", altKey: true, ctrlKey: true })).toBe("Ctrl+Alt+[");
  expect(keyName({ key: "Enter" })).toBe("Enter");
  // Shift belongs to a letter's chord with Ctrl or Cmd (find_prev, 9.9b), not to a capital
  expect(keyName({ key: "G", ctrlKey: true, shiftKey: true })).toBe(
    "Ctrl+Shift+g",
  );
  expect(keyName({ key: "g", ctrlKey: true })).toBe("Ctrl+g");
  expect(keyName({ key: "+", metaKey: true, shiftKey: true })).toBe("Cmd++");
  expect(actionFor("Ctrl+g", {}, "commands")).toBe("find_next");
  expect(actionFor("Ctrl+Shift+g", {}, "messages")).toBe("find_prev");
  expect(actionFor("Ctrl+g", {}, "notes")).toBeNull();
  expect(actionFor("t", {}, "files")).toBe("files_touched");
  expect(actionFor("t", {}, "commands")).toBeNull();
  expect(actionFor("z", {}, "files")).toBe("zoom");
  expect(actionFor("Enter", {}, null)).toBe("expand");
});

test("a key change saved under the old id follow applies to catch_up (owner's note 25)", () => {
  expect(migrateKeys({ follow: "g", zoom: "x" })).toEqual({
    catch_up: "g",
    zoom: "x",
  });
  // one saved under the new id already wins
  expect(migrateKeys({ follow: "g", catch_up: "h" })).toEqual({
    catch_up: "h",
  });
  expect(migrateKeys({})).toEqual({});
});

test("with every key at its default nothing clashes: 'all to defaults' can leave no two actions on one key", () => {
  // Settings → Keys, "all to defaults": the changes become {}; rule 4 lets two defaults
  // overlap, so there is nothing to refuse there
  for (const d of DEFAULT_KEYS.filter((k) => !k.fixed))
    expect([d.id, clash(d.id, d.key, {})]).toEqual([d.id, null]);
});

test("with CapsLock on a letter is read as typed without it: f still catches up, Shift+f still follows the newest", () => {
  // what a browser sends for the f key with CapsLock on: key "F", no Shift
  const caps = (key: string, more: KeyboardEventInit = {}) =>
    keyName(
      new KeyboardEvent("keydown", { key, modifierCapsLock: true, ...more }),
    );
  expect(caps("F")).toBe("f");
  expect(actionFor(caps("F"), {}, null)).toBe("catch_up");
  expect(caps("F", { shiftKey: true })).toBe("F");
  expect(caps("P", { ctrlKey: true })).toBe("Ctrl+p");
  expect(caps("?")).toBe("?");
  expect(caps("Enter")).toBe("Enter");
  // without CapsLock a capital with no Shift is left as it came
  expect(keyName(new KeyboardEvent("keydown", { key: "F" }))).toBe("F");
});

test("Shift held makes a letter its capital whatever case the key came in; CapsLock alone never does", () => {
  // CapsLock on, the f key: macOS sends "F" with or without Shift; Windows and Linux
  // send "F" without Shift and "f" with it (Shift undoes CapsLock there: stated from
  // how those platforms type, not checked on one)
  const ev = (key: string, caps: boolean, shiftKey: boolean) =>
    keyName(
      new KeyboardEvent("keydown", { key, modifierCapsLock: caps, shiftKey }),
    );
  const rows: [string, string, boolean, boolean, string][] = [
    ["no CapsLock, f", "f", false, false, "f"],
    ["no CapsLock, Shift+f", "F", false, true, "F"],
    ["CapsLock, f (both)", "F", true, false, "f"],
    ["CapsLock, Shift+f, macOS", "F", true, true, "F"],
    ["CapsLock, Shift+f, Windows and Linux", "f", true, true, "F"],
  ];
  for (const [what, key, caps, shift, name] of rows)
    expect([what, ev(key, caps, shift)]).toEqual([what, name]);
  const shifted = ["f", "y", "b", "s"].map((k) =>
    actionFor(ev(k, true, true), {}, null),
  );
  expect(shifted).toEqual([
    "follow_newest",
    "copy_more",
    "next_mark",
    "search",
  ]);
  // a chord keeps its small letter and its Shift; a symbol is left as typed
  expect(
    keyName(
      new KeyboardEvent("keydown", {
        key: "g",
        ctrlKey: true,
        shiftKey: true,
        modifierCapsLock: true,
      }),
    ),
  ).toBe("Ctrl+Shift+g");
  expect(ev("?", true, true)).toBe("?");
  expect(ev("ß", false, true)).toBe("ß");
});

test("key changes that come from the saved settings or a file are checked as an edit is: the one that clashes goes back to its default", () => {
  // they went through `migrateKeys` only: with {zoom: "e"} saved, e was zoom and export
  // had no key at all, with no word anywhere
  const one = checkedKeys({ zoom: "e" });
  expect(one.keys).toEqual({});
  expect(one.lost).toEqual([
    { id: "zoom", key: "e", why: clash("zoom", "e", {}) },
  ]);
  expect(one.lost[0].why).toBe("e is already export (export dialog)");
  expect(actionFor("e", one.keys, null)).toBe("export");
  expect(actionFor("z", one.keys, null)).toBe("zoom");
  // a swap is two changes that clash with nothing, checked against the whole set
  const swap = { zoom: "e", export: "z" };
  expect(checkedKeys(swap)).toEqual({ keys: swap, lost: [] });
  expect(checkedKeys({ zoom: "q" })).toEqual({ keys: { zoom: "q" }, lost: [] });
  expect(checkedKeys({})).toEqual({ keys: {}, lost: [] });
  // two changes on one key: the first loses it, the other keeps it
  expect(checkedKeys({ zoom: "q", export: "q" })).toEqual({
    keys: { export: "q" },
    lost: [
      { id: "zoom", key: "q", why: "q is already export (export dialog)" },
    ],
  });
  // one that falls back to its default can meet another change there: that one goes too
  const both = checkedKeys({ zoom: "Tab", export: "z" });
  expect(both.keys).toEqual({});
  expect(both.lost.map((l) => l.id)).toEqual(["zoom", "export"]);
  // an id this version does not know is kept as it came, and is no clash
  expect(checkedKeys({ later: "e" })).toEqual({
    keys: { later: "e" },
    lost: [],
  });
  // checking what was checked changes nothing
  expect(checkedKeys(one.keys)).toEqual({ keys: {}, lost: [] });
});

test("after a swap either action can go back to its default: the other goes with it", () => {
  // each 'default' was refused for the other (zoom on e, export on z): only a third key
  // or 'all to defaults' got out. What the button does: the change taken out, then checked
  const swap: Record<string, string> = { zoom: "e", export: "z" };
  for (const [id, other] of [
    ["zoom", "export"],
    ["export", "zoom"],
  ]) {
    const next = { ...swap };
    delete next[id];
    const got = checkedKeys(next);
    expect(got.keys).toEqual({});
    expect(got.lost.map((l) => l.id)).toEqual([other]);
  }
});

test("a character typed with AltGr is that character, however the system reports AltGr", () => {
  // Windows reports AltGr as Ctrl+Alt (a Spanish or German layout types `[` so); Linux
  // reports neither. Both say AltGraph
  const windows = (key: string, more: KeyboardEventInit = {}) =>
    new KeyboardEvent("keydown", {
      key,
      ctrlKey: true,
      altKey: true,
      modifierAltGraph: true,
      ...more,
    });
  const linux = (key: string) =>
    new KeyboardEvent("keydown", { key, modifierAltGraph: true });
  // the events are what they are meant to be
  expect(windows("[").getModifierState("AltGraph")).toBe(true);
  expect(linux("[").getModifierState("AltGraph")).toBe(true);
  for (const event of [windows, linux]) {
    expect(keyName(event("["))).toBe("[");
    expect(keyName(event("]"))).toBe("]");
    expect(keyName(event("@"))).toBe("@");
    expect(actionFor(keyName(event("[")), {}, null)).toBe(
      actionFor("[", {}, null),
    );
  }
  expect(actionFor("[", {}, null)).not.toBeNull();
  // CapsLock on as well: still the character
  expect(keyName(windows("{", { modifierCapsLock: true }))).toBe("{");
  // a key that types nothing keeps its chord: Ctrl+Alt+arrows resize a pane
  expect(keyName(windows("ArrowLeft"))).toBe("Ctrl+Alt+ArrowLeft");
  // Ctrl+Alt without AltGraph is a chord, as before
  expect(
    keyName(
      new KeyboardEvent("keydown", { key: "[", ctrlKey: true, altKey: true }),
    ),
  ).toBe("Ctrl+Alt+[");
});
