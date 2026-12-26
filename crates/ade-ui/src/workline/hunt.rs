use ade_bridge::broke::Finding;
use ade_core::broke::Answer;
use ade_core::{Checkpoint, LineOfWork, Moment};
use ade_words as say;
use gpui_kit::{App, Window};

use super::drawn::{Drawn, Sign};
use crate::cockpit::{Hunt, Hunted};
use crate::motion::progress;
use crate::tokens::motion;
use crate::tokens::workline as token;

struct Stop {
    request: f32,
    is_between: bool,
}

fn message_before(states: &[Vec<Checkpoint>], at: usize) -> Option<&Checkpoint> {
    let mut points = states.iter().take(at).flatten();
    points.rfind(|point| point.moment == Moment::Before)
}

fn stop_at(states: &[Vec<Checkpoint>], at: usize, line: &LineOfWork) -> Option<Stop> {
    let Some(message) = message_before(states, at) else {
        let mut points = states.iter().flatten();
        let first = points.find(|point| point.moment == Moment::Before)?;
        return Some(Stop {
            request: line.near(first.taken_at)? as f32 - token::HALF_A_STEP,
            is_between: true,
        });
    };
    let request = line.near(message.taken_at)? as f32;
    let earlier = at.checked_sub(1).and_then(|at| message_before(states, at));
    let is_between = earlier.is_some_and(|earlier| earlier.id == message.id);
    let aside = if is_between { token::HALF_A_STEP } else { 0. };
    Some(Stop {
        request: request + aside,
        is_between,
    })
}

fn sign_of(answer: Answer) -> Sign {
    match answer {
        Answer::Passed => Sign::Passed,
        Answer::Failed => Sign::Fell,
        Answer::Unknown => Sign::NotChecked,
    }
}

fn heard(hunted: &Hunted, line: &LineOfWork) -> Vec<(usize, Answer)> {
    let states = &hunted.survey.states;
    let answers = hunted.answers.iter().enumerate();
    let heard = answers.filter_map(|(at, answer)| {
        let stop = stop_at(states, at, line).filter(|stop| !stop.is_between)?;
        Some((stop.request as usize, (*answer)?))
    });
    heard.collect()
}

pub(super) fn is_drawn_over(drawn: &mut Drawn, hunted: &Hunted, line: &LineOfWork) {
    for (request, answer) in heard(hunted, line) {
        if let Some(mark) = drawn.marks.get_mut(request) {
            mark.sign = sign_of(answer);
        }
    }
}

pub(super) fn said_of(hunted: &Hunted, line: &LineOfWork, request: usize) -> Option<&'static str> {
    let mut heard = heard(hunted, line).into_iter();
    let (_, answer) = heard.find(|(at, _)| *at == request)?;
    Some(match answer {
        Answer::Passed => say::broke::passed(),
        Answer::Failed => say::broke::failed(),
        Answer::Unknown => say::broke::not_checked(),
    })
}

pub(super) fn ring_at(
    hunted: &Hunted,
    line: &LineOfWork,
    window: &Window,
    cx: &App,
) -> Option<f32> {
    let states = &hunted.survey.states;
    match &hunted.hunt {
        Hunt::Runs {
            at, from, since, ..
        } => {
            let to = stop_at(states, *at, line)?.request;
            let from = stop_at(states, *from, line).map_or(to, |stop| stop.request);
            let gone = progress(true, Some(*since), motion::OPENS, window, cx);
            Some(from + (to - from) * gone)
        }
        Hunt::Over(Finding::Broke(found)) => match found.turns.as_slice() {
            [turn] => line.near(turn.message.taken_at).map(|at| at as f32),
            _ => None,
        },
        Hunt::Offered | Hunt::Copies | Hunt::Over(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{SessionId, Stage, TraceEvent, TraceKind, TracePayload};
    use chrono::{DateTime, TimeDelta, Utc};

    use super::*;

    fn at(minute: i64) -> DateTime<Utc> {
        DateTime::<Utc>::UNIX_EPOCH + TimeDelta::minutes(minute)
    }

    fn point(minute: i64, moment: Moment) -> Checkpoint {
        Checkpoint {
            id: format!("{minute} {moment:?}"),
            note: String::new(),
            taken_at: at(minute) + TimeDelta::seconds(1),
            left_out: Vec::new(),
            late: false,
            moment,
        }
    }

    fn asked(minutes: &[i64]) -> LineOfWork {
        let session = SessionId::new();
        let mut line = LineOfWork::default();
        for minute in minutes {
            let text = format!("At {minute}");
            let asked = TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Prompt, &text)
                .with_payload(TracePayload::Text { text: text.clone() })
                .with_timestamps(at(*minute), Some(at(*minute)));
            line.hears(&asked);
        }
        line
    }

    #[test]
    fn a_state_stands_on_the_request_that_led_to_it() {
        let states = [
            vec![point(1, Moment::Before)],
            vec![point(2, Moment::After)],
            vec![point(5, Moment::Before)],
            vec![point(6, Moment::After), point(9, Moment::Before)],
            vec![point(10, Moment::After)],
        ];
        let line = asked(&[1, 5, 9]);
        let stops: Vec<f32> = (0..states.len())
            .map(|at| stop_at(&states, at, &line).unwrap().request)
            .collect();
        assert_eq!(
            stops,
            [-0.5, 0., 0.5, 1., 2.],
            "a person edited after the first"
        );
    }

    #[test]
    fn a_request_that_is_not_on_the_line_has_no_place() {
        let states = [
            vec![point(1, Moment::Before)],
            vec![point(2, Moment::After)],
        ];
        assert!(stop_at(&states, 1, &asked(&[60])).is_none());
    }
}
