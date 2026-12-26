use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Context, Entity, KeyDownEvent, MouseDownEvent, Subscription, Window};

use super::Shell;
use crate::cockpit::{CenterView, Cockpit};
use crate::command_palette;

const FIELD: &str = "Input";
const LOOKS_AROUND: [&str; 7] = ["up", "down", "pageup", "pagedown", "home", "end", "tab"];

impl Shell {
    pub(super) fn leads_back_to_the_search(
        cockpit: &Entity<Cockpit>,
        window: &Window,
        cx: &mut App,
    ) -> Subscription {
        let (cockpit, own) = (cockpit.downgrade(), window.window_handle());
        cx.intercept_keystrokes(move |event, window, cx| {
            let key = &event.keystroke;
            let looks_around = key.modifiers.platform || LOOKS_AROUND.contains(&key.key.as_str());
            if window.window_handle() != own || looks_around || window.has_active_dialog(cx) {
                return;
            }
            let Some(cockpit) = cockpit.upgrade() else {
                return;
            };
            let words = cockpit.update(cx, |cockpit, _| cockpit.take_the_way_back());
            let goes_back = key.key == "escape" && !key.modifiers.modified();
            if let Some(words) = words.filter(|_| goes_back) {
                cx.stop_propagation();
                command_palette::open_asking(&cockpit, words, window, cx);
            }
        })
    }

    pub(super) fn leaves_the_settings(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        let is_asked = key.key == "escape" && !key.modifiers.modified() && !event.is_held;
        if !is_asked || self.cockpit.read(cx).view() != CenterView::Settings {
            return;
        }
        cx.stop_propagation();
        let is_writing = window.context_stack().iter().any(|it| it.contains(FIELD));
        if is_writing {
            let page = self.cockpit.read(cx).page_focus().clone();
            window.focus(&page, cx);
        } else {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.leave_settings(cx));
        }
    }

    pub(super) fn stays_here(
        &mut self,
        _: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cockpit.update(cx, |cockpit, _| {
            cockpit.take_the_way_back();
        });
    }
}
