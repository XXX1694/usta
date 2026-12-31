use std::mem::swap;
use std::time::Instant;

use ade_core::{AgentStatus, Project, SessionId, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Hsla, SharedString, TestSupportExt, Window, div,
};

use super::header::whole_place;
use super::island::Lies;
use super::sheet::Sheet;
use super::{SessionView, edge, input, jump, sheet};
use crate::cockpit::{Cockpit, Half};
use crate::column_head::{self, Rule};
use crate::fill;
use crate::ids;
use crate::look::Material;
use crate::motion::{now, progress};
use crate::shortcuts::CloseColumn;
use crate::signal;
use crate::status::name_of;
use crate::surface;
use crate::tokens::{Type, mix, motion, size, space};
use crate::widgets::still_mark;

#[derive(Default)]
pub(super) struct Paired {
    behind: Option<Entity<SessionView>>,
    is_behind: bool,
    turned: Option<Instant>,
}

impl SessionView {
    pub(crate) fn behind(
        front: &Entity<Self>,
        cockpit: &Entity<Cockpit>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let behind = cx.new(|cx| {
            let mut view = Self::new(cockpit.clone(), window, cx);
            view.pair.is_behind = true;
            view
        });
        let led = behind.clone();
        front.update(cx, |front, _| front.pair.behind = Some(led));
        behind
    }

    pub(super) fn is_behind(&self) -> bool {
        self.pair.is_behind
    }

    pub(super) fn trades_places(
        &mut self,
        selected: Option<SessionId>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(behind) = self.pair.behind.clone() else {
            return false;
        };
        let stands_there = selected.is_some() && behind.read(cx).shown == selected;
        if stands_there {
            let turned = Some(now(cx));
            self.pair.turned = turned;
            behind.update(cx, |behind, cx| {
                behind.pair.turned = turned;
                self.trades_the_feed_with(behind);
                cx.notify();
            });
            self.look_at_the_cards(false);
            self.look_at_the_cards(true);
        }
        stands_there
    }

    fn trades_the_feed_with(&mut self, other: &mut Self) {
        for view in [&mut *self, &mut *other] {
            view.leaving.clear();
            view.last_seen = None;
            view.settling = None;
        }
        swap(&mut self.shown, &mut other.shown);
        swap(&mut self.list, &mut other.list);
        swap(&mut self.steady, &mut other.steady);
        swap(&mut self.trimmed, &mut other.trimmed);
        swap(&mut self.reads_on, &mut other.reads_on);
        swap(&mut self.sought, &mut other.sought);
        swap(&mut self.expanded, &mut other.expanded);
        swap(&mut self.whole_calls, &mut other.whole_calls);
        swap(&mut self.told_calls, &mut other.told_calls);
        swap(&mut self.folds, &mut other.folds);
        swap(&mut self.crews, &mut other.crews);
        swap(&mut self.choices, &mut other.choices);
        swap(&mut self.replied, &mut other.replied);
        swap(&mut self.readings, &mut other.readings);
        swap(&mut self.pastes, &mut other.pastes);
        swap(&mut self.arrivals, &mut other.arrivals);
        swap(&mut self.hold, &mut other.hold);
        swap(&mut self.figures, &mut other.figures);
        swap(&mut self.texts, &mut other.texts);
    }

    pub(super) fn leads_the_one_behind(&self, cx: &mut Context<Self>) {
        let beside = self.cockpit.read(cx).beside();
        let Some(behind) = &self.pair.behind else {
            return;
        };
        if beside.is_none() && behind.read(cx).shown.is_none() {
            return;
        }
        behind.update(cx, |behind, cx| {
            if behind.shown != beside {
                behind.begins_with(beside, cx);
            }
            cx.notify();
        });
    }

    pub(super) fn half(&self, cx: &App) -> Option<Half> {
        let view = self.cockpit.read(cx);
        view.beside_shown()?;
        Some(match self.is_behind() {
            true => view.front_half().other(),
            false => view.front_half(),
        })
    }

    fn brightness(&self, window: &Window, cx: &App) -> f32 {
        progress(
            !self.is_behind(),
            self.pair.turned,
            motion::FAST,
            window,
            cx,
        )
    }

    fn ink_of_the_feed(&self, window: &Window, cx: &App) -> Option<Hsla> {
        self.half(cx)?;
        let share = self.brightness(window, cx);
        Some(mix(fill::control(cx), cx.theme().foreground, share))
    }

    pub(super) fn head(
        &self,
        session: &TaskSession,
        project: Option<&Project>,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        match self.half(cx) {
            Some(half) => self
                .head_of_a_column(session, project, half, window, cx)
                .into_any_element(),
            None => self.header(session, project, window, cx).into_any_element(),
        }
    }

    fn head_of_a_column(
        &self,
        session: &TaskSession,
        project: Option<&Project>,
        half: Half,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let bright = self.brightness(window, cx);
        let inset = self.sheet().text_left(self.room.get());
        let row = match half {
            Half::Left => column_head::row(inset),
            Half::Right => h_flex().pr(space::S3).gap(space::S2).pl(inset),
        };
        let place = whole_place(session, project);
        let name = div()
            .truncate()
            .type_running_head()
            .text_color(mix(theme.muted_foreground, theme.foreground, bright))
            .child(SharedString::from(session.shown_title().to_owned()));
        let title = v_flex()
            .id(ids::SESSION_NAME)
            .flex_1()
            .min_w_0()
            .child(name)
            .when(!place.is_empty(), |title| {
                title.child(
                    div()
                        .truncate()
                        .type_caption()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(place)),
                )
            })
            .test_support();
        let cockpit = self.cockpit.clone();
        let close = Button::new(ids::CHAT_CLOSE)
            .ghost()
            .text_color(theme.muted_foreground)
            .icon(IconName::X)
            .tooltip_with_action(say::columns::close(), &CloseColumn, None)
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.close_column(half, cx));
            });
        let row = row.child(title).child(close);
        let line = column_head::edge(cx)
            .bottom_0()
            .bg(mix(theme.border, theme.foreground, bright));
        div()
            .relative()
            .flex_none()
            .w_full()
            .child(column_head::column_head(
                ids::SESSION_HEAD,
                Rule::Open,
                row,
                cx,
            ))
            .child(line)
    }

    pub(super) fn timeline(
        &self,
        session: &TaskSession,
        sheet: Sheet,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let keys = (!self.is_behind()).then(|| self.feed_keys(cx));
        let is_cut = self.scrolled_under(session) && !self.has_a_line(session.id, cx);
        div()
            .id(ids::SESSION_TIMELINE)
            .relative()
            .flex_1()
            .min_h_0()
            .when_some(self.ink_of_the_feed(window, cx), |feed, ink| {
                feed.text_color(ink)
            })
            .children(keys)
            .child(self.measured_feed())
            .child(self.rows_that_stand(cx))
            .child(sheet::measured(
                self.feed.clone(),
                |at| at.size.height,
                cx.entity(),
            ))
            .child(edge::clean_start(sheet, cx))
            .when(is_cut, |feed| feed.child(column_head::edge(cx).top_0()))
            .when(!self.follows_the_end(), |feed| {
                feed.child(column_head::edge(cx).bottom_0())
            })
            .test_support()
            .vertical_scrollbar(&self.list)
            .child(jump::watched(self, cx))
            .into_any_element()
    }

    pub(super) fn stands_behind(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = self.cockpit.read(cx).state();
        let Some(session) = self.shown.and_then(|id| state.session(id)).cloned() else {
            return div().size_full().into_any_element();
        };
        let project = state.project_of(&session).cloned();
        self.stand_while_rows_open(window, cx);
        self.stand_while_it_settles();
        self.texts.turn();
        self.note_the_turn(session.agent_status);
        self.begin_frame();
        self.looks_for_what_is_asked(Lies::OnTheWindow, cx);
        let sheet = self.sheet();
        let chat = v_flex()
            .relative()
            .size_full()
            .child(sheet::measured(
                self.room.clone(),
                |at| at.size.width,
                cx.entity(),
            ))
            .child(self.head(&session, project.as_deref(), window, cx))
            .child(self.timeline(&session, sheet, window, cx))
            .child(self.foot_behind(&session, sheet, cx));
        surface::rimmed_at(Material::Pane, self.seam(cx), chat, cx).into_any_element()
    }

    fn foot_behind(&self, session: &TaskSession, sheet: Sheet, cx: &App) -> Div {
        let theme = cx.theme();
        let quiet = theme.muted_foreground;
        let view = self.cockpit.read(cx);
        let told = match view.has_open_card(session.id) {
            true => Some(say::status::waits_for_you().to_owned()),
            false => signal::of(session, view, time::now()).said(),
        };
        let mark = still_mark(session.agent, AgentStatus::Idle, 0., cx);
        let mark = h_flex().h(size::ROW).child(mark).into_any_element();
        let (note, inline) = sheet.placed(mark);
        let told = h_flex()
            .h(size::ROW)
            .gap(space::S3)
            .type_body()
            .text_color(quiet)
            .children(inline)
            .children(told.map(|told| div().min_w_0().truncate().child(SharedString::from(told))));
        let field = div()
            .w_full()
            .py(space::S3)
            .border_t_1()
            .border_color(theme.border)
            .truncate()
            .type_living()
            .text_color(quiet)
            .child(input::placeholder(name_of(session), false, false));
        v_flex()
            .relative()
            .w_full()
            .flex_none()
            .gap(space::S1)
            .pb(space::S2)
            .child(self.measured_foot())
            .child(sheet.row(note, told))
            .child(sheet.row(None, field))
    }
}
