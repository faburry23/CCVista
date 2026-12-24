//! Help → Turn on / Turn off Claude Code's to-do tools… (issue 9; the owner, 2026-12-15
//! and 2026-12-22). Claude Code has its to-do tools on every model only with
//! `CLAUDE_CODE_ENABLE_TODO_TOOLS=1`; without them the To-dos pane has nothing to show.
//! This item writes that one line into Claude Code's own `settings.json` `env`, or takes
//! it out again: after showing the change and a yes, atomically, the file read again
//! after the yes. It is the second write under Claude Code's folder CCVista makes, after
//! the hook's, and like it never happens unasked. A value the user set themselves, or a
//! file of another shape, is left as it is and said so.

use std::path::Path;

use ccvista_core::hook_setup::{self, TODO_VAR, TodoTools};
use tauri::menu::MenuItem;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

use crate::hook_menu::{notify, read_at, settings_path, write_at};

/// The menu item's id (an app-side item: no hash).
pub const ID: &str = "menu:todo-tools";

/// The item's label for what the settings file says.
fn label(state: &TodoTools) -> &'static str {
    match state {
        TodoTools::On => "Turn off Claude Code's to-do tools…",
        TodoTools::Unset | TodoTools::Other(_) => "Turn on Claude Code's to-do tools…",
    }
}

fn current() -> TodoTools {
    read_at(&settings_path())
        .map(|v| hook_setup::todo_tools(&v))
        .unwrap_or(TodoTools::Unset)
}

/// The item, kept to change its label after a change.
struct Item<R: Runtime>(MenuItem<R>);

/// The menu item, labelled for the state read now.
pub fn item<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<MenuItem<R>> {
    let item = MenuItem::with_id(app, ID, label(&current()), true, None::<&str>)?;
    app.manage(Item(item.clone()));
    Ok(item)
}

fn refresh<R: Runtime>(app: &AppHandle<R>) {
    if let Some(item) = app.try_state::<Item<R>>()
        && let Err(e) = item.0.set_text(label(&current()))
    {
        tracing::warn!(error = %e, "to-do tools menu: label not changed");
    }
}

/// Read, change and write the settings file at `path`; the notification's text. Nothing
/// is written when nothing would change or the change is refused.
fn apply(path: &Path, on: bool) -> Result<&'static str, String> {
    let settings = read_at(path)?;
    let next = hook_setup::set_todo_tools(settings.clone(), on)?;
    if next != settings {
        write_at(path, &next)?;
    }
    Ok(if on {
        "Claude Code's to-do tools are on for its next sessions"
    } else {
        "Claude Code's to-do tools setting is removed"
    })
}

/// What the question says before the file is changed.
fn question(on: bool, path: &Path) -> String {
    if on {
        format!(
            "This adds one line to Claude Code's settings ({}):\n\n\
             \"env\": {{ \"{TODO_VAR}\": \"1\" }}\n\n\
             Claude Code then has its to-do tools in every new session (Claude Code \
             2.1.233 or later), and the To-dos pane shows the list. Nothing else is \
             changed, and this item takes the line out again.",
            path.display()
        )
    } else {
        format!(
            "This takes {TODO_VAR} out of Claude Code's settings ({}). Nothing else is \
             changed.",
            path.display()
        )
    }
}

/// The item was clicked: show the change, ask, then change the file.
pub fn act<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    let on = match current() {
        TodoTools::On => false,
        TodoTools::Unset => true,
        // the user's own value: said, not asked about
        TodoTools::Other(theirs) => {
            notify(
                &app,
                &format!(
                    "{TODO_VAR} is already set to {theirs} in Claude Code's settings; \
                     nothing changed"
                ),
            );
            return;
        }
    };
    let path = settings_path();
    let asker = app.clone();
    asker
        .dialog()
        .message(question(on, &path))
        .title(if on {
            "Turn on Claude Code's to-do tools?"
        } else {
            "Turn off Claude Code's to-do tools?"
        })
        .buttons(MessageDialogButtons::YesNo)
        .show(move |yes| {
            if !yes {
                return;
            }
            // the file work off the main thread, as the hook's; then the label follows
            std::thread::spawn(move || {
                match apply(&settings_path(), on) {
                    Ok(done) => notify(&app, done),
                    Err(e) => notify(&app, &e),
                }
                refresh(&app);
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ccvista-todo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn read(path: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn the_label_follows_the_setting() {
        assert_eq!(
            label(&TodoTools::Unset),
            "Turn on Claude Code's to-do tools…"
        );
        assert_eq!(label(&TodoTools::On), "Turn off Claude Code's to-do tools…");
        assert_eq!(
            label(&TodoTools::Other("\"0\"".into())),
            "Turn on Claude Code's to-do tools…"
        );
    }

    #[test]
    fn on_writes_the_one_line_and_off_takes_it_out_again() {
        let dir = temp("on-off");
        let path = dir.join("settings.json");
        // no file yet: one is made with the line alone
        assert!(apply(&path, true).is_ok());
        assert_eq!(read(&path), json!({"env": {TODO_VAR: "1"}}));
        // the user's own settings stay, both ways
        std::fs::write(&path, r#"{"model": "x", "env": {"FOO": "bar"}}"#).unwrap();
        assert!(apply(&path, true).is_ok());
        assert_eq!(
            read(&path),
            json!({"model": "x", "env": {"FOO": "bar", TODO_VAR: "1"}})
        );
        assert!(apply(&path, false).is_ok());
        assert_eq!(read(&path), json!({"model": "x", "env": {"FOO": "bar"}}));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_the_user_wrote_is_left_byte_for_byte() {
        let dir = temp("refused");
        let path = dir.join("settings.json");
        for theirs in [
            r#"{"env": {"CLAUDE_CODE_ENABLE_TODO_TOOLS": "0"}}"#,
            r#"{"env": ["mine"]}"#,
            r#"["mine"]"#,
            "not json",
        ] {
            std::fs::write(&path, theirs).unwrap();
            let said = apply(&path, true).unwrap_err();
            assert!(said.contains("nothing changed"), "{said}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs);
        }
        // off with nothing set: no write at all (the file keeps its own formatting)
        let plain = "{\"model\":\"x\"}";
        std::fs::write(&path, plain).unwrap();
        assert!(apply(&path, false).is_ok());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), plain);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_question_shows_the_exact_line_and_the_file() {
        let q = question(true, Path::new("/home/me/.claude/settings.json"));
        assert!(q.contains(r#""env": { "CLAUDE_CODE_ENABLE_TODO_TOOLS": "1" }"#));
        assert!(q.contains("/home/me/.claude/settings.json"));
        assert!(question(false, Path::new("/x")).contains("CLAUDE_CODE_ENABLE_TODO_TOOLS"));
    }
}
