import type { PaneManifest } from "../types";

export const manifest: PaneManifest = {
  id: "commands",
  title: "Commands",
  kind: "passive",
  slices: ["calls", "status", "events", "diffs"],
  tile: false,
};
