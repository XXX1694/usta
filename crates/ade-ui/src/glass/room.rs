use std::cell::Cell;
use std::rc::Rc;

use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, Pixels, Window, canvas, px};

use super::holder::Helper;
use super::screen::Screen;
use crate::team::measure::width_of;
use crate::tokens::cursor::size as cursor;
use crate::tokens::{face, kit, press, size, space};

#[derive(Default)]
pub(super) struct Line {
    wide: Rc<Cell<Pixels>>,
    pub(super) shared_by: Vec<Helper>,
}

fn long(word: &str, weight: FontWeight, window: &Window, cx: &App) -> Pixels {
    px(width_of(word, face::META.px(), weight, window, cx))
}

impl Screen {
    pub(super) fn measures_its_line(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (wide, this) = (self.line.wide.clone(), cx.weak_entity());
        canvas(
            move |bounds, window, cx| {
                if wide.replace(bounds.size.width) != bounds.size.width {
                    window.defer(cx, move |_, cx| {
                        this.update(cx, |_, cx| cx.notify()).ok();
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    fn device_buttons(&self) -> usize {
        let source = &self.status().source;
        let others = [source.grip.turns, source.better_after_a_restart];
        source.grip.buttons.len() + others.into_iter().filter(|it| *it).count()
    }

    pub(super) fn folds_its_buttons(&self, window: &Window, cx: &App) -> bool {
        let count = self.device_buttons();
        if self.is_narrow() || count < 2 || self.line.wide.get() <= Pixels::ZERO {
            return self.is_narrow();
        }
        let is_held = self.live().hold().is_held();
        let regular = |word: &str| long(word, FontWeight::NORMAL, window, cx);
        let state = size::DOT + space::S2 + regular(say::glass::live());
        let who = match is_held {
            true => cursor::SIGN + space::S2 + regular(say::glass::you_have_it()),
            false => self.width_of_the_agents(window, cx),
        };
        let turns = match is_held {
            true => long(say::glass::give_back(), FontWeight::SEMIBOLD, window, cx),
            false => long(say::glass::take_over(), FontWeight::MEDIUM, window, cx),
        };
        let icon = kit::ICON_BUTTON.to_pixels(window.rem_size());
        let icons = icon * count as f32 + space::S1 * (count - 1) as f32;
        let taken = state + who + turns + press::PAD.px() * 2. + icons + space::S3 * 3.;
        taken > self.line.wide.get()
    }

    fn width_of_the_agents(&self, window: &Window, cx: &App) -> Pixels {
        let regular = |word: &str| long(word, FontWeight::NORMAL, window, cx);
        match self.line.shared_by.len() {
            0 => cursor::SIGN + space::S2 + regular(self.agent_has_it()),
            many => {
                let one = cursor::SIGN + space::S1 + size::ICON.px() + space::S2;
                regular(say::glass::agents_use_it()) + one * many as f32
            }
        }
    }
}
