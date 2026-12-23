//! The routes: the board's files, health, export, and the WebSocket bridge to the hub.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use ccboard_core::export::redact::{Identity, Report};
use ccboard_core::export::{Options, Transcript, render, render_redacted};
use ccboard_core::paths::Dirs;
use ccboard_core::protocol::frames::{ClientFrame, VERSION, parse_client};
use ccboard_core::protocol::hub::Hub;
use ccboard_core::store::archive_dir;
use rust_embed::RustEmbed;
use serde_json::json;

use crate::access::{LOGIN_HEADER, Names, host_ok, origin_ok, refuse, same};

/// The board's built files: `app/dist` when the board was built, else the placeholder
/// page in `board/` (build.rs decides).
#[derive(RustEmbed)]
#[folder = "$CCBOARD_BOARD_DIR"]
struct Board;

/// What every handler can reach.
#[derive(Clone)]
pub struct AppState {
    hub: Arc<Hub>,
    token: Arc<String>,
    allow: Arc<Vec<String>>,
    dirs: Arc<Dirs>,
    seen: Arc<Mutex<BTreeSet<String>>>,
    hello: std::time::Duration,
    frames_own_only: bool,
    /// The hosts a request may name beyond this machine's own: behind `tailscale serve`
    /// the tailnet name, and those of `--allow-host`. `None` (never told): every request
    /// is refused.
    hosts: Option<Arc<Names>>,
}

impl AppState {
    /// The state for a hub and a token.
    pub fn new(hub: Arc<Hub>, token: String, allow: Vec<String>, dirs: Dirs) -> Self {
        Self {
            hub,
            token: Arc::new(token),
            allow: Arc::new(allow),
            dirs: Arc::new(dirs),
            seen: Arc::default(),
            hello: crate::HELLO_TIMEOUT,
            frames_own_only: false,
            hosts: None,
        }
    }

    /// The same state, serving requests that name this machine and, behind `tailscale
    /// serve`, the tailnet name, and the hosts of `--allow-host`.
    pub fn with_hosts(mut self, tailnet_name: Option<String>, allow_hosts: Vec<String>) -> Self {
        self.hosts = Some(Arc::new(Names {
            tailnet: tailnet_name,
            allowed: allow_hosts,
        }));
        self
    }

    /// The same state with another wait for `hello`.
    pub fn with_hello_timeout(mut self, hello: std::time::Duration) -> Self {
        self.hello = hello;
        self
    }

    /// The same state, with the app's page served under [`FRAMES_OWN_ONLY`] or not.
    pub fn with_frames_own_only(mut self, on: bool) -> Self {
        self.frames_own_only = on;
        self
    }
}

/// Every route behind the gate: the host the request names, then the Tailscale identity.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/export/{id}", get(export))
        .route("/ws", get(ws))
        .route("/panes/{id}/{*path}", get(pane_file))
        .fallback(get(file))
        .layer(from_fn_with_state(state.clone(), gate))
        .with_state(state)
}

/// Refuse a request that names another host, and proxied requests without an allowed
/// login; note each new login once.
async fn gate(State(s): State<AppState>, request: Request, next: Next) -> Response {
    let named = s
        .hosts
        .as_ref()
        .is_some_and(|names| host_ok(request.headers(), names));
    if !named {
        return (
            StatusCode::FORBIDDEN,
            "ccboard: this is not the board's address (to serve it under another host's name: ccboard serve --allow-host NAME)\n",
        )
            .into_response();
    }
    if let Some(why) = refuse(request.headers(), &s.allow) {
        return (StatusCode::FORBIDDEN, why).into_response();
    }
    if let Some(login) = request
        .headers()
        .get(LOGIN_HEADER)
        .and_then(|v| v.to_str().ok())
    {
        let first = s
            .seen
            .lock()
            .map(|mut seen| seen.insert(login.to_string()))
            .unwrap_or(false);
        if first {
            let hint = if s.allow.is_empty() {
                format!("  (pin it: ccboard serve --tailscale --allow {login})")
            } else {
                String::new()
            };
            eprintln!("ccboard: {login} connected{hint}");
        }
    }
    next.run(request).await
}

fn no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn embedded(path: &str) -> Response {
    let Some(file) = Board::get(path) else {
        return (StatusCode::NOT_FOUND, "not found\n").into_response();
    };
    let kind = mime(path);
    no_store(([(header::CONTENT_TYPE, kind)], file.data.into_owned()).into_response())
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "webmanifest" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "wasm" => "application/wasm",
        "txt" => "text/plain; charset=utf-8",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

/// The policy of the desktop app's own page (issues.md 22): a frame of the board loads
/// only this server's pages. A user pane's frame is one (`/panes/<id>/…`); the app's web
/// page pane is a webview of its own, not a frame. One directive and no other: the
/// board's scripts and styles are not this policy's business.
pub const FRAMES_OWN_ONLY: &str = "frame-src 'self'";

/// The address asks for the app's page: `app=1` in its query, as the app's windows have
/// it (`board_url`) and the board reads it (`inApp`). The same server's page in a browser
/// tab (the app's Help menu) has none, and its web page pane frames other sites.
fn app_page(uri: &axum::http::Uri) -> bool {
    uri.query()
        .is_some_and(|q| q.split('&').any(|pair| pair == "app=1"))
}

/// The board's file at `path`; its page, when the app asked for it, under
/// [`FRAMES_OWN_ONLY`].
fn board_file(s: &AppState, uri: &axum::http::Uri, path: &str) -> Response {
    let mut response = embedded(path);
    if s.frames_own_only && path == "index.html" && app_page(uri) {
        response.headers_mut().insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(FRAMES_OWN_ONLY),
        );
    }
    response
}

async fn index(State(s): State<AppState>, uri: axum::http::Uri) -> Response {
    board_file(&s, &uri, "index.html")
}

async fn file(State(s): State<AppState>, uri: axum::http::Uri) -> Response {
    board_file(&s, &uri, uri.path().trim_start_matches('/'))
}

/// An installed user pane's file (step 8.1), under its Content-Security-Policy: its own
/// files, the network origins accepted at install and nothing else, framed only by the
/// board. The board runs it in an iframe sandboxed without `allow-same-origin`.
async fn pane_file(
    State(s): State<AppState>,
    Path((id, path)): Path<(String, String)>,
) -> Response {
    // it asks the hub which pane is being developed and reads a file: a blocking thread,
    // never an async worker (issue 32)
    tokio::task::spawn_blocking(move || pane_file_now(&s, &id, &path))
        .await
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn pane_file_now(s: &AppState, id: &str, path: &str) -> Response {
    let not_found = || (StatusCode::NOT_FOUND, "not found\n").into_response();
    // the pane `ccboard pane dev` serves from its own folder comes first
    let dev = s
        .hub
        .dev_pane()
        .and_then(|f| Some((ccboard_core::panes::dev(&f).ok()?, f)))
        .filter(|(p, _)| p.manifest.id == id);
    let (pane, full) = match dev {
        Some((pane, folder)) => (pane, ccboard_core::panes::file_in(&folder, path)),
        None => match ccboard_core::panes::get(&s.dirs.app, id) {
            Some(pane) => (pane, ccboard_core::panes::file(&s.dirs.app, id, path)),
            None => return not_found(),
        },
    };
    let Some(data) = full.and_then(|f| std::fs::read(f).ok()) else {
        return not_found();
    };
    let csp = ccboard_core::panes::csp(&pane.accepted);
    let mut response = no_store(([(header::CONTENT_TYPE, mime(path))], data).into_response());
    let h = response.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&csp) {
        h.insert(header::CONTENT_SECURITY_POLICY, v);
    }
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    // the sandboxed page has an opaque origin, so its module scripts are cross-origin
    // requests: they load only with this. It is safe because this route serves the pane's
    // own files and nothing else, with no token: NOTHING FROM A SESSION MAY EVER BE SERVED
    // UNDER /panes/ (review.md B.14; docs/SECURITY.md, "What it listens on")
    h.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    response
}

async fn health() -> Response {
    no_store(axum::Json(json!({"ok": true, "version": ccboard_core::VERSION})).into_response())
}

/// `GET /api/export/<id>?format=&redact=&full=` with the token as a bearer token.
async fn export(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    if !bearer.is_some_and(|t| same(t, &s.token)) {
        return (StatusCode::UNAUTHORIZED, "ccboard: a token is needed\n").into_response();
    }
    // as the hub's `safe_id`: no separator, no colon (a drive on Windows, issue 37), no
    // dot first (issue 39)
    if id.is_empty() || id.starts_with('.') || id.contains(['/', '\\', ':']) || id.contains("..") {
        return (StatusCode::BAD_REQUEST, "ccboard: bad session id\n").into_response();
    }
    // loading, rendering and redacting a whole log is blocking work: never on the
    // server's two async workers (review SYS-5)
    let app = s.dirs.app.clone();
    let built = tokio::task::spawn_blocking(move || export_body(&app, &id, &q)).await;
    match built {
        Ok(Ok(text)) => no_store(Response::new(Body::from(text))),
        Ok(Err(refused)) => refused.into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "ccboard: export failed\n",
        )
            .into_response(),
    }
}

/// The export's text, or the response that refuses it.
fn export_body(
    app: &std::path::Path,
    id: &str,
    q: &std::collections::HashMap<String, String>,
) -> Result<String, (StatusCode, &'static str)> {
    let format = q.get("format").map_or("md", String::as_str);
    let path = archive_dir(app).join(format!("{id}.jsonl"));
    let Ok(t) = Transcript::load(&path) else {
        return Err((StatusCode::NOT_FOUND, "ccboard: no such archived session\n"));
    };
    let options = Options {
        full: q.get("full").is_some_and(|v| v == "1" || v == "true"),
        // only one turn (phase 9.3d)
        turn: q.get("turn").and_then(|v| v.parse().ok()),
        home: std::env::var("HOME").ok(),
        ..Options::default()
    };
    let text = if q.get("redact").is_none_or(|v| v != "0" && v != "false") {
        let who = Identity::of_this_machine();
        render_redacted(&t, format, &options, &who, &mut Report::default())
    } else {
        render(&t, format, &options)
    };
    text.ok_or((StatusCode::BAD_REQUEST, "ccboard: unknown format\n"))
}

async fn ws(State(s): State<AppState>, headers: HeaderMap, upgrade: WebSocketUpgrade) -> Response {
    if !s
        .hosts
        .as_ref()
        .is_some_and(|names| origin_ok(&headers, names))
    {
        return (StatusCode::FORBIDDEN, "ccboard: reload the page\n").into_response();
    }
    upgrade.on_upgrade(move |socket| session(s, socket))
}

/// One WebSocket: check `hello`, then move frames between the socket and the hub.
async fn session(s: AppState, mut socket: WebSocket) {
    // a socket that never says hello would be held forever (review.md B.9)
    let first = match tokio::time::timeout(s.hello, socket.recv()).await {
        Ok(Some(Ok(Message::Text(text)))) => parse_client(text.as_str()),
        Ok(_) => None,
        Err(_) => {
            let close = CloseFrame {
                code: 4408,
                reason: "hello timeout".into(),
            };
            let _ = socket.send(Message::Close(Some(close))).await;
            return;
        }
    };
    let token_ok =
        matches!(&first, Some(ClientFrame::Hello { token, .. }) if same(token, &s.token));
    if !token_ok {
        let close = CloseFrame {
            code: 4403,
            reason: "bad token".into(),
        };
        let _ = socket.send(Message::Close(Some(close))).await;
        return;
    }
    // after the token: who has none learns nothing about the server. A client of another
    // protocol version (a browser tab left open across an update of `ccboard serve`) is
    // told so and not served: it would send frames this server drops and be sent ones it
    // cannot read (the architecture review of 2026-12-23)
    if !matches!(&first, Some(ClientFrame::Hello { v, .. }) if *v == VERSION) {
        let close = CloseFrame {
            code: 4426,
            reason: format!("this server speaks protocol version {VERSION}: reload the page")
                .into(),
        };
        let _ = socket.send(Message::Close(Some(close))).await;
        return;
    }
    // the hub's lock, so on a blocking thread: two sockets arriving during a slow tick
    // used to hold both async workers, and with them health and every file (issue 32)
    let hub = s.hub.clone();
    let Ok((id, rx)) = tokio::task::spawn_blocking(move || hub.connect()).await else {
        return;
    };
    let (tx, mut out) = tokio::sync::mpsc::channel::<String>(64);
    // the hub's lock may be held for a while (a session caught up, git): frames reach it
    // from a blocking thread, one at a time and in order, never from an async worker
    // (review PRO-6 = SYS-5)
    let (inbox, mut frames) = tokio::sync::mpsc::channel::<String>(64);
    let hub = s.hub.clone();
    let reader = tokio::task::spawn_blocking(move || {
        while let Some(text) = frames.blocking_recv() {
            hub.receive(id, &text);
            hub.wake();
        }
    });
    // the hub's queue is a plain channel: a blocking thread moves it to the socket task
    tokio::task::spawn_blocking(move || {
        while let Ok(text) = rx.recv() {
            if tx.blocking_send(text).is_err() {
                return;
            }
        }
    });
    loop {
        tokio::select! {
            frame = out.recv() => match frame {
                Some(text) => if socket.send(Message::Text(text.into())).await.is_err() { break },
                None => {
                    let close = CloseFrame { code: 1013, reason: "dropped by the server (too far behind, or silent); reconnect".into() };
                    let _ = socket.send(Message::Close(Some(close))).await;
                    break;
                }
            },
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    if inbox.send(text.as_str().to_string()).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_) | Message::Binary(_))) => {}
                _ => break,
            },
        }
    }
    // what the client sent before it went is handled first, then it is gone
    drop(inbox);
    let _ = reader.await;
    let hub = s.hub.clone();
    let _ = tokio::task::spawn_blocking(move || hub.disconnect(id)).await;
}
