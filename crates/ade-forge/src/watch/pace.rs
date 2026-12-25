use ade_core::forge::{Joins, Kind, Pr, PrState};
use ade_core::lack::Lack;
use chrono::{DateTime, TimeDelta, Utc};

const THINKS: [i64; 3] = [3, 6, 12];
const GOING_IN_SIGHT: i64 = 20;
const GOING_ON_GITLAB: i64 = 30;
const GOING: i64 = 60;
const IN_THE_QUEUE: i64 = 60;
const AT_REST: i64 = 5 * 60;
const AT_REST_WITHOUT_A_WINDOW: i64 = 15 * 60;
const AWAY: [i64; 4] = [30, 60, 2 * 60, 5 * 60];
const LIMITED: i64 = 15 * 60;
const WAITS_FOR_A_PERSON: i64 = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Sight {
    pub(super) is_on_screen: bool,
    pub(super) is_window_open: bool,
}

fn after(began: DateTime<Utc>, seconds: i64) -> Option<DateTime<Utc>> {
    began.checked_add_signed(TimeDelta::try_seconds(seconds)?)
}

fn step(steps: &[i64], tries: usize) -> i64 {
    let last = steps.len().saturating_sub(1);
    steps.get(tries.min(last)).copied().unwrap_or(GOING)
}

pub(super) fn after_an_answer(
    pr: &Pr,
    at: DateTime<Utc>,
    thinks: usize,
    sight: Sight,
) -> Option<DateTime<Utc>> {
    let seconds = match pr.state {
        PrState::Merged | PrState::Closed => return None,
        PrState::Queued => IN_THE_QUEUE,
        PrState::Open if pr.joins == Joins::Unknown && (1..=THINKS.len()).contains(&thinks) => {
            THINKS[thinks - 1]
        }
        PrState::Open if pr.is_going() && !sight.is_on_screen => GOING,
        PrState::Open if pr.is_going() => match pr.id.repo.kind {
            Kind::GitHub => GOING_IN_SIGHT,
            Kind::GitLab => GOING_ON_GITLAB,
        },
        PrState::Open if sight.is_window_open => AT_REST,
        PrState::Open => AT_REST_WITHOUT_A_WINDOW,
    };
    after(at, seconds)
}

pub(super) fn after_a_lack(
    lack: &Lack,
    at: DateTime<Utc>,
    lacks: usize,
    sight: Sight,
) -> Option<DateTime<Utc>> {
    match lack {
        Lack::Limited { until: Some(until) } => Some((*until).max(at)),
        Lack::Limited { until: None } => after(at, LIMITED),
        Lack::Offline | Lack::TimedOut | Lack::Said(_) => after(at, step(&AWAY, lacks)),
        _ if sight.is_on_screen => after(at, WAITS_FOR_A_PERSON),
        _ => None,
    }
}
