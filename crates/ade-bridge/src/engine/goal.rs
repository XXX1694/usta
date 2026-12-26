use std::time::Duration;

use ade_core::EventBus;
use tokio::time::Instant;

use super::Live;
use crate::event::HookKind;
use crate::server::Incoming;
use crate::transcript::GoalNews;

const LOOKS: [Duration; 7] = [
    Duration::from_millis(700),
    Duration::from_millis(1_300),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(15),
    Duration::from_secs(30),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Standing {
    #[default]
    Unknown,
    Nothing,
    Wanted,
}

#[derive(Debug, Default)]
pub(super) struct Verdict {
    goal: Standing,
    looks: Option<(Instant, usize)>,
}

pub(super) fn may_be_judged(message: &Incoming) -> bool {
    match message {
        Incoming::Checked { .. } => true,
        Incoming::Event { event, .. } | Incoming::Ask { event, .. } => {
            matches!(event.kind, HookKind::Stop { .. })
        }
        _ => false,
    }
}

impl Live {
    pub(super) fn has_no_goal_yet(&mut self) {
        self.verdict = Verdict {
            goal: Standing::Nothing,
            looks: None,
        };
    }

    pub(super) fn hears_of_the_goal(&mut self, news: GoalNews) {
        self.verdict.looks = None;
        self.verdict.goal = match news {
            GoalNews::Set | GoalNews::GoesOn => Standing::Wanted,
            GoalNews::Ended(end) => {
                if end.at >= self.session.created_at {
                    self.session.goal_end = Some(end);
                }
                Standing::Nothing
            }
        };
    }

    pub(super) fn waits_for_the_verdict(&mut self) {
        let is_over = self.session.agent_status.is_ended();
        let waits = !is_over && self.verdict.goal != Standing::Nothing;
        self.verdict.looks = waits.then(|| (Instant::now() + LOOKS[0], 0));
    }

    fn looks_at(&self) -> Option<Instant> {
        self.verdict.looks.map(|(at, _)| at)
    }

    pub(super) fn wakes_at(&self) -> Option<Instant> {
        let wakes = [
            self.turns_to_thinking_at(),
            self.looks_at(),
            self.runs_for_sure_at(),
        ];
        wakes.into_iter().flatten().min()
    }

    pub(super) async fn wakes(&mut self, bus: &EventBus) {
        let now = Instant::now();
        if self.turns_to_thinking_at().is_some_and(|at| at <= now) {
            self.thinks_again(bus);
        }
        self.takes_it_for_running(now, bus);
        let Some((_, look)) = self.verdict.looks.filter(|(at, _)| *at <= now) else {
            return;
        };
        let next = look + 1;
        self.verdict.looks = LOOKS.get(next).map(|wait| (now + *wait, next));
        let before = self.session.clone();
        self.catch_up(bus).await;
        self.settle(&before, bus);
    }
}
