//! Cost and context: Claude Code's saved totals (`cost-state`), an estimate for the
//! messages since, the context size now with the compaction forecast, and tokens per
//! turn (port of the reference's `costs.py` and cost pane).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use serde_json::Value;

use super::{Delta, Slice, upsert};
use crate::model::{ContextKind, CostState, Event, EventBody, Usage};

/// Relative prices of the token kinds (input = 1), the same for every current model,
/// used only to spread a model's known cost: output 5×, cache read 0.1×, cache write 1.25×.
pub const WEIGHTS: [f64; 4] = [1.0, 5.0, 0.1, 1.25];
/// Context windows, smallest first. The `model` attachment's id says which one is in use
/// (`[1m]` at its end: the larger); without that attachment it is guessed from the size.
pub const CONTEXT_WINDOWS: [u64; 2] = [200_000, 1_000_000];
/// The end of a model id on the 1M window ("claude-opus-5-5[1m]").
const LARGE_WINDOW_SUFFIX: &str = "[1m]";
/// Share of the window at which Claude Code compacts on its own (unverified guess).
pub const AUTOCOMPACT_SHARE: f64 = 0.92;
/// Turns of context growth the forecast averages.
pub const FORECAST_TURNS: usize = 5;

/// Token counts per model: input, output, cache read, cache write.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TokenSums(HashMap<String, [u64; 4]>);

impl TokenSums {
    /// Add one message's usage.
    pub fn add(&mut self, u: &Usage) {
        let sums = self.0.entry(u.model.clone()).or_default();
        for (sum, n) in sums
            .iter_mut()
            .zip([u.input, u.output, u.cache_read, u.cache_create])
        {
            *sum = sum.saturating_add(n);
        }
    }

    /// True when nothing was added.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Dollars per weighted token of each model a saved total has a price for: its saved
/// cost over its saved tokens, weighted by [`WEIGHTS`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rates(HashMap<String, f64>);

impl Rates {
    /// The prices a saved total gives. A model with no cost or no tokens has none.
    pub fn of(state: &CostState) -> Self {
        let mut rates = HashMap::new();
        for (model, u) in &state.model_usage {
            let cost = u.get("costUSD").and_then(Value::as_f64).unwrap_or(0.0);
            let saved = [
                "inputTokens",
                "outputTokens",
                "cacheReadInputTokens",
                "cacheCreationInputTokens",
            ]
            .map(|k| u.get(k).and_then(Value::as_f64).unwrap_or(0.0));
            let units: f64 = saved.iter().zip(WEIGHTS).map(|(n, w)| n * w).sum();
            if cost > 0.0 && units > 0.0 {
                rates.insert(model.clone(), cost / units);
            }
        }
        Self(rates)
    }

    /// The cost of these tokens. Models without a price are skipped.
    pub fn cost(&self, usage: &TokenSums) -> f64 {
        let mut total = 0.0;
        for (model, tokens) in &usage.0 {
            if let Some(rate) = self.0.get(model) {
                let weighted: f64 = tokens.iter().zip(WEIGHTS).map(|(n, w)| *n as f64 * w).sum();
                total += rate * weighted;
            }
        }
        total
    }

    /// The tokens of models without a price, of every kind: what [`Rates::cost`] skips.
    pub fn unpriced(&self, usage: &TokenSums) -> u64 {
        usage
            .0
            .iter()
            .filter(|(model, _)| !self.0.contains_key(*model))
            .flat_map(|(_, tokens)| tokens)
            .fold(0, |sum, n| sum.saturating_add(*n))
    }

    /// The cost of a turn's tokens: none when it has no tokens, or when some are of a
    /// model without a price (a part of the cost would read as the whole, and $0.00 as
    /// free).
    pub fn turn_cost(&self, usage: &TokenSums) -> Option<f64> {
        (!usage.is_empty() && self.unpriced(usage) == 0).then(|| self.cost(usage))
    }

    /// True when `newer` prices a model these do not, no longer prices one they do, or
    /// prices one at least `share` (0.005: half a percent) away from here.
    pub fn moved(&self, newer: &Rates, share: f64) -> bool {
        self.0.len() != newer.0.len()
            || self.0.iter().any(|(model, old)| {
                newer
                    .0
                    .get(model)
                    .is_none_or(|new| (new - old).abs() >= share * old)
            })
    }
}

/// The cost of these tokens at each model's own price so far (its saved cost over its
/// weighted tokens). Models not in the saved total are skipped.
pub fn since_saved(state: &CostState, usage: &TokenSums) -> f64 {
    Rates::of(state).cost(usage)
}

/// Turns left before auto-compaction at the recent growth rate; `sizes` are the
/// context sizes at the end of each turn, oldest first. None when it cannot tell.
pub fn turns_to_compact(sizes: &[u64], window: u64) -> Option<u64> {
    let recent = &sizes[sizes.len().saturating_sub(FORECAST_TURNS)..];
    if recent.len() < 2 {
        return None;
    }
    let growth: Vec<u64> = recent
        .windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| w[1] - w[0])
        .collect();
    if growth.is_empty() {
        return None;
    }
    let rate = growth.iter().map(|g| *g as f64).sum::<f64>() / growth.len() as f64;
    let left = (AUTOCOMPACT_SHARE * window as f64 - *recent.last()? as f64) / rate;
    Some(left.max(0.0).floor() as u64)
}

/// Tokens of one turn.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TurnTokens {
    /// Input tokens.
    pub input: u64,
    /// Output tokens.
    pub output: u64,
    /// Cache reads.
    pub cache_read: u64,
    /// Cache writes.
    pub cache_create: u64,
    /// API messages.
    pub calls: u64,
}

/// The key of the delta that carries every field of the slice but `per_turn`; a turn's
/// entry of `per_turn` goes under its number.
pub const TOTALS_KEY: &str = "totals";

/// What an event changed in the slice.
enum Changed {
    /// Fields other than `per_turn`.
    Totals,
    /// This turn's tokens, and with them the totals.
    Turn(u32),
}

/// The slice without `per_turn`: what a [`TOTALS_KEY`] delta carries. The same fields,
/// names and order as [`Cost`] (a test compares the two).
#[derive(Serialize)]
struct Totals<'a> {
    saved: &'a Option<CostState>,
    since_saved: f64,
    total_usd: f64,
    context: u64,
    window: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    known_window: Option<u64>,
    context_share: f64,
    turns_to_compact: Option<u64>,
    #[serde(skip_serializing_if = "is_zero")]
    unpriced_tokens: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// The cost slice.
#[derive(Debug, Default, Serialize)]
pub struct Cost {
    /// Claude Code's latest saved totals.
    pub saved: Option<CostState>,
    /// Estimated cost of the messages after the saved total.
    pub since_saved: f64,
    /// Saved total plus the estimate.
    pub total_usd: f64,
    /// Context tokens now (the newest message's input and cache).
    pub context: u64,
    /// The context window: the known one, or the one assumed from the context's size.
    pub window: u64,
    /// The window the `model` attachment's id says (issue 3); absent when the log has
    /// none, and `window` is then a guess.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_window: Option<u64>,
    /// Context share of the window, 0 to 1.
    pub context_share: f64,
    /// Turns left before auto-compaction, when it can be told.
    pub turns_to_compact: Option<u64>,
    /// Tokens since the saved total of models it has no price for: they are in neither
    /// `since_saved` nor `total_usd`. Absent when 0.
    #[serde(skip_serializing_if = "is_zero")]
    pub unpriced_tokens: u64,
    /// Tokens per turn.
    pub per_turn: BTreeMap<u32, TurnTokens>,
    #[serde(skip)]
    unsaved: TokenSums,
    #[serde(skip)]
    ctx_at_turn: BTreeMap<u32, u64>,
}

impl Cost {
    fn usage(&mut self, turn: u32, sidechain: bool, u: &Usage) {
        self.unsaved.add(u);
        let context = u
            .cache_read
            .saturating_add(u.cache_create)
            .saturating_add(u.input);
        // a line with no input at all is no API message (a made-up answer): it says
        // nothing of the context, and 0 would empty the gauge (the log-parsing sweep)
        if !sidechain && context > 0 {
            self.context = context;
            self.ctx_at_turn.insert(turn, self.context);
        }
        let t = self.per_turn.entry(turn).or_default();
        // a line may say any number: the sums stop at the largest (the log-parsing sweep)
        t.input = t.input.saturating_add(u.input);
        t.output = t.output.saturating_add(u.output);
        t.cache_read = t.cache_read.saturating_add(u.cache_read);
        t.cache_create = t.cache_create.saturating_add(u.cache_create);
        t.calls += 1;
    }

    fn recompute(&mut self) {
        let saved = self.saved.as_ref().map_or(0.0, |s| s.total_usd);
        let rates = self.saved.as_ref().map(Rates::of);
        self.since_saved = rates.as_ref().map_or(0.0, |r| r.cost(&self.unsaved));
        self.unpriced_tokens = rates.as_ref().map_or(0, |r| r.unpriced(&self.unsaved));
        self.total_usd = saved + self.since_saved;
        // the window the model's id says, unless the context is already larger than it
        // (then the size is the better witness); with no id, the guess from the size
        let by_size = CONTEXT_WINDOWS
            .iter()
            .copied()
            .find(|w| self.context <= *w)
            .unwrap_or(CONTEXT_WINDOWS[1]);
        self.window = self.known_window.map_or(by_size, |w| w.max(by_size));
        self.context_share = self.context as f64 / self.window as f64;
        // the forecast reads the newest turns only: never every turn on every message
        let mut sizes: Vec<u64> = self
            .ctx_at_turn
            .values()
            .rev()
            .take(FORECAST_TURNS)
            .copied()
            .collect();
        sizes.reverse();
        self.turns_to_compact = turns_to_compact(&sizes, self.window);
    }

    /// Take one event in; say what it changed, if anything.
    fn take(&mut self, event: &Event) -> Option<Changed> {
        let changed = match &event.body {
            EventBody::CostState(c) => {
                self.saved = Some(c.clone());
                self.unsaved = TokenSums::default();
                Changed::Totals
            }
            EventBody::Usage(u) => {
                self.usage(event.turn, event.sidechain, u);
                Changed::Turn(event.turn)
            }
            EventBody::ContextInfo(c) if c.kind == ContextKind::Model => {
                let large = c.text.to_ascii_lowercase().ends_with(LARGE_WINDOW_SUFFIX);
                self.known_window = Some(CONTEXT_WINDOWS[usize::from(large)]);
                Changed::Totals
            }
            EventBody::Compaction(_) => {
                self.ctx_at_turn.clear(); // the gauge drops; the forecast starts over
                self.context = 0;
                Changed::Totals
            }
            _ => return None,
        };
        self.recompute();
        Some(changed)
    }

    fn totals(&self) -> Totals<'_> {
        Totals {
            saved: &self.saved,
            since_saved: self.since_saved,
            total_usd: self.total_usd,
            context: self.context,
            window: self.window,
            known_window: self.known_window,
            context_share: self.context_share,
            turns_to_compact: self.turns_to_compact,
            unpriced_tokens: self.unpriced_tokens,
        }
    }
}

impl Slice for Cost {
    const NAME: &'static str = "cost";

    /// What changed and nothing else: the totals, and the one turn a message added
    /// tokens to. Never every turn: the slice was sent whole on every API message, 145 KB
    /// each after 2,000 turns, and building it made reading a long log quadratic.
    fn apply(&mut self, event: &Event) -> Vec<Delta> {
        let Some(changed) = self.take(event) else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(2);
        if let Changed::Turn(turn) = changed
            && let Some(tokens) = self.per_turn.get(&turn)
        {
            out.push(upsert(Self::NAME, turn, tokens));
        }
        out.push(upsert(Self::NAME, TOTALS_KEY, &self.totals()));
        out
    }

    fn absorb(&mut self, event: &Event) {
        self.take(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn usage(model: &str, input: u64, output: u64, cache_read: u64) -> Usage {
        Usage {
            model: model.into(),
            input,
            output,
            cache_read,
            cache_create: 0,
        }
    }

    #[test]
    fn estimate_since_the_last_saved_total() {
        // a model that cost $10 for 1M input-weighted units: $0.00001 per unit
        let state = CostState {
            total_usd: 10.0,
            model_usage: serde_json::Map::from_iter([(
                "m".to_string(),
                json!({"inputTokens": 0, "outputTokens": 200_000, "costUSD": 10.0}),
            )]),
            ..CostState::default()
        };
        let mut later = TokenSums::default();
        later.add(&usage("m", 100, 1_000, 10_000));
        // 100 + 5*1000 + 0.1*10000 = 6100 units -> $0.061
        assert!((since_saved(&state, &later) - 0.061).abs() < 1e-9);
        let mut other = TokenSums::default();
        other.add(&usage("other", 0, 1_000, 0));
        assert_eq!(since_saved(&state, &other), 0.0, "unknown model: skipped");
        let rates = Rates::of(&state);
        assert_eq!((rates.unpriced(&later), rates.unpriced(&other)), (0, 1_000));
        assert_eq!(rates.turn_cost(&other), None, "and its turn has no cost");
        assert_eq!(rates.turn_cost(&TokenSums::default()), None);
        assert!((rates.turn_cost(&later).unwrap() - 0.061).abs() < 1e-9);
    }

    #[test]
    fn forecast() {
        let window = 200_000; // threshold 184,000
        assert_eq!(
            turns_to_compact(&[100_000, 110_000, 120_000, 130_000], window),
            Some(5)
        );
        assert_eq!(
            turns_to_compact(&[100_000], window),
            None,
            "one turn: no rate yet"
        );
        assert_eq!(
            turns_to_compact(&[120_000, 110_000], window),
            None,
            "not growing"
        );
        assert_eq!(
            turns_to_compact(&[150_000, 190_000], window),
            Some(0),
            "past the threshold"
        );
        // the 1M window (review STA-17): threshold 920,000
        let big = CONTEXT_WINDOWS[1];
        assert_eq!(
            turns_to_compact(&[600_000, 700_000], big),
            Some(2),
            "(920,000 - 700,000) / 100,000"
        );
        assert_eq!(
            turns_to_compact(&[1_000_000, 1_100_000], big),
            Some(0),
            "past the largest window: now"
        );
    }
}
