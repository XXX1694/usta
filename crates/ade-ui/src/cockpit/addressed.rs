use std::sync::Arc;

use ade_core::{AgentStatus, EventId, SessionId};
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Window};

use super::{Cockpit, PanelTab};
use crate::address::{Address, Place, tells};
use crate::storage::rested;

impl Cockpit {
    pub fn address_of_the_question(&self, id: SessionId) -> Option<Address> {
        let card = self.state.timeline(id)?.awaiting_user()?.key();
        Some(Address {
            session: id,
            place: Place::Question(card),
        })
    }

    pub fn address_of_the_pr(&self, id: SessionId) -> Option<Address> {
        let pr = self.pr_of(id)?.id()?;
        Some(Address {
            session: id,
            place: Place::Pr(pr.number),
        })
    }

    pub fn follow_an_address(&mut self, link: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(address) = Address::read(link) else {
            return tells(say::links::not_known(), window, cx);
        };
        self.close_projects(cx);
        let id = address.session;
        if let Some(session) = self.known_session(id) {
            self.open_earlier(session, cx);
            return self.stands_where_it_leads(address, window, cx);
        }
        let store = self.store();
        let read = cx.background_spawn(async move { store.map(|store| store.session(id)) });
        cx.spawn_in(window, async move |this, cx| {
            let read = read.await.transpose();
            this.update_in(cx, |this, window, cx| match read.map(Option::flatten) {
                Ok(Some(session)) => {
                    this.open_earlier(Arc::new(rested(session)), cx);
                    this.stands_where_it_leads(address, window, cx);
                }
                Ok(None) => {
                    this.show_home(cx);
                    tells(say::links::no_such_session(), window, cx);
                }
                Err(error) => this.say_unread(&error, cx),
            })
            .ok();
        })
        .detach();
    }

    fn stands_where_it_leads(
        &mut self,
        address: Address,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = address.session;
        match address.place {
            Place::Session => {}
            Place::Question(card) => {
                if !self.still_waits(id, card) {
                    tells(say::links::already_answered(), window, cx);
                }
            }
            Place::Pr(number) => {
                self.show_panel(PanelTab::Changes, cx);
                let now = self.pr_of(id).and_then(|known| known.id());
                if now.is_some_and(|now| now.number != number) {
                    tells(say::links::another_pr(), window, cx);
                }
            }
        }
    }

    fn still_waits(&self, id: SessionId, card: EventId) -> bool {
        let timeline = self.state.timeline(id);
        match timeline.and_then(|timeline| timeline.event(card)) {
            Some(event) => event.awaits_user(),
            None => self
                .state
                .session(id)
                .is_some_and(|session| session.agent_status == AgentStatus::NeedsYou),
        }
    }
}
