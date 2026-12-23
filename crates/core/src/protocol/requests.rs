//! The hub's answers to requests that read or write the store: notes, bookmarks,
//! layouts, settings, sessions, search, statistics, export, native actions.

use std::path::Path;

use super::frames::{ClientFrame, MarkWire, ServerFrame};
use super::hub::{Inner, error, safe_id, value};
use crate::export::redact::{Identity, Report};
use crate::export::{Options, Transcript, export_name, render, render_redacted};
use crate::paths::now_secs;
use crate::store::archive::{Refused, archive_bytes, delete_session, mark_kept, set_kept};
use crate::store::db::Connection;
use crate::store::search::{SearchOptions, days, history, search, sessions, stats};
use crate::store::{archive_dir, layouts, notes, settings};

/// A store call's result, with a failure written to the debug log (review.md B.1): the
/// request then gets no reply, as before, but the reason is no longer lost. A request that
/// saves and gave a `req` is told (`unsaved`, `unread`, `follows_none`).
trait Logged<T> {
    fn logged(self) -> Option<T>;
}

impl<T, E: std::fmt::Display> Logged<T> for Result<T, E> {
    #[track_caller]
    fn logged(self) -> Option<T> {
        self.map_err(|e| {
            let at = std::panic::Location::caller();
            tracing::warn!(error = %e, at = %at, "store request failed");
        })
        .ok()
    }
}

/// What `no_store` says, unless a newer ccboard wrote the database: then `db::TooNew`'s
/// sentence, which says what to do.
const NO_STORE: &str = "the database could not be opened (see the debug log)";

/// The answer to a request that saves when the store refused the write: an `error`
/// `write_failed` for one that gave a `req` (it then pairs the error with its ask), none
/// for one that gave none, as before. The store's own words stay in the debug log.
fn unsaved(acked: bool, what: &str, sub: Option<&str>) -> Option<ServerFrame> {
    let message = format!("{what} could not be saved (see the debug log)");
    acked.then(|| error("write_failed", &message, sub))
}

/// As `unsaved`, when the write was made and its answer could not be read back.
fn unread(acked: bool, what: &str, sub: Option<&str>) -> Option<ServerFrame> {
    let message = format!("{what} saved, but could not be read back (see the debug log)");
    acked.then(|| error("read_failed", &message, sub))
}

/// As `unsaved`, when the request's subscription follows no session.
fn follows_none(acked: bool, sub: &str) -> Option<ServerFrame> {
    acked.then(|| {
        error(
            "no_session",
            "this subscription follows no session",
            Some(sub),
        )
    })
}

/// The settings key prefix of a user pane's own settings (`pane:<id>`).
pub const PANE_SETTINGS: &str = "pane:";
/// The most a user pane's settings may hold.
pub const PANE_SETTINGS_MAX: usize = 64 * 1024;

impl Inner {
    /// Answer a request frame.
    pub(super) fn request(&mut self, id: u64, frame: ClientFrame) {
        // the answer, or the error, carries the request's id when it gave one (changes.md B5)
        let req = frame.req().map(str::to_string);
        let acked = req.is_some();
        let reply = match self.db.as_ref() {
            Some(_) => self.answer(id, frame, acked),
            None if matches!(frame, ClientFrame::Shell { .. }) => self.answer(id, frame, acked),
            None => Some(error(
                "no_store",
                self.too_new.as_deref().unwrap_or(NO_STORE),
                None,
            )),
        };
        if let Some(reply) = reply {
            self.send(id, &reply.with_req(req.as_deref()));
        }
    }

    /// The answer, or none. `acked`: the request gave a `req`, so one that saves is
    /// answered whatever happens, with an `error` when it has no other answer.
    fn answer(&mut self, id: u64, frame: ClientFrame, acked: bool) -> Option<ServerFrame> {
        let sub_session = |inner: &Self, sub: &str| {
            inner
                .follower_for(id, sub)
                .map(|f| f.session().session_id.clone())
        };
        Some(match frame {
            ClientFrame::NotesGet { sub } => {
                let sid = sub_session(self, &sub)?;
                ServerFrame::Notes {
                    text: notes::notes_get(self.db.as_ref()?, &sid).logged()?,
                    sub,
                    req: None,
                }
            }
            ClientFrame::NotesSet {
                sub, session, text, ..
            } => {
                let Some(sid) = sub_session(self, &sub) else {
                    return follows_none(acked, &sub);
                };
                if session != sid {
                    // typed for a session `sub` no longer follows (review PAN-1)
                    return Some(error(
                        "wrong_session",
                        "these notes are for another session",
                        Some(&sub),
                    ));
                }
                if notes::notes_set(self.db.as_ref()?, &sid, &text)
                    .logged()
                    .is_none()
                {
                    return unsaved(acked, "the notes", Some(&sub));
                }
                ServerFrame::Notes {
                    text,
                    sub,
                    req: None,
                }
            }
            ClientFrame::MarksGet { sub } => {
                let sid = sub_session(self, &sub)?;
                self.marks_frame(sub, &sid)?
            }
            ClientFrame::MarksSet {
                sub,
                session,
                turns,
                marks,
                ..
            } => {
                let Some(sid) = sub_session(self, &sub) else {
                    return follows_none(acked, &sub);
                };
                if session != sid {
                    // the list replaces every bookmark: made in a session `sub` no longer
                    // follows, it would wipe this one's (review PAN-27, as PAN-1 for notes)
                    return Some(error(
                        "wrong_session",
                        "these bookmarks are for another session",
                        Some(&sub),
                    ));
                }
                let db = self.db.as_ref()?;
                let wrote = match marks {
                    Some(marks) => {
                        let rows: Vec<_> = marks
                            .into_iter()
                            .map(|m| (m.turn, m.line, m.label))
                            .collect();
                        notes::replace_marks(db, &sid, &rows).logged()
                    }
                    None => notes::set_marks(db, &sid, &turns).logged(),
                };
                if wrote.is_none() {
                    return unsaved(acked, "the bookmarks", Some(&sub));
                }
                match self.marks_frame(sub.clone(), &sid) {
                    Some(frame) => frame,
                    None => return unread(acked, "the bookmarks were", Some(&sub)),
                }
            }
            ClientFrame::LayoutsList => ServerFrame::Layouts {
                names: layouts::list(self.db.as_ref()?).logged()?,
                req: None,
            },
            ClientFrame::LayoutGet { name } => {
                let tree = layouts::get(self.db.as_ref()?, &name)
                    .logged()?
                    .unwrap_or_default();
                ServerFrame::Layout {
                    name,
                    tree,
                    req: None,
                }
            }
            ClientFrame::LayoutPut { name, tree, .. } => {
                if layouts::put(self.db.as_ref()?, &name, &tree)
                    .logged()
                    .is_none()
                {
                    return unsaved(acked, "the layout", None);
                }
                ServerFrame::Layout {
                    name,
                    tree,
                    req: None,
                }
            }
            ClientFrame::LayoutDelete { name, .. } => {
                if layouts::delete(self.db.as_ref()?, &name).logged().is_none() {
                    return unsaved(acked, "the layout's removal", None);
                }
                match layouts::list(self.db.as_ref()?).logged() {
                    Some(names) => ServerFrame::Layouts { names, req: None },
                    None => return unread(acked, "the layouts were", None),
                }
            }
            ClientFrame::SettingsGet => ServerFrame::Settings {
                values: settings::get_all(self.db.as_ref()?).logged()?,
                req: None,
            },
            ClientFrame::SettingsPut { values, .. } => {
                // a rule's setting names a built-in rule (owner's note 7)
                if let Some(k) = values.keys().find(|k| crate::watch::risk::unknown_rule(k)) {
                    return Some(error(
                        "unknown_rule",
                        &format!("{k}: no built-in rule has that name"),
                        None,
                    ));
                }
                // a user pane's settings are one value under `pane:<id>`, 64 KB at most
                let big = values.iter().find(|(k, v)| {
                    k.starts_with(PANE_SETTINGS) && v.to_string().len() > PANE_SETTINGS_MAX
                });
                if let Some((k, _)) = big {
                    return Some(error(
                        "too_big",
                        &format!("{k}: a pane's settings hold 64 KB at most"),
                        None,
                    ));
                }
                if settings::put(self.db.as_ref()?, &values).logged().is_none() {
                    return unsaved(acked, "the settings", None);
                }
                // the settings screen's Recording acts at once, as the tray's does (3.6)
                if let Some(on) = settings::recording_change(&values)
                    && on != self.cfg.record
                {
                    self.set_record(on);
                    // what it is now: `--no-record` keeps it off
                    self.cfg.shell.recording(self.cfg.record);
                }
                // and Launch at login, in the desktop app (review BRD-2)
                if let Some(on) = settings::launch_at_login_change(&values) {
                    self.cfg.shell.launch_at_login(on);
                }
                // the watchers' settings reach every followed log's watchers (note 7)
                if values.keys().any(|k| crate::watch::WatchConfig::is_key(k)) {
                    self.set_watch_config();
                }
                let Some(values) = settings::get_all(self.db.as_ref()?).logged() else {
                    return unread(acked, "the settings were", None);
                };
                // every other window's Settings screen follows (changes.md B12, 2026-12-11)
                self.settings_to_others(id, &values);
                ServerFrame::Settings { values, req: None }
            }
            ClientFrame::Sessions { query, day, .. } => self.sessions_reply(query, day)?,
            ClientFrame::Spend => {
                // the whole local day and week, as the budget alerts add them (9.10b)
                use crate::store::search::{local_day_start, local_week_start, spend};
                let (at, offset) = (now_secs(), local_offset());
                let (day, week) = (local_day_start(at, offset), local_week_start(at, offset));
                let db = self.db.as_ref()?;
                ServerFrame::Spend {
                    day: spend(db, day, day + 86_400.0).logged()?,
                    week: spend(db, week, week + 7.0 * 86_400.0).logged()?,
                }
            }
            ClientFrame::SessionsDelete {
                ids,
                notes,
                query,
                day,
                req,
            } => {
                // only the data folder's owner deletes: what another ccboard replays has
                // no lock, and its running sessions are not this hub's (`running_ids`)
                let Ok(_own) = self.own_for_now() else {
                    let refused = error("not_owner", super::hub::NOT_OWNER, None);
                    self.send(id, &refused.with_req(req.as_deref()));
                    return self.sessions_reply(query, day);
                };
                let running = self.running_ids();
                let dir = archive_dir(&self.cfg.dirs.app);
                let mut removed = false;
                for session in &ids {
                    let refused = |code: &str, why: &str| {
                        error(code, &format!("{session}: {why}"), None).with_req(req.as_deref())
                    };
                    let answer = if !safe_id(session) {
                        Some(refused("bad_frame", "not a session id"))
                    } else if running.contains(session) {
                        Some(refused("session_running", "it is running or on a board"))
                    } else {
                        match delete_session(&dir, self.db.as_ref()?, session, notes) {
                            Ok(()) => {
                                removed = true;
                                None
                            }
                            Err(Refused::Held) => {
                                Some(refused("session_running", "it is being recorded"))
                            }
                            Err(Refused::Index(e)) => Some(refused("delete_failed", &e)),
                            Err(Refused::Left(files)) => Some(refused(
                                "delete_failed",
                                &format!("could not be removed: {}", files.join(", ")),
                            )),
                            Err(Refused::NotAnId) => Some(refused("bad_frame", "not a session id")),
                        }
                    };
                    if let Some(answer) = answer {
                        self.send(id, &answer);
                    }
                }
                if removed {
                    vacuum_later(crate::store::db_path(&self.cfg.dirs.app));
                }
                self.sessions_reply(query, day)?
            }
            ClientFrame::SessionsKeep {
                ids,
                keep,
                query,
                day,
                ..
            } => {
                let dir = archive_dir(&self.cfg.dirs.app);
                for session in ids.iter().filter(|s| safe_id(s)) {
                    if let Err(e) = set_kept(&dir, session, keep) {
                        tracing::warn!(error = %e, "a session's keep marker was not changed");
                    }
                }
                self.sessions_reply(query, day)?
            }
            ClientFrame::SessionsKeepProject {
                project,
                keep,
                query,
                day,
                ..
            } => {
                let db = self.db.as_ref()?;
                let Some(now) = settings::get_all(db).logged() else {
                    return unsaved(acked, "the folder's keeping", None);
                };
                let mut kept = settings::keep_projects(&now);
                kept.retain(|p| *p != project);
                if keep {
                    kept.push(project);
                }
                let values = [(
                    "archive.keep_projects".to_string(),
                    serde_json::Value::from(kept),
                )]
                .into();
                if settings::put(db, &values).logged().is_none() {
                    return unsaved(acked, "the folder's keeping", None);
                }
                match self.sessions_reply(query, day) {
                    Some(frame) => frame,
                    None => return unread(acked, "the folder's keeping was", None),
                }
            }
            ClientFrame::Days { since } => ServerFrame::Days {
                rows: value(
                    &days(
                        self.db.as_ref()?,
                        since.unwrap_or(366.0).max(1.0),
                        now_secs(),
                        local_offset(),
                    )
                    .logged()?,
                ),
            },
            ClientFrame::FileHistory { sub, path, limit } => {
                let own = sub_session(self, &sub);
                let rows = history(
                    self.db.as_ref()?,
                    Some(&path),
                    None,
                    own.as_deref(),
                    limit.unwrap_or(50).min(500),
                )
                .logged()?;
                ServerFrame::FileHistory {
                    sub,
                    path,
                    rows: value(&rows),
                }
            }
            ClientFrame::Rules => self.rules()?,
            ClientFrame::RulesInit { .. } => {
                let path = self.cfg.dirs.app.join(crate::watch::rules::FILE);
                if !path.exists()
                    && let Err(e) = crate::store::archive::write_atomic(
                        &path,
                        crate::watch::rules::template().as_bytes(),
                    )
                {
                    tracing::warn!(error = %e, "the rules file was not written");
                }
                self.rules()?
            }
            ClientFrame::Approvals { sub, days } => {
                let found = settings::suggest(
                    self.db.as_ref()?,
                    Some(days.unwrap_or(30.0).max(0.0)),
                    now_secs(),
                )
                .logged()?;
                let rows: Vec<serde_json::Value> = found
                    .into_iter()
                    .map(|s| {
                        serde_json::json!({"rule": s.rule, "example": s.example,
                            "count": s.count, "last": s.last})
                    })
                    .collect();
                ServerFrame::Approvals {
                    sub,
                    rows: serde_json::Value::Array(rows),
                }
            }
            ClientFrame::Stats { since, project } => ServerFrame::Stats {
                rows: value(
                    &stats(self.db.as_ref()?, since, project.as_deref(), now_secs()).logged()?,
                ),
            },
            // `search` and `export` are answered in `Hub::receive`, off the lock (off_lock)
            ClientFrame::Shell { action, args } => self.shell(&action, &args),
            _ => return None,
        })
    }

    /// The sessions table: the rows for its filter, each marked kept or not (owner's note
    /// 16), and the archive's and the database's sizes.
    fn sessions_reply(&self, query: Option<String>, day: Option<String>) -> Option<ServerFrame> {
        let db = self.db.as_ref()?;
        // the local day, with the offset the day view used (phase 9.3c)
        let day = day.as_deref().map(|d| (d, local_offset()));
        let mut rows = sessions(db, query.as_deref(), day, 500).logged()?;
        let dir = archive_dir(&self.cfg.dirs.app);
        let keep = settings::keep_projects(&settings::get_all(db).logged()?);
        mark_kept(&mut rows, &dir, &keep);
        let db_path = crate::store::db_path(&self.cfg.dirs.app);
        let wal = db_path.with_extension("sqlite-wal");
        let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
        let total = serde_json::json!({
            "archive_bytes": archive_bytes(&dir),
            "db_bytes": size(&db_path) + size(&wal),
        });
        Some(ServerFrame::Sessions {
            rows: value(&rows),
            total,
            req: None,
        })
    }

    /// The session's bookmarks: the turns, and each with its line and label.
    fn marks_frame(&self, sub: String, session_id: &str) -> Option<ServerFrame> {
        let marks = notes::marks(self.db.as_ref()?, session_id).logged()?;
        let mut turns: Vec<i64> = marks.iter().map(|m| m.turn).collect();
        turns.dedup();
        let marks = marks
            .into_iter()
            .map(|m| MarkWire {
                turn: m.turn,
                line: m.line,
                label: m.label,
            })
            .collect();
        Some(ServerFrame::Marks {
            sub,
            turns,
            marks,
            req: None,
        })
    }

    fn shell(&self, action: &str, args: &serde_json::Value) -> ServerFrame {
        let s = |k: &str| {
            args.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        match action {
            "open_url" if openable(&s("url")) => self.cfg.shell.open_url(&s("url")),
            "save" => {
                if let Err(e) = self
                    .cfg
                    .shell
                    .save_file(&s("name"), s("content").as_bytes())
                {
                    tracing::warn!(error = %e, "shell: saving a file failed");
                }
            }
            "open_path" => match in_app_dir(&self.cfg.dirs.app, &s("path")) {
                Some(path) => self.cfg.shell.open_path(&path),
                None => return error("bad_shell", "refused open_path", None),
            },
            "new_window" => {
                // a session id as Claude Code writes them, or none (changes.md B18): the
                // host puts it into an address
                let session = args.get("session").and_then(|v| v.as_str()).filter(|s| {
                    !s.is_empty()
                        && s.len() <= 64
                        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                });
                self.cfg.shell.new_window(session);
            }
            "page" => match page_op(args) {
                Some((id, op)) => self.cfg.shell.page(&id, op),
                None => return error("bad_shell", "refused page action", None),
            },
            _ => {
                tracing::debug!(action, "shell: unknown or refused action");
                return error(
                    "bad_shell",
                    &format!("unknown or refused action {action:?}"),
                    None,
                );
            }
        }
        ServerFrame::Pong
    }
}

/// A web page pane's action from its frame's args: `{id, op, url?, x?, y?, w?, h?}`, the
/// id `<window>/<page>`. None for a bad id, an unknown op, or an address that is not http
/// or https.
fn page_op(args: &serde_json::Value) -> Option<(String, crate::shell::PageOp)> {
    use crate::shell::PageOp;
    let id = args.get("id")?.as_str()?;
    // `<window>/<page>` (owner's note 10): the board window's label, `main` or `wN`, then
    // the page's own id in letters, digits, `-` and `_`
    let good = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let (window, page) = id.split_once('/')?;
    let board = window == "main"
        || window
            .strip_prefix('w')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if !board || page.is_empty() || id.len() > 40 || !page.chars().all(good) {
        return None;
    }
    let n = |k: &str| {
        args.get(k)
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite())
    };
    let op = match args.get("op")?.as_str()? {
        "show" => {
            let url = args.get("url")?.as_str()?;
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return None;
            }
            PageOp::Show {
                url: url.to_string(),
                x: n("x")?,
                y: n("y")?,
                w: n("w")?.max(1.0),
                h: n("h")?.max(1.0),
            }
        }
        "hide" => PageOp::Hide,
        "close" => PageOp::Close,
        "back" => PageOp::Back,
        "reload" => PageOp::Reload,
        "close_all" => PageOp::CloseAll,
        _ => return None,
    };
    Some((id.to_string(), op))
}

impl Inner {
    /// A user pane's read-only SQL (step 8.1): only for a pane installed with the database
    /// accepted, on a read-only connection, with the limits of `ccboard query` and a
    /// pane's own (`store::query::query_pane`).
    pub(super) fn pane_query(
        &self,
        pane: String,
        req: u64,
        sql: &str,
        params: &[String],
        limit: Option<usize>,
    ) -> ServerFrame {
        let answer = |result: serde_json::Value, error: Option<String>| ServerFrame::Query {
            pane: pane.clone(),
            req,
            result,
            error,
        };
        if !self.pane_may_query(&pane) {
            tracing::debug!(pane = %pane, "user pane query refused: no permission");
            return answer(
                serde_json::Value::Null,
                Some("this pane may not query the database (permissions.query)".into()),
            );
        }
        pane_answer(
            &crate::store::db_path(&self.cfg.dirs.app),
            pane,
            req,
            sql,
            params,
            limit,
        )
    }

    /// The pane may read the database: installed with the permission accepted, or the
    /// pane `ccboard pane dev` serves asking for it in its manifest (step 8.2).
    pub(super) fn pane_may_query(&self, pane: &str) -> bool {
        let dev_allows = self
            .dev_pane
            .as_deref()
            .and_then(|f| crate::panes::dev(f).ok())
            .is_some_and(|p| p.manifest.id == pane && p.accepted.query);
        dev_allows || crate::panes::get(&self.cfg.dirs.app, pane).is_some_and(|p| p.accepted.query)
    }
}

/// A permitted pane's SQL on a fresh read-only connection to the database at `path`: it
/// may run for seconds, so the hub calls it without its lock (review PRO-6 = STO-6).
pub(super) fn pane_answer(
    path: &std::path::Path,
    pane: String,
    req: u64,
    sql: &str,
    params: &[String],
    limit: Option<usize>,
) -> ServerFrame {
    let rows = crate::store::query::open_readonly(path)
        .map_err(|e| e.to_string())
        .and_then(|mut conn| {
            crate::store::query::query_pane(&mut conn, sql, params, limit)
                .map_err(|e| e.to_string())
        });
    let (result, error) = match rows {
        Ok(rows) => (value(&rows), None),
        Err(e) => {
            tracing::debug!(pane = %pane, error = %e, "user pane query failed");
            (serde_json::Value::Null, Some(e))
        }
    };
    ServerFrame::Query {
        pane,
        req,
        result,
        error,
    }
}

/// The answer to `search` or `export`, `None` for any other frame. A search can scan the
/// whole index and an export reads and renders a whole archived log, so `Hub::receive`
/// calls this after dropping the lock, and it reads the store through a read-only
/// connection of its own (review PRO-21, as `pane_answer` for STO-6).
pub(super) fn off_lock(app: &Path, frame: ClientFrame) -> Option<ServerFrame> {
    if !matches!(
        frame,
        ClientFrame::Search { .. } | ClientFrame::Export { .. }
    ) {
        return None;
    }
    let conn = match crate::store::query::open_readonly(&crate::store::db_path(app)) {
        Ok(conn) => conn,
        Err(e) => {
            tracing::warn!(error = %e, "cannot open the database to read");
            let why = crate::store::db::too_new(&e).then(|| e.to_string());
            return Some(error("no_store", why.as_deref().unwrap_or(NO_STORE), None));
        }
    };
    match frame {
        ClientFrame::Search { query, kind, limit } => {
            let mut opts = SearchOptions {
                limit: limit.unwrap_or(50).min(500),
                ..SearchOptions::default()
            };
            if let Some(kind) = kind {
                // an unknown kind finds nothing rather than everything
                opts.kinds = vec![kind];
            }
            Some(ServerFrame::Search {
                hits: value(&search(&conn, &query, &opts).logged()?),
            })
        }
        ClientFrame::Export {
            session,
            format,
            redact,
            full,
            turn,
            ..
        } => Some(export(app, &conn, &session, &format, redact, full, turn)),
        _ => None,
    }
}

/// The answer to `file_diff` (owner's note 11): the file's diff over a turn or the
/// session, from the session's log `log` read again, written to the diffs folder. The hub
/// calls it without its lock: a long log takes time to read.
pub(super) fn file_diff(
    app: &Path,
    log: &Path,
    session: &str,
    frame: ClientFrame,
) -> Option<ServerFrame> {
    use crate::export::review::{DiffScope, NoDiff, file_diff, rel};
    let ClientFrame::FileDiff {
        sub,
        path,
        scope,
        turn,
        ..
    } = frame
    else {
        return None;
    };
    let scope = match (scope.as_str(), turn) {
        ("turn", Some(turn)) => DiffScope::Turn(turn),
        ("session", _) => DiffScope::Session,
        _ => {
            return Some(error(
                "bad_frame",
                "scope is \"turn\" with a turn, or \"session\"",
                Some(&sub),
            ));
        }
    };
    let Ok(t) = Transcript::load(log) else {
        return Some(error(
            "no_session",
            "the session's log cannot be read",
            Some(&sub),
        ));
    };
    let originals = crate::state::versions::originals_from_log(log, &path);
    let name = rel(&path, t.meta.cwd.as_deref(), None);
    let diff = file_diff(
        &t.events,
        &path,
        scope,
        &originals,
        name.trim_start_matches('/'),
    );
    let note = |note: &str| ServerFrame::FileDiff {
        sub: sub.clone(),
        path: path.clone(),
        file: None,
        note: note.into(),
        req: None,
    };
    let lines = match diff {
        Ok(lines) => lines,
        Err(NoDiff::NoSuchFile) => {
            return Some(error(
                "no_such_file",
                "no change to that file there",
                Some(&sub),
            ));
        }
        Err(NoDiff::CannotRebuild) => {
            return Some(note("the file could not be rebuilt from the log"));
        }
        Err(NoDiff::NoDifference) => {
            return Some(note("no difference: the changes leave the file as it was"));
        }
    };
    let dir = crate::store::diffs_dir(app);
    let flat: String = path
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':') {
                '_'
            } else {
                c
            }
        })
        .collect();
    // the scope in the name: the turn's diff and the session's are two files, so the one
    // the editor has open is not rewritten by the other (changes.md B17, 2026-12-11)
    let which = match scope {
        DiffScope::Turn(turn) => format!("turn{turn}"),
        DiffScope::Session => "session".to_string(),
    };
    let file = dir.join(format!("{session}-{flat}-{which}.diff"));
    let _ = crate::paths::make_app_dir(app);
    let written = std::fs::create_dir_all(&dir).and_then(|()| {
        crate::store::archive::write_atomic(&file, format!("{}\n", lines.join("\n")).as_bytes())
    });
    Some(match written {
        Ok(()) => ServerFrame::FileDiff {
            sub,
            path,
            file: Some(file.to_string_lossy().into_owned()),
            note: String::new(),
            req: None,
        },
        Err(e) => {
            tracing::warn!(error = %e, "cannot write a diff");
            note(&format!("cannot write the diff: {e}"))
        }
    })
}

fn export(
    app: &Path,
    db: &Connection,
    session: &str,
    format: &str,
    redacted: bool,
    full: bool,
    turn: Option<u32>,
) -> ServerFrame {
    // an id names a file inside the archive, as for `replay` (review PRO-7 = STO-9)
    let path = archive_dir(app).join(format!("{session}.jsonl"));
    let loaded = safe_id(session)
        .then(|| Transcript::load(&path).ok())
        .flatten();
    let Some(mut t) = loaded else {
        return error(
            "no_session",
            &format!("no archived session {session:?}"),
            None,
        );
    };
    t.notes = notes::notes_get(db, session).unwrap_or_default();
    t.marks = notes::marks(db, session).unwrap_or_default();
    let options = Options {
        full,
        turn,
        home: std::env::var("HOME").ok(),
        ..Options::default()
    };
    let content = if redacted {
        let who = Identity::of_this_machine();
        render_redacted(&t, format, &options, &who, &mut Report::default())
    } else {
        render(&t, format, &options)
    };
    let Some(content) = content else {
        return error("bad_format", &format!("unknown format {format:?}"), None);
    };
    ServerFrame::Export {
        session: session.into(),
        format: format.into(),
        name: export_name(session, format, turn),
        content,
        req: None,
    }
}

/// The machine's offset from UTC now: the local day of the day view (phase 9.3c). Read
/// here only; the store's functions take it as a parameter.
fn local_offset() -> chrono::FixedOffset {
    use chrono::Offset;
    chrono::Local::now().offset().fix()
}

/// The schemes `shell open_url` opens: the web, and the editors "open in editor" uses
/// (phase 9.4b). Nothing else, ever (no `file:`, no `javascript:`).
pub const OPEN_SCHEMES: [&str; 7] = [
    "http",
    "https",
    "vscode",
    "vscode-insiders",
    "cursor",
    "zed",
    "jetbrains",
];

fn openable(url: &str) -> bool {
    url.split_once("://")
        .is_some_and(|(scheme, rest)| !rest.is_empty() && OPEN_SCHEMES.contains(&scheme))
}

impl Inner {
    /// The `rules` reply: the built-in rules, the user's file and its path (owner's note 7).
    fn rules(&self) -> Option<ServerFrame> {
        use crate::watch::{risk, rules};
        let path = self.cfg.dirs.app.join(rules::FILE);
        let mut builtin: Vec<serde_json::Value> = risk::RULES
            .iter()
            .map(|(name, reason, _)| serde_json::json!({"name": name, "reason": reason, "level": null}))
            .collect();
        builtin.extend(risk::RAW_RULES.iter().map(|(name, level, reason, _)| {
            serde_json::json!({"name": name, "reason": reason, "level": rules::level_name(*level)})
        }));
        let file = rules::load(&path);
        let user: Vec<serde_json::Value> = file
            .rules
            .iter()
            .map(|r| serde_json::json!({"name": r.name, "level": rules::level_name(r.level), "notify": r.notify}))
            .collect();
        Some(ServerFrame::Rules {
            builtin: serde_json::Value::Array(builtin),
            user: serde_json::Value::Array(user),
            error: file.error,
            path: path.to_string_lossy().into_owned(),
            req: None,
        })
    }
}

/// `path` when it is ccboard's own `rules.toml` (both resolved, so `..` and links cannot
/// name another file; a path that does not exist is refused too).
fn in_app_dir(app: &std::path::Path, path: &str) -> Option<std::path::PathBuf> {
    // the one file the board asks the host to open (Edit rules…): any file of the
    // folder would include an installed pane's own files (issue 25)
    let rules = std::fs::canonicalize(app.join(crate::watch::rules::FILE)).ok()?;
    let path = std::fs::canonicalize(path).ok()?;
    (path == rules && path.is_file()).then_some(path)
}

/// Give the pages a delete freed back to the disk, on a thread: the hub never waits; its
/// writes meanwhile wait for the database (owner's note 16).
fn vacuum_later(path: std::path::PathBuf) {
    let spawned = std::thread::Builder::new()
        .name("ccboard-vacuum".into())
        .spawn(move || {
            if let Err(e) = crate::store::db::vacuum(&path) {
                tracing::warn!(error = %e, "the database was not vacuumed");
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "cannot start a worker to vacuum the database");
    }
}

/// The answer to `file_change` (the history pane's "show this change", additions 1.3): the
/// change rebuilt from the archived log, read off the hub lock (changes.md B18).
pub(super) fn file_change(app: &Path, frame: ClientFrame) -> ServerFrame {
    let ClientFrame::FileChange {
        sub,
        session,
        call_id,
        path,
    } = frame
    else {
        return error("bad_frame", "not a file_change", None);
    };
    let safe = safe_id(&session);
    let log = archive_dir(app).join(format!("{session}.jsonl"));
    let found = if safe {
        crate::store::change::change(&log, &call_id, &path)
    } else {
        None
    };
    let note = match &found {
        None => "the session's log is gone; only the index remembers this change",
        Some(d) if d.is_empty() => "the change is not in the log any more",
        Some(_) => "",
    };
    let files: Vec<serde_json::Value> = found
        .unwrap_or_default()
        .into_iter()
        .map(|d| {
            let (added, removed) = (d.added(), d.removed());
            let mut v = value(&d);
            v["added"] = added.into();
            v["removed"] = removed.into();
            v
        })
        .collect();
    ServerFrame::FileChange {
        sub,
        session,
        call_id,
        path,
        files: serde_json::Value::Array(files),
        note: note.into(),
    }
}
