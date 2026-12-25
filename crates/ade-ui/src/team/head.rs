use ade_core::team::Member;
use ade_core::timeline::file_name;
use ade_core::{EventId, Picture, Standing};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::MotionReveal;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Role as Aria, SharedString, TestSupportExt, Window, div};

use super::around::Around;
use super::measure::{as_many_as_fit, at_its_widest, width_of};
use super::plan::{Place, Plan};
use super::telling::telling;
use super::view::words_of_the_choice;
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
use crate::tokens::scale::Size;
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

    fn whole_price(&self, picture: &Picture, cx: &Context<Self>) -> SharedString {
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

    pub(super) fn head(
        &self,
        around: &Around<'_>,
        live: &Picture,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let theme = cx.theme();
        let picture = match around.rewinds {
            Some(_) => live,
            None => around.picture,
        };
        let is_a_film = around.eye.is_a_film();
        let told = headline(picture);
        let spoken = std::iter::once(&told.first).chain(&told.rest);
        let spoken = spoken.cloned().collect::<Vec<_>>().join(", ");
        let is_out_of_sight =
            !is_a_film && somebody_asks(picture) && !self.is_seen_elsewhere(around);
        let medium = gpui_kit::FontWeight::MEDIUM;
        let (bold, regular) = (gpui_kit::FontWeight::SEMIBOLD, face::BODY);
        let first = width_of(
            &at_its_widest(&told.first),
            face::TITLE.px(),
            bold,
            window,
            cx,
        );
        let words = || words_of_the_choice().chain([say::team::replay()]);
        let words = |size: Size| -> f32 {
            let wide = |word| width_of(word, size.px(), medium, window, cx);
            words().map(wide).sum()
        };
        let least = first + words(face::META) + team::CONTROLS_AIR;
        let is_apart = !is_a_film && least > around.plan.width;
        let controls = match is_apart {
            true => f32::from(space::S6),
            false => team::AROUND_CONTROLS.points() + words(face::BODY),
        };
        let room = around.plan.width - first - controls;
        let rest = as_many_as_fit(&told.rest, room, (regular.px(), window, cx));
        let hint = self.whole_price(picture, cx);
        let has_a_story = picture.words.len() > 1;
        let replay = (!is_a_film && has_a_story).then(|| {
            Button::new(ids::TEAM_REPLAY)
                .label(say::team::replay())
                .control(cx)
                .text_color(theme.muted_foreground)
                .px(space::S2)
                .mr(-space::S1)
                .tooltip(say::team::play_again())
                .on_click(cx.listener(|this, _, window, cx| this.open_film(window, cx)))
        });
        let headline = h_flex()
            .id(ids::TEAM_FIGURES)
            .flex_1()
            .min_w_0()
            .items_baseline()
            .gap(space::S2)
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
            .when(!is_a_film, |headline| {
                headline.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            });
        let line = || h_flex().flex_none().w_full().px(space::S2).gap(space::S3);
        let choice = (!is_a_film).then(|| self.choice_of_view(cx));
        let head = line().min_h(size::SUBBAR).child(headline);
        if is_apart {
            let below = line().min_h(size::ROW_SM).children(choice).children(replay);
            return v_flex().flex_none().w_full().child(head).child(below);
        }
        head.children(choice)
            .children(replay)
            .children(self.film_keys(cx))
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
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let rows: Vec<AnyElement> = around
            .picture
            .shared_files()
            .map(|file| {
                let name = file_name(&file.path).to_owned();
                let whose = say::team::changed_by(around.cast.together(&file.by));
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
