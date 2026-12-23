use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClipboardItem, Div, Entity, FocusHandle, Hsla, IntoElement, Pixels,
    SharedString, TestSupportExt, Window, div,
};

use super::{Fault, Mend, report};
use crate::cockpit::Cockpit;
use crate::emblem::emblem;
use crate::page::Leaf;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, press, radius, size, space};
use crate::trouble::report::Versions;
use crate::widgets::mono;
use crate::words::Words as _;
use crate::{fill, ids};

const DETAILS: &str = "Details";
const HIDE: &str = "Hide details";
const COPY: &str = "Copy details";
const COPIED: &str = "Details copied, without paths and names";
const COPIED_KEY: &str = "details-copied";

fn sign(place: &'static str, fault: &Fault, line: Pixels, cx: &App) -> AnyElement {
    let ink = match fault.waits {
        true => fill::waiting(cx),
        false => cx.theme().muted_foreground,
    };
    drawn_sign(place, fault, line, ink)
}

pub(crate) fn sign_in_a_list(place: &'static str, fault: &Fault, cx: &App) -> AnyElement {
    drawn_sign(place, fault, size::ICON, cx.theme().foreground)
}

fn drawn_sign(place: &'static str, fault: &Fault, line: Pixels, ink: Hsla) -> AnyElement {
    emblem(
        ids::fault_sign(place),
        fault.sign,
        fault.told.headline.clone(),
        line,
        ink,
    )
    .test_support()
    .into_any_element()
}

#[derive(IntoElement)]
pub(crate) struct Notice {
    place: &'static str,
    fault: Fault,
    cockpit: Entity<Cockpit>,
    sign_stands_beside: bool,
    yields: bool,
    focus: Option<FocusHandle>,
    extra: Option<AnyElement>,
}

impl Notice {
    pub(crate) fn new(place: &'static str, fault: Fault, cockpit: &Entity<Cockpit>) -> Self {
        Self {
            place,
            fault,
            cockpit: cockpit.clone(),
            sign_stands_beside: false,
            yields: false,
            focus: None,
            extra: None,
        }
    }

    pub(crate) fn on_a_page(
        place: &'static str,
        fault: Fault,
        cockpit: &Entity<Cockpit>,
        leaf: Leaf,
        cx: &App,
    ) -> Div {
        let beside = leaf
            .annotated()
            .then(|| div().child(sign(place, &fault, size::LIVING_LINE, cx)));
        let mut notice = Self::new(place, fault, cockpit);
        notice.sign_stands_beside = beside.is_some();
        leaf.row(beside, notice).pt(space::S6)
    }

    pub(crate) fn yields_to_another_button(mut self) -> Self {
        self.yields = true;
        self
    }

    pub(crate) fn focused_by(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub(crate) fn closed_by(mut self, extra: impl IntoElement) -> Self {
        self.extra = Some(extra.into_any_element());
        self
    }

    fn mends(&self, mend: &Mend, button: Button) -> Button {
        let (mend, cockpit) = (mend.clone(), self.cockpit.clone());
        button
            .label(mend.label())
            .on_click(move |_, window, cx| mend.run(&cockpit, window, cx))
    }
}

impl RenderOnce for Notice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let place = self.place;
        let opened = window.use_keyed_state(ids::fault(place), cx, |_, _| None::<&'static str>);
        let is_open = *opened.read(cx) == Some(self.fault.name);
        let (ink, quiet): (Hsla, Hsla) = (cx.theme().foreground, cx.theme().muted_foreground);
        let main = self.fault.main.as_ref().map(|mend| {
            let button = Button::new(ids::fault_main(place))
                .when_some(self.focus.as_ref(), |button, focus| {
                    button.track_focus(focus)
                });
            let button = self.mends(mend, button);
            match self.yields {
                true => button.offered(ink, cx),
                false => button.commit(false, cx),
            }
        });
        let also = self.fault.also.as_ref().map(|mend| {
            self.mends(mend, Button::new(ids::fault_also(place)))
                .word(ink, cx)
        });
        let name = self.fault.name;
        let details = self.fault.raw.is_some().then(|| {
            let opened = opened.clone();
            Button::new(ids::fault_details(place))
                .label(if is_open { HIDE } else { DETAILS })
                .word(quiet, cx)
                .on_click(move |_, _, cx| {
                    opened.update(cx, |opened, cx| {
                        *opened = opened.is_none_or(|open| open != name).then_some(name);
                        cx.notify();
                    });
                })
        });
        let raw = self.fault.raw.clone().filter(|_| is_open);
        let copy = raw.is_some().then(|| {
            let (fault, cockpit) = (self.fault.clone(), self.cockpit.clone());
            Button::new(ids::fault_copy(place))
                .label(COPY)
                .word(quiet, cx)
                .on_click(move |_, window, cx| copy(&fault, &cockpit, window, cx))
        });
        let starts_with_a_word = main.is_none();
        let answers: Vec<Button> = [main, also, details, copy].into_iter().flatten().collect();
        let sign =
            (!self.sign_stands_beside).then(|| sign(place, &self.fault, size::LIVING_LINE, cx));
        let headline = SharedString::from(self.fault.told.headline);
        let words = v_flex()
            .w_full()
            .min_w_0()
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S2)
                    .children(sign)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .type_living()
                            .font_medium()
                            .child(headline),
                    )
                    .children(self.extra),
            )
            .child(
                div()
                    .type_body()
                    .text_color(quiet)
                    .child(SharedString::from(self.fault.told.advice)),
            );
        v_flex()
            .id(ids::fault(place))
            .w_full()
            .gap(space::S3)
            .child(words)
            .children(raw.map(|raw| spelled(place, raw, cx)))
            .when(!answers.is_empty(), |body| {
                body.child(
                    h_flex()
                        .w_full()
                        .when(starts_with_a_word, |row| row.ml(-press::PAD))
                        .flex_wrap()
                        .gap(space::S1)
                        .children(answers),
                )
            })
            .test_support()
    }
}

fn spelled(place: &'static str, raw: String, cx: &App) -> AnyElement {
    div()
        .id(ids::fault_raw(place))
        .w_full()
        .max_h(size::ASKED_LEAST)
        .overflow_y_scroll()
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .px(space::S4)
        .py(space::S3)
        .child(
            mono(raw, cx)
                .w_full()
                .text_color(cx.theme().muted_foreground),
        )
        .test_support()
        .into_any_element()
}

fn copy(fault: &Fault, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let claude = cockpit
        .read(cx)
        .terminals()
        .read(cx)
        .claude_version()
        .map(|version| version.to_string());
    let (name, raw) = (fault.name, fault.raw.clone().unwrap_or_default());
    let read =
        cx.background_spawn(async move { report::report(name, &raw, &Versions::read(claude)) });
    window
        .spawn(cx, async move |cx| {
            let told = read.await;
            cx.update(|window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(told));
                toasts::push(Toast::info(COPIED).key(COPIED_KEY), window, cx);
            })
            .ok();
        })
        .detach();
}
