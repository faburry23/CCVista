# Example panes

Your own panes, built with `@ccvista/pane-sdk` (docs/USER_PANES.md):

| folder | what it shows |
|---|---|
| `letter-count` | how often Claude wrote "a": the total small, a bar per turn large (events) |
| `letter-count-sql` | the same count from the database with read-only SQL (`query`; recording on). It reads the `answers` table, final answers only, so an API error's text is not counted as it is from events. It asks for 1,000 rows, the most a query gives (50 when no limit is passed) |
| `clock` | an active pane: the board removes it while it is hidden and loads it again when it shows, so its ticks and its list start again each time; it lists what the board tells it |
| `plot` | the built-in plot pane rebuilt as a user pane (id `plot-user`, since `plot` is the built-in's): a series from the turns and cost slices, the pick kept in its settings |

Each needs the SDK in its folder first (`make examples` installs the SDK's own
packages, builds it and copies it in). From the repository's root:

```
make examples
ccvista panes install examples/panes/letter-count
ccvista panes install examples/panes/letter-count-sql   # asks about the database
ccvista panes install examples/panes/clock
ccvista panes install examples/panes/plot
```

Reload a board that was already open. Then on the board: `Ctrl+p` → Change pane to… →
the pane's title (typing its id finds it too). While you change one:
`ccvista panes dev examples/panes/clock`.
