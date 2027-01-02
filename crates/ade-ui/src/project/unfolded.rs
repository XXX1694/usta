use std::sync::Arc;

use ade_core::{ProjectId, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Role, SharedString, Stateful, TestSupportExt, Window, div,
};

use super::ProjectView;
use crate::cockpit::{Cockpit, SlotRow};
use crate::focus::Keyboard as _;
use crate::format::home_path;
use crate::motion::{Reveal, Toggles};
use crate::signal::known;
use crate::tokens::{Type, press, radius, space};
use crate::widgets::{ROW_GROUP, inline_icon, mono};
use crate::words::Words as _;
use crate::{fill, ids};

type Place = (ProjectId, u8);

#[derive(Default)]
pub(super) struct Unfolded {
    open: Option<Place>,
    turned: Toggles<Place>,
}

fn holder(cockpit: &Cockpit, row: &SlotRow) -> Option<Arc<TaskSession>> {
    let holder = row.slot.holder.as_deref()?;
    let mut sessions = cockpit.state().sessions().iter();
    let session = sessions.find(|session| session.id.to_string() == holder);
    session.cloned()
}

fn lines(cockpit: &Cockpit, row: &SlotRow, cx: &App) -> Div {
    let session = holder(cockpit, row);
    let now = session.and_then(|session| known(&session, cockpit, time::now()).said());
    let now = now.map(|now| {
        let now = SharedString::from(now);
        div()
            .truncate()
            .type_meta()
            .text_color(cx.theme().foreground)
            .child(now.clone())
            .test_text(now)
    });
    let folder = mono(home_path(&row.slot.path), cx)
        .truncate()
        .text_color(cx.theme().muted_foreground);
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S1)
        .children(now)
        .child(folder)
}

impl ProjectView {
    fn unfolds(&mut self, place: Place, by_a_key: bool, cx: &mut Context<Self>) {
        let was = self.copies.open;
        let is_open = was != Some(place);
        self.copies.open = is_open.then_some(place);
        if by_a_key {
            self.copies.turned = Toggles::default();
        } else {
            for turned in was.into_iter().chain([place]) {
                let is_open = self.copies.open == Some(turned);
                self.copies.turned.turn(turned, is_open, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn opens_the_copy(
        &self,
        place: Place,
        (name, words): (String, Div),
        cx: &Context<Self>,
    ) -> AnyElement {
        let is_open = self.copies.open == Some(place);
        let chevron = inline_icon(match is_open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        });
        let chevron = div()
            .flex_none()
            .text_color(fill::idle(cx))
            .when(!is_open, |sign| {
                sign.invisible()
                    .group_hover(ROW_GROUP, |sign| sign.visible())
            })
            .child(chevron);
        let hover = fill::hover(cx);
        h_flex()
            .id(ids::worktree_opens(place.1))
            .group(ROW_GROUP)
            .role(Role::Button)
            .aria_label(SharedString::from(name))
            .aria_expanded(is_open)
            .flex_1()
            .min_w_0()
            .mx(-space::S2)
            .px(space::S2)
            .py(space::S1)
            .gap(space::S2)
            .rounded(radius::MD)
            .cursor_pointer()
            .hover(move |row| row.bg(hover))
            .keyboard_stop(cx)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.unfolds(place, window.last_input_was_keyboard(), cx);
            }))
            .child(words)
            .child(chevron)
            .test_support()
            .into_any_element()
    }

    pub(super) fn told_of_the_copy(
        &self,
        place: Place,
        row: &SlotRow,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let id = ids::worktree_told(place.1);
        let is_open = self.copies.open == Some(place);
        let since = self.copies.turned.since(place);
        let reveal = Reveal::new(&id, is_open, since, window, cx);
        if !reveal.shown() {
            return None;
        }
        let cockpit = self.cockpit.read(cx);
        let session = holder(cockpit, row).map(|session| session.id);
        let ink = cx.theme().foreground;
        let opens = session.map(|session| {
            Button::new(ids::worktree_session(place.1))
                .label(say::home::open_the_chat())
                .word(ink, cx)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.open_session(session, cx));
                }))
        });
        let path = row.slot.path.clone();
        let shows = Button::new(ids::worktree_folder(place.1))
            .label(say::common::show_in_finder())
            .word(ink, cx)
            .on_click(move |_, _, cx| cx.reveal_path(&path));
        let acts = h_flex()
            .flex_none()
            .mr(-press::PAD)
            .children(opens)
            .child(shows);
        let body = h_flex()
            .id(id)
            .w_full()
            .pt(space::S1)
            .pb(space::S3)
            .gap(space::S4)
            .child(lines(cockpit, row, cx))
            .child(acts)
            .test_support();
        Some(reveal.wrap(body))
    }
}

pub(super) fn whole(row: &SlotRow, head: Div, told: Option<AnyElement>) -> Stateful<Div> {
    v_flex()
        .id(ids::worktree(row.slot.index))
        .w_full()
        .child(head)
        .children(told)
}
