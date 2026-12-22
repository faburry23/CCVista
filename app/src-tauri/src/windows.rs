//! More than one window on the board (owner's note 10). The first is `main`; the others
//! are `w2`, `w3`… (the lowest free number, so a closed `w2` comes back with its layout and
//! follow keys, which the board keeps under its label; a closed `main` comes back the same
//! way, before any `wN`). The board never opens a window: the
//! menu's File → New Window and the server's `shell` frame `new_window` do it here. Menu
//! items and the tray act on the window focused last. The last visible window hides to the
//! tray; the others close. New Window shows a hidden window again before it makes one
//! (issue 16): a hidden window is still there, connected, with its layout.

use std::sync::Mutex;

use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// The first window, which every start opens.
pub const MAIN: &str = "main";

/// The board's address with the server's token (lib.rs `board_url`), kept for new windows.
pub struct BoardUrl(pub String);

/// The label of the window focused last: where the menu bar and the tray act.
pub struct Focused(pub Mutex<String>);

/// The label a new window takes: `main` when no window has it (it was closed while
/// another was on screen, issue 39), else the lowest `wN` (N from 2) not among `open`.
pub fn next_label<S: AsRef<str>>(open: &[S]) -> String {
    if open.iter().all(|o| o.as_ref() != MAIN) {
        return MAIN.into();
    }
    (2..)
        .map(|n| format!("w{n}"))
        .find(|l| open.iter().all(|o| o.as_ref() != l))
        .unwrap_or_else(|| "w2".into())
}

/// The hidden board window New Window shows again in place of making one: `main` first,
/// then the lowest `wN`; none when every board window is on screen. From `(label,
/// visible)` pairs. Cmd+W on the last window only hides it, so Cmd+N used to open `w2`,
/// `w3`… beside a hidden `main`, each with no layout of its own (issue 16).
pub fn to_show(windows: &[(String, bool)]) -> Option<String> {
    let number = |l: &str| l.strip_prefix('w').and_then(|n| n.parse::<u32>().ok());
    windows
        .iter()
        .filter(|(l, visible)| !visible && is_board(l))
        .map(|(l, _)| l)
        .min_by_key(|l| (l.as_str() != MAIN, number(l)))
        .cloned()
}

/// A window's board address: `main`'s is the base itself; another names its label, and the
/// session it opens on when there is one.
pub fn window_url(base: &str, label: &str, session: Option<&str>) -> String {
    let mut url = base.to_string();
    if label != MAIN {
        url.push_str(&format!("&window={label}"));
    }
    if let Some(id) = session.filter(|s| is_session_id(s)) {
        url.push_str(&format!("&session={id}"));
    }
    url
}

/// A session id as Claude Code writes them (letters, digits, `-`): nothing else goes into
/// an address.
fn is_session_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// What closing a window does, given how many other board windows are on screen.
#[derive(Debug, PartialEq, Eq)]
pub enum Close {
    /// The last one on screen: hidden, the app stays in the tray.
    Hide,
    /// Another one is on screen: this one closes.
    Close,
}

/// Closing a window: hidden when it is the last on screen, closed otherwise.
pub fn close_action(others_visible: usize) -> Close {
    if others_visible == 0 {
        Close::Hide
    } else {
        Close::Close
    }
}

/// A board window: `main` and `wN`, not the web page panes' webviews.
pub fn is_board(label: &str) -> bool {
    label == MAIN
        || label
            .strip_prefix('w')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Build a board window on `url`, the way `main` has always been built.
pub fn build<R: Runtime, M: Manager<R>>(
    manager: &M,
    label: &str,
    url: &str,
) -> Result<WebviewWindow<R>, Box<dyn std::error::Error>> {
    Ok(
        WebviewWindowBuilder::new(manager, label, WebviewUrl::External(url.parse()?))
            .title("ccboard")
            .inner_size(1280.0, 800.0)
            .min_inner_size(480.0, 320.0)
            // no webview zoom hotkeys: on macOS they are a script that needs Tauri IPC,
            // which the board does not use; the board does Cmd+ / Cmd- itself (ui_scale)
            .build()?,
    )
}

/// Open another board window, on `session` when given. With no session, a hidden board
/// window is shown again before a new one is made (`to_show`). On the main thread.
pub fn open<R: Runtime>(app: &AppHandle<R>, session: Option<&str>) {
    let Some(base) = app.try_state::<BoardUrl>().map(|u| u.0.clone()) else {
        return;
    };
    if session.is_none() {
        let windows: Vec<(String, bool)> = app
            .webview_windows()
            .into_iter()
            .map(|(l, w)| (l, w.is_visible().unwrap_or(false)))
            .collect();
        if let Some(window) = to_show(&windows).and_then(|l| app.get_webview_window(&l)) {
            tracing::info!(label = window.label(), "a hidden window shown again");
            // as the tray's Open board does: a window that is also minimized comes up
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
            return;
        }
    }
    let labels: Vec<String> = app.webview_windows().into_keys().collect();
    let label = next_label(&labels);
    match build(app, &label, &window_url(&base, &label, session)) {
        Ok(window) => {
            let _ = window.set_focus();
        }
        Err(e) => tracing::warn!(error = %e, label, "a new window was not opened"),
    }
}

/// The window the menu bar and the tray act on: the one focused last while it is there,
/// else `main`, else any board window.
pub fn focused<R: Runtime>(app: &AppHandle<R>) -> Option<WebviewWindow<R>> {
    let last = app
        .try_state::<Focused>()
        .and_then(|f| f.0.lock().ok().map(|l| l.clone()));
    last.and_then(|l| app.get_webview_window(&l))
        .or_else(|| app.get_webview_window(MAIN))
        .or_else(|| {
            app.webview_windows()
                .into_iter()
                .find(|(l, _)| is_board(l))
                .map(|(_, w)| w)
        })
}

/// A board window was focused: the menu bar and the tray act on it from now on.
pub fn was_focused<R: Runtime>(app: &AppHandle<R>, label: &str) {
    if !is_board(label) {
        return;
    }
    if let Some(f) = app.try_state::<Focused>()
        && let Ok(mut l) = f.0.lock()
    {
        *l = label.to_string();
    }
}

/// The windows to open again at the next start (`windows.open`): the board windows on
/// screen, `main` left out (every start opens it). From `(label, visible)` pairs.
pub fn labels_to_save(windows: &[(String, bool)]) -> Vec<String> {
    let mut labels: Vec<String> = windows
        .iter()
        .filter(|(l, visible)| *visible && l != MAIN && is_board(l))
        .map(|(l, _)| l.clone())
        .collect();
    labels.sort();
    labels
}

/// The board windows on screen now, `main` left out: what `windows.open` keeps at quit.
pub fn on_screen<R: Runtime>(app: &AppHandle<R>) -> Vec<String> {
    let windows: Vec<(String, bool)> = app
        .webview_windows()
        .into_iter()
        .map(|(l, w)| (l, w.is_visible().unwrap_or(false)))
        .collect();
    labels_to_save(&windows)
}

/// How many board windows other than `label` are on screen.
pub fn others_visible<R: Runtime>(app: &AppHandle<R>, label: &str) -> usize {
    app.webview_windows()
        .iter()
        .filter(|(l, w)| l.as_str() != label && is_board(l) && w.is_visible().unwrap_or(false))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_window_takes_the_lowest_free_label() {
        assert_eq!(next_label(&["main"]), "w2");
        assert_eq!(next_label(&["main", "w3"]), "w2");
        assert_eq!(next_label(&["main", "w2", "w3"]), "w4");
        assert_eq!(next_label(&["main", "page-p1", "w2"]), "w3");
        // issue 39 (sweep 3, finding 3): `main` closed while another window was on
        // screen is gone; the next window is `main` again, with its layout
        assert_eq!(next_label(&["w2"]), "main");
        assert_eq!(next_label(&["w2", "page-p1", "w3"]), "main");
        assert_eq!(next_label::<&str>(&[]), "main");
    }

    #[test]
    fn a_window_s_address_names_its_label_and_session() {
        let base = "http://127.0.0.1:5/?token=t&follow=any&app=1";
        assert_eq!(window_url(base, "main", None), base);
        assert_eq!(window_url(base, "w2", None), format!("{base}&window=w2"));
        assert_eq!(
            window_url(base, "w3", Some("1b2c-3d")),
            format!("{base}&window=w3&session=1b2c-3d")
        );
        // nothing but an id goes into the address
        assert_eq!(
            window_url(base, "w2", Some("x&token=y")),
            format!("{base}&window=w2")
        );
    }

    #[test]
    fn the_last_window_on_screen_hides_the_others_close() {
        assert_eq!(close_action(0), Close::Hide);
        assert_eq!(close_action(1), Close::Close);
    }

    #[test]
    fn the_windows_kept_at_quit_are_the_visible_ones_but_main() {
        let w = |l: &str, v: bool| (l.to_string(), v);
        assert_eq!(
            labels_to_save(&[
                w("main", true),
                w("w3", true),
                w("w2", true),
                w("w4", false)
            ]),
            ["w2", "w3"]
        );
        assert!(labels_to_save(&[w("main", true), w("page-p1", true)]).is_empty());
    }

    #[test]
    fn new_window_shows_a_hidden_window_before_it_makes_one() {
        // issue 16: Cmd+W on the last window hides it; Cmd+N then brings it back
        let w = |l: &str, v: bool| (l.to_string(), v);
        assert_eq!(to_show(&[w("main", false)]), Some("main".into()));
        // `main` first, then the lowest number (w10 after w3)
        assert_eq!(
            to_show(&[w("w10", false), w("w3", false), w("main", false)]),
            Some("main".into())
        );
        assert_eq!(
            to_show(&[w("main", true), w("w10", false), w("w3", false)]),
            Some("w3".into())
        );
        // every board window on screen, or only a page's webview hidden: a new one
        assert_eq!(to_show(&[w("main", true), w("w2", true)]), None);
        assert_eq!(to_show(&[w("main", true), w("page-p1", false)]), None);
    }

    #[test]
    fn board_windows_are_main_and_w_numbers() {
        for l in ["main", "w2", "w10"] {
            assert!(is_board(l), "{l}");
        }
        for l in ["page-p1", "w", "wx", "settings"] {
            assert!(!is_board(l), "{l}");
        }
    }
}
