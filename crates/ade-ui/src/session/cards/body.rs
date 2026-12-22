use ade_core::asked::revealed;
use ade_core::{Asked, AskedKind, EventId};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Pixels, SharedString, div};

use super::Held;
use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::fill;
use crate::ids;
use crate::session::reader::{reader, to_the_end};
use crate::session::said::said;
use crate::syntax::Lang;
use crate::tokens::{DIM_ALPHA, Type, size, space};

const SHELL_TOOL: &str = "Bash";
const ROW_CHARS: usize = 60;

fn gap_note(hidden: u64) -> String {
    format!("⋯ {hidden} characters hidden here ⋯")
}

fn without_final_newline(text: &str) -> &str {
    text.strip_suffix('\n').unwrap_or(text)
}

fn toned(kind: AskedKind, line: &str) -> LineTone {
    if kind != AskedKind::Change {
        return LineTone::Plain;
    }
    match line.chars().next() {
        Some('+') => LineTone::Added,
        Some('-') => LineTone::Removed,
        Some('@') => LineTone::Quiet,
        _ => LineTone::Plain,
    }
}

fn part(kind: AskedKind, text: &str) -> impl Iterator<Item = DetailLine> {
    revealed(without_final_newline(text))
        .split('\n')
        .map(|line| DetailLine::new(line, toned(kind, line)))
        .collect::<Vec<_>>()
        .into_iter()
}

fn lines(asked: &Asked) -> Vec<DetailLine> {
    if asked.shown().is_empty() && asked.tail.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<DetailLine> = part(asked.kind, asked.shown()).collect();
    if asked.hidden > 0 {
        lines.push(DetailLine::new(&gap_note(asked.hidden), LineTone::Quiet));
        lines.extend(part(asked.kind, &asked.tail));
    }
    lines
}

fn markdown(asked: &Asked) -> String {
    if asked.hidden == 0 {
        return revealed(asked.shown()).into_owned();
    }
    format!(
        "{}\n\n**{}**\n\n{}",
        revealed(asked.shown()),
        gap_note(asked.hidden),
        revealed(&asked.tail)
    )
}

fn extent(lines: &[DetailLine], room: Pixels) -> Option<String> {
    let rows: usize = lines
        .iter()
        .map(|line| line.text.chars().count().div_ceil(ROW_CHARS).max(1))
        .sum();
    let fits = size::CODE_LINE * rows as f32 + space::S4 <= room;
    if fits {
        return None;
    }
    Some(match lines {
        [only] => format!(
            "1 line, {} characters · scroll to read to the end",
            only.text.chars().count()
        ),
        many => to_the_end(many.len()),
    })
}

pub(super) fn body(
    id: EventId,
    tool: &str,
    asked: Option<&Asked>,
    detail: &str,
    held: &Held,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let plain;
    let asked = match asked {
        Some(asked) => asked,
        None => {
            plain = Asked::new(AskedKind::Input, detail);
            &plain
        }
    };
    let lines = lines(asked);
    if lines.is_empty() {
        return div();
    }
    let plan = asked.kind == AskedKind::Plan;
    let more = extent(&lines, held.room);
    let content = if plan {
        div()
            .flex_none()
            .type_prose()
            .child(said(id, &markdown(asked), cx))
    } else {
        let lang = match asked.kind {
            AskedKind::Change => asked.path.as_deref().and_then(Lang::of_path),
            _ => (tool == SHELL_TOOL).then_some(Lang::Shell),
        };
        code_block(&lines, lang, cx)
            .flex_none()
            .rounded(Pixels::ZERO)
            .bg(fill::card(cx))
            .when(asked.kind != AskedKind::Change, |code| code.ml(-space::S3))
    };
    let line = if plan {
        fill::card(cx)
    } else {
        theme.input.opacity(DIM_ALPHA)
    };
    v_flex()
        .w_full()
        .gap(space::S2)
        .child(
            reader(
                ids::permission_body(id),
                &held.reading,
                held.room,
                fill::card(cx),
                content,
                cx,
            )
            .border_x_0()
            .rounded(Pixels::ZERO)
            .border_color(line),
        )
        .children(more.map(|more| {
            div()
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(more))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(asked: &Asked) -> Vec<(String, LineTone)> {
        lines(asked)
            .into_iter()
            .map(|line| (line.text, line.tone))
            .collect()
    }

    #[test]
    fn stored_text_is_spelled_out_before_it_is_drawn() {
        let asked = Asked::new(AskedKind::Command, "ls \u{202E}a\r\nrm b\n");
        assert_eq!(
            texts(&asked),
            [
                ("ls ⟨U+202E⟩a␍".to_owned(), LineTone::Plain),
                ("rm b".to_owned(), LineTone::Plain),
            ]
        );
    }

    #[test]
    fn a_text_that_is_never_saved_is_still_read_on_the_card() {
        let asked = Asked::new(AskedKind::Input, "text: ••••").never_saving("text: hunter2");
        assert_eq!(
            texts(&asked),
            [("text: hunter2".to_owned(), LineTone::Plain)]
        );
        assert_eq!(markdown(&asked), "text: hunter2");
    }

    #[test]
    fn a_cut_request_says_where_the_gap_is() {
        let mut asked = Asked::new(AskedKind::Change, "-old");
        asked.tail = "+new".to_owned();
        asked.hidden = 12;
        assert_eq!(
            texts(&asked),
            [
                ("-old".to_owned(), LineTone::Removed),
                ("⋯ 12 characters hidden here ⋯".to_owned(), LineTone::Quiet),
                ("+new".to_owned(), LineTone::Added),
            ]
        );
        assert_eq!(
            markdown(&asked),
            "-old\n\n**⋯ 12 characters hidden here ⋯**\n\n+new"
        );
    }
}
