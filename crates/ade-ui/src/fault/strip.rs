use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, TestSupportExt, div};

use super::face::sign;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;

pub(crate) fn strip(cockpit: &Entity<Cockpit>, cx: &App) -> Option<AnyElement> {
    let fault = cockpit.read(cx).fault_of_the_app(cx)?;
    let can_go = !fault.waits;
    let act = fault.main.clone().map(|mend| {
        let cockpit = cockpit.clone();
        Button::new(ids::fault_main(ids::STRIP))
            .label(mend.label())
            .offered(cx.theme().foreground, cx)
            .on_click(move |_, window, cx| mend.run(&cockpit, window, cx))
    });
    let close = can_go.then(|| {
        let (cockpit, name) = (cockpit.clone(), fault.name);
        Button::new(ids::STRIP_CLOSE)
            .ghost()
            .icon(IconName::X)
            .text_color(cx.theme().muted_foreground)
            .tooltip(say::fault::dismiss())
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.put_away(name, cx));
            })
    });
    let advice = SharedString::from(fault.advice().to_owned());
    let whole = match fault.details() {
        Some(raw) => SharedString::from(format!("{advice}\n{raw}")),
        None => advice.clone(),
    };
    Some(
        h_flex()
            .id(ids::fault(ids::STRIP))
            .flex_none()
            .w_full()
            .h(size::HEAD)
            .justify_center()
            .gap(space::S3)
            .px(space::S5)
            .border_t_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(sign(ids::STRIP, &fault, size::TITLE_LINE.px(), cx))
            .child(
                div()
                    .flex_none()
                    .type_body()
                    .font_medium()
                    .child(SharedString::from(fault.headline().to_owned())),
            )
            .child(
                div()
                    .id(ids::STRIP_ADVICE)
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .text_color(cx.theme().muted_foreground)
                    .tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx))
                    .child(advice),
            )
            .children(act.map(|act| act.flex_none()))
            .children(close)
            .test_support()
            .into_any_element(),
    )
}
