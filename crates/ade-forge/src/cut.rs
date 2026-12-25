use std::borrow::Cow;
use std::ops::Range;

const ERROR: &str = "##[error]";
const EXITED: &str = "##[error]Process completed with exit code";
const MARK: &str = "##[";
const MARK_ENDS: char = ']';
const BEFORE: [usize; 4] = [60, 30, 12, 4];
const AFTER: usize = 5;
const FIRST_ERRORS: usize = 3;
const LAST_LINES: usize = 80;
const MOST_LINES: usize = 290;
const MOST_BYTES: usize = 23 * 1024;
const LONGEST: usize = 500;
const LEFT_OUT: &str = "…";
const SPELLED_ESCAPE: &str = "^[[";
const SAYS_WHY: [&str; 9] = [
    "error:",
    "error[",
    "Error:",
    "FAILED",
    "failed",
    "panicked",
    "Traceback",
    "Exception",
    "AssertionError",
];
const TIDIES_UP: [&str; 3] = [
    "Terminate orphan process",
    "Post job cleanup",
    "Cleaning up",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cut {
    pub step: Option<String>,
    pub text: String,
    pub near: String,
}

struct Line<'a> {
    step: &'a str,
    text: &'a str,
}

fn without_its_time(text: &str) -> &str {
    let text = text.trim_start_matches('\u{feff}');
    let Some((time, rest)) = text.split_once(' ') else {
        return match is_a_time(text) {
            true => "",
            false => text,
        };
    };
    match is_a_time(time) {
        true => rest,
        false => text,
    }
}

fn is_a_time(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() >= 20 && bytes[4] == b'-' && bytes[10] == b'T' && word.ends_with('Z')
}

fn line_of(raw: &str) -> Line<'_> {
    let mut parts = raw.splitn(3, '\t');
    let (first, step, rest) = (parts.next(), parts.next(), parts.next());
    match (first, step, rest) {
        (Some(_), Some(step), Some(rest)) if without_its_time(rest).len() < rest.len() => Line {
            step,
            text: without_its_time(rest),
        },
        _ => Line {
            step: "",
            text: without_its_time(raw),
        },
    }
}

fn is_noise(text: &str) -> bool {
    let is_a_mark = text.starts_with(MARK) && !text.starts_with(ERROR);
    is_a_mark && text.ends_with(MARK_ENDS) || TIDIES_UP.iter().any(|tidies| text.contains(tidies))
}

fn shown(text: &str) -> &str {
    let is_a_mark = text.starts_with(MARK) && !text.starts_with(ERROR);
    let after = text.split_once(MARK_ENDS).filter(|_| is_a_mark);
    let text = after.map_or(text, |(_, after)| after);
    match text.char_indices().nth(LONGEST) {
        Some((at, _)) => &text[..at],
        None => text,
    }
}

fn first_and_last(places: &[usize]) -> Vec<usize> {
    let mut kept: Vec<usize> = places.iter().take(FIRST_ERRORS).copied().collect();
    kept.extend(places.last().filter(|last| !kept.contains(last)).copied());
    kept
}

fn where_it_says_why(lines: &[Line<'_>]) -> Vec<usize> {
    let says = |text: &str| SAYS_WHY.iter().any(|word| text.contains(word));
    let such = lines.iter().enumerate();
    let such = such.filter(|(_, line)| says(line.text) && !line.text.starts_with(ERROR));
    such.map(|(at, _)| at).collect()
}

fn errors(lines: &[Line<'_>]) -> Vec<usize> {
    let marked = lines.iter().enumerate();
    let marked = marked.filter(|(_, line)| line.text.starts_with(ERROR));
    let marked: Vec<usize> = marked.map(|(at, _)| at).collect();
    let is_only_the_end = marked.iter().all(|at| lines[*at].text.starts_with(EXITED));
    let mut places = first_and_last(&marked);
    if is_only_the_end {
        places.extend(first_and_last(&where_it_says_why(lines)));
    }
    places.sort_unstable();
    places.dedup();
    places
}

fn windows(places: &[usize], before: usize, all: usize) -> Vec<Range<usize>> {
    let mut windows: Vec<Range<usize>> = Vec::new();
    for at in places {
        let window = at.saturating_sub(before)..(at + AFTER + 1).min(all);
        match windows.last_mut() {
            Some(last) if window.start <= last.end => last.end = last.end.max(window.end),
            _ => windows.push(window),
        }
    }
    windows
}

fn written(lines: &[Line<'_>], windows: &[Range<usize>]) -> Vec<String> {
    let mut told: Vec<String> = Vec::new();
    for window in windows {
        if !told.is_empty() {
            told.push(LEFT_OUT.to_owned());
        }
        let inside = lines[window.clone()].iter();
        let inside = inside.filter(|line| !is_noise(line.text));
        told.extend(inside.map(|line| shown(line.text).to_owned()));
    }
    told
}

fn fits(lines: &[String]) -> bool {
    let bytes: usize = lines.iter().map(|line| line.len() + 1).sum();
    lines.len() <= MOST_LINES && bytes <= MOST_BYTES
}

fn near(lines: &[Line<'_>], at: usize, most: usize) -> String {
    let before = lines[..=at].iter().rev();
    let before = before.filter(|line| !is_noise(line.text) && !line.text.trim().is_empty());
    let mut kept: Vec<&str> = before.take(most).map(|line| shown(line.text)).collect();
    kept.reverse();
    kept.join("\n")
}

fn without_spelled_colours(log: &str) -> Cow<'_, str> {
    let mut parts = log.split(SPELLED_ESCAPE);
    let first = parts.next().unwrap_or_default();
    let mut text = String::new();
    for part in parts {
        let is_a_number = |sign: char| sign.is_ascii_digit() || sign == ';';
        let after = part.trim_start_matches(is_a_number);
        match after.strip_prefix(['m', 'K']) {
            Some(after) => text.push_str(after),
            None => text.extend([SPELLED_ESCAPE, part]),
        }
    }
    match first.len() == log.len() {
        true => Cow::Borrowed(log),
        false => Cow::Owned(format!("{first}{text}")),
    }
}

pub fn cut(log: &str, most_near: usize) -> Option<Cut> {
    let log = without_spelled_colours(log);
    let lines: Vec<Line<'_>> = log.lines().map(line_of).collect();
    let last = lines.iter().rposition(|line| !is_noise(line.text))?;
    let places = errors(&lines);
    let Some(first) = places.first().copied() else {
        let from = (last + 1).saturating_sub(LAST_LINES);
        let tail = Range {
            start: from,
            end: last + 1,
        };
        let text = written(&lines, &[tail]).join("\n");
        return (!text.trim().is_empty()).then(|| Cut {
            step: None,
            near: near(&lines, last, most_near),
            text,
        });
    };
    let ways = BEFORE.iter();
    let mut ways = ways.map(|before| written(&lines, &windows(&places, *before, lines.len())));
    let tight = written(&lines, &windows(&places, 0, lines.len()));
    let kept = ways.find(|way| fits(way)).unwrap_or(tight);
    let marked = places.iter().find(|at| lines[**at].text.starts_with(ERROR));
    let shown_at = marked.copied().unwrap_or(first);
    let step = lines[shown_at].step;
    Some(Cut {
        step: (!step.is_empty()).then(|| step.to_owned()),
        near: near(&lines, shown_at, most_near),
        text: kept.join("\n"),
    })
}
