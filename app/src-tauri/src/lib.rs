//! The desktop app (PLAN section 10, step 4.1): it starts the CCVista server inside its
//! own process on 127.0.0.1 with a random token, opens its window on the board the
//! server serves, keeps a tray icon that follows Claude's state, remembers the window,
//! runs once, and can start at login (step 4.1); it shows notifications, opens links in
//! the system browser and saves exports (step 4.2). The board never uses Tauri IPC (PLAN 4.1).

mod hook_menu;
mod menu;
mod shell;
mod todo_menu;
mod tray;
mod windows;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use ccvista_core::paths::Dirs;
use ccvista_core::store::settings;
use ccvista_serve::{Running, ServeConfig};
use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

/// The board's address for the window: the server's page with the token, following the
/// newest live session (the app has no project folder of its own).
/// `app=1` tells the board to send links and saved files through the server's `shell`
/// frame, since this webview opens neither.
pub fn board_url(addr: SocketAddr, token: &str) -> String {
    format!("http://{addr}/?token={token}&follow=any&app=1")
}

/// The same board for the system browser (owner's note 36): no `app=1`, so the tab opens
/// links and saves files as any browser tab does; the token lets it in.
pub fn browser_url(addr: SocketAddr, token: &str) -> String {
    format!("http://{addr}/?token={token}&follow=any")
}

/// The board's address for the system browser, kept for the Help menu (note 36).
pub struct BrowserUrl(pub String);

/// The server, kept for as long as the app runs.
struct Server(Mutex<Option<Running>>);

/// How long a quit asked for by a signal may take before the process is ended anyway.
#[cfg(unix)]
const QUIT_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// What the start found of ccboard's data (this app's old name).
struct Adopted(ccvista_core::legacy::Adopt);

/// The old data cannot be moved now: say why and quit. Nothing was started, so nothing
/// is written in the new data folder.
fn refuse_start(app: &tauri::App, why: String) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
    let handle = app.handle().clone();
    app.dialog()
        .message(why)
        .title("CCVista cannot start yet")
        .kind(MessageDialogKind::Warning)
        .show(move |_| handle.exit(1));
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use ccvista_core::legacy::{Adopt, tell_once};
    let adopted = app.state::<Adopted>().0.clone();
    if let Some(why) = adopted.blocked() {
        refuse_start(app, why);
        return Ok(());
    }
    let dirs = Dirs::from_env();
    let home = std::env::home_dir().unwrap_or_default();
    let running = ccvista_serve::start(ServeConfig {
        dirs: dirs.clone(),
        project: home,
        record: settings::recording(&dirs.app),
        forced_off: false,
        port: 0,
        allow: Vec::new(),
        shell: Arc::new(shell::AppShell::new(app.handle().clone())),
        hello_timeout: ccvista_serve::HELLO_TIMEOUT,
        // a frame of the app's page loads only the board's own pages (issues.md 22)
        frames_own_only: true,
        tailnet_name: None,
        allow_hosts: Vec::new(),
    })?;
    let url = board_url(running.addr, &running.token);
    // more windows open on the same address, each with its label (owner's note 10)
    app.manage(windows::BoardUrl(url.clone()));
    app.manage(BrowserUrl(browser_url(running.addr, &running.token)));
    app.manage(windows::Focused(Mutex::new(windows::MAIN.into())));
    windows::build(app, windows::MAIN, &url)?;
    // the windows open at the last quit come back; the window-state plugin puts each where
    // it was, by its label (owner's note 10)
    // each once; one that cannot be built is a warning, never a start that fails
    // (changes.md B13, 2026-12-11: a bad `windows.open` stopped the app)
    let mut seen = std::collections::BTreeSet::new();
    for label in settings::windows_open(&dirs.app) {
        if windows::is_board(&label)
            && label != windows::MAIN
            && seen.insert(label.clone())
            && let Err(e) = windows::build(app, &label, &windows::window_url(&url, &label, None))
        {
            tracing::warn!(error = %e, label, "a saved window was not opened");
        }
    }
    tray::create(app.handle(), running.hub.clone())?;
    menu::create(app.handle())?;
    match adopted {
        Adopt::Moved => menu::notify(
            app.handle(),
            "ccboard is CCVista now: your recordings, notes and settings moved over. You can delete the old app",
        ),
        Adopt::Both(old) if tell_once(&dirs.app) => menu::notify(
            app.handle(),
            &format!(
                "ccboard's data in {} is not used: CCVista has its own",
                old.display()
            ),
        ),
        _ => {}
    }
    // the hook is optional: one word at start only when ours points to a moved app (9.6c)
    hook_menu::check_moved(app.handle());
    app.manage(Server(Mutex::new(Some(running))));
    // a stop from outside (`kill`, a tool that closes the port's owner, a logout) used to
    // end the app with no line and no quit mark; now it says so and quits as Quit does
    // (issue 14). SIGKILL cannot be caught: the next start's "last_seen" covers it.
    #[cfg(unix)]
    match ccvista_serve::StopSignals::watch() {
        Ok(signals) => {
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let signal = signals.wait();
                tracing::warn!(signal, "stopped from outside: quitting");
                handle.exit(0);
                // the signals stay caught: a quit that hangs must still end, or nothing
                // short of SIGKILL would stop the app (the quit itself waits 2 s at most)
                std::thread::sleep(QUIT_WAIT);
                tracing::warn!("the quit did not finish: ending");
                std::process::exit(1);
            });
        }
        Err(e) => tracing::warn!(error = %e, "the stop signals are not watched"),
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // before anything can write in the data folder
    let adopted = ccvista_core::legacy::adopt();
    let app_dir = ccvista_core::paths::app_dir();
    if adopted.blocked().is_none()
        && ccvista_core::paths::debug_log(&app_dir, env!("CCVISTA_COMMIT"))
    {
        // the app's part of the header (owner's note 20)
        let webview = tauri::webview_version().unwrap_or_default();
        tracing::info!(webview, "the board's web view");
    }
    tauri::Builder::default()
        .manage(Adopted(adopted))
        // one instance: a second launch shows the first one's window
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show(app, None)
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(setup)
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(true) => windows::was_focused(window.app_handle(), window.label()),
            // closing the last window on screen keeps the app in the tray; another one
            // closes (owner's note 10; calling close() here would ask again)
            WindowEvent::CloseRequested { api, .. } => {
                let others = windows::others_visible(window.app_handle(), window.label());
                if windows::close_action(others) == windows::Close::Hide {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("the app starts")
        .run(|app, event| match event {
            // no window left open is not a reason to quit: the tray stays
            RunEvent::ExitRequested {
                api, code: None, ..
            } => api.prevent_exit(),
            // the Dock icon clicked, or the app opened again: show the board if it was
            // hidden in the tray (a notification's click brings the app to the front)
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => tray::show(app, None),
            // Cmd+Q, the app menu's Quit and the tray's Quit all end here, on the main
            // thread: never wait long for the server, or the app hangs while quitting
            // (issues.md 1)
            RunEvent::Exit => {
                // the windows on screen, asked here on the main thread (the window-state
                // plugin asks them at this same event); kept as `windows.open` (note 10)
                let open = windows::on_screen(app);
                if let Some(server) = app.try_state::<Server>()
                    && let Some(running) = server.0.lock().ok().and_then(|mut s| s.take())
                {
                    let (done, stopped) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        // the hub's lock may be held: not on the main thread, and under the
                        // same wait as the stop (not saved if it runs out)
                        let value = serde_json::Value::from(open);
                        running
                            .hub
                            .put_settings(&[("windows.open".to_string(), value)].into());
                        running.stop();
                        let _ = done.send(());
                    });
                    let _ = stopped.recv_timeout(std::time::Duration::from_secs(2));
                }
                // a clean quit: the next start does not report this run as one that
                // never quit (owner's note 20)
                ccvista_core::diag::close_run(&ccvista_core::paths::app_dir());
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_the_server_page_with_a_fresh_token() {
        let token = ccvista_serve::new_token();
        assert_eq!(token.len(), 64, "32 random bytes as hex");
        assert!(token.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(token, ccvista_serve::new_token());
        let url = board_url("127.0.0.1:51234".parse().unwrap(), &token);
        assert_eq!(
            url,
            format!("http://127.0.0.1:51234/?token={token}&follow=any&app=1")
        );
    }

    #[test]
    fn the_browser_opens_the_same_board_as_a_tab_not_the_app() {
        // owner's note 36: Help → Open the board in your browser. Without `app=1`, links,
        // saved files and the Web page pane work as in any browser tab
        let url = browser_url("127.0.0.1:51234".parse().unwrap(), "abc");
        assert_eq!(url, "http://127.0.0.1:51234/?token=abc&follow=any");
    }

    #[test]
    fn every_state_has_a_tray_icon() {
        use ccvista_core::follow::LiveState::*;
        for state in [Working, YourTurn, NeedsApproval, NeedsInput, NotRunning] {
            assert_eq!(tray::icon(state).width(), 44);
            assert!(tray::tooltip(state).starts_with("CCVista · "));
        }
    }
}
