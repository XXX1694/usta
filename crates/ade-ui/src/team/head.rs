use ade_core::team::Member;
use ade_core::{Picture, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, div};

use super::eye::Eye;
use super::tree::in_order;
use super::who::{Cast, mark, role_of, sign};
use super::words::{EVERYONE, FOUND, REPLAY, cost, headline, price, span};
use super::{Only, TeamView};
use crate::choice::{Hang, Options, choice};
use crate::fill;
use crate::ids;
use crate::role::Role;
use crate::session::said;
use crate::tokens::{Type, radius, size, space, team};
use crate::widgets::{inline_icon, mono};
use ade_core::timeline::file_name;

const CHANGED_BY_SEVERAL: &str = "changed by";

fn is_a_check(member: &Member) -> bool {
    matches!(
        role_of(member),
        Role::Checker | Role::Reviewer | Role::Guard
    )
}

impl TeamView {
    pub(super) fn head(&self, picture: &Picture, eye: &Eye<'_>, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let told = headline(picture);
        let bright = match told.waits_for_you {
            true => fill::waiting(cx),
            false => theme.foreground,
        };
        let is_live = !picture.is_over();
        let took =
            (is_live && (eye.is_a_film() || !cx.reduce_motion())).then(|| span(picture.took()));
        let figures = [took, picture.tokens().map(cost)];
        let figures: Vec<String> = figures.into_iter().flatten().collect();
        let session = self.cockpit.read(cx).selected_session();
        let spent = session.and_then(|session| session.spent.as_ref());
        let paid = spent
            .filter(|spent| spent.dollars > 0.0 && !eye.is_a_film())
            .map(|spent| price(spent.dollars));
        let replay = (!eye.is_a_film() && picture.words.len() > 1).then(|| {
            Button::new(ids::TEAM_REPLAY)
                .ghost()
                .icon(IconName::RotateCcw)
                .tooltip(REPLAY)
                .on_click(cx.listener(|this, _, _, cx| this.open_film(cx)))
        });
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
                        div()
                            .min_w_0()
                            .truncate()
                            .type_body()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(told.quiet)),
                    ),
            )
            .child(
                div()
                    .id(ids::TEAM_FIGURES)
                    .flex_none()
                    .type_note()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(figures.join(" · ")))
                    .when_some(paid, |figures, paid| {
                        figures
                            .tooltip(move |window, cx| Tooltip::new(paid.clone()).build(window, cx))
                    }),
            )
            .children(replay)
    }

    pub(super) fn found(&self, picture: &Picture, cx: &Context<Self>) -> Option<AnyElement> {
        if !picture.is_over() {
            return None;
        }
        let checks = picture.members.iter().filter(|member| is_a_check(member));
        let last = checks
            .filter(|member| member.standing() == Standing::Done)
            .max_by_key(|member| member.ended())?;
        let (id, text) = last.report()?;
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
                    .child(mark(last, picture.members.len() < 2, size::META_LINE, cx))
                    .child(FOUND),
            )
            .child(
                div()
                    .w_full()
                    .type_body()
                    .line_clamp(team::TASK_LINES)
                    .child(said(id, text, cx)),
            )
            .test_support();
        Some(block.into_any_element())
    }

    pub(super) fn feed_head(
        &self,
        title: &'static str,
        picture: &Picture,
        cast: &Cast,
        cx: &Context<Self>,
    ) -> Div {
        let all: Vec<Only> = std::iter::once(Only::Everyone)
            .chain(
                in_order(picture)
                    .iter()
                    .skip(1)
                    .map(|(member, _)| Only::One(member.key())),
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
        h_flex()
            .flex_none()
            .w_full()
            .h(size::ROW_XL)
            .px(space::S2)
            .justify_between()
            .child(
                div()
                    .type_caption()
                    .font_medium()
                    .text_color(cx.theme().muted_foreground)
                    .child(title),
            )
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
