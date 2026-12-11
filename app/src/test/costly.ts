// Turns with costs for the outlier tests (phase 9.12): five at $0.20 and turn 16 at
// $1.84, about 9× the usual one.
import type { ServerFrame } from "../store/types";

export const costlyTurns: ServerFrame[] = [0.2, 0.2, 0.2, 0.2, 0.2, 1.84].map(
  (cost, i) =>
    ({
      type: "state",
      sub: "main",
      slice: "turns",
      delta: {
        op: "upsert",
        key: String(11 + i),
        value: {
          turn: 11 + i,
          prompt: `turn ${11 + i}`,
          preview: `turn ${11 + i}`,
          commands: 0,
          failed: 0,
          edits: 0,
          tools: 0,
          errors: 0,
          running: 0,
          files: {},
          questions: 0,
          output_tokens: 1000,
          cost_usd: cost,
        },
      },
    }) as ServerFrame,
);
