use std::ops::Range;

use super::sought::Sought;

const LONGEST: usize = 90;
const BEFORE: usize = 24;
const CUT: char = '…';

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Excerpt {
    pub text: String,
    pub lit: Vec<Range<usize>>,
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn excerpt(text: &str, sought: &Sought) -> Excerpt {
    let line = one_line(text);
    let first = sought
        .found_in(&line)
        .first()
        .map_or(0, |found| found.start);
    let from = start_of_the_cut(&line, first);
    let mut cut: String = line[from..].chars().take(LONGEST).collect();
    let goes_on = from + cut.len() < line.len();
    if goes_on && let Some(at) = cut.rfind(' ').filter(|at| *at > cut.len() / 2) {
        cut.truncate(at);
    }
    let mut told = String::with_capacity(cut.len() + 2 * CUT.len_utf8());
    if from > 0 {
        told.push(CUT);
    }
    told.push_str(&cut);
    if goes_on {
        told.push(CUT);
    }
    Excerpt {
        lit: sought.found_in(&told),
        text: told,
    }
}

fn start_of_the_cut(line: &str, first: usize) -> usize {
    let before: Vec<usize> = line[..first].char_indices().map(|(at, _)| at).collect();
    let is_near = before.len() <= BEFORE;
    if is_near || line.chars().count() <= LONGEST {
        return 0;
    }
    let from = before[before.len() - BEFORE];
    let word = line[from..first].find(' ').map(|at| from + at + 1);
    word.unwrap_or(from)
}
