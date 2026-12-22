use super::Plan;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Child {
    Item(usize),
    Pen(usize),
}

#[derive(Clone, Debug, Default)]
pub(super) struct Rows {
    pub item: Vec<usize>,
    pub pen: Vec<(usize, usize)>,
    pub is_back: Vec<bool>,
    pub home: Vec<Option<usize>>,
    pub children: Vec<Vec<Child>>,
    pub count: usize,
    pub folds: usize,
}

#[derive(Clone, Copy, Default)]
struct Part {
    across: f32,
    tall: usize,
    outer_in: usize,
    outer_out: usize,
}

const TRIES: usize = 48;
const STORY: i32 = 3;

pub(super) fn chain(plan: &Plan, pen: Option<usize>) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut at = pen;
    while let Some(pen) = at {
        chain.push(pen);
        at = plan.pens[pen].parent;
    }
    chain.reverse();
    chain
}

fn index(plan: &Plan, home: Option<usize>) -> usize {
    home.unwrap_or(plan.pens.len())
}

pub(super) fn rows(plan: &Plan) -> Rows {
    let chains: Vec<Vec<usize>> = plan
        .items
        .iter()
        .map(|item| chain(plan, item.pen))
        .collect();
    let mut rows = Rows {
        item: vec![0; plan.items.len()],
        pen: vec![(0, 0); plan.pens.len()],
        is_back: vec![false; plan.links.len()],
        home: plan
            .links
            .iter()
            .map(|link| common(&chains[link.from], &chains[link.to]))
            .collect(),
        children: vec![Vec::new(); plan.pens.len() + 1],
        count: 0,
        folds: 0,
    };
    for (item, chain) in chains.iter().enumerate() {
        let mut home = None;
        for pen in chain {
            let known = &mut rows.children[index(plan, home)];
            if !known.contains(&Child::Pen(*pen)) {
                known.push(Child::Pen(*pen));
            }
            home = Some(*pen);
        }
        rows.children[index(plan, home)].push(Child::Item(item));
    }
    let mut deepest: Vec<usize> = (0..plan.pens.len()).collect();
    deepest.sort_by_key(|pen| std::cmp::Reverse(chain(plan, Some(*pen)).len()));
    let mut parts = vec![Part::default(); plan.pens.len()];
    let mut starts = vec![Vec::new(); plan.pens.len() + 1];
    for home in deepest.into_iter().map(Some).chain([None]) {
        let room = home.map_or(plan.across, |pen| {
            plan.across - plan.pens[pen].room.before - plan.pens[pen].room.after
        });
        let sorted = Sorting::of(plan, &rows, &chains, &parts, home, room);
        let Sorted { start, back, folds } = sorted.start();
        rows.folds += folds;
        for link in back {
            rows.is_back[link] = true;
        }
        if let Some(pen) = home {
            let room = plan.pens[pen].room;
            parts[pen] = Part {
                across: sorted.widest(&start) + room.before + room.after,
                tall: sorted.tall(&start),
                ..sorted.outside(plan, &chains, pen)
            };
        }
        starts[index(plan, home)] = start;
    }
    settle(plan, &mut rows, &starts, &parts, None, 0);
    rows.count = rows.item.iter().max().map_or(0, |last| last + 1);
    rows
}

fn settle(
    plan: &Plan,
    rows: &mut Rows,
    starts: &[Vec<usize>],
    parts: &[Part],
    home: Option<usize>,
    base: usize,
) {
    let at = index(plan, home);
    for (child, start) in rows.children[at].clone().into_iter().zip(&starts[at]) {
        match child {
            Child::Item(item) => rows.item[item] = base + start,
            Child::Pen(pen) => {
                rows.pen[pen] = (base + start, base + start + parts[pen].tall - 1);
                settle(plan, rows, starts, parts, Some(pen), base + start);
            }
        }
    }
}

fn common(one: &[usize], other: &[usize]) -> Option<usize> {
    one.iter()
        .zip(other)
        .take_while(|(one, other)| one == other)
        .last()
        .map(|(pen, _)| *pen)
}

struct Sorted {
    start: Vec<usize>,
    back: Vec<usize>,
    folds: usize,
}

struct Sorting {
    parts: Vec<Part>,
    ties: Vec<(usize, usize, usize)>,
    room: f32,
    gap: f32,
}

impl Sorting {
    fn of(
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

    fn outside(&self, plan: &Plan, chains: &[Vec<usize>], pen: usize) -> Part {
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

    fn start(&self) -> Sorted {
        let turned = self.back();
        let mut demands: Vec<(usize, usize, usize)> = Vec::new();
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

    fn lowest(&self, demands: &[(usize, usize, usize)]) -> Vec<usize> {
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

    fn tighten(
        &self,
        start: &mut [usize],
        demands: &[(usize, usize, usize)],
        pulls: &[(usize, usize, usize)],
    ) {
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

    fn tall(&self, start: &[usize]) -> usize {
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

    fn widest(&self, start: &[usize]) -> f32 {
        (0..self.tall(start))
            .map(|row| self.across(&self.standing_in(start, row)))
            .fold(0.0, f32::max)
    }

    fn split(
        &self,
        start: &[usize],
        demands: &[(usize, usize, usize)],
    ) -> Option<Vec<(usize, usize, usize)>> {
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

fn walk(heavy: &[Vec<i32>], first: usize, weak: &impl Fn(usize, usize) -> bool) -> Vec<Vec<bool>> {
    let count = heavy.len();
    let mut back = vec![vec![false; count]; count];
    let goes = |from: usize, to: usize| heavy[from][to] > 0 && !weak(from, to);
    let is_source = |part: usize| !(0..count).any(|from| goes(from, part));
    let mut roots: Vec<usize> = (0..count).filter(|part| is_source(*part)).collect();
    roots.push(first);
    roots.extend(0..count);
    let mut seen = vec![0u8; count];
    for root in roots {
        if seen[root] > 0 {
            continue;
        }
        let mut stack = vec![(root, 0)];
        seen[root] = 1;
        while let Some((part, next)) = stack.last_mut() {
            let part = *part;
            let Some(to) = (*next..count).find(|to| goes(part, *to)) else {
                seen[part] = 2;
                stack.pop();
                continue;
            };
            *next = to + 1;
            match seen[to] {
                0 => {
                    seen[to] = 1;
                    stack.push((to, 0));
                }
                1 => back[part][to] = true,
                _ => {}
            }
        }
    }
    for (from, row) in heavy.iter().enumerate() {
        for (to, weight) in row.iter().enumerate() {
            if *weight > 0 && weak(from, to) {
                back[from][to] = !back[to][from];
            }
        }
    }
    back
}
