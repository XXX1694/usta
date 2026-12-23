use ade_core::team::Member;
use ade_core::{EventId, Picture, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, div};

use super::eye::Eye;
use super::plan::{Place, Plan};
use super::who::{Cast, mark, role_of, sign};
use super::words::{EVERYONE, FOUND, PLAY_AGAIN, REPLAY, cost, headline, price, span};
use super::{Only, TeamView};
use crate::choice::{Hang, Options, choice};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::role::Role;
use crate::session::first_words;
use crate::tokens::{Type, radius, size, space, team};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;
use ade_core::timeline::file_name;

const TALK: &str = "Messages";
const CHANGED_BY_SEVERAL: &str = "changed by";

fn is_a_check(member: &Member) -> bool {
    matches!(
        role_of(member),
        Role::Checker | Role::Reviewer | Role::Guard
    )
}

pub(super) fn who_checked(picture: &Picture) -> Option<EventId> {
    let checks = picture.members.iter().filter(|member| is_a_check(member));
    let told = checks.filter(|member| member.standing() == Standing::Done);
    let told = told.filter(|member| member.report().is_some() && picture.is_over());
    told.max_by_key(|member| member.ended())?.key()
}

impl TeamView {
    fn figures(&self, picture: &Picture, cx: &Context<Self>) -> AnyElement {
        let is_over = picture.is_over();
        let took = (!is_over && !cx.reduce_motion()).then(|| span(picture.took()));
        let tokens = picture.tokens().map(cost);
        let session = self.cockpit.read(cx).selected_session();
        let spent = session.and_then(|session| session.spent.as_ref());
        let paid = spent.filter(|spent| spent.dollars > 0.0);
        let paid = paid.map(|spent| price(spent.dollars));
        let beside = [tokens.clone().filter(|_| !is_over), paid];
        let beside: Vec<String> = beside.into_iter().flatten().collect();
        let shown = [took, tokens.filter(|_| is_over)];
        let shown: Vec<String> = shown.into_iter().flatten().collect();
        div()
            .id(ids::TEAM_FIGURES)
            .flex_none()
            .type_note()
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(shown.join(" · ")))
            .when(!beside.is_empty(), |figures| {
                let beside = SharedString::from(beside.join(". "));
                figures.tooltip(move |window, cx| Tooltip::new(beside.clone()).build(window, cx))
            })
            .into_any_element()
    }

    pub(super) fn head(&self, picture: &Picture, eye: &Eye<'_>, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let told = headline(picture);
        let bright = match told.waits_for_you {
            true => fill::waiting(cx),
            false => theme.foreground,
        };
        let has_a_story = picture.words.len() > 1;
        let replay = (!eye.is_a_film() && has_a_story).then(|| {
            Button::new(ids::TEAM_REPLAY)
                .label(REPLAY)
                .word(theme.muted_foreground, cx)
                .tooltip(PLAY_AGAIN)
                .on_click(cx.listener(|this, _, _, cx| this.open_film(cx)))
        });
        let comma = if told.quiet.is_empty() { "" } else { "," };
        h_flex()
            .flex_none()
            .w_full()
            .min_h(size::SUBBAR)
            .px(space::S2)
            .gap(space::S3)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(space::S2)
                    .child(
                        div()
                            .flex_none()
                            .type_title()
                            .text_color(bright)
                            .child(SharedString::from(told.bright)),
                    )
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap(space::S1)
                            .type_body()
                            .text_color(theme.muted_foreground)
                            .child(div().min_w_0().truncate().child(SharedString::from(
                                match &told.failed {
                                    Some(_) => format!("{}{comma}", told.quiet),
                                    None => told.quiet,
                                },
                            )))
                            .children(told.failed.map(|failed| {
                                div()
                                    .flex_none()
                                    .text_color(theme.danger)
                                    .child(SharedString::from(failed))
                            })),
                    ),
            )
            .children((!eye.is_a_film()).then(|| self.figures(picture, cx)))
            .children(replay)
            .children(self.film_keys(picture, cx))
    }

    pub(super) fn found(
        &self,
        (picture, cast): (&Picture, &Cast),
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let last = picture.member(who_checked(picture)?)?;
        let (_, text) = last.report()?;
        let key = last.key();
        let block = v_flex()
            .id(ids::TEAM_FOUND)
            .flex_none()
            .w_full()
            .px(space::S2)
            .pb(space::S4)
            .gap(space::S1)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open_member(key, cx)))
            .child(
                h_flex()
                    .gap(space::S2)
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(mark(last, size::META_LINE, cx))
                    .child(FOUND),
            )
            .child(
                div()
                    .w_full()
                    .type_body()
                    .text_ellipsis()
                    .line_clamp(team::FOUND_LINES)
                    .child(SharedString::from(cast.near(&first_words(text)))),
            )
            .test_support();
        Some(block.into_any_element())
    }

    pub(super) fn feed_head(&self, picture: &Picture, cast: &Cast, cx: &Context<Self>) -> Div {
        let all: Vec<Only> = std::iter::once(Only::Everyone)
            .chain(
                Plan::of_everyone(picture)
                    .into_iter()
                    .skip(1)
                    .map(Only::One),
            )
            .collect();
        let named = |only: Only| match only {
            Only::Everyone => EVERYONE.to_owned(),
            Only::One(key) => cast.name(key),
        };
        let view = cx.entity().downgrade();
        let filter = (picture.members.len() > 1).then(|| {
            choice(
                ids::TEAM_FILTER,
                Hang::End,
                Options::named(self.only, &all, named).unset(self.only == Only::Everyone),
                move |only, cx| {
                    let _ = view.update(cx, |this, cx| this.show_only(only, cx));
                },
                cx,
            )
        });
        let title = h_flex()
            .id(ids::TEAM_LAST)
            .gap(space::S1)
            .rounded(radius::MD)
            .type_caption()
            .font_medium()
            .text_color(cx.theme().muted_foreground)
            .cursor_pointer()
            .child(TALK)
            .child(inline_icon(IconName::ChevronDown).text_color(fill::idle(cx)))
            .on_click(cx.listener(|this, _, _, cx| this.turn_the_talk(cx)));
        let title = match self.walked {
            true => self.walk.stop(Place::Talk, title.keyboard_ring(cx)),
            false => self.walk.stop(Place::Talk, title),
        };
        h_flex()
            .flex_none()
            .w_full()
            .h(size::ROW_XL)
            .px(space::S2)
            .justify_between()
            .child(title.test_support())
            .children(filter)
    }

    pub(super) fn shared_files(&self, picture: &Picture, cx: &Context<Self>) -> Option<Div> {
        let rows: Vec<AnyElement> = picture
            .shared_files()
            .map(|file| {
                let signs = file.by.iter().filter_map(|key| {
                    let member = picture.who(*key).filter(|member| !member.is_main())?;
                    Some(sign(member)?.mark(team::SIGN).into_any_element())
                });
                let path = file.path.clone();
                let hover = fill::hover(cx);
                h_flex()
                    .id(ids::team_file(&file.path))
                    .w_full()
                    .h(size::ROW_SM)
                    .px(space::S2)
                    .gap(space::S2)
                    .rounded(radius::MD)
                    .type_meta()
                    .cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .child(inline_icon(IconName::Files).text_color(cx.theme().foreground))
                    .child(
                        mono(file_name(&file.path).to_owned(), cx)
                            .min_w_0()
                            .truncate()
                            .text_color(cx.theme().foreground),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(cx.theme().muted_foreground)
                            .child(SharedString::from(format!(
                                "{CHANGED_BY_SEVERAL} {}",
                                file.by.len()
                            ))),
                    )
                    .children(signs)
                    .on_click(cx.listener(move |this, _, _, cx| this.show_file(&path, cx)))
                    .test_support()
                    .into_any_element()
            })
            .collect();
        (!rows.is_empty()).then(|| v_flex().flex_none().w_full().pt(space::S2).children(rows))
    }
}
