// What the SDK's types allow and refuse, checked by `pnpm lint` (tsc); nothing here runs.
// Each `@ts-expect-error` line fails the lint if the type stops refusing it (issue 39,
// the SDK review's table E).
import type { ListSlice, Pane } from "../src/index";

export function usage(pane: Pane): void {
  // a slice is `null` until the board has it: the handler must say what it does then
  pane.onSlice<ListSlice>("turns", (turns) => {
    // @ts-expect-error `turns` may be null
    void turns.entries.length;
    void (turns?.entries.length ?? 0);
  });
  const untyped: (value: unknown) => void = () => {};
  pane.onSlice("cost", untyped);

  // select takes what the board keeps of it: turn, seq, call, file
  pane.select({ turn: 3, seq: 12, call: "toolu_1", file: "src/main.rs" });
  pane.select({ turn: 3 });
  // @ts-expect-error `src` is not passed on by the board
  pane.select({ turn: 3, src: "sidechain" });
  // @ts-expect-error nor is `soft`
  pane.select({ turn: 3, soft: true });
  // @ts-expect-error nor `origin`
  pane.select({ turn: 3, origin: "me" });
  // @ts-expect-error a turn is needed
  pane.select({ seq: 12 });

  // a parameter may be a number; it is bound as text all the same
  void pane.query("SELECT text FROM answers WHERE turn = ? AND session_id = ?", [3, "s1"], 10);
  // @ts-expect-error nothing but text and numbers
  void pane.query("SELECT ?", [null]);
}
