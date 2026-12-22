use super::Plan;
use super::circles::walk;
use super::rows::{Child, Rows, index};

const TRIES: usize = 48;
const STORY: i32 = 3;

type Demand = (usize, usize, usize);

#[derive(Clone, Copy, Default)]
pub(super) struct Part {
    pub across: f32,
    pub tall: usize,
    pub outer_in: usize,
    pub outer_out: usize,
}

pub(super) struct Sorted {
    pub start: Vec<usize>,
    pub back: Vec<usize>,
    pub folds: usize,
}

pub(super) struct Sorting {
    parts: Vec<Part>,
    ties: Vec<Demand>,
    room: f32,
    gap: f32,
}

impl Sorting {
    pub(super) fn of(
        plan: &Plan,
        rows: &Rows,
        chains: &[Vec<usize>],
        pens: &[Part],
        home: Option<usize>,
        room: f32,
    ) -> Self {
        let children = &rows.children[index(plan, home)];
        let holder = |item: usize| {
            let inner = match home {
                None => chains[item].first(),
                Some(home) => {
                    let at = chains[item].iter().position(|pen| *pen == home);
                    at.and_then(|at| chains[item].get(at + 1))
                }
            };
            let child = inner.map_or(Child::Item(item), |pen| Child::Pen(*pen));
            children.iter().position(|known| *known == child)
        };
        let mut parts: Vec<Part> = children
            .iter()
            .map(|child| match child {
                Child::Item(item) => Part {
                    across: plan.items[*item].extent.across,
                    tall: 1,
                    ..Part::default()
                },
                Child::Pen(pen) => pens[*pen],
            })
            .collect();
        for link in &plan.links {
            let inside = |item: usize| home.is_none_or(|home| chains[item].contains(&home));
            let (from, to) = (inside(link.from), inside(link.to));
            if from
                && !to
                && let Some(at) = holder(link.from)
            {
                parts[at].outer_out += 1;
            }
            if to
                && !from
                && let Some(at) = holder(link.to)
            {
                parts[at].outer_in += 1;
            }
        }
        let ties = plan
            .links
            .iter()
            .enumerate()
            .filter(|(ix, link)| rows.home[*ix] == home && link.from != link.to)
            .filter_map(|(ix, link)| Some((holder(link.from)?, holder(link.to)?, ix)))
            .filter(|(from, to, _)| from != to)
            .collect();
        Self {
            parts,
            ties,
            room,
            gap: plan.gaps.item,
        }
    }

    pub(super) fn outside(&self, plan: &Plan, chains: &[Vec<usize>], pen: usize) -> Part {
        let inside = |item: usize| chains[item].contains(&pen);
        let count = |goes_out: bool| {
            plan.links
                .iter()
                .filter(|link| inside(link.from) == goes_out && inside(link.to) != goes_out)
                .count()
        };
        Part {
            outer_in: count(false),
            outer_out: count(true),
            ..Part::default()
        }
    }

    fn back(&self) -> Vec<bool> {
        let count = self.parts.len();
        let mut heavy = vec![vec![0i32; count]; count];
        for (from, to, _) in &self.ties {
            heavy[*from][*to] += 1;
        }
        let weak = |from: usize, to: usize| heavy[from][to] < heavy[to][from];
        let mut best: Option<(i32, Vec<Vec<bool>>)> = None;
        let worth = |least: i32| least - STORY;
        for first in 0..count {
            let back = walk(&heavy, first, &weak);
            let turned = (0..count)
                .flat_map(|from| (0..count).map(move |to| (from, to)))
                .filter(|(from, to)| back[*from][*to])
                .map(|(from, to)| heavy[from][to])
                .sum();
            if best
                .as_ref()
                .is_none_or(|(least, _)| turned <= worth(*least))
            {
                best = Some((turned, back));
            }
        }
        let back = best.map(|(_, back)| back).unwrap_or_default();
        self.ties
            .iter()
            .map(|(from, to, _)| back[*from][*to])
            .collect()
    }

    pub(super) fn start(&self) -> Sorted {
        let turned = self.back();
        let mut demands: Vec<Demand> = Vec::new();
        for ((from, to, _), back) in self.ties.iter().zip(&turned) {
            let (upper, lower) = if *back { (*to, *from) } else { (*from, *to) };
            demands.push((upper, lower, self.parts[upper].tall));
        }
        let is_tied: Vec<bool> = (0..self.parts.len())
            .map(|part| self.ties.iter().any(|tie| tie.0 == part || tie.1 == part))
            .collect();
        let pulls = demands.clone();
        let mut start = self.lowest(&demands);
        self.tighten(&mut start, &demands, &pulls);
        self.place_loose(&mut start, &is_tied);
        let mut folds = 0;
        for _ in 0..TRIES {
            let Some(more) = self.split(&start, &demands) else {
                break;
            };
            demands.extend(more);
            folds += 1;
            let loose = start.clone();
            start = self.lowest(&demands);
            for (part, start) in start.iter_mut().enumerate() {
                if !is_tied[part] {
                    *start = (*start).max(loose[part]);
                }
            }
            self.tighten(&mut start, &demands, &pulls);
        }
        let back = self
            .ties
            .iter()
            .zip(turned)
            .filter(|(_, back)| *back)
            .map(|((_, _, link), _)| *link)
            .collect();
        let first = start.iter().copied().min().unwrap_or(0);
        start.iter_mut().for_each(|start| *start -= first);
        Sorted { start, back, folds }
    }

    fn lowest(&self, demands: &[Demand]) -> Vec<usize> {
        let mut start = vec![0; self.parts.len()];
        for _ in 0..=self.parts.len() {
            let mut moved = false;
            for (upper, lower, by) in demands {
                if start[*lower] < start[*upper] + by {
                    start[*lower] = start[*upper] + by;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        start
    }

    fn tighten(&self, start: &mut [usize], demands: &[Demand], pulls: &[Demand]) {
        for _ in 0..self.parts.len() {
            let mut moved = false;
            for part in (0..self.parts.len()).rev() {
                let count = |upper: bool| {
                    pulls
                        .iter()
                        .filter(|(from, to, _)| part == if upper { *from } else { *to })
                        .count()
                };
                let (down, up) = (count(true), count(false));
                let latest = demands
                    .iter()
                    .filter(|(upper, _, _)| *upper == part)
                    .map(|(_, lower, by)| start[*lower].saturating_sub(*by))
                    .min();
                if down > up
                    && let Some(latest) = latest
                    && latest > start[part]
                {
                    start[part] = latest;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }

    fn place_loose(&self, start: &mut [usize], is_tied: &[bool]) {
        let tall = (0..self.parts.len())
            .filter(|part| is_tied[*part])
            .map(|part| start[part] + self.parts[part].tall)
            .max();
        let Some(tall) = tall else {
            return;
        };
        for part in (0..self.parts.len()).filter(|part| !is_tied[*part]) {
            let Part {
                outer_in,
                outer_out,
                tall: own,
                ..
            } = self.parts[part];
            start[part] = match (outer_in, outer_out) {
                (0, 0) => tall,
                (0, _) => tall.saturating_sub(own),
                _ => 0,
            };
        }
    }

    pub(super) fn tall(&self, start: &[usize]) -> usize {
        let ends = start.iter().zip(&self.parts);
        ends.map(|(start, part)| start + part.tall)
            .max()
            .unwrap_or(1)
    }

    fn standing_in(&self, start: &[usize], row: usize) -> Vec<usize> {
        (0..self.parts.len())
            .filter(|part| (start[*part]..start[*part] + self.parts[*part].tall).contains(&row))
            .collect()
    }

    fn across(&self, parts: &[usize]) -> f32 {
        let wide: f32 = parts.iter().map(|part| self.parts[*part].across).sum();
        wide + self.gap * (parts.len().max(1) - 1) as f32
    }

    pub(super) fn widest(&self, start: &[usize]) -> f32 {
        (0..self.tall(start))
            .map(|row| self.across(&self.standing_in(start, row)))
            .fold(0.0, f32::max)
    }

    fn split(&self, start: &[usize], demands: &[Demand]) -> Option<Vec<Demand>> {
        for row in 0..self.tall(start) {
            let here = self.standing_in(start, row);
            let across = self.across(&here);
            if across <= self.room {
                continue;
            }
            let mut begins: Vec<usize> = here
                .iter()
                .copied()
                .filter(|part| start[*part] == row)
                .collect();
            if begins.len() < 2 {
                continue;
            }
            let leads = |part: &usize| demands.iter().any(|(upper, _, _)| upper == part);
            begins.sort_by_key(|part| (!leads(part), *part));
            let halves = (across / self.room).ceil().max(2.0) as usize;
            let each = begins.len().div_ceil(halves).max(1);
            let (stay, go) = begins.split_at(each.min(begins.len() - 1));
            let by = stay.iter().map(|part| self.parts[*part].tall).min()?;
            let first = *stay.first()?;
            return Some(go.iter().map(|part| (first, *part, by)).collect());
        }
        None
    }
}
