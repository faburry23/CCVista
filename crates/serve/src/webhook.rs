//! The webhook (step 6.2): while the `webhook_url` setting is set, each notification event
//! (approval, question, finished, finding, idle, task, budget, compaction) is posted there
//! as JSON with the state only:
//! `{"event","session","turn","state","kind"}`, never anything from the session. Posts go
//! out from one background thread, so the hub never waits for the network; a slow or
//! failing endpoint loses its posts (5 s each, at most 64 waiting), nothing else.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::Duration;

use ccboard_core::shell::{Alert, PageOp, Shell};

/// The JSON body of an alert.
pub fn payload(alert: &Alert) -> String {
    serde_json::to_string(alert).unwrap_or_default()
}

/// The agent every post goes out with: 5 s in all, any status is an answer (the caller
/// reads it), and a redirect is not followed: the server posts to the address in the
/// settings and nowhere else, so a 3xx comes back as its status (security review,
/// 2026-12-23).
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .max_redirects(0)
        .build()
        .new_agent()
}

/// A Shell that posts alerts and hands everything else to the host's own Shell.
pub struct WebhookShell {
    inner: Arc<dyn Shell>,
    queue: SyncSender<(String, String)>,
}

impl WebhookShell {
    /// Wrap the host's Shell; starts the posting thread.
    pub fn new(inner: Arc<dyn Shell>) -> Self {
        let (queue, rx) = sync_channel::<(String, String)>(64);
        std::thread::spawn(move || {
            let agent = agent();
            while let Ok((url, body)) = rx.recv() {
                let sent = agent
                    .post(&url)
                    .header("Content-Type", "application/json")
                    .header("User-Agent", "ccboard")
                    .send(body);
                let host = shown_host(&url);
                match sent {
                    // a redirect (not followed) or a refusal: the post did not arrive
                    Ok(r) if r.status().as_u16() >= 300 => {
                        tracing::warn!(to = %host, status = r.status().as_u16(), "webhook post refused")
                    }
                    Ok(r) => {
                        tracing::debug!(to = %host, status = r.status().as_u16(), "webhook posted")
                    }
                    Err(e) => tracing::warn!(to = %host, error = %e, "webhook post failed"),
                }
            }
        });
        Self { inner, queue }
    }
}

/// A webhook address as the debug log shows it: the scheme and host only. A webhook URL
/// often carries a secret, in its path or query, or as `user:password@` before the host
/// (review SYS-31: that part was logged).
fn shown_host(url: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("", url));
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    if scheme.is_empty() {
        host.to_string()
    } else {
        format!("{scheme}://{host}")
    }
}

impl Shell for WebhookShell {
    fn notify(&self, title: &str, body: &str, session: &str, turn: u32, sound: bool) {
        self.inner.notify(title, body, session, turn, sound);
    }
    fn open_url(&self, url: &str) {
        self.inner.open_url(url);
    }
    fn set_tray(&self, info: &ccboard_core::shell::TrayInfo) {
        self.inner.set_tray(info);
    }
    fn save_file(&self, name: &str, content: &[u8]) -> std::io::Result<Option<PathBuf>> {
        self.inner.save_file(name, content)
    }
    fn page(&self, id: &str, op: PageOp) {
        self.inner.page(id, op);
    }
    // every default method of the trait is forwarded: a method left out here runs the
    // trait's empty default for every host (review SYS-1; `new_window` and `open_path`
    // were missing until 2026-12-11, so "New window" and Edit rules… did nothing in the app)
    fn new_window(&self, session: Option<&str>) {
        self.inner.new_window(session);
    }
    fn open_path(&self, path: &std::path::Path) {
        self.inner.open_path(path);
    }
    fn alert(&self, alert: &Alert) {
        // a full queue (a stuck endpoint) drops the post
        if self
            .queue
            .try_send((alert.url.clone(), payload(alert)))
            .is_err()
        {
            tracing::warn!(event = alert.event, "webhook queue full: post dropped");
        }
        self.inner.alert(alert);
    }
    fn recording(&self, on: bool) {
        // the tray's Recording item follows the settings screen (review SYS-1)
        self.inner.recording(on);
    }
    fn launch_at_login(&self, on: bool) {
        self.inner.launch_at_login(on);
    }
    fn webhook_test(&self, url: &str) -> Result<u16, String> {
        test_post(url)
    }
}

/// The test message: the alerts' shape, with `event` and `state` "test".
pub const TEST_BODY: &str = r#"{"event":"test","session":"","turn":0,"state":"test","kind":null}"#;

/// Post [`TEST_BODY`] to `url` and return the status, whatever it is; an error never
/// shows the address's secret parts (only its scheme and host).
pub fn test_post(url: &str) -> Result<u16, String> {
    let host = shown_host(url);
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("the address must start with https:// or http://".into());
    }
    let agent = agent();
    let sent = agent
        .post(url)
        .header("Content-Type", "application/json")
        .header("User-Agent", "ccboard")
        .send(TEST_BODY);
    match sent {
        Ok(r) => {
            let status = r.status().as_u16();
            tracing::debug!(to = %host, status, "webhook test posted");
            Ok(status)
        }
        Err(e) => {
            let message = e.to_string().replace(url, &host);
            tracing::warn!(to = %host, error = %message, "webhook test failed");
            Err(message)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::shown_host;

    #[test]
    fn the_log_shows_the_host_and_no_secret() {
        let cases = [
            (
                "https://hooks.slack.com/services/T0/B0/s3cret",
                "https://hooks.slack.com",
            ),
            ("https://bot:s3cret@example.org/hook", "https://example.org"),
            ("https://example.org?token=s3cret", "https://example.org"),
            (
                "https://example.org:8443/x#s3cret",
                "https://example.org:8443",
            ),
            ("http://[::1]:9000/x", "http://[::1]:9000"),
        ];
        for (url, shown) in cases {
            assert_eq!(shown_host(url), shown, "{url}");
        }
    }
}
