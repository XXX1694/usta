use ade_devices::logbook::{Entry, Level, State};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, SharedString,
    TestSupportExt, Window, div, list, relative,
};

use super::{Crashes, PhoneLog};
use crate::fill;
use crate::folio::blank;
use crate::ids;
use crate::segmented::{Segment, segmented};
use crate::tokens::{Type, press, radius, size, space, width};
use crate::widgets::{empty_state, inline_icon};
use crate::words::Words as _;

const SHARE: f32 = 0.45;
const LEVELS: [Level; 3] = [Level::Verbose, Level::Warning, Level::Error];

fn line_of(entry: &Entry, is_chosen: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let told = SharedString::from(entry.told());
    let ink = match entry.level {
        _ if entry.is_a_crash => theme.danger,
        Level::Error | Level::Fatal => theme.danger,
        Level::Warning => theme.warning,
        Level::Info => fill::control(cx),
        Level::Verbose | Level::Debug => theme.muted_foreground,
    };
    div()
        .w_full()
        .min_h(size::META_LINE)
        .px(space::S3)
        .font_family(theme.mono_font_family.clone())
        .type_note()
        .text_color(ink)
        .when(entry.is_a_crash, |row| row.bg(theme.danger.opacity(0.08)))
        .when(is_chosen, |row| row.bg(fill::selected(cx)))
        .child(div().w_full().child(told.clone()).test_text(told))
}

impl PhoneLog {
    fn nothing(&self) -> &'static str {
        match (self.shown.is_empty(), self.state) {
            (false, _) => say::wired::nothing_like_this(),
            (true, State::Lost) => say::wired::log_is_lost(),
            (true, State::Waits) => say::wired::app_is_not_open(),
            (true, State::Follows) => say::wired::log_is_empty(),
        }
    }

    fn lines_of_the_log(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.shown.lines.is_empty() {
            return empty_state(self.nothing(), None, cx).into_any_element();
        }
        let rows = self.rows.clone();
        let drawn = cx.processor(|this: &mut PhoneLog, at: usize, _: &mut Window, cx| {
            let Some(entry) = this.shown.lines.get(at) else {
                return div().into_any_element();
            };
            let number = entry.number;
            let pressed = cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                this.choose(number, event.modifiers.shift, cx);
            });
            let dragged = cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                if event.dragging() && this.shown.choose_to(number) {
                    cx.notify();
                }
            });
            line_of(entry, this.shown.is_chosen(number), cx)
                .id(ids::phone_log_line(number))
                .on_mouse_down(MouseButton::Left, pressed)
                .on_mouse_move(dragged)
                .into_any_element()
        });
        let released = cx.listener(|this, _, _, _| this.shown.ends_choosing());
        div()
            .size_full()
            .py(space::S2)
            .on_mouse_up(MouseButton::Left, released)
            .child(list(rows.clone(), drawn).size_full())
            .vertical_scrollbar(&rows)
            .into_any_element()
    }

    fn levels(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let quiet = cx.theme().muted_foreground;
        let names = [
            say::services::everything(),
            say::wired::warnings(),
            say::services::errors(),
        ];
        let segments = LEVELS.into_iter().zip(names).map(|(level, name)| {
            let count = match level {
                Level::Verbose => 0,
                level => self.shown.count(level),
            };
            Segment::new(name).counted(count, quiet).about("phone-log")
        });
        let least = self.shown.filter.least;
        let selected = LEVELS.iter().position(|level| *level == least);
        let view = cx.weak_entity();
        segmented(
            ids::PHONE_LOG_LEVELS,
            segments,
            selected.unwrap_or_default(),
            move |index: &usize, _, cx| {
                let level = LEVELS.get(*index).copied().unwrap_or_default();
                let _ = view.update(cx, |view, cx| view.show_from(level, cx));
            },
            cx,
        )
    }

    fn acts(&self, cx: &mut Context<Self>) -> Div {
        let quiet = cx.theme().muted_foreground;
        let crashes = self.may_have_crashes().then(|| {
            Button::new(ids::PHONE_LOG_CRASHES)
                .label(say::wired::crashes())
                .word(quiet, cx)
                .on_click(cx.listener(|this, _, _, cx| this.asks_for_crashes(cx)))
        });
        let clear = self.journal.is_some().then(|| {
            Button::new(ids::PHONE_LOG_CLEAR)
                .label(say::wired::clear_the_log())
                .word(quiet, cx)
                .on_click(cx.listener(|this, _, _, cx| this.clear(cx)))
        });
        h_flex().flex_none().children(crashes).children(clear)
    }

    fn told_of_crashes(&self, cx: &App) -> Option<Div> {
        let told = match self.crashes {
            Crashes::NotAsked | Crashes::Here => return None,
            Crashes::Read => say::wired::crashes_are_read(),
            Crashes::None => say::wired::no_crashes(),
            Crashes::NotRead => say::wired::crashes_not_read(),
        };
        let quiet = cx.theme().muted_foreground;
        Some(div().flex_none().type_note().text_color(quiet).child(told))
    }
}

impl Render for PhoneLog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some((_, source)) = &self.of else {
            return div().into_any_element();
        };
        let (quiet, border) = (cx.theme().muted_foreground, cx.theme().border);
        let title = match self.is_open {
            true => say::wired::log_of(source.app()),
            false => say::wired::log().to_owned(),
        };
        let turn = Button::new(ids::PHONE_LOG)
            .icon(inline_icon(IconName::ScrollText))
            .label(title)
            .word(quiet, cx)
            .ml(-press::PAD)
            .opens(cx)
            .on_click(cx.listener(|this, _, _, cx| this.turn(cx)));
        let row = h_flex()
            .flex_none()
            .w_full()
            .h(size::ROW_LG)
            .gap(space::S3)
            .child(turn)
            .child(div().flex_1());
        let place = v_flex()
            .flex_none()
            .w_full()
            .px(space::S5)
            .border_t_1()
            .border_color(border);
        if !self.is_open {
            return place.child(row).into_any_element();
        }
        let find = blank(ids::PHONE_LOG_FIND, &self.sought)
            .named(say::wired::find_in_the_log())
            .sought();
        let head = h_flex()
            .flex_none()
            .w_full()
            .gap(space::S3)
            .pb(space::S2)
            .child(self.levels(cx))
            .child(div().flex_1().min_w_0().max_w(width::FIELD).child(find))
            .child(div().flex_1())
            .child(self.acts(cx));
        let sheet = div()
            .id(ids::PHONE_LOG_LINES)
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(radius::LG)
            .bg(fill::inset(cx))
            .overflow_hidden()
            .child(self.lines_of_the_log(cx))
            .test_support();
        place
            .flex_basis(relative(SHARE))
            .min_h_0()
            .child(row)
            .child(head)
            .children(self.told_of_crashes(cx))
            .child(sheet)
            .children(self.foot(cx))
            .into_any_element()
    }
}
