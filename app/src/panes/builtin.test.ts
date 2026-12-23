// The built-in panes' ids are written twice: the registry here, and the list the core
// refuses a user pane's id by (`BUILT_IN` in crates/core/src/panes.rs, issue 39). This
// reads the Rust source so the two cannot drift.
// @ts-expect-error the app has no @types/node (as vite.config.ts)
import { readFileSync } from "node:fs";
// @ts-expect-error the same
import { join } from "node:path";
// @ts-expect-error the same
import { fileURLToPath } from "node:url";
import { expect, test } from "vitest";

import { PANES } from "./registry";
import "./index";

test("the core's list of built-in pane ids is the registry's", () => {
  // read from the disk: Vite serves `?raw` only for the board's own folders. From this
  // file up to the repository: the file, panes, src, app
  const core: string = readFileSync(
    join(
      fileURLToPath(import.meta.url),
      "../../../../crates/core/src/panes.rs",
    ),
    "utf8",
  );
  const list = /pub const BUILT_IN: \[&str; (\d+)\] = \[([^\]]*)\];/.exec(core);
  expect(list, "BUILT_IN is in crates/core/src/panes.rs").not.toBeNull();
  const ids = [...list![2].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
  expect(ids.length).toBe(Number(list![1]));
  expect([...ids].sort()).toEqual(Object.keys(PANES).sort());
});
