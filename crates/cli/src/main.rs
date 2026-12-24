//! The `ccvista` command.

/// The program chooses the allocator; the core, a library, takes no side. mimalloc gives
/// freed memory back and fragments less than macOS's malloc: opening a 228 MB session
/// leaves 150 MB less RSS behind (docs/MEASURE.md 9.7, Decisions log 2026-12-03).
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod answer;
mod audit;
mod config;
mod debug;
mod follow;
mod frames;
mod hook;
mod import;
mod init;
mod measure;
mod panes;
mod ps;
mod queries;
mod serve;
mod status;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// A live monitor for Claude Code sessions.
#[derive(Parser)]
#[command(name = "ccvista", version)]
#[command(after_help = "Examples:\n\
    \x20 ccvista status\n\
    \x20     Claude's state in this folder's session, in one line\n\
    \x20 ccvista grep \"cargo test\"\n\
    \x20     search every archived session\n\
    \x20 ccvista serve\n\
    \x20     serve the board and print its address")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Which session a command is about.
#[derive(clap::Args, Clone, Default)]
pub struct Which {
    /// The project folder (default: the current folder).
    #[arg(long, value_name = "DIR")]
    project: Option<PathBuf>,
    /// The newest session in any project.
    #[arg(long)]
    any: bool,
    /// One specific session: an id or a log path.
    #[arg(long, value_name = "ID|PATH")]
    session: Option<String>,
}

#[derive(Subcommand)]
enum Command {
    /// Claude's state in one line; the exit code is the state (0 working, 1 your turn,
    /// 2 needs approval, 3 needs input, 4 not running, 5 no session, 6 an error).
    #[command(after_help = "Examples:\n\
        \x20 ccvista status\n\
        \x20 ccvista status --any --json")]
    Status(status::Args),
    /// Archived sessions.
    #[command(after_help = "Examples:\n\
        \x20 ccvista sessions\n\
        \x20 ccvista sessions parser --limit 5")]
    Sessions(queries::SessionsArgs),
    /// Search every archived session: commands, files, prompts, answers, notes.
    #[command(after_help = "Examples:\n\
        \x20 ccvista grep \"cargo test\" --in commands --since 7\n\
        \x20 ccvista grep -i timeout --project ~/code/app")]
    Grep(queries::GrepArgs),
    /// Per day and project: turns, cost, working and waiting time, failures, tests.
    #[command(after_help = "Examples:\n\
        \x20 ccvista stats\n\
        \x20 ccvista stats --all --days 30 --format json")]
    Stats(queries::StatsArgs),
    /// Earlier sessions that changed a file.
    #[command(after_help = "Examples:\n\
        \x20 ccvista history src/main.rs\n\
        \x20 ccvista history README.md --limit 10")]
    History(queries::HistoryArgs),
    /// Commands you approved by hand, and the allow rules to paste.
    #[command(after_help = "Examples:\n\
        \x20 ccvista approvals\n\
        \x20 ccvista approvals --days 30")]
    Approvals(queries::ApprovalsArgs),
    /// Export a session as Markdown, HTML, JSON or a review.
    #[command(after_help = "Examples:\n\
        \x20 ccvista export -o -\n\
        \x20 ccvista export 1a2b3c4d --format html --redact -o session.html")]
    Export(queries::ExportArgs),
    /// Remove stale lock files, and old archived sessions when asked.
    #[command(after_help = "Examples:\n\
        \x20 ccvista clean\n\
        \x20 ccvista clean --dry-run --archive-days 90")]
    Clean(queries::CleanArgs),
    /// Serve the board on this machine (and, with --tailscale, your tailnet).
    #[command(after_help = "Examples:\n\
        \x20 ccvista serve\n\
        \x20 ccvista serve --tailscale --allow you@example.com\n\
        \x20 ccvista serve --port 4000 --allow-host host.docker.internal")]
    Serve(serve::Args),
    /// Rebuild the database from the archive.
    #[command(after_help = "Examples:\n\
        \x20 ccvista reindex")]
    Reindex,
    /// Run a read-only SQL query on the database (see docs/SCHEMA.md).
    #[command(after_help = "Examples:\n\
        \x20 ccvista query \"select count(*) from sessions\"\n\
        \x20 ccvista query \"select project, sum(turns) from sessions group by project\" --json")]
    Query(queries::QueryArgs),
    /// The CCVista processes running on this machine (and stopping them).
    #[command(after_help = "Examples:\n\
        \x20 ccvista ps\n\
        \x20 ccvista ps --kill 4242")]
    Ps(ps::Args),
    /// The hook Claude Code runs (reads JSON on stdin, exits 0; prints only with --carry-over).
    Hook(hook::Args),
    /// Show the hook registration for Claude Code's settings, and add it if you say so.
    #[command(after_help = "Examples:\n\
        \x20 ccvista init --print\n\
        \x20 ccvista init --carry-over --yes")]
    Init(init::Args),
    /// Everything CCVista reads, writes and listens on, with the real paths.
    #[command(after_help = "Examples:\n\
        \x20 ccvista audit")]
    Audit,
    /// Copy the previous tool's archive, notes, bookmarks, layouts and keys (asks first).
    #[command(after_help = "Examples:\n\
        \x20 ccvista import-ccview\n\
        \x20 ccvista import-ccview --yes")]
    ImportCcview(import::Args),
    /// Install, list and remove your own panes; `dev` while you write one.
    #[command(after_help = "Examples:\n\
        \x20 ccvista panes list\n\
        \x20 ccvista panes install ./letter-count")]
    #[command(subcommand, alias = "pane")]
    Panes(panes::Panes),
    /// Sample CPU and memory of every CCVista process (and Claude Code) for a while.
    Measure(measure::Args),
    /// Settings and saved layouts as a file: `config export <file>`, `config import <file>`.
    #[command(after_help = "Examples:\n\
        \x20 ccvista config export ccvista-settings.json\n\
        \x20 ccvista config import ccvista-settings.json")]
    #[command(subcommand)]
    Config(config::Config),
    /// The debug log: `debug on`, `debug off` (from the next start), `debug send` (the logs
    /// in one file on the Desktop, to send with a report).
    #[command(after_help = "Examples:\n\
        \x20 ccvista debug on\n\
        \x20 ccvista debug send")]
    #[command(subcommand)]
    Debug(debug::Debug),
    /// The frames a board gets for a log, as JSON (for the board's tests).
    #[command(hide = true)]
    DumpFrames {
        /// The log.
        log: PathBuf,
    },
    /// Follow a session and print one line of counts per batch (for measuring).
    #[command(hide = true)]
    Follow {
        /// A session id or log path; default: the session of the current folder.
        #[arg(long)]
        session: Option<String>,
        /// The project folder; default: the current folder.
        #[arg(long)]
        project: Option<PathBuf>,
    },
}

fn run(command: Command) -> anyhow::Result<u8> {
    Ok(match command {
        Command::Status(a) => status::run(&a)?,
        Command::Sessions(a) => queries::sessions(&a)?,
        Command::Grep(a) => queries::grep(&a)?,
        Command::Stats(a) => queries::stats(&a)?,
        Command::History(a) => queries::history(&a)?,
        Command::Approvals(a) => queries::approvals(&a)?,
        Command::Export(a) => queries::export(&a)?,
        Command::Clean(a) => queries::clean(&a)?,
        Command::Serve(a) => serve::run(&a)?,
        Command::Reindex => queries::reindex()?,
        Command::Query(a) => queries::query(&a)?,
        Command::Ps(a) => ps::run(&a)?,
        Command::Hook(a) => hook::run(&a),
        Command::Init(a) => init::run(&a)?,
        Command::Audit => audit::run()?,
        Command::Panes(p) => panes::run(&p)?,
        Command::Config(c) => config::run(&c)?,
        Command::Debug(d) => debug::run(&d)?,
        Command::ImportCcview(a) => import::run(&a)?,
        Command::Measure(a) => {
            measure::run(&a)?;
            0
        }
        Command::DumpFrames { log } => frames::run(&log)?,
        Command::Follow { session, project } => {
            follow::run(session, project)?;
            0
        }
    })
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // what the app kept under its old name, ccboard, is moved here first; the commands
    // that use no data folder run without it (and then open no log in it)
    let no_data = matches!(
        cli.command,
        Command::Hook(_) | Command::Ps(_) | Command::Init(_) | Command::Measure(_)
    );
    if !no_data {
        use ccvista_core::legacy::{Adopt, adopt};
        let found = adopt();
        if let Some(why) = found.blocked() {
            eprintln!("ccvista: {why}");
            return ExitCode::from(if matches!(cli.command, Command::Status(_)) {
                status::ERROR
            } else {
                1
            });
        }
        match found {
            Adopt::Moved => eprintln!("ccvista: ccboard's data folder is CCVista's now"),
            Adopt::Both(old) if matches!(cli.command, Command::Serve(_)) => eprintln!(
                "ccvista: ccboard's data in {} is not used: CCVista has its own",
                old.display()
            ),
            _ => {}
        }
    }
    // the hook must stay silent and under 50 ms: it never opens the debug log
    let logging = !matches!(cli.command, Command::Hook(_))
        && !(no_data && ccvista_core::legacy::waiting())
        && ccvista_core::paths::debug_log(&ccvista_core::paths::app_dir(), env!("CCVISTA_COMMIT"));
    // `status` says Claude's state in its exit code, 1 being "your turn": its errors exit
    // 6, every other command's 1 (review SYS-19)
    let failed = if matches!(cli.command, Command::Status(_)) {
        status::ERROR
    } else {
        1
    };
    let code = match run(cli.command) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            tracing::warn!(error = format!("{err:#}"), "command failed");
            eprintln!("ccvista: {err:#}");
            ExitCode::from(failed)
        }
    };
    // a clean end: the next start does not report this run as one that never quit
    if logging {
        ccvista_core::diag::close_run(&ccvista_core::paths::app_dir());
    }
    code
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    /// Every command a user can find in `--help`, with its full name ("ccvista panes
    /// install"): hidden ones and clap's own `help` are left out.
    fn visible(cmd: &clap::Command, name: &str, out: &mut Vec<(String, clap::Command)>) {
        out.push((name.to_string(), cmd.clone()));
        for sub in cmd.get_subcommands() {
            if !sub.is_hide_set() && sub.get_name() != "help" {
                visible(sub, &format!("{name} {}", sub.get_name()), out);
            }
        }
    }

    /// A command line as a shell splits it, with "double quotes" only.
    fn words(line: &str) -> Vec<String> {
        let (mut all, mut word, mut quoted, mut any) = (Vec::new(), String::new(), false, false);
        for c in line.chars() {
            match c {
                '"' => (quoted, any) = (!quoted, true),
                ' ' if !quoted => {
                    if any {
                        all.push(std::mem::take(&mut word));
                    }
                    any = false;
                }
                c => {
                    word.push(c);
                    any = true;
                }
            }
        }
        if any {
            all.push(word);
        }
        all
    }

    #[test]
    fn every_visible_commands_help_ends_with_examples_that_parse() {
        // a new command without examples fails here, and so does an example whose flag
        // was renamed: each line that starts "  ccvista " is parsed as a command line
        let mut all = Vec::new();
        visible(&Cli::command(), "ccvista", &mut all);
        assert!(all.len() > 20, "{} commands", all.len());
        for (name, mut cmd) in all {
            let help = cmd.render_long_help().to_string();
            let Some((_, examples)) = help.split_once("\nExamples:\n") else {
                panic!("`{name} --help` has no \"Examples:\"\n{help}");
            };
            let lines: Vec<&str> = examples
                .lines()
                .filter(|l| l.starts_with("  ccvista "))
                .collect();
            assert!(!lines.is_empty(), "`{name} --help` has no example\n{help}");
            for line in lines {
                assert!(
                    line.trim().starts_with(&name),
                    "`{name} --help` shows another command: {line}"
                );
                if let Err(e) = Cli::command().try_get_matches_from(words(line.trim())) {
                    panic!("`{name} --help`: the example does not parse: {line}\n{e}");
                }
            }
        }
    }

    #[test]
    fn the_hidden_commands_are_the_internal_ones() {
        let hidden: Vec<String> = Cli::command()
            .get_subcommands()
            .filter(|c| c.is_hide_set())
            .map(|c| c.get_name().to_string())
            .collect();
        assert_eq!(hidden, ["hook", "measure", "dump-frames", "follow"]);
    }
}
