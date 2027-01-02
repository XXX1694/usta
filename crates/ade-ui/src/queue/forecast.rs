use ade_core::forecast::{ENOUGH, OfTheQueue};
use ade_core::{Expected, PlanWindow};
use ade_words as say;
use ade_words::figures;

use super::words::name_of;
use crate::cockpit::Queued;

const NAMED: usize = 2;

fn names(forecast: &OfTheQueue, queued: &Queued) -> Option<String> {
    let known = forecast.left_out.iter();
    let known = known.filter_map(|id| name_of(*id, queued));
    let named: Vec<String> = known.take(NAMED).map(say::queue::in_quotes).collect();
    let more = forecast.left_out.len().saturating_sub(named.len());
    let named = named.join(", ");
    (!named.is_empty()).then(|| match more {
        0 => named,
        more => say::queue::names_and_more(more, named),
    })
}

fn of_the_reserve(kept: u8, left_out: Option<String>) -> String {
    match (kept, left_out) {
        (0, None) => say::queue::may_use_the_plan_up().to_owned(),
        (0, Some(names)) => say::queue::will_not_fit_the_plan(names),
        (kept, None) => say::queue::may_reach_the_reserve(kept),
        (kept, Some(names)) => say::queue::will_not_come_before_the_reserve(kept, names),
    }
}

pub fn knows_enough(forecast: &OfTheQueue) -> bool {
    let expected = forecast.whole.expected();
    !matches!(
        expected,
        Expected::FewTasks { .. } | Expected::FewSteps { .. }
    )
}

pub fn told(forecast: &OfTheQueue, queued: &Queued) -> String {
    let whole = &forecast.whole;
    let mut said = match whole.expected() {
        Expected::Percent {
            window,
            low,
            high,
            may_reach,
            ..
        } => {
            let takes = match window {
                PlanWindow::Weekly => say::queue::takes_of_the_week(figures::between(low, high)),
                _ => say::queue::takes_of_five_hours(figures::between(low, high)),
            };
            let reserve = may_reach.map(|kept| of_the_reserve(kept, names(forecast, queued)));
            [Some(takes), reserve].into_iter().flatten().collect()
        }
        Expected::Dollars { low, high } => {
            vec![say::queue::takes_dollars(figures::between(low, high))]
        }
        Expected::FewTasks {
            model, finished, ..
        } => vec![say::queue::few_finished(finished, model.label(), ENOUGH)],
        Expected::FewSteps { .. } => vec![say::queue::few_seen_of_the_plan().to_owned()],
    };
    let not_counted = whole.not_known.first().filter(|_| whole.dollars.is_some());
    said.extend(
        not_counted
            .map(|first| say::queue::not_counted(whole.not_known.len(), first.model.label())),
    );
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use ade_core::forecast::{Ahead, Ground, PlanStep, Prices};
    use ade_core::{BusEvent, ModelChoice, PlanSeen, ProjectId, QueueDraft, QueuedTask, time};
    use ade_words::{Tongue, said_in};
    use chrono::TimeDelta;

    use super::*;

    const NAMES: [&str; 5] = ["Receipts", "Exporter", "Invoices", "Refunds", "Shell"];

    struct Night {
        queued: Queued,
        tasks: Vec<QueuedTask>,
        prices: HashMap<ModelChoice, Prices>,
        steps: Vec<PlanStep>,
        used: u8,
    }

    impl Night {
        fn of(finished: usize, used: u8) -> Self {
            let now = time::now();
            let step = |_| PlanStep {
                window: PlanWindow::FiveHour,
                resets_at: None,
                from_at: now - TimeDelta::hours(2),
                to_at: now - TimeDelta::hours(1),
                rise: 5,
                dollars: 1.,
            };
            let paid = Prices {
                here: Vec::new(),
                everywhere: vec![1.; finished],
            };
            let project = ProjectId::new();
            let tasks = (0..).zip(NAMES).map(|(at, name)| {
                let mut draft = QueueDraft::new(project, name);
                draft.model = ModelChoice::Opus;
                QueuedTask::new(draft, at, now)
            });
            let tasks: Vec<QueuedTask> = tasks.collect();
            let mut queued = Queued::default();
            for task in &tasks {
                queued.hears(&BusEvent::QueueTask(Arc::new(task.clone())));
            }
            Self {
                queued,
                tasks,
                prices: HashMap::from([(ModelChoice::Opus, paid)]),
                steps: (0..5).map(step).collect(),
                used,
            }
        }

        fn told(&self) -> String {
            let ahead = self.tasks.iter().map(|task| Ahead {
                id: task.id,
                model: task.model,
                prices: &self.prices,
                spent: 0.,
            });
            let ahead: Vec<Ahead<'_>> = ahead.collect();
            let now = time::now();
            let ground = Ground {
                prices: &self.prices,
                steps: &self.steps,
                seen: &[PlanSeen {
                    window: PlanWindow::FiveHour,
                    used: self.used,
                    resets_at: None,
                    seen_at: now,
                }],
                pays_by_key: false,
                reserve: 20,
                now,
            };
            told(&OfTheQueue::of(&ahead, &ground), &self.queued)
        }
    }

    #[test]
    fn the_head_says_how_much_the_queue_takes_and_who_stays_behind() {
        said_in(Tongue::English, || {
            assert_eq!(
                Night::of(5, 10).told(),
                "The queue takes about 25% of the 5-hour limit."
            );
            let behind = "The queue takes about 25% of the 5-hour limit. \
                 May not run before your 20% is reached: “Exporter”, “Invoices” and 2 more.";
            assert_eq!(Night::of(5, 72).told(), behind);
            let few = "Too little data for a forecast: \
                 2 finished tasks on Opus, 5 are needed.";
            assert_eq!(Night::of(2, 72).told(), few);
            let mut unseen = Night::of(5, 72);
            unseen.steps.clear();
            assert!(unseen.told().starts_with("Too little data for a forecast"));
        });
    }

    #[test]
    fn a_model_nobody_knows_is_not_counted_and_it_is_told() {
        said_in(Tongue::English, || {
            let mut night = Night::of(5, 10);
            for task in &mut night.tasks[3..] {
                task.model = ModelChoice::Haiku;
            }
            let told = night.told();
            assert!(
                told.ends_with("2 tasks are not counted, too little data on Haiku."),
                "{told}"
            );
        });
    }
}
