use std::sync::Arc;

use ade_core::{EventId, TraceEvent, TraceKind};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, ScrollDelta, VisualTestContext, Window, point, px};

use super::frame;

const NEAR_ENOUGH: f32 = 1.;
const TOLD: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Edge {
    of: EventId,
    is_top: bool,
    at: f32,
}

#[derive(Clone, Debug, Default)]
struct Sight {
    edges: Vec<Edge>,
    height: f32,
}

impl Sight {
    fn shows(&self, edge: &Edge) -> bool {
        edge.at > NEAR_ENOUGH && edge.at < self.height - NEAR_ENOUGH
    }

    fn same(&self, edge: &Edge) -> Option<&Edge> {
        let mut edges = self.edges.iter();
        edges.find(|other| other.of == edge.of && other.is_top == edge.is_top)
    }

    fn drift_to(&self, after: &Sight, by: f32) -> Vec<(EventId, f32)> {
        let pairs = self
            .edges
            .iter()
            .filter_map(|was| Some((was, after.same(was)?)));
        let drift = |(was, is): (&Edge, &Edge)| (is.of, is.at - was.at - by);
        let seen: Vec<_> = pairs
            .clone()
            .filter(|(was, is)| self.shows(was) || after.shows(is))
            .map(drift)
            .collect();
        match seen.is_empty() {
            false => seen,
            true => pairs
                .map(drift)
                .min_by(|one, other| one.1.abs().total_cmp(&other.1.abs()))
                .into_iter()
                .collect(),
        }
    }

    fn lost_in(&self, after: &Sight) -> Option<EventId> {
        let mut seen = self.edges.iter().filter(|edge| self.shows(edge));
        seen.find(|edge| after.same(edge).is_none())
            .map(|edge| edge.of)
    }
}

pub struct Hand {
    told: Vec<Arc<TraceEvent>>,
    pub grows: Option<EventId>,
    steps: usize,
    jumps: Vec<(f32, String)>,
}

impl Hand {
    pub fn over(told: Vec<Arc<TraceEvent>>) -> Self {
        Self {
            told,
            grows: None,
            steps: 0,
            jumps: Vec::new(),
        }
    }

    pub fn hears(&mut self, event: Arc<TraceEvent>) {
        self.told.push(event);
    }

    fn looks(&self, window: &Window) -> Sight {
        let view = window.find(ids::SESSION_TIMELINE).bounds();
        let edges = self.told.iter().flat_map(|event| {
            let id = match event.kind {
                TraceKind::Message => ids::timeline_event(event.id),
                _ => ids::timeline_row(event.id),
            };
            let row = window.try_find(id).map(|found| found.bounds());
            let edge = |is_top: bool, at: Pixels| Edge {
                of: event.id,
                is_top,
                at: f32::from(at - view.top()),
            };
            let grows = self.grows == Some(event.id);
            let ends = row.map(|row| {
                [
                    Some(edge(true, row.top())),
                    (!grows).then(|| edge(false, row.bottom())),
                ]
            });
            ends.into_iter().flatten().flatten()
        });
        Sight {
            edges: edges.collect(),
            height: f32::from(view.size.height),
        }
    }

    fn named(&self, id: EventId) -> String {
        let at = self.told.iter().position(|event| event.id == id);
        let words = at
            .and_then(|at| self.told.get(at))
            .map_or("", |event| event.summary.as_str());
        let words: String = words
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(32)
            .collect();
        format!("{} «{words}»", at.unwrap_or_default())
    }

    fn compares(&mut self, was: &Sight, is: &Sight, by: f32, when: &str) {
        let drift = was.drift_to(is, by);
        let worst = drift
            .iter()
            .max_by(|one, other| one.1.abs().total_cmp(&other.1.abs()));
        if let Some((row, off)) = worst.filter(|(_, off)| off.abs() > NEAR_ENOUGH) {
            let told = format!(
                "step {} by {by}: {off:+.1} pt {when}, row {}",
                self.steps,
                self.named(*row)
            );
            self.jumps.push((*off, told));
        }
    }

    pub fn rolls(&mut self, by: f32, cx: &mut VisualTestContext) -> f32 {
        self.rolls_while(by, |_| (), || 0., cx)
    }

    pub fn rolls_while(
        &mut self,
        by: f32,
        meanwhile: impl FnOnce(&mut VisualTestContext),
        and_then: impl FnOnce() -> f32,
        cx: &mut VisualTestContext,
    ) -> f32 {
        self.steps += 1;
        let was = cx.update(|window, cx| {
            window.render_frame(cx);
            self.looks(window)
        });
        meanwhile(cx);
        let at_once = cx.update(|window, cx| {
            let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
            window.scroll(ids::SESSION_TIMELINE, delta, cx);
            self.looks(window)
        });
        let went = self.travelled(&was, &at_once);
        self.compares(&was, &at_once, self.due(&at_once, by, went), "at once");
        frame(cx);
        frame(cx);
        let rested = cx.update(|window, _| self.looks(window));
        let more = and_then();
        let went = self.travelled(&was, &rested);
        self.compares(&was, &rested, self.due(&rested, by + more, went), "at rest");
        if more == 0.
            && let Some(row) = at_once.lost_in(&rested)
        {
            let told = format!(
                "step {} by {by}: a flash of row {}",
                self.steps,
                self.named(row)
            );
            self.jumps.push((f32::INFINITY, told));
        }
        went
    }

    fn due(&self, sight: &Sight, by: f32, went: f32) -> f32 {
        let is_cut_short = went * by >= 0. && went.abs() < by.abs();
        if is_cut_short && self.is_at_an_end(sight, by) {
            went
        } else {
            by
        }
    }

    fn travelled(&self, was: &Sight, is: &Sight) -> f32 {
        let least = was.drift_to(is, 0.);
        let least = least.iter().map(|(_, off)| *off);
        least
            .min_by(|one, other| one.abs().total_cmp(&other.abs()))
            .unwrap_or_default()
    }

    fn is_at_an_end(&self, sight: &Sight, by: f32) -> bool {
        let end = if by > 0. {
            self.told.first()
        } else {
            self.told.last()
        };
        let end = end.map(|event| event.id);
        sight
            .edges
            .iter()
            .any(|edge| Some(edge.of) == end && sight.shows(edge))
    }

    pub fn held_steady(&self) {
        let sudden = self
            .jumps
            .iter()
            .filter(|(off, _)| off.is_infinite())
            .count();
        let far = self
            .jumps
            .iter()
            .map(|(off, _)| off.abs())
            .filter(|off| off.is_finite());
        let worst = far.fold(0., f32::max);
        let told = |jump: &(f32, String)| format!("  {}", jump.1);
        let first: Vec<_> = self.jumps.iter().take(TOLD).map(told).collect();
        println!(
            "STEADY {} steps, {} jumps, {sudden} flashes, the worst {worst:.1} pt",
            self.steps,
            self.jumps.len() - sudden,
        );
        assert!(
            self.jumps.is_empty(),
            "{} of {} steps went elsewhere, {sudden} of them flashes, the worst by {worst:.1} pt:\n{}",
            self.jumps.len(),
            self.steps,
            first.join("\n")
        );
    }
}
