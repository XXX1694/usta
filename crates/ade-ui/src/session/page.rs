use ade_words as say;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Pixels, TestSupportExt as _, Window, div};

use super::composer::{self, Stands};
use super::island::Lies;
use super::{SessionView, blank, find, goal_card, queue, sheet, tasks};
use crate::cockpit::SendBlock;
use crate::ids;
use crate::motion::Edge;
use crate::status::name_of;
use crate::surface::Foot as _;
use crate::tokens::{answer, space, workline as line};
use crate::variants::strip::after_the_choice;
use crate::widgets::quiet;

impl Render for SessionView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.is_behind() {
            return self.stands_behind(window, cx);
        }
        let view = self.cockpit.read(cx);
        let Some(session) = view.selected_session().cloned() else {
            return quiet(say::session::no_session_open(), cx).into_any_element();
        };
        let project = view.state().project_of(&session).cloned();
        self.stand_while_rows_open(window, cx);
        self.stand_while_it_settles();
        self.shows_who_asks(window, cx);
        self.texts.turn();
        self.step_into_feed(window, cx);
        self.sync_placeholder(name_of(&session), window, cx);
        let since = self.working_since(&session, cx);
        let block = self.cockpit.read(cx).send_block(cx);
        self.forget_goal_if_gone(&session, block != Some(SendBlock::NotRunning));
        let folded = block == Some(SendBlock::CardOpen);
        self.leans_in &= folded;
        let is_tall = window.viewport_size().height >= answer::TALL_WINDOW;
        let reads_on = self.has_more_below(cx);
        let has_a_line = !folded || is_tall || reads_on;
        let foot = self.foot_under(&session, folded, window, cx);
        self.stand_on(foot);
        self.note_the_turn(session.agent_status);
        self.hide_what_is_told_below(cx);
        self.begin_frame();
        let sheet = self.sheet();
        let lies = self.lies(cx);
        let asked = self.looks_for_what_is_asked(lies, cx);
        let is_aside = lies == Lies::InAnIsland;
        let head = (!is_aside).then(|| self.head(&session, project.as_deref(), window, cx));
        let is_lined = self.has_a_line(session.id, cx);
        let first = self.first_message(session.id, window, cx);
        let is_blank = first.is_none() && self.list.item_count() == 0;
        let has_words = !is_blank && self.may_have_a_line(&session, cx);
        let tasks = (self.tasks_open(), self.tasks_since);
        let tasks = (!is_lined).then(|| (tasks.0, Edge::shown(tasks.0, tasks.1, window, cx)));
        let field = (!is_aside).then(|| self.field_beside(window, cx));
        let queued = queue::queued_rows(self, session.id, cx).map(|queue| sheet.row(None, queue));
        let status = has_a_line.then(|| self.status(&session, since, window, cx));
        let chosen =
            after_the_choice(&self.cockpit, session.id, cx).map(|strip| sheet.row(None, strip));
        let has_lines = queued.is_some() || status.is_some() || chosen.is_some();
        let is_bare = !is_aside && !has_lines;
        let lines = has_lines.then(|| {
            let lines = v_flex()
                .w_full()
                .gap(space::S1)
                .children(queued)
                .children(status)
                .children(chosen);
            div()
                .id(ids::CHAT_FOOT)
                .w_full()
                .flex_shrink_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(lines)
                .test_support()
        });
        let foot = v_flex()
            .relative()
            .w_full()
            .flex_shrink_1()
            .min_h_0()
            .gap(space::S1)
            .when(!is_bare, |foot| {
                foot.pb(space::S2).bg(cx.theme().background).at_the_foot()
            })
            .child(self.measured_foot())
            .children(lines);
        let (foot, island) = match lies {
            Lies::OnTheWindow => {
                let island = self.island_of_the_field(&session, asked.as_ref(), sheet, window, cx);
                (foot, Some(island))
            }
            Lies::InAnIsland => {
                let (field, _) = composer::composer(self, &session, Stands::Aside, window, cx);
                let side_sheet = self.side_sheet(&session, (sheet, Pixels::ZERO), window, cx);
                let foot = foot.child(sheet.row(None, field)).children(side_sheet);
                (foot, None)
            }
        };
        let chat = v_flex()
            .relative()
            .children(field.flatten())
            .children(head.map(IntoElement::into_any_element))
            .children(self.find_bar(cx))
            .children(self.calls_bar(cx))
            .children(has_words.then(|| div().flex_none().w_full().h(line::UNDER)))
            .children(self.strip_of_the_triage(sheet, window, cx))
            .children(self.keys_of_the_line(cx))
            .children(tasks.and_then(|tasks| tasks::checklist(&session, tasks, sheet, cx)))
            .children(goal_card::card(self, &session, block.is_none(), sheet, cx))
            .child(match (self.calls_list(sheet, window, cx), first) {
                (Some(calls), _) => calls,
                (None, Some(first)) => first,
                (None, None) if is_blank => blank::blank(self, &session, window, cx),
                (None, None) => self.timeline(&session, window, cx),
            })
            .child(foot);
        v_flex()
            .key_context(find::context(self.is_finding()))
            .relative()
            .size_full()
            .child(sheet::measured(
                self.room.clone(),
                |at| at.size.width,
                cx.entity(),
            ))
            .child(self.on_its_sheet(lies, chat, cx))
            .children(island)
            .into_any_element()
    }
}
