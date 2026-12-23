//! Where things are: Claude Code's folder and this app's folder (PLAN section 11).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Claude Code's folder: `$CLAUDE_CONFIG_DIR`, or `~/.claude`.
pub fn claude_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    home_dir().unwrap_or_default().join(".claude")
}

/// The user's home folder, when the system knows one.
pub fn home_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf())
}

/// This app's data folder: `$CCBOARD_DIR`, or the platform's data directory
/// (macOS: `~/Library/Application Support/ccboard`), or the temp folder without a home.
pub fn app_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CCBOARD_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    let dirs = directories::ProjectDirs::from("", "", "ccboard");
    app_dir_or_fallback(dirs.map(|d| d.data_dir().to_path_buf()))
}

/// The platform's data folder for the app, or, without one (no home folder), a folder
/// named for the user in the system's temp folder: never Claude Code's folder, which
/// ccboard does not write (review FOL-10).
fn app_dir_or_fallback(platform: Option<PathBuf>) -> PathBuf {
    platform.unwrap_or_else(|| {
        let dir = app_fallback();
        let why = not_this_users(&dir, None);
        usable_fallback(dir, why)
    })
}

/// The data folder without a home folder: `ccboard-<user>` in the system's temp folder.
fn app_fallback() -> PathBuf {
    let user = ["USER", "LOGNAME", "USERNAME"]
        .iter()
        .find_map(|name| std::env::var(name).ok());
    std::env::temp_dir().join(fallback_name(user.as_deref()))
}

/// The fallback folder, or, when it is somebody else's (`why`), a place where nothing
/// can be made: most writers into the data folder do not look at [`make_app_dir`]'s
/// answer, so the folder itself must not be one another user reads. Said once on stderr.
fn usable_fallback(dir: PathBuf, why: Option<String>) -> PathBuf {
    let Some(why) = why else {
        return dir;
    };
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        eprintln!(
            "ccboard: {} {why}: it is not used as the data folder, and nothing is saved (set CCBOARD_DIR or HOME)",
            dir.display()
        );
    });
    // below a file: no folder can be made there
    PathBuf::from("/dev/null/ccboard")
}

/// Why `dir`, the data folder's fallback in a temp folder other users can write in
/// (Linux's /tmp), is not this user's to use: it is there already and is a link, or
/// belongs to another user (who made the name first, and would read all that is written
/// there; the second security review of 2026-12-23). `None` when it is not there yet or
/// is this user's own. `me`: this user's id (`None`: found out here). Unix only.
#[cfg(unix)]
fn not_this_users(dir: &Path, me: Option<u32>) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let Ok(meta) = std::fs::symlink_metadata(dir) else {
        return None;
    };
    if meta.file_type().is_symlink() {
        return Some("is a link".into());
    }
    match me.or_else(|| this_user(dir.parent()?)) {
        Some(me) if meta.uid() == me => None,
        Some(_) => Some("belongs to another user".into()),
        None => Some("may belong to another user (this user's id could not be read)".into()),
    }
}

#[cfg(not(unix))]
fn not_this_users(_: &Path, _: Option<u32>) -> Option<String> {
    None
}

/// This user's id: the owner of a file made here, in `dir` (the standard library has no
/// call for it, and the core takes no dependency for one).
#[cfg(unix)]
fn this_user(dir: &Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let probe = dir.join(format!(".ccboard-owner-{}-{n}", std::process::id()));
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .ok()?;
    let uid = made.metadata().ok().map(|m| m.uid());
    let _ = std::fs::remove_file(&probe);
    uid
}

/// The data folder's name in the temp folder: `ccboard-<user>`, so two users of a
/// machine whose temp folder is shared (Linux's /tmp) do not meet in one folder; plain
/// `ccboard` when the environment names no user. The name does not stop another user
/// from making that folder first: one that is a link or another user's is not used
/// ([`not_this_users`]).
fn fallback_name(user: Option<&str>) -> String {
    let user: String = user
        .unwrap_or_default()
        .chars()
        .map(|c| match c {
            c if c.is_alphanumeric() || matches!(c, '-' | '.') => c,
            _ => '_',
        })
        .collect();
    if user.is_empty() {
        "ccboard".into()
    } else {
        format!("ccboard-{user}")
    }
}

/// Make the app's data folder when it is not there: for its user only (0700 on Unix;
/// elsewhere the rights of the folder above), the folders above it as any folder. One
/// already there is left as it is, its mode too: the user may have made it. Everything
/// that may be the first to write in the data folder calls this before it makes a file or
/// a folder there (security review, 2026-12-23: the folder was made 0755).
pub fn make_app_dir(app: &Path) -> std::io::Result<()> {
    // the fallback in the temp folder, asked for by its own path (`CCBOARD_DIR`)
    if app == app_fallback()
        && let Some(why) = not_this_users(app, None)
    {
        let text = format!("{} {why}: not used as the data folder", app.display());
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            text,
        ));
    }
    if app.is_dir() {
        return Ok(());
    }
    if let Some(above) = app.parent() {
        std::fs::create_dir_all(above)?;
    }
    // the mode is set on Unix only, so elsewhere nothing changes the builder
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut make = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        make.mode(0o700);
    }
    match make.create(app) {
        // another process made it in between
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && app.is_dir() => Ok(()),
        other => other,
    }
}

/// The two folders the core reads and writes, so tests can point them anywhere.
#[derive(Debug, Clone)]
pub struct Dirs {
    /// Claude Code's folder (read only, except `ccboard init`).
    pub claude: PathBuf,
    /// This app's folder.
    pub app: PathBuf,
}

impl Dirs {
    /// The real folders, from the environment.
    pub fn from_env() -> Self {
        Self {
            claude: claude_dir(),
            app: app_dir(),
        }
    }
}

/// A path as the core keeps, compares and sends it: parts joined by `/` (PLAN 7.3). On
/// Windows, which takes both separators, `\` becomes `/` and the `\\?\` prefix that
/// `canonicalize` adds goes (`\\?\UNC\host\share` is `//host/share`), so a path from a
/// log, from git and from the file system are the same text. Elsewhere `\` can be part of
/// a name and the text is kept as it is.
pub fn slash(path: &str) -> String {
    if !cfg!(windows) {
        return path.to_string();
    }
    let plain = match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_string(),
    };
    plain.replace('\\', "/")
}

/// `canonicalize`, without the `\\?\` that Windows puts in front (`\\?\UNC\host\share`
/// is `\\host\share`): Claude Code names a project and its log folder from `C:\...`, and a
/// canonical folder must still match them (PLAN 7.3). Elsewhere the same as
/// `canonicalize`.
pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let real = std::fs::canonicalize(path)?;
    if !cfg!(windows) {
        return Ok(real);
    }
    let text = real.to_string_lossy();
    Ok(match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => PathBuf::from(format!(r"\\{share}")),
        None => PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text)),
    })
}

/// The debug log's single file before note 20 (one file per run since, under
/// `debug-logs/`): still gathered by `ccboard debug send` when it is there.
pub const DEBUG_LOG: &str = "debug.log";
/// The flag file that turns the debug log on at the next start without the environment
/// variable (the app's Help → Debug log, 9.13): its presence is the setting. A file, not
/// a database row: the log starts before the database opens, and the command shares it.
pub const DEBUG_FLAG: &str = "debug-log.on";

/// Whether the debug log is wanted: `CCBOARD_DEBUG=1` in the environment, or the flag
/// file in the app folder.
pub fn debug_wanted(app: &Path) -> bool {
    std::env::var_os("CCBOARD_DEBUG").is_some_and(|v| v == "1") || app.join(DEBUG_FLAG).exists()
}

/// This run's debug log file, once [`debug_log`] opened one.
static CURRENT_LOG: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// This run's debug log file, when the log is on (Help → Open debug log).
pub fn current_debug_log() -> Option<&'static Path> {
    CURRENT_LOG.get().map(PathBuf::as_path)
}

/// When the debug log is wanted (`debug_wanted`), send this process's `tracing` messages
/// to its file under `<app>/debug-logs/` (the app and `serve`: one file per run; a short
/// command: `commands.log`; owner's note 20). Otherwise nothing is installed and nothing
/// is written. True when the log is on. Call it once, first thing in a binary, with the
/// build's git commit; call [`crate::diag::close_run`] when it quits cleanly. Old runs go
/// by the retention (Settings → Keep debug logs) at the start.
pub fn debug_log(app: &Path, commit: &str) -> bool {
    if !debug_wanted(app) {
        return false;
    }
    // the subcommand only: what follows can be what was searched for (issue 29)
    let command = std::env::args().nth(1).unwrap_or_default();
    let path = crate::diag::log_path(app, &command, now_secs());
    let _ = make_app_dir(app);
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(app));
    let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    else {
        return false;
    };
    let subscriber = tracing_subscriber::fmt()
        .with_writer(std::sync::Mutex::new(file))
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .finish();
    if tracing::subscriber::set_global_default(subscriber).is_err() {
        return false;
    }
    let _ = CURRENT_LOG.set(path.clone());
    crate::diag::prune_logs(app, &path);
    tracing::info!(
        version = crate::VERSION,
        commit,
        pid = std::process::id(),
        command,
        "debug log started"
    );
    // the header (owner's note 20): the machine, and the runs that never quit
    let m = crate::diag::machine();
    let get = |k: &str| {
        m.iter()
            .find(|(n, _)| *n == k)
            .map_or("", |(_, v)| v.as_str())
    };
    tracing::info!(
        os = get("os"),
        arch = get("arch"),
        cpu = get("cpu"),
        cores = get("cores"),
        memory_gb = get("memory_gb"),
        "machine"
    );
    for run in crate::diag::open_run(app, commit, &command) {
        tracing::warn!(
            pid = run.pid,
            started = run.started,
            version = run.version,
            commit = run.commit,
            command = run.command,
            // the time of its log's last line: a kill leaves no line of its own (issue 14)
            last_seen = run.last_seen.as_deref().unwrap_or("unknown"),
            "an earlier run ended without quitting (a crash, a kill, or the Mac shut down)"
        );
    }
    crate::diag::log_panics();
    true
}

/// A session's id that names a file inside the folder it is joined to (the archive, the
/// hook's `sessions`). No colon: on Windows `C:x` joined to a folder is a file on drive C
/// (issue 37). No dot first: `.` joined to the archive is the archive folder itself, which
/// a delete then emptied (issue 39). No blank or dot last: Windows drops them from a
/// name's end, so `abc ` joined to a folder is the file of `abc`.
pub fn safe_id(session: &str) -> bool {
    !session.is_empty()
        && !session.starts_with('.')
        && !session.contains(['/', '\\', ':'])
        && !session.contains("..")
        && !session.ends_with(|c: char| c == '.' || c.is_whitespace())
}

/// Now, in seconds since 1970 (wall clock; used only to order sessions, never for
/// durations).
pub fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// A file time in seconds since 1970, 0 when unknown.
pub fn secs(time: std::io::Result<SystemTime>) -> f64 {
    time.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

/// A file's modification time in seconds, 0 when it cannot be read.
pub fn mtime(path: &std::path::Path) -> f64 {
    std::fs::metadata(path).map_or(0.0, |m| secs(m.modified()))
}

/// A file's creation and modification times in seconds, from one `stat` (review FOL-17:
/// two per log, every second): creation is the modification time where the system has
/// none; (0, 0) when the file cannot be read.
pub fn times(path: &std::path::Path) -> (f64, f64) {
    match std::fs::metadata(path) {
        Ok(m) => {
            let written = secs(m.modified());
            let born = m.created().map_or(written, |t| secs(Ok(t)));
            (born, written)
        }
        Err(_) => (0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_home_the_app_folder_is_never_in_claude_codes() {
        // review FOL-10: with no platform data folder the app wrote its database, archive
        // and logs under Claude Code's folder ($CLAUDE_CONFIG_DIR/ccboard, or a relative
        // .claude/ccboard)
        let fallback = app_dir_or_fallback(None);
        assert!(
            !fallback.starts_with(claude_dir()),
            "{} is inside Claude Code's folder",
            fallback.display()
        );
        assert!(fallback.is_absolute(), "{}", fallback.display());
        let platform = PathBuf::from("/data/ccboard");
        assert_eq!(app_dir_or_fallback(Some(platform.clone())), platform);
    }

    #[test]
    fn the_fallback_folder_is_named_for_its_user() {
        // security review, 2026-12-23: `<temp>/ccboard` is one folder for every user of a
        // machine whose temp folder is shared (Linux's /tmp)
        assert_eq!(fallback_name(Some("ana")), "ccboard-ana");
        // a name is one path part, whatever the variable holds
        assert_eq!(fallback_name(Some("../a b/c")), "ccboard-.._a_b_c");
        assert_eq!(fallback_name(Some("")), "ccboard");
        assert_eq!(fallback_name(None), "ccboard");
    }

    #[cfg(unix)]
    #[test]
    fn a_fallback_folder_that_is_a_link_or_another_users_is_not_used() {
        // the second security review of 2026-12-23: in a temp folder all users write
        // in, another user makes `ccboard-<name>` first, or makes it a link to a folder
        // of theirs, and reads everything ccboard then writes there
        use std::os::unix::fs::MetadataExt;
        let tmp = std::env::temp_dir().join(format!("ccboard-fallback-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("theirs")).unwrap();
        std::fs::create_dir_all(tmp.join("mine")).unwrap();
        std::os::unix::fs::symlink(tmp.join("theirs"), tmp.join("linked")).unwrap();
        let me = this_user(&tmp).unwrap();
        assert_eq!(me, std::fs::metadata(&tmp).unwrap().uid());
        assert!(
            std::fs::read_dir(&tmp).unwrap().count() == 3,
            "the probe file is gone"
        );
        let got = [
            // not there yet, this user's own (asked with the id found here, and given)
            not_this_users(&tmp.join("new"), None),
            not_this_users(&tmp.join("mine"), None),
            not_this_users(&tmp.join("mine"), Some(me)),
            // a link, also to a folder of this user's; another user's folder
            not_this_users(&tmp.join("linked"), Some(me)),
            not_this_users(&tmp.join("mine"), Some(me + 1)),
        ];
        let said = |s: &str| Some(s.to_string());
        assert_eq!(
            got,
            [
                None,
                None,
                None,
                said("is a link"),
                said("belongs to another user")
            ]
        );
        // one that is not used gives a place where nothing can be made
        let mine = tmp.join("mine");
        assert_eq!(usable_fallback(mine.clone(), None), mine);
        let nowhere = usable_fallback(tmp.join("linked"), said("is a link"));
        assert!(!nowhere.starts_with(&tmp), "{}", nowhere.display());
        assert!(make_app_dir(&nowhere).is_err());
        assert!(std::fs::create_dir_all(nowhere.join("archive")).is_err());
        assert!(std::fs::write(nowhere.join("server.json"), "x").is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[cfg(unix)]
    #[test]
    fn the_data_folder_is_made_for_its_user_only_and_one_already_there_is_left() {
        // security review, 2026-12-23: the folder was made 0755, and what is in it
        // (server.json, the panes, the hook's pointer files) 0644
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        let dir = std::env::temp_dir().join(format!("ccboard-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // made by the helper, with the folders above it
        let app = dir.join("data/ccboard");
        make_app_dir(&app).unwrap();
        make_app_dir(&app).unwrap();
        // made by the first thing that opens the database
        let by_db = dir.join("by-db");
        drop(crate::store::db::open(&by_db.join("ccboard.sqlite")).unwrap());
        // made by an install of a pane, and by the debug log's marks
        let by_runs = dir.join("by-runs");
        crate::diag::open_run(&by_runs, "made-up", "serve");
        // one the user made is left as it is
        let theirs = dir.join("theirs");
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o755)).unwrap();
        make_app_dir(&theirs).unwrap();
        drop(crate::store::db::open(&theirs.join("ccboard.sqlite")).unwrap());
        let got = [mode(&app), mode(&by_db), mode(&by_runs), mode(&theirs)];
        let above = mode(&dir.join("data"));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got.map(|m| format!("{m:o}")), ["700", "700", "700", "755"]);
        assert_ne!(above, 0o700, "the folders above are made as any folder");
    }

    #[test]
    fn the_flag_file_turns_the_debug_log_on() {
        // 9.13: the app's Help → Debug log writes the flag; the next start reads it
        let dir = std::env::temp_dir().join(format!("ccboard-paths-{}", std::process::id()));
        // removed first: named by the pid only, a folder a failed run left would be met
        // again by a later process with the same pid (tests' review, 21)
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let from_env = std::env::var_os("CCBOARD_DEBUG").is_some_and(|v| v == "1");
        assert_eq!(
            super::debug_wanted(&dir),
            from_env,
            "no flag: the environment decides"
        );
        std::fs::write(dir.join(super::DEBUG_FLAG), b"on\n").unwrap();
        assert!(super::debug_wanted(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_files_two_times_come_from_one_read() {
        // review FOL-17: the locator read a log's birth and its mtime with two stats
        let dir = std::env::temp_dir().join(format!("ccboard-times-{}", std::process::id()));
        // removed first: named by the pid only, a folder a failed run left would be met
        // again by a later process with the same pid (tests' review, 21)
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("s.jsonl");
        std::fs::write(&file, b"{}\n").unwrap();
        let set = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_000);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(set)
            .unwrap();
        let (born, written) = times(&file);
        assert_eq!(written, 1_800_000_000.0);
        assert_eq!(written, mtime(&file));
        assert!(born > 0.0, "a birth (or the mtime where there is none)");
        assert_eq!(times(&dir.join("missing")), (0.0, 0.0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_path_is_kept_with_slashes() {
        let cases = [
            (r"C:\Users\dev\demo\a.txt", "C:/Users/dev/demo/a.txt"),
            (r"\\?\C:\Users\dev\demo", "C:/Users/dev/demo"),
            (r"\\?\UNC\host\share\a.txt", "//host/share/a.txt"),
            ("C:/Users/dev/demo/a.txt", "C:/Users/dev/demo/a.txt"),
            ("/Users/dev/demo/a.txt", "/Users/dev/demo/a.txt"),
        ];
        for (path, windows) in cases {
            let want = if cfg!(windows) { windows } else { path };
            assert_eq!(slash(path), want, "{path}");
        }
    }

    #[test]
    fn a_canonical_folder_has_no_verbatim_prefix() {
        let dir = std::env::temp_dir();
        let got = canonical(&dir).unwrap();
        assert!(
            !got.to_string_lossy().starts_with(r"\\?\"),
            "{}",
            got.display()
        );
        assert!(got.is_absolute());
        if !cfg!(windows) {
            assert_eq!(got, std::fs::canonicalize(&dir).unwrap());
        }
    }
}
