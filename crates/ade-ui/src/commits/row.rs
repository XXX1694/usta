use ade_core::{SessionId, time};
use ade_git::{Commit, CommitId, Name, NameKind, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, HighlightStyle, Hsla, Role, SharedString, StyledText,
    TestSupportExt, Window, div,
};

use super::acts;
use super::look::Look;
use super::tree::Tree;
use super::words;
use crate::motion::hover_fill;
use crate::tokens::{Type, commits as token, inner_ring, radius, size, space, toc};
use crate::widgets::{ROW_GROUP, glyph, maker_mark};
use crate::{fill, ids};

const MOST_NAMES: usize = 3;

struct Told<'a> {
    commit: &'a Commit,
    at: usize,
    maker: Option<SessionId>,
    chosen: bool,
    lit: bool,
    ink: f32,
}

impl Tree {
    pub(super) fn row(
        &self,
        look: &Look,
        at: usize,
        ink: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(commit) = look.history.commit(at) else {
            return div().into_any_element();
        };
        let id = commit.id;
        let told = Told {
            commit,
            at,
            maker: self.maker_of(id),
            chosen: self.is_open(id, cx),
            lit: self.is_lit(id, window),
            ink,
        };
        let row_id = ids::commit(id);
        let (shown, track) = hover_fill(
            &row_id,
            fill::hover(cx).opacity(toc::HOVERED),
            window,
            cx,
        );
        let ground = if told.chosen { fill::hover(cx) } else { shown };
        let said = SharedString::from(words::told(&look.history, at, commit));
        let spoken = said.replace('\n', ", ");
        let ring = inner_ring(cx.theme().ring);
        let menu = acts::menu(self.chronicle(), id, told.maker);
        v_flex()
            .id(row_id)
            .group(ROW_GROUP)
            .relative()
            .size_full()
            .rounded(radius::MD)
            .cursor_pointer()
            .bg(ground)
            .when(told.lit, |row| row.shadow(ring))
            .on_hover(track)
            .role(Role::ListItem)
            .aria_label(spoken)
            .pl(look.lanes.text())
            .pr(space::S2)
            .child(subject(look, &told, cx))
            .children(names(look, at, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.press(id, cx)))
            .tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
            .test_support()
            .context_menu(menu)
            .into_any_element()
    }
}

fn words_ink(look: &Look, told: &Told<'_>, cx: &App) -> Hsla {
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

fn subject(look: &Look, told: &Told<'_>, cx: &App) -> Div {
    let text = SharedString::from(told.commit.subject.to_string());
    let kind = words::prefix(&text);
    let aside = HighlightStyle {
        color: Some(fill::idle(cx).opacity(told.ink)),
        ..HighlightStyle::default()
    };
    let quiet = (kind > 0).then_some((0..kind, aside));
    h_flex()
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
        .child(aside_of(look, told, cx))
}

fn aside_of(look: &Look, told: &Told<'_>, cx: &App) -> Div {
    let quiet = fill::idle(cx).opacity(told.ink);
    let standing = match look.history.standing(told.at) {
        Standing::Shared => None,
        Standing::OnlyHere => Some(IconName::ArrowUp),
        Standing::OnlyThere => Some(IconName::ArrowDown),
    };
    let when = words::when(told.commit.at(), time::now());
    h_flex()
        .flex_none()
        .gap(space::S1)
        .children(told.maker.map(|_| maker_mark(token::MARK, told.ink, cx)))
        .children(standing.map(|icon| glyph(icon, size::DIGIT + space::S0_5, false, cx)))
        .child(
            div()
                .type_note()
                .text_color(quiet)
                .child(SharedString::from(when)),
        )
}

fn sign(name: &Name) -> IconName {
    match name.kind {
        NameKind::Tag => IconName::Tag,
        NameKind::Server => IconName::Cloud,
        NameKind::Branch if name.folder.is_some() && !name.here => IconName::FolderGit2,
        NameKind::Branch | NameKind::Detached => IconName::GitBranch,
    }
}

fn names(look: &Look, at: usize, cx: &App) -> Option<Div> {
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
    Some(
        h_flex()
            .id(ids::commit_names(look.history.commit(at)?.id))
            .h(size::CAPTION_LINE)
            .mt(-space::S1)
            .min_w_0()
            .gap(space::S1)
            .type_caption()
            .text_color(ink)
            .child(
                gpui_kit::svg()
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
            }),
    )
    .map(|line| div().child(line.test_support()))
}

pub(super) fn is_known(look: &Look, id: CommitId) -> bool {
    look.history.place_of(id).is_some()
}
