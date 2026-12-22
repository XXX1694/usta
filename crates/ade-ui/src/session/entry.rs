use ade_core::{EventId, RowLabel};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, ElementId, Hsla, Role, SharedString, TestSupportExt, div, relative,
};

use super::SessionView;
use super::sheet::{Sheet, note};
use crate::fill;
use crate::theme::layout;
use crate::tokens::{Type, face, inner_ring, radius, sheet, space, width};
use crate::widgets::{ROW_GROUP, inline_icon, mono};

pub(super) struct Toggle {
    pub key: EventId,
    pub ix: usize,
    pub open: bool,
    pub ringed: bool,
}

pub(super) struct Line {
    pub id: ElementId,
    pub tint: Option<Hsla>,
    pub label: RowLabel,
    pub extra: Option<AnyElement>,
    pub said: Option<String>,
    pub toggle: Option<Toggle>,
}

fn spoken(line: &Line) -> SharedString {
    let label = &line.label;
    let parts = [
        Some(&label.text),
        label.code.as_ref(),
        line.said.as_ref(),
        label.note.as_ref(),
    ];
    let parts: Vec<&str> = parts.into_iter().flatten().map(String::as_str).collect();
    parts.join(" ").into()
}

fn across_the_gutter(text: &str, alone: bool) -> (Option<&str>, Option<&str>) {
    if !alone {
        return (Some(text), None);
    }
    match text.split_once(' ') {
        Some((verb, rest)) if verb.chars().all(char::is_alphabetic) => (Some(verb), Some(rest)),
        _ => (None, Some(text)),
    }
}

fn quiet_part(text: String) -> Div {
    div().min_w_0().truncate().child(SharedString::from(text))
}

pub(super) fn line(line: Line, sheet: Sheet, cx: &Context<SessionView>) -> AnyElement {
    let theme = cx.theme();
    let (quiet, bright, ring) = (theme.muted_foreground, theme.foreground, theme.ring);
    let hover = fill::hover(cx);
    let name = spoken(&line);
    let Line {
        id,
        tint,
        label,
        extra,
        said,
        toggle,
    } = line;
    let coded = label.code.is_some();
    let ink = tint.unwrap_or(quiet);
    let (verb, rest) = if sheet.annotated() {
        across_the_gutter(&label.text, !coded && said.is_none())
    } else {
        (None, Some(label.text.as_str()))
    };
    let verb = verb.map(|verb| {
        note(verb.to_owned(), face::META, sheet::ENTRY, ink)
            .group_hover(ROW_GROUP, move |verb| {
                verb.text_color(if tint.is_some() { ink } else { bright })
            })
            .into_any_element()
    });
    let rest = rest.map(|rest| {
        quiet_part(rest.to_owned())
            .when(coded || said.is_some(), |rest| {
                rest.flex_none().max_w(width::NAME)
            })
            .when(!sheet.annotated(), |rest| rest.text_color(ink))
    });
    let body = h_flex()
        .id(id)
        .h(sheet::ENTRY)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .text_color(quiet)
        .children(rest)
        .children(said.map(|said| quiet_part(said).text_color(bright)))
        .children(label.code.map(|code| {
            mono(code, cx)
                .min_w_0()
                .truncate()
                .group_hover(ROW_GROUP, move |code| code.text_color(bright))
        }))
        .children(extra)
        .children(label.note.map(|note| {
            quiet_part(note)
                .text_color(fill::idle(cx))
                .when(coded, |note| {
                    note.flex_none().max_w(relative(layout::NOTE_SHARE))
                })
                .group_hover(ROW_GROUP, move |note| note.text_color(quiet))
        }));
    let row = match toggle {
        None => sheet.row(verb, body.test_support()),
        Some(toggle) => {
            let Toggle {
                key,
                ix,
                open,
                ringed,
            } = toggle;
            let arrow = inline_icon(if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            });
            sheet.row(
                verb,
                body.cursor_pointer()
                    .role(Role::Button)
                    .aria_label(name)
                    .aria_expanded(open)
                    .hover(move |style| style.bg(hover))
                    .when(ringed, |row| row.shadow(inner_ring(ring)))
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
                    .child(
                        div()
                            .flex_none()
                            .when(!open && !ringed, |arrow| {
                                arrow
                                    .invisible()
                                    .group_hover(ROW_GROUP, |arrow| arrow.visible())
                            })
                            .child(arrow),
                    )
                    .test_support(),
            )
        }
    };
    row.group(ROW_GROUP).into_any_element()
}

pub(super) fn answered(
    id: ElementId,
    word: &'static str,
    ink: Option<Hsla>,
    body: Div,
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> AnyElement {
    let quiet = cx.theme().muted_foreground;
    let ink = ink.unwrap_or(quiet);
    let line = sheet::ENTRY;
    let verb = sheet
        .annotated()
        .then(|| note(word, face::META, line, ink).into_any_element());
    let body = body
        .id(id)
        .w_full()
        .min_h(line)
        .type_meta()
        .line_height(line)
        .text_color(quiet);
    sheet.row(verb, body.test_support()).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::across_the_gutter;

    #[test]
    fn a_sentence_is_split_after_its_verb() {
        assert_eq!(
            across_the_gutter("Edited 2 files, ran 1 command", true),
            (Some("Edited"), Some("2 files, ran 1 command"))
        );
        assert_eq!(
            across_the_gutter("3 tool calls", true),
            (None, Some("3 tool calls"))
        );
        assert_eq!(across_the_gutter("Read", false), (Some("Read"), None));
    }
}
