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
