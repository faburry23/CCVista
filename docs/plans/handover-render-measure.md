# Board render counts (vitest + jsdom; counts, never times)

Base: dev at 10f06b1. Harness: `render-measure.test.tsx` beside this file (copy to
`app/src/panes/scale.test.tsx`, run `pnpm exec vitest run src/panes/scale.test.tsx
--testTimeout 120000 --silent=false`). jsdom has no layout, so `VirtualList` draws EVERY
row there; in the app it draws the rows on screen plus 8 each side. Row counts below are
"all rows mounted"; the per-row cost is what carries over. Row draws are counted by a spy
on `MatchCount` (one per row render), pane draws by a spy on `useNewDivider` (one per
pane render), Markdown by a spy on react-markdown's default export.

| What | Count before | Count after |
|---|---|---|
| commands, 2,000 calls: pane renders on a cost frame (a slice it does not read) | 0 | 0 (not touched) |
| commands, 2,000 calls: rows drawn again on a cost frame | 0 | 0 (not touched) |
| commands, 2,000 calls: pane renders when one call changes | 2 | 2 (left) |
| commands, 2,000 calls: rows drawn again when one call changes | 4,000 (every row, twice) | 4,000 (left) |
| commands, 2,000 calls: rows drawn again when a turn's counts change | 2,000 | 2,000 (left) |
| commands, 2,000 calls: rows drawn again on a click (selection) | 4,000 | 4,000 (left) |
| commands, 20,000-line output opened: lines drawn | 20,000 | 1,001 (the last 1,000 and the "… lines above" line) |
| commands, 20,000-line output opened: characters drawn | 208,893 | 11,039 |
| commands, 20,000-line output opened: elements in the entry | 4 (one text node holds it all) | 4 |
| commands, same, filter "line": marks | 1,000 (MARK_CAP) | 1,000 (a match in the lines left out shows the whole output; MARK_CAP) |
| commands, same: rows drawn again on a cost frame | 0 | 0 |
| diffs, 10,000-line diff collapsed: line nodes | 24 | 24 |
| diffs, 10,000-line diff opened: line nodes | 10,001 | 1,000 |
| diffs, 10,000-line diff opened: elements in the block | 20,008 | 2,007 |
| diffs, same: pane renders on a cost frame | 0 | 0 |
| diffs, same: block drawn again (all 10,001 lines rebuilt) when another call changes | 2 | 2 (left; now 1,000 lines rebuilt each, not 10,001) |
| messages, 505 prompts and answers: Markdown calls, first draw | 1,010 | 505 |
| messages: pane renders on a cost frame | 0 | 0 |
| messages: Markdown calls on a cost frame / a status frame / a calls frame | 0 / 0 / 0 | 0 / 0 / 0 |
| messages: Markdown calls when one message arrives | 1,012 | 1 |
| messages: Markdown calls when an event that is no message arrives (a tool result) | 1,012 | 0 |
| messages: Markdown calls on a click (selection) | 1,012 | 0 |

After: the three commits on top of 10f06b1 (bcf4520 Markdown, 5af96b7 diffs, d2bba1e
commands, dab45ca the diff match count). "left" = measured and not changed (see the report: a row memo needs stable
handlers, more than a small change).
