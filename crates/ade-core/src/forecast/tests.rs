use super::*;
use crate::ids::QueueTaskId;
use crate::time;

const PRICES: [f64; 5] = [0.8, 1.1, 1.4, 2.0, 2.6];
const STEPS: [(u8, f64); 5] = [(4, 3.0), (3, 2.5), (5, 3.5), (6, 3.0), (3, 2.4)];

fn step(rise: u8, dollars: f64, now: DateTime<Utc>) -> PlanStep {
    PlanStep {
        window: PlanWindow::FiveHour,
        resets_at: Some(now + TimeDelta::hours(2)),
        from_at: now - TimeDelta::hours(2),
        to_at: now - TimeDelta::hours(1),
        rise,
        dollars,
    }
}

fn seen(window: PlanWindow, used: u8, now: DateTime<Utc>) -> PlanSeen {
    PlanSeen {
        window,
        used,
        resets_at: Some(now + TimeDelta::hours(2)),
        seen_at: now,
    }
}

struct Told {
    prices: HashMap<ModelChoice, Prices>,
    steps: Vec<PlanStep>,
    seen: Vec<PlanSeen>,
    pays_by_key: bool,
    now: DateTime<Utc>,
}

impl Told {
    fn as_in_the_contract() -> Self {
        let now = time::now();
        let prices = Prices {
            here: PRICES.to_vec(),
            everywhere: PRICES.to_vec(),
        };
        Self {
            prices: HashMap::from([(ModelChoice::Opus, prices)]),
            steps: STEPS.map(|(rise, dollars)| step(rise, dollars, now)).into(),
            seen: vec![seen(PlanWindow::FiveHour, 34, now)],
            pays_by_key: false,
            now,
        }
    }

    fn for_the(&self, models: &[ModelChoice]) -> Forecast {
        let ground = Ground {
            prices: &self.prices,
            steps: &self.steps,
            seen: &self.seen,
            pays_by_key: self.pays_by_key,
            reserve: 20,
            now: self.now,
        };
        Forecast::of(models, &ground)
    }
}

fn percent(low: u32, high: u32, used: u8, may_reach: Option<u8>) -> Expected {
    Expected::Percent {
        window: PlanWindow::FiveHour,
        low,
        high,
        used: Some(used),
        may_reach,
    }
}

#[test]
fn the_vector_of_the_contract_gives_four_to_eight_percent() {
    let told = Told::as_in_the_contract();
    assert_eq!(at_share(&PRICES, LOWER), Some(1.1));
    assert_eq!(at_share(&PRICES, UPPER), Some(2.0));
    let forecast = told.for_the(&[ModelChoice::Opus; 3]);
    assert_eq!(forecast.expected(), percent(4, 8, 34, None));
    assert!(!forecast.is_from_everywhere);
}

#[test]
fn four_tasks_are_not_enough_and_what_is_used_is_still_told() {
    let mut told = Told::as_in_the_contract();
    let few = Prices {
        here: PRICES[..2].to_vec(),
        everywhere: PRICES[..4].to_vec(),
    };
    told.prices.insert(ModelChoice::Opus, few);
    let expected = told.for_the(&[ModelChoice::Opus; 2]).expected();
    let few = Expected::FewTasks {
        model: ModelChoice::Opus,
        finished: 4,
        used: Some(34),
    };
    assert_eq!(expected, few);
}

#[test]
fn the_tasks_of_all_projects_help_and_it_is_told() {
    let mut told = Told::as_in_the_contract();
    let few = Prices {
        here: PRICES[..4].to_vec(),
        everywhere: PRICES.to_vec(),
    };
    told.prices.insert(ModelChoice::Opus, few);
    let forecast = told.for_the(&[ModelChoice::Opus; 3]);
    assert_eq!(forecast.expected(), percent(4, 8, 34, None));
    assert!(forecast.is_from_everywhere);
}

#[test]
fn a_reset_inside_and_a_rise_of_two_points_are_not_taken() {
    let mut told = Told::as_in_the_contract();
    told.steps.pop();
    let now = told.now;
    let mut crossed = step(9, 1.0, now);
    crossed.resets_at = Some(now - TimeDelta::minutes(90));
    let mut old = step(9, 1.0, now);
    (old.from_at, old.to_at) = (now - TimeDelta::days(16), now - TimeDelta::days(15));
    told.steps
        .extend([crossed, old, step(2, 0.1, now), step(5, 0., now)]);
    let expected = told.for_the(&[ModelChoice::Opus; 3]).expected();
    assert_eq!(expected, Expected::FewSteps { used: Some(34) });
    told.steps.push(step(3, 2.4, now));
    let expected = told.for_the(&[ModelChoice::Opus; 3]).expected();
    assert_eq!(expected, percent(4, 8, 34, None));
}

#[test]
fn who_pays_by_key_hears_dollars_and_no_percent() {
    let mut told = Told::as_in_the_contract();
    told.pays_by_key = true;
    let expected = told.for_the(&[ModelChoice::Opus; 3]).expected();
    assert_eq!(expected, Expected::Dollars { low: 3, high: 6 });
}

#[test]
fn a_model_that_is_not_known_is_named_and_left_out() {
    let told = Told::as_in_the_contract();
    let models = [ModelChoice::Opus, ModelChoice::Opus, ModelChoice::Fable];
    let forecast = told.for_the(&models);
    let not_known = NotKnown {
        no: 3,
        model: ModelChoice::Fable,
        finished: 0,
    };
    assert_eq!(forecast.not_known, [not_known]);
    assert_eq!(forecast.expected(), percent(2, 6, 34, None));
}

#[test]
fn what_may_reach_the_reserve_is_told_and_the_nearer_window_speaks() {
    let mut told = Told::as_in_the_contract();
    told.seen = vec![seen(PlanWindow::FiveHour, 72, told.now)];
    let forecast = told.for_the(&[ModelChoice::Opus; 3]);
    assert_eq!(forecast.expected(), percent(4, 8, 72, Some(20)));
    let now = told.now;
    let weekly = STEPS.map(|(_, dollars)| PlanStep {
        window: PlanWindow::Weekly,
        ..step(3, dollars * 10., now)
    });
    told.steps.extend(weekly);
    told.seen = vec![
        seen(PlanWindow::FiveHour, 34, now),
        seen(PlanWindow::Weekly, 71, now),
    ];
    let expected = told.for_the(&[ModelChoice::Opus; 3]).expected();
    let Expected::Percent {
        window,
        used,
        may_reach,
        ..
    } = expected
    else {
        panic!("the week is known: {expected:?}");
    };
    assert_eq!(
        (window, used, may_reach),
        (PlanWindow::Weekly, Some(71), None)
    );
}

impl Told {
    fn for_the_queue(&self, spent: &[f64]) -> (Vec<QueueTaskId>, OfTheQueue) {
        let ids: Vec<QueueTaskId> = spent.iter().map(|_| QueueTaskId::new()).collect();
        let ahead = ids.iter().zip(spent).map(|(id, spent)| Ahead {
            id: *id,
            model: ModelChoice::Opus,
            prices: &self.prices,
            spent: *spent,
        });
        let ahead: Vec<Ahead<'_>> = ahead.collect();
        let ground = Ground {
            prices: &self.prices,
            steps: &self.steps,
            seen: &self.seen,
            pays_by_key: self.pays_by_key,
            reserve: 20,
            now: self.now,
        };
        (ids, OfTheQueue::of(&ahead, &ground))
    }
}

#[test]
fn the_queue_is_told_by_the_same_forecast() {
    let told = Told::as_in_the_contract();
    let (_, queue) = told.for_the_queue(&[0.; 3]);
    assert_eq!(queue.whole, told.for_the(&[ModelChoice::Opus; 3]));
    assert_eq!(queue.left_out, []);
    let (_, begun) = told.for_the_queue(&[9., 0., 0.]);
    assert_eq!(begun.whole, {
        let two = told.for_the(&[ModelChoice::Opus; 2]);
        assert_ne!(two, queue.whole);
        two
    });
}

#[test]
fn the_tasks_behind_the_reserve_are_named_in_their_order() {
    let mut told = Told::as_in_the_contract();
    told.seen = vec![seen(PlanWindow::FiveHour, 75, told.now)];
    let (ids, queue) = told.for_the_queue(&[0.; 4]);
    assert_eq!(
        queue.left_out,
        ids[2..],
        "two fit into the last five percent"
    );
    told.seen = vec![seen(PlanWindow::FiveHour, 73, told.now)];
    let (_, queue) = told.for_the_queue(&[0.; 3]);
    assert_eq!(queue.left_out, []);
    assert_eq!(queue.whole.expected(), percent(4, 8, 73, Some(20)));
    told.pays_by_key = true;
    told.seen = vec![seen(PlanWindow::FiveHour, 99, told.now)];
    assert_eq!(told.for_the_queue(&[0.; 4]).1.left_out, []);
}

#[test]
fn a_queue_of_hundreds_is_told_too() {
    let told = Told::as_in_the_contract();
    let (ids, queue) = told.for_the_queue(&[0.; 300]);
    assert_eq!(queue.left_out.last(), ids.last());
}

#[test]
fn with_little_known_nobody_is_named() {
    let mut told = Told::as_in_the_contract();
    told.seen = vec![seen(PlanWindow::FiveHour, 79, told.now)];
    told.steps.clear();
    let (_, queue) = told.for_the_queue(&[0.; 5]);
    assert_eq!(queue.left_out, []);
    let few = Expected::FewSteps { used: Some(79) };
    assert_eq!(queue.whole.expected(), few);
}
