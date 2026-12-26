use ade_devices::live::Live;
use ade_mcp::News;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, Task, TestSupportExt, div};
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

use super::screen::Screen;
use crate::emblem::emblem;
use crate::ids;
use crate::role::Role;
use crate::tips::{self, Tip};
use crate::tokens::cursor::size;
use crate::tokens::size::ROW as LINE;
use crate::tokens::space;
use crate::widgets::{dot, row_icon};
use crate::words::Words as _;

impl Screen {
    pub(super) fn hear_who_holds(live: &Live, cx: &mut Context<Self>) -> Task<()> {
        let hold = live.hold().clone();
        let mut holding = hold.holding();
        cx.spawn(async move |this, cx| {
            loop {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
                let changed = match hold.time_left() {
                    None => holding.changed().await,
                    Some(left) => {
                        let quiet = cx.background_executor().timer(left);
                        tokio::select! {
                            changed = holding.changed() => changed,
                            () = quiet => Ok(()),
                        }
                    }
                };
                if changed.is_err() {
                    return;
                }
            }
        })
    }

    pub fn hear_agents(&mut self, id: &str, mut news: Receiver<News>, cx: &mut Context<Self>) {
        let cursors = self.cursors.downgrade();
        self.cursors
            .update(cx, |cursors, _| cursors.belong_to(id.to_owned()));
        let told = cx.spawn(async move |_, cx| {
            loop {
                let heard = match news.recv().await {
                    Ok(news) => cursors.update(cx, |cursors, cx| cursors.hear(news, cx)),
                    Err(RecvError::Lagged(_)) => {
                        cursors.update(cx, |cursors, cx| cursors.forget(cx))
                    }
                    Err(RecvError::Closed) => return,
                };
                if heard.is_err() {
                    return;
                }
            }
        });
        self.follow_the_agents(told, cx);
    }

    pub fn is_waited_for(&self) -> bool {
        let hold = self.live().hold();
        hold.is_held() && hold.holding().borrow().waiting > 0
    }

    pub(super) fn holder(&self, cx: &Context<Self>) -> AnyElement {
        if self.live().hold().is_held() {
            let name = match (self.is_narrow(), self.is_waited_for()) {
                (true, _) => say::glass::you(),
                (false, true) => say::glass::agent_waits(),
                (false, false) => say::glass::you_have_it(),
            };
            return self.held_by(dot(cx.theme().foreground), SharedString::from(name));
        }
        let who = self.cursors.read(cx).who();
        let sign = self.cursors.read(cx).sign().mark(size::SIGN);
        match who.and_then(|who| who.kind.clone()) {
            Some(kind) => {
                let id = ids::live_button(&self.key, "role");
                let icon = Role::of(&kind).icon();
                let ink = cx.theme().muted_foreground;
                self.held_by(sign, emblem(id, icon, kind, LINE.px(), ink))
            }
            None => self.held_by(sign, SharedString::from(self.agent_has_it())),
        }
    }

    pub(super) fn agent_has_it(&self) -> &'static str {
        match self.is_narrow() {
            true => say::glass::agent(),
            false => say::glass::agent_uses_it(),
        }
    }

    fn held_by(&self, sign: impl IntoElement, who: impl IntoElement) -> AnyElement {
        h_flex()
            .id(ids::live_holder(&self.key))
            .min_w_0()
            .gap(space::S2)
            .child(sign)
            .child(div().min_w_0().truncate().child(who))
            .test_support()
            .into_any_element()
    }

    pub(super) fn take_over(&self, cx: &Context<Self>) -> Option<Button> {
        if !self.can_be_touched() {
            return None;
        }
        let held = self.live().hold().is_held();
        let (label, note) = if held {
            (say::glass::give_back(), say::glass::agent_goes_on())
        } else {
            (
                say::glass::take_over(),
                say::glass::take_over_and_it_waits(),
            )
        };
        let button = Button::new(ids::live_button(&self.key, "hold"))
            .accessibility_label(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                let hold = this.live().hold();
                if held {
                    hold.give_back();
                } else {
                    tips::followed(Tip::TouchTheScreen, cx);
                    hold.take_over();
                }
            }));
        Some(if held {
            let button = button.xsmall().label(label).tooltip(note);
            button.offered(cx.theme().foreground, cx)
        } else {
            button.ghost().icon(row_icon(IconName::Hand)).tooltip(note)
        })
    }
}
