//! Watchers: they read events and return findings (PLAN 7.4). The follower runs them on
//! every batch and appends their findings to the event stream, so every pane, export
//! and status sees the same findings. Nothing here acts on Claude.

pub mod claims;
pub mod loops;
pub mod risk;
pub mod rules;
pub mod secrets;
pub mod shell;

use crate::model::Event;

/// The watchers, run in this order.
#[derive(Debug, Default)]
pub struct Watchers {
    /// Dangerous commands.
    pub risk: risk::RiskWatch,
    /// Secrets in the log.
    pub secrets: secrets::SecretsWatch,
    /// Unverified claims.
    pub claims: claims::ClaimsWatch,
    /// Going round in circles (phase 9.2e).
    pub loops: loops::LoopsWatch,
    /// The secrets, claims and loops watchers on or off (owner's note 7).
    pub on: Switches,
}

/// Which of the secrets, claims and loops watchers run (owner's note 7); all on by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switches {
    /// `secrets.enabled`.
    pub secrets: bool,
    /// `claims.enabled`.
    pub claims: bool,
    /// `loops.enabled`.
    pub loops: bool,
}

impl Default for Switches {
    fn default() -> Self {
        Self {
            secrets: true,
            claims: true,
            loops: true,
        }
    }
}

/// What the settings change of the watchers (owner's note 7): the risk rules and the
/// other watchers' switches.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchConfig {
    /// The risk rules' changes.
    pub rules: risk::RuleOverrides,
    /// The other watchers on or off.
    pub on: Switches,
}

/// The settings keys of the watchers' switches.
pub const SWITCH_KEYS: [&str; 3] = ["secrets.enabled", "claims.enabled", "loops.enabled"];

impl WatchConfig {
    /// From the settings: the `rules.` keys and [`SWITCH_KEYS`]; a switch is off only when
    /// set to false.
    pub fn from_settings(values: &std::collections::BTreeMap<String, serde_json::Value>) -> Self {
        let on = |key: &str| values.get(key).and_then(serde_json::Value::as_bool) != Some(false);
        Self {
            rules: risk::RuleOverrides::from_settings(values),
            on: Switches {
                secrets: on(SWITCH_KEYS[0]),
                claims: on(SWITCH_KEYS[1]),
                loops: on(SWITCH_KEYS[2]),
            },
        }
    }

    /// Whether a settings key is one of these.
    pub fn is_key(key: &str) -> bool {
        key.starts_with("rules.") || SWITCH_KEYS.contains(&key)
    }
}

impl Watchers {
    /// Watchers whose risk watcher also reads the user's rules in `app_dir` (step 6.1).
    pub fn with_rules(app_dir: &std::path::Path) -> Self {
        let mut w = Self::default();
        w.risk.rules = Some(app_dir.join(rules::FILE));
        w
    }

    /// The settings' changes (owner's note 7), for the events fed from now on.
    pub fn configure(&mut self, config: &WatchConfig) {
        self.risk.set_overrides(config.rules.clone());
        self.on = config.on;
    }

    /// Finding events for these events; `project` is the session's folder. A watcher
    /// switched off does not see them.
    pub fn feed(&mut self, events: &[Event], project: Option<&str>) -> Vec<Event> {
        let mut out = self.risk.feed(events, project);
        if self.on.secrets {
            out.extend(self.secrets.feed(events));
        }
        if self.on.claims {
            out.extend(self.claims.feed(events));
        }
        if self.on.loops {
            out.extend(self.loops.feed(events));
        }
        out
    }
}
