// Home (🏠, owner's note 35): every session as a card, in place of the panes. The running
// ones with their state, turn and cost; the ones that ended today; older ones by search.
// A click shows a session on the board. Home is a view of the board, not a screen: the
// leaves stay mounted behind it (Board.tsx), and a tab or Escape leaves it.
import { useEffect, useState, type ReactNode } from "react";

import { localDay, localTime, money, parseTs } from "../lib/format";
import { replayLabel, startReplay } from "../lib/replay";
import { nextReq } from "../lib/req";
import { copyResume } from "../lib/resume";
import { useBoard } from "../store/store";
import { hasLog, type LiveSession } from "../store/types";
import { useUi } from "../store/ui";
import { useBoardApi } from "./context";
import type { SessionRow } from "./Screens";
import { WORDS, elapsed, follow, projectOf } from "./Strip";

const leaveHome = () => useUi.setState({ home: false });

/** A running session's card: its project, state and how long, turn and cost when the
 * hub follows it; a session waiting for an answer stands out. */
function RunningCard({ r, now }: { r: LiveSession; now: number }) {
  const api = useBoardApi();
  const hidden = useBoard((s) => s.hiddenTabs.includes(r.id));
  const [icon, word] = WORDS[r.state] ?? WORDS.not_running;
  const waiting = r.state === "needs_approval" || r.state === "needs_input";
  return (
    <button
      type="button"
      className={`home-card state-${r.state}${waiting ? " waiting" : ""}`}
      data-session={r.id}
      onClick={() => {
        follow(r.id, api.send, "home");
        leaveHome();
      }}
    >
      <span className="home-project">
        {projectOf(r.cwd) || r.id.slice(0, 8)}
      </span>
      <span className="strip-state">
        {icon} {word}
        {r.since ? ` · ${elapsed(r.since, now)}` : ""}
      </span>
      {r.turns != null ? <span>turn {r.turns}</span> : null}
      {r.cost_usd != null ? <span>{money(r.cost_usd)}</span> : null}
      {r.title ? <span className="dim">{r.title}</span> : null}
      {hidden ? <span className="dim">(tab hidden)</span> : null}
    </button>
  );
}

/** An archived session's card: Open (today's only: its log is still where Claude Code
 * keeps it) and Replay. */
function ArchivedCard({ r, open }: { r: SessionRow; open: boolean }) {
  const api = useBoardApi();
  // an Ended today card says when it ended, as its place in that list goes (the start
  // of a session begun yesterday read as the day before's time, issue 39); a row
  // without that time, and an Older card, its start
  const at = (open ? parseTs(r.last_update) : null) ?? parseTs(r.started);
  const openIt = () => {
    const tabs = useBoard.getState().endedTabs;
    if (!tabs.some((t) => t.id === r.id))
      useBoard.setState({
        endedTabs: [
          ...tabs,
          {
            id: r.id,
            cwd: r.project ?? "",
            state: "not_running",
            has_log: true,
          },
        ],
      });
    follow(r.id, api.send, "home: open");
    leaveHome();
  };
  return (
    <div className="home-card ended" data-session={r.id}>
      <span className="home-project">
        {projectOf(r.project) || r.id.slice(0, 8)}
      </span>
      {at != null ? <span className="dim">{localTime(at)}</span> : null}
      {r.title ? <span>{r.title}</span> : null}
      <span>
        {r.turns} turn{r.turns === 1 ? "" : "s"}
        {r.cost != null ? ` · ${money(r.cost)}` : ""}
      </span>
      <span className="home-actions">
        {open ? (
          <button type="button" onClick={openIt}>
            Open
          </button>
        ) : null}
        <button
          type="button"
          onClick={() =>
            // everything read at once, waiting at turn 1 with its controls (issue 2)
            startReplay(
              r.id,
              0,
              api.send,
              replayLabel(r.id, r.project, r.started),
              "main",
              true,
            )
          }
        >
          Replay
        </button>
        {open ? (
          <button
            type="button"
            onClick={() => copyResume(r.project ?? "", r.id, api.copy)}
          >
            Copy resume command
          </button>
        ) : null}
      </span>
    </div>
  );
}

/** The card of a session seen to end since the board loaded (issue 5): as its tab says,
 * ENDED, with Open and Copy resume command. Its log is where Claude Code keeps it. */
function EndedCard({ r }: { r: LiveSession }) {
  const api = useBoardApi();
  const openIt = () => {
    const tabs = useBoard.getState().endedTabs;
    if (!tabs.some((t) => t.id === r.id))
      useBoard.setState({ endedTabs: [...tabs, r] });
    follow(r.id, api.send, "home: open");
    leaveHome();
  };
  return (
    <div className="home-card ended" data-session={r.id}>
      <span className="home-project">
        {projectOf(r.cwd) || r.id.slice(0, 8)}
      </span>
      <span className="strip-state">○ ENDED</span>
      {r.title ? <span>{r.title}</span> : null}
      {r.turns != null ? <span>turn {r.turns}</span> : null}
      <span className="home-actions">
        <button type="button" onClick={openIt}>
          Open
        </button>
        <button type="button" onClick={() => copyResume(r.cwd, r.id, api.copy)}>
          Copy resume command
        </button>
      </span>
    </div>
  );
}

function Block({ title, children }: { title: string; children: ReactNode[] }) {
  return (
    <section className="home-block" aria-label={title}>
      <h2>{title}</h2>
      {children.length ? (
        <div className="home-cards">{children}</div>
      ) : (
        <div className="dim">none</div>
      )}
    </section>
  );
}

/** A clock for the cards' elapsed times, ticking only while a session works. */
function useNow(ticking: boolean): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!ticking) return;
    setNow(Date.now());
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, [ticking]);
  return now;
}

export function Home() {
  const api = useBoardApi();
  const live = useBoard((s) => s.live).filter(hasLog);
  const rows = useBoard((s) => s.homeSessions as SessionRow[]);
  const [query, setQuery] = useState("");
  const now = useNow(live.some((r) => r.state === "working"));
  const today = localDay(now);
  // by when it ended: the time of its last line (it went by the start, so a session
  // begun before midnight and ended today was not there, issue 39); a row without
  // that time goes by its start
  const isToday = (r: SessionRow) => {
    const t = parseTs(r.last_update) ?? parseTs(r.started);
    return t != null && localDay(t) === today;
  };
  const runs = (id: string) => live.some((r) => r.id === id);
  // today's rows come from the answer without a query and stay while a search runs
  const [ended, setEnded] = useState<SessionRow[]>([]);
  useEffect(() => {
    api.send(
      query
        ? { type: "sessions", query, req: `home-${nextReq()}` }
        : { type: "sessions", query: null, req: `home-${nextReq()}` },
    );
  }, [api, query]);
  useEffect(() => {
    if (!query) setEnded(rows.filter((r) => isToday(r) && !runs(r.id)));
    // isToday and runs read this render's values; the answer is what changes
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [rows, query]);
  // the sessions seen to end since the board loaded, unless the archive's row is there
  // (those of today: the app stays open for days)
  const seen = useBoard((s) => s.endedSeen).filter(
    (r) =>
      !runs(r.id) &&
      !ended.some((e) => e.id === r.id) &&
      (r.since == null || localDay(r.since) === today),
  );
  const older = query ? rows.filter((r) => !isToday(r)) : [];
  return (
    <div className="home" data-testid="home">
      <Block title="Running">
        {live.map((r) => (
          <RunningCard key={r.id} r={r} now={now} />
        ))}
      </Block>
      <Block title="Ended today">
        {[
          ...seen.map((r) => <EndedCard key={r.id} r={r} />),
          ...ended.map((r) => <ArchivedCard key={r.id} r={r} open />),
        ]}
      </Block>
      <section className="home-block" aria-label="Older">
        <h2>Older</h2>
        <input
          aria-label="search older sessions"
          placeholder="search: project or title"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        {query ? (
          older.length ? (
            <div className="home-cards">
              {older.map((r) => (
                <ArchivedCard key={r.id} r={r} open={false} />
              ))}
            </div>
          ) : (
            <div className="dim">none</div>
          )
        ) : null}
      </section>
    </div>
  );
}
