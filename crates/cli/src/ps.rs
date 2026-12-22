//! `ccboard ps`: the ccboard processes on this machine, and stopping them.

use std::time::Duration;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

#[derive(clap::Args)]
pub struct Args {
    /// Stop these processes (or, with no pid, every one listed).
    #[arg(long)]
    kill: bool,
    /// Process ids to stop with --kill.
    pids: Vec<u32>,
}

/// One ccboard process.
pub struct Proc {
    pub pid: u32,
    pub what: String,
    pub args: String,
    pub folder: String,
    pub started: u64,
    pub rss: u64,
}

/// (what, rest) for a ccboard command line, None for anything else.
pub fn what(cmd: &[String]) -> Option<(String, String)> {
    let first = cmd.first()?;
    let name = std::path::Path::new(first).file_name()?.to_string_lossy();
    // Windows names the programs `ccboard.exe` and `ccboard-app.exe` (issue 37)
    let lower = name.to_ascii_lowercase();
    let name = match lower.strip_suffix(".exe") {
        Some(stem) => stem.to_string(),
        None => name.into_owned(),
    };
    match name.as_str() {
        "ccboard-app" => Some(("app".into(), cmd[1..].join(" "))),
        "ccboard" => {
            let rest = &cmd[1..];
            match rest.first() {
                Some(sub) if !sub.starts_with('-') => Some((sub.clone(), rest[1..].join(" "))),
                _ => Some(("ccboard".into(), rest.join(" "))),
            }
        }
        _ => None,
    }
}

pub fn find(system: &System) -> Vec<Proc> {
    let me = Pid::from_u32(std::process::id());
    let mut out: Vec<Proc> = Vec::new();
    for (pid, p) in system.processes() {
        let cmd: Vec<String> = p
            .cmd()
            .iter()
            .map(|c| c.to_string_lossy().into_owned())
            .collect();
        let Some((what, args)) = (*pid != me).then(|| self::what(&cmd)).flatten() else {
            continue;
        };
        let folder = p
            .cwd()
            .map_or("?".into(), |c| c.to_string_lossy().into_owned());
        out.push(Proc {
            pid: pid.as_u32(),
            what,
            args,
            folder,
            started: p.start_time(),
            rss: p.memory(),
        });
    }
    out.sort_by_key(|p| p.started);
    out
}

/// The listed processes, as (pid, start time), that still run: `started_now` is the start
/// time of the process a pid names now, None when there is none. A pid whose process
/// started at another time is another program's by now: never ours to kill (issue 39).
fn still_running(
    listed: &[(u32, u64)],
    started_now: impl Fn(u32) -> Option<u64>,
) -> Vec<(u32, u64)> {
    listed
        .iter()
        .copied()
        .filter(|(pid, started)| started_now(*pid) == Some(*started))
        .collect()
}

/// How many of `total` processes were stopped: `left` still ran after the wait, `killed`
/// of them took the hard kill.
fn stopped(total: usize, left: usize, killed: usize) -> usize {
    total - left + killed
}

fn age(started: u64, now: u64) -> String {
    let s = now.saturating_sub(started);
    match s {
        s if s < 3600 => format!("{}m", s / 60),
        s if s < 86_400 => format!("{}h{:02}m", s / 3600, s % 3600 / 60),
        s => format!("{}d{}h", s / 86_400, s % 86_400 / 3600),
    }
}

pub fn run(args: &Args) -> anyhow::Result<u8> {
    let mut system = System::new();
    let refresh = ProcessRefreshKind::nothing()
        .with_memory()
        .with_cmd(UpdateKind::Always)
        .with_cwd(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
    let procs = find(&system);
    if args.kill {
        // only ccboard's own processes, never one a pid names by mistake (Claude Code's
        // among them: ccboard never controls Claude; review SYS-7)
        let ours: Vec<u32> = procs.iter().map(|p| p.pid).collect();
        let pids: Vec<u32> = if args.pids.is_empty() {
            ours
        } else {
            let (mine, not): (Vec<u32>, Vec<u32>) =
                args.pids.iter().partition(|p| ours.contains(p));
            for pid in not {
                println!("{pid}: not a ccboard process, left alone");
            }
            mine
        };
        // each with the start time it was listed with: a pid alone can be another
        // program's a moment later (issue 39)
        let listed: Vec<(u32, u64)> = procs
            .iter()
            .filter(|p| pids.contains(&p.pid))
            .map(|p| (p.pid, p.started))
            .collect();
        let total = listed.len();
        if total == 0 {
            println!("stopped 0 of 0 process(es)");
            return Ok(0);
        }
        for (pid, _) in &listed {
            if let Some(p) = system.process(Pid::from_u32(*pid)) {
                let _ = p.kill_with(Signal::Term);
            }
        }
        // up to 5 s for a clean exit (the app's own quit waits 2 s for its server): a hard
        // kill in the middle of it lost `windows.open` and left `server.json` behind
        // (changes.md B13, 2026-12-11)
        let mut left = listed.clone();
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(500));
            system.refresh_processes(ProcessesToUpdate::All, true);
            left = still_running(&listed, |pid| {
                system.process(Pid::from_u32(pid)).map(|p| p.start_time())
            });
            if left.is_empty() {
                break;
            }
        }
        // `left` is from the last refresh, so each pid here is still the process listed
        let mut killed = 0;
        for (pid, _) in &left {
            if let Some(p) = system.process(Pid::from_u32(*pid))
                && p.kill()
            {
                killed += 1;
            }
        }
        println!(
            "stopped {} of {total} process(es)",
            stopped(total, left.len(), killed)
        );
        return Ok(0);
    }
    if procs.is_empty() {
        println!("no ccboard processes");
        return Ok(1);
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let home = std::env::var("HOME").unwrap_or_default();
    println!(
        "{:<8} {:<8} {:>6}  {:<10} {:<30} ARGS",
        "PID", "RUNNING", "MEM", "WHAT", "FOLDER"
    );
    for p in procs {
        let folder = if !home.is_empty() && p.folder.starts_with(&home) {
            format!("~{}", &p.folder[home.len()..])
        } else {
            p.folder
        };
        let args: String = p.args.chars().take(60).collect();
        println!(
            "{:<8} {:<8} {:>5}M  {:<10} {:<30} {args}",
            p.pid,
            age(p.started, now),
            p.rss / 1_000_000,
            p.what,
            folder
        );
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::{still_running, stopped, what};

    #[test]
    fn only_the_process_that_was_listed_counts_as_still_running() {
        // issue 39 (the fourth sweep, 11): the hard kill went by pid alone, so a pid that
        // another program got during the 5 s wait was killed with it
        let listed = [(10, 100), (11, 100), (12, 100)];
        let now = |pid: u32| match pid {
            11 => Some(100), // the same process, still there
            12 => Some(105), // ended; another program started since has its pid
            _ => None,       // ended
        };
        assert_eq!(still_running(&listed, now), [(11, 100)]);
    }

    #[test]
    fn a_process_killed_hard_counts_as_stopped() {
        // three asked for, one did not leave by itself and was killed hard
        assert_eq!(stopped(3, 1, 1), 3);
        // one that could not be killed is not stopped
        assert_eq!(stopped(3, 1, 0), 2);
        assert_eq!(stopped(2, 0, 0), 2);
    }

    fn cmd(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn a_windows_program_name_is_known_too() {
        // issue 37: `ccboard.exe` and `ccboard-app.exe` were "not ccboard"
        assert_eq!(
            what(&cmd(&["ccboard.exe", "serve", "--port", "1"])),
            Some(("serve".into(), "--port 1".into()))
        );
        assert_eq!(
            what(&cmd(&["/x/CCBOARD.EXE", "--version"])),
            Some(("ccboard".into(), "--version".into()))
        );
        assert_eq!(
            what(&cmd(&["ccboard-app.exe"])),
            Some(("app".into(), String::new()))
        );
        // as before
        assert_eq!(
            what(&cmd(&["/usr/local/bin/ccboard", "hook"])),
            Some(("hook".into(), String::new()))
        );
        assert_eq!(what(&cmd(&["ccboard-helper.exe"])), None);
        assert_eq!(what(&cmd(&["notccboard"])), None);
    }
}
