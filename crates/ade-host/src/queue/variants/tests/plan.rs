use ade_core::{PlanSeen, PlanStep, PlanWindow, Spent, TaskSession, time};
use chrono::{DateTime, TimeDelta, Utc};

use super::super::meter::Meter;

fn seen(used: u8, resets_at: DateTime<Utc>) -> PlanSeen {
    PlanSeen {
        window: PlanWindow::FiveHour,
        used,
        resets_at: Some(resets_at),
        seen_at: time::now(),
    }
}

fn spending(session: &TaskSession, dollars: f64) -> TaskSession {
    let mut session = session.clone();
    session.spent = Some(Spent {
        dollars,
        ..Spent::default()
    });
    session
}

fn told(steps: &[PlanStep]) -> Vec<(u8, f64)> {
    steps.iter().map(|step| (step.rise, step.dollars)).collect()
}

#[test]
fn a_rise_of_three_points_is_one_step_with_what_all_sessions_spent() {
    let mut meter = Meter::default();
    let (now, reset) = (time::now(), time::now() + TimeDelta::hours(3));
    let one = TaskSession::new("One", "", "/work");
    let other = TaskSession::new("Other", "", "/work");
    let mut at = |session: &TaskSession, dollars: f64, used: u8, reset| {
        meter.hears(&spending(session, dollars), &[seen(used, reset)], now)
    };
    assert!(
        at(&one, 1.0, 10, reset).is_empty(),
        "the first number begins"
    );
    assert!(at(&one, 2.0, 11, reset).is_empty());
    assert!(
        at(&other, 0.5, 12, reset).is_empty(),
        "two points say nothing"
    );
    assert_eq!(told(&at(&one, 2.5, 13, reset)), [(3, 2.0)]);
    assert!(
        at(&one, 3.0, 14, reset).is_empty(),
        "the next one begins anew"
    );
    let next = reset + TimeDelta::hours(5);
    assert!(
        at(&one, 9.0, 60, next).is_empty(),
        "a reset inside is no step"
    );
    assert_eq!(told(&at(&one, 10.0, 64, next)), [(4, 1.0)]);
}

#[test]
fn what_was_spent_before_usta_looked_is_not_counted() {
    let now = time::now();
    let mut earlier = TaskSession::new("Earlier", "", "/work");
    earlier.created_at = now - TimeDelta::hours(1);
    let mut meter = Meter::default();
    let reset = now + TimeDelta::hours(3);
    meter.hears(&spending(&earlier, 5.0), &[seen(10, reset)], now);
    let steps = meter.hears(&spending(&earlier, 6.0), &[seen(13, reset)], now);
    assert_eq!(told(&steps), [(3, 1.0)]);
    let steps = meter.hears(&spending(&earlier, 0.5), &[seen(16, reset)], now);
    assert_eq!(told(&steps), [(3, 0.5)], "a counter that began again");
}
