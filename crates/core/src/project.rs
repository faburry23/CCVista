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
/// and CCVista's own: a session started in the home folder has both inside its project
/// folder, with the credentials file and the server's token; issue 39), and no hidden file
/// of `home` nor anything in a hidden folder of it, nor in one of its application data
/// folders, wherever the project folder is (`home_hidden`, `home_app_data`).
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
    if never.iter().any(|dir| below(&real, dir).is_some()) {
        return none("Claude Code's or CCVista's own folder: not read");
    }
    if let Some(rest) = home.and_then(|h| below(&real, h)) {
        if home_hidden(&rest) {
            return none("a hidden file or folder of your home folder: not read");
        }
        if home_app_data(&rest) {
            return none("an application data folder of your home folder: not read");
        }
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
/// CCVista's own, and Claude Code's own file in the home folder (`~/.claude.json`: it
/// stands beside the folder and can hold MCP servers' keys; issue 39).
pub fn never_previewed(claude: &Path, app: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut never = vec![claude.to_path_buf(), app.to_path_buf()];
    never.extend(home.map(|h| h.join(".claude.json")));
    never
}

/// `real` (a file inside the project folder, links resolved) from `dir` on, when it is
/// `dir` or lies in it; None outside it. By the path as written and, on Unix, by what
/// the folders are: a folder above `real` that is the same one as `dir` (device and
/// inode) is `dir` under another name. On macOS every file of the data volume has a
/// second path that is no link and that `canonicalize` leaves as asked
/// (`/System/Volumes/Data/Users/x` is `/Users/x`): a session started in
/// `/System/Volumes/Data` or below it had `~/.ssh`, `~/.claude` and the application
/// data read by that path (the second reviews of 2026-12-23).
fn below(real: &Path, dir: &Path) -> Option<PathBuf> {
    let dir = dir.canonicalize().ok()?;
    if let Ok(rest) = real.strip_prefix(&dir) {
        return Some(rest.to_path_buf());
    }
    let above = real.ancestors().find(|a| same_place(a, &dir))?;
    real.strip_prefix(above).ok().map(Path::to_path_buf)
}

/// The two paths are one file or folder (the same device and inode).
#[cfg(unix)]
fn same_place(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

#[cfg(not(unix))]
fn same_place(_: &Path, _: &Path) -> bool {
    false
}

/// True when `rest` (a file's path from the home folder on, [`below`]) is a hidden
/// file of the home folder or lies in one of its hidden folders: `~/.ssh`, `~/.aws`,
/// `~/.config`, `~/.gnupg`, `~/.kube`, `~/.docker` hold keys and tokens, so do `~/.netrc`,
/// `~/.git-credentials`, `~/.npmrc`, `~/.pgpass`, `~/.zsh_history` (issue 39, the owner's
/// choices of 2026-12-22). Wherever the project folder is: the home folder, one above it
/// (`/Users`, `/`), or the hidden folder itself or one inside it (a session started in
/// `~/.ssh` or `~/.config/gh`; the review of 2026-12-23). A project's own hidden files and
/// folders, further down in a folder of home that is not hidden, are read.
fn home_hidden(rest: &Path) -> bool {
    let first = rest.components().next();
    first.is_some_and(|c| c.as_os_str().to_string_lossy().starts_with('.'))
}

/// The folders of `~/Library` (macOS) no file is previewed in: where applications keep
/// their keys, tokens and private data. The rest of `~/Library` is read: projects do live
/// there (`Developer`, `Mobile Documents` for iCloud Drive, `CloudStorage` for the other
/// drives).
const LIBRARY_DATA: [&str; 7] = [
    "Application Support",
    "Keychains",
    "Cookies",
    "Mail",
    "Messages",
    "Containers",
    "Group Containers",
];

/// True when `rest` (a file's path from the home folder on, [`below`]) lies in an
/// application data folder of the home folder: one of [`LIBRARY_DATA`] under `~/Library`
/// (macOS), or `~/AppData` (Windows) outside `AppData/Local/Temp`, the system's temp
/// folder there (the temp folder is read on the other systems too, and scratch projects
/// live in it). These are not hidden by a dot as Linux's `~/.config` and `~/.local/share`
/// are, and hold the same things: the desktop app's MCP servers' keys, other tools' keys,
/// the keychains, cookies, mail (the review of 2026-12-23). Wherever the project folder
/// is, as for [`home_hidden`]; on every system (the names mean nothing else in a home
/// folder); whole names, in any letter case (macOS and Windows take `~/library`).
fn home_app_data(rest: &Path) -> bool {
    let names: Vec<_> = rest
        .components()
        .take(3)
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let is = |i: usize, name: &str| names.get(i).is_some_and(|n| n.eq_ignore_ascii_case(name));
    if is(0, "AppData") {
        return !(is(1, "Local") && is(2, "Temp"));
    }
    is(0, "Library") && LIBRARY_DATA.iter().any(|d| is(1, d))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ccvista-project-{name}-{}", std::process::id()));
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

    #[cfg(unix)]
    #[test]
    fn a_file_never_previewed_is_not_read_under_another_name_of_it() {
        // the refusals go by what a file is, not only by how its path is written: a
        // second name of Claude Code's own file (a hard link, made-up) is that file
        let (d, home) = home_with("othername", &[".claude.json", "code/notes.txt"]);
        let home = home.canonicalize().unwrap();
        std::fs::hard_link(home.join(".claude.json"), home.join("code/linked.json")).unwrap();
        std::fs::write(home.join("code/copy.json"), "made-up secret").unwrap();
        let never = never_previewed(&home.join(".claude"), &home.join("data"), Some(&home));
        let read = |file: &str| preview(&home.join("code"), &home.join(file), &never, Some(&home));
        assert_eq!(read("code/linked.json").content, None);
        assert_eq!(
            read("code/linked.json").note,
            "Claude Code's or CCVista's own folder: not read"
        );
        // another file with the same text is another file
        assert!(read("code/copy.json").content.is_some());
        assert!(read("code/notes.txt").content.is_some());
        // the path function alone: by the path as written, and nothing outside
        assert_eq!(
            below(&home.join("code/notes.txt"), &home),
            Some(PathBuf::from("code/notes.txt"))
        );
        assert_eq!(
            below(&home.join("code/notes.txt"), &home.join("data")),
            None
        );
        assert_eq!(below(&d, &home), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn what_is_never_previewed_is_not_read_by_the_data_volumes_second_path() {
        // the second review of 2026-12-23: a session started in `/System/Volumes/Data`
        // or below it read `~/.ssh`, `~/.claude.json`, Claude Code's logs and the
        // application data by that path (made-up files in the temp folder)
        let files = [
            ".ssh/id_made_up",
            ".claude.json",
            ".claude/projects/x/s.jsonl",
            "Library/Application Support/made-up/keys.json",
        ];
        let (d, home) = home_with("secondpath", &files);
        let home = home.canonicalize().unwrap();
        std::fs::write(home.join("notes.txt"), "made-up text").unwrap();
        let never = never_previewed(&home.join(".claude"), &home.join("data"), Some(&home));
        let other = Path::new("/System/Volumes/Data").join(home.strip_prefix("/").unwrap());
        assert!(
            other.join(files[0]).exists(),
            "{} is there",
            other.display()
        );
        // the home folder itself may be given by either path
        for asked_home in [&home, &other] {
            for root in [other.as_path(), Path::new("/System/Volumes/Data")] {
                for f in files {
                    let p = preview(root, &other.join(f), &never, Some(asked_home));
                    assert_eq!(p.content, None, "{f} below {}", root.display());
                }
            }
        }
        // an ordinary file is read by that path as by the first
        let p = preview(&other, &other.join("notes.txt"), &never, Some(&home));
        assert_eq!(p.content.as_deref(), Some("made-up text"));
        let _ = std::fs::remove_dir_all(&d);
    }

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
    fn the_home_folders_application_data_is_never_previewed() {
        // the review of 2026-12-23: `~/.claude.json` is not read because it can hold MCP
        // servers' keys; on macOS the desktop app's are in a folder that is not hidden,
        // with other tools' keys, the keychains, cookies, mail and messages, and on
        // Windows nothing under AppData is hidden by a dot
        const DATA: &str = "an application data folder of your home folder: not read";
        let refused = [
            "Library/Application Support/Claude/claude_desktop_config.json",
            "Library/Application Support/io.datasette.llm/keys.json",
            "Library/Keychains/login.keychain-db",
            "Library/Cookies/Cookies.txt",
            "Library/Mail/V10/x.emlx",
            "Library/Messages/chat.txt",
            "Library/Containers/com.made-up.app/Data/x.txt",
            "Library/Group Containers/group.made-up/x.txt",
            "AppData/Roaming/Claude/claude_desktop_config.json",
            "AppData/Local/made-up/keys.json",
            "AppData/LocalLow/made-up/x.txt",
        ];
        let read_still = [
            // a project in a folder of `Library` that is not on the list
            "Library/Developer/app/main.rs",
            "Library/Mobile Documents/notes/a.txt",
            "Library/CloudStorage/Drive/code/a.txt",
            // the whole name counts, not its beginning
            "Library/Application Support Backup/a.txt",
            "Library/Mailboxes.txt",
            "AppData.txt",
            // the same names further down are a project's own
            "code/Library/Application Support/a.txt",
            "code/AppData/Roaming/a.txt",
            // the system's temp folder on Windows
            "AppData/Local/Temp/project/a.txt",
        ];
        let (d, home) = home_with("appdata", &[&refused[..], &read_still[..]].concat());
        let never = never_previewed(&home.join(".claude"), &home.join("data"), Some(&home));
        let read = |root: &Path, file: &str| preview(root, &home.join(file), &never, Some(&home));
        // the session's folder is the home folder, or one above it
        for root in [&home, &d] {
            for file in refused {
                let p = read(root, file);
                assert_eq!((p.content, p.note.as_str()), (None, DATA), "{file}");
            }
            for file in read_still {
                let p = read(root, file);
                assert_eq!(p.content.as_deref(), Some("made-up secret"), "{file}");
            }
        }
        // the session's folder is `Library`, the data folder or one inside it
        for (root, file) in [
            ("Library", refused[0]),
            ("Library/Application Support", refused[0]),
            ("Library/Application Support/Claude", refused[0]),
            ("Library/Mail/V10", refused[4]),
            ("AppData", refused[8]),
            ("AppData/Roaming/Claude", refused[8]),
            ("AppData/Local", refused[9]),
            // with `..`
            ("code/../Library/Keychains", refused[2]),
        ] {
            let p = read(&home.join(root), file);
            assert_eq!((p.content, p.note.as_str()), (None, DATA), "{root}: {file}");
        }
        // a scratch project in Windows's temp folder is read, also from inside it
        for (root, file) in [
            ("AppData/Local/Temp/project", read_still[8]),
            ("AppData/Local/Temp", read_still[8]),
        ] {
            let p = read(&home.join(root), file);
            assert_eq!(
                p.content.as_deref(),
                Some("made-up secret"),
                "{root}: {file}"
            );
        }
        let p = read(
            &home,
            "code/../Library/Application Support/Claude/../Claude/claude_desktop_config.json",
        );
        assert_eq!((p.content, p.note.as_str()), (None, DATA));
        // another case of the names (one folder on macOS and Windows, none elsewhere):
        // no text either way
        for file in [
            "library/application support/Claude/claude_desktop_config.json",
            "LIBRARY/KEYCHAINS/login.keychain-db",
            "appdata/roaming/Claude/claude_desktop_config.json",
        ] {
            assert_eq!(read(&home, file).content, None, "{file}");
        }
        // and where the folders themselves are spelled in another case
        let (d2, home2) = home_with(
            "appdatacase",
            &[
                "library/application support/x.json",
                "APPDATA/Roaming/x.json",
                "appdata/local/temp/a.txt",
            ],
        );
        for file in [
            "library/application support/x.json",
            "APPDATA/Roaming/x.json",
        ] {
            let p = preview(&home2, &home2.join(file), &[], Some(&home2));
            assert_eq!((p.content, p.note.as_str()), (None, DATA), "{file}");
        }
        let p = preview(
            &home2,
            &home2.join("appdata/local/temp/a.txt"),
            &[],
            Some(&home2),
        );
        assert!(p.content.is_some());
        // a link with a plain name into a data folder
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(
                home.join("Library/Application Support"),
                home.join("stuff"),
            )
            .unwrap();
            std::os::unix::fs::symlink(home.join("Library/Keychains"), home.join("code/k"))
                .unwrap();
            let p = read(&home, "stuff/io.datasette.llm/keys.json");
            assert_eq!((p.content, p.note.as_str()), (None, DATA));
            let p = read(&home, "code/k/login.keychain-db");
            assert_eq!((p.content, p.note.as_str()), (None, DATA));
            // the project folder is a link to the data folder
            let p = read(&home.join("stuff"), "stuff/io.datasette.llm/keys.json");
            assert_eq!((p.content, p.note.as_str()), (None, DATA));
        }
        // the names are listed
        let (paths, _) = files(&home.join("Library/Keychains"));
        assert!(
            paths.iter().any(|p| p.ends_with("/login.keychain-db")),
            "{paths:?}"
        );
        for d in [d, d2] {
            let _ = std::fs::remove_dir_all(&d);
        }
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
                (None, "Claude Code's or CCVista's own folder: not read"),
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
    fn claude_codes_and_ccvistas_own_folders_are_never_previewed() {
        // issue 39: with a session started in the home folder, a `file_read` frame got
        // `~/.claude/.credentials.json` back (SECURITY.md: never read), and CCVista's own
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
                (None, "Claude Code's or CCVista's own folder: not read"),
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
        let outside = std::env::temp_dir().join(format!("ccvista-outside-{}", std::process::id()));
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
