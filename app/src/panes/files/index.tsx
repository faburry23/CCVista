// Files (Appendix D; the reference's files pane): the project tree, marked with what
// Claude did to each file this session: ✎N edited N times, + created, $N changed by
// commands, r read. At any size (additions 9.1): the tree (t: touched files only) and,
// for the file picked (a click, or the arrows and Enter: the pane opens on the list with
// none open, issue 8), a preview read from the project folder, or (v) its changes this
// session, or (h) its versions; y copies @path, Y the full path. The server lists and
// reads the folder only while asked.
import { useEffect, useMemo, useRef, useState } from "react";

import { Marked, useFindCount } from "../../lib/find";
import { hint } from "../../lib/keys";
import { openInEditor } from "../../lib/editor";
import { OpenMenu, useFileDiff } from "../../lib/OpenMenu";
import { usePaneKey } from "../../lib/paneKeys";
import { VirtualList } from "../../lib/VirtualList";
import { useBoardApi } from "../../shell/context";
import { useEntries } from "../../lib/slice";
import { useBoard } from "../../store/store";
import { useUi } from "../../store/ui";
import { definePane } from "../definePane";
import type { PaneManifest, PaneProps } from "../types";
import type { DiffEntry } from "../diffs";
import { useSub, useSubName } from "../../store/sub";

export interface FileVersion {
  turn: number;
  seq: number;
  call_id: string;
  kind: string;
  added: number;
  removed: number;
  user_modified: boolean;
}
export interface Touched {
  path: string;
  reads: number;
  edits: number;
  by_command: number;
  created: boolean;
  last_seq: number;
  last_turn: number;
  versions: FileVersion[];
}

const manifest: PaneManifest = {
  filter: true,
  timeline: false,
  id: "files",
  title: "Files",
  kind: "passive",
  slices: ["files", "diffs", "session"],
  tile: false,
};

const useFiles = () => useEntries<Touched>("files");
const changed = (f: Touched) => f.edits + f.by_command > 0 || f.created;

/** "✎2 + $1 r": what Claude did to the file. */
export function marks(f: Touched): string {
  const out: string[] = [];
  if (f.edits) out.push(`✎${f.edits}`);
  if (f.created) out.push("+");
  if (f.by_command) out.push(`$${f.by_command}`);
  if (f.reads && !changed(f)) out.push("r");
  return out.join(" ");
}

function rel(path: string, root: string): string {
  const r = root.replace(/\/+$/, "");
  return r && path.startsWith(r + "/") ? path.slice(r.length + 1) : path;
}

function Counters() {
  const files = useFiles();
  const n = files.filter(changed).length;
  return n ? <span>{n} changed</span> : null;
}

function Changes({ path }: { path: string }) {
  const diffs = useEntries<DiffEntry>("diffs");
  const mine = diffs.filter((d) => d.files.some((f) => f.path === path));
  if (mine.length === 0)
    return <div className="dim">no changes this session (only read)</div>;
  return (
    <div className="file-changes">
      {mine.map((d) =>
        d.files
          .filter((f) => f.path === path)
          .map((f, i) => (
            <div key={`${d.call_id}:${i}`} className="file-change">
              <div className="dim">
                turn {d.turn} · {f.kind}{" "}
                <span className="diff-plus">+{f.added}</span>{" "}
                <span className="diff-minus">−{f.removed}</span>
                {d.failed ? (
                  <span className="status-error"> ✗ not applied</span>
                ) : null}
              </div>
              <div className="diff-lines">
                {f.content != null && f.hunks.length === 0
                  ? f.content
                      .replace(/\n$/, "")
                      .split("\n")
                      .map((l, j) => (
                        <div key={j} className="dl add">
                          + {l}
                        </div>
                      ))
                  : f.hunks.flatMap((h, hi) => [
                      <div key={`h${hi}`} className="dl hunk">
                        @@ -{h.old_start} +{h.new_start} @@
                      </div>,
                      ...h.lines.map((l, li) => (
                        <div
                          key={`${hi}.${li}`}
                          className={`dl ${l[0] === "+" ? "add" : l[0] === "-" ? "del" : "ctx"}`}
                        >
                          {l}
                        </div>
                      )),
                    ])}
              </div>
            </div>
          )),
      )}
    </div>
  );
}

function Versions({
  f,
  onSelect,
}: {
  f: Touched;
  onSelect(turn: number): void;
}) {
  return (
    <div className="file-versions">
      <strong>versions this session ({f.versions.length})</strong>
      {f.versions.map((v, i) => (
        <div
          key={v.call_id + i}
          className="file-version"
          onClick={() => onSelect(v.turn)}
        >
          {i + 1}. turn {v.turn} · {v.kind}{" "}
          <span className="diff-plus">+{v.added}</span>{" "}
          <span className="diff-minus">−{v.removed}</span>
          {v.user_modified ? (
            <span className="status-input"> ✎ you changed it after</span>
          ) : null}
        </div>
      ))}
    </div>
  );
}

/** One row of the tree: a folder or a file (with what Claude did to it, if anything). */
interface Row {
  kind: "dir" | "file";
  path: string;
  label: string;
  depth: number;
  touch?: Touched;
}

/** The tree as rows, folders before their files, sorted by name. */
export function rows(
  paths: string[],
  root: string,
  touched: Map<string, Touched>,
): Row[] {
  const out: Row[] = [];
  const seen = new Set<string>();
  const sorted = [...paths].sort((a, b) =>
    rel(a, root).localeCompare(rel(b, root)),
  );
  for (const p of sorted) {
    const parts = rel(p, root).split("/");
    for (let i = 1; i < parts.length; i++) {
      const dir = parts.slice(0, i).join("/");
      if (!seen.has(dir)) {
        seen.add(dir);
        out.push({
          kind: "dir",
          path: dir,
          label: `${parts[i - 1]}/`,
          depth: i - 1,
        });
      }
    }
    out.push({
      kind: "file",
      path: p,
      label: parts[parts.length - 1],
      depth: parts.length - 1,
      touch: touched.get(p),
    });
  }
  return out;
}

/** The project's files, asked for while the pane is on screen and after changes. */
function useProject(
  visible: boolean,
): { root: string; paths: string[]; truncated: boolean } | null {
  const api = useBoardApi();
  const sub = useSubName();
  const project = useSub((s) => s.project);
  const connected = useBoard((s) => s.connection === "open");
  const session = useSub((s) => s.session?.id ?? null);
  const files = useFiles();
  const changes = files.filter(changed).length;
  // the first listing at once; one more when the number of changed files moved, two
  // seconds after it last moved (changes.md B10: a new file touched was a full walk of
  // the project, per file)
  const listed = useRef<{ session: string; changes: number } | null>(null);
  useEffect(() => {
    if (!(visible && connected && session)) return;
    const ask = () => {
      listed.current = { session, changes };
      api.send({ type: "project_files", sub });
    };
    const last = listed.current;
    if (!last || last.session !== session) {
      ask();
      return;
    }
    if (last.changes === changes) return;
    const t = setTimeout(ask, 2000);
    return () => clearTimeout(t);
  }, [api, sub, visible, connected, session, changes]);
  return project;
}

function Preview({ path, visible }: { path: string; visible: boolean }) {
  const api = useBoardApi();
  const sub = useSubName();
  const newest = useSub((s) => s.file);
  // the board holds the newest answer only: a second files pane's answer replaced this
  // one's, and this pane stayed on "reading…" (issue 39). The last answer for this
  // pane's own file is kept here
  const [kept, setKept] = useState<typeof newest>(null);
  useEffect(() => {
    if (newest?.path === path) setKept(newest);
  }, [newest, path]);
  const file = newest?.path === path ? newest : kept;
  const version = useFiles().find((f) => f.path === path)?.versions.length ?? 0;
  useEffect(() => {
    if (visible) api.send({ type: "file_read", sub, path });
  }, [api, sub, path, visible, version]);
  if (!file || file.path !== path) return <div className="dim">reading…</div>;
  return (
    <>
      {file.note ? <div className="dim">{file.note}</div> : null}
      {file.content != null ? (
        <pre className="file-preview">{file.content}</pre>
      ) : null}
    </>
  );
}

function Full(props: PaneProps) {
  const sub = useSubName();
  const touchedList = useFiles();
  const touched = useMemo(
    () => new Map(touchedList.map((f) => [f.path, f])),
    [touchedList],
  );
  const sessionRoot = useSub((s) => s.session?.cwd ?? "");
  const project = useProject(props.visible);
  const root = project?.root ?? sessionRoot;
  const [touchedOnly, setTouchedOnly] = useState(false);
  const [view, setView] = useState<"file" | "changes" | "versions">("file");
  const [picked, setPicked] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);
  // a selection made elsewhere selects the file the clicked entry was about (additions 1.3)
  const sel = props.selection;
  useEffect(() => {
    if (!sel || sel.src === "files") return;
    const hit =
      (sel.file && touched.has(sel.file) ? sel.file : null) ??
      touchedList.find((f) =>
        f.versions.some(
          (v) => (sel.call && v.call_id === sel.call) || v.seq === sel.seq,
        ),
      )?.path ??
      touchedList.find((f) => sel.seq != null && f.last_seq === sel.seq)?.path;
    if (hit) setPicked(hit);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sel]);
  const keys = useUi((s) => s.keys);
  usePaneKey("files_touched", () => setTouchedOnly((v) => !v));
  usePaneKey("files_view", () =>
    setView((v) => (v === "file" ? "changes" : "file")),
  );
  usePaneKey("files_history", () =>
    setView((v) => (v === "versions" ? "file" : "versions")),
  );
  const filter = props.filter.toLowerCase();
  const paths = useMemo(() => {
    const all = new Set([...(project?.paths ?? []), ...touched.keys()]);
    return [...all].filter(
      (p) =>
        (!touchedOnly || touched.has(p)) &&
        (!filter || p.toLowerCase().includes(filter)),
    );
  }, [project, touched, touchedOnly, filter]);
  const list = useMemo(
    () => rows(paths, root, touched),
    [paths, root, touched],
  );
  // 9.9b: the filter box counts the matches in the tree's names, which the rows mark (the
  // filter tests the whole paths; review PAN-6)
  const labels = useMemo(() => list.map((r) => r.label), [list]);
  useFindCount(labels, props);
  // the pane opens on the list: no file is open until one is picked (issue 8; it used
  // to open the last file Claude touched). The arrows move a mark over the files, Enter
  // opens the marked one, as a click does
  const [mark, setMark] = useState<string | null>(null);
  const opened = picked;
  const current = mark ?? picked;
  const currentTouch = opened ? touched.get(opened) : undefined;
  const fileRows = useMemo(
    () =>
      list.flatMap((r, i) => (r.kind === "file" ? [{ path: r.path, i }] : [])),
    [list],
  );
  const step = (by: 1 | -1) => {
    if (fileRows.length === 0) return;
    const at = fileRows.findIndex((r) => r.path === current);
    const next =
      at < 0
        ? by === 1
          ? 0
          : fileRows.length - 1
        : Math.min(fileRows.length - 1, Math.max(0, at + by));
    setMark(fileRows[next].path);
  };
  usePaneKey("next_entry", () => step(1));
  usePaneKey("prev_entry", () => step(-1));
  const markedRow = fileRows.find((r) => r.path === mark)?.i ?? null;
  // the other panes show a file's last change (diffs: every change of it): a click, or g
  // on the file the pane is on (additions 1.3; review PAN-20)
  const showChange = (path: string) => {
    const touch = touched.get(path);
    const last = touch?.versions[touch.versions.length - 1];
    if (touch)
      props.select({
        turn: last?.turn ?? touch.last_turn,
        file: path,
        call: last?.call_id ?? null,
      });
    props.pause();
  };
  const open = (path: string) => {
    setMark(null);
    setPicked(path);
    showChange(path);
  };
  // only a mark the list shows: one filtered out (t, the filter) has no row to see, and
  // Enter opened it all the same (issue 39)
  usePaneKey("expand", () => mark && markedRow != null && open(mark));
  // y, Y, g and Ctrl+o likewise (issue 39): the mark while the list shows it, else the
  // open file, which the detail still shows; never a mark with no row. `current` stays
  // the arrows' own: the mark is where it was when its row is back
  const target = (markedRow != null ? mark : null) ?? picked;
  usePaneKey("sync", () => target && showChange(target));
  // phase 9.4b, note 11: the file at its first line, or the session's diff of it, picked
  // in a menu at the file
  const api = useBoardApi();
  const askDiff = useFileDiff();
  const [choosing, setChoosing] = useState<string | null>(null);
  // its menu is drawn at the file's row: with no row it waited and came up when the row
  // was back
  usePaneKey(
    "open_editor",
    () =>
      target && fileRows.some((r) => r.path === target) && setChoosing(target),
  );
  const menuFor = (path: string) =>
    choosing === path ? (
      <OpenMenu
        onClose={() => setChoosing(null)}
        choices={[
          {
            label: "Open the file",
            run: () => openInEditor(api, path, 1, sub),
          },
          {
            label: "Diff of the session's changes to this file",
            run: () => askDiff(path, "session"),
          },
        ]}
      />
    ) : null;
  usePaneKey("copy", () => {
    if (!target) return;
    props.copy(`@${rel(target, root)}`);
    setCopied(target);
  });
  usePaneKey("copy_more", () => {
    if (!target) return;
    props.copy(target);
    setCopied(target);
  });
  return (
    <div className="files-full">
      <div className="dim">
        {touchedOnly
          ? "touched files · t for all"
          : "project · t for touched only"}
        {" · "}
        {view === "file"
          ? "file · v for changes"
          : view === "changes"
            ? "changes · v for file"
            : "versions · h to leave"}
        {` · double-click or ${hint("copy_more", keys)} copies the path, ${hint("copy", keys)} @path`}
        {project?.truncated ? " · the list stops at 20,000 files" : ""}
      </div>
      <div className="files-split">
        <div className="files-tree">
          <VirtualList
            items={list}
            keyOf={(r) => `${r.kind}:${r.path}`}
            atLatest={false}
            dividerAt={null}
            onScrollUp={() => {}}
            onBottom={() => {}}
            estimate={20}
            reveal={markedRow}
            revealKey={mark}
            revealAlign="auto"
            render={(r) =>
              r.kind === "dir" ? (
                <div
                  className="dim files-dir"
                  style={{ paddingLeft: r.depth * 12 }}
                >
                  <Marked text={r.label} />
                </div>
              ) : (
                <div
                  className={`files-file${opened === r.path ? " selected" : ""}${mark === r.path ? " at" : ""}${r.touch ? "" : " untouched"}`}
                  data-path={r.path}
                  style={{ paddingLeft: r.depth * 12 }}
                  onClick={() => open(r.path)}
                  onDoubleClick={() => {
                    props.copy(r.path);
                    setCopied(r.path);
                  }}
                  title="double-click copies the full path"
                >
                  <Marked text={r.label} />
                  {r.touch ? (
                    <span className="c-edit"> {marks(r.touch)}</span>
                  ) : null}
                  {menuFor(r.path)}
                </div>
              )
            }
          />
        </div>
        <div className="files-detail">
          {opened ? (
            <>
              <div>
                <strong>{rel(opened, root)}</strong>
                {copied === opened ? (
                  <span className="dim"> · path copied</span>
                ) : null}
              </div>
              {view === "versions" ? (
                currentTouch ? (
                  <Versions
                    f={currentTouch}
                    onSelect={(turn) => props.select({ turn, file: opened })}
                  />
                ) : (
                  <div className="dim">
                    no versions: Claude did not change it this session
                  </div>
                )
              ) : view === "changes" ? (
                <Changes path={opened} />
              ) : (
                <Preview path={opened} visible={props.visible} />
              )}
            </>
          ) : (
            <div className="dim">
              pick a file: click it, or {hint("next_entry", keys)} /{" "}
              {hint("prev_entry", keys)} and {hint("expand", keys)}
              {copied && copied === mark ? " · path copied" : ""}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default definePane({ manifest, Full, Counters });
