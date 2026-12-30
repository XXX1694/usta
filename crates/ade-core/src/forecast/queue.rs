use std::collections::HashMap;
use std::iter::repeat;

use super::{Forecast, Ground, Prices, Sum, WHOLE};
use crate::ids::QueueTaskId;
use crate::model::ModelChoice;
use crate::queue::PlanWindow;

#[derive(Clone, Copy, Debug)]
pub struct Ahead<'a> {
    pub id: QueueTaskId,
    pub model: ModelChoice,
    pub prices: &'a HashMap<ModelChoice, Prices>,
    pub spent: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OfTheQueue {
    pub whole: Forecast,
    pub left_out: Vec<QueueTaskId>,
}

impl OfTheQueue {
    pub fn of(ahead: &[Ahead<'_>], ground: &Ground<'_>) -> Self {
        let windows = [PlanWindow::FiveHour, PlanWindow::Weekly].map(|window| {
            let used = f64::from(ground.used(&window).unwrap_or_default());
            (ground.percent_for_a_dollar(&window), used)
        });
        let line = f64::from(WHOLE.saturating_sub(ground.reserve));
        let is_past_the_line = |sum: &Sum| {
            let middle = sum.dollars.map(|dollars| (dollars.low + dollars.high) / 2.);
            let comes_to = |(rate, used): &(Option<f64>, f64)| {
                rate.zip(middle)
                    .map(|(rate, dollars)| used + dollars * rate)
            };
            windows.iter().filter_map(comes_to).any(|to| to > line)
        };
        let (mut sum, mut left_out) = (Sum::default(), Vec::new());
        let numbers = (1..=u8::MAX).chain(repeat(u8::MAX));
        for (no, task) in numbers.zip(ahead) {
            sum.adds(
                no,
                task.model,
                ground.price_of(task.model, task.prices),
                task.spent,
            );
            if !ground.pays_by_key && is_past_the_line(&sum) {
                left_out.push(task.id);
            }
        }
        Self {
            whole: sum.on(ground),
            left_out,
        }
    }
}
