//! Which notifications to show (PLAN 3.7, additions.md 2.2): Claude needs approval, Claude
//! asks a question, Claude finished, and a finding (danger or secret). The text is the
//! state, the pane name and the project folder's name (step 6.3), never anything from the
//! session. One notification per event:
//! never twice for the same call, question or turn; none during a replay (the hub's rule).
//! The desktop app also skips them while its window is visible and focused.

use std::collections::{HashSet, VecDeque};

use crate::follow::LiveState;
use crate::model::{Event, EventBody, FindingKind, FindingLevel};

/// The four kinds, with the setting that turns each off (PLAN 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A permission prompt is open.
    Approval,
    /// Claude asks a question (AskUserQuestion).
    Question,
    /// Claude stopped working: your turn.
    Finished,
    /// The watchers found a dangerous command or a secret.
    Finding,
    /// Claude has been waiting for you for a while (phase 9.2a, `notify.idle_minutes`).
    Idle,
    /// A background task finished or failed (phase 9.2b).
    Task,
    /// What was held during quiet hours, in one notice (phase 9.2d).
    Away,
    /// A day's or a week's spend passed its limit (phase 9.10b).
    Budget,
    /// The context passed a share of the window (phase 9.11).
    Compaction,
}

impl Kind {
    /// The webhook's name for it (step 6.2).
    pub fn event(self) -> &'static str {
        match self {
            Kind::Approval => "approval",
            Kind::Question => "question",
            Kind::Finished => "finished",
            Kind::Finding => "finding",
            Kind::Idle => "idle",
            Kind::Task => "task",
            Kind::Away => "away",
            Kind::Budget => "budget",
            Kind::Compaction => "compaction",
        }
    }

    /// The setting that turns this kind off.
    pub fn setting(self) -> &'static str {
        match self {
            Kind::Approval => "notify.approval",
            Kind::Question => "notify.question",
            Kind::Finished => "notify.finished",
            // a dangerous command's; a secret's is `notify.secret` (Notice::setting)
            Kind::Finding => "notify.danger",
            // a number of minutes, 0 for off: the hub reads it before asking
            Kind::Idle => IDLE_MINUTES,
            Kind::Task => "notify.task",
            // never a bool: the summary goes whenever something was held
            Kind::Away => QUIET_FROM,
            Kind::Budget => "notify.budget",
            Kind::Compaction => "notify.compaction",
        }
    }
}

/// Quiet hours' settings: local "HH:MM", empty for off (phase 9.2d).
pub const QUIET_FROM: &str = "notify.quiet_from";
/// See [`QUIET_FROM`].
pub const QUIET_TO: &str = "notify.quiet_to";

/// Quiet hours: from one local minute of the day to another, across midnight when the
/// start is later than the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quiet {
    from: u32,
    to: u32,
}

impl Quiet {
    /// From the two settings; None when either is empty or not `HH:MM`, or they are equal.
    pub fn parse(from: &str, to: &str) -> Option<Self> {
        let minute = |t: &str| {
            let (h, m) = t.trim().split_once(':')?;
            let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
            (h < 24 && m < 60).then_some(h * 60 + m)
        };
        let (from, to) = (minute(from)?, minute(to)?);
        (from != to).then_some(Self { from, to })
    }

    /// Whether a local minute of the day (0..1440) is inside.
    pub fn contains(self, minute: u32) -> bool {
        if self.from < self.to {
            (self.from..self.to).contains(&minute)
        } else {
            minute >= self.from || minute < self.to
        }
    }
}

/// The sound's setting (step 6.3): `"default"` (the default) for the system's notification
/// sound, `"none"` for silent ones. One switch for every kind.
pub const SOUND: &str = "notify.sound";

/// Whether notifications sound, from the setting's value: not when it is `"none"`; an
/// unset or unknown value is the default.
pub fn sound(value: Option<&serde_json::Value>) -> bool {
    value.and_then(serde_json::Value::as_str) != Some("none")
}

/// The idle reminder's setting: minutes, 0 (the default) for off.
pub const IDLE_MINUTES: &str = "notify.idle_minutes";

/// One notification: what kind, its two lines, and the turn it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// What kind.
    pub kind: Kind,
    /// The title ("Claude needs your approval").
    pub title: String,
    /// The body: the state and the pane name only.
    pub body: String,
    /// The turn it is about.
    pub turn: u32,
    /// For a finding: `danger` or `secret`.
    pub finding: Option<&'static str>,
}

impl Notice {
    /// The setting that turns this notice off: its kind's, and for a finding its own
    /// (`notify.danger`, `notify.secret`; owner's note 7).
    pub fn setting(&self) -> &'static str {
        match (self.kind, self.finding) {
            (Kind::Finding, Some("secret")) => "notify.secret",
            (kind, _) => kind.setting(),
        }
    }

    /// The notice with the project folder's name after its title ("Claude needs your
    /// approval · demo"), so two sessions' notices are told apart (step 6.3); as it is when
    /// the folder is not known (""). The folder's name only: never its path, never
    /// anything from the session.
    pub fn named(mut self, project: &str) -> Self {
        if !project.is_empty() {
            self.title = format!("{} · {project}", self.title);
        }
        self
    }
}

fn notice(kind: Kind, title: &str, body: &str, turn: u32) -> Notice {
    Notice {
        kind,
        title: title.into(),
        body: body.into(),
        turn,
        finding: None,
    }
}

/// "While you were away: 2 turns finished, 1 question".
fn away(held: &[Notice]) -> Notice {
    let count = |k: Kind| held.iter().filter(|n| n.kind == k).count();
    let parts: Vec<String> = [
        (Kind::Finished, "turn finished", "turns finished"),
        (Kind::Question, "question", "questions"),
        (Kind::Approval, "approval", "approvals"),
        (Kind::Task, "background task", "background tasks"),
        (Kind::Idle, "reminder", "reminders"),
        (Kind::Budget, "budget alert", "budget alerts"),
        (Kind::Compaction, "context warning", "context warnings"),
    ]
    .into_iter()
    .filter_map(|(k, one, many)| match count(k) {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {many}")),
    })
    .collect();
    let turn = held.last().map_or(0, |n| n.turn);
    notice(Kind::Away, "While you were away", &parts.join(", "), turn)
}

fn found(what: &'static str, body: &str, turn: u32) -> Notice {
    Notice {
        finding: Some(what),
        ..notice(Kind::Finding, "CCVista found something", body, turn)
    }
}

/// The notifications of one followed session.
///
/// A danger finding about a call that has no result yet is held: if a permission prompt
/// opens for that call, the approval notification says it is dangerous and the finding
/// sends nothing more (one notification per call, additions.md 2.2); otherwise the
/// finding is sent when the call's result arrives. A finding about a call whose result
/// came already is sent at once: the watchers append findings after the events they come
/// from, so a fast command arrives as call, result, finding (review.md B.17).
#[derive(Debug, Default)]
pub struct Notifier {
    state: Option<LiveState>,
    sent: HashSet<String>,
    held: Vec<(String, u32)>,
    /// The open prompt an approval notice went out for: when its wait began (`since`),
    /// and whether a notice for it said the danger. One notice for one prompt (step 6.3).
    prompt: Option<(i64, bool)>,
    /// Notices held during quiet hours (phase 9.2d).
    away: Vec<Notice>,
    /// The context warning was given and the share has not fallen back since (9.11).
    context_warned: bool,
    /// The newest calls that have their result, at most [`FINISHED_MAX`].
    finished: VecDeque<String>,
}

/// How many finished call ids the notifier remembers: a finding comes in the same poll as
/// its call's result or soon after, never hundreds of calls later.
const FINISHED_MAX: usize = 256;

const DANGER: &str = "A dangerous command (errors pane)";

impl Notifier {
    fn once(&mut self, key: String) -> bool {
        self.sent.insert(key)
    }

    /// The live state is `state`. `call`: the newest call without a result, when there is
    /// one (what makes a prompt or question unique); `since`: when the state started, for
    /// a prompt without a call, and what tells one open prompt from the next.
    ///
    /// One approval notice for one open prompt (step 6.3; owner, 2026-12-22): while
    /// `since` is the same, a second notice goes out only when it adds the danger (the
    /// prompt was seen before its dangerous call's line), and none after one that said
    /// it: the newest call without a result changes while a prompt is open (its call's
    /// line comes late, or another call's line is logged), and each was a notice of its
    /// own. A call passed over this way is not marked as posted and its held finding
    /// stays held, so a prompt of its own later, or its result, still says it. Without a
    /// `since` the prompt cannot be told from the next: once per call, as before.
    pub fn status(
        &mut self,
        state: LiveState,
        call: Option<&str>,
        since: Option<i64>,
        turn: u32,
    ) -> Option<Notice> {
        let before = self.state.replace(state);
        // a prompt or question for another call is new even in the same state: each is
        // posted once by its key (review PRO-13)
        let asking = matches!(state, LiveState::NeedsApproval | LiveState::NeedsInput);
        if before == Some(state) && !asking {
            return None;
        }
        let key = call.map_or_else(|| format!("at:{}", since.unwrap_or(0)), str::to_string);
        match state {
            LiveState::NeedsApproval => {
                let held = self.held.iter().position(|(id, _)| *id == key);
                let danger = held.is_some();
                let said = self.prompt.filter(|(at, _)| Some(*at) == since);
                if said.is_some_and(|(_, said_danger)| said_danger || !danger)
                    || !self.once(format!("call:{key}"))
                {
                    return None;
                }
                if let Some(i) = held {
                    self.held.remove(i);
                }
                self.prompt = since.map(|at| (at, danger));
                let body = if danger {
                    "Needs approval · a dangerous command (commands pane)"
                } else {
                    "Needs approval (questions pane)"
                };
                Some(notice(
                    Kind::Approval,
                    "Claude needs your approval",
                    body,
                    turn,
                ))
            }
            LiveState::NeedsInput if self.once(format!("question:{key}")) => Some(notice(
                Kind::Question,
                "Claude asks a question",
                "Needs input (questions pane)",
                turn,
            )),
            LiveState::YourTurn
                if before == Some(LiveState::Working)
                    && self.once(format!("finished:{turn}:{key}")) =>
            {
                Some(notice(
                    Kind::Finished,
                    "Claude finished",
                    "Your turn (messages pane)",
                    turn,
                ))
            }
            _ => None,
        }
    }

    /// Quiet hours (phase 9.2d): what to show now. Inside the window every notice but a
    /// finding (safety goes through) is held; outside it, what was held comes back as one
    /// "While you were away" notice with the counts per kind, never their content.
    /// `minute` is the local minute of the day, given by the caller.
    pub fn quiet(
        &mut self,
        notices: Vec<Notice>,
        quiet: Option<Quiet>,
        minute: u32,
    ) -> Vec<Notice> {
        if quiet.is_some_and(|q| q.contains(minute)) {
            let (now, later): (Vec<_>, Vec<_>) =
                notices.into_iter().partition(|n| n.kind == Kind::Finding);
            self.away.extend(later);
            return now;
        }
        let mut out = Vec::new();
        if !self.away.is_empty() {
            out.push(away(&std::mem::take(&mut self.away)));
        }
        out.extend(notices);
        out
    }

    /// Nobody follows the session any more: the state it was last seen in is forgotten,
    /// so what it does meanwhile is the past when someone comes back (no "Claude
    /// finished" for a turn that ended unwatched); what was posted is remembered, so an
    /// open prompt is not posted twice (issue 27).
    pub fn unfollowed(&mut self) {
        self.state = None;
    }

    /// Whether notices are held for after quiet hours.
    pub fn holding(&self) -> bool {
        !self.away.is_empty()
    }

    /// The context warning (phase 9.11): once when the share first passes `threshold`,
    /// then not again until it falls under `threshold - 0.1` (a compaction or `/clear`),
    /// so a share that hovers at the threshold never repeats. Numbers only; never with a
    /// threshold of 0.
    pub fn context(
        &mut self,
        share: f64,
        turns_left: Option<u64>,
        threshold: f64,
        turn: u32,
    ) -> Option<Notice> {
        if threshold <= 0.0 {
            return None;
        }
        if share < threshold - 0.1 {
            self.context_warned = false;
        }
        if share < threshold || self.context_warned {
            return None;
        }
        self.context_warned = true;
        let mut body = format!("{} % of the context", (share * 100.0).round());
        if let Some(n) = turns_left {
            let s = if n == 1 { "" } else { "s" };
            body.push_str(&format!(" · ≈ {n} turn{s} to auto-compact"));
        }
        Some(notice(Kind::Compaction, "Context nearly full", &body, turn))
    }

    /// Budget alerts (phase 9.10b): the day's and the week's spend against their limits
    /// (`limits`: day, week; 0 for none), one notice per limit per day (`day_key`, the local
    /// date) and per week (`week_key`, its Monday). An amount and a limit, nothing else.
    pub fn budget(
        &mut self,
        day: f64,
        week: f64,
        limits: (f64, f64),
        day_key: &str,
        week_key: &str,
    ) -> Vec<Notice> {
        let dollars = |x: f64| {
            if x.fract() == 0.0 {
                format!("${x:.0}")
            } else {
                format!("${x:.2}")
            }
        };
        let mut out = Vec::new();
        for (spent, limit, key, when) in [
            (day, limits.0, format!("budget:day:{day_key}"), "Today"),
            (
                week,
                limits.1,
                format!("budget:week:{week_key}"),
                "This week",
            ),
        ] {
            if limit > 0.0 && spent > limit && self.once(key) {
                let body = format!("{when} ≈ ${spent:.2} of your {} limit", dollars(limit));
                out.push(notice(Kind::Budget, "Budget passed", &body, 0));
            }
        }
        out
    }

    /// The idle reminder (phase 9.2a): once the state has been your turn, needs approval
    /// or needs input for at least `minutes` (since `since`, in ms since 1970, compared
    /// with `now_ms`), one notice, once per `since`. Never while working; never with
    /// `minutes` 0.
    pub fn idle(
        &mut self,
        state: LiveState,
        since: Option<i64>,
        now_ms: i64,
        minutes: u64,
        turn: u32,
    ) -> Option<Notice> {
        let word = match state {
            LiveState::YourTurn => "Your turn",
            LiveState::NeedsApproval => "Needs approval",
            LiveState::NeedsInput => "Needs input",
            LiveState::Working | LiveState::NotRunning => return None,
        };
        let since = since?;
        let waited = now_ms.saturating_sub(since) / 60_000;
        // a number past i64 is "never", not a negative one (issue 38)
        let minutes_set = i64::try_from(minutes).unwrap_or(i64::MAX);
        if minutes == 0 || waited < minutes_set || !self.once(format!("idle:{since}")) {
            return None;
        }
        Some(notice(
            Kind::Idle,
            "Claude is waiting for you",
            &format!("{word} for {waited} min"),
            turn,
        ))
    }

    /// New events: danger and secret findings, once per call and kind. The "awaiting your
    /// approval" finding is the approval notification's business.
    pub fn events(&mut self, events: &[Event]) -> Vec<Notice> {
        let mut out = Vec::new();
        for e in events {
            match &e.body {
                EventBody::ToolResult(r) => {
                    if let Some(i) = self.held.iter().position(|(id, _)| *id == r.tool_use_id) {
                        let (_, turn) = self.held.remove(i);
                        out.push(found("danger", DANGER, turn));
                    }
                    self.finished.push_back(r.tool_use_id.clone());
                    if self.finished.len() > FINISHED_MAX {
                        self.finished.pop_front();
                    }
                }
                // phase 9.2b: a background task's end, once per task; the body names the
                // pane, never the command
                EventBody::BackgroundEvent(b) => {
                    let title = match b.status.as_deref() {
                        Some("completed") => "Background task finished",
                        Some("failed" | "killed") => "Background task failed",
                        _ => continue,
                    };
                    if self.once(format!("task:{}", b.task_id)) {
                        out.push(notice(Kind::Task, title, "tasks pane", e.turn));
                    }
                }
                // a quiet one marks the command and says nothing (owner's note 7)
                EventBody::Finding(f) if f.text != crate::model::AWAITING_APPROVAL && !f.quiet => {
                    let call = f.call_id.clone().unwrap_or_default();
                    match (f.kind, f.level) {
                        (FindingKind::Danger, FindingLevel::Danger) => {
                            if call.is_empty() {
                                if self.once(format!("danger:{}", e.seq)) {
                                    out.push(found("danger", DANGER, e.turn));
                                }
                            } else if self.once(format!("danger:{call}")) {
                                if self.finished.contains(&call) {
                                    // it ran and finished without a prompt: say so now
                                    out.push(found("danger", DANGER, e.turn));
                                } else {
                                    self.held.push((call, e.turn));
                                }
                            }
                        }
                        (FindingKind::Secret, _) => {
                            let key = if call.is_empty() {
                                e.seq.to_string()
                            } else {
                                call
                            };
                            if self.once(format!("secret:{key}")) {
                                out.push(found(
                                    "secret",
                                    "A secret in the log (errors pane)",
                                    e.turn,
                                ));
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Finding;

    fn finding(kind: FindingKind, level: FindingLevel, text: &str, call: &str) -> Event {
        Event {
            turn: 4,
            body: EventBody::Finding(Finding {
                kind,
                level,
                text: text.into(),
                detail: "rm -rf ~/secret-project && echo sk-ant-123".into(),
                call_id: Some(call.into()),
                quiet: false,
            }),
            seq: 9,
            ts: None,
            sidechain: false,
            uuid: None,
        }
    }

    fn result(call: &str) -> Event {
        Event {
            body: EventBody::ToolResult(crate::model::ToolResult {
                tool_use_id: call.into(),
                content: "deleted".into(),
                is_error: false,
                ..Default::default()
            }),
            ..finding(FindingKind::Danger, FindingLevel::Danger, "", "")
        }
    }

    #[test]
    fn an_idle_reminder_set_absurdly_far_never_fires_at_once() {
        // issue 38: minutes past i64::MAX turned negative, and the reminder fired on the
        // first look
        let mut n = Notifier::default();
        let ten_minutes = 600_000;
        for minutes in [u64::MAX, i64::MAX as u64 + 1] {
            assert!(
                n.idle(LiveState::YourTurn, Some(0), ten_minutes, minutes, 1)
                    .is_none(),
                "{minutes}"
            );
        }
        // as before: five minutes set, ten waited
        assert!(
            n.idle(LiveState::YourTurn, Some(0), ten_minutes, 5, 1)
                .is_some()
        );
    }

    #[test]
    fn the_sound_is_on_unless_the_setting_says_none() {
        // step 6.3: one switch, "default" or "none"; unset or anything else is the default
        use serde_json::json;
        assert!(sound(None));
        assert!(sound(Some(&json!("default"))));
        assert!(!sound(Some(&json!("none"))));
        for odd in [json!("Glass"), json!(false), json!(0), json!(null)] {
            assert!(sound(Some(&odd)), "{odd}");
        }
    }

    #[test]
    fn a_title_names_the_project_folder_when_known() {
        // step 6.3: every kind's title, the body as it was; nothing added when unknown
        let all = [
            notice(Kind::Approval, "Claude needs your approval", "b", 1),
            notice(Kind::Question, "Claude asks a question", "b", 1),
            notice(Kind::Finished, "Claude finished", "b", 1),
            found("danger", DANGER, 1),
            notice(Kind::Idle, "Claude is waiting for you", "b", 1),
            notice(Kind::Task, "Background task finished", "b", 1),
            notice(Kind::Away, "While you were away", "b", 1),
            notice(Kind::Budget, "Budget passed", "b", 0),
            notice(Kind::Compaction, "Context nearly full", "b", 1),
        ];
        for n in all {
            let named = n.clone().named("demo");
            assert_eq!(named.title, format!("{} · demo", n.title));
            assert_eq!(
                (named.kind, &named.body, named.turn, named.finding),
                (n.kind, &n.body, n.turn, n.finding)
            );
            assert_eq!(n.clone().named(""), n, "unknown: as it was");
        }
    }

    #[test]
    fn a_second_prompt_notifies_with_no_other_state_between() {
        // review PRO-13: two prompts in a row, never `working` between them on the hub's
        // side: the second was dropped as "the same state"
        let mut n = Notifier::default();
        assert!(
            n.status(LiveState::NeedsApproval, Some("c1"), Some(1), 1)
                .is_some()
        );
        assert_eq!(
            n.status(LiveState::NeedsApproval, Some("c2"), Some(2), 1)
                .map(|x| x.kind),
            Some(Kind::Approval)
        );
        assert!(
            n.status(LiveState::NeedsApproval, Some("c2"), Some(2), 1)
                .is_none(),
            "still once per call"
        );
        assert!(
            n.status(LiveState::NeedsInput, Some("q1"), Some(3), 1)
                .is_some()
        );
        assert_eq!(
            n.status(LiveState::NeedsInput, Some("q2"), Some(4), 1)
                .map(|x| x.kind),
            Some(Kind::Question)
        );
        // the same state with nothing new stays quiet
        assert!(n.status(LiveState::Working, None, Some(5), 1).is_none());
        assert!(n.status(LiveState::Working, None, Some(5), 1).is_none());
    }

    #[test]
    fn one_open_prompt_is_one_approval_notice_unless_a_later_one_adds_the_danger() {
        // step 6.3 (owner, 2026-12-22): a prompt is one wait, told by its `since`
        let danger = |call: &str| finding(FindingKind::Danger, FindingLevel::Danger, "rm", call);
        let ask = |n: &mut Notifier, call: Option<&str>, since: i64| {
            n.status(LiveState::NeedsApproval, call, Some(since), 4)
                .map(|x| x.body)
        };
        let plain = Some("Needs approval (questions pane)".to_string());
        let dangerous = Some("Needs approval · a dangerous command (commands pane)".to_string());
        // seen before its call's line, then the line: nothing more for a plain call
        let mut n = Notifier::default();
        assert_eq!(ask(&mut n, None, 10), plain);
        assert_eq!(ask(&mut n, Some("c1"), 10), None);
        // the call passed over was not marked: a prompt of its own later is said
        assert_eq!(ask(&mut n, Some("c1"), 20), plain);
        // seen before its dangerous call's line: the second notice adds the danger, once
        assert_eq!(ask(&mut n, None, 30), plain);
        assert!(n.events(&[danger("c2")]).is_empty());
        assert_eq!(ask(&mut n, Some("c2"), 30), dangerous);
        assert_eq!(ask(&mut n, Some("c3"), 30), None, "no plain one after it");
        // a second dangerous call under the same prompt: no second notice, and its
        // finding stays held for its result
        assert!(n.events(&[danger("c4")]).is_empty());
        assert_eq!(ask(&mut n, Some("c4"), 30), None);
        let late = n.events(&[result("c4")]);
        assert_eq!(
            late.iter().map(|x| x.body.as_str()).collect::<Vec<_>>(),
            [DANGER]
        );
        // without a `since` the prompt cannot be told from the next: once per call
        let mut n = Notifier::default();
        let unknown = |n: &mut Notifier, call| {
            n.status(LiveState::NeedsApproval, Some(call), None, 4)
                .is_some()
        };
        assert!(unknown(&mut n, "c1") && unknown(&mut n, "c2") && !unknown(&mut n, "c2"));
    }

    #[test]
    fn each_event_once_and_finished_only_after_working() {
        let mut n = Notifier::default();
        assert_eq!(
            n.status(LiveState::YourTurn, None, Some(1), 1),
            None,
            "not after working"
        );
        assert!(n.status(LiveState::Working, None, Some(2), 2).is_none());
        let done = n.status(LiveState::YourTurn, None, Some(3), 2).unwrap();
        assert_eq!(
            (done.kind, done.body.as_str()),
            (Kind::Finished, "Your turn (messages pane)")
        );
        let ask = n
            .status(LiveState::NeedsApproval, Some("c1"), Some(4), 3)
            .unwrap();
        assert_eq!(ask.body, "Needs approval (questions pane)");
        assert!(
            n.status(LiveState::Working, Some("c1"), Some(5), 3)
                .is_none()
        );
        assert!(
            n.status(LiveState::NeedsApproval, Some("c1"), Some(6), 3)
                .is_none(),
            "the same prompt once"
        );
        assert_eq!(
            n.status(LiveState::NeedsInput, Some("q1"), Some(7), 3)
                .unwrap()
                .kind,
            Kind::Question
        );
    }

    #[test]
    fn a_risky_prompt_sends_one_notification() {
        let mut n = Notifier::default();
        let danger = finding(
            FindingKind::Danger,
            FindingLevel::Danger,
            "rm -rf outside the project",
            "c1",
        );
        assert!(
            n.events(std::slice::from_ref(&danger)).is_empty(),
            "held while the call runs"
        );
        let ask = n
            .status(LiveState::NeedsApproval, Some("c1"), None, 4)
            .unwrap();
        assert_eq!(
            ask.body,
            "Needs approval · a dangerous command (commands pane)"
        );
        assert!(
            n.events(&[result("c1")]).is_empty(),
            "the finding sends nothing more"
        );
        // a dangerous command that runs without a prompt: sent when its result arrives
        let other = finding(
            FindingKind::Danger,
            FindingLevel::Danger,
            "rm -rf outside the project",
            "c2",
        );
        assert!(n.events(&[other]).is_empty());
        let got = n.events(&[result("c2")]);
        assert_eq!(
            got.iter().map(|x| x.body.as_str()).collect::<Vec<_>>(),
            [DANGER]
        );
        assert!(n.events(&[result("c2")]).is_empty());
    }

    #[test]
    fn a_fast_dangerous_command_without_a_prompt_notifies() {
        // review.md B.17: the watchers append their findings after the events they come
        // from, so a command whose call and result land in one poll arrives as
        // [call, result, finding]; the finding was held for a result already gone
        let mut n = Notifier::default();
        let danger = finding(
            FindingKind::Danger,
            FindingLevel::Danger,
            "recursive delete outside the project",
            "c7",
        );
        let got = n.events(&[result("c7"), danger.clone()]);
        assert_eq!(
            got.iter().map(|x| x.body.as_str()).collect::<Vec<_>>(),
            [DANGER]
        );
        assert!(n.events(&[danger]).is_empty(), "once per call");
        // across two polls too: the result came in an earlier batch
        let mut n = Notifier::default();
        assert!(n.events(&[result("c8")]).is_empty());
        let late = finding(FindingKind::Danger, FindingLevel::Danger, "rm -rf", "c8");
        assert_eq!(n.events(&[late]).len(), 1);
    }

    #[test]
    fn the_idle_reminder_comes_once_per_wait() {
        // phase 9.2a: nothing before the limit, once after, not again for the same wait,
        // again for a new one; never while working; never when off
        let mut n = Notifier::default();
        let at = 1_700_000_000_000_i64;
        let min = 60_000;
        let idle = |n: &mut Notifier, state, since, now, minutes| {
            n.idle(state, Some(since), now, minutes, 3)
        };
        assert!(idle(&mut n, LiveState::YourTurn, at, at + 9 * min, 10).is_none());
        let got = idle(&mut n, LiveState::YourTurn, at, at + 10 * min, 10).unwrap();
        assert_eq!(
            (got.kind, got.title.as_str(), got.body.as_str()),
            (
                Kind::Idle,
                "Claude is waiting for you",
                "Your turn for 10 min"
            )
        );
        assert!(idle(&mut n, LiveState::YourTurn, at, at + 30 * min, 10).is_none());
        let later = at + 60 * min;
        let again = idle(
            &mut n,
            LiveState::NeedsApproval,
            later,
            later + 12 * min,
            10,
        );
        assert_eq!(again.unwrap().body, "Needs approval for 12 min");
        assert!(idle(&mut n, LiveState::Working, at - min, later, 10).is_none());
        assert!(idle(&mut n, LiveState::NeedsInput, at + min, later, 0).is_none());
        assert!(n.idle(LiveState::YourTurn, None, later, 1, 3).is_none());
    }

    #[test]
    fn a_background_task_that_ends_notifies_once() {
        // phase 9.2b: mixed.jsonl has two tasks that completed, web.jsonl one that failed
        // and a monitor's progress event (no status: nothing)
        use crate::adapter::Adapter;
        let events = |log: &str| {
            let mut a = crate::adapter::claude::ClaudeAdapter::new();
            log.lines()
                .flat_map(|l| a.feed(format!("{l}\n").as_bytes()))
                .collect::<Vec<_>>()
        };
        let mixed = events(include_str!("../../../../tests/fixtures/mixed.jsonl"));
        let web = events(include_str!("../../../../tests/fixtures/web.jsonl"));
        let mut n = Notifier::default();
        let got: Vec<Notice> = n
            .events(&mixed)
            .into_iter()
            .chain(n.events(&web))
            .filter(|x| x.kind == Kind::Task)
            .collect();
        assert_eq!(
            got.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(),
            [
                "Background task finished",
                "Background task finished",
                "Background task failed"
            ]
        );
        assert!(
            got.iter().all(|x| x.body == "tasks pane"),
            "no command text"
        );
        assert!(
            n.events(&mixed).iter().all(|x| x.kind != Kind::Task),
            "once"
        );
    }

    #[test]
    fn quiet_hours_hold_all_but_findings_and_sum_up_after() {
        // phase 9.2d: 23:00–07:00 crosses midnight; times are given, never read
        let quiet = Quiet::parse("23:00", "07:00");
        let at = |h: u32, m: u32| h * 60 + m;
        let finished = notice(Kind::Finished, "Claude finished", "Your turn", 4);
        let question = notice(Kind::Question, "Claude asks a question", "Needs input", 5);
        let danger = found("danger", DANGER, 5);
        let mut n = Notifier::default();
        let shown = n.quiet(vec![finished.clone(), danger.clone()], quiet, at(23, 30));
        assert_eq!(
            shown,
            std::slice::from_ref(&danger),
            "a finding goes through"
        );
        assert!(n.holding());
        assert!(
            n.quiet(vec![finished.clone(), question], quiet, at(2, 0))
                .is_empty()
        );
        assert!(n.quiet(Vec::new(), quiet, at(6, 59)).is_empty());
        let after = n.quiet(Vec::new(), quiet, at(7, 0));
        assert_eq!(after.len(), 1);
        assert_eq!(
            (
                after[0].kind,
                after[0].title.as_str(),
                after[0].body.as_str()
            ),
            (
                Kind::Away,
                "While you were away",
                "2 turns finished, 1 question"
            )
        );
        assert!(!n.holding());
        assert!(n.quiet(Vec::new(), quiet, at(7, 5)).is_empty(), "once");
        // a window inside one day
        let lunch = Quiet::parse("12:00", "13:30").unwrap();
        assert!(lunch.contains(at(12, 0)) && lunch.contains(at(13, 29)));
        assert!(!lunch.contains(at(13, 30)) && !lunch.contains(at(11, 59)));
        // no window when a setting is empty or wrong
        for (from, to) in [
            ("", "07:00"),
            ("23:00", ""),
            ("25:00", "07:00"),
            ("7", "8"),
            ("08:00", "08:00"),
        ] {
            assert_eq!(Quiet::parse(from, to), None, "{from}–{to}");
        }
        let mut n = Notifier::default();
        assert_eq!(
            n.quiet(vec![finished.clone()], None, at(23, 30)),
            [finished]
        );
    }

    #[test]
    fn a_quiet_finding_notifies_nothing() {
        // owner's note 7: a rule whose notify is off marks the command and stays silent
        let mut n = Notifier::default();
        let mut quiet = finding(FindingKind::Danger, FindingLevel::Danger, "rm -rf", "c9");
        if let EventBody::Finding(f) = &mut quiet.body {
            f.quiet = true;
        }
        assert!(n.events(&[result("c9"), quiet]).is_empty());
    }

    #[test]
    fn a_danger_and_a_secret_notify_under_their_own_settings() {
        // owner's note 7: `notify.finding` split in two
        let mut n = Notifier::default();
        let danger = finding(FindingKind::Danger, FindingLevel::Danger, "rm -rf", "d1");
        let secret = finding(FindingKind::Secret, FindingLevel::Danger, "a key", "s1");
        let got = n.events(&[result("d1"), danger, secret]);
        let settings: Vec<&str> = got.iter().map(Notice::setting).collect();
        assert_eq!(settings, ["notify.danger", "notify.secret"]);
    }

    #[test]
    fn unverified_claims_do_not_notify() {
        // additions.md 9.5: frequent and not urgent; they stay in the errors pane
        let mut n = Notifier::default();
        let claim = finding(FindingKind::Claim, FindingLevel::Danger, "tests pass", "c9");
        assert!(n.events(&[claim, result("c9")]).is_empty());
    }

    #[test]
    fn findings_never_carry_session_content() {
        let mut n = Notifier::default();
        let got = n.events(&[
            finding(
                FindingKind::Danger,
                FindingLevel::Danger,
                "rm -rf outside the project",
                "c1",
            ),
            finding(
                FindingKind::Danger,
                FindingLevel::Danger,
                "rm -rf outside the project",
                "c1",
            ),
            finding(
                FindingKind::Danger,
                FindingLevel::Danger,
                "awaiting your approval",
                "c1",
            ),
            finding(FindingKind::Danger, FindingLevel::Caution, "sudo", "c2"),
            finding(
                FindingKind::Secret,
                FindingLevel::Danger,
                "Anthropic API key in command output",
                "c3",
            ),
            result("c2"),
            result("c1"),
        ]);
        let bodies: Vec<&str> = got.iter().map(|x| x.body.as_str()).collect();
        assert_eq!(
            bodies,
            [
                "A secret in the log (errors pane)",
                "A dangerous command (errors pane)"
            ]
        );
        // nothing of the session: not the command, not the path, not the key, not the finding's text
        for x in &got {
            for word in [
                "rm -rf",
                "secret-project",
                "sk-ant",
                "outside",
                "Anthropic",
                "API key",
            ] {
                assert!(
                    !x.title.contains(word) && !x.body.contains(word),
                    "{word} in {x:?}"
                );
            }
        }
    }

    #[test]
    fn a_budget_passed_notifies_once_per_day_and_per_week() {
        // phase 9.10b: an amount and a limit, never a prompt or a project
        let mut n = Notifier::default();
        let limits = (10.0, 50.0);
        assert!(
            n.budget(9.0, 20.0, limits, "2026-12-08", "2026-12-07")
                .is_empty()
        );
        let over = n.budget(12.4, 20.0, limits, "2026-12-08", "2026-12-07");
        assert_eq!(over.len(), 1);
        assert_eq!(
            (over[0].kind, over[0].title.as_str(), over[0].body.as_str()),
            (
                Kind::Budget,
                "Budget passed",
                "Today ≈ $12.40 of your $10 limit"
            )
        );
        assert!(
            n.budget(15.0, 20.0, limits, "2026-12-08", "2026-12-07")
                .is_empty()
        );
        assert_eq!(
            n.budget(11.0, 30.0, limits, "2026-12-09", "2026-12-07")
                .len(),
            1,
            "the next day"
        );
        let week = n.budget(1.0, 61.0, limits, "2026-12-10", "2026-12-07");
        assert_eq!(week.len(), 1);
        assert_eq!(week[0].body, "This week ≈ $61.00 of your $50 limit");
        assert!(
            n.budget(1.0, 70.0, limits, "2026-12-10", "2026-12-07")
                .is_empty()
        );
        // a limit of 0 is none
        let mut off = Notifier::default();
        assert!(off.budget(100.0, 900.0, (0.0, 0.0), "d", "w").is_empty());
        // both at once: two notices
        let mut both = Notifier::default();
        assert_eq!(both.budget(12.0, 60.0, limits, "d", "w").len(), 2);
        // held in quiet hours, counted in the summary
        let mut quiet = Notifier::default();
        let hours = Quiet::parse("22:00", "07:00");
        let held = quiet.budget(12.0, 1.0, limits, "d", "w");
        assert!(quiet.quiet(held, hours, 23 * 60).is_empty());
        let after = quiet.quiet(Vec::new(), hours, 8 * 60);
        assert_eq!(after[0].body, "1 budget alert");
    }

    #[test]
    fn a_context_nearly_full_notifies_once_per_crossing() {
        // phase 9.11: numbers only; armed again only below the threshold minus 0.1
        let mut n = Notifier::default();
        assert!(n.context(0.80, Some(9), 0.85, 4).is_none());
        let full = n.context(0.86, Some(3), 0.85, 5).unwrap();
        assert_eq!(
            (full.kind, full.title.as_str(), full.body.as_str()),
            (
                Kind::Compaction,
                "Context nearly full",
                "86 % of the context · ≈ 3 turns to auto-compact"
            )
        );
        assert!(n.context(0.88, Some(2), 0.85, 6).is_none(), "once");
        assert!(
            n.context(0.80, Some(4), 0.85, 7).is_none(),
            "not under 0.75 yet"
        );
        assert!(
            n.context(0.86, Some(3), 0.85, 8).is_none(),
            "still not armed"
        );
        assert!(
            n.context(0.70, None, 0.85, 9).is_none(),
            "a compaction: armed"
        );
        let again = n.context(0.86, None, 0.85, 10).unwrap();
        assert_eq!(again.body, "86 % of the context");
        // a threshold of 0 is off
        let mut off = Notifier::default();
        assert!(off.context(0.99, Some(1), 0.0, 1).is_none());
        // another session's notifier is its own
        let mut other = Notifier::default();
        assert!(other.context(0.90, Some(2), 0.85, 1).is_some());
    }
}
