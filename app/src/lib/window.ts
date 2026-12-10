// Which of the app's windows this board is (owner's note 10): `main`, `w2`, `w3`… from the
// address's `window`. Every window but `main` keeps its own layout and follow keys under
// suffixed names; `main` keeps the plain ones, so the settings saved before stay its own.

/** This board's window label; `main` when the address names none (a browser tab too). */
export function windowLabel(loc: Location = window.location): string {
  return new URL(loc.href).searchParams.get("window") || "main";
}

/** `key` for this window: as it is in `main`, `key:<label>` in another. */
export function scoped(key: string, loc: Location = window.location): string {
  const label = windowLabel(loc);
  return label === "main" ? key : `${key}:${label}`;
}
