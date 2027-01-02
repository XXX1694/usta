use ade_core::{Prefs, TextSize};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, TestSupportExt, div};

use super::line::Control;
use crate::tokens::{Type, space, width};
use crate::widgets::{Idle as _, inline_icon};
use crate::{ids, prefs};

const FONT_STEP: f32 = 1.;

type Change = fn(&mut Prefs);

pub(super) struct Stepper {
    ids: [&'static str; 3],
    shown: String,
    smaller: Option<Change>,
    larger: Option<Change>,
}

impl Stepper {
    pub(super) fn of_the_terminal(chosen: &Prefs) -> Self {
        let has_room = |by: f32| {
            let wanted = chosen.terminal_font_size + by;
            let mut asked = chosen.clone();
            asked.terminal_font_size = wanted;
            asked.within_limits().terminal_font_size == wanted
        };
        Self {
            ids: [
                ids::SETTINGS_FONT_SMALLER,
                ids::SETTINGS_FONT_SIZE,
                ids::SETTINGS_FONT_LARGER,
            ],
            shown: format!("{:.0}\u{a0}px", chosen.terminal_font_size),
            smaller: has_room(-FONT_STEP)
                .then_some(|prefs: &mut Prefs| prefs.terminal_font_size -= FONT_STEP),
            larger: has_room(FONT_STEP)
                .then_some(|prefs: &mut Prefs| prefs.terminal_font_size += FONT_STEP),
        }
    }

    pub(super) fn of_the_text(chosen: TextSize) -> Self {
        Self {
            ids: [
                ids::SETTINGS_TEXT_SMALLER,
                ids::SETTINGS_TEXT_SIZE,
                ids::SETTINGS_TEXT_LARGER,
            ],
            shown: format!("{}%", chosen.percent()),
            smaller: chosen.smaller().map(|_| -> Change {
                |prefs| prefs.text_size = prefs.text_size.smaller().unwrap_or_default()
            }),
            larger: chosen.larger().map(|_| -> Change {
                |prefs| prefs.text_size = prefs.text_size.larger().unwrap_or_default()
            }),
        }
    }

    pub(super) fn drawn(self, cx: &App) -> Control {
        let step = |id: &'static str, icon: IconName, name: &'static str, by: Option<Change>| {
            Button::new(id)
                .ghost()
                .icon(inline_icon(icon))
                .text_color(cx.theme().muted_foreground)
                .tooltip(name)
                .idle(cx, by.is_none())
                .when_some(by, |button, by| {
                    button.on_click(move |_, _, cx| prefs::change(cx, by))
                })
        };
        let [smaller, shown, larger] = self.ids;
        let size = SharedString::from(self.shown);
        let drawn = h_flex()
            .mr(-space::ICON_EDGE)
            .gap(space::S1)
            .child(step(
                smaller,
                IconName::Minus,
                say::settings::smaller(),
                self.smaller,
            ))
            .child(
                div()
                    .id(shown)
                    .type_body()
                    .tabular()
                    .whitespace_nowrap()
                    .child(size.clone())
                    .w(width::FIGURE)
                    .text_center()
                    .test_support(),
            )
            .child(step(
                larger,
                IconName::Plus,
                say::settings::larger(),
                self.larger,
            ));
        Control::says([size], drawn)
    }
}
