use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, Window, div};

use super::Pointing;
use crate::glass::Screen;
use crate::ids;
use crate::key_caps::caps;
use crate::tokens::{Type, press, size, space};
use crate::widgets::dot;
use crate::words::Words as _;

impl Pointing {
    fn told(&self) -> (&'static str, Option<SharedString>) {
        match (&self.trouble, &self.sketch) {
            (Some(why), _) => (say::point::screen_was_not_read(), Some(why.clone())),
            (None, _) if self.is_taking() => (say::point::taking_the_element(), None),
            (None, None) => (say::point::reading_the_screen(), None),
            (None, Some(_)) if self.has_moved => (say::point::screen_has_moved(), None),
            (None, Some(_)) => (say::point::click_what_you_mean(), None),
        }
    }
}

impl Screen {
    pub(in crate::glass) fn line_under(
        &self,
        focused: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let usual = self.bar(focused, window, cx);
        let pointing = self.pointing.read(cx);
        if !pointing.is_on() {
            return usual;
        }
        let (words, note) = pointing.told();
        let ink = match pointing.trouble {
            Some(_) => cx.theme().danger,
            None => crate::fill::finger(cx),
        };
        let leaves = self.pointing.clone();
        let cancel = Button::new(ids::live_button(&self.key, "point-cancel"))
            .xsmall()
            .accessibility_label(say::common::cancel())
            .child(
                h_flex()
                    .gap(space::S1)
                    .child(say::common::cancel())
                    .child(caps(say::common::escape_key(), cx)),
            )
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(move |_, _, cx| leaves.update(cx, |pointing, cx| pointing.ends(cx)));
        let line = h_flex()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(size::ROW)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().foreground)
            .child(dot(ink))
            .child(
                div()
                    .id(ids::live_button(&self.key, "point-line"))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(words)
                    .when_some(note, |line, note| {
                        line.tooltip(move |window, cx| Tooltip::new(note.clone()).build(window, cx))
                    })
                    .test_support(),
            )
            .child(cancel);
        div()
            .relative()
            .flex_none()
            .w_full()
            .child(div().w_full().invisible().child(usual))
            .child(line)
            .into_any_element()
    }
}
