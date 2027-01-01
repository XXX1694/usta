use ade_core::SessionId;
use ade_devices::phones::Roll;
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, is_an_iphone};

impl Cockpit {
    pub(super) fn shows_an_iphone(
        &mut self,
        session: SessionId,
        phone: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(toolbox) = self.devices.toolbox.clone() else {
            return;
        };
        toolbox.open_the_way_to_a_phone(session, phone);
        let is_there = self.stands_on_screen(session, phone).is_some();
        if is_there || !self.wired.seeks.insert(session) {
            return;
        }
        let device = phone.to_owned();
        let coming = cx.background_spawn(async move { toolbox.hand_over(session, &device) });
        let phone = phone.to_owned();
        cx.spawn(async move |this, cx| {
            let come = coming.await;
            this.update(cx, |this, cx| {
                this.wired.seeks.remove(&session);
                this.has_come(session, &phone, come, cx);
            })
            .ok();
        })
        .detach();
    }

    fn has_come(
        &mut self,
        session: SessionId,
        phone: &str,
        come: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        let chosen = self.chosen_device(session, cx);
        let chosen = chosen.map(|on| on.device.clone());
        if chosen.as_deref() != Some(phone) {
            if let Some(toolbox) = self.devices.toolbox.clone() {
                let phone = phone.to_owned();
                cx.background_spawn(async move { toolbox.take_the_phone_back(&[session], &phone) })
                    .detach();
            }
            let another = self.chosen_device(session, cx);
            let another = another.filter(|on| is_an_iphone(on));
            if let Some(device) = another.map(|on| on.device.clone()) {
                self.shows_an_iphone(session, &device, cx);
            }
            return;
        }
        match come {
            Ok(()) => {
                self.wired.unseen.remove(&session);
                self.watch_devices(session, cx);
            }
            Err(why) => {
                tracing::info!(why, "an iphone shows no screen");
                self.wired.unseen.insert(session, why);
            }
        }
        cx.notify();
    }

    pub(super) fn looks_again_for_iphones(&mut self, before: &Roll, cx: &mut Context<Self>) {
        let waiting = self.wired.unseen.keys().copied();
        let changed = waiting.filter_map(|session| {
            let phone = &self.chosen_device(session, cx)?.device;
            let has_changed = before.find(phone) != self.wired.roll.find(phone);
            has_changed.then(|| (session, phone.clone()))
        });
        for (session, phone) in changed.collect::<Vec<_>>() {
            self.shows_an_iphone(session, &phone, cx);
        }
    }

    pub fn why_no_picture(&self, session: SessionId) -> Option<&str> {
        self.wired.unseen.get(&session).map(String::as_str)
    }
}
