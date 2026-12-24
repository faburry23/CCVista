//! Settings and layouts as a file (phase 9.5b): `{"ccvista": 1, "settings": {...},
//! "layouts": {name: tree}}`, to carry them to another machine or a fresh data folder.
//! Every setting except a user pane's own (`pane:<id>`), the panes' cleared entries
//! (`ack:…`, one session's) and the games' best scores, and
//! every saved layout, `last` included. Importing merges: settings key by key, layouts by
//! name.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde_json::{Value, json};

use super::{layouts, settings};

/// The file's version.
pub const VERSION: u64 = 1;

/// Whether a setting travels in the file.
pub fn kept(key: &str) -> bool {
    !key.starts_with("pane:")
        && !key.starts_with("ack:")
        && !(key.starts_with("games.") && key.ends_with(".best"))
        // this machine's windows (owner's note 10), not a setting to carry (changes.md B13)
        && key != "windows.open"
}

/// The file for this database.
pub fn export(conn: &Connection) -> rusqlite::Result<Value> {
    let values: BTreeMap<String, Value> = settings::get_all(conn)?
        .into_iter()
        .filter(|(k, _)| kept(k))
        .collect();
    let mut trees = serde_json::Map::new();
    for name in layouts::list(conn)? {
        if let Some(tree) = layouts::get(conn, &name)? {
            trees.insert(name, tree);
        }
    }
    Ok(json!({"ccvista": VERSION, "settings": values, "layouts": trees}))
}

/// What an import would change: the settings whose value differs (key, now, new) and the
/// layouts it adds or replaces (name, replaced).
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// (key, the value now, the file's).
    pub settings: Vec<(String, Option<Value>, Value)>,
    /// (name, whether one of that name is replaced).
    pub layouts: Vec<(String, bool)>,
}

impl Plan {
    /// Nothing would change.
    pub fn is_empty(&self) -> bool {
        self.settings.is_empty() && self.layouts.is_empty()
    }
}

/// What importing `file` would change; an error when it is not a CCVista file, or when
/// a setting it would write is for a rule that does not exist.
pub fn plan(conn: &Connection, file: &Value) -> Result<Plan, String> {
    // a file exported before 2026-12-24 has the app's old name as its key
    let marked = file
        .get("ccvista")
        .or_else(|| file.get(crate::legacy::NAME));
    if marked.and_then(Value::as_u64) != Some(VERSION) {
        return Err("not a CCVista settings file (no \"ccvista\": 1)".into());
    }
    let now = settings::get_all(conn).map_err(|e| e.to_string())?;
    let names = layouts::list(conn).map_err(|e| e.to_string())?;
    let mut out = Plan::default();
    if let Some(values) = file.get("settings").and_then(Value::as_object) {
        for (k, v) in values.iter().filter(|(k, _)| kept(k)) {
            if now.get(k) != Some(v) {
                // as the hub's `settings_put` refuses it (issue 38)
                if crate::watch::risk::unknown_rule(k) {
                    return Err(format!("{k}: no built-in rule has that name"));
                }
                out.settings
                    .push((k.clone(), now.get(k).cloned(), v.clone()));
            }
        }
    }
    if let Some(trees) = file.get("layouts").and_then(Value::as_object) {
        for (name, tree) in trees {
            let same = layouts::get(conn, name).ok().flatten().as_ref() == Some(tree);
            if !same {
                out.layouts.push((name.clone(), names.contains(name)));
            }
        }
    }
    Ok(out)
}

/// Import `file`: what `plan` lists is written.
pub fn import(conn: &Connection, file: &Value) -> Result<Plan, String> {
    let plan = plan(conn, file)?;
    let values: BTreeMap<String, Value> = plan
        .settings
        .iter()
        .map(|(k, _, v)| (k.clone(), v.clone()))
        .collect();
    if !values.is_empty() {
        settings::put(conn, &values).map_err(|e| e.to_string())?;
    }
    for (name, _) in &plan.layouts {
        if let Some(tree) = file["layouts"].get(name) {
            layouts::put(conn, name, tree).map_err(|e| e.to_string())?;
        }
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::kept;

    #[test]
    fn a_machines_own_settings_stay_out_of_the_file() {
        // changes.md B13: `windows.open` is this machine's windows, not a setting to carry
        for key in [
            "pane:letters",
            "ack:errors:s1",
            "games.snake.best",
            "windows.open",
        ] {
            assert!(!kept(key), "{key}");
        }
        for key in [
            "theme",
            "follow.pin",
            "follow.pin:w2",
            "notify.danger",
            "keys",
        ] {
            assert!(kept(key), "{key}");
        }
    }
}
