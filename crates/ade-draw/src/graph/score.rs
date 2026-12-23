use super::{Laid, Plan};
use crate::shape::Point;

const CROSSING: f32 = 90.0;
const BEND: f32 = 11.0;
const SHORT: f32 = 26.0;
const JOG: f32 = 18.0;
const LENGTH: f32 = 0.06;
const OVER: f32 = 5.0;
const THROUGH: f32 = 90.0;

type Leg = (Point, Point);

fn legs(points: &[Point]) -> impl Iterator<Item = Leg> + '_ {
    points.windows(2).map(|pair| (pair[0], pair[1]))
}

fn is_level(leg: &Leg) -> bool {
    (leg.0.y - leg.1.y).abs() < 0.25
}

fn crosses(one: &Leg, other: &Leg) -> bool {
    if is_level(one) == is_level(other) {
        return false;
    }
    let (level, plumb) = if is_level(one) {
        (one, other)
    } else {
        (other, one)
    };
    let (x, y) = (plumb.0.x, level.0.y);
    let within = |value: f32, a: f32, b: f32| value > a.min(b) + 0.5 && value < a.max(b) - 0.5;
    within(x, level.0.x, level.1.x) && within(y, plumb.0.y, plumb.1.y)
}

pub(super) fn crossings(plan: &Plan, laid: &Laid) -> usize {
    let mut found = 0;
    for (ix, one) in laid.routes.iter().enumerate() {
        for (at, other) in laid.routes.iter().enumerate().skip(ix + 1) {
            let (a, b) = (&plan.links[ix], &plan.links[at]);
            if a.from == b.from || a.to == b.to {
                continue;
            }
            found += legs(&one.points)
                .flat_map(|leg| legs(&other.points).map(move |other| (leg, other)))
                .filter(|(one, other)| crosses(one, other))
                .count();
        }
    }
    found
}

fn through(plan: &Plan, laid: &Laid) -> usize {
    let inside = |item: usize, pen: usize| {
        let mut at = plan.items[item].pen;
        while let Some(own) = at {
            if own == pen {
                return true;
            }
            at = plan.pens[own].parent;
        }
        false
    };
    let mut found = 0;
    for (route, link) in laid.routes.iter().zip(&plan.links) {
        for (pen, area) in laid.pens.iter().enumerate() {
            if !inside(link.from, pen)
                && !inside(link.to, pen)
                && legs(&route.points).any(|leg| area.is_cut_by(leg.0, leg.1))
            {
                found += 1;
            }
        }
    }
    found
}

pub(super) fn score(plan: &Plan, laid: &Laid) -> f32 {
    let mut sum = laid.crossings as f32 * CROSSING;
    sum += through(plan, laid) as f32 * THROUGH;
    sum += (laid.across - plan.across).max(0.0) * OVER;
    for route in &laid.routes {
        sum += route.points.len().saturating_sub(2) as f32 * BEND;
        let count = route.points.len().saturating_sub(1);
        for (ix, leg) in legs(&route.points).enumerate() {
            let long = leg.0.from(leg.1);
            sum += long * LENGTH;
            if ix > 0 && ix + 1 < count && long < SHORT {
                sum += JOG;
            }
        }
    }
    sum + laid.along * 0.2 + laid.across * 0.1
}
