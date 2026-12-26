use ade_core::{AgentKind, Project};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::place::usual_place;
use super::{NewSessionForm, Place};
use crate::closed::Part;
use crate::cockpit::Choices;
use crate::fault::Notice;
use crate::folio::{blank, labelled, lines, parted};
use crate::ids;
use crate::page::hint;
use crate::readiness::mend;
use crate::status::agent_name;
use crate::tokens::{press, share, size, space, width};
use crate::widgets::{Idle as _, mono};
use crate::words::Words as _;

const NEIGHBOUR: usize = 32;

pub(crate) fn in_one_word(choices: &Choices) -> String {
    [
        agent_name(choices.agent),
        choices.model.label(),
        choices.effort.label(),
        choices.mode.label(),
    ]
    .join(" · ")
}

impl NewSessionForm {
    fn chosen(&self, cx: &App) -> Option<Project> {
        let view = self.cockpit.read(cx);
        self.project
            .and_then(|id| view.state().project(id))
            .map(|project| Project::clone(project))
    }

    fn remark(&self, cx: &App) -> Option<String> {
        let name = self.chosen_name();
        if self.choices.agent == AgentKind::Acp {
            let told = say::new_session::this_agent_may_not_ask();
            let warns = self.may_not_ask().then(|| told.to_owned());
            return warns.or_else(|| {
                self.is_untried()
                    .then(|| say::new_session::not_tried(&name))
            });
        }
        let other = self.choices.agent != AgentKind::Claude;
        if other && self.agent_missing(cx) {
            return Some(say::new_session::not_on_this_mac(&name));
        }
        self.leaves_the_task(cx)
            .then(|| say::new_session::starts_without_the_task(&name))
    }

    fn summary(&self) -> String {
        match self.choices.agent {
            AgentKind::Claude => in_one_word(&self.choices),
            AgentKind::Codex | AgentKind::Shell | AgentKind::Acp => self.chosen_name(),
        }
    }

    fn folded_choices(&self, cx: &Context<Self>) -> Div {
        let button = Button::new(ids::NEW_SESSION_CHOICES)
            .label(self.summary())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .tooltip(say::new_session::agent_and_its_choices())
            .opens(cx)
            .on_click(cx.listener(|form, _, _, cx| form.show_every_choice(true, cx)));
        labelled(
            say::new_session::agent(),
            h_flex().w_full().child(button),
            cx,
        )
    }

    fn choice_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        if !self.every_choice {
            let remark = self
                .remark(cx)
                .map(|remark| labelled("", hint(remark, cx), cx));
            return [self.folded_choices(cx)]
                .into_iter()
                .chain(remark)
                .collect();
        }
        let fewer = Button::new(ids::NEW_SESSION_FEWER)
            .label(say::new_session::fewer_choices())
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|form, _, _, cx| form.show_every_choice(false, cx)));
        [self.agent_row(cx)]
            .into_iter()
            .chain(self.own_rows(cx))
            .chain(self.claude_rows(cx))
            .chain([labelled("", h_flex().child(fewer), cx)])
            .collect()
    }

    fn in_the_way_row(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let told = self.in_the_way(cx)?;
        let explained = mend::explained(&told, cx);
        let command = mend::command(&told, self.cockpit.read(cx).readiness(), cx)
            .map(|command| command.pt(space::S2));
        let act = mend::act(ids::NEW_SESSION_MEND, &told, &self.cockpit, cx)
            .map(|act| act.commit(false, cx).track_focus(&self.mend_focus));
        let ink = cx.theme().muted_foreground;
        let other = mend::other_way(ids::NEW_SESSION_CONSOLE, &told, &self.cockpit, cx)
            .map(|other| other.word(ink, cx));
        let acts = act.map(|act| {
            h_flex()
                .pt(space::S3)
                .gap(space::S2)
                .child(act)
                .children(other)
        });
        Some(
            v_flex()
                .id(ids::NEW_SESSION_IN_THE_WAY)
                .w_full()
                .pt(space::S2)
                .child(labelled("", explained.children(acts).children(command), cx))
                .test_support()
                .into_any_element(),
        )
    }

    fn base(&self, cx: &App) -> String {
        self.worktrees(cx)
            .and_then(|known| known.base.clone())
            .unwrap_or_else(|| say::new_session::the_current_branch().to_owned())
    }

    fn worktree_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        let name = blank(ids::NEW_SESSION_BRANCH, &self.branch)
            .named(say::new_session::branch())
            .code();
        let from = self.from.map(|from| from.short());
        let from = from.unwrap_or_else(|| self.base(cx).to_string());
        let base = hint(say::new_session::from(from), cx);
        let branch = h_flex()
            .w_full()
            .gap(space::S3)
            .child(div().flex_1().min_w_0().child(name))
            .child(base.flex_none().max_w(width::NAME).truncate());
        let branch = labelled(say::new_session::branch(), branch, cx);
        let setup = self.setup_command(cx).map(|command| {
            let tick = Checkbox::new(ids::NEW_SESSION_SETUP)
                .small()
                .flex_none()
                .accessibility_label(say::new_session::run_the_setup_first())
                .checked(self.setup)
                .on_click(cx.listener(|form, checked: &bool, _, cx| {
                    form.set_setup(*checked, cx);
                }));
            let command = mono(SharedString::from(command), cx)
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(cx.theme().muted_foreground);
            let line = h_flex()
                .w_full()
                .h(size::ROW_SM)
                .gap(space::S3)
                .child(tick)
                .child(command);
            labelled(say::new_session::setup(), line, cx)
        });
        [branch].into_iter().chain(setup).collect()
    }

    fn neighbour(&self, cx: &App) -> Option<String> {
        let other = self.cockpit.read(cx).agent_in(self.project?)?;
        let title: String = other.title.chars().take(NEIGHBOUR).collect();
        Some(say::new_session::works_here_too(title))
    }

    fn place_rows(&self, place: Place, cx: &Context<Self>) -> Vec<Div> {
        if !self.offers_worktree(cx) {
            return Vec::new();
        }
        let copy = match place {
            Place::Worktree => {
                let is_new = usual_place(self.project, cx) != Place::Worktree;
                is_new.then(|| hint(say::new_session::a_separate_copy(), cx))
            }
            Place::Folder => self.neighbour(cx).map(|told| hint(told, cx)),
        };
        let tabs = v_flex()
            .w_full()
            .child(h_flex().w_full().child(self.place_field(place, cx)))
            .children(copy);
        let below = (place == Place::Worktree).then(|| self.worktree_rows(cx));
        [labelled(say::new_session::runs_in(), tabs, cx)]
            .into_iter()
            .chain(below.into_iter().flatten())
            .collect()
    }

    fn rows_of_the_choice(&self, place: Place, window: &Window, cx: &Context<Self>) -> Vec<Div> {
        if let Some(several) = self.tries(cx) {
            let rows = self.rows_of_several(several, window, cx).into_iter();
            return rows.chain(self.costs_of_several(several, cx)).collect();
        }
        let rows = self.place_rows(place, cx).into_iter();
        let rows = rows.chain(self.choice_rows(cx));
        rows.chain(self.offer_of_several(cx)).collect()
    }

    fn agent_row(&self, cx: &Context<Self>) -> Div {
        let agents = match Part::Acp.is_open() {
            true => self.agents_menu(cx).into_any_element(),
            false => self.agent_field(cx).into_any_element(),
        };
        let tabs = h_flex()
            .w_full()
            .gap(space::S3)
            .child(agents)
            .children(self.forgets_the_agent(cx));
        let remark = self.remark(cx).map(|remark| {
            let remark = SharedString::from(remark);
            hint(remark.clone(), cx)
                .id(ids::NEW_SESSION_REMARK)
                .aria_label(remark)
                .test_support()
        });
        labelled(
            say::new_session::agent(),
            v_flex().w_full().child(tabs).children(remark),
            cx,
        )
    }

    fn claude_rows(&self, cx: &Context<Self>) -> Vec<Div> {
        if self.choices.agent != AgentKind::Claude {
            return Vec::new();
        }
        vec![
            labelled(
                say::settings::model(),
                h_flex().child(self.model_field(cx)),
                cx,
            ),
            labelled(
                say::settings::effort(),
                h_flex().child(self.effort_field(cx)),
                cx,
            ),
            labelled(
                say::settings::permissions(),
                h_flex().child(self.mode_field(cx)),
                cx,
            ),
            labelled(
                say::settings::orchestrator(),
                self.orchestrator_field(cx),
                cx,
            ),
        ]
    }

    pub(super) fn cancel_button(&self, cx: &Context<Self>) -> Button {
        Button::new(ids::NEW_SESSION_CANCEL)
            .label(say::new_session::cancel())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .track_focus(&self.cancel_focus)
            .idle(cx, self.is_waiting())
            .on_click(cx.listener(|form, _, window, cx| form.cancel(window, cx)))
    }

    pub(super) fn answers(&self, cx: &Context<Self>) -> Div {
        if let Some(several) = self.tries(cx) {
            return self.answers_of_several(several, cx);
        }
        let misses = self.misses_a_step(cx);
        let failed = self.fault(cx).is_some_and(|fault| fault.main.is_some());
        let mends = misses || failed;
        let label = match self.is_waiting() {
            true => say::new_session::preparing(),
            false if misses && self.can_start(cx) => say::new_session::start_anyway(),
            false if failed && self.can_start(cx) => say::new_session::try_again(),
            false => say::new_session::start(),
        };
        let start = Button::new(ids::NEW_SESSION_START)
            .label(label)
            .map(|start| match mends && self.can_start(cx) {
                true => start.offered(cx.theme().foreground, cx),
                false => start.commit(!self.can_start(cx), cx),
            })
            .track_focus(&self.start_focus)
            .on_click(cx.listener(|form, _, window, cx| form.start(window, cx)));
        let cancel = self.cancel_button(cx);
        let answers = match self.picks.is_some() {
            true => h_flex().w_full().justify_end().child(cancel),
            false => parted(start, Some(cancel.into_any_element())),
        };
        div().w_full().pt(space::S1).child(answers)
    }

    fn task_row(&self, cx: &App) -> Option<Div> {
        self.takes_a_task().then(|| {
            let name = match self.choices.agent {
                AgentKind::Acp => say::new_session::what_should_the_agent_do(),
                _ => say::new_session::what_should_claude_do(),
            };
            let field = lines(ids::NEW_SESSION_TASK, &self.task, name);
            labelled(say::new_session::task(), field, cx).pb(space::S2)
        })
    }

    fn fault_row(&self, cx: &App) -> Option<Div> {
        let notice = Notice::new(ids::NEW_SESSION_FAULT, self.fault(cx)?, &self.cockpit)
            .focused_by(&self.mend_focus);
        Some(labelled("", div().w_full().pt(space::S2).child(notice), cx))
    }
}

impl Render for NewSessionForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(picks) = self.issues_to_pick(window, cx) {
            return picks;
        }
        let chosen = self.chosen(cx);
        let place = self.place(cx);
        let in_the_way = match self.fault_row(cx) {
            Some(row) => Some(row.into_any_element()),
            None => self.guest_row(cx).or_else(|| self.in_the_way_row(cx)),
        };
        let project = h_flex()
            .w_full()
            .child(self.project_field(chosen.as_ref(), cx));
        v_flex()
            .id(ids::NEW_SESSION_FORM)
            .role(Role::Group)
            .aria_label(say::commands::new_session())
            .w_full()
            .gap(space::S1)
            .children(self.task_row(cx))
            .children(self.issue_row(cx))
            .children(self.offer_of_issues(cx))
            .children(self.link_row(cx))
            .child(labelled(say::new_session::project(), project, cx))
            .children(self.rows_of_the_choice(place, window, cx))
            .children(in_the_way)
            .when(self.is_waiting(), |rows| {
                rows.relative()
                    .opacity(share::RESTS)
                    .child(div().absolute().inset_0().occlude())
            })
            .test_support()
            .into_any_element()
    }
}
