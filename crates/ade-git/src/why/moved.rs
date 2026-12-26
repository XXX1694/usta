use std::collections::HashMap;

use super::sheet::Line;

const FEWEST_LINES: usize = 2;
const FEWEST_LETTERS: usize = 24;

fn letters(lines: &[Line]) -> usize {
    let text = lines.iter().flat_map(|line| line.text.chars());
    text.filter(|letter| letter.is_alphanumeric()).count()
}

pub(super) fn what_moved(lines: &mut [Line], is_new: impl Fn(&Line) -> bool, fallen: &[Vec<Line>]) {
    let mut places: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
    for (run, stood) in fallen.iter().enumerate() {
        for (at, line) in stood.iter().enumerate() {
            places
                .entry(line.text.as_str())
                .or_default()
                .push((run, at));
        }
    }
    let mut used: Vec<Vec<bool>> = fallen.iter().map(|run| vec![false; run.len()]).collect();
    let mut at = 0;
    while at < lines.len() {
        if !is_new(&lines[at]) {
            at += 1;
            continue;
        }
        let known = places.get(lines[at].text.as_str()).into_iter().flatten();
        let long = |(run, from): (usize, usize)| {
            let stood = fallen[run][from..].iter().zip(&used[run][from..]);
            let here = lines[at..].iter().zip(stood);
            here.take_while(|(line, (stood, used))| {
                is_new(line) && !**used && line.text == stood.text
            })
            .count()
        };
        let best = known.map(|place| (long(*place), *place));
        let best =
            best.max_by_key(|(long, (run, from))| (*long, usize::MAX - run, usize::MAX - from));
        let Some((long, (run, from))) = best.filter(|(long, _)| *long >= FEWEST_LINES) else {
            at += 1;
            continue;
        };
        if letters(&lines[at..at + long]) < FEWEST_LETTERS {
            at += 1;
            continue;
        }
        for step in 0..long {
            used[run][from + step] = true;
            lines[at + step].source = fallen[run][from + step].source;
        }
        at += long;
    }
}
