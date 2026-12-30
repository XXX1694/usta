mod queue;

use std::collections::HashMap;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::model::ModelChoice;
use crate::queue::{PlanSeen, PlanWindow};

pub use self::queue::{Ahead, OfTheQueue};

pub const ENOUGH: usize = 5;
pub const PRICES_OF: TimeDelta = TimeDelta::days(30);
pub const STEPS_OF: TimeDelta = TimeDelta::days(14);
pub const LEAST_RISE: u8 = 3;

const LOWER: f64 = 0.25;
const MIDDLE: f64 = 0.5;
const UPPER: f64 = 0.75;
const WHOLE: u8 = 100;
const ROUNDING: f64 = 1e-9;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanStep {
    pub window: PlanWindow,
    pub resets_at: Option<DateTime<Utc>>,
    pub from_at: DateTime<Utc>,
    pub to_at: DateTime<Utc>,
    pub rise: u8,
    pub dollars: f64,
}

impl PlanStep {
    fn percent_for_a_dollar(&self, window: &PlanWindow, now: DateTime<Utc>) -> Option<f64> {
        let had_a_reset = |reset: DateTime<Utc>| reset > self.from_at && reset <= self.to_at;
        let counts = self.window == *window
            && self.rise >= LEAST_RISE
            && self.dollars > 0.
            && now - self.to_at <= STEPS_OF
            && !self.resets_at.is_some_and(had_a_reset);
        counts.then(|| f64::from(self.rise) / self.dollars)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prices {
    pub here: Vec<f64>,
    pub everywhere: Vec<f64>,
}

pub struct Ground<'a> {
    pub prices: &'a HashMap<ModelChoice, Prices>,
    pub steps: &'a [PlanStep],
    pub seen: &'a [PlanSeen],
    pub pays_by_key: bool,
    pub reserve: u8,
    pub now: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub low: f64,
    pub high: f64,
}

impl Span {
    fn without(self, spent: f64) -> Self {
        Self {
            low: (self.low - spent).max(0.),
            high: (self.high - spent).max(0.),
        }
    }

    fn times(self, by: f64) -> Self {
        Self {
            low: self.low * by,
            high: self.high * by,
        }
    }

    pub fn whole(self) -> (u32, u32) {
        let whole = |value: f64| value.clamp(0., f64::from(u32::MAX)) as u32;
        let low = whole((self.low + ROUNDING).floor());
        (low, whole((self.high - ROUNDING).ceil()).max(low))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotKnown {
    pub no: u8,
    pub model: ModelChoice,
    pub finished: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OfAWindow {
    pub window: PlanWindow,
    #[serde(default)]
    pub percent: Option<Span>,
    #[serde(default)]
    pub used: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Forecast {
    #[serde(default)]
    pub dollars: Option<Span>,
    #[serde(default)]
    pub windows: Vec<OfAWindow>,
    #[serde(default)]
    pub not_known: Vec<NotKnown>,
    #[serde(default)]
    pub is_from_everywhere: bool,
    #[serde(default)]
    pub pays_by_key: bool,
    #[serde(default)]
    pub reserve: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expected {
    Percent {
        window: PlanWindow,
        low: u32,
        high: u32,
        used: Option<u8>,
        may_reach: Option<u8>,
    },
    Dollars {
        low: u32,
        high: u32,
    },
    FewTasks {
        model: ModelChoice,
        finished: usize,
        used: Option<u8>,
    },
    FewSteps {
        used: Option<u8>,
    },
}

fn at_share(values: &[f64], share: f64) -> Option<f64> {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|it| it.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    let last = sorted.len().checked_sub(1)?;
    let place = share * last as f64;
    let (below, above) = (place.floor() as usize, place.ceil() as usize);
    let (below, above) = (sorted[below], sorted[above.min(last)]);
    Some(below + (above - below) * place.fract())
}

fn enough(values: &[f64]) -> bool {
    values.len() >= ENOUGH
}

impl Ground<'_> {
    fn price_of(
        &self,
        model: ModelChoice,
        prices: &HashMap<ModelChoice, Prices>,
    ) -> Result<(Span, bool), usize> {
        let Some(prices) = prices.get(&model) else {
            return Err(0);
        };
        let (values, is_from_everywhere) = match enough(&prices.here) {
            true => (&prices.here, false),
            false => (&prices.everywhere, true),
        };
        let span = Option::zip(at_share(values, LOWER), at_share(values, UPPER));
        match span.filter(|_| enough(values)) {
            Some((low, high)) => Ok((Span { low, high }, is_from_everywhere)),
            None => Err(values.len()),
        }
    }

    fn percent_for_a_dollar(&self, window: &PlanWindow) -> Option<f64> {
        let steps = self.steps.iter();
        let rates = steps.filter_map(|step| step.percent_for_a_dollar(window, self.now));
        let rates: Vec<f64> = rates.collect();
        at_share(&rates, MIDDLE).filter(|_| enough(&rates))
    }

    fn used(&self, window: &PlanWindow) -> Option<u8> {
        let mut seen = self.seen.iter();
        let seen = seen.find(|seen| seen.window == *window)?;
        Some(seen.used_at(self.now))
    }
}

#[derive(Default)]
struct Sum {
    dollars: Option<Span>,
    not_known: Vec<NotKnown>,
    is_from_everywhere: bool,
}

impl Sum {
    fn adds(&mut self, no: u8, model: ModelChoice, price: Result<(Span, bool), usize>, spent: f64) {
        match price {
            Ok((price, from_everywhere)) => {
                let price = price.without(spent);
                let before = self.dollars.unwrap_or(Span { low: 0., high: 0. });
                self.dollars = Some(Span {
                    low: before.low + price.low,
                    high: before.high + price.high,
                });
                self.is_from_everywhere |= from_everywhere;
            }
            Err(finished) => self.not_known.push(NotKnown {
                no,
                model,
                finished,
            }),
        }
    }

    fn on(self, ground: &Ground<'_>) -> Forecast {
        let windows = [PlanWindow::FiveHour, PlanWindow::Weekly];
        let windows = windows.map(|window| OfAWindow {
            percent: Option::zip(self.dollars, ground.percent_for_a_dollar(&window))
                .map(|(dollars, rate)| dollars.times(rate)),
            used: ground.used(&window),
            window,
        });
        Forecast {
            dollars: self.dollars,
            windows: windows.into(),
            not_known: self.not_known,
            is_from_everywhere: self.is_from_everywhere,
            pays_by_key: ground.pays_by_key,
            reserve: ground.reserve,
        }
    }
}

impl Forecast {
    pub fn of(models: &[ModelChoice], ground: &Ground<'_>) -> Self {
        let mut sum = Sum::default();
        for (no, model) in (1..).zip(models) {
            sum.adds(no, *model, ground.price_of(*model, ground.prices), 0.);
        }
        sum.on(ground)
    }

    fn nearest(&self) -> Option<(&OfAWindow, Span)> {
        let known = self.windows.iter();
        let known = known.filter_map(|window| Some((window, window.percent?)));
        let comes_to = |(window, percent): &(&OfAWindow, Span)| {
            f64::from(window.used.unwrap_or_default()) + percent.high
        };
        known.reduce(|one, other| match comes_to(&other) > comes_to(&one) {
            true => other,
            false => one,
        })
    }

    pub fn used(&self) -> Option<u8> {
        self.windows.iter().find_map(|window| window.used)
    }

    pub fn expected(&self) -> Expected {
        let used = self.used();
        let Some(dollars) = self.dollars else {
            let first = self.not_known.first();
            return Expected::FewTasks {
                model: first.map_or_else(ModelChoice::default, |it| it.model),
                finished: first.map_or(0, |it| it.finished),
                used,
            };
        };
        if self.pays_by_key {
            let (low, high) = dollars.whole();
            return Expected::Dollars { low, high };
        }
        let Some((window, percent)) = self.nearest() else {
            return Expected::FewSteps { used };
        };
        let (low, high) = percent.whole();
        let line = u32::from(WHOLE.saturating_sub(self.reserve));
        let comes_to = u32::from(window.used.unwrap_or_default()) + high;
        Expected::Percent {
            window: window.window.clone(),
            low,
            high,
            used: window.used,
            may_reach: (comes_to >= line).then_some(self.reserve),
        }
    }
}

#[cfg(test)]
mod tests;
