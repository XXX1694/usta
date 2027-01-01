use ade_core::{SessionId, Surface};
use ade_mcp::ScreenView;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

use super::Panel;
use crate::cockpit::surface_of;
use crate::ids;
use crate::toasts::{self, Toast};
use crate::widgets::inline_icon;
use crate::words::Words as _;

const NOTE: &str = "still";

fn only_shown(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> Option<ScreenView> {
    let viewport = panel.cockpit.read(cx).viewport(session)?;
    let mut screens = viewport.screens().into_iter();
    screens.find(|screen| screen.is_only_shown() && surface_of(screen.platform()) == Some(surface))
}

pub(super) fn button(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> Option<Button> {
    let screen = only_shown(panel, session, surface, cx)?;
    let button = Button::new(ids::PREVIEW_STILL)
        .icon(inline_icon(IconName::Camera))
        .accessibility_label(say::wired::take_a_picture())
        .tooltip(say::wired::take_a_picture())
        .word(cx.theme().muted_foreground, cx)
        .on_click(cx.listener(move |_, _, window, cx| takes(screen.clone(), window, cx)));
    Some(button)
}

fn takes(screen: ScreenView, window: &mut Window, cx: &mut Context<Panel>) {
    let taken = cx.background_spawn(async move { screen.keeps_a_still() });
    cx.spawn_in(window, async move |this, cx| {
        let Err(why) = taken.await else { return };
        this.update_in(cx, |_, window, cx| {
            let note = Toast::error(say::again(&why).into_owned())
                .title(say::wired::picture_not_taken())
                .key(NOTE);
            toasts::push(note, window, cx);
        })
        .ok();
    })
    .detach();
}
