use gpui_kit::{FontWeight, Pixels, SharedString, TextRun, Window};

use super::prompt::written;
use crate::tokens::{face, sheet};

const CHAPTER_CHARS: usize = 180;
const MOST_LINES: f32 = 4.;
const LEAST_OF_THE_LAST: f32 = 0.4;

fn balanced(whole: Pixels, column: Pixels) -> Option<Pixels> {
    let lines = (whole / column).ceil();
    let last = whole / column - (lines - 1.);
    if !(2. ..=MOST_LINES).contains(&lines) || last > LEAST_OF_THE_LAST {
        return None;
    }
    Some(((whole + sheet::LONG_WORD * (lines - 1.)) / lines).min(column))
}

pub(super) fn measure_of(text: &str, column: Pixels, window: &Window) -> Option<Pixels> {
    let mut face = window.text_style().font();
    face.weight = FontWeight::MEDIUM;
    let run = TextRun {
        len: text.len(),
        font: face,
        color: window.text_style().color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let text = SharedString::from(text.to_owned());
    let line = window
        .text_system()
        .shape_line(text, face::CHAPTER.px(), &[run], None);
    balanced(line.width, column)
}

pub(crate) fn opens_a_chapter(text: &str) -> bool {
    written(text).count() == 1 && text.chars().take(CHAPTER_CHARS + 1).count() <= CHAPTER_CHARS
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_last_line_of_one_word_is_shared_out() {
        let column = px(580.);
        assert_eq!(balanced(px(400.), column), None, "one line stays as it is");
        assert_eq!(balanced(px(1_000.), column), None, "the last line is long");
        let two = balanced(px(660.), column).unwrap();
        assert!(two < px(400.) && two * 2. > px(660.), "{two:?}");
        assert_eq!(
            balanced(px(8_000.), column),
            None,
            "a long text is no chapter"
        );
    }

    #[test]
    fn a_short_prompt_is_set_as_a_heading_and_a_long_one_as_text() {
        assert!(opens_a_chapter("Add Face ID to the sign-in screen"));
        assert!(!opens_a_chapter("one\ntwo"));
        assert!(!opens_a_chapter(&"слово ".repeat(60)));
    }
}
