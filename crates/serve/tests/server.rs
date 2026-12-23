//! The server: health without a token, the page `no-store`, the WebSocket token and
//! Origin rules, the Tailscale identity gate, the export endpoint. Ported from the
//! reference's monitor, serve and tailscale security tests.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;

use ccboard_core::paths::Dirs;
use ccboard_core::shell::NoopShell;
use ccboard_serve::{Running, ServeConfig, running_port, start};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

struct Server {
    root: PathBuf,
    running: Option<Running>,
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.running.take());
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Server {
    fn port(&self) -> u16 {
        self.running.as_ref().unwrap().addr.port()
    }

    fn token(&self) -> String {
        self.running.as_ref().unwrap().token.clone()
    }
}

/// The wait for `hello` in these tests, as the server's own. It was 1 s for every test:
/// a machine that stalled for a second between the connection and the `hello` got 4408
/// where the test asked for 4403 or a welcome (tests' review, 4).
const HELLO: std::time::Duration = std::time::Duration::from_secs(10);
/// The wait in the one test that lets it run out.
const SHORT_HELLO: std::time::Duration = std::time::Duration::from_secs(1);

fn server(allow: &[&str]) -> Server {
    server_waiting(allow, HELLO)
}

/// A server that waits `hello` for a socket's first frame.
fn server_waiting(allow: &[&str], hello: std::time::Duration) -> Server {
    server_with(allow, hello, false)
}

/// The desktop app's server: its own page is served under `frame-src 'self'`.
fn app_server() -> Server {
    server_with(&[], HELLO, true)
}

fn server_with(allow: &[&str], hello: std::time::Duration, frames_own_only: bool) -> Server {
    server_named(allow, hello, frames_own_only, None, &[])
}

/// A server started as `ccboard serve --tailscale` on a machine with that tailnet name.
fn server_behind(allow: &[&str], tailnet_name: &str) -> Server {
    server_named(allow, HELLO, false, Some(tailnet_name), &[])
}

/// A server started as `ccboard serve --allow-host <name>`, once per name.
fn server_also_named(allow: &[&str], allow_hosts: &[&str]) -> Server {
    server_named(allow, HELLO, false, None, allow_hosts)
}

fn server_named(
    allow: &[&str],
    hello: std::time::Duration,
    frames_own_only: bool,
    tailnet_name: Option<&str>,
    allow_hosts: &[&str],
) -> Server {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let root = std::env::temp_dir().join(format!(
        "ccboard-serve-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let dirs = Dirs {
        claude: root.join("claude"),
        app: root.join("app"),
    };
    std::fs::create_dir_all(dirs.app.join("archive")).unwrap();
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/mixed.jsonl");
    std::fs::copy(fixture, dirs.app.join("archive/s1.jsonl")).unwrap();
    let cfg = ServeConfig {
        dirs,
        project: root.join("proj"),
        record: false,
        forced_off: false,
        port: 0,
        allow: allow.iter().map(|a| a.to_string()).collect(),
        shell: Arc::new(NoopShell),
        hello_timeout: hello,
        frames_own_only,
        tailnet_name: tailnet_name.map(str::to_string),
        allow_hosts: allow_hosts.iter().map(|h| h.to_string()).collect(),
    };
    Server {
        running: Some(start(cfg).unwrap()),
        root,
    }
}

/// A raw HTTP/1.1 GET: (status, headers and body as text).
fn get(port: u16, path: &str, headers: &[(&str, &str)]) -> (u16, String) {
    get_as(port, Some(&format!("127.0.0.1:{port}")), path, headers)
}

/// The same, with the `Host` the request names (`None`: no such header, HTTP/1.0).
fn get_as(port: u16, host: Option<&str>, path: &str, headers: &[(&str, &str)]) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut request = match host {
        Some(host) => format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n"),
        None => format!("GET {path} HTTP/1.0\r\n"),
    };
    let upgrade = headers.iter().any(|(k, _)| *k == "Upgrade");
    if !upgrade {
        request += "Connection: close\r\n";
    }
    for (k, v) in headers {
        request += &format!("{k}: {v}\r\n");
    }
    request += "\r\n";
    stream.write_all(request.as_bytes()).unwrap();
    // to the end; an upgrade's connection stays open, so only the answer's head is read
    let mut response = String::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk).unwrap();
        response += &String::from_utf8_lossy(&chunk[..n]);
        if n == 0 || (upgrade && response.contains("\r\n\r\n")) {
            break;
        }
    }
    let status = response
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, response)
}

#[test]
fn health_needs_no_token_and_the_page_is_not_cached() {
    let s = server(&[]);
    let (status, body) = get(s.port(), "/api/health", &[]);
    assert_eq!(status, 200);
    assert!(body.contains("\"ok\":true"));
    let (status, page) = get(s.port(), "/", &[]);
    assert_eq!(status, 200);
    assert!(page.to_lowercase().contains("cache-control: no-store"));
    assert!(
        page.contains("<title>ccboard</title>"),
        "the embedded placeholder page"
    );
    assert_eq!(get(s.port(), "/no/such/file.js", &[]).0, 404);
}

#[test]
fn the_server_says_where_it_listens_while_it_runs() {
    let mut s = server(&[]);
    let app = s.root.join("app");
    assert_eq!(running_port(&app), Some(s.port()));
    drop(s.running.take());
    assert_eq!(running_port(&app), None);
}

async fn ws_connect(
    port: u16,
    origin: Option<&str>,
) -> Result<
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    u16,
> {
    let mut request = format!("ws://127.0.0.1:{port}/ws")
        .into_client_request()
        .unwrap();
    if let Some(origin) = origin {
        request
            .headers_mut()
            .insert("Origin", origin.parse().unwrap());
    }
    match tokio_tungstenite::connect_async(request).await {
        Ok((ws, _)) => Ok(ws),
        Err(tokio_tungstenite::tungstenite::Error::Http(r)) => Err(r.status().as_u16()),
        Err(e) => panic!("{e}"),
    }
}

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

#[test]
fn a_bad_token_is_closed_with_4403() {
    let s = server(&[]);
    rt().block_on(async {
        let mut ws = ws_connect(s.port(), None).await.unwrap();
        ws.send(Message::text(
            r#"{"type": "hello", "v": 1, "token": "wrong", "client": "test"}"#,
        ))
        .await
        .unwrap();
        let msg = ws.next().await.unwrap().unwrap();
        let Message::Close(Some(close)) = msg else {
            panic!("{msg:?}")
        };
        assert_eq!(u16::from(close.code), 4403);
    });
}

#[test]
fn a_socket_that_never_says_hello_is_closed_with_4408() {
    // review.md B.9
    let s = server_waiting(&[], SHORT_HELLO);
    rt().block_on(async {
        let mut ws = ws_connect(s.port(), None).await.unwrap();
        let msg = tokio::time::timeout(SHORT_HELLO * 10, ws.next())
            .await
            .expect("closed by the server")
            .unwrap()
            .unwrap();
        let Message::Close(Some(close)) = msg else {
            panic!("{msg:?}")
        };
        assert_eq!(u16::from(close.code), 4408);
    });
}

#[test]
fn the_right_token_gets_welcome_and_a_subscription() {
    let s = server(&[]);
    let token = s.token();
    rt().block_on(async {
        let mut ws = ws_connect(s.port(), Some(&format!("http://127.0.0.1:{}", s.port())))
            .await
            .unwrap();
        ws.send(Message::text(format!(
            r#"{{"type": "hello", "v": 1, "token": "{token}", "client": "test"}}"#
        )))
        .await
        .unwrap();
        let first: serde_json::Value =
            serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(first["type"], "welcome");
        // the running sessions, right after welcome (note 30)
        let live: serde_json::Value =
            serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(live["type"], "live");
        ws.send(Message::text(
            r#"{"type": "subscribe", "sub": "main", "project": null, "history": "all"}"#,
        ))
        .await
        .unwrap();
        let next: serde_json::Value =
            serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(next["type"], "none", "the project has no session");
        ws.send(Message::text(r#"{"type": "ping"}"#)).await.unwrap();
        let pong: serde_json::Value =
            serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(pong["type"], "pong");
    });
}

#[test]
fn a_foreign_origin_is_refused() {
    let s = server(&[]);
    rt().block_on(async {
        assert_eq!(
            ws_connect(s.port(), Some("https://evil.example"))
                .await
                .err(),
            Some(403)
        );
    });
}

const UPGRADE: [(&str, &str); 4] = [
    ("Connection", "Upgrade"),
    ("Upgrade", "websocket"),
    ("Sec-WebSocket-Version", "13"),
    ("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ=="),
];

#[test]
fn a_forwarded_host_makes_no_foreign_origin_the_boards() {
    // the second security review of 2026-12-23: the Origin check took `X-Forwarded-Host`
    // before `Host` from any client, so the upgrade with a foreign Origin and that
    // header of the same name was accepted on a server with no proxy in front
    let upgrade = |port: u16, host: &str, more: &[(&str, &str)]| {
        let headers: Vec<(&str, &str)> = UPGRADE.iter().chain(more).copied().collect();
        get_as(port, Some(host), "/ws", &headers).0
    };
    let foreign = [
        ("Origin", "https://evil.example"),
        ("X-Forwarded-Host", "evil.example"),
    ];
    let s = server(&[]);
    let local = format!("127.0.0.1:{}", s.port());
    assert_eq!(
        upgrade(s.port(), &local, &foreign[..1]),
        403,
        "a foreign Origin"
    );
    assert_eq!(
        upgrade(s.port(), &local, &foreign),
        403,
        "with its forwarded host"
    );
    let own = format!("http://{local}");
    assert_eq!(upgrade(s.port(), &local, &[("Origin", &own)]), 101);
    // behind `tailscale serve` the forwarded host counts when it is the tailnet name,
    // whichever Host the proxy hands on; no other forwarded name does
    let s = server_behind(&[], "mac.made-up.ts.net");
    let local = format!("127.0.0.1:{}", s.port());
    let me = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "me@example.com"),
        ("Origin", "https://mac.made-up.ts.net"),
        ("X-Forwarded-Host", "mac.made-up.ts.net"),
    ];
    assert_eq!(upgrade(s.port(), &local, &me), 101);
    assert_eq!(upgrade(s.port(), "mac.made-up.ts.net", &me[..3]), 101);
    let other = [me[0], me[1], foreign[0], foreign[1]];
    assert_eq!(upgrade(s.port(), &local, &other), 403);
    // and so a name of `--allow-host`
    let s = server_also_named(&[], &["board.example"]);
    let local = format!("127.0.0.1:{}", s.port());
    let proxied = [
        ("Origin", "https://board.example"),
        ("X-Forwarded-Host", "board.example"),
    ];
    assert_eq!(upgrade(s.port(), &local, &proxied), 101);
    assert_eq!(upgrade(s.port(), &local, &foreign), 403);
}

#[test]
fn a_request_for_another_host_is_refused_on_every_route() {
    // security review, 2026-12-23: a page on a made-up name that resolves to 127.0.0.1
    // (DNS rebinding) reaches the server as its own origin; its requests name that host
    let s = server(&[]);
    install_letters(&s);
    let port = s.port();
    let foreign = [
        "evil.example:9".to_string(),
        format!("evil.example:{port}"),
        "127.0.0.1:".to_string(),
        "127.0.0.1:+9".to_string(),
        "127.0.0.1:99999".to_string(),
        "127.0.0.1.".to_string(),
        format!("host.docker.internal:{port}"),
        format!("127.0.0.1.evil.example:{port}"),
        format!("localhost.evil.example:{port}"),
        format!("user@127.0.0.1:{port}"),
        String::new(),
    ];
    for host in &foreign {
        for path in [
            "/",
            "/api/health",
            "/panes/letters/index.html",
            "/assets/x.js",
        ] {
            let (status, text) = get_as(port, Some(host), path, &[]);
            assert_eq!(status, 403, "{path} as {host:?}: {text}");
            assert!(
                !text.contains("letters") && !text.contains("\"ok\""),
                "{text}"
            );
        }
        let (status, text) = get_as(port, Some(host), "/ws", &UPGRADE);
        assert_eq!(status, 403, "the upgrade as {host:?}: {text}");
    }
    // no Host at all (HTTP/1.0)
    assert_eq!(get_as(port, None, "/api/health", &[]).0, 403);
    // the headers `tailscale serve` adds do not make a foreign host the proxy's: this
    // server was not started behind it
    let proxied = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("X-Forwarded-Host", "evil.example"),
        ("Tailscale-User-Login", "me@example.com"),
    ];
    assert_eq!(get_as(port, Some("evil.example"), "/", &proxied).0, 403);
}

#[test]
fn the_three_local_names_are_this_server() {
    let s = server(&[]);
    install_letters(&s);
    let port = s.port();
    for host in [
        format!("127.0.0.1:{port}"),
        format!("localhost:{port}"),
        format!("LOCALHOST:{port}"),
        format!("[::1]:{port}"),
    ] {
        for path in ["/", "/api/health", "/panes/letters/index.html"] {
            let (status, text) = get_as(port, Some(&host), path, &[]);
            assert_eq!(status, 200, "{path} as {host}: {text}");
        }
        let (status, text) = get_as(port, Some(&host), "/ws", &UPGRADE);
        assert_eq!(status, 101, "the upgrade as {host}: {text}");
    }
}

#[test]
fn a_local_name_is_this_server_at_any_port() {
    // the second review of 2026-12-23: the port in `Host` is the one the browser asked
    // for, which is not the server's behind `ssh -L 9000:127.0.0.1:<port>`; the name
    // must still be this machine's own, so a page on a made-up name is refused as before
    let s = server(&[]);
    let port = s.port();
    let other = if port == 9000 { 9001 } else { 9000 };
    for host in [
        format!("localhost:{other}"),
        format!("127.0.0.1:{other}"),
        format!("[::1]:{other}"),
        "localhost".to_string(),
        "127.0.0.1".to_string(),
    ] {
        assert_eq!(
            get_as(port, Some(&host), "/api/health", &[]).0,
            200,
            "{host}"
        );
        let (status, text) = get_as(port, Some(&host), "/ws", &UPGRADE);
        assert_eq!(status, 101, "the upgrade as {host}: {text}");
    }
    for host in [
        format!("localhost.evil.example:{other}"),
        format!("evil.example:{other}"),
    ] {
        assert_eq!(
            get_as(port, Some(&host), "/api/health", &[]).0,
            403,
            "{host}"
        );
    }
}

#[test]
fn a_name_given_with_allow_host_is_this_server_too() {
    // the second review of 2026-12-23: a `tailscale serve` or a reverse proxy started
    // by hand, and a container reaching this machine, name the server otherwise; with
    // no setting each was answered 403
    let me = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "me@example.com"),
    ];
    let s = server_also_named(
        &["me@example.com"],
        &[
            "Mac.made-up.ts.net",
            "host.docker.internal",
            "board.example:8443",
        ],
    );
    let port = s.port();
    for (host, headers) in [
        ("mac.made-up.ts.net".to_string(), &me[..]),
        ("mac.made-up.ts.net:443".to_string(), &me[..]),
        (format!("host.docker.internal:{port}"), &[][..]),
        ("HOST.docker.internal".to_string(), &[][..]),
        ("board.example:8443".to_string(), &[][..]),
    ] {
        let (status, text) = get_as(port, Some(&host), "/api/health", headers);
        assert_eq!(status, 200, "{host}: {text}");
    }
    // a name with a port is that address only; no other name is let in with them
    for host in [
        "board.example",
        "board.example:9",
        "x.host.docker.internal",
        "host.docker.internal.evil.example",
        "host.docker.internal:",
        "evil.example",
    ] {
        assert_eq!(
            get_as(port, Some(host), "/api/health", &[]).0,
            403,
            "{host}"
        );
    }
    // the logins allowed are still asked of a proxied request
    let you = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "you@example.com"),
    ];
    assert_eq!(
        get_as(port, Some("mac.made-up.ts.net"), "/api/health", &you).0,
        403
    );
    // without the flag the same names are refused, and the answer names the flag
    let plain = server(&[]);
    let (status, text) = get_as(
        plain.port(),
        Some(&format!("host.docker.internal:{}", plain.port())),
        "/api/health",
        &[],
    );
    assert_eq!(status, 403);
    assert!(text.contains("--allow-host"), "{text}");
}

#[test]
fn behind_tailscale_the_tailnet_name_is_this_server_too() {
    // `ccboard serve --tailscale`: `tailscale serve` hands the request on with the
    // name the visitor asked for
    let s = server_behind(&[], "Mac.made-up.ts.net");
    let port = s.port();
    let me = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "me@example.com"),
    ];
    for host in ["mac.made-up.ts.net", "mac.made-up.ts.net:443"] {
        assert_eq!(get_as(port, Some(host), "/", &me).0, 200, "{host}");
    }
    assert_eq!(
        get_as(port, Some(&format!("localhost:{port}")), "/", &[]).0,
        200
    );
    for host in [
        "evil.example",
        "mac.made-up.ts.net.evil.example",
        "mac.made-up.ts.net:9",
    ] {
        assert_eq!(get_as(port, Some(host), "/", &me).0, 403, "{host}");
    }
}

#[test]
fn a_proxied_request_needs_a_tailscale_login() {
    let s = server(&[]);
    assert_eq!(
        get(s.port(), "/", &[("X-Forwarded-For", "100.64.0.2")]).0,
        403
    );
    let me = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "me@example.com"),
    ];
    assert_eq!(get(s.port(), "/", &me).0, 200);
    assert_eq!(
        get(
            s.port(),
            "/api/health",
            &[("X-Forwarded-For", "100.64.0.2")]
        )
        .0,
        403,
        "health too"
    );
}

#[test]
fn only_allowed_logins_pass() {
    let s = server(&["me@example.com"]);
    let me = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "me@example.com"),
    ];
    let other = [
        ("X-Forwarded-For", "100.64.0.2"),
        ("Tailscale-User-Login", "you@example.com"),
    ];
    assert_eq!(get(s.port(), "/", &me).0, 200);
    assert_eq!(get(s.port(), "/", &other).0, 403);
    assert_eq!(get(s.port(), "/", &[]).0, 200, "this machine itself");
}

#[test]
fn export_needs_the_token() {
    let s = server(&[]);
    assert_eq!(get(s.port(), "/api/export/s1?format=md", &[]).0, 401);
    let auth = format!("Bearer {}", s.token());
    let (status, body) = get(
        s.port(),
        "/api/export/s1?format=md",
        &[("Authorization", &auth)],
    );
    assert_eq!(status, 200);
    assert!(body.contains("Fix the greeting"));
    // a separator, a colon (a drive on Windows, issue 37) or a dot first (issue 39)
    for bad in ["..%2Fx", "C:x", ".x", "."] {
        assert_eq!(
            get(
                s.port(),
                &format!("/api/export/{bad}?format=md"),
                &[("Authorization", &auth)]
            )
            .0,
            400,
            "{bad}"
        );
    }
    assert_eq!(
        get(
            s.port(),
            "/api/export/nope?format=md",
            &[("Authorization", &auth)]
        )
        .0,
        404
    );
}

#[test]
fn stopping_returns_while_a_board_is_still_connected() {
    // the desktop app stops the server on the main thread when it quits; a board
    // connected at that moment must not keep it waiting (issues.md 1)
    let mut s = server(&[]);
    let token = s.token();
    let port = s.port();
    let (connected, is_connected) = std::sync::mpsc::channel();
    let client = std::thread::spawn(move || {
        rt().block_on(async {
            let mut ws = ws_connect(port, None).await.unwrap();
            ws.send(Message::text(format!(
                r#"{{"type": "hello", "v": 1, "token": "{token}", "client": "test"}}"#
            )))
            .await
            .unwrap();
            let _ = ws.next().await; // the welcome
            let _ = connected.send(());
            while let Some(Ok(_)) = ws.next().await {} // stay connected until the server goes
        })
    });
    is_connected
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let running = s.running.take().unwrap();
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        running.stop();
        let _ = done.send(());
    });
    assert!(
        wait.recv_timeout(std::time::Duration::from_secs(5)).is_ok(),
        "stop() still waiting after 5 s with a board connected"
    );
    let _ = client.join();
}

/// The `Content-Security-Policy` headers of a raw response, as sent (issue 22).
fn policies(text: &str) -> Vec<String> {
    let head = text.split("\r\n\r\n").next().unwrap_or("");
    head.lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("content-security-policy"))
        .map(|(_, value)| value.trim().to_string())
        .collect()
}

/// A made-up pane `letters`, installed in the server's app folder.
fn install_letters(s: &Server) {
    let folder = s.root.join("pane-src");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("index.html"), "<p>letters</p>").unwrap();
    std::fs::write(
        folder.join("manifest.json"),
        r#"{"id": "letters", "title": "Letters"}"#,
    )
    .unwrap();
    ccboard_core::panes::install(
        &s.root.join("app"),
        &folder,
        &ccboard_core::panes::Accepted::default(),
    )
    .unwrap();
}

#[test]
fn the_apps_page_lets_its_frames_load_only_the_boards_own_pages() {
    // issue 22: a user pane's frame cannot go to another site inside the app's window
    let s = app_server();
    for path in [
        "/?app=1",
        "/?token=abc&follow=any&app=1",
        "/?follow=any&app=1&window=w2",
        "/index.html?app=1",
    ] {
        let (status, text) = get(s.port(), path, &[]);
        assert_eq!(status, 200, "{path}");
        assert_eq!(policies(&text), ["frame-src 'self'"], "{path}: {text}");
    }
    // the same server's page in a browser tab (the app's Help menu): its web page pane
    // frames other sites, so no policy; nor on anything that is not the page
    for path in [
        "/",
        "/?token=abc&follow=any",
        "/?app=0",
        "/?xapp=1",
        "/?app=10",
        "/index.html",
        "/api/health?app=1",
    ] {
        let (status, text) = get(s.port(), path, &[]);
        assert_eq!(status, 200, "{path}");
        assert_eq!(policies(&text), [""; 0], "{path}: {text}");
    }
}

#[test]
fn ccboard_serve_sends_its_page_with_no_policy() {
    // a browser tab's web page pane is an iframe of another site
    let s = server(&[]);
    for path in ["/", "/?app=1", "/index.html", "/index.html?app=1"] {
        let (status, text) = get(s.port(), path, &[]);
        assert_eq!(status, 200, "{path}");
        assert_eq!(policies(&text), [""; 0], "{path}: {text}");
    }
}

#[test]
fn a_user_panes_file_keeps_its_own_policy_on_the_apps_server() {
    for s in [app_server(), server(&[])] {
        install_letters(&s);
        for path in [
            "/panes/letters/index.html",
            "/panes/letters/index.html?app=1",
        ] {
            let (status, text) = get(s.port(), path, &[]);
            assert_eq!(status, 200, "{path}");
            let sent = policies(&text);
            assert_eq!(sent.len(), 1, "{path}: {text}");
            assert_eq!(
                sent[0],
                ccboard_core::panes::csp(&ccboard_core::panes::Accepted::default()),
                "{path}"
            );
            assert!(sent[0].starts_with("default-src 'none'"), "{path}: {text}");
            assert!(!sent[0].contains("frame-src 'self'"), "{path}: {text}");
        }
    }
}

#[test]
fn user_pane_files_are_served_under_their_csp() {
    let s = server(&[]);
    let folder = s.root.join("pane-src");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("index.html"), "<p>letters</p>").unwrap();
    std::fs::write(
        folder.join("manifest.json"),
        r#"{"id": "letters", "title": "Letters", "permissions": {"network": ["https://api.example.com"]}}"#,
    )
    .unwrap();
    ccboard_core::panes::install(
        &s.root.join("app"),
        &folder,
        &ccboard_core::panes::Accepted::default(),
    )
    .unwrap();
    let (status, text) = get(s.port(), "/panes/letters/index.html", &[]);
    assert_eq!(status, 200);
    let lower = text.to_lowercase();
    assert!(
        lower.contains("content-security-policy: default-src 'none'"),
        "{text}"
    );
    assert!(
        lower.contains("connect-src 'none'"),
        "the origin was not accepted at install: {text}"
    );
    assert!(lower.contains("x-content-type-options: nosniff"));
    // issue 39: sandboxed by the header too, for a page opened outside the board's frame
    assert!(lower.contains("; sandbox allow-scripts\r\n"), "{text}");
    assert!(text.ends_with("<p>letters</p>"));
    for missing in [
        "/panes/letters/ccboard-install.json",
        "/panes/letters/manifest.jsonx",
        "/panes/nobody/index.html",
        "/panes/letters/..%2F..%2Fserver.json",
    ] {
        assert_eq!(get(s.port(), missing, &[]).0, 404, "{missing}");
    }
}

#[test]
fn a_panes_install_record_is_not_served_under_another_spelling() {
    // security review, 2026-12-23: on a file system that ignores case (macOS, Windows)
    // `CCBOARD-INSTALL.JSON` is the install record too, and was served (200). `ſ`
    // (U+017F) folds to `s` on APFS; `%2E` is a dot.
    let s = server(&[]);
    let folder = s.root.join("pane-case");
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    std::fs::write(folder.join("index.html"), "<p>letters</p>").unwrap();
    std::fs::write(folder.join("sub/Notes.txt"), "notes").unwrap();
    std::fs::write(
        folder.join("manifest.json"),
        r#"{"id": "letters", "title": "Letters"}"#,
    )
    .unwrap();
    let app = s.root.join("app");
    ccboard_core::panes::install(&app, &folder, &ccboard_core::panes::Accepted::default()).unwrap();
    // a hidden file in the installed folder (the install copies none)
    std::fs::write(app.join("panes/letters/.Secret"), "hidden").unwrap();
    assert_eq!(get(s.port(), "/panes/letters/index.html", &[]).0, 200);
    assert_eq!(get(s.port(), "/panes/letters/sub/Notes.txt", &[]).0, 200);
    for refused in [
        "/panes/letters/ccboard-install.json",
        "/panes/letters/CCBOARD-INSTALL.JSON",
        "/panes/letters/Ccboard-Install.Json",
        "/panes/letters/ccboard-in%C5%BFtall.json",
        "/panes/letters/sub/../ccboard-INSTALL.json",
        "/panes/letters/sub/%2E%2E/CCBOARD-install.json",
        "/panes/letters/.Secret",
        "/panes/letters/.SECRET",
        "/panes/letters/%2ESecret",
    ] {
        let (status, text) = get(s.port(), refused, &[]);
        assert_eq!(status, 404, "{refused}: {text}");
    }
}

#[test]
fn a_user_panes_files_are_served_as_what_they_are() {
    // issue 39 (sweep 3, finding 8): with `nosniff`, a page named `index.htm` or a
    // `.wasm` module served as `application/octet-stream` is not drawn or not loaded
    let s = server(&[]);
    let folder = s.root.join("pane-kinds");
    std::fs::create_dir_all(&folder).unwrap();
    let kinds = [
        ("index.htm", "text/html; charset=utf-8"),
        ("photo.jpg", "image/jpeg"),
        ("photo.jpeg", "image/jpeg"),
        ("moving.gif", "image/gif"),
        ("small.webp", "image/webp"),
        ("module.wasm", "application/wasm"),
        ("notes.txt", "text/plain; charset=utf-8"),
        ("app.js.map", "application/json"),
        // as before
        ("app.js", "text/javascript; charset=utf-8"),
        ("data.bin", "application/octet-stream"),
    ];
    for (name, _) in kinds {
        std::fs::write(folder.join(name), "x").unwrap();
    }
    std::fs::write(
        folder.join("manifest.json"),
        r#"{"id": "kinds", "title": "Kinds", "entry": "index.htm"}"#,
    )
    .unwrap();
    ccboard_core::panes::install(
        &s.root.join("app"),
        &folder,
        &ccboard_core::panes::Accepted::default(),
    )
    .unwrap();
    for (name, kind) in kinds {
        let (status, text) = get(s.port(), &format!("/panes/kinds/{name}"), &[]);
        assert_eq!(status, 200, "{name}");
        let lower = text.to_lowercase();
        assert!(
            lower.contains(&format!("content-type: {kind}\r\n")),
            "{name} is served as {kind}: {text}"
        );
    }
}

#[cfg(unix)]
#[test]
fn the_data_folder_and_the_servers_file_are_their_users_only() {
    // security review, 2026-12-23: a server that made the data folder made it 0755, and
    // server.json 0644
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let root = std::env::temp_dir().join(format!("ccboard-serve-mode-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let config = |app: &str| ServeConfig {
        dirs: Dirs {
            claude: root.join("claude"),
            app: root.join(app),
        },
        project: root.join("proj"),
        record: false,
        forced_off: false,
        port: 0,
        allow: Vec::new(),
        shell: Arc::new(NoopShell),
        hello_timeout: HELLO,
        frames_own_only: false,
        tailnet_name: None,
        allow_hosts: Vec::new(),
    };
    // no folder yet
    let new = start(config("new")).unwrap();
    // a folder the user made, with a file an earlier server left
    let theirs = root.join("theirs");
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(theirs.join("server.json"), "{}").unwrap();
    std::fs::set_permissions(
        theirs.join("server.json"),
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    let old = start(config("theirs")).unwrap();
    let got = [
        mode(&root.join("new")),
        mode(&root.join("new/server.json")),
        mode(&theirs),
        mode(&theirs.join("server.json")),
    ];
    drop((new, old));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(got.map(|m| format!("{m:o}")), ["700", "600", "755", "600"]);
}

#[test]
fn a_server_that_stops_leaves_the_running_ones_file() {
    // review SYS-20: each server writes <app dir>/server.json and whichever stopped first
    // removed it: with the app and `ccboard serve` both up, `ccboard audit` said no
    // server ran while one listened
    let root = std::env::temp_dir().join(format!("ccboard-serve-two-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs {
        claude: root.join("claude"),
        app: root.join("app"),
    };
    std::fs::create_dir_all(dirs.app.join("archive")).unwrap();
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let config = || ServeConfig {
        dirs: dirs.clone(),
        project: root.join("proj"),
        record: false,
        forced_off: false,
        port: 0,
        allow: Vec::new(),
        shell: Arc::new(NoopShell),
        hello_timeout: HELLO,
        frames_own_only: false,
        tailnet_name: None,
        allow_hosts: Vec::new(),
    };
    let first = start(config()).unwrap();
    let second = start(config()).unwrap();
    let port = second.addr.port();
    drop(first);
    let info: serde_json::Value = std::fs::read(dirs.app.join("server.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    assert_eq!(info["port"], port, "the running server's file stays");
    drop(second);
    let gone = !dirs.app.join("server.json").exists();
    let _ = std::fs::remove_dir_all(&root);
    assert!(gone, "and goes with it");
}
