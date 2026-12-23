#[derive(Clone, Copy, Debug)]
pub(super) struct Span {
    pub from: usize,
    pub to: usize,
    pub least: i32,
    pub pull: i32,
}

impl Span {
    pub(super) fn apart(from: usize, to: usize, least: i32) -> Self {
        Self {
            from,
            to,
            least,
            pull: 0,
        }
    }

    pub(super) fn pulling(self, pull: i32) -> Self {
        Self { pull, ..self }
    }
}

struct Tableau<'a> {
    spans: &'a [Span],
    around: Vec<Vec<usize>>,
    at: Vec<i32>,
    is_tree: Vec<bool>,
    parent: Vec<Option<usize>>,
    order: Vec<usize>,
    first: Vec<usize>,
    last: Vec<usize>,
}

const PIVOTS_EACH: usize = 6;

pub(super) fn settle(count: usize, spans: &[Span]) -> Option<Vec<i32>> {
    let root = count;
    let mut all = spans.to_vec();
    all.extend((0..count).map(|node| Span::apart(root, node, 0)));
    let at = earliest(count + 1, &all)?;
    let mut around = vec![Vec::new(); count + 1];
    for (ix, span) in all.iter().enumerate() {
        around[span.from].push(ix);
        around[span.to].push(ix);
    }
    let mut tableau = Tableau {
        is_tree: vec![false; all.len()],
        spans: &all,
        around,
        at,
        parent: vec![None; count + 1],
        order: Vec::new(),
        first: vec![0; count + 1],
        last: vec![0; count + 1],
    };
    tableau.grow(root);
    tableau.root_at(root);
    for _ in 0..(count + all.len()) * PIVOTS_EACH {
        let Some(leaving) = tableau.leaving() else {
            break;
        };
        if !tableau.pivot(leaving, root) {
            break;
        }
    }
    let mut at = tableau.at;
    at.truncate(count);
    let least = at.iter().copied().min().unwrap_or(0);
    at.iter_mut().for_each(|at| *at -= least);
    Some(at)
}

fn earliest(count: usize, spans: &[Span]) -> Option<Vec<i32>> {
    let mut waits = vec![0usize; count];
    let mut out = vec![Vec::new(); count];
    for (ix, span) in spans.iter().enumerate() {
        waits[span.to] += 1;
        out[span.from].push(ix);
    }
    let mut at = vec![0; count];
    let mut ready: Vec<usize> = (0..count).filter(|node| waits[*node] == 0).collect();
    let mut seen = 0;
    while let Some(node) = ready.pop() {
        seen += 1;
        for ix in &out[node] {
            let span = &spans[*ix];
            at[span.to] = at[span.to].max(at[node] + span.least);
            waits[span.to] -= 1;
            if waits[span.to] == 0 {
                ready.push(span.to);
            }
        }
    }
    (seen == count).then_some(at)
}

impl Tableau<'_> {
    fn slack(&self, ix: usize) -> i32 {
        let span = &self.spans[ix];
        self.at[span.to] - self.at[span.from] - span.least
    }

    fn grow(&mut self, root: usize) {
        let mut inside = vec![false; self.at.len()];
        inside[root] = true;
        let mut members = vec![root];
        while members.len() < self.at.len() {
            let mut from = 0;
            while from < members.len() {
                let node = members[from];
                from += 1;
                for ix in self.around[node].clone() {
                    let span = self.spans[ix];
                    let other = if span.from == node {
                        span.to
                    } else {
                        span.from
                    };
                    if !inside[other] && self.slack(ix) == 0 {
                        inside[other] = true;
                        self.is_tree[ix] = true;
                        members.push(other);
                    }
                }
            }
            let nearest = (0..self.spans.len())
                .filter(|ix| inside[self.spans[*ix].from] != inside[self.spans[*ix].to])
                .min_by_key(|ix| self.slack(*ix));
            let Some(nearest) = nearest else {
                break;
            };
            let slack = self.slack(nearest);
            let by = if inside[self.spans[nearest].to] {
                -slack
            } else {
                slack
            };
            for node in &members {
                self.at[*node] += by;
            }
        }
    }

    fn root_at(&mut self, root: usize) {
        self.order.clear();
        self.parent.iter_mut().for_each(|parent| *parent = None);
        let mut stack = vec![(root, None::<usize>, false)];
        let mut clock = 0;
        while let Some((node, by, done)) = stack.pop() {
            if done {
                self.last[node] = clock;
                self.order.push(node);
                continue;
            }
            clock += 1;
            self.first[node] = clock;
            self.parent[node] = by;
            stack.push((node, by, true));
            for ix in &self.around[node] {
                if self.is_tree[*ix] && Some(*ix) != by {
                    let span = &self.spans[*ix];
                    let other = if span.from == node {
                        span.to
                    } else {
                        span.from
                    };
                    stack.push((other, Some(*ix), false));
                }
            }
        }
    }

    fn is_under(&self, node: usize, top: usize) -> bool {
        self.first[top] <= self.first[node] && self.first[node] <= self.last[top]
    }

    fn leaving(&self) -> Option<usize> {
        let mut lift = vec![0i64; self.at.len()];
        for span in self.spans {
            lift[span.from] += i64::from(span.pull);
            lift[span.to] -= i64::from(span.pull);
        }
        let mut worst = None;
        for node in &self.order {
            let Some(ix) = self.parent[*node] else {
                continue;
            };
            let span = &self.spans[ix];
            let above = if span.from == *node {
                span.to
            } else {
                span.from
            };
            let sum = lift[*node];
            lift[above] += sum;
            let cut = if span.from == *node { sum } else { -sum };
            if cut < worst.map_or(0, |(least, _)| least) {
                worst = Some((cut, ix));
            }
        }
        worst.map(|(_, ix)| ix)
    }

    fn pivot(&mut self, leaving: usize, root: usize) -> bool {
        let span = self.spans[leaving];
        let below = if self.parent[span.from] == Some(leaving) {
            span.from
        } else {
            span.to
        };
        let tail_is_below = below == span.from;
        let entering = (0..self.spans.len())
            .filter(|ix| !self.is_tree[*ix])
            .filter(|ix| {
                let other = &self.spans[*ix];
                let from = self.is_under(other.from, below);
                let to = self.is_under(other.to, below);
                from != to && to == tail_is_below
            })
            .min_by_key(|ix| self.slack(*ix));
        let Some(entering) = entering else {
            return false;
        };
        let slack = self.slack(entering);
        let by = if tail_is_below { -slack } else { slack };
        for node in 0..self.at.len() {
            if self.is_under(node, below) {
                self.at[node] += by;
            }
        }
        self.is_tree[leaving] = false;
        self.is_tree[entering] = true;
        self.root_at(root);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cost(at: &[i32], spans: &[Span]) -> i32 {
        spans
            .iter()
            .map(|span| (at[span.to] - at[span.from]) * span.pull)
            .sum()
    }

    #[test]
    fn a_middle_one_stands_over_the_middle_of_three() {
        let pull = |from, to| Span::apart(from, to, 0).pulling(1);
        let spans = [
            Span::apart(0, 1, 100),
            Span::apart(1, 2, 100),
            pull(4, 0),
            pull(4, 3),
            pull(5, 1),
            pull(5, 3),
            pull(6, 2),
            pull(6, 3),
        ];
        let at = settle(7, &spans).unwrap();
        assert_eq!(at[3], at[1]);
        assert_eq!(cost(&at, &spans), 200);
        for span in &spans {
            assert!(at[span.to] - at[span.from] >= span.least);
        }
    }

    #[test]
    fn a_circle_of_demands_has_no_answer() {
        let spans = [Span::apart(0, 1, 1), Span::apart(1, 0, 1)];
        assert!(settle(2, &spans).is_none());
    }
}
