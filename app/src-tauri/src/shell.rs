//! The desktop app's `Shell` (PLAN 7.7, section 10 item 4): the tray follows the state
//! (step 4.1); notifications, the system browser and a save dialog (step 4.2).
//!
//! The hub calls these from its own thread while it holds its lock, and the tray menu's
//! handlers on the main thread take that lock too: so nothing here waits for the main
//! thread. Each action is handed to it (or to the dialog's callback) and returns at once.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

use ccvista_core::shell::{PageOp, Shell, TrayInfo};
use tauri::webview::WebviewBuilder;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::tray::{Glance, LoginItem, RecordingItem, TRAY, glance, icon, set_launch_at_login};

/// The Shell the server calls from its own threads.
pub struct AppShell {
    app: AppHandle,
}

impl AppShell {
    /// A shell for the running app.
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

/// A board window is on screen and in front: the strip and the pane edges already say
/// it, so no notification (additions.md 2.2); any of them (owner's note 10).
fn board_in_front(app: &AppHandle) -> bool {
    app.webview_windows().iter().any(|(label, w)| {
        crate::windows::is_board(label)
            && w.is_visible().unwrap_or(false)
            && w.is_focused().unwrap_or(false)
            && !w.is_minimized().unwrap_or(false)
    })
}

/// The name the notification plugin takes for the system's own notification sound, read
/// in the sources of the versions in `Cargo.lock` (step 6.3): on macOS the literal
/// `NSUserNotificationDefaultSoundName` (mac-notification-sys 0.6.15, `notify.m`: any
/// other word is a sound file's name, and no name at all is a silent notification); on
/// Windows `Default` (tauri-winrt-notification's `Sound::from_str`; without a name
/// notify-rust 4.19 silences the toast). Elsewhere none: the notification server decides.
#[cfg(target_os = "macos")]
const SYSTEM_SOUND: Option<&str> = Some("NSUserNotificationDefaultSoundName");
#[cfg(windows)]
const SYSTEM_SOUND: Option<&str> = Some("Default");
#[cfg(not(any(target_os = "macos", windows)))]
const SYSTEM_SOUND: Option<&str> = None;

/// The sound to give a notification: none when `notify.sound` is `"none"` (`sound`
/// false), so it is shown silently.
fn sound_name(sound: bool) -> Option<&'static str> {
    SYSTEM_SOUND.filter(|_| sound)
}

impl Shell for AppShell {
    /// The title and body are the hub's (protocol/notify.rs): a state and a pane name.
    /// A click brings the app to the front (macOS); no turn is passed (additions.md 2.2).
    /// `sound`: the setting `notify.sound` (step 6.3); with it, the system's own
    /// notification sound where this platform has a name for one ([`sound_name`]).
    fn notify(&self, title: &str, body: &str, _session: &str, _turn: u32, sound: bool) {
        let app = self.app.clone();
        let (title, body) = (title.to_string(), body.to_string());
        let _ = self.app.run_on_main_thread(move || {
            if board_in_front(&app) {
                return;
            }
            let mut notification = app.notification().builder().title(title).body(body);
            if let Some(name) = sound_name(sound) {
                notification = notification.sound(name);
            }
            if let Err(e) = notification.show() {
                tracing::warn!(error = %e, "notification not shown");
            }
        });
    }

    fn open_url(&self, url: &str) {
        // the server only passes http and https addresses (protocol/requests.rs)
        if let Err(e) = self.app.opener().open_url(url, None::<&str>) {
            tracing::warn!(error = %e, "opening a link in the system browser failed");
        }
    }

    fn set_tray(&self, info: &TrayInfo) {
        // the hub's thread calls this; the tray belongs to the main thread
        let app = self.app.clone();
        let state = info.state;
        let now_ms = (ccvista_core::paths::now_secs() * 1000.0) as i64;
        let (first, second) = glance(info, now_ms);
        let _ = self.app.run_on_main_thread(move || {
            if let Some(tray) = app.tray_by_id(TRAY) {
                let _ = tray.set_icon(Some(icon(state)));
                let tip = if second.is_empty() {
                    first.clone()
                } else {
                    format!("{first}\n{second}")
                };
                let _ = tray.set_tooltip(Some(tip));
            }
            if let Some(lines) = app.try_state::<Glance<tauri::Wry>>() {
                let _ = lines.0.set_text(&first);
                let _ = lines.1.set_text(&second);
            }
        });
    }

    /// Asks where to save and writes the file there once the user chose. Returns at once
    /// with `None`: the dialog is not waited for (see the module comment).
    fn save_file(&self, name: &str, content: &[u8]) -> std::io::Result<Option<PathBuf>> {
        let content = content.to_vec();
        let mut dialog = self.app.dialog().file().set_file_name(name);
        if let Some(window) = crate::windows::focused(&self.app) {
            dialog = dialog.set_parent(&window);
        }
        let app = self.app.clone();
        dialog.save_file(move |path| {
            let Some(path) = path.and_then(|p| p.into_path().ok()) else {
                return;
            };
            // off the main thread, and the user hears of a failure (changes.md B13)
            std::thread::spawn(move || {
                if let Err(e) = std::fs::write(&path, content) {
                    tracing::warn!(path = %path.display(), error = %e, "saving the export failed");
                    crate::menu::notify(&app, &format!("the file could not be saved ({e})"));
                }
            });
        });
        Ok(None)
    }

    /// Recording was switched in the board's settings (3.6): the tray's item follows, on
    /// the main thread, without waiting for it (the hub holds its lock here).
    fn recording(&self, on: bool) {
        let app = self.app.clone();
        let _ = self.app.run_on_main_thread(move || {
            if let Some(item) = app.try_state::<RecordingItem>() {
                let _ = item.0.set_checked(on);
            }
        });
    }

    /// Launch at login was switched in the board's settings (review BRD-2): the login item
    /// changes and the tray's item follows, on the main thread, without waiting for it.
    fn launch_at_login(&self, on: bool) {
        let app = self.app.clone();
        let _ = self.app.run_on_main_thread(move || {
            let now = set_launch_at_login(&app, on);
            if let Some(item) = app.try_state::<LoginItem>() {
                let _ = item.0.set_checked(now);
            }
        });
    }

    /// A file of CCVista's folder in the system's app for it (Edit rules…, owner's note 7),
    /// on the main thread without waiting for it.
    fn open_path(&self, path: &std::path::Path) {
        let app = self.app.clone();
        let path = path.to_path_buf();
        let _ = self.app.run_on_main_thread(move || {
            if let Err(e) = app.opener().open_path(path.to_string_lossy(), None::<&str>) {
                tracing::warn!(error = %e, "a file of CCVista's folder did not open");
            }
        });
    }

    /// Another board window, on `session` when given (owner's note 10), on the main thread
    /// without waiting for it (the hub holds its lock here).
    fn new_window(&self, session: Option<&str>) {
        let app = self.app.clone();
        let session = session.map(String::from);
        let _ = self.app.run_on_main_thread(move || {
            crate::windows::open(&app, session.as_deref());
        });
    }

    /// A web page pane's child webview over its leaf (step 4.3). Its label is
    /// `page-<id>`; it gets no IPC (no capability names it, and its pages are remote).
    fn page(&self, id: &str, op: PageOp) {
        let app = self.app.clone();
        // `<window>/<page>`: the webview goes on that board window (owner's note 10)
        let Some((window, _)) = split_page_id(id) else {
            return;
        };
        let window = window.to_string();
        let label = format!("{PAGE}{id}");
        // review B.15c: which op precedes a freeze, and how long each takes on the main
        // thread (the debug log, CCVISTA_DEBUG=1); the op's name only, never its address
        let what = op_name(&op);
        let asked = std::time::Instant::now();
        tracing::debug!(id, op = what, at_ms = since_start(), "page op asked");
        let _ = self.app.run_on_main_thread(move || {
            let started = std::time::Instant::now();
            page_on(&app, &window, &label, op);
            tracing::debug!(
                label,
                op = what,
                waited_ms = started.duration_since(asked).as_millis() as u64,
                took_ms = started.elapsed().as_millis() as u64,
                "page op done"
            );
        });
    }
}

/// A page op's name for the debug log.
fn op_name(op: &PageOp) -> &'static str {
    match op {
        PageOp::Show { .. } => "show",
        PageOp::Hide => "hide",
        PageOp::Close => "close",
        PageOp::Back => "back",
        PageOp::Reload => "reload",
        PageOp::CloseAll => "close_all",
    }
}

/// Milliseconds since the first page op (a monotonic clock for the debug log).
fn since_start() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}

/// The label prefix of the web page panes' webviews.
const PAGE: &str = "page-";

/// A page id's window and page: `main/p1` is `("main", "p1")`; None without a board
/// window's label (the server refuses those already).
fn split_page_id(id: &str) -> Option<(&str, &str)> {
    id.split_once('/')
        .filter(|(w, p)| crate::windows::is_board(w) && !p.is_empty())
}

/// On the main thread, where `add_child` runs at once instead of waiting for it. `window`
/// is the board window the page belongs to; `label` the page webview's own.
fn page_on(app: &AppHandle, window: &str, label: &str, op: PageOp) {
    let existing = app.get_webview(label);
    match op {
        PageOp::Show { url, x, y, w, h } => {
            let Ok(parsed) = url.parse::<tauri::Url>() else {
                return;
            };
            if let Some(view) = existing {
                let _ = view.set_position(LogicalPosition::new(x, y));
                let _ = view.set_size(LogicalSize::new(w, h));
                if asked(label, Some(&url)) {
                    let _ = view.navigate(parsed);
                }
                let _ = view.show();
            } else if let Some(window) = app.get_window(window) {
                asked(label, Some(&url));
                let builder = WebviewBuilder::new(label, WebviewUrl::External(parsed));
                if let Err(e) =
                    window.add_child(builder, LogicalPosition::new(x, y), LogicalSize::new(w, h))
                {
                    tracing::warn!(error = %e, "the web page pane's webview was not created");
                }
            }
        }
        PageOp::Hide => {
            if let Some(view) = existing {
                let _ = view.hide();
            }
        }
        PageOp::Close => {
            asked(label, None);
            if let Some(view) = existing {
                let _ = view.close();
            }
        }
        PageOp::Back => {
            if let Some(view) = existing {
                let _ = view.eval("history.back()");
            }
        }
        PageOp::Reload => {
            if let Some(view) = existing {
                let _ = view.reload();
            }
        }
        PageOp::CloseAll => {
            // this window's pages only: another window's board keeps its own
            let mine = format!("{PAGE}{window}/");
            for (name, view) in app.webviews() {
                if name.starts_with(&mine) {
                    asked(&name, None);
                    let _ = view.close();
                }
            }
        }
    }
}

thread_local! {
    /// The address the board last asked each page webview for (main thread only). The
    /// page may have moved on from it (a link clicked inside); moving or resizing the pane
    /// sends the same address again and must not take the page back.
    static ASKED: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// Remember what the board asked a webview to show (None: forget it); true when the
/// address is new.
fn asked(label: &str, url: Option<&str>) -> bool {
    ASKED.with(|m| {
        let mut m = m.borrow_mut();
        match url {
            Some(url) => m.insert(label.to_string(), url.to_string()).as_deref() != Some(url),
            None => m.remove(label).is_some(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_id_names_its_window_and_its_page() {
        assert_eq!(split_page_id("main/p1"), Some(("main", "p1")));
        assert_eq!(split_page_id("w2/all"), Some(("w2", "all")));
        for bad in ["p1", "/p1", "w2/", "page-x/p1"] {
            assert_eq!(split_page_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_silent_notification_names_no_sound() {
        // step 6.3: no notification is shown here; only the name the builder would get
        assert_eq!(sound_name(false), None);
        assert_eq!(sound_name(true), SYSTEM_SOUND);
        #[cfg(target_os = "macos")]
        assert_eq!(sound_name(true), Some("NSUserNotificationDefaultSoundName"));
    }
}
