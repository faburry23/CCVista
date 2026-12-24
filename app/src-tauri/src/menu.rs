//! The menu bar (PLAN 9.1, 3.6 "The menu bar"): CCVista, File, Edit, View, Window, Help.
//! Edit and Window are the system's; every other item acts the way the tray's Sessions
//! item does, through the board's `location.hash` (no Tauri IPC, section 4.1), with the
//! grammar of `app/src/shell/hash.ts`. Layouts are the presets: the saved ones live in the
//! database and stay in the pane menu (the menu is built once, at start). On Windows and
//! Linux Tauri draws the same menu inside the window.

use std::path::{Path, PathBuf};

use tauri::menu::{
    AboutMetadata, CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu,
};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::tray;

/// The items that open the data folder and the debug log, and the one that turns the log
/// on for the next start (9.13; no hash: the app does it).
const DATA_FOLDER: &str = "menu:data-folder";
const DEBUG_LOG: &str = "menu:debug-log";
const DEBUG_FLAG: &str = "menu:debug-flag";
/// Save debug logs…: what `ccvista debug send` gathers, where the user says (note 39).
const SAVE_LOGS: &str = "menu:save-logs";
/// Check for updates…: the releases page in the system browser, so CCVista itself asks
/// nothing (DECISIONS 2026-12-09; an updater is backlog note 32).
const UPDATES: &str = "menu:updates";
/// Where the releases are.
pub const RELEASES: &str = "https://github.com/faburry23/ccvista/releases";
/// File → New Window (⌘N, owner's note 10): the app opens it, with no hash.
const NEW_WINDOW: &str = "menu:new-window";
/// Help → Open the board in your browser (owner's note 36): the app opens it.
const OPEN_BROWSER: &str = "menu:open-browser";
/// Every item the app acts on itself (no hash): those seven, the hook's (9.6c) and the
/// to-do tools' (issue 9).
#[cfg(test)]
const APP_SIDE: [&str; 9] = [
    NEW_WINDOW,
    OPEN_BROWSER,
    DATA_FOLDER,
    DEBUG_LOG,
    DEBUG_FLAG,
    SAVE_LOGS,
    UPDATES,
    crate::hook_menu::ID,
    crate::todo_menu::ID,
];

/// The tick item for the debug log flag, kept to follow the file.
struct FlagItem<R: Runtime>(CheckMenuItem<R>);

/// The View menu's layouts: the board's presets (`app/src/layout/tree.ts`).
pub const LAYOUTS: [&str; 7] = ["one", "two", "four", "eight", "ten", "twelve", "default"];

/// Every item that acts through the board: (submenu, label, the hash it sends).
pub fn items() -> Vec<(&'static str, String, String)> {
    let mut out: Vec<(&'static str, String, String)> = vec![
        ("CCVista", "Settings…".into(), "#screen/settings".into()),
        ("File", "Export…".into(), "#screen/export".into()),
        ("File", "Sessions…".into(), "#screen/sessions".into()),
        ("File", "Search…".into(), "#screen/search".into()),
        ("File", "Save layout as…".into(), "#menu/save_layout".into()),
        ("View", "Zoom pane".into(), "#key/zoom".into()),
        ("View", "Pane menu…".into(), "#key/pane_menu".into()),
        (
            "View",
            "Catch up (every pane)".into(),
            "#key/catch_up".into(),
        ),
        (
            "View",
            "Follow newest session".into(),
            "#key/follow_newest".into(),
        ),
        ("View", "Home".into(), "#key/home".into()),
        (
            "View",
            "Copy board as text".into(),
            "#key/copy_board".into(),
        ),
    ];
    // the saved layouts live in the database and the menu is built once: the first
    // item opens the board's own list, which has them; the presets follow
    out.push((
        "Layouts",
        "Saved layouts…".into(),
        "#menu/load_layout".into(),
    ));
    for name in LAYOUTS {
        out.push(("Layouts", name.into(), format!("#layout/{name}")));
    }
    for theme in ["system", "dark", "light"] {
        out.push(("Theme", theme.into(), format!("#theme/{theme}")));
    }
    for density in ["comfortable", "compact"] {
        out.push(("Density", density.into(), format!("#density/{density}")));
    }
    out.push(("Help", "ccvista Help".into(), "#screen/help".into()));
    out.push(("Help", "Keys".into(), "#screen/help/keys".into()));
    out
}

fn item<R: Runtime>(app: &AppHandle<R>, sub: &str) -> tauri::Result<Vec<MenuItem<R>>> {
    items()
        .into_iter()
        .filter(|(s, _, _)| *s == sub)
        .map(|(_, label, hash)| MenuItem::with_id(app, hash, label, true, None::<&str>))
        .collect()
}

fn refs<R: Runtime>(items: &[MenuItem<R>]) -> Vec<&dyn IsMenuItem<R>> {
    items.iter().map(|i| i as &dyn IsMenuItem<R>).collect()
}

/// The menu bar, set on the app.
pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let line = || PredefinedMenuItem::separator(app);
    let about = PredefinedMenuItem::about(
        app,
        Some("About CCVista"),
        Some(AboutMetadata {
            name: Some("CCVista".into()),
            version: Some(ccvista_core::VERSION.into()),
            ..Default::default()
        }),
    )?;
    let quit = PredefinedMenuItem::quit(app, Some("Quit CCVista"))?;
    let settings = item(app, "CCVista")?;
    let mut first: Vec<&dyn IsMenuItem<R>> = vec![&about];
    let sep1 = line()?;
    first.push(&sep1);
    first.extend(refs(&settings));
    let sep2 = line()?;
    first.push(&sep2);
    first.push(&quit);
    let ccvista = Submenu::with_items(app, "CCVista", true, &first)?;

    let file_items = item(app, "File")?;
    let new_window = MenuItem::with_id(app, NEW_WINDOW, "New Window", true, Some("CmdOrCtrl+N"))?;
    let close = PredefinedMenuItem::close_window(app, Some("Close Window"))?;
    let mut file_refs = refs(&file_items);
    let sep3 = line()?;
    file_refs.push(&sep3);
    file_refs.push(&new_window);
    file_refs.push(&close);
    let file = Submenu::with_items(app, "File", true, &file_refs)?;

    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &line()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;

    let view_items = item(app, "View")?;
    let layouts = item(app, "Layouts")?;
    let themes = item(app, "Theme")?;
    let densities = item(app, "Density")?;
    let layouts = Submenu::with_items(app, "Layouts", true, &refs(&layouts))?;
    let themes = Submenu::with_items(app, "Theme", true, &refs(&themes))?;
    let densities = Submenu::with_items(app, "Density", true, &refs(&densities))?;
    let mut view_refs = refs(&view_items);
    view_refs.push(&layouts);
    view_refs.push(&themes);
    view_refs.push(&densities);
    let view = Submenu::with_items(app, "View", true, &view_refs)?;

    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;

    let help_items = item(app, "Help")?;
    let browser = MenuItem::with_id(
        app,
        OPEN_BROWSER,
        "Open the board in your browser",
        true,
        None::<&str>,
    )?;
    let data = MenuItem::with_id(app, DATA_FOLDER, "Open data folder", true, None::<&str>)?;
    let log = MenuItem::with_id(app, DEBUG_LOG, "Open debug log", true, None::<&str>)?;
    // 9.13: ticked while the flag file is there; the log starts at the next start
    let flag_on = ccvista_core::paths::app_dir()
        .join(ccvista_core::paths::DEBUG_FLAG)
        .exists();
    let flag = CheckMenuItem::with_id(
        app,
        DEBUG_FLAG,
        "Debug log (from the next start)",
        true,
        flag_on,
        None::<&str>,
    )?;
    app.manage(FlagItem(flag.clone()));
    let save = MenuItem::with_id(app, SAVE_LOGS, "Save debug logs…", true, None::<&str>)?;
    // Install / Update / Remove hook… (9.6c): optional, labelled for what is registered
    let hook = crate::hook_menu::item(app)?;
    // Turn on / off Claude Code's to-do tools… (issue 9): optional, beside the hook's
    let todo = crate::todo_menu::item(app)?;
    let mut help_refs = refs(&help_items);
    let sep4 = line()?;
    help_refs.push(&browser);
    help_refs.push(&sep4);
    help_refs.push(&data);
    help_refs.push(&log);
    help_refs.push(&flag);
    help_refs.push(&save);
    help_refs.push(&hook);
    help_refs.push(&todo);
    let sep5 = line()?;
    let updates = MenuItem::with_id(app, UPDATES, "Check for updates…", true, None::<&str>)?;
    help_refs.push(&sep5);
    help_refs.push(&updates);
    let help = Submenu::with_items(app, "Help", true, &help_refs)?;

    let menu = Menu::with_items(app, &[&ccvista, &file, &edit, &view, &window, &help])?;
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| act(app, event.id().as_ref()));
    Ok(())
}

/// What a menu item does: the board's hash, or the data folder or the debug log opened,
/// or the debug log flag written or removed (9.13).
fn act<R: Runtime>(app: &AppHandle<R>, id: &str) {
    let dir = ccvista_core::paths::app_dir();
    match id {
        NEW_WINDOW => crate::windows::open(app, None),
        OPEN_BROWSER => {
            let url = app.try_state::<crate::BrowserUrl>().map(|u| u.0.clone());
            if let Some(url) = url
                && let Err(e) = app.opener().open_url(url, None::<&str>)
            {
                tracing::warn!(error = %e, "menu: the board did not open in the browser");
                notify(app, &format!("the browser did not open ({e})"));
            }
        }
        DATA_FOLDER => open(app, &dir),
        DEBUG_LOG => {
            // this run's file (one per run since note 20), else the folder of runs
            let logs = dir.join(ccvista_core::diag::LOGS);
            if let Some(log) = ccvista_core::paths::current_debug_log() {
                open(app, log);
            } else if logs.is_dir() {
                open(app, &logs);
            } else {
                notify(
                    app,
                    "no debug log yet · Help → Debug log, then quit and open CCVista again",
                );
            }
        }
        DEBUG_FLAG => {
            let flag = dir.join(ccvista_core::paths::DEBUG_FLAG);
            let on = !flag.exists();
            let written = if on {
                ccvista_core::paths::make_app_dir(&dir)
                    .and_then(|()| std::fs::write(&flag, b"on\n"))
            } else {
                std::fs::remove_file(&flag)
            };
            if let (Some(tick), Some(item)) = (
                tick_after(on, written.is_ok()),
                app.try_state::<FlagItem<R>>(),
            ) {
                let _ = item.0.set_checked(tick);
            }
            match written {
                // the log starts with the process: offer to restart now (owner's note 21)
                Ok(()) if on => ask_restart(app),
                Ok(()) => notify(app, "debug log off from the next start of CCVista"),
                Err(e) => {
                    tracing::warn!(error = %e, "menu: the debug log flag was not written");
                    notify(
                        app,
                        &format!("the debug log setting could not be saved ({e})"),
                    );
                }
            }
        }
        SAVE_LOGS => save_logs(app),
        crate::hook_menu::ID => crate::hook_menu::act(app),
        crate::todo_menu::ID => crate::todo_menu::act(app),
        UPDATES => {
            if let Err(e) = app.opener().open_url(RELEASES, None::<&str>) {
                tracing::warn!(error = %e, "menu: the releases page did not open");
            }
        }
        hash if hash.starts_with('#') => tray::show(app, Some(hash)),
        _ => {} // the tray's own items and the system's
    }
}

/// Help → Save debug logs… (owner's note 39): asks where, then saves there what `ccvista
/// debug send` puts on the Desktop: a zip on macOS, a folder elsewhere, as the command.
fn save_logs<R: Runtime>(app: &AppHandle<R>) {
    let name = ccvista_core::diag::bundle_name(ccvista_core::paths::now_secs());
    let suggested = if cfg!(target_os = "macos") {
        format!("{name}.zip")
    } else {
        name.clone()
    };
    let mut dialog = app.dialog().file().set_file_name(suggested);
    if let Some(window) = crate::windows::focused(app) {
        dialog = dialog.set_parent(&window);
    }
    let app = app.clone();
    dialog.save_file(move |path| {
        let Some(to) = path.and_then(|p| p.into_path().ok()) else {
            return;
        };
        // the copying and zipping, off the main thread (as `save_file` does)
        std::thread::spawn(move || {
            let dir = ccvista_core::paths::app_dir();
            match save_logs_to(&dir, &name, &to) {
                Ok(()) => notify(&app, &format!("debug logs saved · {}", to.display())),
                Err(e) => {
                    tracing::warn!(error = %e, "menu: the debug logs were not saved");
                    notify(&app, &format!("the debug logs could not be saved ({e})"));
                }
            }
        });
    });
}

/// Gather the debug logs as `name` and put them at `to`. On macOS they are gathered in a
/// folder of the app's own under the temporary folder, zipped to `to`, and that folder
/// removed: never beside `to`, where a folder of the user's of the same name would be
/// filled and then deleted. Elsewhere the folder is `to`, only added to.
pub fn save_logs_to(app: &Path, name: &str, to: &Path) -> std::io::Result<()> {
    if !cfg!(target_os = "macos") {
        return ccvista_core::diag::gather(app, to);
    }
    let stage = std::env::temp_dir().join(format!("ccvista-save-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    let folder = stage.join(name);
    let done = ccvista_core::diag::gather(app, &folder).and_then(|()| {
        if ccvista_core::diag::zip(&folder, to) {
            Ok(())
        } else {
            Err(std::io::Error::other("ditto could not write the zip"))
        }
    });
    let _ = std::fs::remove_dir_all(&stage);
    done
}

/// The debug log was just turned on: restart now, or keep it for the next start. A
/// restart is a quit (the server stopped, the run marked clean) and a fresh start.
fn ask_restart<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    let asker = app.clone();
    asker
        .dialog()
        .message(RESTART_ASK)
        .title("Turn on the debug log?")
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Restart now".into(),
            "Later".into(),
        ))
        .show(move |now| {
            if now {
                tracing::info!("menu: restarting for the debug log");
                app.request_restart();
            } else {
                notify(
                    &app,
                    "debug log on from the next start of CCVista · Help → Open debug log shows it",
                );
            }
        });
}

/// What the restart question says.
const RESTART_ASK: &str = "The debug log starts when CCVista starts. Restart CCVista now? \
                           The board comes back on the session it shows.";

/// The tick the Debug log item must show after a click that asked for `on`: `on` when
/// the flag file was written, else what it was before (the menu has already flipped it;
/// review SYS-11).
pub fn tick_after(on: bool, written: bool) -> Option<bool> {
    Some(if written { on } else { !on })
}

/// The `ccvista` command bundled next to the app's own executable (9.6b): Tauri puts an
/// `externalBin` in `Contents/MacOS` without its target triple.
pub fn hook_program(exe: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "ccvista.exe"
    } else {
        "ccvista"
    };
    exe.parent().unwrap_or(Path::new(".")).join(name)
}

/// The command the hook runs from this app: `<the app's folder>/ccvista hook`, quoted
/// when the path has a space.
pub fn hook_command() -> String {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("ccvista-app"));
    ccvista_core::hook_setup::command_for(&hook_program(&exe).to_string_lossy())
}

pub(crate) fn notify<R: Runtime>(app: &AppHandle<R>, body: &str) {
    if let Err(e) = app
        .notification()
        .builder()
        .title("CCVista")
        .body(body)
        .show()
    {
        tracing::warn!(error = %e, "notification not shown");
    }
}

fn open<R: Runtime>(app: &AppHandle<R>, path: &Path) {
    if let Err(e) = app.opener().open_path(path.to_string_lossy(), None::<&str>) {
        tracing::warn!(error = %e, "menu: opening a path failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_debug_log_switch_shows_the_tick_as_it_was() {
        // review SYS-11: the menu flips a check item itself on a click; after a failed
        // write the item stayed flipped while the notice said it was not saved
        assert_eq!(tick_after(true, true), Some(true));
        assert_eq!(tick_after(false, true), Some(false));
        assert_eq!(tick_after(true, false), Some(false), "not saved: still off");
        assert_eq!(tick_after(false, false), Some(true), "not saved: still on");
    }

    #[test]
    fn every_menu_item_sends_a_hash_the_board_accepts() {
        // app/src/shell/hash.test.ts checks that the board's grammar accepts every one of
        // these hashes; this checks that the menu sends nothing else
        let list: serde_json::Value =
            serde_json::from_str(include_str!("../../src/shell/menu-actions.json")).unwrap();
        let accepted: Vec<&str> = list["hashes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h.as_str().unwrap())
            .collect();
        let items = items();
        assert!(items.len() >= 18);
        for (sub, label, hash) in &items {
            assert!(accepted.contains(&hash.as_str()), "{sub} → {label}: {hash}");
        }
        // and every hash in the list is used by an item (or the tray's #sessions)
        for hash in accepted {
            assert!(
                hash == "#sessions" || items.iter().any(|(_, _, h)| h == hash),
                "{hash} is not in the menu"
            );
        }
    }

    #[test]
    fn saving_the_debug_logs_leaves_a_folder_of_the_same_name_alone() {
        // owner's note 39 (advisor): the zip is made away from where it goes
        let root = std::env::temp_dir().join(format!("ccvista-menu-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (app, out) = (root.join("app"), root.join("out"));
        std::fs::create_dir_all(app.join(ccvista_core::diag::LOGS)).unwrap();
        std::fs::write(app.join(ccvista_core::diag::LOGS).join("run.log"), "a run").unwrap();
        std::fs::create_dir_all(out.join("logs")).unwrap();
        std::fs::write(out.join("logs/keep.txt"), "the user's").unwrap();
        let to = out.join(if cfg!(target_os = "macos") {
            "logs.zip"
        } else {
            "saved"
        });
        save_logs_to(&app, "ccvista-debug-x", &to).unwrap();
        assert!(out.join("logs/keep.txt").is_file());
        if cfg!(target_os = "macos") {
            let listing = std::process::Command::new("unzip")
                .arg("-l")
                .arg(&to)
                .output()
                .unwrap();
            let listing = String::from_utf8_lossy(&listing.stdout);
            assert!(
                listing.contains("ccvista-debug-x/debug-logs/run.log"),
                "{listing}"
            );
            assert!(!listing.contains("._"), "{listing}");
        } else {
            assert!(to.join("debug-logs/run.log").is_file());
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_app_side_items_send_no_hash() {
        let items = items();
        for id in APP_SIDE {
            assert!(!id.starts_with('#'), "{id}");
            assert!(items.iter().all(|(_, _, h)| h != id), "{id}");
        }
        assert!(APP_SIDE.contains(&"menu:hook"));
        assert!(APP_SIDE.contains(&OPEN_BROWSER), "owner's note 36");
    }

    #[test]
    fn the_hook_runs_the_command_next_to_the_app() {
        // Windows names the command ccvista.exe and joins it with a backslash
        let bin = if cfg!(windows) {
            "ccvista.exe"
        } else {
            "ccvista"
        };
        let exe = Path::new("/Applications/CCVista.app/Contents/MacOS/ccvista-app");
        assert_eq!(
            hook_program(exe),
            Path::new("/Applications/CCVista.app/Contents/MacOS").join(bin)
        );
        let spaced = Path::new("/Users/me/My Apps/CCVista.app/Contents/MacOS/ccvista-app");
        let next_to = Path::new("/Users/me/My Apps/CCVista.app/Contents/MacOS").join(bin);
        assert_eq!(
            ccvista_core::hook_setup::command_for(&hook_program(spaced).to_string_lossy()),
            format!("\"{}\" hook", next_to.display())
        );
        // this test binary's own folder, as the app's would be
        let me = std::env::current_exe().unwrap();
        let folder = me.parent().unwrap().to_string_lossy().into_owned();
        let command = hook_command();
        assert!(
            command.trim_start_matches('"').starts_with(&folder),
            "{command}"
        );
        assert!(
            command.ends_with(&format!("{bin} hook"))
                || command.ends_with(&format!("{bin}\" hook"))
        );
        assert!(
            ccvista_core::hook_setup::parse(&command).is_some(),
            "{command}"
        );
    }
}
