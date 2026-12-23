//! The protocol version in `hello` is read (the architecture review of 2026-12-23,
//! change 1): a client that speaks another version is closed with 4426 and told so, after
//! its token was checked.

use std::path::PathBuf;
use std::sync::Arc;

use ccboard_core::paths::Dirs;
use ccboard_core::protocol::frames::VERSION;
use ccboard_core::shell::NoopShell;
use ccboard_serve::{HELLO_TIMEOUT, Running, ServeConfig, start};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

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

fn server() -> Server {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let root = std::env::temp_dir().join(format!(
        "ccboard-serve-ver-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let dirs = Dirs {
        claude: root.join("claude"),
        app: root.join("app"),
    };
    std::fs::create_dir_all(&dirs.app).unwrap();
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let cfg = ServeConfig {
        dirs,
        project: root.join("proj"),
        record: false,
        forced_off: false,
        port: 0,
        allow: Vec::new(),
        shell: Arc::new(NoopShell),
        hello_timeout: HELLO_TIMEOUT,
        frames_own_only: false,
        tailnet_name: None,
        allow_hosts: Vec::new(),
    };
    Server {
        running: Some(start(cfg).unwrap()),
        root,
    }
}

/// The server's first message after this `hello`.
fn answer_to(s: &Server, hello: Value) -> Message {
    let port = s.running.as_ref().unwrap().addr.port();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws"))
                .await
                .unwrap();
            ws.send(Message::text(hello.to_string())).await.unwrap();
            ws.next().await.unwrap().unwrap()
        })
}

fn token(s: &Server) -> String {
    s.running.as_ref().unwrap().token.clone()
}

#[test]
fn a_hello_of_another_protocol_version_is_closed_with_4426_and_told_to_reload() {
    let s = server();
    for v in [json!(VERSION + 1), json!(0), Value::Null] {
        let mut hello = json!({"type": "hello", "token": token(&s), "client": "board"});
        if !v.is_null() {
            hello["v"] = v.clone();
        }
        let msg = answer_to(&s, hello);
        let Message::Close(Some(close)) = msg else {
            panic!("v {v}: taken as this server's version: {msg:?}")
        };
        assert_eq!(u16::from(close.code), 4426, "v {v}");
        assert_eq!(
            close.reason.as_str(),
            format!("this server speaks protocol version {VERSION}: reload the page"),
            "v {v}"
        );
    }
}

#[test]
fn a_hello_of_this_protocol_version_is_welcomed_with_it() {
    let s = server();
    let hello = json!({"type": "hello", "v": VERSION, "token": token(&s), "client": "board"});
    let Message::Text(text) = answer_to(&s, hello) else {
        panic!("no welcome")
    };
    let frame: Value = serde_json::from_str(text.as_str()).unwrap();
    assert_eq!(
        (&frame["type"], &frame["v"]),
        (&json!("welcome"), &json!(VERSION))
    );
}

#[test]
fn a_wrong_token_is_refused_before_the_version_is_looked_at() {
    // who has no token learns nothing about the server, its protocol version included
    let s = server();
    let hello = json!({"type": "hello", "v": VERSION + 1, "token": "wrong", "client": "board"});
    let Message::Close(Some(close)) = answer_to(&s, hello) else {
        panic!("not closed")
    };
    assert_eq!(u16::from(close.code), 4403);
}
