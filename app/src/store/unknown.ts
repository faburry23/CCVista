// Something the server sent that this board does not know: a frame type, a slice, a
// delta op. A newer server may send them to an older page (a tab left open across an
// update, where the protocol version was not raised): they are left out, never written
// into the store, and said once each in the console.
const said = new Set<string>();

/** Say once that `name` (a "frame type", a "slice", a "delta op") was ignored. */
export function unknown(kind: string, name: unknown): void {
  const key = `${kind} ${String(name)}`;
  if (said.has(key)) return;
  said.add(key);
  console.warn(
    `ccvista: unknown ${kind} ${JSON.stringify(name) ?? String(name)} ignored (this page may be older than the server: reload)`,
  );
}

/** For tests: every name is said again. */
export function forgetUnknown(): void {
  said.clear();
}
