// A test run as the tests slice sends it, and the words for its result: the tests pane
// draws them, the board's text summary (lib/summary.ts) writes them.
import { duration } from "../../lib/format";

export interface Run {
  call_id: string;
  turn: number;
  seq: number;
  command: string;
  framework: string;
  passed: number;
  failed: number;
  skipped: number;
  errors: number;
  duration?: number | null;
  failing: string[];
  parsed: boolean;
  /** null: it ran and nobody knows how it went (no summary, the exit status hidden). */
  ok: boolean | null;
  is_error: boolean;
  exit_code?: number | null;
  duration_ms?: number | null;
}

export const bad = (r: Run) => r.ok === false || r.is_error;
/** It ended in an error its counts do not show: they are of the part that ran. */
export const stopped = (r: Run) =>
  r.parsed && r.ok === false && r.failed + r.errors === 0;
const exit = (r: Run) => (r.exit_code == null ? "" : `exit ${r.exit_code}`);

/** How a part of the wording is drawn: green, red or dim. */
export type Tone = "diff-plus" | "status-error" | "dim";
export interface Part {
  text: string;
  tone: Tone;
}

/** What a run says of its result, in parts that read as one line when joined: "stopped:
 * exit 101 · 5 passed before it stopped", "5 passed 3 failed 1.0s", "failed (exit 2)",
 * "ran; result not known (exit status hidden)", "passed (no counts read)". */
export function wording(r: Run): Part[] {
  const parts: Part[] = [];
  const say = (tone: Tone, text: string | false | 0) => {
    if (text) parts.push({ tone, text: parts.length ? ` ${text}` : text });
  };
  if (stopped(r)) {
    say("status-error", `stopped${exit(r) ? `: ${exit(r)}` : ""}`);
    say("dim", `· ${r.passed} passed before it stopped`);
    say("dim", r.skipped && `${r.skipped} skipped`);
  } else if (r.parsed && r.ok == null) {
    // a summary was read and it counts no test (every one filtered out or skipped)
    say("dim", "ran no test; result not known");
  } else if (r.parsed) {
    say("diff-plus", `${r.passed} passed`);
    say("status-error", r.failed && `${r.failed} failed`);
    say("status-error", r.errors && `${r.errors} errors`);
    say("dim", r.skipped && `${r.skipped} skipped`);
    say("dim", !!r.duration && duration(r.duration * 1000));
  } else if (bad(r)) {
    // no summary: the exit status is all there is
    say("status-error", `failed${exit(r) ? ` (${exit(r)})` : ""}`);
  } else if (r.ok == null) {
    say("dim", "ran; result not known (exit status hidden)");
  } else {
    say("diff-plus", "passed");
    say("dim", "(no counts read)");
  }
  return parts;
}

/** The wording as plain text. */
export const wordingText = (r: Run): string =>
  wording(r)
    .map((p) => p.text)
    .join("");
