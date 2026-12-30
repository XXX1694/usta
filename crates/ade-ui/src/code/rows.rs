use std::ops::Range;

use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, ElementId, Hsla, Pixels, SharedString, TestSupportExt, UnderlineStyle, div,
    transparent_black,
};

use super::text::Margin;
use super::{CodeText, quiet_text, source_text, source_text_after};
use crate::detail::{DetailLine, LineTone};
use crate::fill;
use crate::session::find::ink;
use crate::syntax::{Lang, Version, Versions};
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space};

const GUTTER_DIGITS: u32 = 2;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numbering {
    New,
    Old,
}

impl Numbering {
    pub fn of(new: impl IntoIterator<Item = Option<u32>>) -> Self {
        if new.into_iter().any(|number| number.is_some()) {
            Numbering::New
        } else {
            Numbering::Old
        }
    }

    pub fn number(self, old: Option<u32>, new: Option<u32>) -> Option<u32> {
        match self {
            Numbering::New => new,
            Numbering::Old => old,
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
    gutter.unwrap_or(space::S2) + size::SIGN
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
        Side::Added => (theme.success, Some(fill::added(cx))),
        Side::Removed => (theme.danger, Some(fill::removed(cx))),
    };
    let number_color = if side == Side::Same {
        fill::idle(cx)
    } else {
        theme.muted_foreground
    };
    let number_end = gutter.unwrap_or(space::S2) - space::S1;
    let text = text.with_margin(Margin {
        number,
        number_color,
        number_end,
        sign: side.sign(),
        sign_color: tone,
        text_start: code_column(gutter),
        text_end: space::S3,
    });
    div().when_some(tint, |row, tint| row.bg(tint)).child(text)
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
            return Some(say::window::new_file().to_owned());
        }
        if self.new_start == 0 {
            return Some(say::window::deleted_file().to_owned());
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
            None => Some(say::window::line_at(self.new_start)),
            Some(0) => None,
            Some(skipped) => Some(say::window::unchanged_lines(skipped as usize)),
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

fn version_of(line: &DetailLine) -> Version {
    match side_of(line) {
        Side::Same => Version::Both,
        Side::Added => Version::New,
        Side::Removed => Version::Old,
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

fn lit(line: &DetailLine, shift: usize, cx: &App) -> Vec<(Range<usize>, Hsla)> {
    let places = line.found.iter();
    let places = places.map(|(place, is_here)| {
        let place = place.start.saturating_sub(shift)..place.end.saturating_sub(shift);
        (place, ink(*is_here, cx))
    });
    places.collect()
}

pub fn code_rows(lines: &[DetailLine], lang: Option<Lang>, cx: &App) -> Vec<Div> {
    let numbering = Numbering::of(lines.iter().map(|line| line.new));
    let number = |line: &DetailLine| numbering.number(line.old, line.new);
    let numbered = lines.iter().any(DetailLine::is_numbered);
    let signed = numbered || lines.iter().any(|line| side_of(line) != Side::Same);
    let width = numbered.then(|| gutter(lines.iter().map(number)));
    let mut shown_to = None;
    let mut versions = Versions::default();
    lines
        .iter()
        .filter_map(|line| {
            if let Some(place) =
                HunkPlace::read(&line.text, shown_to).filter(|_| line.tone == LineTone::Quiet)
            {
                let is_new = place.old_start == 0 && place.new_start == 1;
                versions = Versions::from_the_top(is_new, is_new);
                return place
                    .title()
                    .map(|title| quiet_line(title, code_column(width), cx).pr(space::S3));
            }
            if line.tone == LineTone::Quiet {
                versions = Versions::default();
            }
            shown_to = line.new.or(shown_to);
            let mut after = |text: &str| {
                let before = lang.map(|lang| versions.enters(lang, version_of(line), text));
                let open = match side_of(line) {
                    Side::Removed => before.map(|before| before.old),
                    Side::Same | Side::Added => before.map(|before| before.new),
                };
                source_text_after(text, lang, open.unwrap_or_default(), cx)
            };
            Some(match (line.tone, signed) {
                (LineTone::Quiet, _) => {
                    let text = quiet_text(&line.text, cx).with_found(lit(line, 0, cx));
                    plain_row(text).text_color(cx.theme().muted_foreground)
                }
                (_, false) => plain_row(after(&line.text).with_found(lit(line, 0, cx))),
                (_, true) => {
                    let bare = without_sign(line);
                    let shift = line.text.len() - bare.len();
                    let text = after(bare).with_found(lit(line, shift, cx));
                    diff_cell(side_of(line), number(line), width, text, cx).w_full()
                }
            })
        })
        .collect()
}

fn plain_row(text: CodeText) -> Div {
    div().w_full().px(space::S3).child(text)
}

fn sheet(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .min_w_0()
        .py(space::S2)
        .rounded(radius::LG)
        .overflow_hidden()
        .bg(fill::inset(cx))
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .text_color(super::text_color(cx))
}

pub fn code_block(lines: &[DetailLine], lang: Option<Lang>, cx: &App) -> Div {
    sheet(cx).children(code_rows(lines, lang, cx))
}

pub struct Lead {
    pub id: ElementId,
    pub text: Range<usize>,
    pub opens: Box<dyn Fn(&mut App)>,
}

pub fn output_block(
    lines: &[DetailLine],
    lead: impl Fn(usize, &str) -> Option<Lead>,
    cx: &App,
) -> Div {
    let quiet = cx.theme().muted_foreground;
    let line = UnderlineStyle {
        thickness: layout::HAIRLINE,
        color: Some(quiet),
        wavy: false,
    };
    let rows = lines.iter().enumerate().map(|(at, told)| {
        if told.tone == LineTone::Quiet {
            let row = plain_row(quiet_text(&told.text, cx).with_found(lit(told, 0, cx)));
            return row.text_color(quiet).into_any_element();
        }
        let text = source_text(&told.text, None, cx).with_found(lit(told, 0, cx));
        let Some(lead) = lead(at, &told.text) else {
            return plain_row(text).into_any_element();
        };
        let opens = lead.opens;
        plain_row(text.with_a_link(lead.text, line))
            .id(lead.id)
            .cursor_pointer()
            .on_click(move |_, _, cx| opens(cx))
            .test_support()
            .into_any_element()
    });
    sheet(cx).children(rows.collect::<Vec<_>>())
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
    fn a_removed_line_has_no_number_unless_the_whole_file_is_removed() {
        let edited = [(Some(8), Some(8)), (Some(9), None), (None, Some(9))];
        let numbering = Numbering::of(edited.map(|(_, new)| new));
        assert_eq!(
            edited.map(|(old, new)| numbering.number(old, new)),
            [Some(8), None, Some(9)]
        );
        let deleted = [(Some(1), None), (Some(2), None)];
        let numbering = Numbering::of(deleted.map(|(_, new)| new));
        assert_eq!(
            deleted.map(|(old, new)| numbering.number(old, new)),
            [Some(1), Some(2)]
        );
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
