//! The hub really held (`Hub::hold_for_test`, as a slow tick holds it) never stalls the
//! server's async workers: `connect`, `disconnect` and a user pane's file used to take the
//! hub's lock on them (issue 32). Its own test binary, apart from `slow_hub.rs`, which
//! puts a fake `git` on PATH.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use ccboard_core::paths::Dirs;
use ccboard_core::shell::NoopShell;
use ccboard_serve::{ServeConfig, start};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

/// GET /api/health, waiting at most `limit` for the answer.
fn health_within(port: u16, limit: Duration) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(limit))?;
    let request =
        format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes())?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    Ok(response)
}

/// Sends `request` and leaves the connection open without reading the answer.
fn send_only(port: u16, request: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    stream
}

/// Issue 32: `connect`, `disconnect` and a user pane's file took the hub's lock on the
/// server's two async workers, so two of them during a slow tick stopped health, the
/// board's files and every other socket.
#[test]
fn a_held_hub_leaves_the_server_answering_new_sockets_and_pane_files() {
    let root = std::env::temp_dir().join(format!("ccboard-held-hub-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs {
        claude: root.join("claude"),
        app: root.join("app"),
    };
    for d in [&dirs.app, &dirs.claude.join("projects")] {
        std::fs::create_dir_all(d).unwrap();
    }
    let running = start(ServeConfig {
        dirs,
        project: root.clone(),
        record: false,
        forced_off: false,
        port: 0,
        allow: Vec::new(),
        shell: Arc::new(NoopShell),
        hello_timeout: Duration::from_secs(5),
        frames_own_only: false,
        tailnet_name: None,
        allow_hosts: Vec::new(),
    })
    .unwrap();
    let (port, token) = (running.addr.port(), running.token.clone());
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    // one socket connected before the hub is held: its going away is a `disconnect`
    let mut first = rt.block_on(async {
        let mut request = format!("ws://127.0.0.1:{port}/ws")
            .into_client_request()
            .unwrap();
        let origin = format!("http://127.0.0.1:{port}");
        request
            .headers_mut()
            .insert("Origin", origin.parse().unwrap());
        let (mut ws, _) = tokio_tungstenite::connect_async(request).await.unwrap();
        ws.send(Message::text(format!(
            r#"{{"type": "hello", "v": 1, "token": "{token}", "client": "test"}}"#
        )))
        .await
        .unwrap();
        let welcome = ws.next().await.unwrap().unwrap();
        assert!(welcome.to_text().unwrap().contains("welcome"));
        ws
    });
    let hub = running.hub.clone();
    let held = hub.hold_for_test();
    // while it is held: the first socket goes, three more say hello, three pane files asked
    let mut waiting = Vec::new();
    let said_hello = rt.block_on(async {
        tokio::time::timeout(Duration::from_secs(10), async {
            let _ = first.close(None).await;
            for _ in 0..3 {
                let mut request = format!("ws://127.0.0.1:{port}/ws")
                    .into_client_request()
                    .unwrap();
                let origin = format!("http://127.0.0.1:{port}");
                request
                    .headers_mut()
                    .insert("Origin", origin.parse().unwrap());
                let (mut ws, _) = tokio_tungstenite::connect_async(request).await.unwrap();
                ws.send(Message::text(format!(
                    r#"{{"type": "hello", "v": 1, "token": "{token}", "client": "test"}}"#
                )))
                .await
                .unwrap();
                waiting.push(ws);
            }
        })
        .await
    });
    assert!(
        said_hello.is_ok(),
        "the server stopped taking new sockets while the hub was held"
    );
    let panes: Vec<TcpStream> = (0..3)
        .map(|_| {
            send_only(
                port,
                &format!("GET /panes/none/index.html HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"),
            )
        })
        .collect();
    for n in 0..10 {
        // 10 s: a stalled machine is not a held server; the hub is held until `held` drops
        let answer = health_within(port, Duration::from_secs(10));
        assert!(
            answer.as_ref().is_ok_and(|a| a.contains("\"ok\":true")),
            "health {n}: the server stopped answering while the hub was held: {answer:?}"
        );
    }
    // free again: the sockets that waited are welcomed
    drop(held);
    rt.block_on(async {
        for ws in &mut waiting {
            let welcome = tokio::time::timeout(Duration::from_secs(10), ws.next())
                .await
                .expect("no welcome after the hub was free")
                .unwrap()
                .unwrap();
            assert!(welcome.to_text().unwrap().contains("welcome"));
        }
    });
    drop(panes);
    drop(running);
    let _ = std::fs::remove_dir_all(&root);
}
