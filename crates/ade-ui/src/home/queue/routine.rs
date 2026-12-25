use std::sync::Arc;

use ade_core::{QueueDo, Routine, RoutineDo, RoutineId, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Div, Entity, MouseButton, Pixels, SharedString, TestSupportExt,
    Window, div,
};

use super::super::keys::{Acts, Keys, Spot};
use super::super::leaf::Leaf;
use super::super::line::{line_frame, sign};
use super::task::entry;
use crate::cockpit::Cockpit;
use crate::queue::routine;
use crate::tokens::{Type, home, press, size, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;
use crate::{fill, ids, new_task};

const OFF: f32 = 0.55;

#[derive(Clone)]
pub(in crate::home) struct Line {
    pub(in crate::home) id: RoutineId,
    is_on: bool,
    name: SharedString,
    when: SharedString,
    project: SharedString,
    leaf: Leaf,
    is_leaving: bool,
    stands_apart: bool,
}

fn turns(cockpit: &mut Cockpit, id: RoutineId, on: bool, cx: &mut gpui_kit::Context<Cockpit>) {
    cockpit.tells_the_queue(QueueDo::Routine(RoutineDo::Turn(id, on)), cx);
}

impl Line {
    pub(super) fn of(
        known: &Arc<Routine>,
        leaf: Leaf,
        stands_apart: bool,
        cockpit: &Cockpit,
    ) -> Self {
        let project = cockpit.state().project(known.project());
        Self {
            id: known.id,
            is_on: known.is_on,
            name: routine::name(known).into(),
            when: routine::when(known, time::now()).into(),
            project: project.map(|it| it.name.clone()).unwrap_or_default().into(),
            leaf,
            is_leaving: cockpit.is_leaving_its_schedule(known.id),
            stands_apart,
        }
    }

    fn air(&self) -> Pixels {
        match self.stands_apart {
            true => space::S3,
            false => Pixels::ZERO,
        }
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        self.air() + self.line_height()
    }

    fn line_height(&self) -> Pixels {
        match self.leaf {
            Leaf::Annotated => size::ROW_XL.px(),
            Leaf::Plain => home::LINE_TWO.px(),
        }
    }

    fn spoken(&self) -> SharedString {
        say::queue::schedule_spoken(&*self.name, &*self.when, &*self.project).into()
    }

    pub(in crate::home) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (id, spot) = (self.id, Spot::Routine(self.id));
        let acts = keys.acts(spot, window, cx);
        let (opens, leaves) = (cockpit.clone(), cockpit.clone());
        let press = move |window: &mut Window, cx: &mut App| match opens
            .read(cx)
            .is_leaving_its_schedule(id)
        {
            true => opens.update(cx, |cockpit, cx| cockpit.keeps_its_schedule(id, cx)),
            false => new_task::reschedule(&opens, id, window, cx),
        };
        let row = h_flex().id(ids::routine(id)).size_full();
        let row = keys
            .walkable(row, spot, self.spoken(), press, cx)
            .gap(space::S4)
            .child(sign(self.switch(cockpit, cx)))
            .child(self.words(cx))
            .child(self.last_place(cockpit, acts, cx))
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let frame = ids::routine_line(id);
        let line = line_frame(frame, self.line_height(), keys, spot, window, cx)
            .on_key_down(move |event, _, cx| {
                let pressed = &event.keystroke;
                if pressed.key == "backspace" && !pressed.modifiers.modified() {
                    cx.stop_propagation();
                    leaves.update(cx, |it, cx| it.takes_off_the_schedule(id, cx));
                }
            })
            .child(row);
        div().pt(self.air()).child(line).into_any_element()
    }

    fn switch(&self, cockpit: &Entity<Cockpit>, cx: &App) -> impl IntoElement {
        let (id, cockpit) = (self.id, cockpit.clone());
        let told = match self.is_on {
            true => say::queue::turn_off(),
            false => say::queue::turn_on(),
        };
        div()
            .id(ids::routine_switch(id))
            .when(self.is_leaving, |switch| switch.invisible())
            .when(!self.is_on, |switch| switch.opacity(OFF))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Switch::new(ids::routine_turns(id))
                    .accessibility_label(told)
                    .tooltip(told)
                    .checked(self.is_on)
                    .color(cx.theme().muted_foreground)
                    .tab_stop(false)
                    .small()
                    .on_click(move |wanted: &bool, _, cx| {
                        cx.stop_propagation();
                        let on = *wanted;
                        cockpit.update(cx, |cockpit, cx| turns(cockpit, id, on, cx));
                    }),
            )
            .test_support()
    }

    fn words(&self, cx: &App) -> Div {
        let theme = cx.theme();
        let (ink, when) = match (self.is_leaving, self.is_on) {
            (true, _) => (theme.muted_foreground, say::queue::removed().into()),
            (false, true) => (theme.foreground, self.when.clone()),
            (false, false) => (theme.muted_foreground, self.when.clone()),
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
        let words = |words: Div| words.flex_1().min_w_0();
        match self.leaf {
            Leaf::Annotated => words(h_flex())
                .gap(space::S4)
                .child(name.flex_1())
                .child(quiet(when).flex_none().w(home::WHY)),
            Leaf::Plain => words(v_flex()).child(name).child(
                h_flex()
                    .min_w_0()
                    .gap(space::S2)
                    .child(quiet(when))
                    .child(quiet(self.project.clone()).flex_none()),
            ),
        }
    }

    fn last_place(&self, cockpit: &Entity<Cockpit>, acts: Acts, cx: &App) -> Div {
        let place = h_flex().relative().flex_none().h_full().justify_end();
        if self.is_leaving {
            let (id, keeps) = (self.id, cockpit.clone());
            let undo = Button::new(ids::routine_undo(id))
                .label(say::queue::undo())
                .word(cx.theme().foreground, cx)
                .mr(-press::PAD)
                .on_click(move |_, _, cx| {
                    keeps.update(cx, |cockpit, cx| cockpit.keeps_its_schedule(id, cx));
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
        let (id, is_on, cockpit) = (self.id, self.is_on, cockpit.clone());
        let turn = match is_on {
            true => say::queue::turn_off(),
            false => say::queue::turn_on(),
        };
        h_flex()
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Button::new(ids::routine_menu(id))
                    .ghost()
                    .xsmall()
                    .icon(IconName::Ellipsis)
                    .tooltip(say::queue::schedule_actions())
                    .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                        let run = say::queue::run_now();
                        let menu = entry(menu, run, &cockpit, false, move |it, cx| {
                            it.tells_the_queue(QueueDo::Routine(RoutineDo::RunNow(id)), cx);
                        });
                        let menu = entry(menu, turn, &cockpit, false, move |it, cx| {
                            turns(it, id, !is_on, cx);
                        });
                        let remove = say::queue::remove();
                        entry(menu.separator(), remove, &cockpit, false, move |it, cx| {
                            it.takes_off_the_schedule(id, cx);
                        })
                    }),
            )
    }
}
