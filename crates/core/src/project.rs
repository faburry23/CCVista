//! The session's project folder, read for the files pane (owner's decision of
//! 2026-11-28): its file list and one file's text for the preview. Read only, inside the
//! project folder only, size-capped. Port of the reference's `files.py`
//! (`project_files`, `read_preview`).

use std::path::{Path, PathBuf};

/// Files listed at most.
pub const MAX_FILES: usize = 20_000;
/// Bytes of a file shown at most.
pub const MAX_PREVIEW: usize = 512 * 1024;
/// Folders a walk skips (the list git would ignore in most projects).
pub const SKIP_DIRS: [&str; 12] = [
    ".git",
    ".venv",
    "venv",
    "node_modules",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    "dist",
    "build",
    ".idea",
    "target",
];

/// Absolute paths of the project's files, with `/` ([`crate::paths::slash`]), and whether the list was cut at
/// [`MAX_FILES`]: git's view (tracked and untracked, not ignored) in a repository,
/// else a walk that skips [`SKIP_DIRS`] and hidden folders.
pub fn files(root: &Path) -> (Vec<String>, bool) {
    if let Some(names) = git_files(root) {
        let cut = names.len() > MAX_FILES;
        let paths = names.into_iter().take(MAX_FILES);
        return (
            paths
                .map(|n| crate::paths::slash(&root.join(n).to_string_lossy()))
                .collect(),
            cut,
        );
    }
    let mut found = Vec::new();
    let cut = walk(root, &mut found);
    (found, cut)
}

fn git_files(root: &Path) -> Option<Vec<String>> {
    let args = [
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "-z",
    ];
    let out = crate::state::git::command(root, &args)?.output().ok()?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .collect()
    })
}

/// Depth-first, sorted; true when it stopped at [`MAX_FILES`].
fn walk(dir: &Path, found: &mut Vec<String>) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            if name.starts_with('.') || SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            if walk(&e.path(), found) {
                return true;
            }
        } else if kind.is_file() {
            if found.len() >= MAX_FILES {
                return true;
            }
            found.push(crate::paths::slash(&e.path().to_string_lossy()));
        }
    }
    false
}

/// A file's text for the preview, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// The text (lossy UTF-8), at most [`MAX_PREVIEW`] bytes; None when not shown.
    pub content: Option<String>,
    /// Why there is no text, or that it was cut ("" when neither).
    pub note: String,
}

/// `path` as a file inside `root`, after following links; None outside it.
fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let real = path.canonicalize().ok()?;
    real.starts_with(&root).then_some(real)
}

/// The preview of `path`: only a file inside `root` (links that lead out are refused),
/// never more than [`MAX_PREVIEW`] bytes, nothing for a binary file.
///
/// Nothing under a folder in `never` either, nor a file named there (Claude Code's own
/// and ccboard's own: a session started in the home folder has both inside its project
/// folder, with the credentials file and the server's token; issue 39), and no hidden file
/// of `home` nor anything in a hidden folder of it, wherever the project folder is
/// ([`home_hidden`]).
pub fn preview(root: &Path, path: &Path, never: &[PathBuf], home: Option<&Path>) -> Preview {
    let none = |note: &str| Preview {
        content: None,
        note: note.into(),
    };
    if !path.exists() {
        return none("file no longer exists");
    }
    let Some(real) = inside(root, path) else {
        return none("outside the project folder: not read");
    };
    let own = |dir: &PathBuf| dir.canonicalize().is_ok_and(|d| real.starts_with(d));
    if never.iter().any(own) {
        return none("Claude Code's or ccboard's own folder: not read");
    }
    if home.is_some_and(|h| home_hidden(&real, h)) {
        return none("a hidden file or folder of your home folder: not read");
    }
    // only a regular file is opened: opening a named pipe waits for a writer, for ever,
    // and the hub with it (issue 38)
    if !real.is_file() {
        return none("cannot read it");
    }
    let Ok(file) = std::fs::File::open(&real) else {
        return none("cannot read it");
    };
    let mut data = Vec::new();
    use std::io::Read;
    if file
        .take(MAX_PREVIEW as u64 + 1)
        .read_to_end(&mut data)
        .is_err()
    {
        return none("cannot read it");
    }
    if data[..data.len().min(8192)].contains(&0) {
        return none("binary file");
    }
    let cut = data.len() > MAX_PREVIEW;
    data.truncate(MAX_PREVIEW);
    Preview {
        content: Some(String::from_utf8_lossy(&data).into_owned()),
        note: if cut {
            "showing the first 512 KB".into()
        } else {
            String::new()
        },
    }
}

/// What [`preview`] never reads, as the hub passes it: Claude Code's own folder,
/// ccboard's own, and Claude Code's own file in the home folder (`~/.claude.json`: it
/// stands beside the folder and can hold MCP servers' keys; issue 39).
pub fn never_previewed(claude: &Path, app: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut never = vec![claude.to_path_buf(), app.to_path_buf()];
    never.extend(home.map(|h| h.join(".claude.json")));
    never
}

/// True when `real` (a file inside the project folder, links resolved) is a hidden file
/// of the home folder or lies in one of its hidden folders: `~/.ssh`, `~/.aws`,
/// `~/.config`, `~/.gnupg`, `~/.kube`, `~/.docker` hold keys and tokens, so do `~/.netrc`,
/// `~/.git-credentials`, `~/.npmrc`, `~/.pgpass`, `~/.zsh_history` (issue 39, the owner's
/// choices of 2026-12-22). Wherever the project folder is: the home folder, one above it
/// (`/Users`, `/`), or the hidden folder itself or one inside it (a session started in
/// `~/.ssh` or `~/.config/gh`; the review of 2026-12-23). A project's own hidden files and
/// folders, further down in a folder of home that is not hidden, are read.
fn home_hidden(real: &Path, home: &Path) -> bool {
    let Ok(home) = home.canonicalize() else {
        return false;
    };
    let Ok(rest) = real.strip_prefix(&home) else {
        return false;
    };
    let first = rest.components().next();
    first.is_some_and(|c| c.as_os_str().to_string_lossy().starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ccboard-project-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::create_dir_all(d.join("node_modules/x")).unwrap();
        std::fs::create_dir_all(d.join(".hidden")).unwrap();
        std::fs::write(d.join("src/a.py"), "print(1)\n").unwrap();
        std::fs::write(d.join("README.md"), "# hi\n").unwrap();
        std::fs::write(d.join("node_modules/x/i.js"), "").unwrap();
        std::fs::write(d.join(".hidden/k"), "").unwrap();
        std::fs::write(d.join("img.bin"), [0u8, 1, 2]).unwrap();
        d
    }

    #[cfg(unix)]
    #[test]
    fn listing_the_files_runs_no_program_the_repository_names() {
        // review STA-14: `ls-files --others` runs the repository's `core.fsmonitor` too
        use std::os::unix::fs::PermissionsExt;
        let d = scratch("fsmonitor");
        let git = |args: &[&str]| {
            let ok = std::process::Command::new("git")
                .arg("-C")
                .arg(&d)
                .args(args)
                .status();
            assert!(ok.unwrap().success(), "git {args:?}");
        };
        let marker = d.with_extension("ran");
        let script = d.with_extension("sh");
        std::fs::write(
            &script,
            format!("#!/bin/sh\ntouch '{}'\n", marker.display()),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        git(&["init", "-q"]);
        git(&["config", "core.fsmonitor", script.to_str().unwrap()]);
        let listed = git_files(&d).unwrap();
        let ran = marker.exists();
        for f in [&marker, &script] {
            let _ = std::fs::remove_file(f);
        }
        let _ = std::fs::remove_dir_all(&d);
        assert!(listed.contains(&"README.md".to_string()));
        assert!(!ran, "git ran the repository's fsmonitor");
    }

    #[test]
    fn a_folder_without_git_is_walked_without_the_noise() {
        let d = scratch("walk");
        let (paths, cut) = files(&d);
        let rel: Vec<String> = paths
            .iter()
            .map(|p| {
                let root = crate::paths::slash(&d.to_string_lossy());
                p.strip_prefix(&*root).unwrap().to_string()
            })
            .collect();
        assert_eq!(rel, ["/README.md", "/img.bin", "/src/a.py"]);
        assert!(!cut);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_home_folders_hidden_folders_are_never_previewed() {
        // issue 39, the owner's choice of 2026-12-22: a session started in the home
        // folder has `~/.ssh`, `~/.aws` and the like inside its project folder, and
        // `~/.netrc`, `~/.npmrc`, `~/.zsh_history` beside them (the second choice of
        // that day: a hidden file of the home folder is not read either)
        let d = scratch("home");
        for (dir, file) in [
            (".ssh", "config"),
            (".aws", "credentials"),
            ("code/.github", "ci.yml"),
        ] {
            std::fs::create_dir_all(d.join(dir).join("deep")).unwrap();
            std::fs::write(d.join(dir).join(file), "text").unwrap();
            std::fs::write(d.join(dir).join("deep/x.txt"), "text").unwrap();
        }
        std::fs::write(d.join(".netrc"), "text").unwrap();
        std::fs::write(d.join("code/.env"), "text").unwrap();
        let read =
            |root: &Path, path: &str, home: &Path| preview(root, &d.join(path), &[], Some(home));
        // the session's folder is the home folder: its hidden files and folders are not
        // read
        for path in [
            ".ssh/config",
            ".aws/credentials",
            ".ssh/deep/x.txt",
            "src/../.ssh/config",
            ".netrc",
            "src/../.netrc",
        ] {
            let p = read(&d, path, &d);
            assert_eq!(
                (p.content, p.note.as_str()),
                (
                    None,
                    "a hidden file or folder of your home folder: not read"
                ),
                "{path}"
            );
        }
        // a hidden file or folder further down, and the rest: read
        for path in ["code/.env", "code/.github/ci.yml", "src/a.py"] {
            assert!(read(&d, path, &d).content.is_some(), "{path}");
        }
        // a project that is not the home folder keeps its own hidden files and folders
        // readable
        let project = d.join("code");
        assert!(read(&project, "code/.github/ci.yml", &d).content.is_some());
        assert!(read(&project, "code/.env", &d).content.is_some());
        assert!(read(&d, ".ssh/config", &project).content.is_some());
        assert!(read(&d, ".netrc", &project).content.is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_project_folder_above_the_home_folder_hides_its_hidden_folders_too() {
        // issue 39 (the review of 2026-12-22, 2a): a session started in `/Users` or `/`
        // has the home folder inside its project folder, and `~/.ssh/…` was read
        let d = scratch("above");
        let home = d.join("home");
        for dir in ["home/.ssh/deep", "other/.ssh", "home/code/.github"] {
            std::fs::create_dir_all(d.join(dir)).unwrap();
        }
        for file in [
            "home/.ssh/config",
            "home/.ssh/deep/x.txt",
            "other/.ssh/config",
            "home/code/.github/ci.yml",
            "home/.profile",
        ] {
            std::fs::write(d.join(file), "text").unwrap();
        }
        let read = |path: &str| preview(&d, &d.join(path), &[], Some(&home));
        for path in ["home/.ssh/config", "home/.ssh/deep/x.txt", "home/.profile"] {
            let p = read(path);
            assert_eq!(
                (p.content, p.note.as_str()),
                (
                    None,
                    "a hidden file or folder of your home folder: not read"
                ),
                "{path}"
            );
        }
        // outside the home folder, further down in it, and the project folder's own
        // hidden folder: read
        for path in [
            "other/.ssh/config",
            "home/code/.github/ci.yml",
            ".hidden/k",
            "src/a.py",
        ] {
            assert!(read(path).content.is_some(), "{path}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A made-up home folder with `files` in it, each holding "made-up secret".
    fn home_with(name: &str, files: &[&str]) -> (PathBuf, PathBuf) {
        let d = scratch(name);
        let home = d.join("home");
        for f in files {
            let path = home.join(f);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "made-up secret").unwrap();
        }
        (d, home)
    }

    const HIDDEN: &str = "a hidden file or folder of your home folder: not read";

    #[test]
    fn a_project_in_a_hidden_folder_of_home_is_listed_and_never_previewed() {
        // the review of 2026-12-23: a session started in `~/.ssh` or `~/.config` (to edit
        // a dotfile) has the keys inside its project folder, and they were read
        let (d, home) = home_with(
            "inhidden",
            &[
                ".config/gh/hosts.yml",
                ".ssh/id_made_up",
                ".aws/credentials",
                ".gnupg/deep/key",
                "code/app/.env",
                "code/app/.github/ci.yml",
                "code/app/.gitignore",
                "code/app/main.rs",
            ],
        );
        let never = never_previewed(&home.join(".claude"), &home.join("data"), Some(&home));
        let read = |root: &str, file: &str| {
            preview(&home.join(root), &home.join(file), &never, Some(&home))
        };
        for (root, file) in [
            (".config", ".config/gh/hosts.yml"),
            // the project folder lies deeper in the hidden folder
            (".config/gh", ".config/gh/hosts.yml"),
            (".ssh", ".ssh/id_made_up"),
            (".aws", ".aws/credentials"),
            (".gnupg", ".gnupg/deep/key"),
            (".gnupg/deep", ".gnupg/deep/key"),
            // with `..` in the root and in the path
            ("code/../.ssh", "code/../.ssh/id_made_up"),
            (".ssh", ".ssh/../.ssh/id_made_up"),
        ] {
            let p = read(root, file);
            assert_eq!(
                (p.content, p.note.as_str()),
                (None, HIDDEN),
                "{root}: {file}"
            );
        }
        // the project folder is a link to the hidden folder, or has a link into it
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(home.join(".ssh"), home.join("keys")).unwrap();
            std::os::unix::fs::symlink(home.join(".aws"), home.join("code/app/aws")).unwrap();
            let p = read("keys", "keys/id_made_up");
            assert_eq!((p.content, p.note.as_str()), (None, HIDDEN));
            // (out of the project folder: the older refusal answers first)
            assert_eq!(read("code/app", "code/app/aws/credentials").content, None);
        }
        // the names are listed, as the home folder's hidden files are in a session
        // started there: only the text is withheld
        let (paths, _) = files(&home.join(".ssh"));
        assert!(
            paths.iter().any(|p| p.ends_with("/id_made_up")),
            "{paths:?}"
        );
        // an ordinary project under home keeps its own hidden files and folders
        for file in [".env", ".github/ci.yml", ".gitignore", "main.rs"] {
            let p = read("code/app", &format!("code/app/{file}"));
            assert_eq!(p.content.as_deref(), Some("made-up secret"), "{file}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn claude_codes_own_file_in_the_home_folder_is_never_previewed() {
        // issue 39 (the review of 2026-12-22, 2c): `~/.claude.json` stands beside Claude
        // Code's folder and can hold MCP servers' keys; as a hidden file of the home
        // folder it was read
        let d = scratch("claudejson");
        std::fs::create_dir_all(d.join(".claude")).unwrap();
        std::fs::create_dir_all(d.join("appdata")).unwrap();
        std::fs::write(d.join(".claude.json"), "secret").unwrap();
        std::fs::write(d.join(".profile"), "text").unwrap();
        let never = never_previewed(&d.join(".claude"), &d.join("appdata"), Some(&d));
        let root = d.parent().unwrap();
        for root in [d.as_path(), root] {
            let p = preview(root, &d.join(".claude.json"), &never, Some(&d));
            assert_eq!(
                (p.content, p.note.as_str()),
                (None, "Claude Code's or ccboard's own folder: not read"),
                "{root:?}"
            );
        }
        // the home folder's other hidden files are not read either (the owner's second
        // choice of 2026-12-22), with their own note
        let p = preview(&d, &d.join(".profile"), &never, Some(&d));
        assert_eq!(
            (p.content, p.note.as_str()),
            (
                None,
                "a hidden file or folder of your home folder: not read"
            )
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn claude_codes_and_ccboards_own_folders_are_never_previewed() {
        // issue 39: with a session started in the home folder, a `file_read` frame got
        // `~/.claude/.credentials.json` back (SECURITY.md: never read), and ccboard's own
        // server.json with its token
        let d = scratch("own");
        for (dir, file) in [(".claude", ".credentials.json"), ("appdata", "server.json")] {
            std::fs::create_dir_all(d.join(dir).join("deep")).unwrap();
            std::fs::write(d.join(dir).join(file), "secret").unwrap();
            std::fs::write(d.join(dir).join("deep/x.txt"), "secret").unwrap();
        }
        let never = [d.join(".claude"), d.join("appdata"), d.join("not-there")];
        for path in [
            ".claude/.credentials.json",
            ".claude/deep/x.txt",
            "appdata/server.json",
            "src/../appdata/deep/x.txt",
        ] {
            let p = preview(&d, &d.join(path), &never, None);
            assert_eq!(
                (p.content, p.note.as_str()),
                (None, "Claude Code's or ccboard's own folder: not read"),
                "{path}"
            );
        }
        // the rest of the folder is read as before
        assert_eq!(
            preview(&d, &d.join("src/a.py"), &never, None)
                .content
                .as_deref(),
            Some("print(1)\n")
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn a_named_pipe_is_not_opened() {
        // issue 38: opening a pipe waits for a writer, for ever, and the hub with it
        let d = scratch("fifo");
        let pipe = d.join("pipe");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success(), "mkfifo");
        let (tx, rx) = std::sync::mpsc::channel();
        let (root, path) = (d.clone(), pipe.clone());
        std::thread::spawn(move || {
            let _ = tx.send(preview(&root, &path, &[], None));
        });
        let got = rx.recv_timeout(std::time::Duration::from_secs(5));
        if got.is_err() {
            // let the reader stuck in `open` go: a writer opens the pipe and closes it
            drop(std::fs::OpenOptions::new().write(true).open(&pipe));
        }
        let _ = std::fs::remove_dir_all(&d);
        let p = got.expect("the preview waited on a named pipe");
        assert_eq!((p.content, p.note.as_str()), (None, "cannot read it"));
    }

    #[test]
    fn previews_stay_inside_the_project_and_skip_binaries() {
        let d = scratch("read");
        assert_eq!(
            preview(&d, &d.join("src/a.py"), &[], None)
                .content
                .as_deref(),
            Some("print(1)\n")
        );
        assert_eq!(
            preview(&d, &d.join("img.bin"), &[], None).note,
            "binary file"
        );
        assert_eq!(
            preview(&d, &d.join("gone.txt"), &[], None).note,
            "file no longer exists"
        );
        let outside = std::env::temp_dir().join(format!("ccboard-outside-{}", std::process::id()));
        std::fs::write(&outside, "secret").unwrap();
        assert_eq!(preview(&d, &outside, &[], None).content, None);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, d.join("link")).unwrap();
            let p = preview(&d, &d.join("link"), &[], None);
            assert_eq!(
                (p.content, p.note.as_str()),
                (None, "outside the project folder: not read")
            );
        }
        assert_eq!(
            preview(&d, &d.join("src/../../etc"), &[], None).content,
            None,
            "no way out with .."
        );
        let _ = std::fs::remove_file(&outside);
        let _ = std::fs::remove_dir_all(&d);
    }
}
