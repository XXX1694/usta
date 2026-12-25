use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App};

use crate::widgets::mono;

const ERROR: &str = "##[error]";
const ONLY_A_CODE: &str = "Process completed with exit code";
const FELL: [&str; 7] = [
    " [E]",
    "FAILED",
    "FAIL:",
    "--- FAIL",
    "panicked at",
    "\u{2715} ",
    "\u{2717} ",
];
const BROKE: [&str; 4] = ["error:", "error[", "Error:", "not ok"];
const COMPARES: [&str; 6] = [
    "expected", "actual", "received", "left:", "right:", "which:",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Weight {
    Fell,
    Compares,
    Rests,
}

fn weight_of(line: &str) -> Weight {
    let (text, is_marked) = match line.strip_prefix(ERROR) {
        Some(text) => (text, true),
        None => (line, false),
    };
    let start = text.trim_start();
    let says_why = is_marked && !start.starts_with(ONLY_A_CODE);
    let fell = FELL.iter().any(|sign| text.contains(sign));
    if says_why || fell || BROKE.iter().any(|sign| start.starts_with(sign)) {
        return Weight::Fell;
    }
    let start = start.to_lowercase();
    match COMPARES.iter().any(|sign| start.starts_with(sign)) {
        true => Weight::Compares,
        false => Weight::Rests,
    }
}

fn weighed(log: &str) -> Vec<(&str, Weight)> {
    let mut lines: Vec<(&str, Weight)> = log.lines().map(|line| (line, weight_of(line))).collect();
    if lines.iter().all(|(_, weight)| *weight == Weight::Rests) {
        let marked = lines.iter_mut().filter(|(line, _)| line.starts_with(ERROR));
        marked.for_each(|(_, weight)| *weight = Weight::Fell);
    }
    lines
}

pub(super) fn lines_of(log: &str, cx: &App) -> Vec<AnyElement> {
    let theme = cx.theme();
    let drawn = weighed(log).into_iter().map(|(line, weight)| {
        let ink = match weight {
            Weight::Fell => theme.danger,
            Weight::Compares => theme.foreground,
            Weight::Rests => theme.muted_foreground,
        };
        let text = line.strip_prefix(ERROR).unwrap_or(line).to_owned();
        let line = mono(text.clone(), cx).w_full().text_color(ink);
        line.test_text(text).into_any_element()
    });
    drawn.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weights(log: &str) -> Vec<Weight> {
        weighed(log).into_iter().map(|(_, weight)| weight).collect()
    }

    #[test]
    fn the_test_that_fell_is_red_and_the_code_of_the_program_is_not() {
        let log = "00:41 +212: test/picker_test.dart\n\
            00:42 +212 -1: opens on the last currency [E]\n\
            \x20 Expected: 'KZT'\n\
            \x20   Actual: 'EUR'\n\
            \x20 test/picker_test.dart 48:5  main.<fn>\n\
            ##[error]Process completed with exit code 1.";
        assert_eq!(
            weights(log),
            [
                Weight::Rests,
                Weight::Fell,
                Weight::Compares,
                Weight::Compares,
                Weight::Rests,
                Weight::Rests,
            ]
        );
    }

    #[test]
    fn the_words_of_other_tools_are_known_too() {
        for line in [
            "test splits::by_percent ... FAILED",
            "thread 'splits' panicked at src/splits.rs:4:5:",
            "error[E0433]: cannot find `gpui`",
            "##[error]src/app.ts(4,1): error TS2304: Cannot find name 'a'.",
            "--- FAIL: TestSplit (0.00s)",
        ] {
            assert_eq!(weight_of(line), Weight::Fell, "{line}");
        }
        assert_eq!(weight_of("  left: 33"), Weight::Compares);
        assert_eq!(weight_of("Compiling harbor v0.1.0"), Weight::Rests);
    }

    #[test]
    fn a_log_that_says_no_more_than_a_code_shows_the_code() {
        let log = "make: nothing to say\n##[error]Process completed with exit code 2.";
        assert_eq!(weights(log), [Weight::Rests, Weight::Fell]);
    }
}
