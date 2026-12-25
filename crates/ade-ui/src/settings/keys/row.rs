use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, Context, Role, SharedString, TestSupportExt, Window,
    div, transparent_black,
};

use super::{Asked, KeysList};
use crate::focus::Keyboard as _;
use crate::key_caps::caps;
use crate::motion::entering;
use crate::shortcuts::{Command, Layout, shown, titled};
use crate::tokens::{Type, ease_out, motion, press, radius, size, space};
use crate::widgets::{ROW_GROUP, dot};
use crate::words::Words as _;
use crate::{fill, ids};

impl KeysList {
    fn keys(
        &self,
        command: &Command,
        layout: &Layout,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let (name, quiet, ring) = (command.name(), theme.muted_foreground, theme.ring);
        let hover = fill::hover(cx);
        let is_asked = self.records == Some(name);
        let key = match &self.asked {
            Asked::ToMove(key, _) | Asked::Refused(key, _) if is_asked => Some(key),
            Asked::ForKeys if is_asked => None,
            _ => layout.first_key(name),
        };
        let text = key.map(shown);
        let spoken = match (&text, is_asked) {
            (_, true) => say::keys::press_new().to_owned(),
            (Some(text), false) => text.clone(),
            (None, false) => say::keys::none().to_owned(),
        };
        let said = div().type_meta().text_color(quiet);
        let face = match text {
            Some(text) => caps(&text, cx).into_any_element(),
            None if is_asked => said.child(say::keys::press_new()).into_any_element(),
            None => said.child(say::keys::none()).into_any_element(),
        };
        let chip = h_flex()
            .id(ids::keys_of(name))
            .relative()
            .flex_none()
            .h(size::ROW_SM)
            .mr(-space::S2)
            .px(space::S2)
            .rounded(radius::MD)
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .hover(move |chip| chip.bg(hover))
            .role(Role::Button)
            .aria_label(say::keys::named(command.label, spoken))
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .when(is_asked, |chip| chip.border_color(ring))
            .on_click(cx.listener(move |list, _, window, cx| list.begin(name, window, cx)))
            .child(face);
        let near = self.walk.is_here(name) && self.walk.is_focused(window);
        let chip = chip.when(near, |chip| chip.child(self.walk.sight_in(&self.scroll)));
        self.walk.stop(name, chip.test_support()).into_any_element()
    }

    fn usual(&self, command: &Command, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let name = command.name();
        let is_near = self.walk.is_here(name) && self.walk.holds(window, cx);
        let back = Button::new(ids::usual_keys_of(name))
            .label(say::keys::usual())
            .word(cx.theme().muted_foreground, cx)
            .accessibility_label(say::keys::usual_of(command.label))
            .tab_stop(is_near)
            .on_click(cx.listener(move |list, _, _, cx| list.restores(name, cx)));
        div()
            .flex_none()
            .when(!is_near, |back| {
                back.invisible()
                    .group_hover(ROW_GROUP, |back| back.visible())
            })
            .child(back)
    }

    fn told(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let quiet = cx.theme().muted_foreground;
        let line = h_flex()
            .id(ids::KEYS_TOLD)
            .w_full()
            .flex_wrap()
            .justify_end()
            .gap(space::S2)
            .pb(space::S2)
            .type_meta()
            .text_color(quiet)
            .role(Role::Status);
        let line = match &self.asked {
            Asked::Nothing | Asked::ForKeys => return None,
            Asked::Refused(key, refusal) => line.child(refusal.said(key)),
            Asked::ToMove(key, owner) => {
                let moves = Button::new(ids::KEYS_MOVE)
                    .label(say::keys::move_here())
                    .word(cx.theme().foreground, cx)
                    .on_click(cx.listener(|list, _, _, cx| list.moves(cx)));
                let stops = Button::new(ids::KEYS_CANCEL)
                    .label(say::common::cancel())
                    .word(quiet, cx)
                    .mr(-press::PAD)
                    .on_click(cx.listener(|list, _, _, cx| list.rest(cx)));
                line.child(say::keys::belongs_to(shown(key), titled(owner)))
                    .child(h_flex().flex_none().child(moves).child(stops))
            }
        };
        Some(entering(line.test_support(), ids::KEYS_TOLD.into(), cx))
    }

    fn lit(&self, name: &str, row: impl IntoElement, cx: &Context<Self>) -> AnyElement {
        let turn = self.lost.filter(|(lost, _)| *lost == name);
        let Some((_, turn)) = turn.filter(|_| !cx.reduce_motion()) else {
            return row.into_any_element();
        };
        let ground = fill::pressed(cx);
        let fades = Animation::new(motion::SECOND).with_easing(ease_out);
        let row = div().w_full().child(row);
        row.with_animation(ids::keys_lost(name, turn), fades, move |row, at| {
            row.bg(ground.opacity(1. - at))
        })
        .into_any_element()
    }

    pub(super) fn row(
        &self,
        command: &Command,
        layout: &Layout,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let name = command.name();
        let theme = cx.theme();
        let is_changed = layout.is_changed(name);
        let keys = match layout.is_movable(name) {
            true => self.keys(command, layout, window, cx),
            false => {
                let kept = layout.kept_key(name).map(|key| caps(&shown(&key), cx));
                h_flex().flex_none().children(kept).into_any_element()
            }
        };
        let label: SharedString = command.label.into();
        let line = h_flex()
            .w_full()
            .min_h(size::ROW_LG)
            .gap(space::S3)
            .when(is_changed, |line| {
                line.child(dot(theme.muted_foreground).size(space::S1))
            })
            .child(div().flex_1().min_w_0().truncate().type_body().child(label))
            .when(is_changed, |line| {
                line.child(self.usual(command, window, cx))
            })
            .child(keys);
        let told = self.told(cx).filter(|_| self.records == Some(name));
        let row = v_flex()
            .id(ids::keys_row(name))
            .group(ROW_GROUP)
            .w_full()
            .border_b_1()
            .border_color(theme.border)
            .child(line)
            .children(told)
            .test_support();
        self.lit(name, row, cx)
    }
}
