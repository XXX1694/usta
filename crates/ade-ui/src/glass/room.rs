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
    is_low: bool,
    is_brief: bool,
}

fn long(word: &str, weight: FontWeight, window: &Window, cx: &App) -> Pixels {
    px(width_of(word, face::META.px(), weight, window, cx))
}

impl Screen {
    pub(crate) fn stands_low(&mut self, is_low: bool, cx: &mut Context<Self>) {
        if self.line.is_low != is_low {
            self.line.is_low = is_low;
            cx.notify();
        }
    }

    pub(super) fn is_brief(&self) -> bool {
        self.line.is_brief
    }

    pub(super) fn is_short(&self) -> bool {
        self.is_narrow() || self.is_brief()
    }

    pub(super) fn fits_its_words(&mut self, window: &Window, cx: &App) {
        self.line.is_brief = false;
        let wide = self.line.wide.get();
        let has_to = self.line.is_low && !self.is_narrow() && wide > Pixels::ZERO;
        self.line.is_brief = has_to && self.width_with_a_menu(window, cx) > wide;
    }

    fn width_with_a_menu(&self, window: &Window, cx: &App) -> Pixels {
        let menu = match self.device_buttons() {
            0 => Pixels::ZERO,
            _ => kit::ICON_BUTTON.to_pixels(window.rem_size()) + space::S3,
        };
        let state = self.room_for_the_state(say::glass::live(), window, cx);
        let words = state + space::S3 + self.width_of_the_agents(window, cx);
        words + space::S3 + self.width_of_the_hold(window, cx) + menu
    }

    fn width_of_the_hold(&self, window: &Window, cx: &App) -> Pixels {
        let word = match self.live().hold().is_held() {
            true => long(say::glass::give_back(), FontWeight::SEMIBOLD, window, cx),
            false => long(say::glass::take_over(), FontWeight::MEDIUM, window, cx),
        };
        word + press::PAD.px() * 2.
    }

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

    fn room_for_the_state(&self, word: &str, window: &Window, cx: &App) -> Pixels {
        size::DOT + space::S2 + long(word, FontWeight::NORMAL, window, cx)
    }

    pub(super) fn has_room_to_say(&self, state: &str, window: &Window, cx: &App) -> bool {
        if self.is_short() {
            return false;
        }
        let wide = self.line.wide.get();
        let state = self.room_for_the_state(state, window, cx) + space::S3;
        if self.live().hold().is_held() {
            let person = self.room_for_the_state(say::glass::you_have_it(), window, cx);
            let buttons = match self.folds_its_buttons(window, cx) {
                true => 1,
                false => self.device_buttons(),
            };
            let taken = state + person + self.room_for_the_acts(buttons, window, cx);
            return wide > Pixels::ZERO && taken + space::S3 <= wide;
        }
        let taken = state + self.width_of_the_agents(window, cx);
        wide <= Pixels::ZERO || taken <= wide
    }

    fn room_for_the_acts(&self, buttons: usize, window: &Window, cx: &App) -> Pixels {
        let icon = kit::ICON_BUTTON.to_pixels(window.rem_size());
        let icons = icon * buttons as f32 + space::S1 * buttons.saturating_sub(1) as f32;
        self.width_of_the_hold(window, cx) + icons + space::S3
    }

    pub(super) fn names_its_source(&self, window: &Window, cx: &App) -> bool {
        let source = &self.status().source;
        if source.not_the_best.is_none() || self.is_short() {
            return false;
        }
        let wide = self.line.wide.get();
        let name = say::again(&source.name);
        let taken = self.room_for_the_state(say::glass::live(), window, cx)
            + long(&name, FontWeight::NORMAL, window, cx)
            + space::S3 * 2.
            + self.width_of_the_agents(window, cx);
        wide <= Pixels::ZERO || taken <= wide
    }

    fn device_buttons(&self) -> usize {
        let source = &self.status().source;
        let others = [source.grip.turns, source.better_after_a_restart];
        source.grip.buttons.len() + others.into_iter().filter(|it| *it).count()
    }

    pub(super) fn folds_its_buttons(&self, window: &Window, cx: &App) -> bool {
        let (count, wide) = (self.device_buttons(), self.line.wide.get());
        if self.is_short() || count < 2 {
            return self.is_short();
        }
        if wide <= Pixels::ZERO {
            return true;
        }
        let state = self.room_for_the_state(say::glass::live(), window, cx);
        let source = &self.status().source;
        let source = self.names_its_source(window, cx).then(|| {
            let name = say::again(&source.name);
            long(&name, FontWeight::NORMAL, window, cx) + space::S3
        });
        let words = state + source.unwrap_or_default() + self.width_of_the_agents(window, cx);
        words + self.room_for_the_acts(count, window, cx) + space::S3 * 2. > wide
    }

    pub(super) fn names_a_role(&self, name: &str, window: &Window, cx: &App) -> bool {
        let regular = |word: &str| long(word, FontWeight::NORMAL, window, cx);
        size::ICON.px() + space::S1 + regular(name) <= regular(self.agent_has_it())
    }

    fn width_of_the_agents(&self, window: &Window, cx: &App) -> Pixels {
        let regular = |word: &str| long(word, FontWeight::NORMAL, window, cx);
        let one = cursor::SIGN + space::S1 + size::ICON.px() + space::S2;
        let several = one * self.line.shared_by.len() as f32;
        let alone = cursor::SIGN + space::S2 + regular(self.agent_has_it());
        alone.max(regular(say::glass::agents_use_it()) + several)
    }
}
