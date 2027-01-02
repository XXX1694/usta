use ade_core::asked::revealed;
use ade_project::LogSource;
use ade_services::Condition;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, Pixels, Role, SharedString, TestSupportExt, Window,
    div,
};

use super::told::{self, Shown};
use super::{Key, ServicesView, add};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::sources::{Flowing, Place};
use crate::surface::pointed_row;
use crate::tokens::{Type, press, services, size, space};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;

fn state(source: &LogSource, flowing: Flowing) -> String {
    match flowing {
        Flowing::Stopped => say::services::stopped().to_owned(),
        Flowing::StoppedAt(at) => say::servers::stopped_at(told::clock(at)),
        Flowing::StoppedWithTheWindow => say::servers::stopped_with_the_window().to_owned(),
        Flowing::Asks => say::servers::asks_in_its_terminal().to_owned(),
        Flowing::Flows => revealed(&source.command).into_owned(),
    }
}

fn shown(flowing: Flowing) -> Shown {
    Shown::Is(match flowing {
        Flowing::Flows => Condition::Running,
        Flowing::Asks => Condition::Starting,
        Flowing::Stopped | Flowing::StoppedAt(_) | Flowing::StoppedWithTheWindow => {
            Condition::Stopped
        }
    })
}

impl ServicesView {
    pub(super) fn far_place(&self, name: &str) -> Option<Place> {
        Some(Place {
            project: self.of?,
            name: name.to_owned(),
        })
    }

    pub(super) fn far(&self, cx: &App) -> Vec<LogSource> {
        let sources = self.cockpit.read(cx).sources().read(cx);
        let known = self.of.map(|project| sources.of(project).to_vec());
        known.unwrap_or_default()
    }

    fn word(&self, place: &Place, flowing: Flowing, is_here: bool, cx: &mut Context<Self>) -> Div {
        let label = match flowing {
            Flowing::Flows => say::services::stop(),
            Flowing::Asks => say::services::open_terminal(),
            _ => say::services::start(),
        };
        let place = place.clone();
        let button = Button::new(ids::far_log_act(&place.name))
            .label(label)
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .tab_stop(is_here)
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.turns_a_source(&place, flowing, window, cx);
            }));
        h_flex()
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(button)
    }

    pub fn turns_a_source(
        &mut self,
        place: &Place,
        flowing: Flowing,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sources = self.cockpit.read(cx).sources().clone();
        match flowing {
            Flowing::Flows => sources.update(cx, |sources, cx| sources.stop(place, cx)),
            Flowing::Asks => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.show_the_terminal_of(place, cx)),
            _ => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.start_a_source(&place.name, window, cx);
            }),
        }
    }

    fn far_row(
        &self,
        source: &LogSource,
        column: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let place = self.far_place(&source.name)?;
        let flowing = self.cockpit.read(cx).sources().read(cx).flowing(&place, cx);
        let key = Key::of_a_source(&source.name);
        let is_here = self.walk.is_here(key);
        let is_held = is_here && self.walk.is_focused(window);
        let is_open = self.log.as_ref().is_some_and(|log| log.key == key);
        let (bright, quiet) = (cx.theme().foreground, cx.theme().muted_foreground);
        let name = SharedString::from(source.name.clone());
        let state = SharedString::from(state(source, flowing));
        let spoken = SharedString::from(format!("{name}, {state}"));
        let sign = h_flex()
            .flex_none()
            .size(size::ICON)
            .justify_center()
            .child(told::sign(&shown(flowing), cx));
        let word = self.word(&place, flowing, is_here, cx);
        let is_at_rest = flowing != Flowing::Flows;
        let command = is_at_rest.then(|| {
            let command = SharedString::from(revealed(&source.command).into_owned());
            mono(command, cx)
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(fill::idle(cx))
        });
        let words = h_flex()
            .flex_1()
            .min_w(column)
            .flex_wrap()
            .gap_x(space::S2)
            .child(
                div()
                    .flex_none()
                    .w(column)
                    .truncate()
                    .type_body()
                    .font_medium()
                    .text_color(bright)
                    .child(name.clone()),
            )
            .child(
                div()
                    .map(|state| match is_at_rest {
                        true => state.min_w_0(),
                        false => state.flex_1().min_w(services::STATE),
                    })
                    .truncate()
                    .type_body()
                    .text_color(quiet)
                    .child(state.clone())
                    .test_text(state),
            )
            .children(command);
        let row = pointed_row(ids::far_log(&source.name), false, |_, _| (), window, cx)
            .relative()
            .flex_none()
            .h_auto()
            .min_h(size::ROW_XL)
            .py(space::S1)
            .gap(space::S3)
            .when(is_open, |row| row.bg(fill::selected(cx)))
            .role(Role::Button)
            .aria_label(spoken)
            .aria_expanded(is_open)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_the_log(key, cx)))
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .child(sign)
            .child(words)
            .child(word)
            .when(is_open, |row| row.child(self.keeps_in_sight(key)))
            .when(is_held, |row| row.child(self.walk.sight_in(&self.scroll)));
        let row = self.walk.stop(key, row.test_support());
        Some(row.into_any_element())
    }

    pub(super) fn on_servers(
        &self,
        column: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let known = self.far(cx);
        if known.is_empty() {
            return None;
        }
        let rows = known
            .iter()
            .map(|source| self.far_row(source, column, window, cx));
        let rows: Vec<AnyElement> = rows.collect::<Vec<_>>().into_iter().flatten().collect();
        let title = div()
            .px(space::S3)
            .pt(space::S3)
            .pb(space::S1)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(say::servers::on_servers());
        Some(
            v_flex()
                .w_full()
                .child(title)
                .children(rows)
                .into_any_element(),
        )
    }

    pub(super) fn add_a_log(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let project = self.of.filter(|_| self.log.is_none())?;
        let sources = self.cockpit.read(cx).sources().clone();
        let button = Button::new(ids::ADD_A_LOG)
            .label(say::servers::add_a_log())
            .icon(inline_icon(IconName::Plus))
            .word(cx.theme().muted_foreground, cx)
            .on_click(move |_, window, cx| add::ask(&sources, project, None, window, cx));
        Some(h_flex().px(space::S1).child(button).into_any_element())
    }
}
