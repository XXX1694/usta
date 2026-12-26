use ade_bridge::broke::{BrokeNews, Culprit, Finding, Survey};
use ade_core::broke::{Answer, Hand, Search, Turn};
use ade_core::{Checkpoint, Moment, ProvenChange, Scene, SessionId, TimelineItem};
use ade_services::Met;
use chrono::TimeDelta;
use gpui_kit::Context;

use crate::cockpit::Cockpit;
use crate::motion::now;

const BROKEN: usize = 6;
const RUNS: usize = 12;

fn asked(cockpit: &Cockpit, session: SessionId) -> Vec<Checkpoint> {
    let items = cockpit
        .state()
        .timeline(session)
        .map(|timeline| timeline.items());
    let asked = items.into_iter().flatten().filter_map(|item| match item {
        TimelineItem::Prompt(event) => Some(Checkpoint {
            id: event.id.to_string(),
            note: event.summary.clone(),
            taken_at: event.started_at,
            left_out: Vec::new(),
            late: false,
            moment: Moment::Before,
        }),
        _ => None,
    });
    asked.collect()
}

fn after(point: &Checkpoint) -> Checkpoint {
    Checkpoint {
        id: format!("after-{}", point.id),
        note: String::new(),
        taken_at: point.taken_at + TimeDelta::seconds(20),
        moment: Moment::After,
        ..point.clone()
    }
}

fn states_of(asked: &[Checkpoint]) -> Vec<Vec<Checkpoint>> {
    let first = asked.first().cloned().into_iter().collect();
    let others = asked.iter().enumerate().map(|(at, point)| {
        let next = asked.get(at + 1).cloned();
        [after(point)].into_iter().chain(next).collect()
    });
    std::iter::once(first).chain(others).collect()
}

fn changed(path: &str, added: u32, removed: u32) -> ProvenChange {
    ProvenChange {
        path: path.to_owned(),
        added,
        removed,
    }
}

fn culprit(asked: &[Checkpoint]) -> Option<Finding> {
    let message = asked.get(BROKEN - 1)?.clone();
    Some(Finding::Broke(Box::new(Culprit {
        back_to: Some(message.clone()),
        turns: vec![Turn {
            message,
            hand: Hand::Agent,
        }],
        changes: vec![
            changed("lib/expenses/format_amount.dart", 9, 4),
            changed("lib/expenses/expense_row.dart", 2, 11),
            changed("lib/trips/trip_summary_card.dart", 1, 8),
        ],
        not_checked: 0,
        runs: RUNS,
        trees: (String::new(), String::new()),
    })))
}

pub(super) fn set(
    scene: Scene,
    session: SessionId,
    cockpit: &mut Cockpit,
    cx: &mut Context<Cockpit>,
) {
    let asked = asked(cockpit, session);
    let states = states_of(&asked);
    let about = Search::among(states.len()).about_runs();
    let mut news = vec![BrokeNews::Stands(Survey {
        states,
        about_runs: about,
        bases: match scene {
            Scene::Broke => vec![Met {
                name: "harbor_dev".to_owned(),
                is_here: true,
            }],
            _ => Vec::new(),
        },
    })];
    let heard = |at, answer| BrokeNews::Heard { at, answer };
    let runs = |at, done| BrokeNews::Runs { at, done, about };
    match scene {
        Scene::BrokeSeeks => news.extend([
            runs(4, 0),
            heard(4, Answer::Passed),
            runs(7, 1),
            heard(7, Answer::Failed),
            runs(7, 2),
            heard(7, Answer::Failed),
            runs(5, 3),
        ]),
        Scene::BrokeFound => {
            news.extend([
                heard(4, Answer::Passed),
                heard(7, Answer::Failed),
                heard(BROKEN - 1, Answer::Passed),
                heard(BROKEN, Answer::Failed),
            ]);
            news.extend(culprit(&asked).map(BrokeNews::Over));
        }
        Scene::BrokeUnsteady => news.extend([
            heard(4, Answer::Passed),
            heard(7, Answer::Failed),
            BrokeNews::Over(Finding::Unsteady { at: 7 }),
        ]),
        _ => {}
    }
    cockpit.stages_the_hunt(session, news, now(cx));
}
