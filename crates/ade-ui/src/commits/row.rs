use ade_core::time;
use ade_git::{Commit, Name, NameKind, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, HighlightStyle, Hsla, Role, SharedString, Stateful, StyledText, TestSupportExt,
    Window, div, linear_color_stop, linear_gradient, svg,
};

use super::look::{Look, middle};
use super::words;
use crate::motion::hover_fill;
use crate::tokens::{Type, commits as token, inner_ring, mix, radius, size, space, toc};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids};

const MOST_NAMES: usize = 2;
const ALONG: f32 = 90.;

pub(super) struct Row<'a> {
    pub(super) commit: &'a Commit,
    pub(super) at: usize,
    pub(super) chosen: bool,
    pub(super) lit: bool,
    pub(super) ink: f32,
    pub(super) names_ink: f32,
}

pub(super) trait Told {
    fn told_as(self, said: Option<String>) -> Self;
}

impl Told for Stateful<Div> {
    fn told_as(self, said: Option<String>) -> Self {
        self.when_some(said.map(SharedString::from), |part, said| {
            part.tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
        })
    }
}

pub(super) fn row(look: &Look, told: &Row<'_>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = ids::commit(told.commit.id);
    let hover = fill::hover(cx).opacity(toc::HOVERED);
    let (shown, track) = hover_fill(&id, hover, window, cx);
    let said = words::told(&look.history, told.at, told.commit);
    let sign = words::sign(look, told.at);
    let spoken = [Some(said.clone()), sign.clone()];
    let spoken: Vec<String> = spoken.into_iter().flatten().collect();
    let ring = inner_ring(cx.theme().ring);
    let lane = look.lanes.x(look.history.lane(told.at));
    let sign = div()
        .id(ids::commit_sign(told.commit.id))
        .absolute()
        .left(lane - token::SIGN / 2.)
        .top(middle() - token::SIGN / 2.)
        .size(token::SIGN)
        .told_as(sign);
    let words = v_flex()
        .id(ids::commit_said(told.commit.id))
        .size_full()
        .pr(space::S2)
        .child(subject(look, told, cx))
        .children(names(look, told, cx))
        .told_as(Some(said));
    div()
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
        .aria_label(spoken.join("\n").replace('\n', ", "))
        .pl(look.text(told.at))
        .child(words)
        .child(sign)
}

fn words_ink(look: &Look, told: &Row<'_>, cx: &App) -> Hsla {
    let theme = cx.theme();
    let is_here = look.here == Some(told.at);
    let own = look.history.lane(told.at) == 0;
    let ink = match look.history.standing(told.at) {
        _ if told.chosen || is_here => theme.foreground,
        Standing::OnlyThere => fill::idle(cx),
        _ if told.commit.is_merge() => fill::idle(cx),
        _ if own && !look.rests() || look.is_at_work(told.at) => fill::control(),
        _ => theme.muted_foreground,
    };
    ink.opacity(told.ink)
}

fn subject(look: &Look, told: &Row<'_>, cx: &App) -> Div {
    let (kind, words) = words::shown(&told.commit.subject, look.is_roomy(told.at));
    let text = SharedString::from(words.into_owned());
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
        .bg(ground)
        .invisible()
        .group_hover(ROW_GROUP, |age| age.visible())
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(-space::S6)
                .w(space::S6)
                .bg(linear_gradient(
                    ALONG,
                    linear_color_stop(ground.opacity(0.), 0.),
                    linear_color_stop(ground, 1.),
                )),
        )
        .child(words)
}

fn sign(name: &Name) -> IconName {
    match name.kind {
        NameKind::Tag => IconName::Tag,
        NameKind::Server => IconName::Cloud,
        _ if name.folder.is_some() => IconName::FolderGit2,
        NameKind::Branch | NameKind::Detached => IconName::GitBranch,
    }
}

fn names(look: &Look, told: &Row<'_>, cx: &App) -> Option<Div> {
    let names = words::shown_names(&look.history, told.at);
    let first = *names.first()?;
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let more = names.len().saturating_sub(MOST_NAMES);
    let icon = div()
        .id(ids::commit_name_sign(told.commit.id))
        .flex_none()
        .child(
            svg()
                .path(sign(first).path())
                .size(size::DIGIT + space::S1)
                .text_color(quiet),
        )
        .told_as(words::in_its_folder(first));
    let shown = names.iter().take(MOST_NAMES).enumerate().map(|(at, name)| {
        let dot = if at > 0 { "· " } else { "" };
        let said = SharedString::from(format!("{dot}{}", words::called(name)));
        h_flex()
            .min_w_0()
            .gap(space::S1)
            .child(div().min_w_0().truncate().child(said))
            .children(arrows(&look.history, name, cx))
    });
    let line = h_flex()
        .id(ids::commit_names(told.commit.id))
        .h(size::CAPTION_LINE)
        .min_w_0()
        .gap(space::S1)
        .type_caption()
        .text_color(quiet)
        .child(icon)
        .children(shown)
        .when(more > 0, |line| {
            let more = SharedString::from(format!("+{more}"));
            line.child(div().flex_none().text_color(fill::idle(cx)).child(more))
        });
    Some(
        div()
            .mt(-space::S1)
            .opacity(told.names_ink)
            .child(line.test_support()),
    )
}

pub(super) fn arrows(history: &ade_git::History, name: &Name, cx: &App) -> Option<Stateful<Div>> {
    let distance = history.distance_of(name)?;
    let said = SharedString::from(words::distance(distance)?);
    Some(
        div()
            .id(ids::branch_distance(&name.text))
            .flex_none()
            .type_note()
            .tabular()
            .text_color(cx.theme().muted_foreground)
            .child(said)
            .told_as(Some(words::distance_told(distance))),
    )
}
