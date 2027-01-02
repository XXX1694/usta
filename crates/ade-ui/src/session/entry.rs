use ade_core::{EventId, RowLabel};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, ElementId, Hsla, Role, SharedString, TestSupportExt, div, relative,
};

use super::SessionView;
use super::line_parts;
use super::sheet::Sheet;
use crate::emblem::emblem;
use crate::fill;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, inner_ring, radius, sheet, size, space, width};
use crate::widgets::{ROW_GROUP, inline_icon, mono};

const SHORT_CODE: usize = 16;

pub(super) struct Toggle {
    pub key: EventId,
    pub ix: usize,
    pub open: bool,
    pub ringed: bool,
}

pub(super) struct Said {
    pub words: String,
    pub ink: Hsla,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Yields {
    Code,
    Note,
}

pub(super) struct Line {
    pub id: ElementId,
    pub key: EventId,
    pub icon: IconName,
    pub named: String,
    pub at_work: bool,
    pub tint: Option<Hsla>,
    pub label: RowLabel,
    pub parts: Vec<String>,
    pub extra: Option<AnyElement>,
    pub said: Option<Said>,
    pub toggle: Option<Toggle>,
    pub yields: Yields,
}

fn spoken(line: &Line) -> SharedString {
    let label = &line.label;
    let parts = [
        Some(&line.named),
        Some(&label.text),
        label.code.as_ref(),
        line.said.as_ref().map(|said| &said.words),
        label.note.as_ref(),
    ];
    let parts: Vec<&str> = parts
        .into_iter()
        .flatten()
        .map(String::as_str)
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(" ").into()
}

fn quiet_part(text: String) -> Div {
    div().min_w_0().truncate().child(SharedString::from(text))
}

fn leaves_whole(part: Div) -> Div {
    h_flex()
        .flex_1()
        .min_w_0()
        .h(size::META_LINE)
        .items_start()
        .flex_wrap()
        .overflow_hidden()
        .ml(-space::S2)
        .child(div().h_full())
        .child(
            part.flex_1()
                .flex_basis(width::LABEL.px())
                .min_w(width::LABEL)
                .pl(space::S2),
        )
}

fn arrow_of(toggle: &Toggle) -> AnyElement {
    let (open, ringed) = (toggle.open, toggle.ringed);
    div()
        .flex_none()
        .when(!open && !ringed, |arrow| {
            arrow
                .invisible()
                .group_hover(ROW_GROUP, |arrow| arrow.visible())
        })
        .child(inline_icon(if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        }))
        .into_any_element()
}

pub(super) fn line(line: Line, sheet: Sheet, cx: &Context<SessionView>) -> AnyElement {
    let theme = cx.theme();
    let (quiet, bright, ring) = (theme.muted_foreground, theme.foreground, theme.ring);
    let hover = fill::hover(cx);
    let name = spoken(&line);
    let Line {
        id,
        key,
        icon,
        named,
        at_work,
        tint,
        label,
        parts,
        mut extra,
        said,
        toggle,
        yields,
    } = line;
    let code_is_short = label
        .code
        .as_ref()
        .is_some_and(|code| yields == Yields::Note && code.chars().count() <= SHORT_CODE);
    let coded = label.code.is_some();
    let has_a_note = label.note.is_some();
    let ink = tint.unwrap_or(if at_work { theme.ring } else { quiet });
    let lit = tint.is_some() || at_work;
    let sign = emblem(ids::emblem(key), icon, named, sheet::ENTRY.px(), ink)
        .group_hover(ROW_GROUP, move |sign| {
            sign.text_color(if lit { ink } else { bright })
        })
        .into_any_element();
    let (beside, inline) = sheet.placed(sign);
    let arrow = toggle.as_ref().map(arrow_of);
    let (after, arrow) = match parts.len() {
        0 | 1 => (Vec::new(), arrow),
        _ => (extra.take().into_iter().chain(arrow).collect(), None),
    };
    let rest = match parts.len() {
        0 | 1 => (!label.text.is_empty()).then(|| {
            quiet_part(label.text.clone())
                .when(coded || said.is_some(), |rest| {
                    rest.flex_none().max_w(width::NAME)
                })
                .into_any_element()
        }),
        _ => Some(line_parts::drawn(key, parts, label.text.clone(), after)),
    };
    let body = h_flex()
        .id(id)
        .h(sheet::ENTRY)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .text_color(quiet)
        .children(inline)
        .children(rest)
        .children(said.map(|said| {
            quiet_part(said.words)
                .when(has_a_note, |said| said.flex_none().max_w(width::NAME))
                .type_body()
                .text_color(said.ink)
                .group_hover(ROW_GROUP, move |said| said.text_color(bright))
        }))
        .children(label.code.map(|code| {
            mono(code, cx)
                .min_w_0()
                .truncate()
                .group_hover(ROW_GROUP, move |code| code.text_color(bright))
        }))
        .children(extra)
        .children(label.note.map(|note| {
            let note = quiet_part(note)
                .text_color(fill::idle(cx))
                .group_hover(ROW_GROUP, move |note| note.text_color(quiet));
            match (code_is_short, coded) {
                (true, _) => leaves_whole(note),
                (false, true) => note.flex_none().max_w(relative(layout::NOTE_SHARE)),
                (false, false) => note,
            }
        }));
    let row = match toggle {
        None => sheet.row(beside, body.test_support()),
        Some(toggle) => {
            let Toggle {
                key,
                ix,
                open,
                ringed,
            } = toggle;
            sheet.row(
                beside,
                body.cursor_pointer()
                    .role(Role::Button)
                    .aria_label(name)
                    .aria_expanded(open)
                    .hover(move |style| style.bg(hover))
                    .when(ringed, |row| row.shadow(inner_ring(ring)))
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
                    .children(arrow)
                    .test_support(),
            )
        }
    };
    row.group(ROW_GROUP).into_any_element()
}

pub(super) fn answered(
    id: ElementId,
    key: EventId,
    icon: IconName,
    word: impl Into<SharedString>,
    body: Div,
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> AnyElement {
    let quiet = cx.theme().muted_foreground;
    let line = sheet::ENTRY;
    let sign = emblem(ids::emblem(key), icon, word, line.px(), quiet).into_any_element();
    let (beside, inline) = sheet.placed(sign);
    let body = h_flex()
        .id(id)
        .w_full()
        .min_h(line)
        .items_start()
        .gap(space::S2)
        .type_meta()
        .line_height(line)
        .text_color(quiet)
        .children(inline)
        .child(body.flex_1().min_w_0());
    sheet.row(beside, body.test_support()).into_any_element()
}
