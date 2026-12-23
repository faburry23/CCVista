// Request ids (changes.md B5, 2026-12-11): `replay`, `rules_init`, `file_diff` and
// `sessions_delete` may carry one; the server echoes it on the answer and on every `error`
// the request causes, so the screen that asked knows which answer is its own.
let n = 0;

/** A new id, unique in this page. */
export const nextReq = (): string => `r${++n}`;

/** Tests: ids start over at `r1`. */
export const resetReq = (): void => {
  n = 0;
};

/** How long the board waits for the answer to something it sent with no id (the notes,
 * the bookmarks) before it says "no answer": the server answers nothing when its write
 * fails, and an answer is lost with its connection. As long as Export… waits. */
export const ANSWER_WAIT_MS = 5000;
