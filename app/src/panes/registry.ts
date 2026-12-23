// Every built-in pane by id. Panes add themselves here (steps 3.3 to 3.5).
import type { PaneModule } from "./types";

// No prototype: a layout leaf named "constructor" or "toString" (an imported settings
// file, `?pane=`) must be an unknown pane, not Object's own property (issue 33).
export const PANES: Record<string, PaneModule> = Object.create(null) as Record<
  string,
  PaneModule
>;

export function register(pane: PaneModule): void {
  PANES[pane.manifest.id] = pane;
}
