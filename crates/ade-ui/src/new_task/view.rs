use ade_core::{Effort, ModelChoice, PermissionMode};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::{AfterRule, Check, NewTaskForm, Place, Purpose, Start};
use crate::choice::{Hang, Options, choice};
use crate::closed::Part;
use crate::folio::{blank, labelled, lines, measure, parted};
use crate::ids;
use crate::new_session::{Listed, in_one_word};
use crate::page::hint;
use crate::tokens::{press, space, width};
use crate::words::Words as _;

const STARTS: [Start; 5] = [
    Start::WhenFree,
    Start::After(AfterRule::Good),
    Start::After(AfterRule::Any),
    Start::At,
    Start::Repeats,
];

impl Start {
    fn word(self) -> &'static str {
        match self {
            Self::WhenFree => say::queue::when_free(),
            Self::After(AfterRule::Good) => say::queue::after_above_good(),
            Self::After(AfterRule::Any) => say::queue::after_above_any(),
            Self::At => say::queue::at_a_time(),
            Self::Repeats => say::queue::on_a_schedule(),
        }
    }
}

impl Place {
    fn word(self) -> &'static str {
        match self {
            Self::NewCopy => say::new_session::new_worktree(),
            Self::SameCopy => say::queue::copy_of_the_task_above(),
            Self::Folder => say::new_session::project_folder(),
        }
    }
}

impl Check {
    fn word(self) -> &'static str {
        match self {
            Self::Project => say::queue::checks_of_the_project(),
            Self::Own => say::queue::own_command(),
            Self::Nothing => say::queue::no_check(),
        }
    }
}

impl NewTaskForm {
    pub(super) fn sets<T: 'static>(
        &self,
        set: fn(&mut Self, T),
        cx: &Context<Self>,
    ) -> impl Fn(T, &mut App) + 'static {
        let form = cx.weak_entity();
        move |wanted, cx| {
            form.update(cx, |form, cx| {
                set(form, wanted);
                form.problem = None;
                cx.notify();
            })
            .ok();
        }
    }

    fn project_field(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let view = self.cockpit.read(cx);
        let chosen = self.project.and_then(|id| view.state().project(id));
        let button = Button::new(ids::NEW_TASK_PROJECT)
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD);
        let button = match chosen {
            Some(project) => button
                .accessibility_label(project.name.clone())
                .child(Listed::of(project).name(cx)),
            None => button.label(say::new_session::choose_a_folder()),
        };
        let (cockpit, form, current) = (self.cockpit.clone(), cx.weak_entity(), self.project);
        button.opens(cx).dropdown_menu(move |menu, _, cx| {
            let projects = cockpit.read(cx).state().projects().iter();
            let menu = menu.min_w(width::LANE).max_w(width::LANE);
            projects.fold(menu, |menu, project| {
                let (form, id) = (form.clone(), project.id);
                let item = Listed::of(project).item();
                menu.item(
                    item.checked(current == Some(id))
                        .on_click(move |_, window, cx| {
                            form.update(cx, |form, cx| {
                                form.takes_the_project(id, window, cx);
                            })
                            .ok();
                        }),
                )
            })
        })
    }

    fn start_row(&self, cx: &Context<Self>) -> Div {
        if matches!(self.purpose, Purpose::Reschedule(_)) {
            return self.schedule_row(None::<Div>, cx);
        }
        let has_above = self.task_above(cx).is_some();
        let may_repeat =
            self.purpose == Purpose::Add && self.list.is_none() && Part::Schedule.is_open();
        let is_offered = |start: &Start| match start {
            Start::After(_) => has_above,
            Start::Repeats => may_repeat,
            Start::WhenFree | Start::At => true,
        };
        let starts: Vec<Start> = STARTS.into_iter().filter(is_offered).collect();
        let field = choice(
            ids::NEW_TASK_START,
            Hang::Start,
            Options::named(self.start, &starts, |start| start.word().to_owned()),
            self.sets(|form, start| form.start = start, cx),
            cx,
        );
        if self.is_on_a_schedule() {
            return self.schedule_row(Some(field), cx);
        }
        let clock = (self.start == Start::At).then(|| {
            let clock = blank(ids::NEW_TASK_CLOCK, &self.clock).named(say::queue::at_a_time());
            div().flex_none().w(measure::LABEL).child(clock)
        });
        let tonight = (self.start == Start::WhenFree).then(|| {
            Button::new(ids::NEW_TASK_TONIGHT)
                .label(say::queue::overnight_at_two())
                .tooltip(say::queue::starts_while_you_sleep())
                .word(cx.theme().muted_foreground, cx)
                .on_click(cx.listener(|form, _, _, cx| {
                    form.start = Start::At;
                    form.problem = None;
                    cx.notify();
                }))
        });
        let row = h_flex().w_full().gap(space::S3).child(field);
        self.started(row.children(clock).children(tonight), cx)
    }

    pub(super) fn started(&self, row: Div, cx: &Context<Self>) -> Div {
        let needs = self.has_an_hour().then(|| {
            let is_wrong = self.has_a_wrong_hour(cx);
            let bright = is_wrong.then_some(cx.theme().foreground);
            let told = SharedString::from(match is_wrong {
                true => say::queue::refused_time(),
                false => self.what_the_mac_needs(cx),
            });
            hint(told.clone(), cx)
                .id(ids::NEW_TASK_NEEDS)
                .role(Role::Status)
                .aria_label(told)
                .when_some(bright, |line, bright| line.text_color(bright))
                .test_support()
        });
        let rows = v_flex().w_full().child(row).children(needs);
        labelled(say::queue::to_start(), rows, cx)
    }

    fn place_row(&self, cx: &Context<Self>) -> Div {
        let may_share = self.may_share_a_copy(cx);
        let places: Vec<Place> = [Place::NewCopy, Place::SameCopy, Place::Folder]
            .into_iter()
            .filter(|place| may_share || *place != Place::SameCopy)
            .collect();
        let place = match self.place {
            Place::SameCopy if !may_share => Place::NewCopy,
            place => place,
        };
        let field = choice(
            ids::NEW_TASK_PLACE,
            Hang::Start,
            Options::named(place, &places, |place| place.word().to_owned()),
            self.sets(|form, place| form.place = place, cx),
            cx,
        );
        labelled(
            say::queue::where_it_works(),
            h_flex().w_full().child(field),
            cx,
        )
    }

    fn check_row(&self, cx: &Context<Self>) -> Div {
        let field = choice(
            ids::NEW_TASK_CHECK,
            Hang::Start,
            Options::known(
                self.check,
                &[Check::Project, Check::Own, Check::Nothing],
                Check::word,
            ),
            self.sets(|form, check| form.check = check, cx),
            cx,
        );
        let own = (self.check == Check::Own).then(|| {
            let own = blank(ids::NEW_TASK_COMMAND, &self.own_check);
            let own = own.named(say::queue::own_command()).code();
            div().flex_1().min_w_0().child(own)
        });
        let row = h_flex().w_full().gap(space::S3).child(field);
        let rows = v_flex().w_full().child(row.children(own));
        let rows = rows.children(self.without_checks(cx));
        labelled(say::queue::to_check(), rows, cx)
    }

    fn agent_row(&self, cx: &Context<Self>) -> Div {
        if !self.every_choice {
            let all = Button::new(ids::NEW_TASK_CHOICES)
                .label(in_one_word(&self.choices))
                .word(cx.theme().foreground, cx)
                .ml(-press::PAD)
                .tooltip(say::new_session::agent_and_its_choices())
                .opens(cx)
                .on_click(cx.listener(|form, _, _, cx| {
                    form.every_choice = true;
                    cx.notify();
                }));
            let row = h_flex().w_full().child(all);
            return labelled(say::queue::which_agent(), row, cx);
        }
        let model = choice(
            ids::NEW_TASK_MODEL,
            Hang::Start,
            Options::known(self.choices.model, &ModelChoice::ALL, ModelChoice::label),
            self.sets(|form, model| form.choices.model = model, cx),
            cx,
        );
        let effort = choice(
            ids::NEW_TASK_EFFORT,
            Hang::Start,
            Options::known(self.choices.effort, &Effort::ALL, Effort::label),
            self.sets(|form, effort| form.choices.effort = effort, cx),
            cx,
        );
        let mode = choice(
            ids::NEW_TASK_MODE,
            Hang::Start,
            Options::known(
                self.choices.mode,
                &PermissionMode::ALL,
                PermissionMode::label,
            ),
            self.sets(|form, mode| form.choices.mode = mode, cx),
            cx,
        );
        let row = h_flex().w_full().gap(space::S3);
        let row = row.child(model).child(effort).child(mode);
        labelled(say::queue::which_agent(), row, cx)
    }

    pub(super) fn answers(&self, cx: &Context<Self>) -> Div {
        let label = match self.purpose {
            Purpose::Edit(_) | Purpose::Reschedule(_) => say::queue::save(),
            _ if self.is_on_a_schedule() => say::queue::put_on_a_schedule(),
            Purpose::Add | Purpose::Again(..) => say::queue::add_to_the_queue(),
        };
        let label = self.label_for_the_list().unwrap_or_else(|| label.into());
        let is_unready = self.written(cx).is_empty() || self.has_a_wrong_hour(cx);
        let is_off = self.is_sending || is_unready || self.takes_nothing_of_the_list();
        let add = Button::new(ids::NEW_TASK_ADD)
            .label(label)
            .commit(is_off, cx)
            .track_focus(&self.add_focus)
            .on_click(cx.listener(|form, _, window, cx| form.send(window, cx)));
        let close = Button::new(ids::NEW_TASK_CLOSE)
            .label(say::new_session::cancel())
            .word(cx.theme().foreground, cx)
            .on_click(cx.listener(|_, _, window, cx| {
                use gpui_kit::component::WindowExt as _;
                window.close_dialog(cx);
            }));
        div()
            .w_full()
            .pt(space::S1)
            .child(parted(add, Some(close.into_any_element())))
    }
}

impl Render for NewTaskForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let what = say::new_session::what_should_claude_do();
        let text = match &self.list {
            Some(list) => self.rows_of(list, cx).into_any_element(),
            None => self
                .with_the_saved(lines(ids::NEW_TASK_TEXT, &self.text, what), cx)
                .into_any_element(),
        };
        let project = h_flex().w_full().child(self.project_field(cx));
        v_flex()
            .id(ids::NEW_TASK_FORM)
            .role(Role::Group)
            .aria_label(say::queue::new_task())
            .w_full()
            .gap(space::S1)
            .child(labelled(say::new_session::task(), text, cx).pb(space::S2))
            .children(self.issue_row(cx))
            .child(labelled(say::new_session::project(), project, cx))
            .child(self.start_row(cx))
            .children((!self.is_on_a_schedule()).then(|| self.place_row(cx)))
            .child(self.check_row(cx))
            .child(self.agent_row(cx))
            .children(self.told(cx))
            .test_support()
    }
}
