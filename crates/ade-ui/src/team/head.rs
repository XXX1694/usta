use ade_core::team::Member;
use ade_core::timeline::file_name;
use ade_core::{EventId, Picture, Standing};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::MotionReveal;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, Role as Aria, SharedString, TestSupportExt, Window,
    div,
};

use super::around::Around;
use super::measure::{as_many_as_fit, at_its_widest, fits, width_of};
use super::plan::{Place, Plan};
use super::telling::telling;
use super::who::{Cast, mark};
use super::words::{headline, price, somebody_asks, span};
use super::{Only, TeamView};
use crate::choice::{Hang, Options, choice};
use crate::crew::role_of;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::role::Role;
use crate::session::{first_sentences, first_words};
use crate::shortcuts::FocusComposer;
use crate::tokens::{Type, face, radius, size, space, team};
use crate::widgets::{dot, inline_icon};
use crate::words::Words as _;

fn is_a_check(member: &Member) -> bool {
    matches!(
        role_of(member),
        Role::Checker | Role::Reviewer | Role::Guard
    )
}

fn who_checked(picture: &Picture) -> Option<EventId> {
    let checks = picture.members.iter().filter(|member| is_a_check(member));
    let told = checks.filter(|member| member.standing() == Standing::Done);
    let told = told.filter(|member| member.report().is_some() && picture.is_over());
    told.max_by_key(|member| member.ended())?.key()
}

fn has_the_last_word(picture: &Picture) -> bool {
    let main = &picture.main;
    let reported = picture.members.iter().filter_map(Member::ended).max();
    let is_last = main.said_at().is_some_and(|said| Some(said) >= reported);
    is_last && main.standing() == Standing::Done && picture.is_over()
}

pub(super) fn who_concludes(picture: &Picture) -> Option<Option<EventId>> {
    match has_the_last_word(picture) {
        true => Some(None),
        false => who_checked(picture).map(Some),
    }
}

impl TeamView {
    pub(crate) fn way_back(&self, cx: &App) -> Option<Div> {
        let session = self.cockpit.read(cx).session_of_the_panel()?;
        let title = SharedString::from(session.shown_title().to_owned());
        let back = Button::new(ids::TEAM_BACK_TO_THE_CHAT)
            .label(say::team::to_the_chat())
            .icon(IconName::ChevronLeft)
            .word(cx.theme().muted_foreground, cx)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(FocusComposer), cx));
        let title = div().min_w_0().truncate().type_running_head().child(title);
        let way = h_flex().flex_1().min_w_0().gap(space::S2);
        Some(way.child(div().flex_none().child(back)).child(title))
    }

    fn is_in_sight(&self, place: Place) -> bool {
        let view = self.rows.bounds();
        let row = self.places.borrow().get(&place).copied();
        row.is_none_or(|row| row.top() >= view.top() && row.bottom() <= view.bottom())
    }

    fn is_seen_elsewhere(&self, around: &Around<'_>) -> bool {
        let everyone = around.picture.members.iter().chain([&around.picture.main]);
        let mut asking = everyone.filter(|member| member.standing() == Standing::AsksYou);
        let listed = around.plan.order();
        around.beside.is_some()
            || asking.any(|member| {
                let place = Place::Member(member.key());
                listed.contains(&place) && self.is_in_sight(place)
            })
    }

    pub(super) fn whole_price(&self, picture: &Picture, cx: &Context<Self>) -> SharedString {
        let took = span(picture.took());
        let took = match picture.is_over() {
            true => took,
            false => say::team::so_far(took),
        };
        let session = self.cockpit.read(cx).session_of_the_panel();
        let spent = session.and_then(|session| session.spent.as_ref());
        let paid = spent.filter(|spent| spent.dollars > 0.0);
        match paid {
            Some(spent) => format!("{took}. {}", price(spent.dollars)).into(),
            None => took.into(),
        }
    }

    pub(super) fn head(&self, around: &Around<'_>, window: &Window, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let picture = around.picture;
        let told = headline(picture);
        let rest = told.rest.iter().map(|(_, told)| told);
        let spoken = std::iter::once(&told.first).chain(rest);
        let spoken = spoken.cloned().collect::<Vec<_>>().join(", ");
        let is_out_of_sight = somebody_asks(picture) && !self.is_seen_elsewhere(around);
        let first = at_its_widest(&told.first);
        let bold = FontWeight::SEMIBOLD;
        let first = width_of(&first, face::TITLE.px(), bold, window, cx);
        let beside = around.plan.width - first - team::AROUND_CONTROLS.points();
        let measured = (face::BODY.px(), window, &**cx);
        let last_to_go = told.rest.iter().min_by_key(|(rank, _)| *rank);
        let goes_under = last_to_go.is_some_and(|(_, part)| !fits(part, beside, measured));
        let room = match goes_under {
            true => around.plan.width - team::AROUND_CONTROLS.points(),
            false => beside,
        };
        let rest = as_many_as_fit(&told.rest, room, measured);
        let hint = self.whole_price(picture, cx);
        let is_apart = self.cockpit.read(cx).panel_is_apart();
        let whole = (!is_apart).then(|| {
            Button::new(ids::TEAM_WHOLE)
                .ghost()
                .icon(IconName::Maximize2)
                .text_color(theme.muted_foreground)
                .tooltip(say::team::whole_window())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.show_the_whole_team(cx));
                }))
        });
        let headline = h_flex()
            .id(ids::TEAM_FIGURES)
            .flex_1()
            .min_w_0()
            .items_baseline()
            .gap(space::S2)
            .when(goes_under, |headline| headline.flex_wrap().gap_y_0())
            .child(
                h_flex()
                    .id(ids::TEAM_COUNT)
                    .flex_none()
                    .gap(space::S2)
                    .children(is_out_of_sight.then(|| dot(fill::waiting(cx))))
                    .type_title()
                    .text_color(theme.foreground)
                    .child(telling(ids::TEAM_HEADLINE, told.first))
                    .test_support(),
            )
            .child(
                div()
                    .id(ids::TEAM_BESIDE_THE_FIGURE)
                    .aria_label(rest.clone())
                    .when(goes_under, |rest| rest.w_full())
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .text_color(theme.muted_foreground)
                    .child(telling(ids::TEAM_REST, rest))
                    .test_support(),
            )
            .role(Aria::Heading)
            .aria_label(spoken)
            .test_support()
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx));
        h_flex()
            .flex_none()
            .w_full()
            .min_h(size::SUBBAR)
            .pl(space::S2)
            .gap(space::S3)
            .child(headline)
            .children(whole)
    }

    pub(super) fn found(
        &self,
        (picture, cast): (&Picture, &Cast),
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let edge = self.result?.edge(window, cx);
        if edge.opened <= 0.0 {
            return None;
        }
        let key = who_concludes(picture)?;
        let member = picture.who(key)?;
        let told = match key {
            None => first_sentences(member.said()?),
            Some(_) => first_words(member.report()?.1),
        };
        let told = SharedString::from(cast.near(&told));
        let whose = key.map(|_| {
            h_flex()
                .gap(space::S2)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(mark(member, size::META_LINE.px(), cx))
                .child(say::team::found())
        });
        let (label, lines) = match key {
            None => (told.clone(), team::RESULT_LINES),
            Some(_) => (SharedString::from(say::team::found()), team::FOUND_LINES),
        };
        let block = v_flex()
            .id(ids::TEAM_FOUND)
            .flex_none()
            .w_full()
            .px(space::S2)
            .pb(space::S4)
            .gap(space::S1)
            .rounded(radius::MD)
            .cursor_pointer()
            .role(Aria::Button)
            .aria_label(label)
            .keyboard_stop(cx)
            .on_click(cx.listener(move |this, _, window, cx| this.enter(key, window, cx)))
            .children(whose)
            .child(
                div()
                    .w_full()
                    .type_body()
                    .text_ellipsis()
                    .line_clamp(lines)
                    .child(told),
            )
            .test_support();
        let block = div().w_full().opacity(edge.words).child(block);
        let id = ids::team_told(None, "found");
        Some(MotionReveal::new(id, edge.opened, block.into_any_element()).into_any_element())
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
            Only::Everyone => say::roles::everyone().to_owned(),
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
            .child(say::team::messages())
            .child(inline_icon(IconName::ChevronDown).text_color(fill::idle(cx)))
            .on_click(cx.listener(|this, _, _, cx| this.turn_the_talk(cx)));
        let title = title.test_support();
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
            .child(title)
            .children(filter)
    }

    pub(super) fn shared_files(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let rows: Vec<AnyElement> = around
            .picture
            .shared_files()
            .map(|file| {
                let name = file_name(&file.path).to_owned();
                let whose = say::team::changed_by(around.cast.together(&file.by));
                let measured = (face::BODY.px(), window, &**cx);
                let taken = width_of(&name, measured.0, FontWeight::NORMAL, window, cx)
                    + f32::from(space::S2 * 4. + space::S1 + team::SLOT.px());
                let whose = match fits(&whose, around.plan.width - taken, measured) {
                    true => whose,
                    false => say::team::changed_by_so_many(file.by.len()),
                };
                let path = file.path.clone();
                let hover = fill::hover(cx);
                h_flex()
                    .id(ids::team_file(&file.path))
                    .w_full()
                    .h(size::ROW_SM)
                    .px(space::S2)
                    .gap(space::S2)
                    .rounded(radius::MD)
                    .type_body()
                    .text_color(cx.theme().muted_foreground)
                    .cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .role(Aria::Button)
                    .aria_label(format!("{name}, {whose}"))
                    .keyboard_stop(cx)
                    .child(
                        h_flex()
                            .flex_none()
                            .w(team::SLOT)
                            .justify_center()
                            .child(inline_icon(IconName::Files).text_color(fill::idle(cx))),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(fill::soft(cx))
                            .child(SharedString::from(name)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .ml(space::S1)
                            .child(SharedString::from(whose)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.show_file(&path, cx)))
                    .test_support()
                    .into_any_element()
            })
            .collect();
        let list = v_flex().flex_none().w_full();
        (!rows.is_empty()).then(|| list.children(rows).into_any_element())
    }
}
