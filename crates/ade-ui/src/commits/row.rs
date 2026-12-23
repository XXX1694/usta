use ade_core::time;
use ade_git::{Commit, Name, NameKind, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, HighlightStyle, Hsla, Role, SharedString, Stateful, StyledText, TestSupportExt,
    Window, div, svg,
};

use super::look::Look;
use super::words;
use crate::motion::hover_fill;
use crate::tokens::{Type, commits as token, inner_ring, mix, radius, size, space, toc};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids};

const MOST_NAMES: usize = 3;

pub(super) struct Row<'a> {
    pub(super) commit: &'a Commit,
    pub(super) at: usize,
    pub(super) chosen: bool,
    pub(super) lit: bool,
    pub(super) ink: f32,
}

pub(super) fn row(look: &Look, told: &Row<'_>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = ids::commit(told.commit.id);
    let hover = fill::hover(cx).opacity(toc::HOVERED);
    let (shown, track) = hover_fill(&id, hover, window, cx);
    let said = SharedString::from(words::told(&look.history, told.at, told.commit));
    let spoken = said.replace('\n', ", ");
    let ring = inner_ring(cx.theme().ring);
    v_flex()
        .id(id)
        .group(ROW_GROUP)
        .relative()
        .size_full()
        .rounded(radius::MD)
        .cursor_pointer()
        .bg(if told.chosen { fill::hover(cx) } else { shown })
        .when(told.lit, |row| row.shadow(ring))
        .on_hover(track)
        .role(Role::ListItem)
        .aria_label(spoken)
        .pl(look.text(told.at))
        .pr(space::S2)
        .child(subject(look, told, cx))
        .children(names(look, told, cx))
        .tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
}

fn words_ink(look: &Look, told: &Row<'_>, cx: &App) -> Hsla {
    let theme = cx.theme();
    let is_here = look.here == Some(told.at);
    let own = look.history.lane(told.at) == 0;
    let ink = match look.history.standing(told.at) {
        _ if told.chosen || is_here => theme.foreground,
        Standing::OnlyThere => fill::idle(cx),
        _ if told.commit.is_merge() => fill::idle(cx),
        _ if own => fill::control(),
        _ => theme.muted_foreground,
    };
    ink.opacity(told.ink)
}

fn subject(look: &Look, told: &Row<'_>, cx: &App) -> Div {
    let (kind, words) = words::shown(&told.commit.subject, look.is_roomy(told.at));
    let text = SharedString::from(words.to_owned());
    let aside = HighlightStyle {
        color: Some(fill::idle(cx).opacity(told.ink)),
        ..HighlightStyle::default()
    };
    let quiet = (kind > 0).then_some((0..kind, aside));
    h_flex()
        .relative()
        .h(token::ROW)
        .flex_none()
        .w_full()
        .min_w_0()
        .gap(space::S2)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .when(look.here == Some(told.at), |words| words.font_medium())
                .text_color(words_ink(look, told, cx))
                .child(StyledText::new(text).with_highlights(quiet)),
        )
        .child(age(look, told, cx))
}

fn age(look: &Look, told: &Row<'_>, cx: &App) -> Div {
    let now = time::now();
    let said = SharedString::from(words::when(told.commit.at(), now));
    let words = div()
        .type_note()
        .text_color(fill::idle(cx).opacity(told.ink))
        .child(said);
    if words::begins_a_time(&look.history, told.at, now) {
        return h_flex().flex_none().child(words);
    }
    let ground = match told.chosen {
        true => fill::hover(cx),
        false => mix(cx.theme().background, fill::hover(cx), toc::HOVERED),
    };
    h_flex()
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .pl(space::S2)
        .bg(ground)
        .invisible()
        .group_hover(ROW_GROUP, |age| age.visible())
        .child(words)
}

fn sign(name: &Name) -> IconName {
    match name.kind {
        NameKind::Tag => IconName::Tag,
        NameKind::Server => IconName::Cloud,
        NameKind::Branch if name.folder.is_some() && !name.here => IconName::FolderGit2,
        NameKind::Branch | NameKind::Detached => IconName::GitBranch,
    }
}

fn names(look: &Look, told: &Row<'_>, cx: &App) -> Option<Div> {
    let at = told.at;
    let names = words::shown_names(look.history.names(at));
    let first = names.first()?;
    let theme = cx.theme();
    let lane = look.history.lane(at);
    let ink = match first {
        name if name.here => theme.foreground,
        _ if look.is_live(at, lane) => theme.primary,
        _ => theme.muted_foreground,
    };
    let more = names.len().saturating_sub(MOST_NAMES);
    let shown: Vec<&str> = names
        .iter()
        .take(MOST_NAMES)
        .map(|name| name.text.as_str())
        .collect();
    let id = ids::commit_names(told.commit.id);
    let line = h_flex()
        .id(id)
        .h(size::CAPTION_LINE)
        .min_w_0()
        .gap(space::S1)
        .type_caption()
        .text_color(ink)
        .child(
            svg()
                .path(sign(first).path())
                .size(size::DIGIT + space::S1)
                .flex_none()
                .text_color(ink),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(shown.join(" · "))),
        )
        .when(more > 0, |line| {
            line.child(
                div()
                    .flex_none()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from(format!("+{more}"))),
            )
        })
        .children(words::apart(&look.history, at).map(|apart| {
            div()
                .flex_none()
                .tabular()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(apart))
        }));
    Some(
        div()
            .mt(-space::S1)
            .opacity(told.ink)
            .child(line.test_support()),
    )
}
