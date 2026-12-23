//! Test runs found in Bash commands, and their summary read from the output (port of
//! the reference's `testruns.py`).

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::model::{BackgroundEvent, ToolResult};
use crate::watch::risk::{SSH_VALUES, Simple, split};

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

static HEREDOC: LazyLock<Regex> = LazyLock::new(|| re(r#"<<-?\s*['"]?([A-Za-z_][A-Za-z0-9_]*)"#));
static PYTEST_SUMMARY: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^=*\s*((?:\d+ \w+(?:, )?)+) in ([\d.]+)s"));
static PYTEST_FAILED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(?:FAILED|ERROR) (\S+)"));
static JEST: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^Tests:\s+(.*?)\s*$"));
static JEST_SUITES: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^Test Suites:\s+(.*?)\s*$"));
static JEST_FAILED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*✕ (.+?)(?: \(\d+ ms\))?$"));
static VITEST: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*Tests\s+(\d.*?)\s*$"));
static VITEST_FILES: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*Test Files\s+(.*?)\s*$"));
static VITEST_FAILED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*(?:×|✗|FAIL)\s+(\S.*?)$"));
static CARGO: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"test result: (\w+)\. (\d+) passed; (\d+) failed;(?: (\d+) ignored;)?(?:.*?finished in ([\d.]+)s)?",
    )
});
static CARGO_FAIL: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^---- (\S+) stdout ----"));
static GO_FAIL: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^--- FAIL: (\S+)"));
static GO_PASS: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^--- PASS: \S"));
static GO_SKIP: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^--- SKIP: \S"));
/// A terminal's colour and style codes (`pytest --color=yes`, `FORCE_COLOR=1`).
static ANSI: LazyLock<Regex> = LazyLock::new(|| re(r"\x1b\[[0-9;?]*[A-Za-z]"));
static GO_FAIL_PKG: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^FAIL\s+\S"));
static UNITTEST: LazyLock<Regex> =
    LazyLock::new(|| re(r"Ran (\d+) tests? in ([\d.]+)s\s+(OK|FAILED)(?: \((.*?)\))?"));
static UNITTEST_FAILED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(?:FAIL|ERROR): (\S+)"));
static COUNTS: LazyLock<Regex> = LazyLock::new(|| re(r"(\d+) (\w+)"));
static KEY_COUNTS: LazyLock<Regex> = LazyLock::new(|| re(r"(\w+)=(\d+)"));

/// The summary of one test run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TestRun {
    /// `pytest`, `cargo`, `jest`, ...
    pub framework: String,
    /// Tests passed.
    pub passed: u64,
    /// Tests failed.
    pub failed: u64,
    /// Tests skipped or ignored.
    pub skipped: u64,
    /// Errors outside tests.
    pub errors: u64,
    /// Seconds the runner reported.
    pub duration: Option<f64>,
    /// Names of failing tests.
    pub failing: Vec<String>,
    /// A summary line was found.
    pub parsed: bool,
}

impl TestRun {
    /// A summary was found and nothing failed.
    pub fn ok(&self) -> bool {
        self.parsed && self.failed == 0 && self.errors == 0
    }
}

/// The command ended in an error: an error result, a non-zero exit, an interruption.
pub fn errored(result: &ToolResult) -> bool {
    result.is_error || result.interrupted || result.exit_code.is_some_and(|c| c != 0)
}

/// The id of the background task this result launched ("Command running in background",
/// or a command moved there after a timeout): the command has not ended, so the result
/// says nothing about the tests yet.
pub fn launched(result: &ToolResult) -> Option<String> {
    let id = result.data.get("backgroundTaskId")?;
    let id = id.as_str().map_or_else(|| id.to_string(), str::to_string);
    (!id.is_empty() && id != "null").then_some(id)
}

/// How a background command ended, once its notification says so: `Some(true)` when it
/// completed with exit 0 (or no exit code given), `Some(false)` when it failed, was
/// killed or stopped; `None` for news that is no end (a monitor's event).
pub fn background_ok(end: &BackgroundEvent) -> Option<bool> {
    let status = end.status.as_deref()?;
    Some(status == "completed" && matches!(end.exit_code, None | Some(0)))
}

/// The word for a run nobody knows the result of.
pub const UNKNOWN: &str = "result not known";

/// What a finished test command showed.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The counts read from the output.
    pub run: TestRun,
    /// It passed: the command did not end in an error, and its summary, when one was
    /// found, shows nothing failed. With no summary the exit status is all there is,
    /// and when it cannot speak for the runner ([`status_speaks`]) nobody knows: `None`.
    /// A run that stopped half-way (a test binary that aborted after another one printed
    /// "ok. 5 passed") has not passed, whatever the counts of the part that ran say.
    pub ok: Option<bool>,
    /// The command ended in an error.
    pub errored: bool,
}

impl Outcome {
    /// The turn's word for it: "5 passed", "3 failed", or "failed" / "ran" when no count
    /// says it (no summary, or an error the counts do not show), or "result not known".
    pub fn label(&self) -> String {
        let bad = self.run.failed + self.run.errors;
        match (self.run.parsed, self.ok) {
            (_, None) => UNKNOWN.to_string(),
            (true, Some(true)) => format!("{} passed", self.run.passed),
            (true, Some(false)) if bad > 0 => format!("{bad} failed"),
            (false, Some(true)) => "ran".to_string(),
            _ => "failed".to_string(),
        }
    }
}

/// The outcome of a test command of `framework`, from its result. `speaks`: the
/// command's exit status is the runner's ([`status_speaks`]); it is asked only when the
/// command did not end in an error and no summary was read.
pub fn outcome(framework: &str, result: &ToolResult, speaks: bool) -> Outcome {
    let run = parse_output(framework, &result.content);
    let errored = errored(result);
    let none_ran = run.passed + run.failed + run.errors == 0;
    let ok = match (errored, run.parsed) {
        (true, _) => Some(false),
        _ if did_not_build(framework, &result.content, run.parsed) => Some(false),
        // every test filtered out or skipped: nothing says the tests pass
        (false, true) if none_ran => None,
        (false, true) => Some(run.ok()),
        (false, false) => speaks.then_some(true),
    };
    Outcome { run, ok, errored }
}

/// The output says the build broke before a test ran, whatever the command's status
/// says (`cargo test; echo done` ends 0): cargo's own last word on it, also after
/// another crate's tests passed, or a compiler error's code when no summary was read.
fn did_not_build(framework: &str, output: &str, parsed: bool) -> bool {
    if !matches!(framework, "cargo" | "make") {
        return false;
    }
    let output = &*ANSI.replace_all(output, "");
    output.contains("error: could not compile") || (!parsed && output.contains("error[E"))
}

/// The command's exit status is its runners': each runner is the last command of its
/// pipeline (`cargo test | tail -5` exits as `tail` does), unless the command starts
/// with `set -o pipefail` (`set -euo pipefail`), and nothing after that pipeline can
/// give the status in its place: only `&&` joins what follows (`cargo test && echo ok`
/// ends 0 only when the tests passed; after `;`, a line's end or `||` the next command's
/// status is the line's, unless the command starts with `set -e`), it is not sent to the
/// background with `&`, and it is not negated or a condition (`!`, `if`, `while`). A
/// shell's `-c` string is read the same way.
pub fn status_speaks(command: &str) -> bool {
    speaks_at(command, 0)
}

fn speaks_at(command: &str, depth: usize) -> bool {
    let simples = split(&without_heredocs(command));
    let pipefail = simples.first().is_some_and(|s| {
        let o = |w: &[String]| w[0].starts_with('-') && w[0].ends_with('o') && w[1] == "pipefail";
        s.cmd() == "set" && s.args().windows(2).any(o)
    });
    let errexit = simples.first().is_some_and(|s| {
        let short = |a: &String| a.starts_with('-') && !a.starts_with("--") && a[1..].contains('e');
        let long = |w: &[String]| w[0].ends_with('o') && w[1] == "errexit";
        s.cmd() == "set" && (s.args().iter().any(short) || s.args().windows(2).any(long))
    });
    // from each command on, nothing takes the status away: only `&&`, pipes and (with
    // `set -e`) line ends join the commands, and none is sent to the background
    let mut clear = vec![true; simples.len()];
    for at in (0..simples.len()).rev() {
        let last = at + 1 == simples.len();
        clear[at] = match simples[at].followed.as_deref() {
            Some("&") => false,
            _ if last => true,
            Some("&&" | "|" | "|&") => clear[at + 1],
            Some(";") if errexit => clear[at + 1],
            _ => false,
        };
    }
    // where each command's pipeline ends, read once from the line's end
    let mut ends: Vec<usize> = (0..simples.len()).collect();
    for at in (0..simples.len().saturating_sub(1)).rev() {
        let fed = simples[at + 1].piped_from.as_ref();
        if fed.is_some_and(|from| from.words == simples[at].words) {
            ends[at] = ends[at + 1];
        }
    }
    simples.iter().enumerate().all(|(at, simple)| {
        // a run inside `$( … )`: an assignment alone ends as its last substitution
        // does (`OUT=$(cargo test)`); a command's own status says nothing of it
        let captured =
            |run: &String| depth < DEPTH && programs_at(run, depth + 1, &TESTS).is_some();
        if let Some(run) = simple.runs.iter().rfind(|run| captured(run)) {
            let last = simple.runs.last() == Some(run);
            if !simple.words.is_empty() || !last || !speaks_at(run, depth + 1) {
                return false;
            }
        } else if runner(&simple.words, depth).is_none() {
            return true;
        }
        // a line given to a shell, to `eval` or to another machine is read the same way
        let words = &simple.words;
        let inner = (0..words.len()).find_map(|i| {
            let program = words[i].rsplit('/').next().unwrap_or(&words[i]);
            run_line(program, &words[i + 1..]).filter(|_| i == 0 || program != "ssh")
        });
        if inner.is_some_and(|line| depth >= DEPTH || !speaks_at(&line, depth + 1)) {
            return false;
        }
        // `if cargo test`, `! cargo test`, `then cargo test`: the status is the shell's
        if simple.keywords.iter().any(|k| k != "{") {
            return false;
        }
        let end = ends[at];
        let piped = matches!(simples[end].followed.as_deref(), Some("|" | "|&"));
        (end == at || pipefail) && !piped && clear[end]
    })
}

/// The command line a shell is given with `-c` (`sh -c 'make test'`, `bash -lc "…"`).
fn shell_line(args: &[String]) -> Option<&String> {
    let at = args
        .iter()
        .position(|a| a.starts_with('-') && !a.starts_with("--") && a.ends_with('c'))?;
    args.get(at + 1)
}

/// The command line a program is given to run: a shell's `-c` string, `eval`'s words,
/// the words after `ssh`'s host (the other machine's shell reads them as one line).
fn run_line(program: &str, args: &[String]) -> Option<String> {
    let line = match program {
        "eval" => args.join(" "),
        "ssh" => {
            let mut host = 0;
            while args.get(host).is_some_and(|w| w.starts_with('-')) {
                host += 1 + usize::from(SSH_VALUES.contains(&args[host].as_str()));
            }
            args.get(host + 1..)?.join(" ")
        }
        p if SHELLS.contains(&p) => shell_line(args)?.clone(),
        _ => return None,
    };
    (!line.is_empty()).then_some(line)
}

/// Flags that make a runner run no test: it only builds, lists or explains.
pub(crate) const NO_RUN: [&str; 10] = [
    "--no-run",
    "--help",
    "-h",
    "--version",
    "--collect-only",
    "--co",
    "--list",
    "--listTests",
    "--list-tests",
    "--dry-run",
];
/// Shells whose `-c` argument is a command line.
const SHELLS: [&str; 5] = ["sh", "bash", "zsh", "dash", "ksh"];
/// How deep a launcher inside a launcher is followed (`uv run npx …`).
const DEPTH: usize = 4;

/// The test framework a command runs, if any. The command is cut into its simple
/// commands (at `;`, `&&`, `|`, a line's end, inside `$( … )`), and each one's program
/// decides: a runner's name in an argument, in a quoted string or after `#` is no run
/// (`grep "cargo test" Makefile`, `pip install pytest`, `echo "run go test"`), and a
/// runner told only to build, list or explain (`--no-run`, `--list`, `--help`) runs no
/// test either.
pub fn detect(command: &str) -> Option<&'static str> {
    programs(command, &TESTS)
}

/// How a word names what a simple command runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Named {
    /// The command's program, or the one a launcher launches (`uv run pytest`).
    Program,
    /// A Python module run with `python -m`.
    Module,
    /// A package manager's script or subcommand: the name is the manager (`pnpm`), the
    /// arguments start at the script (`run lint`, `test`).
    Script,
}

/// What is looked for in a command: `name` says what a program, a module or a package
/// script with its arguments is (`None`: nothing looked for), and `join` puts together
/// what two commands of a shell's `-c` line are.
pub(crate) struct Kind<T> {
    /// What the name, with its arguments, runs.
    pub name: fn(Named, &str, &[String]) -> Option<T>,
    /// What two commands of one line run together.
    pub join: fn(T, T) -> T,
}

/// Test runners: the framework's name; of several commands, the first one's.
const TESTS: Kind<&'static str> = Kind {
    name: test_runner,
    join: |first, _| first,
};

/// What the command's simple commands run, each named by its program behind its
/// launchers (`uv run`, `npx`, `pnpm exec`, `python -m`, `sh -c`), as test runs are
/// found: a name in an argument or a quoted string is no run.
pub(crate) fn programs<T>(command: &str, kind: &Kind<T>) -> Option<T> {
    programs_at(command, 0, kind)
}

fn programs_at<T>(command: &str, depth: usize, kind: &Kind<T>) -> Option<T> {
    // what a word substitutes runs too (`OUT=$(cargo test)`, backticks), before the
    // command it is a word of
    let of = |simple: &Simple| {
        let runs = simple.runs.iter().filter(|_| depth < DEPTH);
        let captured = runs.filter_map(|run| programs_at(run, depth + 1, kind));
        let own = behind(&simple.words, depth, kind);
        captured.chain(own).reduce(kind.join)
    };
    split(&without_heredocs(command))
        .iter()
        .filter_map(of)
        .reduce(kind.join)
}

/// The start of a here-document on `line` and its end word; not a here-string (`<<<`)
/// nor a shift inside `$(( … ))`.
fn heredoc(line: &str) -> Option<String> {
    HEREDOC.captures_iter(line).find_map(|m| {
        let at = m.get(0)?.start();
        let before = &line[..at];
        let arithmetic = before
            .rfind("((")
            .is_some_and(|open| !before[open..].contains("))"));
        (!before.ends_with('<') && !arithmetic).then(|| m[1].to_string())
    })
}

/// The command without the bodies of its here-documents: text written to a file or
/// read by a program is not run. A here-document read by a shell (`bash <<EOF`) stays.
fn without_heredocs(command: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut until: Option<String> = None;
    for line in command.lines() {
        if let Some(end) = &until {
            if line.trim() == end {
                until = None;
            }
            continue;
        }
        out.push(line);
        let first = line.split_whitespace().next().unwrap_or("");
        if SHELLS.contains(&first) {
            continue;
        }
        until = heredoc(line);
    }
    out.join("\n")
}

/// The words that are no option.
pub(crate) fn plain(args: &[String]) -> impl Iterator<Item = &str> {
    args.iter()
        .map(String::as_str)
        .filter(|a| !a.starts_with('-'))
}

/// What a launcher (`uv run`, `npx`, `pnpm exec`) launches: the words from its first
/// word that is no option; when that is nothing looked for and an option came just
/// before it, it may be the option's value (`uv run --with x pytest`), so the word after
/// it is tried too.
fn launched_by<T>(args: &[String], depth: usize, kind: &Kind<T>) -> Option<T> {
    let at = args.iter().position(|a| !a.starts_with('-'))?;
    behind(&args[at..], depth + 1, kind).or_else(|| {
        let after = args.get(at + 1..).filter(|_| at > 0)?;
        behind(after, depth + 1, kind)
    })
}

/// What a program that runs its arguments runs (`caffeinate -i cargo test`,
/// `mise exec -- pytest`): the words after `--` when it is written, else as
/// [`launched_by`] reads them.
fn wrapped<T>(args: &[String], depth: usize, kind: &Kind<T>) -> Option<T> {
    match args.iter().position(|a| a == "--") {
        Some(at) => behind(&args[at + 1..], depth + 1, kind),
        None => launched_by(args, depth, kind),
    }
}

/// `docker run` and `docker exec` options that take a value: the word after one is
/// neither the container nor its command.
const DOCKER_VALUES: [&str; 20] = [
    "-e",
    "--env",
    "--env-file",
    "-v",
    "--volume",
    "--mount",
    "-w",
    "--workdir",
    "-u",
    "--user",
    "-p",
    "--publish",
    "--name",
    "--network",
    "--entrypoint",
    "--platform",
    "-m",
    "--memory",
    "-l",
    "--label",
];

/// What a container is told to run: the words after `exec` or `run`, their options and
/// the container's or the image's name (`docker compose exec -T app pytest`).
fn contained<T>(args: &[String], depth: usize, kind: &Kind<T>) -> Option<T> {
    let verb = args.iter().position(|a| a == "exec" || a == "run")?;
    let mut at = verb + 1;
    while args.get(at).is_some_and(|w| w.starts_with('-')) {
        at += 1 + usize::from(DOCKER_VALUES.contains(&args[at].as_str()));
    }
    behind(args.get(at + 1..)?, depth + 1, kind)
}

/// The framework one simple command runs: its program is a runner, or a launcher whose
/// command is one.
fn runner(words: &[String], depth: usize) -> Option<&'static str> {
    behind(words, depth, &TESTS)
}

/// What one simple command runs: its program, or what its launcher launches.
fn behind<T>(words: &[String], depth: usize, kind: &Kind<T>) -> Option<T> {
    let (program, args) = words.split_first()?;
    if depth > DEPTH {
        return None;
    }
    let program = program.rsplit('/').next().unwrap_or(program);
    match program {
        "npm" | "pnpm" | "yarn" | "bun" => package_script(program, args, depth, kind),
        "uv" | "poetry" | "pipenv" | "hatch" | "pdm" | "bundle" => {
            let launches = args
                .iter()
                .position(|a| !a.starts_with('-'))
                .filter(|&at| matches!(args[at].as_str(), "run" | "exec"));
            match launches {
                Some(at) => launched_by(&args[at + 1..], depth, kind),
                // a subcommand of its own (`uv build`)
                None => (kind.name)(Named::Program, program, args),
            }
        }
        "npx" | "bunx" | "pnpx" => launched_by(args, depth, kind),
        p if p.starts_with("python") => {
            // `-m` is python's own only before the script (`python run.py -m pytest`)
            let at = args.iter().position(|a| a == "-m")?;
            if args[..at].iter().any(|a| a.ends_with(".py")) {
                return None;
            }
            (kind.name)(Named::Module, args.get(at + 1)?, &args[at + 2..])
        }
        // programs that run their arguments as a command
        "caffeinate" | "arch" | "time" | "stdbuf" | "script" | "watch" | "nice" | "nohup" => {
            wrapped(args, depth, kind)
        }
        "mise" | "direnv" => {
            let at = args.iter().position(|a| !a.starts_with('-'))?;
            let rest = match args[at].as_str() {
                "exec" | "x" => &args[at + 1..],
                _ => return None,
            };
            // `direnv exec <folder> <command>`
            let named = rest.iter().any(|a| a == "--");
            let skip = usize::from(program == "direnv" && !named);
            wrapped(rest.get(skip..)?, depth, kind)
        }
        "nix" | "nix-shell" => {
            let at = args
                .iter()
                .position(|a| matches!(a.as_str(), "-c" | "--command" | "--run"))?;
            match program {
                "nix" => behind(&args[at + 1..], depth + 1, kind),
                _ => programs_at(args.get(at + 1)?, depth + 1, kind),
            }
        }
        "docker" | "podman" | "docker-compose" => contained(args, depth, kind),
        // `sh -c 'make test'`, `bash -lc "…"`, `eval …`, `ssh host …`: a command line
        p if SHELLS.contains(&p) || p == "eval" || p == "ssh" => {
            programs_at(&run_line(p, args)?, depth + 1, kind)
        }
        _ => (kind.name)(Named::Program, program, args),
    }
}

/// The framework a name runs: a runner's program (`pytest`, `cargo test`), a module
/// (`python -m unittest`), or a package manager's test script (`npm test`).
fn test_runner(named: Named, name: &str, args: &[String]) -> Option<&'static str> {
    let found = match named {
        Named::Script => return test_script(name, args),
        Named::Module => match name {
            "pytest" => "pytest",
            "tox" => "tox",
            "nox" => "nox",
            "unittest" => return Some("unittest"),
            _ => return None,
        },
        Named::Program => match name {
            "pytest" | "py.test" => "pytest",
            "jest" => "jest",
            "vitest" if plain(args).next() != Some("list") => "vitest",
            "cargo" => {
                let mut sub = plain(args).filter(|a| !a.starts_with('+'));
                match sub.next() {
                    Some("test" | "t") => "cargo",
                    Some("nextest") if sub.next() == Some("run") => "cargo",
                    _ => return None,
                }
            }
            "go" if plain(args).next() == Some("test") => "go",
            // a target named for the tests (`make test`, `make -C app test-unit`); `-n`
            // only prints what it would run
            "make" | "gmake" | "just" => {
                let dry = args.iter().any(|a| a == "-n" || a == "--just-print");
                if dry || !plain(args).any(test_target) {
                    return None;
                }
                "make"
            }
            "mocha" => "mocha",
            "rspec" => "rspec",
            "phpunit" => "phpunit",
            "ctest" => "ctest",
            "tox" => "tox",
            "nox" => "nox",
            "dotnet" if plain(args).next() == Some("test") => "dotnet",
            "deno" if plain(args).next() == Some("test") => "deno",
            "swift" if plain(args).next() == Some("test") => "swift",
            "playwright" if plain(args).next() == Some("test") => "playwright",
            // a phase or task among others (`mvn clean test`, `./gradlew :app:test`),
            // unless the tests are skipped (`-DskipTests`, `-x test`)
            "mvn" | "mvnw" if plain(args).any(|a| a == "test" || a == "verify") => {
                let skips = |a: &String| {
                    let flag = a.split('=').next().unwrap_or(a);
                    matches!(flag, "-DskipTests" | "-Dmaven.test.skip") && !a.ends_with("=false")
                };
                if args.iter().any(skips) {
                    return None;
                }
                "maven"
            }
            "gradle" | "gradlew" => {
                let task = |a: &str| matches!(a.rsplit(':').next(), Some("test" | "check"));
                let left_out =
                    |w: &[String]| matches!(w[0].as_str(), "-x" | "--exclude-task") && task(&w[1]);
                let out = args.windows(2).filter(|w| left_out(w)).count();
                if plain(args).filter(|a| task(a)).count() <= out {
                    return None;
                }
                "gradle"
            }
            _ => return None,
        },
    };
    (!args.iter().any(|a| NO_RUN.contains(&a.as_str()))).then_some(found)
}

/// A make or just target named for the tests: `test`, `tests`, or a name with one of
/// them as a part (`test-unit`, `core_tests`, `test:e2e`).
fn test_target(target: &str) -> bool {
    !target.contains('=')
        && target
            .split(['-', '_', ':', '.'])
            .any(|part| part == "test" || part == "tests")
}

/// `npm test`, `pnpm run test:unit`, `yarn test:e2e`: the package manager's test script
/// (`args` start at the script or subcommand).
fn test_script(manager: &str, args: &[String]) -> Option<&'static str> {
    let is_test = |script: &str| script == "test" || script.starts_with("test:");
    let found = match args.first()?.as_str() {
        "test" | "t" => true,
        "run" | "run-script" => plain(&args[1..]).next().is_some_and(is_test),
        script => is_test(script) && manager != "npm",
    };
    found.then_some("npm")
}

/// What a package manager runs: a script or subcommand of its own (`npm test`,
/// `pnpm run lint`), or a program it launches (`pnpm exec vitest run`, `yarn jest`).
fn package_script<T>(program: &str, args: &[String], depth: usize, kind: &Kind<T>) -> Option<T> {
    let at = args.iter().position(|a| !a.starts_with('-'))?;
    let found = (kind.name)(Named::Script, program, &args[at..]).or_else(|| {
        match args[at].as_str() {
            "exec" | "dlx" | "x" => launched_by(&args[at + 1..], depth, kind),
            // a script's name is no program
            "test" | "t" | "run" | "run-script" => None,
            // pnpm, yarn and bun run a package's program by its name (`pnpm vitest run`)
            _ if program != "npm" => behind(&args[at..], depth + 1, kind),
            _ => None,
        }
    });
    // an option's value before the script (`pnpm -C app test`)
    found.or_else(|| {
        let after = args.get(at + 1..).filter(|_| at > 0)?;
        package_script(program, after, depth + 1, kind)
    })
}

/// "3 failed, 5 passed" → [("failed", 3), ("passed", 5)].
fn counts(text: &str) -> Vec<(String, u64)> {
    let pairs = COUNTS.captures_iter(text);
    pairs
        .map(|c| (c[2].to_string(), c[1].parse().unwrap_or(0)))
        .collect()
}

fn get(counts: &[(String, u64)], key: &str) -> u64 {
    counts
        .iter()
        .rev()
        .find(|(k, _)| k == key)
        .map_or(0, |(_, n)| *n)
}

/// Unique captures of group 1, in order.
fn names(pattern: &Regex, text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in pattern.captures_iter(text) {
        let name = c[1].to_string();
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// The run's numbers, read from the output of `framework`.
pub fn parse_output(framework: &str, output: &str) -> TestRun {
    let mut run = TestRun {
        framework: framework.to_string(),
        ..TestRun::default()
    };
    let output = &*ANSI.replace_all(output, "");
    let parsed = match framework {
        "unittest" => unittest(&mut run, output) || pytest(&mut run, output),
        "pytest" => pytest(&mut run, output),
        "npm" => pytest(&mut run, output) || jest(&mut run, output) || vitest(&mut run, output),
        "jest" => jest(&mut run, output),
        "vitest" => vitest(&mut run, output),
        "cargo" => cargo(&mut run, output),
        "go" => go(&mut run, output),
        // what make, tox and nox run is not known from the command: the summaries of
        // the runners read above are tried
        "make" => {
            cargo(&mut run, output)
                || pytest(&mut run, output)
                || unittest(&mut run, output)
                || jest(&mut run, output)
                || vitest(&mut run, output)
        }
        "tox" | "nox" => pytest(&mut run, output) || unittest(&mut run, output),
        // no summary is read for the other runners: they are listed by their exit
        // status, with no counts
        _ => false,
    };
    run.parsed = parsed;
    run
}

fn unittest(run: &mut TestRun, output: &str) -> bool {
    let Some(m) = UNITTEST.captures(output) else {
        return false;
    };
    let total: u64 = m[1].parse().unwrap_or(0);
    let detail = m.get(4).map_or("", |d| d.as_str());
    let pairs: Vec<(String, u64)> = KEY_COUNTS
        .captures_iter(detail)
        .map(|c| (c[1].to_string(), c[2].parse().unwrap_or(0)))
        .collect();
    run.failed = get(&pairs, "failures");
    run.errors = get(&pairs, "errors");
    run.passed = total.saturating_sub(run.failed + run.errors);
    run.duration = m[2].parse().ok();
    run.failing = names(&UNITTEST_FAILED, output);
    true
}

/// The last summary line of pytest in `output`. Only a line with " in " can be one, and
/// that is asked first: the pattern alone over a whole output has no fast way through a
/// text without one, and every `make test` is read for it (it doubled the time a 220 MB
/// log takes to replay; `make bench`).
fn pytest_summary(output: &str) -> Option<regex::Captures<'_>> {
    let mut lines = output.rsplit('\n').filter(|line| line.contains(" in "));
    lines.find_map(|line| PYTEST_SUMMARY.captures(line))
}

fn pytest(run: &mut TestRun, output: &str) -> bool {
    let Some(m) = pytest_summary(output) else {
        return false;
    };
    let c = counts(&m[1]);
    run.passed = get(&c, "passed");
    run.failed = get(&c, "failed");
    run.skipped = get(&c, "skipped");
    run.errors = get(&c, "errors") + get(&c, "error");
    run.duration = m[2].parse().ok();
    run.failing = names(&PYTEST_FAILED, output);
    true
}

/// Suites (jest) or files (vitest) that failed while no test did: they failed to load
/// or to run, so their tests are in no count. They are the run's errors. When tests
/// failed too, the failed suites are theirs and add nothing.
fn not_loaded(line: &Regex, output: &str, failed_tests: u64) -> u64 {
    if failed_tests > 0 {
        return 0;
    }
    line.captures(output)
        .map_or(0, |m| get(&counts(&m[1]), "failed"))
}

fn jest(run: &mut TestRun, output: &str) -> bool {
    let Some(m) = JEST.captures(output) else {
        return false;
    };
    let c = counts(&m[1]);
    (run.passed, run.failed, run.skipped) =
        (get(&c, "passed"), get(&c, "failed"), get(&c, "skipped"));
    run.errors = not_loaded(&JEST_SUITES, output, run.failed);
    run.failing = names(&JEST_FAILED, output);
    true
}

fn vitest(run: &mut TestRun, output: &str) -> bool {
    let Some(m) = VITEST.captures(output) else {
        return false;
    };
    let c = counts(&m[1]);
    (run.passed, run.failed, run.skipped) =
        (get(&c, "passed"), get(&c, "failed"), get(&c, "skipped"));
    run.errors = not_loaded(&VITEST_FILES, output, run.failed);
    run.failing = names(&VITEST_FAILED, output).into_iter().take(20).collect();
    true
}

fn cargo(run: &mut TestRun, output: &str) -> bool {
    let mut found = false;
    for m in CARGO.captures_iter(output) {
        found = true;
        run.passed += m[2].parse::<u64>().unwrap_or(0);
        run.failed += m[3].parse::<u64>().unwrap_or(0);
        run.skipped += m.get(4).map_or(0, |n| n.as_str().parse().unwrap_or(0));
        if let Some(secs) = m.get(5).and_then(|d| d.as_str().parse::<f64>().ok()) {
            let total = run.duration.unwrap_or(0.0) + secs;
            run.duration = Some((total * 1000.0).round() / 1000.0);
        }
    }
    if found {
        run.failing = names(&CARGO_FAIL, output);
    }
    found
}

/// Go's counts are tests, never packages: `--- FAIL` and, with `-v`, `--- PASS` and
/// `--- SKIP` lines of top-level tests. A package that failed with no test named (it did
/// not build, it panicked) is an error. Without `-v` a run where nothing failed names no
/// test, so there are no counts and no summary: the exit status says how it went.
fn go(run: &mut TestRun, output: &str) -> bool {
    run.failing = names(&GO_FAIL, output);
    run.failed = run.failing.len() as u64;
    run.passed = GO_PASS.find_iter(output).count() as u64;
    run.skipped = GO_SKIP.find_iter(output).count() as u64;
    if run.failed == 0 {
        run.errors = GO_FAIL_PKG.find_iter(output).count() as u64;
    }
    run.failed + run.passed + run.errors > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pytest_summary_read_by_line_is_the_one_the_pattern_finds() {
        for output in [
            "",
            "xxxx\n",
            "in in in\n 5 in 3\n",
            "== 5 passed in 1.20s ==\n",
            "5 passed in 1.20s",
            "===\n\n  3 failed, 2 passed in 0.5s\n",
            "=== 1 passed in 0.1s ===\n=== 2 failed, 1 error in 4s ===\nmake: *** [test] Error 1\n",
            "=== 4 passed in 0.1s ===\r\nwritten in 3 files\r\n",
            "collected 5 items in 3 files\n7 passed, 1 skipped in 61.00s (0:01:01)\n",
            "E   5 passed in 1.0s\n",
        ] {
            let of = |m: regex::Captures| (m[1].to_string(), m[2].to_string());
            let whole = PYTEST_SUMMARY.captures_iter(output).last().map(of);
            assert_eq!(pytest_summary(output).map(of), whole, "{output:?}");
        }
    }

    #[test]
    fn detects_runners() {
        assert_eq!(detect("uv run pytest -q tests/"), Some("pytest"));
        assert_eq!(detect("python3 -m pytest"), Some("pytest"));
        assert_eq!(detect("npx jest --ci"), Some("jest"));
        assert_eq!(detect("cargo test --release"), Some("cargo"));
        assert_eq!(detect("go test ./..."), Some("go"));
        assert_eq!(detect("npm test"), Some("npm"));
        assert_eq!(detect("ls -la"), None);
        assert_eq!(detect("pytest.ini"), None);
        assert_eq!(detect("cat pytest-cov.txt"), None);
    }

    #[test]
    fn the_program_of_each_simple_command_decides() {
        let runs = [
            ("cd app && pnpm exec vitest run src/a.test.ts", "vitest"),
            ("cargo test -p core 2>&1 | tail -20", "cargo"),
            ("CI=1 timeout 600 cargo +nightly test --workspace", "cargo"),
            ("cargo nextest run", "cargo"),
            ("pnpm -C app test", "npm"),
            ("npm run test:unit -- --watch=false", "npm"),
            ("yarn jest --ci", "jest"),
            ("uv run --with pytest-xdist pytest -n 4", "pytest"),
            ("./node_modules/.bin/jest", "jest"),
            ("sh -c 'go test ./...'", "go"),
            ("bash -lc \"cargo test\"", "cargo"),
            ("git status\ncargo test", "cargo"),
            ("if cargo test; then echo ok; fi", "cargo"),
            ("bash <<'EOF'\ncargo test\nEOF", "cargo"),
            ("mvn -DskipTests=false verify", "maven"),
            // the second review of 2026-12-23, 4: a run that is captured, or started
            // through a program that runs its arguments
            ("OUT=$(cargo test 2>&1); echo \"$OUT\" | tail -20", "cargo"),
            ("out=`pytest -q`; echo \"$out\"", "pytest"),
            ("echo \"$(cargo test)\"", "cargo"),
            ("docker compose exec app pytest", "pytest"),
            (
                "docker compose -f ci.yml exec -T -e CI=1 app pytest -q",
                "pytest",
            ),
            ("docker run --rm img cargo test", "cargo"),
            ("docker exec app sh -c 'cargo test'", "cargo"),
            ("ssh ci 'cargo test'", "cargo"),
            ("ssh -p 2222 me@ci cd app '&&' cargo test", "cargo"),
            ("eval cargo test", "cargo"),
            ("eval \"cargo test\"", "cargo"),
            ("caffeinate -i cargo test", "cargo"),
            ("arch -arm64 cargo test", "cargo"),
            ("/usr/bin/time -v cargo test", "cargo"),
            ("stdbuf -oL cargo test", "cargo"),
            ("script -q /dev/null cargo test", "cargo"),
            ("nix develop -c cargo test", "cargo"),
            ("nix-shell --run 'cargo test'", "cargo"),
            ("mise exec -- pytest", "pytest"),
            ("mise exec python@3.12 -- pytest", "pytest"),
            ("direnv exec . pytest", "pytest"),
            ("watch -n1 cargo test", "cargo"),
            // a here-string and a shift are no here-document: the next lines are read
            ("grep x <<< foo\ncargo test", "cargo"),
            ("echo $((1 << n))\npytest -q", "pytest"),
            ("./gradlew test -x lint", "gradle"),
        ];
        for (command, framework) in runs {
            assert_eq!(detect(command), Some(framework), "{command}");
        }
        let none = [
            // told to skip the tests
            "mvn -DskipTests verify",
            // what a container, another machine or a substitution runs is read as a
            // command, word by word: a name among its arguments is no run
            "docker exec app pip install pytest",
            "docker run --rm img echo pytest",
            "docker run --name pytest img ls",
            "docker compose up pytest",
            "ssh ci echo cargo test",
            "ssh pytest ls",
            "echo '$(cargo test)'",
            "echo \"$(grep pytest setup.cfg)\"",
            "caffeinate -i sleep 10",
            "nix develop",
            "mvn install -Dmaven.test.skip=true",
            "./gradlew build -x test",
            "ls # then cargo test",
            "cat > ci.sh <<'EOF'\ncargo test\nEOF",
            "git commit -m \"$(cat <<'EOF'\nrun\ncargo test\nEOF\n)\"",
            "pytest --collect-only -q",
            "cargo test -- --list",
            "go test -h",
            "npm install --save-dev jest",
            "pnpm add -D vitest",
            "uv pip install pytest",
            "npm run build",
            "cargo build --tests",
            "vitest list",
            "python script.py -m pytest",
        ];
        for command in none {
            assert_eq!(detect(command), None, "{command}");
        }
    }

    #[test]
    fn the_exit_status_speaks_for_a_runner_that_ends_its_pipeline() {
        let speaks = [
            "cargo test",
            "cd app && pnpm test",
            "cargo test 2>&1",
            "cargo test > log.txt 2>&1",
            "timeout 600 cargo test && echo done",
            "cat names | xargs cargo test",
            "set -o pipefail; cargo test | tail -5",
            "set -eo pipefail && cargo test 2>&1 | tee log",
            "bash -c 'set -o pipefail; cargo test | tail'",
            "sh -c 'go test ./...'",
            "ls | wc -l; cargo test",
            "cargo build && cargo test && echo ok | cat",
            "cargo test;",
            "(cd app && cargo test)",
            // a captured run's status is the assignment's; a wrapper's is its command's
            "OUT=$(cargo test 2>&1)",
            "docker compose exec app pytest",
            "ssh ci 'cd app && cargo test'",
            "caffeinate -i cargo test",
            // with `set -e` the line ends at the first command that fails
            "set -e; cargo test; echo done",
            "set -euo pipefail\ncargo test | tee log\necho done",
        ];
        for command in speaks {
            assert!(status_speaks(command), "{command}");
        }
        let hidden = [
            "cargo test 2>&1 | tail -5",
            "cargo test |& tail -5",
            "cargo test | tee log | grep -c ok",
            "(cargo test) | tail -5",
            "sh -c 'go test ./... | tail'",
            "cargo test || true",
            "cargo test; true",
            "cargo test\ntrue",
            "cargo test || :",
            "cargo test | tail -5 || true",
            "set -o pipefail; cargo test | tail -5 || true",
            "set -e; cargo test | tail -5",
            "cargo test | tail -5 && pnpm test",
            // the second review of 2026-12-23, 1: whatever follows the runner after `;`,
            // a line's end or `||` gives the status; so does `&`, `!` and `if`
            "cargo test 2>&1; echo \"exit=$?\"",
            "cargo test; echo done",
            "cargo test\ngit status",
            "cargo test || echo failed",
            "cargo test || exit 0",
            "cargo test > /tmp/t.log 2>&1; tail -20 /tmp/t.log",
            "cargo test &",
            "cargo test > /tmp/t.log 2>&1 &",
            "(cargo test; true)",
            "(cargo test) || true",
            "cargo test; exit 0",
            "if ! cargo test; then echo failed; fi",
            "! cargo test",
            "if cargo test; then echo ok; fi",
            "cargo test | tee log; echo ok",
            "cargo test && echo ok; echo done",
            "cargo test && echo ok || echo no",
            "cargo test && sleep 1 &",
            "set -e; cargo test || true",
            "set -e; if [ -d app ]; then cargo test; fi",
            "bash -c 'cargo test; true'",
            // a captured run printed by another command; a line run elsewhere that hides it
            "OUT=$(cargo test 2>&1); echo \"$OUT\" | tail -20",
            "echo \"$(cargo test)\"",
            "OUT=$(cargo test | tail -5)",
            "ssh ci 'cargo test | tail -5'",
            "docker exec app sh -c 'pytest; true'",
            "eval 'cargo test || true'",
        ];
        for command in hidden {
            assert!(!status_speaks(command), "{command}");
        }
    }

    #[test]
    fn parses_pytest() {
        let out = "FAILED tests/test_a.py::test_x - AssertionError\nFAILED tests/test_b.py::test_y\n==== 2 failed, 150 passed, 1 skipped in 51.21s ====";
        let r = parse_output("pytest", out);
        assert_eq!(
            (r.passed, r.failed, r.skipped, r.duration),
            (150, 2, 1, Some(51.21))
        );
        assert_eq!(
            r.failing,
            ["tests/test_a.py::test_x", "tests/test_b.py::test_y"]
        );
        assert!(!r.ok());
        assert!(parse_output("pytest", "5 passed in 0.5s").ok());
    }

    #[test]
    fn parses_others() {
        let r = parse_output(
            "jest",
            "  ✕ renders (12 ms)\nTests:       1 failed, 5 passed, 6 total\n",
        );
        assert_eq!(
            (r.passed, r.failed, r.failing.clone()),
            (5, 1, vec!["renders".to_string()])
        );
        let r = parse_output(
            "cargo",
            "---- tests::bad stdout ----\ntest result: FAILED. 9 passed; 1 failed; 2 ignored; finished in 0.31s\ntest result: ok. 3 passed; 0 failed; 0 ignored; finished in 0.02s",
        );
        assert_eq!((r.passed, r.failed, r.skipped), (12, 1, 2));
        assert_eq!(
            (r.failing.clone(), r.duration),
            (vec!["tests::bad".to_string()], Some(0.33))
        );
        let r = parse_output(
            "go",
            "--- FAIL: TestThing (0.00s)\nFAIL\nFAIL\tpkg/x\t0.5s\nok  \tpkg/y\t0.1s",
        );
        // tests, not packages: the one `ok` package is no passed test
        assert_eq!(
            (r.passed, r.failed, r.errors, r.failing),
            (0, 1, 0, vec!["TestThing".to_string()])
        );
        let r = parse_output(
            "go",
            "=== RUN   TestA\n--- PASS: TestA (0.00s)\n=== RUN   TestB\n    --- PASS: TestB/sub (0.00s)\n--- PASS: TestB (0.00s)\n--- SKIP: TestC (0.00s)\nPASS\nok  \tpkg/y\t0.1s",
        );
        assert_eq!((r.passed, r.failed, r.skipped, r.ok()), (2, 0, 1, true));
        // a package that did not build names no test: an error
        let r = parse_output("go", "FAIL\tpkg/x [build failed]\nok  \tpkg/y\t0.1s");
        assert_eq!((r.passed, r.failed, r.errors, r.ok()), (0, 0, 1, false));
        // nothing failed and no test is named: no counts, no summary
        assert!(!parse_output("go", "ok  \tpkg/y\t0.1s\nok  \tpkg/z\t0.2s").parsed);
        let r = parse_output(
            "unittest",
            "Ran 7 tests in 0.012s\n\nFAILED (failures=1, errors=1)",
        );
        assert_eq!((r.passed, r.failed, r.errors), (5, 1, 1));
        assert!(!parse_output("pytest", "no summary here").parsed);
    }
}
