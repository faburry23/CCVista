//! `tailscale serve` as a child process for as long as the server runs: HTTPS on this
//! machine's tailnet name, proxied to the loopback port, with the visitor's login in a
//! header (port of the reference's `tailscale.py`).

use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

/// How long `tailscale serve` is watched after its start, for one that ends at once.
pub const START_WAIT: Duration = Duration::from_secs(2);

/// The macOS app's command-line binary.
pub const TAILSCALE_APP: &str = "/Applications/Tailscale.app/Contents/MacOS/Tailscale";

/// The tailscale command: on PATH, else the macOS app's binary.
pub fn cli() -> Option<String> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join("tailscale");
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    Path::new(TAILSCALE_APP)
        .exists()
        .then(|| TAILSCALE_APP.to_string())
}

/// Foreground `tailscale serve`, proxied to our loopback port.
pub fn serve_command(cli: &str, port: u16) -> Vec<String> {
    vec![
        cli.to_string(),
        "serve".into(),
        format!("http://127.0.0.1:{port}"),
    ]
}

/// This machine's tailnet name (`Self.DNSName` without the trailing dot).
pub fn dns_name(cli: &str) -> Option<String> {
    let out = Command::new(cli).args(["status", "--json"]).output().ok()?;
    let status: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let name = status
        .get("Self")?
        .get("DNSName")?
        .as_str()?
        .trim_end_matches('.')
        .to_string();
    (!name.is_empty()).then_some(name)
}

/// The running `tailscale serve`; stopped when dropped.
pub struct Proxy {
    child: Option<Child>,
}

impl Proxy {
    /// Start `tailscale serve` for a port.
    pub fn start(cli: &str, port: u16) -> std::io::Result<Self> {
        Self::spawn(&serve_command(cli, port))
    }

    fn spawn(cmd: &[String]) -> std::io::Result<Self> {
        let child = Command::new(&cmd[0]).args(&cmd[1..]).spawn()?;
        Ok(Self { child: Some(child) })
    }

    /// Its exit status when it ends within `wait`, None while it still runs then: a
    /// `tailscale serve` that cannot serve (HTTPS not enabled for the tailnet, the port
    /// served by something else, logged out) ends at once, and nothing looked (sweep 4,
    /// finding 5).
    pub fn ended_within(&mut self, wait: Duration) -> std::io::Result<Option<ExitStatus>> {
        let Some(child) = self.child.as_mut() else {
            return Ok(None);
        };
        let deadline = Instant::now() + wait;
        loop {
            if let Some(status) = child.try_wait()? {
                // waited for: its pid may be another process's by the time of the drop
                self.child = None;
                return Ok(Some(status));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            std::thread::sleep(Duration::from_millis(20)); // the poll interval
        }
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = stop(&mut child, Duration::from_secs(5));
        }
    }
}

/// Stop `child` as the reference's `Proxy.stop` does: asked first (SIGTERM, so `tailscale
/// serve` can take its route down), then up to `grace` to end, then killed (review SYS-33:
/// it was killed at once). Windows has no such signal: killed.
fn stop(child: &mut Child, grace: Duration) -> std::io::Result<ExitStatus> {
    #[cfg(unix)]
    {
        let asked = Command::new("kill")
            .args(["-TERM", &child.id().to_string()])
            .status()
            .is_ok_and(|s| s.success());
        if asked {
            let deadline = std::time::Instant::now() + grace;
            while std::time::Instant::now() < deadline {
                if let Some(status) = child.try_wait()? {
                    return Ok(status);
                }
                std::thread::sleep(Duration::from_millis(20)); // the poll interval
            }
        }
    }
    #[cfg(not(unix))]
    let _ = grace;
    let _ = child.kill();
    child.wait()
}

#[cfg(test)]
mod tests {
    #[test]
    fn serve_runs_in_the_foreground_to_our_loopback_port() {
        assert_eq!(
            super::serve_command("/x/tailscale", 8123),
            ["/x/tailscale", "serve", "http://127.0.0.1:8123"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_proxy_that_ends_at_once_is_seen_and_one_that_runs_is_not() {
        // sweep 4, finding 5; a shell in place of `tailscale`, which never runs here
        use std::time::Duration;
        let sh = |script: &str| ["sh", "-c", script].map(String::from);
        let mut ended = super::Proxy::spawn(&sh("exit 3")).unwrap();
        let status = ended.ended_within(Duration::from_secs(30)).unwrap();
        assert_eq!(status.and_then(|s| s.code()), Some(3));
        assert!(ended.child.is_none(), "nothing is left to signal");
        let mut runs =
            super::Proxy::spawn(&sh("trap 'exit 0' TERM; while :; do sleep 0.05; done")).unwrap();
        assert_eq!(runs.ended_within(Duration::from_millis(100)).unwrap(), None);
        assert!(runs.child.is_some(), "stopped when dropped");
    }

    /// A shell that runs `script` once it has set its traps, which it says on stdout.
    #[cfg(unix)]
    fn child(script: &str) -> std::process::Child {
        use std::io::BufRead;
        let mut child = std::process::Command::new("sh")
            .args(["-c", script])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        std::io::BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(line, "ready\n");
        child
    }

    #[cfg(unix)]
    #[test]
    fn a_child_is_asked_to_stop_before_it_is_killed() {
        // review SYS-33: `tailscale serve` was killed at once, with no chance to take its
        // route down; the reference sends SIGTERM and waits
        use std::os::unix::process::ExitStatusExt;
        use std::time::Duration;
        let mut polite = child("trap 'exit 0' TERM; echo ready; while :; do sleep 0.05; done");
        let status = super::stop(&mut polite, Duration::from_secs(10)).unwrap();
        assert_eq!(status.code(), Some(0), "it ended on SIGTERM: {status:?}");
        // one that does not end in its time is killed
        let mut deaf = child("trap '' TERM; echo ready; while :; do sleep 0.05; done");
        let status = super::stop(&mut deaf, Duration::from_millis(200)).unwrap();
        assert_eq!(status.signal(), Some(9), "{status:?}");
    }
}
