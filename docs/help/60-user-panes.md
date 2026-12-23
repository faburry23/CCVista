# Your own panes

A pane is a folder with a `manifest.json` and an `index.html`. It runs sandboxed: it gets
the session's data from the board through messages, cannot read the board or its storage,
and reaches the network only at the addresses you accept when you install it.

Every pane can read the session it is shown on. A pane that asks for the database, and
gets your yes at install, can read all of it: every recorded session, your notes and
the settings.

1. Write the folder (the tutorial has a pane that counts letters).
2. `ccboard panes dev ./my-pane` opens a board in your browser with your pane alone and
   reloads it when a file changes, `manifest.json` too. It shows the session of the
   folder you run it in, allows what the pane asks for without a question, and prints
   what that was.
3. `ccboard panes install ./my-pane`. Reload a board that was already open; then the
   pane menu ({key:pane_menu}) → Change pane to… → your pane's title.
4. `ccboard panes remove <its id>` removes it and its settings.

Install and `panes dev` refuse a folder whose `manifest.json` is wrong, and say what is:
an id one of ccboard's own panes has (`cost`, `git`…), a slice name that is not one.

The full tutorial and the API are in ccboard's source
(`https://github.com/faburry23/ccboard`): `docs/USER_PANES.md`, and
`sdk/pane-sdk/README.md` for the SDK. The SDK is built from that source; there is no
package to download.
