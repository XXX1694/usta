use super::Plan;
use super::sorting::{Part, Sorted, Sorting};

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

pub(super) fn index(plan: &Plan, home: Option<usize>) -> usize {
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
