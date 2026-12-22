use ade_core::asked::revealed;
use ade_core::{Asked, AskedKind, EventId};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, KeyDownEvent, Pixels, ScrollHandle, SharedString, TestSupportExt, div, point, px,
};

use super::Held;
use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::ids;
use crate::session::said::said;
use crate::syntax::Lang;
use crate::tokens::{Type, radius, size, space};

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
    if asked.text.is_empty() && asked.tail.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<DetailLine> = part(asked.kind, &asked.text).collect();
    if asked.hidden > 0 {
        lines.push(DetailLine::new(&gap_note(asked.hidden), LineTone::Quiet));
        lines.extend(part(asked.kind, &asked.tail));
    }
    lines
}

fn markdown(asked: &Asked) -> String {
    if asked.hidden == 0 {
        return revealed(&asked.text).into_owned();
    }
    format!(
        "{}\n\n**{}**\n\n{}",
        revealed(&asked.text),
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
        many => format!("{} lines · scroll to read to the end", many.len()),
    })
}

fn scrolled(key: &str, scroll: &ScrollHandle, offset: Pixels) -> bool {
    let room = scroll.bounds().size.height;
    let lowest = -scroll.max_offset().y;
    let at = scroll.offset();
    let to = match key {
        "up" => at.y + offset,
        "down" => at.y - offset,
        "pageup" => at.y + room,
        "pagedown" => at.y - room,
        "home" => px(0.),
        "end" => lowest,
        _ => return false,
    };
    scroll.set_offset(point(at.x, to.clamp(lowest, px(0.))));
    true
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
            .px(space::S3)
            .py(space::S2)
            .type_body()
            .child(said(id, &markdown(asked)))
    } else {
        let lang = match asked.kind {
            AskedKind::Change => asked.path.as_deref().and_then(Lang::of_path),
            _ => (tool == SHELL_TOOL).then_some(Lang::Shell),
        };
        code_block(&lines, lang, cx)
            .flex_none()
            .border_0()
            .rounded(px(0.))
    };
    let (scroll, ring) = (held.scroll.clone(), theme.ring);
    let (wheeled, seen) = (held.scroll.clone(), held.wheeled.clone());
    let area = div()
        .id(ids::permission_body(id))
        .w_full()
        .max_h(held.room)
        .overflow_y_scroll()
        .track_scroll(&held.scroll)
        .child(content)
        .test_support();
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(
            div()
                .relative()
                .w_full()
                .rounded(radius::LG)
                .overflow_hidden()
                .border_1()
                .border_color(theme.border)
                .when(plan, |frame| frame.bg(theme.background))
                .when(!plan, |frame| frame.bg(theme.muted))
                .track_focus(&held.reading)
                .focus(move |style| style.border_color(ring))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if scrolled(&event.keystroke.key, &scroll, size::CODE_LINE * 3.) {
                        cx.stop_propagation();
                        window.refresh();
                    }
                })
                .on_scroll(move |_, _, cx| {
                    let at = wheeled.offset().y;
                    if seen.replace(at) != at {
                        cx.stop_propagation();
                    }
                })
                .child(area)
                .vertical_scrollbar(&held.scroll),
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
