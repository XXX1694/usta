use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, KeyDownEvent, MouseButton, TestSupportExt, Window, div};

use super::Shell;
use crate::ids;
use crate::kept::kept;
use crate::look::Material;
use crate::surface;
use crate::tokens::{bar, island, size, strip};

impl Shell {
    pub(super) fn hands_the_keyboard_to_the_projects(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lists = self.cockpit.read(cx).projects_open();
        if std::mem::replace(&mut self.lists, lists) == lists {
            return;
        }
        let list = self.sidebar.clone();
        window.defer(cx, move |window, cx| {
            list.update(cx, |list, cx| match lists {
                true => list.take_the_keyboard(window, cx),
                false => list.gives_the_keyboard_back(window, cx),
            });
        });
    }

    fn hears_a_key_in_the_projects(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pressed = &event.keystroke;
        if pressed.key == "escape" && !pressed.modifiers.modified() {
            cx.stop_propagation();
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.close_projects(cx));
        }
    }

    pub(super) fn puts_the_projects_away_when_the_page_turns(&mut self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let page = (view.view(), view.shown_session(), view.stands_alone());
        let turned = self.listed_on.replace(page) != Some(page);
        if turned && view.projects_open() {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.close_projects(cx));
        }
    }

    pub(super) fn projects(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.cockpit.read(cx).projects_open() {
            return None;
        }
        let under = size::HEAD + island::EDGE + bar::HEIGHT.px();
        let most = (window.viewport_size().height - under).max(strip::POPOVER_LEAST);
        let tall = self.sidebar.read(cx).tall(cx).min(most);
        let closer = self.cockpit.clone();
        let closer_right = self.cockpit.clone();
        let scrim = div()
            .id(ids::PROJECTS_SCRIM)
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                closer.update(cx, |cockpit, cx| cockpit.close_projects(cx));
            })
            .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                closer_right.update(cx, |cockpit, cx| cockpit.close_projects(cx));
            })
            .test_support();
        let sheet = surface::island(Material::Overlay, cx)
            .id(ids::PROJECTS_POPOVER)
            .absolute()
            .top_0()
            .left(island::EDGE)
            .w(strip::POPOVER)
            .h(tall)
            .overflow_hidden()
            .track_focus(self.sidebar.read(cx).around())
            .on_key_down(cx.listener(Self::hears_a_key_in_the_projects))
            .child(kept(&self.sidebar))
            .test_support();
        let over = div()
            .absolute()
            .top(size::HEAD)
            .left_0()
            .right_0()
            .bottom_0()
            .child(scrim)
            .child(sheet);
        Some(over.into_any_element())
    }
}
