use std::borrow::Cow;
use std::time::Duration;

use similar::{DiffOp, TextDiff};

use crate::form::Ends;

const LONGEST_COMPARISON: Duration = Duration::from_secs(1);

pub(crate) fn told(text: &str) -> Ends {
    let all = text.matches('\n').count();
    match text.matches("\r\n").count() {
        0 => Ends::Lf,
        windows if windows == all => Ends::Crlf,
        _ => Ends::Mixed,
    }
}

pub fn plain(text: &str) -> Cow<'_, str> {
    if text.contains("\r\n") {
        Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

pub(crate) fn windows(text: &str) -> String {
    text.replace('\n', "\r\n")
}

pub(crate) fn as_before(text: &str, before: &str) -> String {
    let known: Vec<Option<bool>> = before.split_inclusive('\n').map(ends_as_windows).collect();
    let old = plain(before);
    let old: Vec<&str> = old.split_inclusive('\n').collect();
    let new: Vec<&str> = text.split_inclusive('\n').collect();
    let mut wanted = vec![None; new.len()];
    let compared = TextDiff::configure()
        .timeout(LONGEST_COMPARISON)
        .diff_slices(&old, &new);
    for op in compared.ops() {
        if let DiffOp::Equal { .. } | DiffOp::Replace { .. } = op {
            for (from, to) in op.old_range().zip(op.new_range()) {
                wanted[to] = known[from];
            }
        }
    }
    let mut above = known.first().copied().flatten().unwrap_or(false);
    let mut written = String::with_capacity(text.len() + new.len());
    for (line, wanted) in new.into_iter().zip(wanted) {
        above = wanted.unwrap_or(above);
        match line.strip_suffix('\n') {
            Some(body) if above => {
                written.push_str(body);
                written.push_str("\r\n");
            }
            _ => written.push_str(line),
        }
    }
    written
}

fn ends_as_windows(line: &str) -> Option<bool> {
    line.ends_with('\n').then(|| line.ends_with("\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_stays_keeps_its_end_and_a_new_one_takes_the_end_above() {
        let before = "a\r\nb\nc\r\nd\n";
        for (text, wanted) in [
            ("a\nb\nc\nd\n", "a\r\nb\nc\r\nd\n"),
            ("a\nB\nc\nd\n", "a\r\nB\nc\r\nd\n"),
            ("a\nb\nC\nd\n", "a\r\nb\nC\r\nd\n"),
            ("a\nnew\nb\nc\nd\n", "a\r\nnew\r\nb\nc\r\nd\n"),
            ("a\nb\nnew\nc\nd\n", "a\r\nb\nnew\nc\r\nd\n"),
            ("new\na\nb\nc\nd\n", "new\r\na\r\nb\nc\r\nd\n"),
            ("a\nc\nd\n", "a\r\nc\r\nd\n"),
            ("a\nb\nc\nd\ne", "a\r\nb\nc\r\nd\ne"),
            ("", ""),
        ] {
            assert_eq!(as_before(text, before), wanted, "{text:?}");
        }
    }

    #[test]
    fn a_line_after_the_unended_last_one_takes_the_end_above_it() {
        assert_eq!(as_before("a\nb\nc\nd\n", "a\nb\r\nc"), "a\nb\r\nc\r\nd\r\n");
    }
}
