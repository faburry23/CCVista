# Your own panes

Contents: [the tutorial](#tutorial-a-letter-counter) (a pane in under one hundred
lines), [the folder](#the-folder), [while you write it](#while-you-write-it-panes-dev),
[install, update, remove](#install-update-remove), [what the page may
do](#what-the-page-may-do), [what does not work in a pane](#what-does-not-work-in-a-pane),
[the SDK](#the-sdk), [the slices and their fields](#the-slices-and-their-fields),
[the bridge](#the-bridge) (the messages under the SDK), [when it does not
work](#when-it-does-not-work).

A user pane is a folder: a `manifest.json` and the static files of a web page. CCVista
copies it in, serves it to the board under a strict Content-Security-Policy, and runs it
in a sandboxed iframe. The pane gets the board's data through messages, never the board
itself.

What you need first:

- **A copy of this repository.** The SDK is built from it; there is no package to
  download ([sdk/pane-sdk/README.md](../sdk/pane-sdk/README.md)). The commands below are
  run from the repository's root, with Node 22 and pnpm 9.
- **The `ccvista` command.** Build it from the same copy: [README, "Without the desktop
  app"](../README.md#without-the-desktop-app).

## Tutorial: a letter counter

A pane that counts how often Claude writes the letter "a": the total when the pane is
small, a bar per turn when it is large; a click on a bar selects that turn on the whole
board. Three files and a copy of the SDK.

**1.** From the repository's root, build the SDK once, make a folder `letter-count` and
copy the SDK into it:

```
pnpm -C sdk/pane-sdk install && pnpm -C sdk/pane-sdk build
mkdir letter-count
cp sdk/pane-sdk/dist/index.js letter-count/pane-sdk.js
```

The folder may be anywhere; the steps below take it as `./letter-count`.

**2.** `letter-count/manifest.json`: what the pane is and what it reads (`events`: Claude's
answers arrive as `AssistantText` events).

```json
{
  "id": "letter-count",
  "title": "Letter count",
  "kind": "passive",
  "slices": ["events"],
  "version": "1.0.0",
  "tileThreshold": { "w": 300, "h": 160 },
  "permissions": { "query": false, "network": [] }
}
```

**3.** `letter-count/index.html`: the page. It paints its own background.

```html
<!doctype html>
<meta charset="utf-8" />
<style>
  body { font: 13px system-ui, sans-serif; color: #c9d1d9; background: #0e1116; margin: 8px; }
  .row { display: flex; align-items: center; gap: 6px; cursor: pointer; }
  .bar { height: 10px; background: #39c5cf; }
  .total { font-size: 22px; font-weight: 600; }
</style>
<div id="root">waiting for the board…</div>
<script type="module" src="main.js"></script>
```

**4.** `letter-count/main.js`: connect, count, draw.

```js
// Letter count: how many times Claude wrote the letter "a", per turn.
import { connect, render } from "./pane-sdk.js";

const LETTER = "a";

/** How many LETTERs a text has. */
const count = (text) =>
  (String(text ?? "").toLowerCase().match(new RegExp(LETTER, "g")) ?? []).length;

/** [turn, letters] for every turn Claude answered in, oldest first. */
export function perTurn(events) {
  const turns = new Map();
  for (const e of events)
    if (e.kind === "AssistantText")
      turns.set(e.turn, (turns.get(e.turn) ?? 0) + count(e.text));
  return [...turns.entries()].sort((a, b) => a[0] - b[0]);
}

/** Small: the total. */
function tile(el, pane) {
  const total = perTurn(pane.events).reduce((n, [, c]) => n + c, 0);
  el.innerHTML = `<div class="total"></div>`;
  el.firstChild.textContent = `${total} × "${LETTER}"`;
}

/** Large: one bar per turn; a click selects that turn on the whole board. */
function full(el, pane) {
  const rows = perTurn(pane.events);
  const max = Math.max(1, ...rows.map(([, c]) => c));
  el.replaceChildren(
    ...rows.map(([turn, c]) => {
      const row = document.createElement("div");
      row.className = "row";
      row.onclick = () => pane.select({ turn });
      const bar = document.createElement("span");
      bar.className = "bar";
      bar.style.width = `${(70 * c) / max}%`;
      row.append(`turn ${turn}`, bar, `${c}`);
      return row;
    }),
  );
}

/** Connect to the board and draw; `channel` is for tests. */
export async function start(root, channel) {
  const pane = await connect(channel);
  return render(pane, { tile, full }, root);
}

if (typeof document !== "undefined" && document.getElementById("root"))
  start(document.getElementById("root"));
```

**5.** Run it while you work on it:

```
ccvista panes dev ./letter-count
```

The board opens in your browser with your pane alone; save a file and it reloads. It
shows the session of the folder the command is run in, so run it in a project folder
where Claude Code has a session: with none, the pane gets no events.
Make the window small to see the tile. Ctrl+C stops. More under [While you write
it](#while-you-write-it-panes-dev).

**6.** Install it for good: `ccvista panes install ./letter-count`. A board that is
already open does not see it yet: reload it. Then on the board `Ctrl+p` → Change pane
to… → Letter count (its title; typing `letter` finds it).

This file's three code blocks are the SDK's test files (`sdk/pane-sdk/test/tutorial/`): a
test checks they are the same here, and runs them against a fake board.

## The folder

```
letter-count/
  manifest.json
  index.html
  (any other files: scripts, styles, images)
```

`manifest.json`:

```json
{
  "id": "letter-count",
  "title": "Letter count",
  "kind": "passive",
  "slices": ["events", "turns"],
  "version": "1.0.0",
  "entry": "index.html",
  "tileThreshold": {"w": 300, "h": 200},
  "permissions": {"query": false, "network": []}
}
```

Only `id` and `title` must be there. Install and `panes dev` check `id`, `title`, `kind`,
`entry`, `slices`, `tileThreshold` and each origin in `network`, and refuse the folder
with a line that names the field, such as `manifest.json: slices: "turn" is not a slice;
the slices are turns, calls, …`. `version` and `timeline` are not checked, and a field
CCVista does not know is passed on to the board as it is.

The same checks, all but the built-in ids, are made every time an installed pane is
read. So **a pane an earlier CCVista installed with a slice name that is not one, or
with a `tileThreshold` that is not two numbers, is no longer there**: `panes list` leaves
it out, the board does not show it, and `panes remove <id>` answers `no installed pane
named "<id>"`. Its copy and its settings are still on the disk. Correct the manifest in
your own folder and install it again: an install under the same id replaces the copy.

- `id`: lowercase letters, digits and `-`, at most 40. **A built-in pane's id is
  refused** (`cost`, `git`, `plot`, `commands`, `turns`…: the 25 panes under
  `app/src/panes/`). Install and `panes dev` answer `manifest.json: id "cost" is a
  built-in pane's id: choose another`, before anything is asked or copied. A pane an
  earlier CCVista installed under such an id is still listed by `panes list` and can be
  removed; the board leaves it out.
- `title`: the name in the pane's title row and in the pane menu. Not empty.
- `kind`: `passive` (when left out) or `active`. A passive pane's page stays loaded and
  is told `visible: false` while it is hidden. **An active pane is restarted each time it
  is shown**: while it is hidden (another pane is zoomed, Home is open, the window is
  hidden, the browser tab is in the background) its frame is removed, and a new one loads the
  page from the start when it shows again. It never sees `visible: false`, and nothing
  in the page's memory survives: keep what must survive in the pane's settings.
- `slices`: the data the board sends the pane, and sends again as it changes: the names
  under [The slices and their fields](#the-slices-and-their-fields), plus `events` (the
  event stream) and `status` (Claude's state). Empty when left out. **It is a
  subscription list, not a permission.** Whatever it lists, every pane receives the
  session's id, title, folder and log path and Claude's state once at the start, the
  board's selection and the text typed in the filter box for it, and may ask for any turn's
  events with `history`. So every pane can read the session shown in its place on the
  board. A name that is not one of these is refused, and the refusal lists them.
  `session` and `system`, which a built-in pane may list, are refused too.
- `version`: free text; shown by install and `panes list`.
- `entry`: the page the board loads, a path inside the folder with no `..`, no `\` and
  no part that starts with `.`; `index.html` when left out.
- `tileThreshold`: `{"w", "h"}` in CSS px. The pane is told `mode: "tile"` while its
  rectangle (title row included) is narrower than `w` or lower than `h`, `"full"`
  otherwise. The same page stays loaded; only `mode` changes. **Left out, the pane is
  never told `tile`**: it is `full` at every size. When it is there, it must be an
  object whose `w` and `h` are numbers: `{"w": "300", "h": 200}`, one of the two missing,
  a list, one number or `null` is refused (`manifest.json: tileThreshold …: write
  {"w": 300, "h": 200}, two numbers in CSS px`).
- `timeline`: `false` says the pane shows one current state, so a selection made in
  another pane never pauses the board for it; left out, it is a reading pane like the
  built-in lists.
- `permissions.query`: it may run read-only SQL on CCVista's database
  ([SCHEMA.md](SCHEMA.md)). That is the whole database: every recorded session of every
  project, your notes and bookmarks, the commands you approved, the saved layouts and
  the settings table (CCVista's own settings, the webhook address among them, and every
  pane's). The limits are under [The SDK](#the-sdk). The session tables have rows only
  for sessions that were recorded.
- `permissions.network`: origins it may fetch from: `https://host` or `http://host`, each
  with `:port` when it needs one (`https://api.example.com`, `http://localhost:8080`); no
  path, and no address in brackets (IPv6). Another shape is refused: `manifest.json:
  network origin "https://a.com/path": write https://host or http://host, with :port
  when it needs one, and no path`. Without any, the policy says
  `connect-src 'none'`. With some, it lists exactly those: see [What does not work in a
  pane](#what-does-not-work-in-a-pane) for what that leaves out.

## While you write it: `panes dev`

```
ccvista panes dev ./letter-count               # opens the board in your browser
ccvista panes dev ./letter-count --no-open     # prints the address and opens nothing
ccvista panes dev ./letter-count --port 8123   # the port (a free one when left out)
```

The command is `panes dev`. `ccvista pane …` (singular) is a second name for the same
`panes` command, which `ccvista --help` does not list.

- **It is a real server on your real data**, like `ccvista serve`: the same data folder,
  the same database. The board it opens shows your pane alone and leaves your saved
  layout as it was.
- **Which session it shows:** the one of the folder the command is run in, as `ccvista
  serve` does. `dev` has no option to name another folder. Where Claude Code has no
  session, the board says so, `pane.session` is `null`, and the pane gets no events and
  `null` slices.
- **Everything the manifest asks for is allowed without a question**: the database, and
  every origin in `network`. The command says what that was when it starts: `allowed
  without asking: the database, https://api.example.com`, or `allowed without asking:
  nothing`. That suits a pane you wrote. For a folder someone else wrote, read its
  `manifest.json` first, or install it and answer the questions.
- **It records.** While the Recording setting is on (it is, unless you turned it off),
  the session it shows is copied into the archive and indexed, as with `ccvista serve`.
  `dev` has no `--no-record`.
- **Saving a file reloads the pane.** Every 0.4 s the folder's files are compared by time
  and size (hidden files and `node_modules` are not looked at); on a change the command
  prints `reloaded <id>` and the board makes a new frame. A `manifest.json` that cannot
  be read prints its error and reloads nothing.
- **A changed `manifest.json` takes effect at that reload**, without reloading the
  browser tab. At each `reloaded` the board asks the server for the panes again, and the
  server reads your folder's manifest for its answer: the pane is registered again with
  the new `slices`, `kind`, `tileThreshold`, `title` and `entry`, in a new frame, and a
  `query` you just allowed is sent on. Nothing watches the installed panes this way:
  see [Install, update, remove](#install-update-remove).
- While it runs, this server shows your folder in place of an installed pane of the same
  id.
- The address it prints carries the server's token. The browser is opened with `open` on
  macOS and `xdg-open` elsewhere; on a system without that program (Windows) nothing
  opens, and nothing is said: open the printed address yourself.

## Install, update, remove

```
ccvista panes install ./letter-count      # asks about the database and each origin
ccvista panes install ./letter-count --yes
ccvista panes list
ccvista panes remove letter-count
```

Install copies the folder into `<app dir>/panes/<id>/`. The copy leaves out hidden files
and folders (a name that starts with `.`), `node_modules` and every symbolic link, and
refuses a folder of more than 20 MB. A link is never followed: if `entry` is a link, the
pane installs without its page and does not show on the board, so make it a real file.

A manifest that is refused ([the folder](#the-folder)) is refused before any question:
nothing is asked and nothing is copied.

**What it asks.** One question for the database, when the manifest has `"query": true`
("`<id>` asks to read CCVista's database: every recorded session, your notes, bookmarks,
approvals and CCVista's settings (read-only SQL). Allow?"; more on what that reaches
under `permissions.query` above), and one for each origin in `network`. Only `y`, `Y`
or `yes` accepts. A pane that asks for nothing is installed without a question. Install
does not show the `slices` list.

- `--yes` accepts everything the manifest asks for, without asking. It first prints what
  that is, before anything is copied: `<id>: accepting without asking (--yes): the
  database, https://api.example.com`. A pane that asks for nothing prints no such line.
- **Without a terminal and without `--yes`** (a script, a pipe) nothing is asked and
  nothing is allowed. The pane is still installed and the command still ends with 0; it
  prints "not a terminal: nothing the pane asked for is allowed (use --yes)".

Only what you accept is allowed. It is kept in `ccvista-install.json` inside the copy: a
file of that name in your own folder is not copied, and the server never serves it.
Install prints what was allowed, in a line such as
`installed letter-count 1.0.0 (Letter count) · database: no · network: none`.

**Then reload the board.** The board asks for the list of panes when it connects (and
at a reload under `panes dev`), and nothing tells an open board of an install, so one
that is already open does not have the new pane: reload its page, or quit CCVista and
start it again. After that: `Ctrl+p` (or a right-click on a pane's title) → Change pane
to… → Letter count. Install's last line says the same: `reload the board if it is open,
then add the pane with Ctrl+p → Change pane to… → Letter count`.

**Update:** run `panes install` on the folder again. It replaces the copy of the same id
and asks every question again; nothing is kept from the earlier answers, and it does
not say what changed. The pane's files are never cached, so new files are used the next
time its frame loads; a changed manifest, and a database permission accepted this
time, are seen by the board when it is reloaded.

**Remove:** `ccvista panes remove <id>` deletes the copy and the pane's settings
(`pane:<id>` in the database), and prints `removed <id> and its settings`: a pane
installed later under the same id does not find them. Other panes' settings and
CCVista's own stay. Where there is no database yet, none is made. A board that is open
goes on listing the pane until it is reloaded. For an id that is not installed the
command fails with `no installed pane named "<id>"` and deletes nothing.

`ccvista panes list` prints one line per pane: id, version, title, `database: yes|no`,
`network:` the accepted origins or `none`.

## What the page may do

The page is served from `/panes/<id>/` with this policy: scripts and styles from the
CCVista server (inline allowed), images and fonts from the CCVista server, the accepted
origins for `fetch`, nothing else; it may be framed only by the board. The iframe has
`sandbox="allow-scripts"` and no `allow-same-origin`, and the policy says the same, so
the page is sandboxed also when it is opened by itself in a tab: it cannot read the
board, its storage or its token. It paints its own background.

"From the CCVista server" is what `'self'` means here: the server's whole origin, not
only the pane's folder. A pane's page can load another installed pane's files as
scripts, styles or images. They are code, never session data
([SECURITY.md](SECURITY.md), "What it listens on").

A file is served as the kind its name ends in: `.html` and `.htm`, `.js` and `.mjs`,
`.css`, `.json`, `.webmanifest` and `.map`, `.svg`, `.png`, `.jpg` and `.jpeg`, `.gif`,
`.webp`, `.ico`, `.woff` and `.woff2`, `.wasm`, `.txt`. Any other ending is served as
`application/octet-stream` with `nosniff`: the browser does not draw it as a page, run
it as a script or show it as an image. So an `entry` must end in `.html` or `.htm`.
A path with a `\` in it is never served, as a hidden file (a part that starts with `.`)
is not: Windows reads `\` as a separator (not run on Windows).

The header, word for word (one line, broken here to fit; `connect-src` lists the
accepted origins instead of `'none'` when there are some):

```
default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline';
img-src 'self' data:; font-src 'self'; connect-src 'none'; form-action 'none';
base-uri 'none'; frame-ancestors 'self'; sandbox allow-scripts
```

In practice:

- **Inline scripts and handlers work**: `<script>…</script>` in `index.html` and
  `onclick="…"` attributes are allowed (`script-src 'self' 'unsafe-inline'`), so a small pane
  can be one HTML file.
- **Remote scripts do not**: `<script src="https://…">` is refused, whatever the manifest
  says. Copy a library into your folder and load it from there.
- **`fetch` reaches only the origins you accepted** at install (`network` in the manifest);
  with none, every request fails. The pane's own files are not among them: see the next
  section.
- **A pane stays on its own page.** If its frame loads another page (a `location` change,
  a link followed, a reload of itself), the board stops talking to it: nothing more is
  sent, its messages are ignored, and it shows "failed · reload", which starts the pane
  again on its own page. The pane's policy cannot forbid the navigation itself, so do
  not rely on it for anything; a page that never finishes loading is not noticed
  (issues.md 22). **In the desktop app** the board's own page is served with
  `Content-Security-Policy: frame-src 'self'`: a frame of it may load only the CCVista
  server's pages, so a pane's frame is not meant to reach another site there. That the
  app's webview holds a frame's own navigation to this rule was not run. The board
  under `ccvista serve` or `panes dev`, and the app's board opened in a browser tab
  (Help menu), have no such rule: there the web page pane frames other sites.
- **No forms, no `<base>`, no frames of the page elsewhere.** Images may be your own files or
  `data:` URLs.

## What does not work in a pane

Each line follows from one part of the policy above, or from the sandbox having
`allow-scripts` and nothing else. The browser refuses these; CCVista cannot make an
exception for one pane.

| What | Why | Instead |
|---|---|---|
| `fetch("./data.json")`, `XMLHttpRequest`, `EventSource` or `WebSocket` to the pane's own files or anything else on the CCVista server | `connect-src` never has `'self'`: it is `'none'`, or exactly the accepted origins | Put the data in a script: a `data.js` that exports it, imported by your module (`script-src 'self'`) |
| `fetch` to a site that is not in the accepted list | `connect-src` | Name the origin in `permissions.network`; the user accepts it at install |
| `fetch` to an accepted origin that does not allow other sites | The sandboxed page has no origin of its own: the request is cross-origin and goes with `Origin: null`. That server must answer with `Access-Control-Allow-Origin: *` (or `null`) | A server you control, or one that allows any origin |
| Cookies, `localStorage`, `sessionStorage`, IndexedDB | No `allow-same-origin`: the page has no origin to keep them under | `pane.settings` (64 KB) |
| `eval`, `new Function`, a string given to `setTimeout` | `script-src` has no `'unsafe-eval'` | A build of the library that does not need them |
| WebAssembly | `script-src` has neither `'wasm-unsafe-eval'` nor `'unsafe-eval'` (a `.wasm` file is served as `application/wasm`, and the policy still refuses to compile it) | |
| `<script src="https://…">`, a stylesheet or a font from another site | `script-src`, `style-src`, `font-src` are `'self'` | Copy the file into your folder |
| An image from another site, or from a `blob:` address | `img-src 'self' data:` | Your own file, or a `data:` address |
| `<audio>`, `<video>`, `<object>`, `<embed>`, an `<iframe>` inside the pane | They have no directive of their own, so `default-src 'none'` applies | |
| A form that submits | `form-action 'none'`; the sandbox has no `allow-forms` | Read the fields in script |
| `alert`, `confirm`, `prompt` | The sandbox has no `allow-modals` | Draw the message in the page |
| `window.open`, a link with `target="_blank"` | The sandbox has no `allow-popups` | `pane.copy(address)` and say so |
| A download started by the page | The sandbox has no `allow-downloads` | `pane.copy(text)` |
| Reading or changing the board (`parent.document`, `top.location`) | No `allow-same-origin`, no `allow-top-navigation` | The bridge's messages |

Two more, which are not the policy's doing:

- **Keys.** The board listens for its keys on its own page. After a click inside your
  pane the page in the frame has the keyboard, and what is typed goes to it: `Ctrl+p`,
  `/`, `Escape` and the rest do nothing on the board until the user clicks the pane's
  title row or another pane. A click inside the frame does not reach the board either,
  so it does not make the pane the focused one (`props.focused` stays as it was).
- **Colours.** The pane is not told the board's theme or colours. The page sets its own,
  as the tutorial does.

## The SDK

`sdk/pane-sdk` ([its README](../sdk/pane-sdk/README.md) has the commands and the
TypeScript set-up). Build it and copy `dist/index.js` into your pane's folder as
`pane-sdk.js`, or bundle it with your own tools: the page can load scripts only from the
CCVista server, so the SDK must be among the pane's files.

A user pane gets the session of its own place on the board. **When that session changes,
the page is loaded again**: the user puts another session there (Show another session
here… in the pane menu), or the board moves on to a new session. Your script starts
from the beginning, and `connect()` gives the new session's data. Nothing in the page's
memory is carried over; the pane's settings are.

```ts
import { connect, render } from "./pane-sdk.js";

const pane = await connect();     // hello, then the board's init; pings answered for you
pane.id; pane.props;              // {mode, size: {w, h}, visible, focused, zoomed, selection, filter, atLatest}
pane.slices.turns;                // the slices the manifest lists, as they are now; null: not there yet
pane.events; pane.status; pane.session;

pane.onProps((props) => ...);     // each returns a function that unsubscribes
pane.onSlice("turns", (turns) => ...);
pane.onEvents((fresh) => ...);    // new events only; pane.events: the last 5,000
pane.onStatus((status) => ...);
pane.onChange(() => ...);         // after any of those

pane.select({ turn: 3 });         // select in every pane
await pane.copy("text");          // resolves when the board took the text
pane.found({ index: -1, total: 3 }); // the filter box's counter for props.filter; null: none
await pane.history(2);            // an older turn's events
await pane.query("SELECT ...", ["param"], 50); // {columns, rows}; 50 rows unless you say more
await pane.settings.get("key"); await pane.settings.all(); await pane.settings.set("key", value);

const stop = render(pane, { tile(el, pane) {...}, full(el, pane) {...} }, root);
```

`render` calls `tile` or `full` by the board's `mode` at once, and again after a
change: once for a burst of messages, in a task of its own after them (`setTimeout(…,
0)`), so ten messages in a row are one draw. It empties the element when the mode
changes. What it returns stops it when called, a draw that was waiting included;
`.redraw()` draws again, by the same rule, after your own data changed (a `query`
answer, a timer). The one draw per burst was checked with fake timers, not in a
browser. With React, call
`createRoot(el).render(...)` from these. The types (`Pane`, `Props`, `Selection`,
`Selected`, `BoardEvent`, `Status`, `SessionInfo`, `ListSlice`, `Rows`, `Channel`,
`Views`, `Rendering`, `ConnectOptions`, `Limit`) and the class `LimitError` are exported; `connect(channel)` takes a fake
channel in tests.

**A call the board does not answer is rejected.** `copy`, `history`, `query` and the
three `settings` calls each wait 30 s for the board's answer (`ASK_MS`, exported, 30,000 ms)
and then reject with "no answer from the board after 30 s". An answer that comes later
is ignored. `connect(channel, { timeout })` sets another wait, in ms, for all of that
pane's calls; to keep the page's own channel, write `connect(undefined, { timeout:
60000 })`. `connect()` itself has no such limit: in the board's frame it waits for the
board's `init` for as long as it takes. In a page opened by itself (a file, a tab: the
page is its own parent) it rejects at once, with "this page is not inside the CCVista
board: open the pane through `ccvista panes dev <its folder>`".

Two `connect()` calls in one page, from one copy of the SDK, number their requests
together: a reply settles the call that asked, not one of each.

**The board limits what one frame may ask**, so a pane cannot flood it. A frame the
board made anew (a reload, an active pane shown again) starts its own count.

- Four `history` requests open at once. A fifth is rejected at once: "too many history
  requests at once (4 at most)".
- Four `query` requests open at once. A fifth: "too many queries at once (4 at most)".
  A query the server has not answered for 30 s no longer counts (one sent while the
  board was disconnected is never answered).
- Three `copy` in one second, each 1,048,576 characters at most. A fourth: "too many
  copy in one second (3 at most)"; a longer text: "copy takes 1,048,576 characters at
  most".
- Twenty `settings.get` in one second (`get` and `all` together). One more: "too many
  settings.get in one second (20 at most)".
- Ten `settings.set` in one second. An eleventh: "too many settings.set in one second
  (10 at most)".
- Fifty `select` and fifty `found` in one second, each. A further one is left out: no
  error, nothing is told.
- Two `hello` in one second. A third is left out: it gets no `init` and no error. The
  SDK sends one.
- Twenty errors a second are sent to one frame. A call refused after those gets no
  answer, and rejects after the SDK's 30 s with "no answer from the board".

A call refused for one of these limits rejects with a `LimitError`: an `Error` whose
`name` is "LimitError", whose `limit` names the call the limit is of (`"copy"`,
`"history"`, `"query"`, `"settings.get"` or `"settings.set"`) and whose `message` is the
board's sentence. Any other refusal is a plain `Error`.

What each part gives, as the code sends it today:

- **`pane.slices`, `onSlice`.** Only the names in the manifest's `slices`. A slice is
  `null` until the board has it (right after it connects, or with no session), so write
  `pane.slices.turns?.entries ?? []`. `onSlice`'s callback gets `null` too, and its type
  says so (`T | null`). A name the board does not know cannot be listed: install refuses
  it.
- **`pane.events`, `onEvents`.** Only when `slices` has `events`; an empty list without
  it. At the start the pane gets the events the board holds, the last 5,000 at most, and
  the SDK keeps the last 5,000 as new ones arrive. Older turns of a long session are not
  in it: ask for one with `history(turn)`.
- **`pane.status`.** Claude's state when the pane started, for every pane. It changes
  afterwards, and `onStatus` is called, **only when `slices` has `status`**; without it
  the pane shows the first state all day.
- **`pane.session`.** `{id, path, cwd, project, title, started}` when the pane started,
  or `null` with no session. It is never sent again: a title that changes later is not
  seen, and when the session ends with no other to follow, the pane still has the old
  one. (Another session reloads the page, and the new page has the new one.)
- **`pane.props.selection`.** `{turn, seq?, call?, file?, src?, origin, soft?}` or
  `null`: what is selected on the board, by any pane. `src` is the pane that selected.
- **`pane.props.visible`.** Never `false` for an `active` pane, which is removed
  instead ([the folder](#the-folder), `kind`).
- **`select(sel)`.** Only `turn`, `seq`, `call` and `file` are taken, and the type
  (`Selected`) has only those four. `turn` must be a
  whole number, 0 or more, or the whole call is dropped. A `call` or a `file` longer
  than 4,096 characters is left out, as a value of the wrong kind is; the turn is still
  selected. Nothing is returned either way. Fifty a second are taken; a further one
  is left out.
- **`copy(text)`.** Returns a promise. It resolves when the board took the text and
  asked the browser's clipboard to take it. Whether the clipboard did, the pane is not
  told. The user is: the board's notice reads "copied N lines" when the clipboard took
  the text and "not copied" when it refused (a browser refuses a write when the window
  is not focused). The promise rejects when the board refused the copy: with a
  `LimitError` for the two limits above, and with a plain `Error` for "copy is taken
  only from the focused pane (click in the pane first)": the board takes a copy only
  from the pane focused on the board, or from a frame that has the keyboard focus (a
  click inside the pane gives it), so a pane the user is not in cannot write the
  clipboard by itself. `copy` returned nothing in the SDK that came with CCVista 0.2.0:
  now a call whose promise nobody catches is an unhandled rejection when it is refused. On a board
  from before these limits (CCVista 0.2.0) the promise rejects after 30 s with "no
  answer from the board" although the text was copied.
- **`found({index, total})`.** With `index` -1 the filter box reads "3 matches"; with an
  index from 0 it reads "1 of 3"; with `total` 0, "no matches"; `null` takes the counter
  away.
- **`history(turn)`.** The events of one turn, for any pane (it does not need `events`
  in `slices`). The list is empty for a turn that has no events, and also when the
  server has not answered within 10 s. It rejects only for the limit above (a fifth
  request open at once) and after 30 s with no answer from the board.
- **`query(sql, params, limit)`.** Needs `permissions.query`, accepted. It rejects with
  the error's text otherwise, and whenever the statement fails.
  - One statement, read-only (`SELECT`, or `WITH … SELECT`). A second statement after a
    `;` is an error; so is anything that could write.
  - Rows: 50 when `limit` is left out, 1,000 at most whatever you ask (a `limit` past
    the largest safe whole number is sent as that number). The statement is
    run as `SELECT * FROM (<yours>) LIMIT n`, so it must be something that can stand in
    brackets: no `PRAGMA`, and no `--` comment at its end (it would comment the bracket
    out).
  - Time: stopped after 5 seconds ("the query was stopped after 5 seconds").
  - Size: the answer may be 8 MiB as the JSON it is sent as (a text counts its bytes
    and its escapes, a number its digits). Past that the query rejects: "the answer is
    larger than 8 MB: ask for fewer rows or shorter values". And no value over 1 MiB
    is built or read on the way: a statement that makes one (`hex(zeroblob(600000))`)
    fails with SQLite's "string or blob too big". So does one that reads a stored text
    over 1 MiB, `substr(…)` or `length(…)` of it too: such a text cannot be read from a
    pane at all; the other columns of its row can.
  - The statement: 8 KiB at most ("statement too long"), a program of 680 steps as
    `EXPLAIN` lists them ("the statement does too much for one statement of a pane: ask
    for fewer columns or calls in one statement"; a join of five tables with every
    column is 160 steps), expressions nested 100 deep, 64 columns ("too many columns
    in result set"), a `LIKE` or `GLOB` pattern of 100 bytes ("LIKE or GLOB pattern too
    complex") and ten `LIKE` and `GLOB` in all ("a pane's statement may hold 10 LIKE
    and GLOB at most"); no `ATTACH`. `instr`, `replace`, `trim`, `ltrim` and `rtrim` are
    CCVista's own in a pane's query: they answer as SQLite's, in time that grows with
    the length of their arguments and not with its square. They take no real number
    ("instr takes no real number in a pane's query: CAST it AS TEXT") and no text that
    is not UTF-8 ("replace takes only UTF-8 text in a pane's query"; `instr` takes two
    blobs). `ccvista query`, the user's own, has none of these
    and builds values up to 16 MiB.
  - Open at once: four per frame (above). The server runs eight pane queries at once,
    over every pane and window, and four of one pane (its id) at most: two leaves or
    two windows of your pane share those four. One more rejects at once with "busy: too
    many queries are running, ask again in a moment".
  - Order: each query runs on a thread of its own on the server, so the answers may
    come in another order than the questions; the SDK gives each to its own promise.
    The board's other requests do not wait behind a slow query.
  - Without an answer: a query sent while the board has no connection to the server is
    dropped, and rejects after 30 s. An answer for a frame the board has remade since is
    dropped too (so is a `history` answer).
  - Parameters: `?` in order, text or numbers (`(string | number)[]`), **each bound as
    text**, numbers too. Compared with a
    column of numbers that still matches (`WHERE turn = ?`); compared with a number you
    wrote it does not (`? = 3` is false): write `CAST(? AS INTEGER)`.
  - Values: numbers, text and `null` as they are; a blob as the text `"<n bytes>"`.
  - The database: all of it (`permissions.query` under [the folder](#the-folder)).
    When the database file does not exist, the query rejects with SQLite's error.
- **`settings`.** One JSON object per pane id, 64 KB as JSON text, kept in CCVista's
  database. It belongs to the pane's id, not to one place on the board or one session:
  every copy of the pane, in every window, reads and writes the same object. Values
  must be what JSON can hold. `get` of a key that is not there gives `undefined`; so
  does a name every object inherits (`constructor`, `toString`, `hasOwnProperty`),
  unless the pane set it. `get` and `all` reject past twenty calls in one second ("too
  many settings.get in one second (20 at most)"). `set` rejects when `key` is not text ("settings.set needs a
  key"), at an eleventh call in one second ("too many settings.set in one second (10 at
  most)"), when the value is one JSON cannot hold, a BigInt or an object that holds
  itself ("settings.set needs a value JSON can hold"), and when the object would pass
  64 KB, counted in bytes ("a pane's settings hold 64 KB at most"). Nothing is stored
  then. The pane is not told when another copy changes them: ask again.

## The slices and their fields

A slice is one piece of what CCVista works out from the session's log. The pane gets
the ones its manifest lists: in `init.slices` (`pane.slices` in the SDK), and each one
again, whole, in a `slice` message whenever it changes (`onSlice`).

- A slice is `null` until the board has it, and with no session.
- **A list slice** arrives as `{entries: [...]}` with its other fields beside `entries`:
  `turns`, `calls`, `files`, `diffs`, `tests`, `background`, `errors`, `web`, `timing`,
  `findings`. `turns` and `timing` are in turn order and the others oldest first,
  except `files`, whose order means nothing.
- **The others** arrive as one object: `todos`, `cost`, `context`, `questions`, `git`.
- `calls`, `diffs`, `errors` and `findings` keep their newest 5,000 entries; `dropped`
  says how many older ones were let go.
- In the tables, `?` after a name means the value may be `null`. Times are ISO 8601
  text unless the name ends in `_ms`. `seq` is a line of the log: it orders everything
  in a session and is what `select({turn, seq})` takes. A `call_id` is a tool call's id,
  the `id` of an entry of `calls`.

The fields are those of the Rust structures in `crates/core/src/state/`, one file per
slice; the lists below were read from them.

**`turns`**: one entry per turn (a prompt and everything up to the next prompt).

| field | |
|---|---|
| `turn` | the turn's number, from 1 |
| `prompt`, `preview` | the prompt as typed (its first 8,192 characters); the same on one line (300 characters) |
| `start?`, `end?`, `duration_ms?` | the prompt's time; the time of the turn's latest call, result or answer |
| `commands`, `failed` | Bash commands; those that failed |
| `edits`, `tools` | edits and writes; other tool calls |
| `errors`, `running` | results that were errors; calls without a result yet |
| `files` | `{path: [added, removed]}`: lines per file |
| `tests?`, `tests_ok?` | the last test run: "12 passed", "3 failed", "ran" or "failed" (no counts read), or "result not known"; whether it passed (`null` with `tests` set: it ran and its result is not known) |
| `questions`, `flags` | questions Claude asked; findings about this turn |
| `output_tokens` | output tokens |
| `cost_usd?` | estimated cost in US dollars; `null` before Claude Code saved a first total, and while the turn has tokens of a model that total has no price for |

**`calls`**: one entry per tool call. Beside `entries`: `dropped`.

| field | |
|---|---|
| `id`, `turn`, `seq`, `ts?` | the call's id, turn, log line and time |
| `name`, `summary` | the tool ("Bash", "Edit"…); one line about the call |
| `command?` | the full command (Bash only) |
| `status` | `running`, `stale` (no result ever came), `ok`, `error`, `note` (a non-zero exit that is no failure), `denied`, `interrupted` |
| `duration_ms?`, `exit_code?`, `note?` | from call to result; Bash's exit code; the note of a `note` |
| `output_head`, `output_tail` | the output's first and last lines |
| `output_lines`, `output_bytes` | the size of the whole output |
| `output_cut` | `true` when a kept line was cut short; absent otherwise |
| `spilled_path?` | where Claude Code wrote the full output, when it was large |
| `sidechain` | from a subagent |
| `risk?` | `"Danger"` or `"Caution"` when the risk watcher flagged the call |
| `result_seq?` | the result's log line |
| `looped` | `true` when the loop watcher flagged it; absent otherwise |

**`files`**: one entry per file the session touched.

| field | |
|---|---|
| `path` | the file, absolute |
| `reads`, `edits`, `by_command` | reads; successful edits and writes; Bash commands that changed it |
| `created` | Claude created it |
| `last_seq`, `last_turn` | the latest change (or read, if never changed) |
| `versions` | every change, oldest first: `{turn, seq, call_id, kind, added, removed, user_modified}`; `kind` is `edit`, `create`, `overwrite`, `write` or `bash` |

**`diffs`**: one entry per call that changed files. Beside `entries`: `dropped`.

| field | |
|---|---|
| `call_id`, `tool`, `turn`, `seq` | the call |
| `running`, `failed` | no result yet; the result was an error, so nothing changed |
| `user_modified` | Claude Code says the user changed the file after this edit |
| `more_files` | files changed beyond those listed (Bash) |
| `files` | one per file: `{path, kind, hunks, content?, approximate, added, removed}`. `kind` as in `files`; a hunk is `{old_start, new_start, lines}`, each line starting with " ", "-", "+" or "\"; `content` is the whole new file for a create; `approximate`: the line numbers count from the snippet, not the file |

**`tests`**: one entry per test run.

| field | |
|---|---|
| `call_id`, `turn`, `seq`, `command` | the Bash call that ran it (`seq` is its result's line); the command's first line |
| `framework` | `pytest`, `cargo`, `jest`… |
| `passed`, `failed`, `skipped`, `errors` | counts from the runner's summary |
| `duration?` | seconds, as the runner said |
| `failing` | names of failing tests |
| `parsed` | a summary line was found |
| `ok`, `is_error` | it passed: `true` when the command did not end in an error and its summary, when one was found, shows nothing failed; `false` when it failed; `null` when nobody knows (no summary, and the command's exit status is not the runner's own: a pipe, `;`, `\|\|` or `&` after it, or `if` or `!` around it; or a summary that counts no test). The command itself failed |
| `exit_code?` | the command's exit status, when the log gives one |
| `duration_ms?` | how long the command took |

**`todos`**: Claude's to-do list.

| field | |
|---|---|
| `items` | in order: `{id?, subject, status, priority?, active_form?, changed_turn}`; `status` is `pending`, `in_progress` or `completed` |
| `source?` | `"TodoWrite"` or `"Tasks"`: which tools made the list |
| `carried` | carried over from the previous session, not yet made again by Claude |
| `done`, `turn` | items done; the turn of the latest update |

**`cost`**

| field | |
|---|---|
| `total_usd` | the saved total plus the estimate since |
| `saved?` | Claude Code's latest saved totals: `{total_usd, lines_added, lines_removed, model_usage, api_ms, wall_ms}` |
| `since_saved` | estimated cost of the messages after the saved total |
| `unpriced_tokens?` | tokens since the saved total of models it has no price for: they are in neither `since_saved` nor `total_usd`; absent when 0 |
| `context`, `window`, `context_share` | context tokens now; the context window; the first as a share of the second, 0 to 1 |
| `known_window` | the window the log names; absent when it names none, and `window` is then a guess |
| `turns_to_compact?` | turns left before auto-compaction, when it can be told |
| `per_turn` | `{turn: {input, output, cache_read, cache_create, calls}}`: tokens and API messages per turn |

**`context`**

| field | |
|---|---|
| `model?`, `model_id?` | the model's name and id |
| `mode?`, `permission?` | the mode; the permission mode |
| `mcp`, `agents` | MCP servers connected; agents available |
| `skills`, `skills_used` | skills available; skills used, in order of first use |
| `instructions`, `environment` | instruction files loaded; facts such as "platform: darwin" |
| `secrets` | secrets seen in the session (a count) |

**`questions`**

| field | |
|---|---|
| `open` | questions without an answer, oldest first: `{call_id, turn, questions}`, the last as Claude wrote them (header, question, multiSelect, options) |
| `answered` | the last answers: `[question, answer]` pairs |
| `risks` | `{call_id: finding}`: danger findings about calls that have no result yet (the newest 50); a finding as in `findings`, without `id`, `turn` and `seq` |

**`background`**: one entry per background task.

| field | |
|---|---|
| `task_id`, `kind` | its id; `"Bash"`, `"Monitor"` or `"Agent"` |
| `label`, `command` | its description or first command line; the full command |
| `output_path?`, `moved` | where it writes its output; moved to the background after a timeout |
| `started?`, `turn`, `seq` | where it started |
| `ended?`, `end_turn?`, `end_seq?` | where it ended |
| `status` | `running`, `completed`, `failed`, `stopped` or `killed` |
| `summary`, `exit_code?` | the last summary Claude Code wrote; the exit code |
| `events`, `last_event` | monitor events seen; the newest |

**`errors`**: one entry per thing that needed the user. Beside `entries`: `dropped`,
`drift` (a line about log shapes CCVista did not know, or empty), `rules` (what is wrong
with the user's rules file, or empty).

| field | |
|---|---|
| `id` | the entry's number in the session, from 0 |
| `kind` | `denied`, `failed`, `tool-error`, `api-error`, `interrupted`, `compacted`, `danger`, `caution`, `secret`, `claim`, `loop` |
| `turn`, `seq` | where |
| `title`, `detail` | one line; more (a command's output, the error's text), cut to a bound |
| `call_id?` | the call it is about |

**`web`**: one entry per fetch or search.

| field | |
|---|---|
| `call_id`, `tool`, `turn`, `seq` | the call; `tool` is `WebFetch` or `WebSearch` |
| `target`, `host?` | the address fetched or the words searched; the address's host |
| `status`, `duration_ms?` | as in `calls` |
| `code?`, `bytes?` | the HTTP status and the size (fetches) |
| `hits` | the first search results: `[title, address]` pairs |

**`git`**: the session's folder, asked of `git`.

| field | |
|---|---|
| `ok`, `error` | the folder is in a git repository; why not, when not |
| `branch`, `ahead`, `behind` | the branch; commits ahead of and behind its upstream |
| `dirty`, `dirty_count` | uncommitted files, 1,000 at most: `{status, path, claude}` (`status`: git's two letters, " M", "??"…; `claude`: Claude changed it this session); how many there are in all |
| `commits` | commits since the session started: `{hash, time, subject, stat}` |

**`timing`**: one entry per turn.

| field | |
|---|---|
| `turn` | the turn |
| `start_ms`, `end_ms` | the prompt and the turn's last event, in milliseconds since 1970 |
| `by_kind` | milliseconds per kind: `model`, `bash`, `edit`, `read`, `web`, `other` |
| `waiting_ms` | from the turn's end to the next prompt (30 minutes at most) |

**`findings`**: one entry per thing a watcher noticed. Beside `entries`: `dropped`.

| field | |
|---|---|
| `id`, `turn`, `seq` | the finding's number in the session, from 0; where |
| `finding_kind` | `"Danger"`, `"Secret"`, `"Claim"` or `"Loop"` |
| `level` | `"Danger"`, `"Caution"` or `"Info"` |
| `text`, `detail` | what to show (never the secret itself); more |
| `call_id?` | the call it is about (for a claim or a secret in a prompt: the log line's `uuid`) |
| `quiet` | `true` when its rule does not notify; absent otherwise |

**`events`** is not a slice of the list above but is asked for the same way. Each event
is one fact from the log:

```json
{"kind": "AssistantText", "turn": 1, "seq": 6, "ts": "2026-11-24T10:00:02.200Z",
 "sidechain": false, "uuid": "00000000-0000-4000-8000-000000000004",
 "text": "Let me fix the greeting.", "final": false, "is_error": false,
 "model": "claude-opus-5-5"}
```

Every event has `kind`, `turn`, `seq`, `ts` (may be `null`), `sidechain` (from a
subagent) and `uuid` (the log line's, may be `null`); the rest depends on `kind`:
`UserPrompt`, `AssistantText`, `Thinking`, `ToolCall`, `ToolResult`, `TodoUpdate`,
`BackgroundStart`, `BackgroundEvent`, `Usage`, `CostState`, `ContextInfo`, `Notice`,
`Compaction`, `Finding`. Their fields are in [SPEC.md, Appendix
A](SPEC.md#appendix-a--events), as Rust types: an `Option` is a value or `null`, and a
field named `kind` there is `<variant>_kind` here (`notice_kind`, `context_kind`,
`background_kind`, `finding_kind`).

**`status`** is Claude's state: `{state, detail?, since?, doing}`. `state` is `working`,
`your_turn`, `needs_approval`, `needs_input` or `not_running`; `since` is a time in
milliseconds; `doing` is a short text of what Claude is doing, or empty.

Two names a built-in pane may list are refused in a user pane's manifest: `session`
(every pane has `pane.session` already) and `system`.

## The bridge

Messages are objects with `ccvista: 1` and a `type`. The page talks to `parent` with
`postMessage(message, "*")` and listens for `message` events.

From the page:

| type | fields | |
|---|---|---|
| `hello` | | send it once loaded; the board answers with `init`. Two a second are answered; a further one is left out |
| `pong` | | answer every `ping` (every 5 s). Any message from the page counts as a sign of life; when none came for more than 10 s at a ping, so after 10 to 15 s of silence, the frame shows "failed · reload" |
| `select` | `sel: {turn, seq?, call?, file?}` | select something in every pane; other fields are dropped, so is a `call` or a `file` over 4,096 characters, and a `turn` that is not a whole number from 0 drops the message. Fifty a second are taken; a further one is left out |
| `copy` | `req?`, `text` | copy to the clipboard: three a second, 1,048,576 characters at most, and only from the pane focused on the board or a frame that has the keyboard focus. With a `req` it is answered by `reply`: `true` when the board took the text (whether the clipboard did is not told: the board's notice then reads "not copied"), or `error`. Without a `req` there is no answer either way |
| `found` | `found: {index, total}` or `null` | the filter box's counter ("3 matches" with `index` -1, "1 of 3" with an `index` from 0); a user pane counts, it does not step. Fifty a second are taken; a further one is left out |
| `history` | `req`, `turn` | the events of one turn, for any pane; answered by `reply` (an empty list when there are none, or no answer came in 10 s). Four open per frame; a further one is answered at once with `error` |
| `query` | `req`, `sql`, `params?`, `limit?` | read-only SQL (needs `permissions.query`, accepted); `req` a whole number from 0; answered by `reply` with `{columns, rows}`, or with `error`. Four open per frame; a further one is answered at once with `error`. The replies may come in another order than the requests. The limits are under [The SDK](#the-sdk) |
| `settings.get` | `req`, `key?` | this pane's own settings (one key, or all); a key the pane never set has no `value`. Twenty a second per frame; a further one is answered with `error` |
| `settings.set` | `req`, `key`, `value` | 64 KB in all, per pane id; ten a second per frame; answered by `reply` with `true`, or with `error` |

A message of a type the board does not know gets no answer at all. Nor does a `query`
sent while the board has no connection to the server, or a request whose frame the
board has remade before the answer came. The bridge itself has no time limit on an
answer: the SDK's 30 s is the SDK's, so a pane without it sets its own timer.

The `error` texts the board itself gives (a failed query's comes from the server):
"too many history requests at once (4 at most)", "too many queries at once (4 at
most)", "too many copy in one second (3 at most)", "copy takes 1,048,576 characters at
most", "too many settings.get in one second (20 at most)", "too many settings.set in
one second (10 at most)", "a pane's settings hold 64 KB at most" (these seven come with
`limit`, the name of the message the limit is of), "copy needs a text", "copy is taken only from the focused pane (click in
the pane first)", "this pane may not query
the database (permissions.query)", "query needs a whole-number req", "settings.set
needs a key", "settings.set needs a value JSON can hold".

From the board:

| type | fields | |
|---|---|---|
| `init` | `pane`, `props`, `slices`, `events`, `status`, `session` | the answer to `hello`: `slices` has the manifest's names (`null` for one not there), `events` is empty unless `slices` has `events`, `status` and `session` are always there. When the session changes the board makes a new frame, so a page gets one `init`; should a second one come, start over from it (the SDK does, and calls every listener: `onEvents` then gets all the events, not only new ones) |
| `props` | `props: {mode, size: {w, h}, visible, focused, zoomed, selection, filter, atLatest}` | when any changes (`size`: the pane's CSS px, title row included; `atLatest`: the board is not paused (the board's, not the pane's: one place in time, owner's note 38; a manifest with `"timeline": false` says the pane shows one current state, so a selection elsewhere never pauses the board for it), `following` before SDK 0.2.0; `selection.soft`: the board's place, set by a user's scroll in a reading pane rather than a click, since SDK 0.2.1) |
| `slice` | `name`, `value` | a slice whenever it changes: a list slice as `{entries: [...], ...its other fields}`, the others as they are |
| `events` | `events` | new events (when `slices` has `events`) |
| `status` | `status` | Claude's state when it changes (only when `slices` has `status`; `init` has it for every pane) |
| `reply` | `req`, `value?`, `error?`, `limit?` | the answer to `history`, `query`, `settings.*` and a `copy` that had a `req`; `limit` with an `error` that is one of the board's limits: `copy`, `history`, `query`, `settings.get` or `settings.set`. One frame is sent twenty errors a second at most: a request refused after those gets no reply |
| `ping` | | answer with `pong` |

A minimal pane, without the SDK: a folder with this `manifest.json`

```json
{"id": "turn-count", "title": "Turn count", "kind": "passive", "slices": ["turns"],
 "version": "1.0.0", "tileThreshold": {"w": 200, "h": 100},
 "permissions": {"query": false, "network": []}}
```

and this `index.html` (a slice the board has nothing of yet is `null`, as `turns` is
right after the board connects):

```html
<!doctype html><meta charset="utf-8">
<div id="out">waiting</div>
<script>
const count = (turns) => `${turns?.entries.length ?? 0} turns`;
addEventListener("message", (e) => {
  const m = e.data;
  if (!m || m.ccvista !== 1) return;
  if (m.type === "ping") parent.postMessage({ccvista: 1, type: "pong"}, "*");
  if (m.type === "init") out.textContent = count(m.slices.turns);
  if (m.type === "slice" && m.name === "turns") out.textContent = count(m.value);
});
parent.postMessage({ccvista: 1, type: "hello"}, "*");
</script>
```

## When it does not work

**Look in the browser's console.** Run the pane with `ccvista panes dev`: the board is
then a tab of your browser, and the browser's developer tools show the pane's frame
with the rest. An error thrown by your script, a file that was not found and every
refusal by the policy are printed there; a refusal names the directive (`connect-src`,
`script-src`…), which [What does not work in a pane](#what-does-not-work-in-a-pane)
explains. In the desktop app the inspector exists only in a development build (`make
dev`, then right-click → Inspect), so use `panes dev`. Nothing a pane prints reaches
CCVista's debug log.

**"`<id>` failed · reload"** over the pane means one of two things, and neither is "your
script threw":

- The board heard nothing from the page for more than 10 s. The SDK answers the board's
  pings by itself once `connect()` ran, so this is a page that did not load (the pane
  was removed while the board was open), a script that failed before `connect()`, a script stuck in a loop, or a pane
  without the SDK that does not send `pong`.
- The frame loaded a second page: the pane changed its own `location`, followed a link,
  or reloaded itself. The board then stops talking to it for good.

The button makes a new frame on the pane's page. An error thrown later, inside a
listener or a `render` function, does not show it: only the console says what went
wrong.

**"waiting for the board…" for ever.** `connect()` resolves when the board answers its
`hello`. A page opened by itself (the file, or its address in a tab) has no board above
it: `connect()` rejects at once with "this page is not inside the CCVista board: open
the pane through `ccvista panes dev <its folder>`". The tutorial's page does not catch
the rejection, so it goes on reading "waiting for the board…": catch it to show the
message in the page. Open the pane through `ccvista panes dev`. (Inside a frame
`connect()` still has no time limit; the 30 s is for the calls made after it.)

**A call rejects.**

- "no answer from the board after 30 s": the board got the message and sent nothing
  back. A `query` asked while the board had lost its server; a message the board could
  not read.
- "too many history requests at once (4 at most)", "too many queries at once (4 at
  most)", "too many settings.set in one second (10 at most)", "too many settings.get in
  one second (20 at most)", "too many copy in one second (3 at most)": wait for the
  earlier answers, or ask less often. Each is a `LimitError`.
- "busy: too many queries are running, ask again in a moment": eight queries of every
  pane and window were running on the server, or four of this pane; ask again.
- "string or blob too big": the statement built a value over 1 MiB, or read a stored
  text that long: select the row's other columns.
- "copy is taken only from the focused pane (click in the pane first)": the pane called
  `copy` while the user was in another pane.
- "the answer is larger than 8 MB: ask for fewer rows or shorter values": select fewer
  columns, a smaller `limit`, or `substr(…)` of a long text (one of 1 MiB at most).
- "settings.set needs a value JSON can hold": the value holds a BigInt or itself.

**The board says "not copied".** The browser refused the clipboard: the window was not
focused. The pane's `copy` still resolved: the board took the text.

**No data.**

- A slice that is `null`: the board does not have it yet, or it has no session
  (`pane.session` is `null`: `panes dev` was run in a folder Claude Code has no session
  in). A slice that is not in the manifest's `slices` is not in `pane.slices` at all. A
  misspelt name (`"turn"` for `"turns"`) is refused at install and by `panes dev`.
- `pane.events` empty: `events` is not in `slices`.
- `pane.status` never changes: `status` is not in `slices`.
- A query with fewer rows than expected: 50 unless you pass a limit. No rows at all:
  the session tables have rows only for sessions that were recorded.
- "this pane may not query the database (permissions.query)": the manifest does not ask
  or the question was answered no at install (or there was no terminal).

**The pane is not in the menu.** The board was open when you installed: reload it. Or
`entry` was a symbolic link. Or an earlier CCVista installed it and its manifest no
longer passes: under a built-in pane's id (the board leaves it out), or with a slice
name or a `tileThreshold` that is now refused (`panes list` does not have it either):
install a corrected folder.

**A change does not show.** For an installed pane, run `panes install` again and reload
the board: the board runs the copy, not your folder. In `panes dev` a saved file,
`manifest.json` too, shows at the `reloaded` line; a `manifest.json` with an error in
it prints the error instead and reloads nothing.

**The board's keys stopped.** The pane's page has the keyboard: click the pane's title
row.
