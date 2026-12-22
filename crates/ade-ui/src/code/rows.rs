use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Pixels, SharedString, div, transparent_black};

use super::{CodeText, quiet_text, source_text};
use crate::detail::{DetailLine, LineTone};
use crate::fill;
use crate::format::counted;
use crate::syntax::Lang;
use crate::tokens::{Type, radius, size, space};

const DIFF_TINT: f32 = 0.10;

const GUTTER_DIGITS: u32 = 2;
const NEW_FILE: &str = "New file";
const DELETED_FILE: &str = "Deleted file";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Same,
    Added,
    Removed,
}

impl Side {
    fn sign(self) -> &'static str {
        match self {
            Side::Same => "",
            Side::Added => "+",
            Side::Removed => "−",
        }
    }
}

pub fn gutter(numbers: impl IntoIterator<Item = Option<u32>>) -> Pixels {
    let top = numbers.into_iter().flatten().max().unwrap_or(0);
    let digits = top
        .checked_ilog10()
        .map_or(1, |log| log + 1)
        .max(GUTTER_DIGITS);
    size::DIGIT * digits as f32 + space::S4
}

pub fn code_column(gutter: Option<Pixels>) -> Pixels {
    size::STRIPE + gutter.unwrap_or(space::S2) + size::SIGN
}

pub fn diff_cell(
    side: Side,
    number: Option<u32>,
    gutter: Option<Pixels>,
    text: CodeText,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let (tone, tint) = match side {
        Side::Same => (transparent_black(), None),
        Side::Added => (theme.success, Some(theme.success.opacity(DIFF_TINT))),
        Side::Removed => (theme.danger, Some(theme.danger.opacity(DIFF_TINT))),
    };
    let quiet = if side == Side::Same {
        fill::idle(cx)
    } else {
        theme.muted_foreground
    };
    h_flex()
        .items_start()
        .border_l(size::STRIPE)
        .border_color(tone)
        .when_some(tint, |row, tint| row.bg(tint))
        .child(match gutter {
            Some(width) => div()
                .flex_none()
                .w(width)
                .pr(space::S1)
                .text_right()
                .text_color(quiet)
                .children(number.map(|number| SharedString::from(number.to_string()))),
            None => div().flex_none().w(space::S2),
        })
        .child(
            div()
                .flex_none()
                .w(size::SIGN)
                .text_color(tone)
                .child(side.sign()),
        )
        .child(div().flex_1().min_w_0().pr(space::S3).child(text))
}

pub fn quiet_line(text: impl Into<SharedString>, indent: Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .h(size::ROW_SM)
        .pl(indent)
        .gap(space::S2)
        .font_family(theme.font_family.clone())
        .type_meta()
        .text_color(theme.muted_foreground)
        .child(div().flex_1().min_w_0().truncate().child(text.into()))
}

pub struct HunkPlace<'a> {
    pub old_start: u32,
    pub new_start: u32,
    pub section: Option<&'a str>,
    pub shown_to: Option<u32>,
}

impl<'a> HunkPlace<'a> {
    fn read(header: &'a str, shown_to: Option<u32>) -> Option<Self> {
        let (spans, section) = header.strip_prefix("@@")?.split_once("@@")?;
        let mut spans = spans.split_whitespace();
        let mut start = |sign: char| {
            let span = spans.next()?.strip_prefix(sign)?;
            span.split(',').next()?.parse().ok()
        };
        Some(Self {
            old_start: start('-')?,
            new_start: start('+')?,
            section: Some(section),
            shown_to,
        })
    }

    pub fn title(&self) -> Option<String> {
        if self.old_start == 0 {
            return Some(NEW_FILE.to_owned());
        }
        if self.new_start == 0 {
            return Some(DELETED_FILE.to_owned());
        }
        let section = self
            .section
            .map(|section| section.trim_end_matches([' ', '{']).trim())
            .filter(|section| !section.is_empty());
        if let Some(section) = section {
            return Some(section.to_owned());
        }
        let known = self.shown_to.unwrap_or(0);
        match self.new_start.checked_sub(known + 1) {
            None => Some(format!("Line {}", self.new_start)),
            Some(0) => None,
            Some(skipped) => Some(counted(skipped as usize, "unchanged line")),
        }
    }
}

fn side_of(line: &DetailLine) -> Side {
    match line.tone {
        LineTone::Added => Side::Added,
        LineTone::Removed => Side::Removed,
        LineTone::Plain | LineTone::Quiet => Side::Same,
    }
}

fn without_sign(line: &DetailLine) -> &str {
    let signs: &[char] = match line.tone {
        LineTone::Added => &['+'],
        LineTone::Removed => &['-'],
        LineTone::Plain => &[' '],
        LineTone::Quiet => &[],
    };
    line.text.strip_prefix(signs).unwrap_or(&line.text)
}

pub fn code_rows(lines: &[DetailLine], lang: Option<Lang>, cx: &App) -> Vec<Div> {
    let number = |line: &DetailLine| line.new.or(line.old);
    let numbered = lines.iter().any(DetailLine::is_numbered);
    let signed = numbered || lines.iter().any(|line| side_of(line) != Side::Same);
    let width = numbered.then(|| gutter(lines.iter().map(number)));
    let mut shown_to = None;
    lines
        .iter()
        .filter_map(|line| {
            if let Some(place) =
                HunkPlace::read(&line.text, shown_to).filter(|_| line.tone == LineTone::Quiet)
            {
                return place
                    .title()
                    .map(|title| quiet_line(title, code_column(width), cx).pr(space::S3));
            }
            shown_to = line.new.or(shown_to);
            Some(match (line.tone, signed) {
                (LineTone::Quiet, _) => {
                    plain_row(quiet_text(&line.text)).text_color(cx.theme().muted_foreground)
                }
                (_, false) => plain_row(source_text(&line.text, lang)),
                (_, true) => {
                    let text = source_text(without_sign(line), lang);
                    diff_cell(side_of(line), number(line), width, text, cx).w_full()
                }
            })
        })
        .collect()
}

fn plain_row(text: CodeText) -> Div {
    div().w_full().px(space::S3).child(text)
}

pub fn code_block(lines: &[DetailLine], lang: Option<Lang>, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .min_w_0()
        .py(space::S2)
        .rounded(radius::LG)
        .overflow_hidden()
        .border_1()
        .border_color(theme.border)
        .bg(fill::inset(cx))
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .text_color(super::text_color())
        .children(code_rows(lines, lang, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(header: &str, shown_to: Option<u32>) -> Option<String> {
        HunkPlace::read(header, shown_to).and_then(|place| place.title())
    }

    #[test]
    fn a_hunk_says_where_it_is_in_plain_words() {
        assert_eq!(
            title("@@ -41,10 +41,18 @@ class AuthBloc extends Bloc {", None).as_deref(),
            Some("class AuthBloc extends Bloc")
        );
        assert_eq!(
            title("@@ -12,3 +12,4 @@", None).as_deref(),
            Some("11 unchanged lines")
        );
        assert_eq!(
            title("@@ -40,3 +42,4 @@", Some(40)).as_deref(),
            Some("1 unchanged line")
        );
        assert_eq!(title("@@ -1,3 +1,4 @@", None), None);
    }

    #[test]
    fn new_deleted_and_repeated_places_are_named() {
        assert_eq!(title("@@ -0,0 +1,24 @@", None).as_deref(), Some("New file"));
        assert_eq!(
            title("@@ -1,24 +0,0 @@", None).as_deref(),
            Some("Deleted file")
        );
        assert_eq!(
            title("@@ -8 +8 @@", Some(40)).as_deref(),
            Some("Line 8"),
            "a later edit above the last one"
        );
        assert_eq!(title("@@ nothing to read", None), None);
        assert_eq!(title("@property", None), None);
    }

    #[test]
    fn the_gutter_is_as_wide_as_the_longest_number() {
        let narrow = gutter([Some(9), None, Some(12)]);
        let wide = gutter([Some(1_204), Some(1_210)]);
        assert_eq!(narrow, size::DIGIT * 2. + space::S4);
        assert_eq!(wide, size::DIGIT * 4. + space::S4);
        assert_eq!(gutter([]), narrow);
    }

    #[test]
    fn the_sign_leaves_the_text_and_nothing_else_does() {
        let line = |text: &str, tone| DetailLine::new(text, tone);
        assert_eq!(without_sign(&line("+  a", LineTone::Added)), "  a");
        assert_eq!(without_sign(&line("--flag", LineTone::Removed)), "-flag");
        assert_eq!(without_sign(&line(" keep", LineTone::Plain)), "keep");
        assert_eq!(without_sign(&line("+odd", LineTone::Plain)), "+odd");
    }
}
