// Request ids (changes.md B5, 2026-12-11): `replay`, `rules_init`, `file_diff`,
// `sessions_delete` and, since 2026-12-23, `notes_set` and `marks_set` may carry one; the server echoes it on the answer and on every `error`
// the request causes, so the screen that asked knows which answer is its own.
let n = 0;

/** A new id, unique in this page. */
export const nextReq = (): string => `r${++n}`;

/** Tests: ids start over at `r1`. */
export const resetReq = (): void => {
  n = 0;
};

/** How long the board waits for the answer to the notes or the bookmarks it sent before
 * it says "no answer": an answer is lost with its connection, and a server older than
 * the request ids on them answers nothing when its write fails (a newer one answers
 * with an error, said at once). As long as Export… waits. */
export const ANSWER_WAIT_MS = 5000;
