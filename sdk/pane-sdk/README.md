# @ccboard/pane-sdk

The small library a ccboard pane of your own talks to the board with. A user pane is a
web page in a sandboxed frame; it cannot reach the board, only send it messages and get
messages back. The SDK does that for you: it says hello, waits for the board's first
data, answers the board's pings, keeps the data current, and gives you calls to select a
turn, copy text, read an older turn, query the database and keep settings.

It is one ES module with no dependencies (`dist/index.js`, about 8 KB) and its types
(`dist/index.d.ts`). This is version 0.4.0.

The full guide is [docs/USER_PANES.md](../../docs/USER_PANES.md): a tutorial, the
manifest, installing, what the sandbox allows, every slice's fields, the messages under
the SDK, and what to do when a pane does not work.

## Getting it

There is no package to download: nothing in this repository publishes the SDK, and
`dist/` is not kept in git. Build it from a copy of the repository, with Node 22 and
pnpm 9. From the repository's root:

```
git clone https://github.com/faburry23/ccboard
cd ccboard
pnpm -C sdk/pane-sdk install
pnpm -C sdk/pane-sdk build
```

That writes `sdk/pane-sdk/dist/index.js` and `sdk/pane-sdk/dist/index.d.ts`. Copy them
into your pane's folder:

```
cp sdk/pane-sdk/dist/index.js   my-pane/pane-sdk.js
cp sdk/pane-sdk/dist/index.d.ts my-pane/pane-sdk.d.ts    # only for TypeScript
```

The copy must be among the pane's own files: a pane's page can load scripts only from
the ccboard server, never from another site. A pane keeps the copy it was installed
with; to take a newer SDK, build again, copy again and install the pane again.

To run a pane you also need the `ccboard` command, built from the same copy of the
repository: [README, "Without the desktop app"](../../README.md#without-the-desktop-app).

## From plain JavaScript

The page loads your script as a module, and the script imports the copy beside it:

```html
<script type="module" src="main.js"></script>
```

```js
import { connect, render } from "./pane-sdk.js";
```

Nothing is built. [The tutorial](../../docs/USER_PANES.md#tutorial-a-letter-counter) is
written this way.

## From TypeScript

Keep `pane-sdk.d.ts` beside `pane-sdk.js`, under the same name: TypeScript then finds
the types for `"./pane-sdk.js"` by itself.

```ts
// my-pane/main.ts
import { connect, type ListSlice, type Pane } from "./pane-sdk.js";

const pane: Pane = await connect();
const turns = pane.slices.turns as ListSlice | null;
document.body.textContent = `${turns?.entries.length ?? 0} turns`;
```

Compile it to a module next to the SDK; the import stays as it is written:

```
tsc --target ES2022 --module ESNext --moduleResolution bundler --lib ES2022,DOM --strict my-pane/main.ts
```

That writes `my-pane/main.js`, which `index.html` loads. (`tsc` is TypeScript's own
command; after the install above the repository has one at
`sdk/pane-sdk/node_modules/.bin/tsc`.) With a bundler instead, import
the SDK the same way and let it put everything in one file: the result must be inside
the pane's folder, and the pane needs no `pane-sdk.js` then.

`pane.slices` is typed `Record<string, unknown>`: say what you expect with `as`. A list
slice is a `ListSlice` (`{entries: [...]}` and its other fields); the fields of each
slice are listed in docs/USER_PANES.md, "The slices and their fields".

## The API

`connect()` returns a promise of a `Pane`; `render()` draws it.

| | |
|---|---|
| `connect(channel?, options?)` | Says hello to the board and resolves with the `Pane` when the board has answered. Outside the board (the page opened by itself, so it is its own parent) it rejects at once: "this page is not inside the ccboard board: open the pane through `ccboard panes dev <its folder>`". `channel` is for tests: an object with `post(message)` and `listen(handler)` in place of the page's own `postMessage`. `options` is `{timeout}`: how long each call of this pane waits for the board's answer, in ms; 30,000 (`ASK_MS`) when left out |
| `pane.id` | The pane's id |
| `pane.props` | `{mode, size: {w, h}, visible, focused, zoomed, selection, filter, atLatest}`: `mode` is `"tile"` or `"full"`; `size` is the pane's rectangle in CSS px, title row included; `selection` is what is selected on the board, or `null`; `filter` is the text in the filter box for this pane; `atLatest` is false while the board is paused |
| `pane.slices` | The slices the manifest lists, by name, as they are now. `null` for one the board does not have yet (a name the board does not know is refused at install) |
| `pane.events` | The session's events, the last 5,000 (`EVENTS_MAX`). Empty unless the manifest's `slices` has `events` |
| `pane.status` | Claude's state: `{state, detail, since, doing}` or `null`. Kept current only when `slices` has `status`; otherwise it stays as it was at the start |
| `pane.session` | `{id, path, cwd, project, title, started}` or `null`, as it was at the start |
| `pane.onProps(cb)` | Called with the props when any changes |
| `pane.onSlice(name, cb)` | Called with that slice's new value, or `null` while the board does not have it: the callback's type is `(value: T \| null) => void` |
| `pane.onEvents(cb)` | Called with the new events only |
| `pane.onStatus(cb)` | Called with the new status |
| `pane.onChange(cb)` | Called after any of those. Each `on…` returns a function that unsubscribes |
| `pane.select({turn, seq?, call?, file?})` | Selects in every pane of the board. The type (`Selected`) takes these four and nothing else, as the board does. A `call` or a `file` over 4,096 characters is left out. Returns nothing. Fifty a second are taken; a further one is left out |
| `pane.copy(text)` | A promise (since 0.4.0): asks the board to copy the text to the clipboard, and resolves when the board took it. Whether the clipboard did, the pane is not told; the board's notice tells the user ("not copied" when it did not). Rejects with a `LimitError` past three a second or 1,048,576 characters, and with a plain `Error` when the pane is not the focused one ("copy is taken only from the focused pane (click in the pane first)"). It returned nothing before: catch the promise. On a ccboard 0.2.0 board it rejects after 30 s although the text was copied |
| `pane.found({index, total})` | The filter box's counter for `props.filter`: `index` -1 reads "3 matches", an index from 0 reads "1 of 3"; `null` for no counter. Fifty a second are taken |
| `pane.history(turn)` | A promise of one turn's events, for a turn `pane.events` no longer has. Four open at once; a fifth rejects with a `LimitError` |
| `pane.query(sql, params?, limit?)` | A promise of `{columns, rows}` from read-only SQL on ccboard's database. Needs `permissions.query` in the manifest, accepted at install; rejects with the error's text otherwise. `params` is text or numbers (`(string \| number)[]`), each bound as text: against a column of numbers (`turn = ?`) it matches; against an expression write `CAST(? AS INTEGER)`. 50 rows unless `limit` says more, 1,000 at most; an answer of 8 MiB as JSON at most, no value over 1 MiB built or read on the way (a stored text that long cannot be read), a statement of 8 KiB and 680 steps of SQLite's program, 64 columns and ten `LIKE` or `GLOB` (patterns of 100 bytes) at most; four open at once (a fifth rejects with a `LimitError`); the server runs eight pane queries at once, four of one pane at most, and answers one more "busy: too many queries are running, ask again in a moment" |
| `pane.settings.get(key)`, `.all()`, `.set(key, value)` | Promises. The pane's own settings: JSON values, 64 KB in all, kept by ccboard for the pane's id. `get` and `all` reject past twenty calls a second together; `set` rejects for a value JSON cannot hold, past ten calls a second and past the 64 KB. The three limits reject with a `LimitError` |
| `render(pane, {tile, full}, root)` | Calls `tile(root, pane)` or `full(root, pane)` by `props.mode` at once, and again after a change: once for a burst of messages, in a task of its own after them (`setTimeout(…, 0)`). It empties `root` when the mode changes. It returns a function that stops it, a draw that was waiting included, with `.redraw()` on it for when your own data changed |

The types `Pane`, `Props`, `Selection`, `Selected`, `BoardEvent`, `Status`, `SessionInfo`,
`ListSlice`, `Rows`, `Channel`, `ConnectOptions`, `Views`, `Rendering`, `LiveState` and
`Limit` are exported, the class `LimitError`, and the numbers `EVENTS_MAX` and `ASK_MS`.

**A call the board does not answer rejects.** `copy`, `history`, `query` and the
`settings` calls wait `ASK_MS` (30 s) and then reject with "no answer from the board after 30 s";
an answer that comes later is ignored. For another wait:

```js
const pane = await connect(undefined, { timeout: 60000 }); // the page's own channel, 60 s
```

`connect()` itself has no time limit inside the board's frame. Two `connect()` calls
in one page, from one copy of the SDK, number their requests together, so a reply
settles the call that asked. The board also refuses a frame that asks too
much at once: four open `history`, four open `query`, three `copy` a second, twenty
`settings.get` a second, ten `settings.set` a second. Such a call rejects with a
`LimitError`: its `limit` names the call (`"copy"`, `"history"`, `"query"`,
`"settings.get"`, `"settings.set"`), its `message` is the board's sentence ("too many
copy in one second (3 at most)"). `select` and `found` past fifty a second are left
out, with no error. One frame is sent twenty errors a second at most: a call refused
after those rejects after `ASK_MS` with "no answer from the board".

[The SDK](../../docs/USER_PANES.md#the-sdk) in the guide says what each call does in
full: the query's limits, the errors' texts, what `history` gives when there is
nothing, what a pane receives whatever its manifest lists.

## A minimal pane

Three files and the SDK's copy, in one folder.

`manifest.json`:

```json
{ "id": "turn-count", "title": "Turn count", "slices": ["turns", "status"] }
```

`index.html`:

```html
<!doctype html>
<meta charset="utf-8" />
<body style="font: 13px system-ui; color: #c9d1d9; background: #0e1116">
<div id="root">waiting for the board…</div>
<script type="module" src="main.js"></script>
```

`main.js`:

```js
import { connect } from "./pane-sdk.js";

const root = document.getElementById("root");
const pane = await connect();
const draw = () => {
  const turns = pane.slices.turns?.entries ?? [];
  root.textContent = `${turns.length} turns · Claude: ${pane.status?.state ?? "?"}`;
};
draw();
pane.onChange(draw);
```

Run it from a project folder where Claude Code has a session, then install it:

```
ccboard panes dev path/to/turn-count
ccboard panes install path/to/turn-count
```

## Working on the SDK itself

```
pnpm -C sdk/pane-sdk test     # the SDK, the tutorial and the example panes against a fake board
pnpm -C sdk/pane-sdk lint     # the types
```

The tests run the source (`src/index.ts`), not `dist/`. `test/fake.ts` is the fake board
they use; it is a good start for testing a pane of your own with `connect(channel)`.
