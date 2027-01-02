use ade_devices::live::Live;
use ade_mcp::News;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, SharedString, Stateful, Task, TestSupportExt, Window, div,
};
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

use super::screen::Screen;
use crate::agent_look::sign_of;
use crate::emblem::emblem;
use crate::ids;
use crate::role::Role;
use crate::tip;
use crate::tips::{self, Tip};
use crate::tokens::cursor::size;
use crate::tokens::size::{ICON, ROW as LINE};
use crate::tokens::{Type as _, space};
use crate::widgets::dot;
use crate::words::Words as _;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Helper {
    pub(crate) agent: String,
    pub(crate) role: Role,
    pub(crate) name: String,
}

impl Screen {
    pub(crate) fn is_shared_by(&mut self, helpers: Vec<Helper>, cx: &mut Context<Self>) {
        let helpers = match helpers.len() {
            0 | 1 => Vec::new(),
            _ => helpers,
        };
        if self.line.shared_by != helpers {
            self.line.shared_by = helpers;
            cx.notify();
        }
    }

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

    pub(super) fn is_said_of_several(&self) -> bool {
        !self.line.shared_by.is_empty()
    }

    pub(super) fn holder(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        if self.live().hold().is_held() {
            let (name, whole) = match (self.is_short(), self.is_waited_for()) {
                (true, true) => (say::glass::you(), say::glass::agent_waits()),
                (true, false) => (say::glass::you(), say::glass::you_have_it()),
                (false, true) => (say::glass::agent_waits(), say::glass::agent_waits()),
                (false, false) => (say::glass::you_have_it(), say::glass::you_have_it()),
            };
            let sign = dot(cx.theme().foreground);
            return self.held_by(sign, SharedString::from(name), whole.into());
        }
        if self.is_said_of_several() {
            return match self.is_short() {
                true => self.held_by_so_many(),
                false => self.held_by_several(cx),
            };
        }
        let who = self.cursors.read(cx).who();
        let sign = self.cursors.read(cx).sign().mark(size::SIGN);
        let whole = SharedString::from(say::glass::agent_uses_it());
        match who.and_then(|who| who.kind.clone()) {
            Some(kind) => {
                let id = ids::live_button(&self.key, "role");
                let role = Role::of(&kind);
                let ink = cx.theme().muted_foreground;
                let name = Some(role.noun()).filter(|name| self.names_a_role(name, window, cx));
                let who = h_flex()
                    .gap(space::S1)
                    .child(emblem(id, role.icon(), kind, LINE.px(), ink))
                    .children(name.map(|name| {
                        div()
                            .id(ids::live_button(&self.key, "role-name"))
                            .child(name)
                            .test_support()
                    }));
                self.held_by(sign, who, whole)
            }
            None => self.held_by(sign, SharedString::from(self.agent_has_it()), whole),
        }
    }

    pub(super) fn agent_has_it(&self) -> &'static str {
        match self.is_short() {
            true => say::glass::agent(),
            false => say::glass::agent_uses_it(),
        }
    }

    fn held_by_several(&self, cx: &Context<Self>) -> AnyElement {
        let ink = cx.theme().muted_foreground;
        let helpers = self.line.shared_by.iter().enumerate().map(|(at, helper)| {
            let id = ids::live_button(&self.key, &format!("role-{at}"));
            let icon = helper.role.icon();
            h_flex()
                .flex_none()
                .h(LINE.px())
                .gap(space::S1)
                .child(sign_of(Some(helper.agent.as_str())).mark(size::SIGN))
                .child(emblem(id, icon, helper.name.clone(), LINE.px(), ink).test_support())
        });
        let said = h_flex()
            .flex_none()
            .h(LINE.px())
            .child(say::glass::agents_use_it());
        self.holding()
            .child(said)
            .children(helpers)
            .test_support()
            .into_any_element()
    }

    fn held_by_so_many(&self) -> AnyElement {
        let helpers = &self.line.shared_by;
        let names: Vec<&str> = helpers.iter().map(|helper| &*helper.name).collect();
        let whole = format!("{}: {}", say::glass::agents_use_it(), names.join(", "));
        let whole = SharedString::from(whole);
        let signs = helpers
            .iter()
            .map(|helper| sign_of(Some(helper.agent.as_str())).mark(size::SIGN));
        let signs = h_flex().gap(space::S1).children(signs);
        let id = ids::live_button(&self.key, "so-many");
        let many = SharedString::from(helpers.len().to_string());
        self.held_by(signs, div().id(id).child(many).test_support(), whole)
    }

    fn holding(&self) -> Stateful<Div> {
        h_flex()
            .id(ids::live_holder(&self.key))
            .min_w(size::SIGN)
            .h(LINE.px())
            .flex_wrap()
            .overflow_hidden()
            .gap_x(space::S2)
    }

    fn held_by(
        &self,
        sign: impl IntoElement,
        who: impl IntoElement,
        whole: SharedString,
    ) -> AnyElement {
        let sign = div()
            .id(ids::live_button(&self.key, "sign"))
            .flex()
            .flex_none()
            .h(LINE.px())
            .items_center()
            .child(sign)
            .tooltip(move |window, cx| tip::words(whole.clone()).build(window, cx));
        self.holding()
            .child(sign)
            .child(h_flex().flex_none().h(LINE.px()).child(who))
            .test_support()
            .into_any_element()
    }

    pub(super) fn room_of_the_holder(&self) -> Div {
        let sign = || div().size(size::SIGN);
        let row = h_flex().flex_none().gap(space::S2);
        if !self.is_said_of_several() {
            return row.child(sign()).child(self.agent_has_it());
        }
        if self.is_short() {
            let signs = self.line.shared_by.iter().map(|_| sign());
            let signs = h_flex().gap(space::S1).children(signs);
            return row
                .child(signs)
                .child(self.line.shared_by.len().to_string());
        }
        let helpers = self.line.shared_by.iter().map(|_| {
            h_flex()
                .gap(space::S1)
                .child(sign())
                .child(div().size(ICON))
        });
        row.child(say::glass::agents_use_it()).children(helpers)
    }

    pub(super) fn take_over(&self, cx: &Context<Self>) -> Option<Button> {
        if !self.takes_a_hand() {
            return None;
        }
        let held = self.live().hold().is_held();
        let (label, note) = if held {
            (say::glass::give_back(), say::glass::agent_goes_on())
        } else {
            (say::glass::take_over(), say::glass::agent_waits_while_you())
        };
        let button = Button::new(ids::live_button(&self.key, "hold"))
            .label(label)
            .type_meta()
            .tooltip(note)
            .on_click(cx.listener(move |this, _, _, cx| {
                let hold = this.live().hold();
                if held {
                    hold.give_back();
                } else {
                    tips::followed(Tip::TouchTheScreen, cx);
                    hold.take_over();
                }
            }));
        Some(match held {
            true => button.offered(cx.theme().foreground, cx),
            false => button.word(cx.theme().foreground, cx),
        })
    }
}
