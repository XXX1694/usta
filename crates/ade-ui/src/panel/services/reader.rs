use ade_services::{Line, Part};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, SharedString,
    TestSupportExt, Window, div, list,
};

use super::log::OpenLog;
use super::{ServicesView, errors};
use crate::fill;
use crate::ids;
use crate::segmented::{Segment, segmented};
use crate::tokens::{Type, radius, services, size, space};
use crate::widgets::{empty_state, inline_icon};
use crate::words::Words as _;

const FAULTS: usize = 0;
const EVERYTHING: usize = 1;

fn line_of(line: &Line, is_chosen: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let told = SharedString::from(line.text.clone());
    let ink = match line.part {
        Part::Fault => theme.danger,
        Part::Trace => theme.muted_foreground,
        Part::Plain => fill::control(cx),
    };
    div()
        .w_full()
        .min_h(size::META_LINE)
        .px(space::S3)
        .font_family(theme.mono_font_family.clone())
        .type_note()
        .text_color(ink)
        .when(is_chosen, |row| row.bg(fill::selected(cx)))
        .child(div().w_full().child(told.clone()).test_text(told))
}

fn nothing_yet(log: &OpenLog) -> &'static str {
    match (log.is_silent, log.only_faults) {
        (true, _) => say::services::the_log_could_not_be_read(),
        (false, true) => say::services::no_errors_so_far(),
        (false, false) => say::services::nothing_in_the_log_yet(),
    }
}

fn skipped(log: &OpenLog, cx: &App) -> Option<AnyElement> {
    let count = usize::try_from(log.page.skipped).unwrap_or(usize::MAX);
    if count == 0 {
        return None;
    }
    let told = SharedString::from(say::services::lines_skipped(count));
    let line = div()
        .id(ids::SERVICE_LOG_SKIPPED)
        .flex_none()
        .type_note()
        .text_color(fill::idle(cx))
        .child(div().child(told.clone()).test_text(told))
        .test_support();
    Some(line.into_any_element())
}

impl ServicesView {
    pub(super) fn reader(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let log = self.log.as_ref()?;
        let groups = self.groups(log, cx);
        let is_grouped = groups.is_some();
        let body = match (groups, log.lines.is_empty()) {
            (Some(groups), _) => groups,
            (None, true) => empty_state(nothing_yet(log), None, cx).into_any_element(),
            (None, false) => lines(log, cx),
        };
        let sheet = div()
            .id(ids::SERVICE_LOG)
            .relative()
            .flex_1()
            .min_h(services::LOG_LEAST)
            .w_full()
            .when(!is_grouped, |sheet| {
                sheet.rounded(radius::LG).bg(fill::inset(cx))
            })
            .overflow_hidden()
            .child(v_flex().absolute().inset_0().child(body))
            .children(new_lines(log, cx))
            .test_support();
        let page = v_flex()
            .flex_1()
            .w_full()
            .px(space::S5)
            .pb(space::S4)
            .gap(space::S2)
            .child(head(log, cx))
            .children(skipped(log, cx))
            .child(sheet);
        Some(
            v_flex()
                .flex_1()
                .w_full()
                .child(page)
                .children(self.foot(log, cx))
                .into_any_element(),
        )
    }

    pub fn show_only_faults(&mut self, only_faults: bool, cx: &mut Context<Self>) {
        self.with_the_log(cx, |log| {
            log.shows_only_faults(only_faults);
            true
        });
    }

    fn with_the_log(&mut self, cx: &mut Context<Self>, act: impl FnOnce(&mut OpenLog) -> bool) {
        if self.log.as_mut().is_some_and(act) {
            cx.notify();
        }
    }
}

fn head(log: &OpenLog, cx: &mut Context<ServicesView>) -> Div {
    let theme = cx.theme();
    let (quiet, line) = (theme.muted_foreground, theme.border);
    let title = SharedString::from(say::services::log_of(&log.name));
    let faults = match log.errors {
        Some(_) => errors::count(&log.page),
        None => log.page.faults(),
    };
    let faults = Segment::new(say::services::errors())
        .counted(faults, quiet)
        .about(&log.name);
    let view = cx.weak_entity();
    let choice = segmented(
        ids::SERVICE_LOG_CHOICE,
        [faults, Segment::new(say::services::everything())],
        if log.only_faults { FAULTS } else { EVERYTHING },
        move |index: &usize, _, cx| {
            let only_faults = *index == FAULTS;
            let _ = view.update(cx, |view, cx| view.show_only_faults(only_faults, cx));
        },
        cx,
    );
    h_flex()
        .flex_none()
        .h(size::ROW_LG)
        .gap(space::S3)
        .border_b_1()
        .border_color(line)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(quiet)
                .child(title.clone())
                .test_text(title),
        )
        .child(choice)
}

fn lines(log: &OpenLog, cx: &mut Context<ServicesView>) -> AnyElement {
    let rows = log.rows.clone();
    let drawn = cx.processor(|this: &mut ServicesView, at: usize, _: &mut Window, cx| {
        let known = this.log.as_ref();
        let Some((log, line)) = known.and_then(|log| Some((log, log.lines.get(at)?))) else {
            return div().into_any_element();
        };
        let number = line.number;
        let pressed = cx.listener(move |this, event: &MouseDownEvent, _, cx| {
            let goes_on = event.modifiers.shift;
            this.with_the_log(cx, |log| {
                log.choose_from(number, goes_on);
                true
            });
        });
        let dragged = cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
            if event.dragging() {
                this.with_the_log(cx, |log| log.choose_to(number));
            }
        });
        line_of(line, log.is_chosen(number), cx)
            .id(ids::service_log_line(number))
            .on_mouse_down(MouseButton::Left, pressed)
            .on_mouse_move(dragged)
            .into_any_element()
    });
    let released = cx.listener(|this, _, _, _| {
        if let Some(log) = this.log.as_mut() {
            log.ends_choosing();
        }
    });
    div()
        .size_full()
        .py(space::S2)
        .on_mouse_up(MouseButton::Left, released)
        .child(list(rows.clone(), drawn).size_full())
        .vertical_scrollbar(&rows)
        .into_any_element()
}

fn new_lines(log: &OpenLog, cx: &mut Context<ServicesView>) -> Option<Div> {
    if log.unseen == 0 || (log.only_faults && log.errors.is_some()) {
        return None;
    }
    let button = Button::new(ids::SERVICE_LOG_LATEST)
        .label(say::services::new_lines())
        .icon(inline_icon(IconName::ArrowDown))
        .offered(cx.theme().foreground, cx)
        .on_click(cx.listener(|this, _, _, cx| {
            this.with_the_log(cx, |log| {
                log.follows_its_end();
                true
            });
        }));
    Some(
        h_flex()
            .absolute()
            .bottom(space::S2)
            .left_0()
            .w_full()
            .justify_center()
            .child(button),
    )
}
