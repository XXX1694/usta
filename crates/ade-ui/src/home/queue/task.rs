use std::sync::Arc;

use ade_core::{QueueDo, QueueReason, QueueStep, QueueTaskId, QueuedTask};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, AnyView, App, Div, Entity, MouseButton, Pixels, SharedString,
    TestSupportExt, Window, div,
};

use super::super::keys::{Acts, Keys, Spot};
use super::super::leaf::Leaf;
use super::super::line::{line_frame, sign};
use crate::cockpit::Cockpit;
use crate::figures::figures;
use crate::tokens::{Type, home, press, size, space, width};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;
use crate::{fill, ids, new_task, queue};

#[derive(Clone)]
pub(in crate::home) struct Line {
    pub(in crate::home) id: QueueTaskId,
    task: Arc<QueuedTask>,
    name: SharedString,
    why: SharedString,
    whole: SharedString,
    project: SharedString,
    at: usize,
    all: usize,
    leaf: Leaf,
    is_leaving: bool,
}

fn with_the_phone(why: String, task: &QueuedTask) -> String {
    match super::phone::word(task) {
        Some(word) if why.is_empty() => word.to_owned(),
        Some(word) => format!("{why} · {word}"),
        None => why,
    }
}

fn in_full(task: &QueuedTask, cockpit: &Cockpit) -> String {
    with_the_phone(queue::whole_reason(task, cockpit.state()), task)
}

impl Line {
    pub(super) fn of(
        task: &Arc<QueuedTask>,
        (at, all): (usize, usize),
        leaf: Leaf,
        cockpit: &Cockpit,
    ) -> Self {
        let state = cockpit.state();
        let project = state.project(task.project_id);
        Self {
            id: task.id,
            task: Arc::clone(task),
            name: queue::name(task).into(),
            why: with_the_phone(queue::reason(task, state), task).into(),
            whole: in_full(task, cockpit).into(),
            project: project.map(|it| it.name.clone()).unwrap_or_default().into(),
            at,
            all,
            leaf,
            is_leaving: cockpit.is_leaving_the_queue(task.id),
        }
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        match self.leaf {
            Leaf::Annotated => size::ROW_XL.px(),
            Leaf::Plain => home::LINE_TWO.px(),
        }
    }

    fn spoken(&self) -> SharedString {
        let (name, why, project) = (&*self.name, &*self.whole, &*self.project);
        say::queue::number_spoken(self.at, self.all, name, why, project).into()
    }

    pub(in crate::home) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let spot = Spot::Task(self.id);
        let acts = keys.acts(spot, window, cx);
        let (id, opens) = (self.id, cockpit.clone());
        let press = move |window: &mut Window, cx: &mut App| match opens
            .read(cx)
            .is_leaving_the_queue(id)
        {
            true => opens.update(cx, |cockpit, cx| cockpit.keeps_in_the_queue(id, cx)),
            false => new_task::edit(&opens, id, window, cx),
        };
        let row = h_flex().id(ids::queue_task(id)).size_full();
        let row = keys
            .walkable(row, spot, self.spoken(), press, cx)
            .gap(space::S4)
            .child(
                h_flex()
                    .id(ids::queue_words(self.id))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(space::S4)
                    .child(sign(self.number(cx)))
                    .child(self.words(cx))
                    .tooltip(self.told(cockpit))
                    .test_support(),
            )
            .children(self.starts_now(cockpit, cx))
            .child(self.last_place(cockpit, acts, cx))
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let (leaving, moves) = (cockpit.clone(), cockpit.clone());
        let frame = ids::queue_task_line(id);
        line_frame(frame, self.height(), keys, spot, window, cx)
            .on_key_down(move |event, _, cx| {
                let pressed = &event.keystroke;
                let by = match (pressed.modifiers.alt, pressed.key.as_str()) {
                    (true, "up") => -1,
                    (true, "down") => 1,
                    (false, "backspace") if !pressed.modifiers.modified() => 0,
                    _ => return,
                };
                cx.stop_propagation();
                match by {
                    0 => leaving.update(cx, |it, cx| it.takes_out_of_the_queue(id, cx)),
                    by => moves.update(cx, |it, cx| it.moves_in_the_queue(id, by, cx)),
                }
            })
            .child(row)
            .into_any_element()
    }

    fn told(
        &self,
        cockpit: &Entity<Cockpit>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let (id, named, cockpit) = (self.id, self.name.clone(), cockpit.clone());
        move |window, cx| {
            let (named, cockpit) = (named.clone(), cockpit.clone());
            let told_now = move |_: &mut Window, cx: &mut App| {
                let view = cockpit.read(cx);
                let task = view.state().queue().task(id);
                let name = task.map(|task| SharedString::from(queue::name(task)));
                let name = name.unwrap_or_else(|| named.clone());
                let why = match view.is_leaving_the_queue(id) {
                    true => Some(say::queue::removed().to_owned()),
                    false => task.map(|task| in_full(task, view)),
                };
                let why = why.filter(|why| !why.is_empty()).map(SharedString::from);
                v_flex()
                    .id(ids::QUEUE_TASK_TOLD)
                    .max_w(width::POPOVER)
                    .py(space::S1)
                    .type_meta()
                    .child(div().font_medium().child(name))
                    .children(why.map(|why| div().child(why.clone()).test_text(why)))
            };
            Tooltip::element(told_now).build(window, cx)
        }
    }

    fn number(&self, cx: &App) -> Div {
        div()
            .w_full()
            .pr(space::S2)
            .text_right()
            .type_meta()
            .tabular()
            .text_color(fill::idle(cx))
            .child(figures(ids::queue_number(self.id), self.at.to_string()))
    }

    fn words(&self, cx: &App) -> Div {
        let theme = cx.theme();
        let (ink, why) = match self.is_leaving {
            true => (theme.muted_foreground, say::queue::removed().into()),
            false => (theme.foreground, self.why.clone()),
        };
        let name = div()
            .min_w_0()
            .truncate()
            .type_body()
            .font_medium()
            .text_color(ink)
            .child(self.name.clone())
            .test_text(self.name.clone());
        let quiet = |text: SharedString| {
            div()
                .truncate()
                .type_meta()
                .tabular()
                .text_color(theme.muted_foreground)
                .child(text.clone())
                .test_text(text)
        };
        match self.leaf {
            Leaf::Annotated => h_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S4)
                .child(name.flex_1())
                .child(quiet(why).flex_none().w(home::WHY)),
            Leaf::Plain => v_flex().flex_1().min_w_0().child(name).child(
                h_flex()
                    .min_w_0()
                    .gap(space::S2)
                    .child(quiet(why))
                    .child(quiet(self.project.clone()).flex_none()),
            ),
        }
    }

    fn starts_now(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Option<Button> {
        let (id, starts) = (self.id, cockpit.clone());
        let is_late = self.task.reason == Some(QueueReason::Late) && !self.is_leaving;
        is_late.then(|| {
            Button::new(ids::queue_start(id))
                .label(say::queue::start_now())
                .word(cx.theme().foreground, cx)
                .on_click(move |_, _, cx| {
                    starts.update(cx, |cockpit, cx| {
                        cockpit.tells_the_queue(QueueDo::Start(id), cx);
                    });
                })
        })
    }

    fn last_place(&self, cockpit: &Entity<Cockpit>, acts: Acts, cx: &App) -> Div {
        let place = h_flex().relative().flex_none().h_full().justify_end();
        if self.is_leaving {
            let (id, keeps) = (self.id, cockpit.clone());
            let undo = Button::new(ids::queue_undo(id))
                .label(say::queue::undo())
                .word(cx.theme().foreground, cx)
                .mr(-press::PAD)
                .on_click(move |_, _, cx| {
                    keeps.update(cx, |cockpit, cx| cockpit.keeps_in_the_queue(id, cx));
                });
            return place.child(undo);
        }
        let near = acts == Acts::Shown;
        let project = div()
            .truncate()
            .text_right()
            .type_meta()
            .text_color(fill::idle(cx))
            .child(self.project.clone())
            .when(near, |project| project.invisible())
            .group_hover(ROW_GROUP, |project| project.invisible());
        let width = match self.leaf {
            Leaf::Annotated => home::OF_A_PROJECT.px(),
            Leaf::Plain => size::ICON.px(),
        };
        place
            .w(width)
            .when(self.leaf.annotated(), |place| place.child(project))
            .child(
                self.menu(cockpit)
                    .absolute()
                    .right(-space::S0_5)
                    .top_0()
                    .bottom_0()
                    .items_center()
                    .when(!near, |menu| {
                        menu.invisible()
                            .group_hover(ROW_GROUP, |menu| menu.visible())
                    }),
            )
    }

    fn menu(&self, cockpit: &Entity<Cockpit>) -> Div {
        let (id, cockpit) = (self.id, cockpit.clone());
        let waits = self.task.step == QueueStep::Waiting;
        let (is_first, is_last) = (self.at == 1, self.at == self.all);
        h_flex()
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Button::new(ids::queue_menu(id))
                    .ghost()
                    .xsmall()
                    .icon(IconName::Ellipsis)
                    .tooltip(say::queue::actions())
                    .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
                        if !waits {
                            return entry(
                                menu,
                                say::queue::stop(),
                                &cockpit,
                                false,
                                move |it, cx| {
                                    it.tells_the_queue(QueueDo::Stop(id), cx);
                                },
                            );
                        }
                        let menu = entry(
                            menu,
                            say::queue::start_now(),
                            &cockpit,
                            false,
                            move |it, cx| {
                                it.tells_the_queue(QueueDo::Start(id), cx);
                            },
                        );
                        let menu = entry(
                            menu,
                            say::queue::earlier(),
                            &cockpit,
                            is_first,
                            move |it, cx| {
                                it.moves_in_the_queue(id, -1, cx);
                            },
                        );
                        let menu = entry(
                            menu,
                            say::queue::later(),
                            &cockpit,
                            is_last,
                            move |it, cx| {
                                it.moves_in_the_queue(id, 1, cx);
                            },
                        );
                        let menu = super::phone::turns(menu, &cockpit, id, cx);
                        let menu = menu.separator();
                        entry(
                            menu,
                            say::queue::remove(),
                            &cockpit,
                            false,
                            move |it, cx| {
                                it.takes_out_of_the_queue(id, cx);
                            },
                        )
                    }),
            )
    }
}

pub(super) fn entry(
    menu: PopupMenu,
    told: &'static str,
    cockpit: &Entity<Cockpit>,
    is_off: bool,
    does: impl Fn(&mut Cockpit, &mut gpui_kit::Context<Cockpit>) + 'static,
) -> PopupMenu {
    let cockpit = cockpit.clone();
    let item = PopupMenuItem::new(told).disabled(is_off);
    menu.item(item.on_click(move |_, _, cx| cockpit.update(cx, &does)))
}
