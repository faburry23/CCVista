//! `ccboard panes`: install, list and remove user panes (step 8.1). Installing copies the
//! folder into the app folder; what the pane asks for (the database, network origins) is
//! asked here, once, and only what you accept is allowed. Removing deletes the copy and
//! the pane's own settings.

use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use ccboard_core::panes::{self, Accepted};
use ccboard_core::paths::Dirs;
use ccboard_core::store::{db, db_path, settings};

#[derive(clap::Subcommand)]
pub enum Panes {
    /// Copy a pane's folder into ccboard (replaces an earlier install of the same id).
    #[command(after_help = "Examples:\n\
        \x20 ccboard panes install ./letter-count\n\
        \x20 ccboard panes install ./letter-count --yes")]
    Install {
        /// The folder with manifest.json.
        folder: PathBuf,
        /// Accept what the pane asks for without asking.
        #[arg(long)]
        yes: bool,
    },
    /// The installed panes.
    #[command(after_help = "Examples:\n\
        \x20 ccboard panes list")]
    List,
    /// Remove an installed pane.
    #[command(after_help = "Examples:\n\
        \x20 ccboard panes remove letter-count")]
    Remove {
        /// Its id.
        id: String,
    },
    /// Write a pane: serve it from its folder (what it asks for allowed), open the board
    /// with it, and reload it whenever a file changes. Ctrl+C stops.
    #[command(after_help = "Examples:\n\
        \x20 ccboard panes dev ./letter-count\n\
        \x20 ccboard panes dev ./letter-count --port 8080 --no-open")]
    Dev {
        /// The folder with manifest.json.
        folder: PathBuf,
        /// The port (default: a free one).
        #[arg(long, default_value_t = 0)]
        port: u16,
        /// Print the address instead of opening the browser.
        #[arg(long)]
        no_open: bool,
    },
}

/// The folder's files with their times and sizes, to see a change.
fn stamp(folder: &std::path::Path) -> Vec<(PathBuf, std::time::SystemTime, u64)> {
    let mut out = Vec::new();
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') || name == "node_modules" {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(entry.path());
            } else if let Ok(t) = meta.modified() {
                out.push((entry.path(), t, meta.len()));
            }
        }
    }
    out.sort();
    out
}

fn dev(folder: &std::path::Path, port: u16, no_open: bool) -> anyhow::Result<u8> {
    use ccboard_serve::{ServeConfig, start};
    let folder = ccboard_core::paths::canonical(folder)?;
    let m = panes::read_new(&folder)?;
    let dirs = Dirs::from_env();
    // the saved Recording setting, as `ccboard serve` reads it (review SYS-18)
    let record = ccboard_core::store::settings::recording(&dirs.app);
    // watched before the server starts, as `ccboard serve` does
    let stopped = ccboard_serve::Stop::watch()?;
    let running = start(ServeConfig {
        dirs,
        project: std::env::current_dir()?,
        record,
        forced_off: false,
        port,
        allow: Vec::new(),
        shell: std::sync::Arc::new(ccboard_core::shell::NoopShell),
        hello_timeout: ccboard_serve::HELLO_TIMEOUT,
        frames_own_only: false,
        tailnet_name: None,
        allow_hosts: Vec::new(),
    })?;
    running.hub.set_dev_pane(Some(folder.clone()));
    crate::serve::say_guest(&running.hub);
    let url = format!("{}&pane={}", running.url(), m.id);
    println!("{url}");
    println!(
        "serving {} from {} · it reloads when a file changes · Ctrl+C stops",
        m.id,
        folder.display()
    );
    // no question is asked here, as install asks: say what that allowed
    println!("allowed without asking: {}", asks_for(&m.permissions));
    if !no_open {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let _ = std::process::Command::new(opener).arg(&url).spawn();
    }
    // the folder is watched on a thread; Ctrl+C or SIGTERM stops it, then the server is
    // dropped, which removes server.json (review SYS-32, as `serve` since SYS-21)
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let watcher = {
        let (stop, hub, id) = (stop.clone(), running.hub.clone(), m.id.clone());
        std::thread::spawn(move || {
            let mut seen = stamp(&folder);
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(400));
                let now = stamp(&folder);
                if now != seen {
                    seen = now;
                    match panes::read_manifest(&folder) {
                        Ok(_) => {
                            hub.pane_changed(&id);
                            println!("reloaded {id}");
                        }
                        Err(e) => eprintln!("{e}"),
                    }
                }
            }
        })
    };
    stopped.wait()?;
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = watcher.join();
    drop(running);
    Ok(0)
}

/// What a manifest asks for, as words: "the database, https://api.example.com", or
/// "nothing".
fn asks_for(p: &panes::Permissions) -> String {
    let mut all: Vec<&str> = Vec::new();
    if p.query {
        all.push("the database");
    }
    all.extend(p.network.iter().map(String::as_str));
    if all.is_empty() {
        "nothing".to_string()
    } else {
        all.join(", ")
    }
}

/// The install question for `permissions.query`: the whole database, so it says what
/// that holds.
fn database_question(id: &str) -> String {
    format!(
        "{id} asks to read ccboard's database: every recorded session, your notes, bookmarks, \
         approvals and ccboard's settings (read-only SQL). Allow?"
    )
}

fn ask(question: &str) -> bool {
    print!("{question} [y/N] ");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().lock().read_line(&mut line);
    crate::answer::is_yes(&line)
}

pub fn run(cmd: &Panes) -> anyhow::Result<u8> {
    let app = Dirs::from_env().app;
    match cmd {
        Panes::Install { folder, yes } => {
            let m = panes::read_new(folder)?; // refused before anything is asked
            let interactive = std::io::stdin().is_terminal();
            let mut accepted = Accepted::default();
            if m.permissions.query {
                accepted.query = *yes || (interactive && ask(&database_question(&m.id)));
            }
            for origin in &m.permissions.network {
                if *yes
                    || (interactive
                        && ask(&format!("{} asks to fetch from {origin}. Allow?", m.id)))
                {
                    accepted.network.push(origin.clone());
                }
            }
            let asked = m.permissions.query || !m.permissions.network.is_empty();
            if asked && !interactive && !yes {
                eprintln!("not a terminal: nothing the pane asked for is allowed (use --yes)");
            }
            if asked && *yes {
                // said before the copy, so an update that asks for more shows it
                println!(
                    "{}: accepting without asking (--yes): {}",
                    m.id,
                    asks_for(&m.permissions)
                );
            }
            let done = panes::install(&app, folder, &accepted)?;
            println!(
                "installed {} {} ({}) · database: {} · network: {}",
                done.manifest.id,
                done.manifest.version,
                done.manifest.title,
                if done.accepted.query { "yes" } else { "no" },
                if done.accepted.network.is_empty() {
                    "none".to_string()
                } else {
                    done.accepted.network.join(", ")
                }
            );
            // a board that is already open asked for the panes when it connected
            println!(
                "reload the board if it is open, then add the pane with Ctrl+p → Change pane \
                 to… → {}",
                done.manifest.title
            );
        }
        Panes::List => {
            let all = panes::list(&app);
            if all.is_empty() {
                println!("no user panes installed");
            }
            for p in all {
                println!(
                    "{}\t{}\t{}\tdatabase: {}\tnetwork: {}",
                    p.manifest.id,
                    p.manifest.version,
                    p.manifest.title,
                    if p.accepted.query { "yes" } else { "no" },
                    if p.accepted.network.is_empty() {
                        "none".to_string()
                    } else {
                        p.accepted.network.join(",")
                    }
                );
            }
        }
        Panes::Remove { id } => {
            panes::remove(&app, id)?;
            // its settings go with it (`pane:<id>` in the database), or a pane installed
            // later under the same id would find them. No database: none to delete.
            let db = db_path(&app);
            if db.exists() {
                let key = format!("{}{id}", ccboard_core::protocol::PANE_SETTINGS);
                let gone = std::collections::BTreeMap::from([(key, serde_json::Value::Null)]);
                settings::put(&db::open(&db)?, &gone)?;
            }
            println!("removed {id} and its settings");
        }
        Panes::Dev {
            folder,
            port,
            no_open,
        } => return dev(folder, *port, *no_open),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_database_question_says_what_the_database_holds() {
        // issue 39 (the SDK review, A2): "your sessions' database" is the whole
        // database: every session of every project, the notes, the approved commands
        // and the settings table
        assert_eq!(
            database_question("letters"),
            "letters asks to read ccboard's database: every recorded session, your notes, \
             bookmarks, approvals and ccboard's settings (read-only SQL). Allow?"
        );
    }

    #[test]
    fn what_a_manifest_asks_for_in_words() {
        let mut p = panes::Permissions::default();
        assert_eq!(asks_for(&p), "nothing");
        p.network = vec!["https://a.example".into(), "http://localhost:8080".into()];
        assert_eq!(asks_for(&p), "https://a.example, http://localhost:8080");
        p.query = true;
        assert_eq!(
            asks_for(&p),
            "the database, https://a.example, http://localhost:8080"
        );
    }
}
