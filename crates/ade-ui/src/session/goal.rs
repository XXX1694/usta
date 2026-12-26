use std::time::Instant;

use ade_core::goal::GoalEnd;
use ade_core::{TaskSession, enclosed};
use ade_words as say;
use chrono::{DateTime, Utc};

const CONVERSATION_CLEARS: [&str; 3] = ["/clear", "/reset", "/new"];
const CLEAR_WORDS: [&str; 6] = ["clear", "stop", "off", "reset", "none", "cancel"];
pub const LIMIT: usize = 4_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoalSignal {
    Set(String),
    Clear,
    Status,
}

pub fn signal(sent: &str) -> Option<GoalSignal> {
    let sent = enclosed::words_of_a_line(sent).trim();
    if sent
        .split_whitespace()
        .next()
        .is_some_and(|word| CONVERSATION_CLEARS.contains(&word))
    {
        return Some(GoalSignal::Clear);
    }
    let rest = sent.strip_prefix("/goal")?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let condition = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    if condition.is_empty() {
        return Some(GoalSignal::Status);
    }
    let lower = condition.to_lowercase();
    if CLEAR_WORDS.contains(&lower.as_str()) {
        return Some(GoalSignal::Clear);
    }
    Some(GoalSignal::Set(condition))
}

pub fn command(written: &str) -> Option<String> {
    let condition = written.split_whitespace().collect::<Vec<_>>().join(" ");
    (!condition.is_empty()).then(|| format!("/goal {condition}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    pub condition: String,
    pub since: Instant,
    pub cleared: Option<DateTime<Utc>>,
    pub ended: Option<GoalEnd>,
}

impl Goal {
    pub fn outlived_by(&self, session: &TaskSession) -> bool {
        session.cleared_at != self.cleared || session.goal_end != self.ended
    }
}

pub fn elapsed(since: Instant, now: Instant) -> String {
    let minutes = now.saturating_duration_since(since).as_secs() / 60;
    match minutes {
        0 => say::session::just_now().to_owned(),
        1..60 => say::units::whole_minutes(minutes),
        _ => say::units::whole_hours_and_minutes(minutes / 60, minutes % 60),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_goal_is_set_cleared_or_asked_about_as_claude_code_documents_it() {
        assert_eq!(
            signal("/goal  make the tests pass\nand push "),
            Some(GoalSignal::Set("make the tests pass and push".to_owned()))
        );
        for word in ["clear", "stop", "off", "reset", "none", "cancel", "CLEAR"] {
            assert_eq!(signal(&format!("/goal {word}")), Some(GoalSignal::Clear));
        }
        assert_eq!(signal("/clear"), Some(GoalSignal::Clear));
        for cleared in ["/reset", "/new", "/clear before-refactor"] {
            assert_eq!(signal(cleared), Some(GoalSignal::Clear));
        }
        assert_eq!(signal("/clearly"), None);
        assert_eq!(signal("/newsletter"), None);
        assert_eq!(signal("/goal"), Some(GoalSignal::Status));
        assert_eq!(signal(" /goal \n"), Some(GoalSignal::Status));
        assert_eq!(signal("/goals"), None);
        assert_eq!(signal("/compact"), None);
        assert_eq!(signal("set a goal"), None);
    }

    #[test]
    fn a_goal_is_the_written_text_on_one_line() {
        assert_eq!(
            command("  make the tests pass\nand push  "),
            Some("/goal make the tests pass and push".to_owned())
        );
        assert_eq!(command(" \n\t "), None);
    }

    #[test]
    fn a_clear_or_a_verdict_after_the_goal_was_set_ends_it() {
        let at = |seconds| DateTime::<Utc>::from_timestamp(seconds, 0).unwrap();
        let end = |seconds| GoalEnd {
            at: at(seconds),
            took_seconds: None,
            is_reached: true,
        };
        let mut session = TaskSession::new("Coupons", "", "/work/shop");
        session.cleared_at = Some(at(1_000));
        session.goal_end = Some(end(1_000));
        let goal = Goal {
            condition: "ship it".to_owned(),
            since: Instant::now(),
            cleared: session.cleared_at,
            ended: session.goal_end,
        };
        assert!(!goal.outlived_by(&session), "the one before it ended");
        let mut cleared = session.clone();
        cleared.cleared_at = Some(at(2_000));
        assert!(goal.outlived_by(&cleared));
        session.goal_end = Some(end(2_000));
        assert!(goal.outlived_by(&session));
    }

    #[test]
    fn the_time_spent_reads_in_seconds_minutes_and_hours() {
        let start = Instant::now();
        assert_eq!(elapsed(start, start + Duration::from_secs(42)), "just now");
        assert_eq!(elapsed(start, start + Duration::from_secs(600)), "10 min");
        assert_eq!(
            elapsed(start, start + Duration::from_secs(3_900)),
            "1 h 5 min"
        );
        assert_eq!(elapsed(start + Duration::from_secs(5), start), "just now");
    }
}
