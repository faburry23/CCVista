//! The `ccvista` command, run as a program on fixtures in temporary folders.

use std::path::{Path, PathBuf};
use std::time::Instant;

use assert_cmd::Command;
use serde_json::{Value, json};

/// A speed budget for the opt-in bench (`make bench`): the owner's Mac's figure, times
/// `CCVISTA_BENCH_SLACK` when set. CI sets 1.5: GitHub's shared macOS runners vary by a
/// third from run to run, and the budgets leave about 15 % (bench.yml).
fn budget(on_the_mac: f64) -> f64 {
    let slack = std::env::var("CCVISTA_BENCH_SLACK")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|s| *s >= 1.0)
        .unwrap_or(1.0);
    on_the_mac * slack
}

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

/// Claude Code's and CCVista's folders under a fresh temporary folder.
struct Env {
    root: PathBuf,
}

impl Env {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("ccvista-cli-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["claude/projects", "claude/sessions", "app/archive", "work"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let root = ccvista_core::paths::canonical(&root).unwrap();
        Self { root }
    }

    fn claude(&self) -> PathBuf {
        self.root.join("claude")
    }

    fn app(&self) -> PathBuf {
        self.root.join("app")
    }

    fn work(&self) -> PathBuf {
        self.root.join("work")
    }

    fn cmd(&self) -> Command {
        let mut cmd = Command::cargo_bin("ccvista").unwrap();
        cmd.env("CLAUDE_CONFIG_DIR", self.claude())
            .env("CCVISTA_DIR", self.app())
            .env("HOME", &self.root)
            .env_remove("CCVISTA_DEBUG") // a developer's own setting must not change a test
            .current_dir(self.work());
        cmd
    }

    /// A fixture as a session log of the `work` folder.
    fn log(&self, fixture: &str, id: &str) -> PathBuf {
        let dir = self.claude().join("projects").join(encode(&self.work()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{id}.jsonl"));
        std::fs::copy(fixtures().join(fixture), &path).unwrap();
        path
    }

    fn archive(&self, fixture: &str, id: &str) {
        let to = self.app().join("archive").join(format!("{id}.jsonl"));
        // written, not copied: `fs::copy` keeps the fixture's mtime on macOS, and `clean`
        // judges an archived session's age by it against the real clock (the tests
        // review of 2026-12-22: "recent ones stay" would fail from 2027-01-02 on)
        let text = std::fs::read(fixtures().join(fixture)).unwrap();
        std::fs::write(to, text).unwrap();
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn encode(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

fn stdout(cmd: &mut Command) -> (String, i32) {
    let out = cmd.output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

// ---- help -----------------------------------------------------------------------------

#[test]
fn help_lists_no_internal_command_and_each_still_answers() {
    // `hook` is run by Claude Code and `measure` by `make measure`: neither is for a
    // user to find, as `dump-frames` and `follow` already were not
    let env = Env::new();
    let (out, code) = stdout(env.cmd().arg("--help"));
    assert_eq!(code, 0, "{out}");
    let listed: Vec<&str> = out
        .lines()
        .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert!(
        listed.contains(&"status") && listed.contains(&"init"),
        "{out}"
    );
    for internal in ["hook", "measure", "dump-frames", "follow"] {
        assert!(!listed.contains(&internal), "{internal} is listed:\n{out}");
    }
    let (out, code) = stdout(env.cmd().args(["hook", "--help"]));
    assert!(code == 0 && out.contains("--carry-over"), "{out}");
    let (out, code) = stdout(env.cmd().args(["measure", "--help"]));
    assert!(code == 0 && out.contains("--seconds"), "{out}");
}

#[test]
fn a_spelled_out_yes_is_yes_wherever_a_command_asks() {
    // `panes install` took `y`, `Y` and `yes`; `init`, `config import` and
    // `import-ccview` only `y` and `Y`, so `yes` there meant no. One set now.
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("Yes\n"));
    assert!(out.contains("Nothing changed.") && code == 0, "{out}");
    assert!(!settings.exists(), "only y, Y and yes");
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("yes\n"));
    assert!(out.contains("Added to") && code == 0, "{out}");
    assert!(settings.exists());

    let file = env.work().join("ccvista-settings.json");
    let config = json!({"ccvista": 1, "settings": {"theme": "dark"}, "layouts": {}});
    std::fs::write(&file, config.to_string()).unwrap();
    let (out, code) = stdout(
        env.cmd()
            .args(["config", "import", file.to_str().unwrap()])
            .write_stdin("yes\n"),
    );
    assert!(out.contains("Imported 1 settings") && code == 0, "{out}");

    let old = env.claude().join("ccview");
    std::fs::create_dir_all(old.join("archive")).unwrap();
    std::fs::copy(
        fixtures().join("mixed.jsonl"),
        old.join(format!("archive/{MIXED}.jsonl")),
    )
    .unwrap();
    let (out, code) = stdout(env.cmd().arg("import-ccview").write_stdin("yes\n"));
    assert!(out.contains("Imported 1 sessions") && code == 0, "{out}");
}

// ---- status ---------------------------------------------------------------------------

#[test]
fn status_without_a_session() {
    let env = Env::new();
    assert_eq!(
        stdout(env.cmd().arg("status")),
        ("– no session\n".into(), 5)
    );
    let (out, code) = stdout(env.cmd().args(["status", "--json"]));
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((v["state"].clone(), code), (json!("no_session"), 5));
}

#[test]
fn debug_on_off_and_send_work_without_the_app() {
    // owner's note 20: an app that cannot open; the flag, and the logs gathered to send
    let env = Env::new();
    let (out, code) = stdout(env.cmd().args(["debug", "on"]));
    assert_eq!(code, 0, "{out}");
    assert!(env.app().join("debug-log.on").exists());
    // a run writes something to send
    stdout(env.cmd().arg("status"));
    std::fs::create_dir_all(env.root.join("Desktop")).unwrap();
    let (out, code) = stdout(env.cmd().args(["debug", "send"]));
    assert_eq!(code, 0, "{out}");
    let sent: Vec<String> = std::fs::read_dir(env.root.join("Desktop"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].starts_with("ccvista-debug-"), "{sent:?}");
    assert!(out.contains(&sent[0]), "{out}");
    let (_, code) = stdout(env.cmd().args(["debug", "off"]));
    assert_eq!(code, 0);
    assert!(!env.app().join("debug-log.on").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn debug_send_zips_no_macos_dot_underscore_files() {
    // owner's note 37: a file with an extended attribute (as the Mac gives downloaded and
    // quarantined files) came out as `__MACOSX/._<name>` in the zip; `ditto --norsrc`
    let env = Env::new();
    stdout(env.cmd().args(["debug", "on"]));
    stdout(env.cmd().arg("status"));
    let log = env.app().join("debug-logs/commands.log");
    assert!(log.is_file());
    let tagged = std::process::Command::new("xattr")
        .args(["-w", "com.ccvista.test", "x"])
        .arg(&log)
        .status()
        .unwrap();
    assert!(tagged.success());
    std::fs::create_dir_all(env.root.join("Desktop")).unwrap();
    let (out, code) = stdout(env.cmd().args(["debug", "send"]));
    assert_eq!(code, 0, "{out}");
    let zip = std::fs::read_dir(env.root.join("Desktop"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "zip"))
        .expect("a zip on the Desktop");
    let listing = std::process::Command::new("unzip")
        .arg("-l")
        .arg(&zip)
        .output()
        .unwrap();
    let listing = String::from_utf8_lossy(&listing.stdout);
    assert!(listing.contains("debug-logs/commands.log"), "{listing}");
    assert!(!listing.contains("._"), "{listing}");
}

#[test]
fn the_debug_log_names_the_subcommand_and_never_its_arguments() {
    // issue 29: `ccvista grep <words>` put the words in the debug log, and so in the zip
    // of `debug send`; SECURITY.md promises ids, paths, counts and errors
    let env = Env::new();
    let log = env.app().join("debug-logs/commands.log");
    let _ = stdout(
        env.cmd()
            .env("CCVISTA_DEBUG", "1")
            .args(["grep", "SECRETWORD"]),
    );
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(text.contains("command=\"grep\""), "{text}");
    assert!(!text.contains("SECRETWORD"), "{text}");
}

#[test]
fn the_debug_log_is_written_only_when_asked() {
    // review.md B.1: PLAN 11's debug log, only with CCVISTA_DEBUG=1; a short command
    // writes `debug-logs/commands.log` (owner's note 20: the app and serve, one file a run)
    let env = Env::new();
    let log = env.app().join("debug-logs/commands.log");
    let (_, code) = stdout(env.cmd().arg("status"));
    assert_eq!(code, 5);
    assert!(!log.exists(), "nothing without the variable");
    let (_, code) = stdout(env.cmd().env("CCVISTA_DEBUG", "1").arg("status"));
    assert_eq!(code, 5);
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(text.contains("debug log started"), "{text}");
    // the header (owner's note 20): the build's commit and the machine; a clean end leaves
    // no run mark, so the next start reports no unfinished run
    assert!(
        text.contains("commit=") && text.contains("machine"),
        "{text}"
    );
    assert!(text.contains("cores=") && text.contains("arch="), "{text}");
    let runs = env.app().join(ccvista_core::diag::RUNS);
    assert_eq!(std::fs::read_dir(&runs).unwrap().count(), 0, "a clean end");
    // appended, never replaced
    stdout(env.cmd().env("CCVISTA_DEBUG", "1").arg("status"));
    let again = std::fs::read_to_string(&log).unwrap();
    assert_eq!(again.matches("debug log started").count(), 2);
    assert!(!again.contains("ended without quitting"), "{again}");
    // the hook stays silent and opens nothing
    let mut hook = env.cmd();
    hook.env("CCVISTA_DEBUG", "1")
        .arg("hook")
        .write_stdin(r#"{"hook_event_name": "Stop"}"#);
    let out = hook.output().unwrap();
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        again,
        "the hook writes no debug line"
    );
    // 9.13: the app's Help → Debug log leaves a flag file; the command honours it too
    std::fs::write(env.app().join("debug-log.on"), b"on\n").unwrap();
    let (_, code) = stdout(env.cmd().arg("status"));
    assert_eq!(code, 5);
    assert_eq!(
        std::fs::read_to_string(&log)
            .unwrap()
            .matches("debug log started")
            .count(),
        3,
        "the flag file turns the log on without the variable"
    );
    std::fs::remove_file(env.app().join("debug-log.on")).unwrap();
    stdout(env.cmd().arg("status"));
    assert_eq!(
        std::fs::read_to_string(&log)
            .unwrap()
            .matches("debug log started")
            .count(),
        3,
        "unticked: nothing more"
    );
}

#[test]
fn status_reads_the_live_file_and_the_end_of_the_log() {
    let env = Env::new();
    env.log("risky.jsonl", "s1");
    let live = json!({"pid": std::process::id(), "sessionId": "s1", "status": "busy", "statusUpdatedAt": 0});
    std::fs::write(env.claude().join("sessions/1.json"), live.to_string()).unwrap();
    let (out, code) = stdout(env.cmd().args(["status", "--short"]));
    assert_eq!(
        (out.trim(), code),
        ("◐ WORKING · $ git push --force origin main", 0)
    );
    let (out, _) = stdout(env.cmd().args(["status", "--json"]));
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["state"], "working");
    assert_eq!(v["doing"], "$ git push --force origin main");
    assert_eq!(v["code"], 0);
    let wait = json!({"pid": std::process::id(), "sessionId": "s1", "status": "waiting", "waitingFor": "permission prompt"});
    std::fs::write(env.claude().join("sessions/1.json"), wait.to_string()).unwrap();
    let approval = stdout(env.cmd().args(["status", "--short"]));
    assert_eq!(
        approval,
        ("⚠ NEEDS APPROVAL · permission prompt\n".into(), 2)
    );
}

#[test]
fn status_any_names_the_running_session_not_an_ended_hooked_one() {
    // follow plan FLW-3, note 13's case: this session started before the hook (no
    // pointer) and runs; another, hooked and later, ended and wrote last
    let env = Env::new();
    let mine = env.log("tasks.jsonl", "mine");
    set_mtime(&mine, 1_000_000.0);
    let live = json!({"pid": std::process::id(), "sessionId": "mine", "cwd": env.work(),
                      "status": "idle", "startedAt": 900_000_000});
    std::fs::write(env.claude().join("sessions/1.json"), live.to_string()).unwrap();
    let other = env.work().join("other");
    let dir = env.claude().join("projects").join(encode(&other));
    std::fs::create_dir_all(&dir).unwrap();
    let hooked = dir.join("hooked.jsonl");
    std::fs::copy(fixtures().join("tasks.jsonl"), &hooked).unwrap();
    set_mtime(&hooked, 1_000_100.0);
    let start = json!({"session_id": "hooked", "transcript_path": hooked, "cwd": other,
                       "hook_event_name": "SessionStart", "source": "startup"});
    hook(&env, &start);
    let end = json!({"session_id": "hooked", "transcript_path": hooked, "cwd": other,
                     "hook_event_name": "SessionEnd", "reason": "prompt_input_exit"});
    hook(&env, &end);
    let (out, _) = stdout(env.cmd().args(["status", "--any", "--json"]));
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["session"], "mine", "{out}");
    // named explicitly, the ended session is not running, whatever its log says
    let (out, code) = stdout(env.cmd().args(["status", "--session", "hooked", "--json"]));
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (v["state"].clone(), v["inferred"].clone(), code),
        (json!("not_running"), json!(false), 4),
        "{out}"
    );
}

#[test]
fn status_is_inferred_without_a_live_file() {
    let env = Env::new();
    env.log("tasks.jsonl", "done");
    let (out, code) = stdout(env.cmd().args(["status", "--json"]));
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (v["state"].clone(), v["inferred"].clone(), code),
        (json!("your_turn"), json!(true), 1)
    );
}

// ---- hook -----------------------------------------------------------------------------

fn payload(env: &Env, id: &str, source: &str) -> String {
    let dir = env.claude().join("projects").join(encode(&env.work()));
    let transcript = dir.join(format!("{id}.jsonl"));
    let p = json!({"session_id": id, "transcript_path": transcript, "cwd": env.work(),
                   "hook_event_name": "SessionStart", "source": source});
    p.to_string()
}

#[cfg(unix)]
#[test]
fn status_says_an_error_with_a_code_of_its_own() {
    // review SYS-19: every error exited 1, which `status` documents as YOUR TURN: a
    // status bar said "your turn" when the folder it ran in was gone
    let env = Env::new();
    let bin = assert_cmd::cargo::cargo_bin("ccvista");
    let gone = env.work().join("gone");
    std::fs::create_dir_all(&gone).unwrap();
    let script = format!(
        "cd '{}' && rmdir '{}' && exec '{}' status",
        gone.display(),
        gone.display(),
        bin.display()
    );
    let out = std::process::Command::new("sh")
        .args(["-c", &script])
        .env("CLAUDE_CONFIG_DIR", env.claude())
        .env("CCVISTA_DIR", env.app())
        .env("HOME", &env.root)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(6),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A `ccvista` started by a test, killed and waited for when dropped: a failed assertion
/// left it running, a server on a port with nobody to stop it (tests' review, 18).
#[cfg(unix)]
struct Reaped(std::process::Child);

#[cfg(unix)]
impl Drop for Reaped {
    fn drop(&mut self) {
        // already ended and waited for: both do nothing
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(unix)]
#[test]
fn serve_stops_cleanly_on_sigterm() {
    // review SYS-21: SIGTERM (`ccvista ps --kill`) ended `ccvista serve` without running
    // any destructor: a `tailscale serve` child stayed, routing the tailnet to a dead
    // port, and server.json stayed. Tailscale cannot run here; server.json, removed only
    // by a clean stop, shows whether the stop was clean.
    let env = Env::new();
    let bin = assert_cmd::cargo::cargo_bin("ccvista");
    let serve = std::process::Command::new(bin)
        .arg("serve")
        .env("CLAUDE_CONFIG_DIR", env.claude())
        .env("CCVISTA_DIR", env.app())
        .env("HOME", &env.root)
        .current_dir(env.work())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut serve = Reaped(serve);
    let info = env.app().join("server.json");
    let deadline = Instant::now() + std::time::Duration::from_secs(20);
    while !info.exists() && Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    }
    assert!(info.exists(), "the server never wrote server.json");
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &serve.0.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let deadline = Instant::now() + std::time::Duration::from_secs(20);
    let status = loop {
        if let Some(status) = serve.0.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() > deadline {
            let _ = serve.0.kill();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    };
    assert_eq!(
        status.and_then(|s| s.code()),
        Some(0),
        "serve ended by the signal"
    );
    assert!(!info.exists(), "server.json is left behind");
}

#[cfg(unix)]
#[test]
fn serve_says_when_another_ccvista_owns_the_data_folder() {
    // one owner per data folder (architecture review 2026-12-23, change 4): a second
    // long-running CCVista records nothing, and says so where it was started. This test
    // process holds the folder's lock, as the app would
    use std::io::Read;
    let env = Env::new();
    let ccvista_core::store::owner::Take::Held(_owner) =
        ccvista_core::store::owner::take(&env.app())
    else {
        panic!("the folder's lock was not free");
    };
    let bin = assert_cmd::cargo::cargo_bin("ccvista");
    let serve = std::process::Command::new(bin)
        .arg("serve")
        .env("CLAUDE_CONFIG_DIR", env.claude())
        .env("CCVISTA_DIR", env.app())
        .env("HOME", &env.root)
        .env_remove("CCVISTA_DEBUG")
        .current_dir(env.work())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut serve = Reaped(serve);
    let info = env.app().join("server.json");
    let deadline = Instant::now() + std::time::Duration::from_secs(20);
    while !info.exists() && Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    }
    assert!(info.exists(), "the server never wrote server.json");
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &serve.0.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let deadline = Instant::now() + std::time::Duration::from_secs(20);
    while serve.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "serve did not stop");
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    }
    // the server has stopped: what it said is all there
    let mut said = String::new();
    let mut stderr = serve.0.stderr.take().unwrap();
    stderr.read_to_string(&mut said).unwrap();
    assert!(
        said.contains("another CCVista owns this data folder"),
        "{said}"
    );
}

/// A made-up `tailscale` in a folder to put first on PATH (the real one never runs in a
/// test): `status --json` gives a tailnet name, anything else runs `serve`.
#[cfg(unix)]
fn fake_tailscale(env: &Env, serve: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = env.root.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = status ]; then\n  echo '{{\"Self\": {{\"DNSName\": \"box.example.ts.net.\"}}}}'\n  exit 0\nfi\n{serve}\n"
    );
    let path = bin.join("tailscale");
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:/usr/bin:/bin", bin.display())
}

#[cfg(unix)]
#[test]
fn serve_stops_when_tailscale_serve_ends_at_once() {
    // sweep 4, finding 5: `tailscale serve` that ended at once (HTTPS not enabled, port
    // 443 served by something else) was never looked at: the tailnet address with the
    // token was printed all the same and `ccvista serve` ran on
    let env = Env::new();
    let path = fake_tailscale(&env, "echo 'serve is not enabled' >&2\nexit 3");
    let out = env
        .cmd()
        .args(["serve", "--tailscale"])
        .env("PATH", path)
        .timeout(std::time::Duration::from_secs(30))
        .output()
        .unwrap();
    let (said, err) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert!(
        !said.contains("box.example.ts.net"),
        "the tailnet address was printed: {said}"
    );
    assert_eq!(out.status.code(), Some(1), "{said}{err}");
    assert!(err.contains("tailscale serve ended"), "{err}");
    assert!(
        !env.app().join("server.json").exists(),
        "server.json is left behind"
    );
}

#[cfg(unix)]
#[test]
fn serve_prints_the_tailnet_address_while_tailscale_serve_runs() {
    use std::io::BufRead;
    let env = Env::new();
    let path = fake_tailscale(&env, "trap 'exit 0' TERM\nwhile :; do sleep 0.05; done");
    let bin = assert_cmd::cargo::cargo_bin("ccvista");
    let serve = std::process::Command::new(bin)
        .args(["serve", "--tailscale"])
        .env("CLAUDE_CONFIG_DIR", env.claude())
        .env("CCVISTA_DIR", env.app())
        .env("HOME", &env.root)
        .env("PATH", path)
        .current_dir(env.work())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut serve = Reaped(serve);
    let lines = std::io::BufReader::new(serve.0.stdout.take().unwrap()).lines();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in lines.map_while(Result::ok) {
            if tx.send(line).is_err() {
                return;
            }
        }
    });
    let wait = std::time::Duration::from_secs(30);
    let local = rx.recv_timeout(wait).expect("the local address");
    assert!(local.starts_with("http://127.0.0.1:"), "{local}");
    let tailnet = rx.recv_timeout(wait).expect("the tailnet address");
    assert!(
        tailnet.starts_with("https://box.example.ts.net/?token="),
        "{tailnet}"
    );
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &serve.0.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let deadline = Instant::now() + wait;
    let status = loop {
        if let Some(status) = serve.0.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() > deadline {
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    };
    assert_eq!(status.and_then(|s| s.code()), Some(0), "a clean stop");
}

#[cfg(unix)]
#[test]
fn panes_dev_stops_cleanly_on_sigterm() {
    // review SYS-32: `ccvista panes dev` looped forever with no signal handling, so Ctrl+C
    // or SIGTERM ended it without dropping its server, and server.json stayed
    let env = Env::new();
    let bin = assert_cmd::cargo::cargo_bin("ccvista");
    let clock = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/panes/clock");
    let dev = std::process::Command::new(bin)
        .args(["panes", "dev", "--no-open"])
        .arg(&clock)
        .env("CLAUDE_CONFIG_DIR", env.claude())
        .env("CCVISTA_DIR", env.app())
        .env("HOME", &env.root)
        .current_dir(env.work())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut dev = Reaped(dev);
    let info = env.app().join("server.json");
    let deadline = Instant::now() + std::time::Duration::from_secs(20);
    while !info.exists() && Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    }
    assert!(info.exists(), "panes dev never wrote server.json");
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &dev.0.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let deadline = Instant::now() + std::time::Duration::from_secs(20);
    let status = loop {
        if let Some(status) = dev.0.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() > deadline {
            let _ = dev.0.kill();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
    };
    assert_eq!(
        status.and_then(|s| s.code()),
        Some(0),
        "panes dev ended by the signal"
    );
    assert!(!info.exists(), "server.json is left behind");
}

#[test]
fn measure_refuses_durations_it_cannot_use() {
    // review SYS-13: a negative or NaN duration panicked in Duration::from_secs_f64, and
    // --interval 0 refreshed in a tight loop at full CPU
    let env = Env::new();
    let me = std::process::id().to_string();
    for args in [
        ["--seconds", "-1", "--interval", "0.1"],
        ["--seconds", "NaN", "--interval", "0.1"],
        ["--seconds", "0.3", "--interval", "0"],
    ] {
        let out = env
            .cmd()
            .arg("measure")
            .arg(&me)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn the_hook_writes_no_pointer_outside_its_folder() {
    // review SYS-16: the pointer file was named by the session id as given; "../x"
    // wrote outside <app dir>/sessions
    let env = Env::new();
    for id in ["../escaped", "a/b", "..\\c"] {
        let out = env
            .cmd()
            .arg("hook")
            .write_stdin(payload(&env, id, "startup"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
    }
    assert!(
        !env.app().join("escaped.json").exists(),
        "written outside sessions/"
    );
    assert!(!env.app().join("sessions/a").exists());
    let names: Vec<String> = std::fs::read_dir(env.app().join("sessions"))
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    assert!(names.is_empty(), "no pointer for a bad id: {names:?}");
}

#[test]
fn the_hook_refuses_an_id_with_a_colon_or_a_leading_dot() {
    // issue 39 (the fourth sweep, 16): the hub's `safe_id` refuses these since issues 37
    // and 39 (on Windows `C:x` is a file on another drive; `.x` is a hidden file), and
    // the hook named `sessions/<id>.json` and `<id>.ended` by them all the same
    let env = Env::new();
    for id in ["C:x", "a:b", ".x"] {
        for event in ["SessionStart", "Stop", "SessionEnd"] {
            let mut p: Value = serde_json::from_str(&payload(&env, id, "startup")).unwrap();
            p["hook_event_name"] = json!(event);
            let out = env
                .cmd()
                .arg("hook")
                .write_stdin(p.to_string())
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(0));
        }
    }
    let names: Vec<String> = std::fs::read_dir(env.app().join("sessions"))
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    assert!(names.is_empty(), "nothing written for a bad id: {names:?}");
}

#[test]
fn the_hook_is_silent_and_always_exits_zero() {
    let env = Env::new();
    let inputs = [
        payload(&env, "s1", "startup"),
        "not json".into(),
        String::new(),
        "[1,2]".into(),
        "{\"cwd\": 5}".into(),
    ];
    for input in inputs {
        let out = env.cmd().arg("hook").write_stdin(input).output().unwrap();
        assert_eq!(
            (out.status.code(), out.stdout.len(), out.stderr.len()),
            (Some(0), 0, 0)
        );
    }
    let bytes = std::fs::read(env.app().join("sessions/s1.json")).unwrap();
    let pointer: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        (pointer["session_id"].clone(), pointer["source"].clone()),
        (json!("s1"), json!("startup"))
    );
    // an event that is not a start writes no pointer (changes.md B18): a name Claude Code
    // may add later, or none at all
    for event in [json!("PreToolUse"), json!(null)] {
        let mut p: Value = serde_json::from_str(&payload(&env, "s2", "startup")).unwrap();
        p["hook_event_name"] = event;
        hook(&env, &p);
        assert!(!env.app().join("sessions/s2.json").exists(), "{p}");
    }
}

/// SPEC 7.8: the hook finishes in under 50 ms (Claude Code waits for it). A wall-clock
/// budget, so it runs in `make bench` only (--release, `--ignored`), never in `make test`:
/// a loaded debug machine fails it for reasons that are not the hook's.
#[test]
#[ignore]
fn the_hook_answers_in_under_50_ms() {
    let env = Env::new();
    // the first program a test starts costs most of a second on macOS whatever it is:
    // start one first, so the hook is what gets timed
    let _ = env.cmd().arg("--version").output();
    let late = event(&env, "s2", "Stop").to_string();
    let end = event(&env, "s2", "SessionEnd").to_string();
    for input in [payload(&env, "s1", "startup"), late, end, "not json".into()] {
        let start = Instant::now();
        let out = env.cmd().arg("hook").write_stdin(input).output().unwrap();
        let took = start.elapsed();
        assert_eq!(out.status.code(), Some(0));
        println!("hook: {took:?}");
        assert!(took.as_secs_f64() < budget(0.05), "the hook took {took:?}");
    }
}

#[test]
fn notification_and_stop_touch_the_wake_file() {
    let env = Env::new();
    let stop = json!({"hook_event_name": "Stop"}).to_string();
    let out = env.cmd().arg("hook").write_stdin(stop).output().unwrap();
    assert!(out.status.success() && out.stdout.is_empty());
    assert!(env.app().join("wake").exists());
    assert!(
        !env.app().join("sessions").exists(),
        "no pointer for a Stop"
    );
}

/// A payload for `event` naming session `id` of the `work` folder.
fn event(env: &Env, id: &str, event: &str) -> Value {
    let mut p: Value = serde_json::from_str(&payload(env, id, "startup")).unwrap();
    p["hook_event_name"] = json!(event);
    p.as_object_mut().unwrap().shift_remove("source");
    p
}

fn set_mtime(path: &Path, secs: f64) {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(secs);
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

fn hook(env: &Env, input: &Value) {
    let out = env
        .cmd()
        .arg("hook")
        .write_stdin(input.to_string())
        .output()
        .unwrap();
    assert_eq!(
        (out.status.code(), out.stdout.len(), out.stderr.len()),
        (Some(0), 0, 0),
        "the hook exits 0 and prints nothing"
    );
}

#[test]
fn a_stop_writes_a_late_pointer_once_and_never_rewrites_it() {
    // follow plan FLW-1: a session started before the hook gets a pointer at its next
    // turn; the pointer's mtime is read as the session's start, so it is never rewritten
    let env = Env::new();
    let pointer = env.app().join("sessions/early.json");
    hook(&env, &event(&env, "early", "Stop"));
    let v: Value = serde_json::from_slice(&std::fs::read(&pointer).unwrap()).unwrap();
    assert_eq!(
        (v["session_id"].clone(), v["late"].clone()),
        (json!("early"), json!(true))
    );
    assert_eq!(v["cwd"], json!(env.work()));
    assert!(env.app().join("wake").exists());
    set_mtime(&pointer, 1_000.0);
    hook(&env, &event(&env, "early", "Stop"));
    hook(&env, &event(&env, "early", "Notification"));
    assert_eq!(
        ccvista_core::paths::mtime(&pointer),
        1_000.0,
        "the pointer was rewritten"
    );
    // a pointer the SessionStart wrote is not rewritten either, nor marked late
    hook(
        &env,
        &serde_json::from_str(&payload(&env, "hooked", "startup")).unwrap(),
    );
    let started = env.app().join("sessions/hooked.json");
    set_mtime(&started, 2_000.0);
    hook(&env, &event(&env, "hooked", "Stop"));
    assert_eq!(ccvista_core::paths::mtime(&started), 2_000.0);
    let v: Value = serde_json::from_slice(&std::fs::read(&started).unwrap()).unwrap();
    assert_eq!(v["late"], Value::Null);
    // a subagent's Stop writes nothing
    let mut sub = event(&env, "sub", "Stop");
    sub["agent_id"] = json!("a1");
    hook(&env, &sub);
    assert!(!env.app().join("sessions/sub.json").exists());
}

#[test]
fn session_end_writes_its_mark_and_leaves_the_pointer() {
    // follow plan FLW-1: `/exit` (Claude Code's SessionEnd) finishes the session
    let env = Env::new();
    hook(
        &env,
        &serde_json::from_str(&payload(&env, "s1", "startup")).unwrap(),
    );
    let pointer = env.app().join("sessions/s1.json");
    let before = std::fs::read(&pointer).unwrap();
    set_mtime(&pointer, 1_000.0);
    let mut end = event(&env, "s1", "SessionEnd");
    end["reason"] = json!("prompt_input_exit");
    hook(&env, &end);
    let mark = env.app().join("sessions/s1.ended");
    let text = std::fs::read_to_string(&mark).unwrap();
    let written: Value = serde_json::from_str(&text).unwrap();
    assert!(written["time"].as_f64().is_some(), "the time: {text:?}");
    // the processes above the hook: this test ran it, so it is one of them (owner's note
    // 29: the Claude Code process that ran the hook is one of them in a real run)
    let pids: Vec<u64> = written["pids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_u64)
        .collect();
    assert!(pids.contains(&u64::from(std::process::id())), "{text}");
    assert!(env.app().join("wake").exists());
    assert_eq!(std::fs::read(&pointer).unwrap(), before);
    assert_eq!(ccvista_core::paths::mtime(&pointer), 1_000.0);
    // without a pointer, SessionEnd writes none
    hook(&env, &event(&env, "nopointer", "SessionEnd"));
    assert!(env.app().join("sessions/nopointer.ended").exists());
    assert!(!env.app().join("sessions/nopointer.json").exists());
    // a subagent's SessionEnd writes nothing
    let mut sub = event(&env, "sub", "SessionEnd");
    sub["agent_id"] = json!("a1");
    hook(&env, &sub);
    assert!(!env.app().join("sessions/sub.ended").exists());
    // nor does one with a bad id
    hook(&env, &event(&env, "../x", "SessionEnd"));
    assert!(!env.app().join("x.ended").exists());
    // a resume starts the session again: the mark goes
    hook(
        &env,
        &serde_json::from_str(&payload(&env, "s1", "resume")).unwrap(),
    );
    assert!(!mark.exists(), "the mark stays after a resume");
}

#[test]
fn a_subagent_start_writes_no_pointer() {
    let env = Env::new();
    let mut p: Value = serde_json::from_str(&payload(&env, "sub", "startup")).unwrap();
    p["agent_id"] = json!("a1");
    env.cmd()
        .arg("hook")
        .write_stdin(p.to_string())
        .assert()
        .success();
    assert!(!env.app().join("sessions/sub.json").exists());
}

#[test]
fn carry_over_prints_the_previous_sessions_open_todos_only_when_asked() {
    let env = Env::new();
    env.log("mixed.jsonl", "previous");
    let (out, code) = stdout(
        env.cmd()
            .arg("hook")
            .write_stdin(payload(&env, "next", "clear")),
    );
    assert_eq!(
        (out.as_str(), code),
        ("", 0),
        "without --carry-over nothing reaches Claude"
    );
    let (out, _) = stdout(
        env.cmd()
            .args(["hook", "--carry-over"])
            .write_stdin(payload(&env, "next", "clear")),
    );
    let head =
        "Open to-dos carried over by CCVista from the previous session in this folder (previous";
    assert!(out.starts_with(head), "{out}");
    assert!(out.contains("- [in_progress] Ship it"));
    let (out, _) = stdout(
        env.cmd()
            .args(["hook", "--carry-over"])
            .write_stdin(payload(&env, "next", "resume")),
    );
    assert_eq!(out, "", "only on a fresh start or /clear");
}

#[cfg(unix)]
#[test]
fn without_carry_over_the_hook_copies_the_notes_and_reads_no_log() {
    // review SYS-17: the hook read the whole previous log on every start or /clear, even
    // without --carry-over (only the notes are copied then). The previous log here is a
    // named pipe: reading it waits for ever, so a hook that reads it is stopped by the
    // timeout.
    let env = Env::new();
    let dir = env.claude().join("projects").join(encode(&env.work()));
    std::fs::create_dir_all(&dir).unwrap();
    let made = std::process::Command::new("mkfifo")
        .arg(dir.join("previous.jsonl"))
        .status();
    assert!(made.unwrap().success());
    {
        let conn = ccvista_core::store::db::open(&env.app().join("ccvista.sqlite")).unwrap();
        ccvista_core::store::notes::notes_set(&conn, "previous", "keep these").unwrap();
    }
    let out = env
        .cmd()
        .arg("hook")
        .timeout(std::time::Duration::from_secs(10))
        .write_stdin(payload(&env, "next", "clear"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "the hook read the previous log");
    let conn = ccvista_core::store::db::open(&env.app().join("ccvista.sqlite")).unwrap();
    let notes = ccvista_core::store::notes::notes_get(&conn, "next").unwrap();
    assert!(notes.contains("keep these"), "{notes:?}");
}

#[test]
fn carried_notes_start_with_one_carried_over_line() {
    // sweep 4, finding 10: notes that were themselves carried over kept their own first
    // line under the new one: after n sessions the notes began with n of them
    let env = Env::new();
    env.log("mixed.jsonl", "previous");
    let db = env.app().join("ccvista.sqlite");
    {
        let conn = ccvista_core::store::db::open(&db).unwrap();
        let carried = "<!-- carried over from session aaaaaaaa -->\n\nkeep these\n";
        ccvista_core::store::notes::notes_set(&conn, "previous", carried).unwrap();
    }
    hook(
        &env,
        &serde_json::from_str(&payload(&env, "next", "clear")).unwrap(),
    );
    let conn = ccvista_core::store::db::open(&db).unwrap();
    let notes = ccvista_core::store::notes::notes_get(&conn, "next").unwrap();
    assert_eq!(
        notes,
        "<!-- carried over from session previous -->\n\nkeep these\n"
    );
}

#[test]
fn carry_over_of_a_20_mb_log_is_fast() {
    // review.md B.8: only the lines that can make a to-do list are parsed. Under 50 ms
    // in --release (process start included); a debug build only has to finish.
    let env = Env::new();
    let path = env.log("mixed.jsonl", "previous");
    let fixture = std::fs::read(&path).unwrap();
    let pad = json!({"type": "user", "timestamp": "2026-11-24T09:00:00.000Z",
        "message": {"content": [{"type": "tool_result", "tool_use_id": "other", "content": "x".repeat(10_000)}]}});
    let pad = format!("{pad}\n");
    let mut data = pad.repeat(20_000_000 / pad.len());
    data.push_str(std::str::from_utf8(&fixture).unwrap());
    std::fs::write(&path, data).unwrap();
    // the first read of a 20 MB file the test has just written costs macOS about 300 ms
    // whatever reads it; Claude's log was written long before the hook runs
    let warm = env
        .cmd()
        .args(["hook", "--carry-over"])
        .write_stdin(payload(&env, "next", "clear"))
        .output()
        .unwrap();
    assert!(warm.status.success());
    let start = Instant::now();
    let (out, code) = stdout(
        env.cmd()
            .args(["hook", "--carry-over"])
            .write_stdin(payload(&env, "next", "clear")),
    );
    let took = start.elapsed();
    assert_eq!(code, 0);
    assert!(out.contains("- [in_progress] Ship it"), "{out}");
    // the budget is --release's; a debug build (`make test`) only has to finish: its
    // time is the machine's (issue 36)
    if !cfg!(debug_assertions) {
        assert!(took.as_millis() < 50, "the hook took {took:?}");
    }
}

// ---- init -----------------------------------------------------------------------------

#[test]
fn init_asks_then_adds_the_hooks_once() {
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    let mine = json!({"model": "opus", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "other"}]}]}});
    std::fs::write(&settings, mine.to_string()).unwrap();
    let (out, _) = stdout(env.cmd().arg("init").write_stdin("n\n"));
    assert!(out.contains("Nothing changed."));
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("y\n"));
    assert!(out.contains("Added to") && code == 0, "{out}");
    let v: Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    assert_eq!(v["model"], "opus", "other settings stay");
    assert_eq!(
        v["hooks"]["Stop"].as_array().unwrap().len(),
        2,
        "the user's own hook stays"
    );
    for event in ccvista_core::hook_setup::EVENTS {
        assert!(v["hooks"][event].to_string().contains(" hook"), "{event}");
    }
    let (out, _) = stdout(env.cmd().arg("init").write_stdin("y\n"));
    assert!(out.contains("already registered"));
}

#[test]
fn init_yes_adds_the_hooks_without_asking() {
    // as `--yes` on `import-ccview`, `config import` and `panes install`: the answer to
    // its one question, so a script need not pipe `y`
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    std::fs::write(&settings, json!({"model": "opus"}).to_string()).unwrap();
    // nothing on stdin: it is not read
    let (out, code) = stdout(env.cmd().args(["init", "--yes"]).write_stdin(""));
    assert!(out.contains("Added to") && code == 0, "{out}");
    assert!(!out.contains("[y/N]"), "no question: {out}");
    let v: Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    assert_eq!(v["model"], "opus", "other settings stay");
    let hook = ccvista_core::hook_setup::registered(&v).unwrap();
    assert!(hook.missing.is_empty() && !hook.carry_over, "{hook:?}");
    let (out, code) = stdout(env.cmd().args(["init", "--yes"]).write_stdin(""));
    assert!(out.contains("already registered") && code == 0, "{out}");
    let (out, _) = stdout(env.cmd().args(["init", "--yes", "--carry-over"]));
    assert!(out.contains("The hook is updated in"), "{out}");
    let v: Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    assert!(ccvista_core::hook_setup::registered(&v).unwrap().carry_over);
}

#[test]
fn init_yes_refuses_what_init_refuses_and_print_never_writes() {
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    std::fs::write(&settings, "{not json").unwrap();
    let out = env.cmd().args(["init", "--yes"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("is not valid JSON") && err.contains("nothing changed"),
        "{err}"
    );
    assert_eq!(
        std::fs::read(&settings).unwrap(),
        b"{not json",
        "left as it was"
    );
    // `--print` only prints: with `--yes` it is a usage error, and nothing is written
    std::fs::remove_file(&settings).unwrap();
    let out = env
        .cmd()
        .args(["init", "--print", "--yes"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!settings.exists());
}

#[test]
fn init_offers_session_end_to_an_install_without_it() {
    // follow plan FLW-1: an install from before SessionEnd was registered
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    std::fs::write(&settings, "{}").unwrap();
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("y\n"));
    assert_eq!(code, 0, "{out}");
    let mut v: Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    v["hooks"]
        .as_object_mut()
        .unwrap()
        .shift_remove("SessionEnd");
    std::fs::write(&settings, v.to_string()).unwrap();
    let (out, _) = stdout(env.cmd().arg("init").write_stdin("n\n"));
    assert!(
        out.contains("The hook is registered, but without SessionEnd: add it? [y/N]"),
        "{out}"
    );
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("y\n"));
    assert!(out.contains("updated") && code == 0, "{out}");
    let v: Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    let hook = ccvista_core::hook_setup::registered(&v).unwrap();
    assert!(hook.missing.is_empty(), "{:?}", hook.missing);
}

#[test]
fn init_updates_a_stale_path_and_adds_carry_over() {
    // review SYS-10: merge skipped every event that had one of ours, so a hook left by a
    // moved binary, or a plain init followed by `--carry-over`, stayed as it was
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    let old = ccvista_core::hook_setup::snippet("/old/place/ccvista hook", false);
    let mut mine = json!({"model": "opus"});
    mine["hooks"] = old["hooks"].clone();
    std::fs::write(&settings, mine.to_string()).unwrap();
    let read = || -> Value { serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap() };
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("y\n"));
    assert_eq!(code, 0, "{out}");
    let hook = ccvista_core::hook_setup::registered(&read()).unwrap();
    assert!(
        !hook.command.starts_with("/old/place"),
        "still the old path: {out}"
    );
    assert!(out.contains("updated"), "{out}");
    assert_eq!(read()["model"], "opus");
    let (out, _) = stdout(env.cmd().args(["init", "--carry-over"]).write_stdin("y\n"));
    let hook = ccvista_core::hook_setup::registered(&read()).unwrap();
    assert!(hook.carry_over, "carry-over added: {out}");
    let (out, _) = stdout(env.cmd().args(["init", "--carry-over"]).write_stdin("y\n"));
    assert!(out.contains("already registered"), "{out}");
}

#[cfg(unix)]
#[test]
fn init_changes_nothing_when_the_settings_cannot_be_read() {
    // review SYS-4 = FOL-5: every read error was taken for "no file", and the user's
    // settings were replaced by the hook alone
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    let mine = json!({"model": "opus", "env": {"X": "1"}}).to_string();
    std::fs::write(&settings, &mine).unwrap();
    std::fs::set_permissions(&settings, std::fs::Permissions::from_mode(0o000)).unwrap();
    let (out, code) = stdout(env.cmd().arg("init").write_stdin("y\n"));
    std::fs::set_permissions(&settings, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        std::fs::read_to_string(&settings).unwrap(),
        mine,
        "the user's settings are as they were: {out}"
    );
    assert_ne!(code, 0, "{out}");
}

#[test]
fn init_keeps_what_was_saved_while_its_question_was_open() {
    // issue 30: the file was read before the question and that copy written after the
    // "y", so what Claude Code or the user saved meanwhile was overwritten
    use std::io::{Read, Write};
    use std::process::Stdio;
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    std::fs::write(&settings, json!({"model": "opus"}).to_string()).unwrap();
    let mut child = std::process::Command::new(assert_cmd::cargo::cargo_bin("ccvista"))
        .env("CLAUDE_CONFIG_DIR", env.claude())
        .env("CCVISTA_DIR", env.app())
        .env("HOME", &env.root)
        .env_remove("CCVISTA_DEBUG")
        .current_dir(env.work())
        .arg("init")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // wait for the question itself, read on a thread so a hang is a failure, not a wait
    let mut out = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut byte = [0u8; 1];
        while !seen.ends_with(b"[y/N] ") && matches!(out.read(&mut byte), Ok(1)) {
            seen.push(byte[0]);
        }
        let _ = tx.send(seen);
        // the pipe stays open for what init prints after the answer
        let _ = std::io::copy(&mut out, &mut std::io::sink());
    });
    let asked = rx
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("init asks");
    assert!(
        asked.ends_with(b"[y/N] "),
        "{}",
        String::from_utf8_lossy(&asked)
    );
    // saved while the question is open
    std::fs::write(
        &settings,
        json!({"model": "sonnet", "theme": "dark"}).to_string(),
    )
    .unwrap();
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    assert!(child.wait().unwrap().success());
    let v: Value = serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    assert_eq!(
        (v["model"].as_str(), v["theme"].as_str()),
        (Some("sonnet"), Some("dark")),
        "{v}"
    );
    assert!(ccvista_core::hook_setup::registered(&v).is_some(), "{v}");
}

#[test]
fn init_refuses_settings_that_are_not_an_object_or_whose_hooks_are_not() {
    // issue 30: such a root or `hooks` was replaced by ours without a word
    let env = Env::new();
    let settings = env.claude().join("settings.json");
    for mine in [
        json!(["not", "an", "object"]),
        json!({"model": "opus", "hooks": "mine"}),
        // issue 39: one level down, an event's hooks that are not a list
        json!({"model": "opus", "hooks": {"Stop": {"mine": true}}}),
    ] {
        std::fs::write(&settings, mine.to_string()).unwrap();
        let (out, code) = stdout(env.cmd().arg("init").write_stdin("y\n"));
        assert_ne!(code, 0, "{mine}: {out}");
        assert_eq!(
            std::fs::read_to_string(&settings).unwrap(),
            mine.to_string(),
            "as it was: {out}"
        );
    }
}

// ---- the store ------------------------------------------------------------------------

const MIXED: &str = "11111111-2222-4333-8444-555555555555";

#[test]
fn an_unknown_value_is_an_error_that_names_the_known_ones() {
    // `stats --format xyz` printed the table, `grep --in xyz` found nothing and
    // `export --only xyz` exported another stream: each silent. Now as `export --format`
    let env = Env::new();
    env.archive("mixed.jsonl", MIXED);
    for (args, message) in [
        (
            vec!["stats", "--all", "--days", "100000", "--format", "xyz"],
            "ccvista: unknown format \"xyz\" (table, json)",
        ),
        (
            vec!["grep", "greeting", "--in", "prompts", "--in", "xyz"],
            "ccvista: unknown kind \"xyz\" (commands, files, prompts, answers, notes)",
        ),
        (
            vec!["export", "11111111", "--only", "xyz", "-o", "-"],
            "ccvista: unknown stream \"xyz\" (commands, diffs, conversation)",
        ),
        (
            vec!["export", "11111111", "--format", "xyz", "-o", "-"],
            "ccvista: unknown format \"xyz\" (md, html, json, review)",
        ),
    ] {
        let out = env.cmd().args(&args).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {err}");
        assert_eq!(err.trim(), message, "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?} printed nothing else");
    }
    // every known value still works
    for args in [
        vec!["stats", "--all", "--days", "100000", "--format", "table"],
        vec!["stats", "--all", "--days", "100000", "--format", "json"],
        vec!["export", "11111111", "--only", "commands", "-o", "-"],
        vec!["export", "11111111", "--only", "diffs", "-o", "-"],
        vec!["export", "11111111", "--only", "conversation", "-o", "-"],
    ] {
        let (out, code) = stdout(env.cmd().args(&args));
        assert!(code == 0 && !out.is_empty(), "{args:?}: {out}");
    }
    for kind in ["commands", "files", "prompts", "answers", "notes"] {
        let out = env
            .cmd()
            .args(["grep", "greeting", "--in", kind])
            .output()
            .unwrap();
        // 0 with rows, 1 with none: never the error
        assert!(out.stderr.is_empty(), "{kind}: {out:?}");
    }
}

#[test]
fn sessions_grep_stats_history_reindex() {
    let env = Env::new();
    env.archive("mixed.jsonl", MIXED);
    env.archive("tasks.jsonl", "ce36fae0-cb8e-4c38-8587-9a4e4098ea4e");
    let (out, code) = stdout(env.cmd().arg("sessions"));
    assert!(
        out.contains("11111111")
            && out.contains("Fix greeting")
            && out.contains("2 sessions")
            && code == 0,
        "{out}"
    );
    assert!(!out.contains("kept"), "{out}");
    // a kept session says so (owner's note 16)
    std::fs::write(env.app().join("archive").join(format!("{MIXED}.keep")), "").unwrap();
    let (out, _) = stdout(env.cmd().arg("sessions"));
    let line = out.lines().find(|l| l.contains("11111111")).unwrap();
    assert!(line.contains("kept"), "{out}");
    let (out, code) = stdout(env.cmd().args(["grep", "pytest"]));
    assert!(
        out.contains("11111111") && out.contains("python -m pytest -q") && code == 0,
        "{out}"
    );
    assert_eq!(stdout(env.cmd().args(["grep", "nothing-like-this"])).1, 1);
    let (out, _) = stdout(
        env.cmd()
            .args(["stats", "--all", "--days", "100000", "--format", "json"]),
    );
    assert_eq!(
        serde_json::from_str::<Value>(&out)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        stdout(env.cmd().args(["stats", "--project", "/nowhere"])).1,
        1
    );
    let (out, code) = stdout(env.cmd().args(["history", "/Users/dev/demo/hello.py"]));
    assert!(
        out.contains("turn 1") && out.contains("Fix the greeting") && code == 0,
        "{out}"
    );
    let (out, _) = stdout(env.cmd().arg("reindex"));
    assert_eq!(out.trim(), "indexed 2 archived sessions");
}

#[test]
fn export_to_stdout_and_to_a_redacted_file() {
    let env = Env::new();
    env.archive("mixed.jsonl", MIXED);
    let (out, code) = stdout(env.cmd().args(["export", "11111111", "-o", "-"]));
    assert!(out.contains("Fix the greeting") && code == 0);
    let (out, _) = stdout(
        env.cmd()
            .args(["export", "11111111", "--format", "review", "-o", "-"]),
    );
    assert!(out.starts_with("# Review: Fix greeting"));
    let args = [
        "export", "11111111", "--format", "html", "--redact", "-o", "out.html",
    ];
    let (out, code) = stdout(env.cmd().args(args));
    assert!(out.contains("wrote out.html") && code == 0, "{out}");
    assert!(env.work().join("out.html.redact.txt").exists());
    assert_eq!(stdout(env.cmd().args(["export", "nope", "-o", "-"])).1, 1);
}

#[test]
fn export_finds_the_folders_session() {
    let env = Env::new();
    env.log("mixed.jsonl", "abcdef12-0000");
    let (out, code) = stdout(env.cmd().args(["export", "-o", "-"]));
    assert!(out.contains("Fix the greeting") && code == 0);
}

#[test]
fn approvals_with_nothing_recorded() {
    let env = Env::new();
    let (out, code) = stdout(env.cmd().arg("approvals"));
    assert!(out.contains("Commands you approved by hand") && code == 1);
}

#[test]
fn clean_removes_stale_locks_and_old_sessions_only_when_asked() {
    let env = Env::new();
    env.archive("tasks.jsonl", "old");
    let lock = env.app().join("archive/old.lock");
    std::fs::write(&lock, b"").unwrap();
    let (out, _) = stdout(env.cmd().args(["clean", "--dry-run"]));
    assert!(out.contains("would remove 1 stale lock file(s)"));
    assert!(lock.exists());
    let (out, _) = stdout(env.cmd().arg("clean"));
    assert!(out.contains("removed 1 stale lock file(s)") && !lock.exists());
    let (out, _) = stdout(env.cmd().args(["clean", "--archive-days", "30"]));
    assert!(
        out.contains("removed 0 archived sessions"),
        "recent ones stay: {out}"
    );
    // 0 is no limit (changes.md A2): nothing goes, not even a dry run's listing
    let (out, code) = stdout(env.cmd().args([
        "clean",
        "--dry-run",
        "--archive-days",
        "0",
        "--archive-max-mb",
        "0",
    ]));
    assert!(
        out.contains("would remove 0 archived sessions") && code == 0,
        "{out}"
    );
    assert!(env.app().join("archive/old.jsonl").exists());
}

#[test]
fn clean_by_hand_leaves_a_running_session_and_says_when_a_ccvista_owns_the_folder() {
    // one owner per data folder (architecture review 2026-12-23, change 4): the
    // retention by hand follows the owner's rule for a session (never one that runs),
    // and says when a CCVista is running on the folder: what that one replays is not
    // known here
    let env = Env::new();
    for id in ["old", "running"] {
        env.archive("tasks.jsonl", id);
        // long before any clock's now
        set_mtime(
            &env.app().join(format!("archive/{id}.jsonl")),
            1_000_000_000.0,
        );
    }
    let live = json!({"pid": std::process::id(), "sessionId": "running", "status": "busy"});
    std::fs::write(env.claude().join("sessions/1.json"), live.to_string()).unwrap();
    let days = ["clean", "--dry-run", "--archive-days", "30"];
    let out = env.cmd().args(days).output().unwrap();
    let (said, noted) = (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    );
    assert!(said.contains("would remove 1 archived sessions"), "{said}");
    assert!(!said.contains("running"), "a running session: {said}");
    assert!(!noted.contains("is running on this data folder"), "{noted}");
    // the app, or `ccvista serve`: here this test process holds the folder's lock, as
    // another process, which is what the command is
    let ccvista_core::store::owner::Take::Held(owner) =
        ccvista_core::store::owner::take(&env.app())
    else {
        panic!("the folder's lock was not free");
    };
    let out = env
        .cmd()
        .args(&days[..1])
        .args(&days[2..])
        .output()
        .unwrap();
    let (said, noted) = (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    );
    assert!(
        noted.contains("a CCVista (the app or `ccvista serve`) is running on this data folder"),
        "{noted}"
    );
    assert!(said.contains("removed 1 archived sessions"), "{said}");
    assert!(!env.app().join("archive/old.jsonl").exists());
    assert!(env.app().join("archive/running.jsonl").exists());
    drop(owner);
    // without the retention's options nothing is said: stale locks are safe to remove
    let out = env.cmd().arg("clean").output().unwrap();
    assert!(out.stderr.is_empty(), "{out:?}");
}

// ---- the rest -------------------------------------------------------------------------

#[test]
fn audit_lists_the_real_paths() {
    let env = Env::new();
    let (out, code) = stdout(env.cmd().arg("audit"));
    // paths compared with `/`, whatever the system writes (Windows: `\`)
    let slash = |s: String| s.replace('\\', "/");
    let out = slash(out);
    assert!(
        code == 0
            && out.contains(&slash(
                env.app().join("ccvista.sqlite").display().to_string()
            ))
    );
    assert!(
        out.contains(&slash(format!("{}/settings.json", env.claude().display())))
            && out.contains("127.0.0.1")
    );
    // review SYS-24 = DOC-4: the rows audit left out, and the app's hook menu
    let app = slash(env.app().display().to_string());
    for path in ["server.json", "panes/<id>/", "rules.toml", "debug-log.on"] {
        assert!(out.contains(&format!("{app}/{path}")), "{path}: {out}");
    }
    assert!(out.contains("Help → Install hook"), "{out}");
    assert!(
        out.contains("tailscale serve") && out.contains("webhook"),
        "{out}"
    );
    // review SYS-35: what the local server serves without a token, as SECURITY.md says
    assert!(
        out.contains("/api/health (the version)")
            && out.contains("/panes/<id>/… (your installed panes")
            && out.contains("Access-Control-Allow-Origin: *"),
        "{out}"
    );
    assert_eq!(
        out.lines()
            .filter(|l| !l.starts_with(' ') && !l.is_empty())
            .count()
            - 2,
        ccvista_core::footprint::ROWS.len(),
        "a line per row, then the two closing lines"
    );
}

#[test]
fn ps_runs() {
    let env = Env::new();
    let (out, code) = stdout(env.cmd().arg("ps"));
    let listed = code == 0 && out.starts_with("PID");
    assert!(
        code == 1 && out.contains("no CCVista processes") || listed,
        "{out}"
    );
}

#[cfg(unix)]
#[test]
fn ps_kill_stops_only_ccvista_processes() {
    // review SYS-7: an explicit pid was signalled whatever it was, then hard-killed; a
    // typo or Claude Code's own pid would be stopped
    let env = Env::new();
    let mut other = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let pid = other.id().to_string();
    let (out, _) = stdout(env.cmd().args(["ps", "--kill", &pid]));
    let alive = other.try_wait().unwrap().is_none();
    let _ = other.kill();
    let _ = other.wait();
    assert!(alive, "a process that is not CCVista was stopped: {out}");
    assert!(out.contains("not a CCVista process"), "{out}");
}

#[test]
fn import_ccview_copies_the_archive_notes_marks_layouts_and_keys() {
    let env = Env::new();
    let old = env.claude().join("ccview");
    std::fs::create_dir_all(old.join("archive")).unwrap();
    std::fs::create_dir_all(old.join("layouts")).unwrap();
    std::fs::copy(
        fixtures().join("mixed.jsonl"),
        old.join(format!("archive/{MIXED}.jsonl")),
    )
    .unwrap();
    std::fs::write(old.join(format!("archive/{MIXED}.notes.md")), "zebra notes").unwrap();
    let marks = json!([{"turn": 2, "line": null, "label": "look", "time": 1}]);
    std::fs::write(
        old.join(format!("archive/{MIXED}.marks.json")),
        marks.to_string(),
    )
    .unwrap();
    std::fs::write(
        old.join("layouts/mine.json"),
        json!({"view": "commands"}).to_string(),
    )
    .unwrap();
    std::fs::write(old.join("layouts/1795000000-123.json"), "{}").unwrap();
    std::fs::write(old.join("keys.json"), json!({"zoom": "Z"}).to_string()).unwrap();
    let (out, _) = stdout(env.cmd().arg("import-ccview").write_stdin("n\n"));
    assert!(out.contains("Nothing changed."));
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    assert!(
        out.contains("Imported 1 sessions (1 indexed)") && code == 0,
        "{out}"
    );
    assert!(env.app().join(format!("archive/{MIXED}.jsonl")).exists());
    let (out, _) = stdout(env.cmd().args(["grep", "zebra"]));
    assert!(out.contains("notes"), "{out}");
    assert!(
        old.join(format!("archive/{MIXED}.jsonl")).exists(),
        "the originals stay"
    );
}

/// A session in the previous tool's archive: the mixed fixture's log and, with `last`,
/// a meta that says when its last line was written.
fn ccview_session(old: &Path, id: &str, last: Option<&str>) {
    std::fs::create_dir_all(old).unwrap();
    std::fs::copy(
        fixtures().join("mixed.jsonl"),
        old.join(format!("{id}.jsonl")),
    )
    .unwrap();
    if let Some(last) = last {
        let meta = json!({"session_id": id, "last_update": last});
        std::fs::write(old.join(format!("{id}.meta.json")), meta.to_string()).unwrap();
    }
}

#[test]
fn import_ccview_marks_the_sessions_older_than_the_retention_to_keep() {
    // issue 39 (the fourth sweep, 4; the owner's choice of 2026-12-22): an imported
    // session whose last line was older than the retention's days was removed at the
    // next sweep, and nothing said so
    use ccvista_core::store::archive::{clean_archive, set_kept};
    let env = Env::new();
    let old = env.claude().join("ccview/archive");
    // old by its meta; years ahead by its meta (not old under any clock); old by its
    // log's time, having no meta
    ccview_session(&old, MIXED, Some("2020-01-01T00:00:00.000Z"));
    ccview_session(&old, "young", Some("2999-01-01T00:00:00.000Z"));
    ccview_session(&old, "nometa", None);
    set_mtime(&old.join("nometa.jsonl"), 1_000_000.0);
    let said =
        "2 of them are older than 90 days: they are marked to keep, so the retention leaves them";
    let (out, _) = stdout(env.cmd().arg("import-ccview").write_stdin("n\n"));
    let (note, question) = (out.find(said), out.find("Copy 3 archived sessions"));
    assert!(
        note.is_some() && note < question,
        "said before the question: {out}"
    );
    assert!(out.contains("Nothing changed."), "{out}");
    assert!(
        !ccvista_core::store::db_path(&env.app()).exists(),
        "a refused import makes no database"
    );
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    assert!(out.contains(said) && code == 0, "{out}");
    let archive = env.app().join("archive");
    let kept = |id: &str| archive.join(format!("{id}.keep")).exists();
    assert_eq!(
        (kept(MIXED), kept("nometa"), kept("young")),
        (true, true, false),
        "the keep markers"
    );
    // the retention, 200 days after the old session's last line, leaves it
    let now = 1_577_836_800.0 + 200.0 * 86_400.0;
    set_mtime(&archive.join("nometa.jsonl"), 1_000_000.0);
    let clean = || clean_archive(&archive, None, Some(90.0), None, &[], false, now);
    assert_eq!(clean(), [], "nothing is removed");
    assert!(archive.join(format!("{MIXED}.jsonl")).exists());
    assert!(archive.join("nometa.jsonl").exists());
    // and it is the marker that keeps it
    set_kept(&archive, MIXED, false).unwrap();
    let gone: Vec<String> = clean().into_iter().map(|a| a.session_id).collect();
    assert_eq!(gone, [MIXED]);
}

#[test]
fn import_ccview_counts_by_the_retention_setting_and_only_what_it_brings_in() {
    use ccvista_core::store::{db, db_path, settings};
    let days = |env: &Env, days: i64| {
        let conn = db::open(&db_path(&env.app())).unwrap();
        settings::put(&conn, &[("archive_days".to_string(), json!(days))].into()).unwrap();
    };
    // no limit: none is older, nothing is said, nothing is marked
    let env = Env::new();
    days(&env, 0);
    ccview_session(
        &env.claude().join("ccview/archive"),
        MIXED,
        Some("2020-01-01T00:00:00.000Z"),
    );
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    assert!(out.contains("Imported 1 sessions") && code == 0, "{out}");
    assert!(!out.contains("older than"), "{out}");
    assert!(!env.app().join(format!("archive/{MIXED}.keep")).exists());
    // the stored days; a session CCVista's archive already has is not brought in, so it
    // is neither counted nor marked
    let env = Env::new();
    days(&env, 30);
    let old = env.claude().join("ccview/archive");
    ccview_session(&old, MIXED, Some("2020-01-01T00:00:00.000Z"));
    ccview_session(&old, "there", Some("2020-01-01T00:00:00.000Z"));
    ccview_session(
        &env.app().join("archive"),
        "there",
        Some("2020-01-01T00:00:00.000Z"),
    );
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    let said = "1 of them is older than 30 days: it is marked to keep, so the retention leaves it";
    assert!(out.contains(said) && code == 0, "{out}");
    assert!(env.app().join(format!("archive/{MIXED}.keep")).exists());
    assert!(!env.app().join("archive/there.keep").exists());
}

#[cfg(unix)]
#[test]
fn import_ccview_skips_links_in_a_sessions_folder() {
    // issue 39 (the fourth sweep, 15): a link in `ccview/archive/<id>/` was followed, so
    // a folder from anywhere was copied into the archive (and a link to a parent folder
    // was copied into itself until the path was too long)
    use std::os::unix::fs::symlink;
    let env = Env::new();
    let old = env.claude().join("ccview/archive");
    let outside = env.root.join("outside");
    std::fs::create_dir_all(old.join(MIXED).join("sub")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("other.txt"), "not a session's").unwrap();
    std::fs::write(old.join(MIXED).join("sub/own.txt"), "the session's").unwrap();
    symlink(&outside, old.join(MIXED).join("linked-folder")).unwrap();
    symlink(
        outside.join("other.txt"),
        old.join(MIXED).join("linked-file"),
    )
    .unwrap();
    // and a session whose whole folder is a link
    symlink(&outside, old.join("linked")).unwrap();
    for id in [MIXED, "linked"] {
        let text = std::fs::read(fixtures().join("mixed.jsonl")).unwrap();
        std::fs::write(old.join(format!("{id}.jsonl")), text).unwrap();
    }
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    assert!(out.contains("Imported 2 sessions") && code == 0, "{out}");
    let new = env.app().join("archive");
    assert!(
        new.join(MIXED).join("sub/own.txt").exists(),
        "its own files"
    );
    let there = |p: PathBuf| p.symlink_metadata().is_ok();
    assert!(
        !there(new.join(MIXED).join("linked-folder")),
        "a linked folder"
    );
    assert!(!there(new.join(MIXED).join("linked-file")), "a linked file");
    assert!(
        !there(new.join("linked")),
        "a session's folder that is a link"
    );
    assert!(
        outside.join("other.txt").exists(),
        "what a link names stays"
    );
}

#[test]
fn measure_samples_a_process() {
    let env = Env::new();
    let me = std::process::id().to_string();
    let (out, code) =
        stdout(
            env.cmd()
                .args(["measure", &me, "--seconds", "0.3", "--interval", "0.1"]),
        );
    assert!(code == 0 && out.contains("avg CPU%"), "{out}");
    assert!(
        out.contains("growth"),
        "first, last and growth for the eight-hour run"
    );
    // --log appends a CSV line per sample (PLAN 4.5)
    let log = env.work().join("m.csv");
    let (_, code) = stdout(env.cmd().args([
        "measure",
        &me,
        "--seconds",
        "0.3",
        "--interval",
        "0.1",
        "--log",
        log.to_str().unwrap(),
    ]));
    assert_eq!(code, 0);
    let csv = std::fs::read_to_string(&log).unwrap();
    assert!(
        csv.starts_with("seconds,pid,program,cpu_percent,rss_bytes\n"),
        "{csv}"
    );
    assert!(csv.lines().count() >= 3, "{csv}");
}

#[test]
fn query_is_read_only_and_answers_the_letter_count() {
    let env = Env::new();
    env.archive("mixed.jsonl", MIXED);
    env.cmd().arg("sessions").assert().success(); // builds the database
    let sql = "SELECT turn, LENGTH(text) - LENGTH(REPLACE(text,'a','')) AS a_count FROM answers WHERE session_id = ? ORDER BY turn";
    let (out, code) = stdout(env.cmd().args(["query", sql, "--params", MIXED]));
    assert_eq!(code, 0);
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        ["turn  a_count", "1     1", "(1 row)"]
    );
    let (out, _) = stdout(
        env.cmd()
            .args(["query", "SELECT id, turns FROM sessions", "--json"]),
    );
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v[0]["turns"], 3);
    let refused = env
        .cmd()
        .args(["query", "DELETE FROM sessions"])
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("only read-only statements"));
}

#[test]
fn the_boards_frame_fixtures_are_current() {
    // mixed: most event kinds; risky: a danger finding; claims: test runs and claims;
    // web: fetches, a search, a background command and a monitor; agents: two subagents
    for name in ["mixed", "risky", "claims", "web", "agents"] {
        let env = Env::new();
        let (out, code) = stdout(env.cmd().args([
            "dump-frames",
            fixtures().join(format!("{name}.jsonl")).to_str().unwrap(),
        ]));
        assert_eq!(code, 0);
        let frames: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(frames[0]["type"], "welcome");
        assert_eq!(frames[1]["type"], "session");
        let path = fixtures().join(format!("frames/{name}.json"));
        if std::env::var_os("CCVISTA_UPDATE_EXPECTED").is_some() {
            std::fs::write(&path, &out).unwrap();
        }
        let want = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(
            out, want,
            "tests/fixtures/frames/{name}.json is stale: CCVISTA_UPDATE_EXPECTED=1 cargo test -p ccvista --test cli"
        );
    }
}

// ---- config (phase 9.5b) ----------------------------------------------------------------

#[test]
fn config_export_then_import_into_a_fresh_data_folder() {
    use ccvista_core::store::{db, db_path, layouts, settings};
    let from = Env::new();
    {
        let conn = db::open(&db_path(&from.app())).unwrap();
        let values = [
            ("theme".to_string(), json!("dark")),
            ("notify.idle_minutes".to_string(), json!(10)),
            (
                ccvista_core::follow::ON_NEW_SESSION.to_string(),
                json!("stay"),
            ),
            (
                ccvista_core::follow::ON_SESSION_END.to_string(),
                json!("switch"),
            ),
            ("pane:letter-count".to_string(), json!({"x": 1})),
            ("games.snake.best".to_string(), json!(42)),
        ]
        .into();
        settings::put(&conn, &values).unwrap();
        layouts::put(&conn, "work", &json!({"view": "commands"})).unwrap();
        layouts::put(&conn, "last", &json!({"view": "diffs"})).unwrap();
    }
    let file = from.work().join("ccvista-settings.json");
    let (out, code) = stdout(
        from.cmd()
            .args(["config", "export", file.to_str().unwrap()]),
    );
    assert_eq!(code, 0, "{out}");
    let written: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(written["ccvista"], 1);
    assert_eq!(written["settings"]["theme"], "dark");
    // the two following settings travel (FLW-5a)
    assert_eq!(written["settings"]["follow.on_new_session"], "stay");
    assert_eq!(written["settings"]["follow.on_session_end"], "switch");
    assert!(
        written["settings"].get("pane:letter-count").is_none(),
        "a pane's own"
    );
    assert!(
        written["settings"].get("games.snake.best").is_none(),
        "a high score"
    );
    assert_eq!(written["layouts"]["work"], json!({"view": "commands"}));

    let to = Env::new();
    let (out, code) = stdout(
        to.cmd()
            .args(["config", "import", file.to_str().unwrap()])
            .write_stdin("n\n"),
    );
    assert_eq!(code, 1);
    assert!(
        out.contains("setting theme: (unset) -> \"dark\"") && out.contains("layout work: added"),
        "{out}"
    );
    assert!(out.contains("Nothing changed."));
    let (out, code) = stdout(
        to.cmd()
            .args(["config", "import", file.to_str().unwrap(), "--yes"]),
    );
    assert_eq!(code, 0, "{out}");
    let conn = db::open(&db_path(&to.app())).unwrap();
    let got = settings::get_all(&conn).unwrap();
    assert_eq!(got["theme"], "dark");
    assert_eq!(got["notify.idle_minutes"], 10);
    assert_eq!(got["follow.on_session_end"], "switch");
    assert!(!got.contains_key("games.snake.best"));
    assert_eq!(
        layouts::get(&conn, "last").unwrap(),
        Some(json!({"view": "diffs"}))
    );
    let (out, _) = stdout(to.cmd().args(["config", "import", file.to_str().unwrap()]));
    assert!(out.contains("Nothing to change"), "{out}");
}

// ---- panes ----------------------------------------------------------------------------

/// A pane's folder under the test's `work`: its manifest and a page.
fn pane_source(env: &Env, manifest: Value) -> PathBuf {
    let folder = env.work().join(manifest["id"].as_str().unwrap());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("manifest.json"), manifest.to_string()).unwrap();
    std::fs::write(folder.join("index.html"), "<p>hi</p>").unwrap();
    folder
}

#[test]
fn panes_remove_deletes_the_panes_settings_and_yes_says_what_it_accepts() {
    // issue 39 (the SDK review, A7): `remove` deleted the folder only, so a pane
    // installed later under the same id found the old one's settings; and `--yes`
    // accepted what the manifest asks for without naming it
    use ccvista_core::store::{db, db_path, settings};
    let env = Env::new();
    let folder = pane_source(
        &env,
        json!({"id": "letters", "title": "Letters",
            "permissions": {"query": true, "network": ["https://api.example.com"]}}),
    );
    let (out, code) = stdout(env.cmd().args(["panes", "install", "--yes"]).arg(&folder));
    assert_eq!(code, 0, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[0],
        "letters: accepting without asking (--yes): the database, https://api.example.com",
        "{out}"
    );
    assert!(lines[1].starts_with("installed letters"), "{out}");
    // a pane that asks for nothing has nothing to say
    let plain = pane_source(&env, json!({"id": "plain", "title": "Plain"}));
    let (out, _) = stdout(env.cmd().args(["panes", "install", "--yes"]).arg(&plain));
    assert!(out.starts_with("installed plain"), "{out}");

    let saved = |values: Value| {
        let conn = db::open(&db_path(&env.app())).unwrap();
        let values = serde_json::from_value(values).unwrap();
        settings::put(&conn, &values).unwrap();
    };
    saved(json!({"pane:letters": {"color": "red"}, "pane:letters-2": {"n": 1}, "theme": "dark"}));
    let (out, code) = stdout(env.cmd().args(["panes", "remove", "letters"]));
    assert_eq!(
        (out.as_str(), code),
        ("removed letters and its settings\n", 0)
    );
    let conn = db::open(&db_path(&env.app())).unwrap();
    let left = settings::get_all(&conn).unwrap();
    assert!(!left.contains_key("pane:letters"), "{left:?}");
    // another pane's, and the board's own, stay
    assert_eq!(left["pane:letters-2"], json!({"n": 1}));
    assert_eq!(left["theme"], "dark");
    drop(conn);
    // a pane that is not installed: nothing is removed, its settings neither
    saved(json!({"pane:ghost": {"n": 2}}));
    let (_, code) = stdout(env.cmd().args(["panes", "remove", "ghost"]));
    assert_ne!(code, 0);
    let conn = db::open(&db_path(&env.app())).unwrap();
    assert!(settings::get_all(&conn).unwrap().contains_key("pane:ghost"));
}

#[test]
fn panes_remove_makes_no_database_where_there_is_none() {
    use ccvista_core::store::db_path;
    let env = Env::new();
    let plain = pane_source(&env, json!({"id": "plain", "title": "Plain"}));
    let (_, code) = stdout(env.cmd().args(["panes", "install"]).arg(&plain));
    assert_eq!(code, 0);
    let had = db_path(&env.app()).exists();
    let (out, code) = stdout(env.cmd().args(["panes", "remove", "plain"]));
    assert_eq!(code, 0, "{out}");
    assert_eq!(db_path(&env.app()).exists(), had);
    assert!(!had, "install makes no database either");
}

#[test]
fn panes_install_ends_by_saying_to_reload_an_open_board() {
    // issue 39 (the SDK review, C2): the last line sent the reader straight to the pane
    // menu, where a board that was already open does not have the pane
    let env = Env::new();
    let plain = pane_source(&env, json!({"id": "plain", "title": "Plain"}));
    let (out, code) = stdout(env.cmd().args(["panes", "install"]).arg(&plain));
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out.lines().last(),
        Some(
            "reload the board if it is open, then add the pane with Ctrl+p → Change pane \
             to… → Plain"
        ),
        "{out}"
    );
}

#[cfg(unix)]
#[test]
fn panes_dev_says_what_it_allowed_without_asking() {
    // issue 39 (the SDK review, A3): `panes dev` allows everything the manifest asks
    // for, on the real database, and said nothing about it
    use std::io::Read;
    let said = |manifest: Value| {
        let env = Env::new();
        let folder = pane_source(&env, manifest);
        let dev = std::process::Command::new(assert_cmd::cargo::cargo_bin("ccvista"))
            .args(["panes", "dev", "--no-open"])
            .arg(&folder)
            .env("CLAUDE_CONFIG_DIR", env.claude())
            .env("CCVISTA_DIR", env.app())
            .env("HOME", &env.root)
            .current_dir(env.work())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut dev = Reaped(dev);
        let info = env.app().join("server.json");
        let deadline = Instant::now() + std::time::Duration::from_secs(20);
        while !info.exists() && Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
        }
        assert!(info.exists(), "panes dev never wrote server.json");
        let sent = std::process::Command::new("kill")
            .args(["-TERM", &dev.0.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        // it ends by the signal, or the test fails here instead of waiting for ever
        let deadline = Instant::now() + std::time::Duration::from_secs(20);
        while dev.0.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "panes dev did not end");
            std::thread::sleep(std::time::Duration::from_millis(20)); // the poll interval
        }
        // everything it printed (a few lines: the pipe never fills)
        let mut out = String::new();
        dev.0
            .stdout
            .take()
            .unwrap()
            .read_to_string(&mut out)
            .unwrap();
        out
    };
    let out = said(json!({"id": "letters", "title": "Letters",
        "permissions": {"query": true, "network": ["https://api.example.com"]}}));
    assert!(
        out.lines()
            .any(|l| l == "allowed without asking: the database, https://api.example.com"),
        "{out}"
    );
    let out = said(json!({"id": "plain", "title": "Plain"}));
    assert!(
        out.lines().any(|l| l == "allowed without asking: nothing"),
        "{out}"
    );
}

#[test]
fn import_ccview_skips_a_log_whose_name_is_not_a_sessions_id() {
    // a file `..jsonl` in the old archive (its stem is `.`) was taken for the session `.`,
    // whose folder is the old archive itself: all of it was copied into CCVista's archive
    let env = Env::new();
    let old = env.claude().join("ccview/archive");
    ccview_session(&old, MIXED, Some("2999-01-01T00:00:00.000Z"));
    std::fs::copy(fixtures().join("mixed.jsonl"), old.join("..jsonl")).unwrap();
    std::fs::write(old.join("stray.txt"), "made up").unwrap();
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    assert_eq!(code, 0, "{out}");
    let said = "1 log is skipped: its name is not a session's id.";
    let (note, question) = (out.find(said), out.find("Imported 1 sessions"));
    assert!(note.is_some() && note < question, "{out}");
    let archive = env.app().join("archive");
    assert!(archive.join(format!("{MIXED}.jsonl")).exists());
    assert!(!archive.join("stray.txt").exists(), "a file of no session");
    assert!(!archive.join("..jsonl").exists());
}

#[test]
fn an_import_marked_to_keep_does_not_make_the_retention_remove_the_users_own_sessions() {
    // the import marks its old sessions "keep". A kept session counted in the archive's
    // size, and the size rule removes the oldest sessions that are not kept until the
    // archive is under `archive_max_mb`: with kept sessions larger than the limit it
    // never got under it, and the sweep removed every session of the user's own older
    // than 24 hours, here one recorded two days ago. The import said nothing of the limit.
    use ccvista_core::store::archive::{clean_archive, session_size};
    let env = Env::new();
    let archive = env.app().join("archive");
    // the user's own recording: its last line two days before `now`
    let now = 1_767_225_600.0 + 9.0 * 86_400.0; // 2026-01-10 00:00 UTC
    // (a short log: far under the limit by itself, as a session is under 2,000 MB)
    std::fs::write(archive.join("mine.jsonl"), "{\"type\": \"user\"}\n").unwrap();
    let meta = json!({"session_id": "mine", "last_update": "2026-01-08T00:00:00.000Z"});
    std::fs::write(archive.join("mine.meta.json"), meta.to_string()).unwrap();
    // the old tool's archive: one session, years old
    let old = env.claude().join("ccview/archive");
    ccview_session(&old, MIXED, Some("2020-01-01T00:00:00.000Z"));
    // a stored limit of 1 KB: under what the import weighs
    {
        use ccvista_core::store::{db, db_path, settings};
        let conn = db::open(&db_path(&env.app())).unwrap();
        settings::put(
            &conn,
            &[("archive_max_mb".to_string(), json!(0.001))].into(),
        )
        .unwrap();
    }
    let (out, code) = stdout(env.cmd().args(["import-ccview", "--yes"]));
    assert!(out.contains("marked to keep") && code == 0, "{out}");
    let said = "The sessions it brings in are larger than the archive's size limit of 0.001 MB: those marked to keep do not count toward it; of the others, the retention removes the oldest until the archive is under it.";
    let (note, done) = (out.find(said), out.find("Imported 1 sessions"));
    assert!(note.is_some() && note < done, "{out}");
    assert!(archive.join(format!("{MIXED}.keep")).exists());
    // the limit is under what the import alone weighs (as 3 GB imported against 2,000
    // MB), and far over the user's own session: only the kept import is over it
    let imported = session_size(&archive, MIXED) as f64;
    let max_mb = imported * 0.9 / (1024.0 * 1024.0);
    assert!((session_size(&archive, "mine") as f64) < imported * 0.1);
    let gone: Vec<String> =
        clean_archive(&archive, None, Some(90.0), Some(max_mb), &[], false, now)
            .into_iter()
            .map(|a| a.session_id)
            .collect();
    assert_eq!(
        gone, [""; 0],
        "the retention removed the user's two-day-old session to make room for the kept import"
    );
    assert!(archive.join("mine.jsonl").exists());
}
