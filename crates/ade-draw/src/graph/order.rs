use super::cells::Cells;
use super::cost::Judge;
use super::rows::Child;
use super::{Care, Laid, Plan, drawn};

const LOOKS: usize = 1_600;
const TRIALS: usize = 160;
const SWEEPS: usize = 6;

pub(super) fn best(plan: &Plan, cells: &Cells, care: Care) -> Laid {
    let judge = Judge::new(plan, cells);
    let mut best: Option<(f32, Laid, Vec<Vec<Child>>)> = None;
    for start in [cells.children.clone(), swept(plan, cells)] {
        let mut search = Search {
            judge: &judge,
            children: start,
            looks: LOOKS,
            count: cells.cells.len(),
        };
        search.improve();
        let (score, laid) = drawn(plan, cells, &search.at());
        if best.as_ref().is_none_or(|(least, _, _)| score < *least) {
            best = Some((score, laid, search.children));
        }
    }
    match (best, care) {
        (Some((_, laid, _)), Care::Rough) => laid,
        (Some((score, laid, children)), Care::Fine) => {
            polished(plan, cells, children, (score, laid))
        }
        (None, _) => Laid::default(),
    }
}

fn polished(
    plan: &Plan,
    cells: &Cells,
    mut children: Vec<Vec<Child>>,
    (mut score, mut laid): (f32, Laid),
) -> Laid {
    let count = cells.cells.len();
    let mut looks = TRIALS;
    loop {
        let before = score;
        for home in 0..children.len() {
            for reach in 1..children[home].len() {
                for from in 0..children[home].len() - reach {
                    for (take, put) in [(from, from + reach), (from + reach, from)] {
                        if looks == 0 {
                            return laid;
                        }
                        let mut tried = children.clone();
                        let child = tried[home].remove(take);
                        tried[home].insert(put, child);
                        if !changes(cells, &flat(&children, count), &flat(&tried, count)) {
                            continue;
                        }
                        looks -= 1;
                        let (now, drawn) = drawn(plan, cells, &flat(&tried, count));
                        if now + 0.5 < score {
                            (score, laid, children) = (now, drawn, tried);
                        }
                    }
                }
            }
        }
        if score >= before {
            return laid;
        }
    }
}

fn changes(cells: &Cells, one: &[usize], other: &[usize]) -> bool {
    (0..cells.rows).any(|row| cells.in_row(row, one) != cells.in_row(row, other))
}

fn flat(children: &[Vec<Child>], count: usize) -> Vec<usize> {
    fn walk(children: &[Vec<Child>], home: usize, next: &mut usize, at: &mut [usize]) {
        for child in &children[home] {
            match child {
                Child::Item(cell) => {
                    at[*cell] = *next;
                    *next += 1;
                }
                Child::Pen(pen) => walk(children, *pen, next, at),
            }
        }
    }
    let mut at = vec![0; count];
    walk(children, children.len() - 1, &mut 0, &mut at);
    at
}

fn swept(plan: &Plan, cells: &Cells) -> Vec<Vec<Child>> {
    let mut children = cells.children.clone();
    let count = cells.cells.len();
    let mut near = vec![Vec::new(); count];
    for step in cells.steps.iter().flatten() {
        near[step.upper].push(step.lower);
        near[step.lower].push(step.upper);
    }
    for _ in 0..SWEEPS {
        let at = flat(&children, count);
        let pull: Vec<f32> = (0..count)
            .map(|cell| {
                let own = at[cell] as f32;
                let sum: f32 = near[cell].iter().map(|other| at[*other] as f32).sum();
                (own + sum) / (near[cell].len() + 1) as f32
            })
            .collect();
        for home in &mut children {
            let key = |child: &Child| match child {
                Child::Item(cell) => pull[*cell],
                Child::Pen(pen) => {
                    let inside: Vec<f32> = (0..count)
                        .filter(|cell| cells.cells[*cell].chain.contains(pen))
                        .map(|cell| pull[cell])
                        .collect();
                    inside.iter().sum::<f32>() / inside.len().max(1) as f32
                }
            };
            let mut keyed: Vec<(f32, Child)> =
                home.iter().map(|child| (key(child), *child)).collect();
            keyed.sort_by(|one, other| one.0.total_cmp(&other.0));
            *home = keyed.into_iter().map(|(_, child)| child).collect();
        }
    }
    debug_assert_eq!(children.len(), plan.pens.len() + 1);
    children
}

struct Search<'a> {
    judge: &'a Judge<'a>,
    children: Vec<Vec<Child>>,
    looks: usize,
    count: usize,
}

impl Search<'_> {
    fn at(&self) -> Vec<usize> {
        flat(&self.children, self.count)
    }

    fn improve(&mut self) {
        let mut cost = self.judge.cost(&self.at());
        loop {
            let before = cost;
            for home in 0..self.children.len() {
                cost = self.shuffle(home, cost);
            }
            if cost >= before || self.looks == 0 {
                return;
            }
        }
    }

    fn shuffle(&mut self, home: usize, mut cost: f32) -> f32 {
        for reach in 1..self.children[home].len() {
            for from in 0..self.children[home].len() {
                for to in [from.checked_sub(reach), from.checked_add(reach)] {
                    let Some(to) = to.filter(|to| *to < self.children[home].len()) else {
                        continue;
                    };
                    if self.looks == 0 {
                        return cost;
                    }
                    self.looks -= 1;
                    let child = self.children[home].remove(from);
                    self.children[home].insert(to, child);
                    let tried = self.judge.cost(&self.at());
                    if tried + 0.01 < cost {
                        cost = tried;
                    } else {
                        let child = self.children[home].remove(to);
                        self.children[home].insert(from, child);
                    }
                }
            }
        }
        cost
    }
}
