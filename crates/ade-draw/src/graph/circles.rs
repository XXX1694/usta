pub(super) fn walk(
    heavy: &[Vec<i32>],
    first: usize,
    weak: &impl Fn(usize, usize) -> bool,
) -> Vec<Vec<bool>> {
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
