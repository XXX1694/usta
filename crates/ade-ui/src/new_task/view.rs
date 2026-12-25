use ade_core::{Effort, ModelChoice, PermissionMode};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::{AfterRule, Check, NewTaskForm, Place, Purpose, Start};
use crate::choice::{Hang, Options, choice};
use crate::folio::{blank, labelled, lines, measure, parted};
use crate::page::hint;
use crate::tokens::{Type, press, size, space, width};
use crate::words::Words as _;
use crate::{ids, queue};

const SHOWN: usize = 3;
const STARTS: [Start; 4] = [
    Start::WhenFree,
    Start::After(AfterRule::Good),
    Start::After(AfterRule::Any),
    Start::At,
];

impl Start {
    fn word(self) -> &'static str {
        match self {
            Self::WhenFree => say::queue::when_free(),
            Self::After(AfterRule::Good) => say::queue::after_above_good(),
            Self::After(AfterRule::Any) => say::queue::after_above_any(),
            Self::At => say::queue::at_a_time(),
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
    fn sets<T: 'static>(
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
        let name = chosen.map_or(say::new_session::choose_a_folder().into(), |project| {
            SharedString::from(project.name.clone())
        });
        let (cockpit, form, current) = (self.cockpit.clone(), cx.weak_entity(), self.project);
        Button::new(ids::NEW_TASK_PROJECT)
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .label(name)
            .opens(cx)
            .dropdown_menu(move |menu, _, cx| {
                let projects = cockpit.read(cx).state().projects().iter();
                let menu = menu.min_w(width::LANE).max_w(width::LANE);
                projects.fold(menu, |menu, project| {
                    let (form, id) = (form.clone(), project.id);
                    let item = PopupMenuItem::new(project.name.clone());
                    menu.item(item.checked(current == Some(id)).on_click(move |_, _, cx| {
                        form.update(cx, |form, cx| {
                            form.project = Some(id);
                            cx.notify();
                        })
                        .ok();
                    }))
                })
            })
    }

    fn start_row(&self, cx: &Context<Self>) -> Div {
        let has_above = self.task_above(cx).is_some();
        let starts: Vec<Start> = STARTS
            .into_iter()
            .filter(|start| has_above || !matches!(start, Start::After(_)))
            .collect();
        let field = choice(
            ids::NEW_TASK_START,
            Hang::Start,
            Options::named(self.start, &starts, |start| start.word().to_owned()),
            self.sets(|form, start| form.start = start, cx),
            cx,
        );
        let clock = (self.start == Start::At).then(|| {
            let clock = blank(ids::NEW_TASK_CLOCK, &self.clock).named(say::queue::at_a_time());
            div().flex_none().w(measure::LABEL).child(clock)
        });
        let row = h_flex().w_full().gap(space::S3).child(field);
        labelled(say::queue::to_start(), row.children(clock), cx)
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
        labelled(say::queue::to_check(), row.children(own), cx)
    }

    fn agent_row(&self, cx: &Context<Self>) -> Div {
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

    fn told(&self, cx: &App) -> Div {
        let told = self
            .warning(cx)
            .unwrap_or_else(|| say::queue::lid_and_power().into());
        let line = div().id(ids::NEW_TASK_TOLD).role(Role::Status);
        let line = line.aria_label(told.clone()).child(hint(told, cx));
        labelled("", line.test_support(), cx).pt(space::S2)
    }

    pub(super) fn answers(&self, cx: &Context<Self>) -> Div {
        let label = match self.purpose {
            Purpose::Edit(_) => say::queue::save(),
            Purpose::Add | Purpose::Again(..) => say::queue::add_to_the_queue(),
        };
        let is_off = self.is_sending || self.written(cx).is_empty();
        let add = Button::new(ids::NEW_TASK_ADD)
            .label(label)
            .commit(is_off, cx)
            .on_click(cx.listener(|form, _, window, cx| form.send(window, cx)));
        let close = Button::new(ids::NEW_TASK_CLOSE)
            .label(say::queue::close())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(cx.listener(|_, _, window, cx| {
                use gpui_kit::component::WindowExt as _;
                window.close_dialog(cx);
            }));
        div()
            .w_full()
            .pl(measure::LABEL + measure::LABEL_GAP)
            .pt(space::S1)
            .child(parted(add, Some(close.into_any_element())))
    }

    fn added_rows(&self, cx: &Context<Self>) -> Option<Div> {
        if self.purpose != Purpose::Add {
            return None;
        }
        let added = self.added(cx);
        let last = added.last()?.id;
        let theme = cx.theme();
        let undo = Button::new(ids::NEW_TASK_UNDO)
            .label(say::queue::undo())
            .word(theme.foreground, cx)
            .mr(-press::PAD)
            .on_click(cx.listener(move |form, _, _, cx| form.takes_back(last, cx)));
        let mut undo = Some(undo);
        let rows = added.iter().rev().take(SHOWN).map(|task| {
            let name = SharedString::from(queue::name(task));
            h_flex()
                .id(ids::new_task_added(task.id))
                .w_full()
                .h(size::ROW_SM)
                .gap(space::S3)
                .type_body()
                .child(div().flex_1().min_w_0().truncate().child(name))
                .children(undo.take())
                .test_support()
        });
        let rows: Vec<_> = rows.collect();
        let more = added.len().saturating_sub(SHOWN);
        let more = (more > 0).then(|| hint(say::queue::and_more(more), cx));
        let list = v_flex().w_full().children(rows).children(more);
        Some(labelled(say::queue::in_the_queue_now(), list, cx).pt(space::S2))
    }
}

impl Render for NewTaskForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let what = say::new_session::what_should_claude_do();
        let text = lines(ids::NEW_TASK_TEXT, &self.text, what);
        let project = h_flex().w_full().child(self.project_field(cx));
        v_flex()
            .id(ids::NEW_TASK_FORM)
            .role(Role::Group)
            .aria_label(say::queue::new_task())
            .w_full()
            .gap(space::S1)
            .child(labelled(say::new_session::task(), text, cx).pb(space::S2))
            .child(labelled(say::new_session::project(), project, cx))
            .child(self.start_row(cx))
            .child(self.place_row(cx))
            .child(self.check_row(cx))
            .child(self.agent_row(cx))
            .child(self.told(cx))
            .children(self.added_rows(cx))
            .test_support()
    }
}
