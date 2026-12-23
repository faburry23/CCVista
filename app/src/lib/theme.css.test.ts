// The look's rules that are numbers, read from the style sheets as text (no test here
// draws a page): the tokens are the ones theme.ts lists, and the pairs named below reach
// WCAG's thresholds (4.5:1 for text, 3:1 for the edge of a control and a focus ring).
// @ts-expect-error the app has no @types/node (as vite.config.ts)
import { readFileSync } from "node:fs";
// @ts-expect-error the same
import { join } from "node:path";
// @ts-expect-error the same
import { fileURLToPath } from "node:url";
import { expect, test } from "vitest";

import { SURFACES, TOKENS, contrast } from "./theme";

const read = (path: string): string =>
  readFileSync(join(fileURLToPath(import.meta.url), "..", path), "utf8");
const themeCss = read("theme.css");
const shellCss = read("../shell/shell.css");

/** The declarations of every rule whose selector list is exactly `selector`, later ones
 * winning (comments and line breaks in the selector ignored). */
function rule(css: string, selector: string): Record<string, string> {
  const flat = (s: string) => s.replace(/\s+/g, " ").trim();
  const out: Record<string, string> = {};
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, "");
  for (const m of plain.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    if (flat(m[1]) !== flat(selector)) continue;
    for (const d of m[2].matchAll(/([\w-]+)\s*:\s*([^;]+);/g))
      out[d[1]] = flat(d[2]);
  }
  return out;
}

/** Every selector of the rules that declare `property: value`. */
function selectorsWith(css: string, property: string, value: string): string[] {
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const out: string[] = [];
  for (const m of plain.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    if (!new RegExp(`(^|[;\\s])${property}\\s*:\\s*${value}\\s*;`).test(m[2]))
      continue;
    out.push(...m[1].split(",").map((s) => s.replace(/\s+/g, " ").trim()));
  }
  return out;
}

const THEMES = {
  dark: {
    root: ":root",
    selected: ':root:not([data-theme="light"]) .selected',
  },
  light: {
    root: ':root[data-theme="light"]',
    selected: ':root[data-theme="light"] .selected',
  },
} as const;

/** A theme's tokens as the style sheet has them: light's over dark's, `var()` followed. */
function tokens(
  theme: "dark" | "light",
  scope?: string,
): Record<string, string> {
  const all = {
    ...rule(themeCss, THEMES.dark.root),
    ...(theme === "light" ? rule(themeCss, THEMES.light.root) : {}),
    ...(scope ? rule(themeCss, scope) : {}),
  };
  const follow = (v: string): string => {
    const m = /^var\((--[\w-]+)\)$/.exec(v);
    return m ? follow(all[m[1]]) : v;
  };
  return Object.fromEntries(
    Object.entries(all)
      .filter(([k]) => k.startsWith("--"))
      .map(([k, v]) => [k, follow(v)]),
  );
}

test("the style sheet's colours are the ones theme.ts lists", () => {
  for (const theme of ["dark", "light"] as const) {
    const css = tokens(theme);
    for (const [name, value] of Object.entries(TOKENS[theme]))
      expect(css[name]?.toUpperCase(), `${theme} ${name}`).toBe(value);
  }
});

test("coloured text on a selected row reaches 4.5:1 in both themes", () => {
  // the colours a selected entry can hold: its text, the dim text, a status, a count of
  // added or removed lines, a command's kind, a link, a priority
  const TEXT_ON_SELECTED = [
    "--fg",
    "--fg-muted",
    "--state-working",
    "--state-yours",
    "--state-approval",
    "--state-input",
    "--find-danger",
    "--find-caution",
    "--find-secret",
    "--accent",
  ];
  const below: string[] = [];
  for (const theme of ["dark", "light"] as const) {
    const on = tokens(theme, THEMES[theme].selected);
    for (const text of TEXT_ON_SELECTED) {
      const ratio = contrast(on[text], on["--selected"]);
      if (ratio < 4.5) below.push(`${theme} ${text} ${ratio.toFixed(2)}`);
    }
  }
  expect(below).toEqual([]);
});

test("a diff line's text and gutter reach 4.5:1 on the added and removed backgrounds", () => {
  const below: string[] = [];
  for (const theme of ["dark", "light"] as const) {
    const t = tokens(theme);
    for (const bg of ["--diff-add", "--diff-del"])
      for (const text of ["--fg", "--fg-muted"])
        if (contrast(t[text], t[bg]) < 4.5)
          below.push(`${theme} ${text} ${bg}`);
  }
  expect(below).toEqual([]);
});

test("the hint in an empty field is the dim text colour, not the browser's grey", () => {
  const fields = selectorsWith(shellCss, "color", "var\\(--fg-dim\\)").filter(
    (s) => s.endsWith("::placeholder"),
  );
  expect(fields.sort()).toEqual([
    ".filter-box::placeholder",
    ".menu-filter::placeholder",
    ".page-bar input::placeholder",
    ".screen input::placeholder",
  ]);
  // every field above is filled with --panel-2
  for (const theme of ["dark", "light"] as const) {
    const t = tokens(theme);
    expect(contrast(t["--fg-dim"], t["--panel-2"])).toBeGreaterThanOrEqual(4.5);
  }
});

test("the edge of a field reaches 3:1 on every surface in both themes", () => {
  const fields = selectorsWith(
    shellCss,
    "border-color",
    "var\\(--border-control\\)",
  );
  expect(fields.sort()).toEqual([
    ".menu-filter",
    ".notes-editor",
    ".page-bar input",
    ".pane-zoom-pick",
    ".plot-full select",
    ".screen input",
    ".screen select",
  ]);
  const below: string[] = [];
  for (const theme of ["dark", "light"] as const) {
    const t = tokens(theme);
    for (const surface of SURFACES) {
      const ratio = contrast(t["--border-control"], t[surface]);
      if (ratio < 3) below.push(`${theme} ${surface} ${ratio.toFixed(2)}`);
    }
  }
  expect(below).toEqual([]);
});

test("keyboard focus is a 2 px accent ring, 3:1 on every surface and on a selected row", () => {
  expect(rule(themeCss, ":focus-visible").outline).toBe(
    "2px solid var(--accent)",
  );
  // the only rules that take the outline away draw the focus another way: the open
  // menu's selected item has the outline, a game draws an inset ring. A screen and the
  // pane menu take the focus themselves as they open, for a screen reader to follow
  // (lib/dialog.ts), and so does the sessions table once its delete question is answered:
  // they are no control, and a ring around the whole of one says nothing
  expect(selectorsWith(shellCss, "outline", "none").sort()).toEqual([
    ".game",
    ".menu:focus",
    ".open-menu:focus",
    ".screen:focus",
    ".sessions-table:focus",
  ]);
  // as wide as the ring it stands in for
  expect(rule(shellCss, ".game:focus-visible")["box-shadow"]).toBe(
    "inset 0 0 0 2px var(--accent)",
  );
  // the open menu is on the screen only while it has the focus (a blur closes it), and
  // says so with its accent edge and its selected item's outline
  expect(rule(shellCss, ".open-menu").border).toBe("1px solid var(--accent)");
  expect(rule(shellCss, ".menu-items li.selected").outline).toBe(
    "1px solid var(--accent)",
  );
  const below: string[] = [];
  for (const theme of ["dark", "light"] as const) {
    const t = tokens(theme);
    for (const surface of [...SURFACES, "--selected"]) {
      const ratio = contrast(t["--accent"], t[surface]);
      if (ratio < 3) below.push(`${theme} ${surface} ${ratio.toFixed(2)}`);
    }
  }
  expect(below).toEqual([]);
});

test("a disabled control in a screen is dimmer than a live one and still readable", () => {
  const dimmed = rule(
    shellCss,
    `.screen button:disabled, .screen select:disabled, .screen input:disabled,
     .pane-tools button:disabled`,
  );
  expect(dimmed.color).toBe("var(--fg-dim)");
  for (const theme of ["dark", "light"] as const) {
    const t = tokens(theme);
    const live = contrast(t["--fg"], t["--panel-2"]);
    const off = contrast(t["--fg-dim"], t["--panel-2"]);
    expect(off).toBeGreaterThanOrEqual(4.5);
    // far enough apart to tell: the live text has at least twice the contrast
    expect(live / off).toBeGreaterThanOrEqual(2);
  }
});

test("the small buttons take clicks on at least 24 by 24 px without growing", () => {
  const SMALL = [
    ".pane-tools button",
    ".find-step",
    ".page-bar button",
    ".screen-close",
    ".replay-controls button",
  ];
  const area = rule(shellCss, SMALL.map((s) => `${s}::after`).join(", "));
  expect(area).toMatchObject({
    content: '""',
    position: "absolute",
    width: "max(100%, 24px)",
    height: "max(100%, 24px)",
  });
  // the area is placed against the button itself
  expect(rule(shellCss, SMALL.join(", ")).position).toBe("relative");
});

test("the click area of a button above a list stops at the row's own margin, not in the list's first row", () => {
  // arithmetic on the rules, nothing laid out: the area is placed against the button's
  // padding box, so it passes the border box by its inset less the border
  const px = (v: string | undefined) =>
    Number(/^(-?[\d.]+)px/.exec(v ?? "")?.[1]);
  const own = rule(shellCss, ".pane-tools button::after");
  const border = px(rule(shellCss, ".pane-tools button").border);
  const margin = px(rule(shellCss, ".pane-tools")["margin-bottom"]);
  expect([border, margin]).toEqual([1, 2]);
  // anchored at the bottom whatever the button's height: the 24 px grow upwards (a
  // full pane's scrolling box cuts what is above a row that comes first in it)
  expect(own.top).toBe("auto");
  expect(own.transform).toBe("translateX(-50%)");
  const below = -px(own.bottom) - border;
  expect(below).toBeGreaterThanOrEqual(0);
  expect(below).toBeLessThanOrEqual(margin);
  // the rule comes after the shared one, which it changes
  expect(shellCss.indexOf("\n.pane-tools button::after {")).toBeGreaterThan(
    shellCss.indexOf("\n.replay-controls button::after {"),
  );
});

test("the dim text colour is 4.5:1 on a page, a panel and a field, not on a selected row, where no rule puts it", () => {
  for (const theme of ["dark", "light"] as const) {
    const t = tokens(theme, THEMES[theme].selected);
    for (const surface of SURFACES)
      expect(
        contrast(t["--fg-dim"], t[surface]),
        `${theme} ${surface}`,
      ).toBeGreaterThanOrEqual(4.5);
    // 3.47 (dark) and 4.13 (light): too little for text
    expect(contrast(t["--fg-dim"], t["--selected"])).toBeLessThan(4.5);
  }
  // so every rule that uses it is listed here, and none of them is in a selected row: a
  // title row's "…", a field's hint, a disabled control. A new one is checked by hand
  expect(selectorsWith(shellCss, "color", "var\\(--fg-dim\\)").sort()).toEqual([
    ".filter-box::placeholder",
    ".menu-filter::placeholder",
    ".page-bar input::placeholder",
    ".pane-counters .more",
    ".pane-tools button:disabled",
    ".screen button:disabled",
    ".screen input::placeholder",
    ".screen input:disabled",
    ".screen select:disabled",
  ]);
});

test("columns of figures and live counters use tabular figures", () => {
  const tabular = selectorsWith(
    themeCss,
    "font-variant-numeric",
    "tabular-nums",
  );
  // every table's cells (sessions, search, history, cost, approvals, keys), the
  // timeline's turn and duration columns, a turn's line, and the numbers that tick
  for (const s of [
    "td",
    "th",
    ".tl-n",
    ".tl-d",
    ".turn-line",
    ".find-count",
    ".pane-counters",
    ".sys-row",
    ".plot-now",
  ])
    expect(tabular, s).toContain(s);
});

test("every var() in the two style sheets names a token the themes define", () => {
  const plain = (themeCss + shellCss).replace(/\/\*[\s\S]*?\*\//g, "");
  const used = new Set(
    [...plain.matchAll(/var\(\s*(--[\w-]+)/g)].map((m) => m[1]),
  );
  for (const theme of ["dark", "light"] as const) {
    const defined = tokens(theme);
    expect(
      [...used].filter((name) => !(name in defined)).sort(),
      theme,
    ).toEqual([]);
  }
});

test("the delete confirmation's edge is the danger colour", () => {
  expect(rule(shellCss, ".sessions-confirm").border).toBe(
    "1px solid var(--find-danger)",
  );
});
