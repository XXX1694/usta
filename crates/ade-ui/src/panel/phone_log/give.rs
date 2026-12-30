use ade_core::enclosed;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::PhoneLog;
use crate::cockpit::{Gift, Kind};
use crate::ids;
use crate::panel::services::name_of;
use crate::tokens::{Type, services, space};
use crate::words::Words as _;

fn asks(app: &str) -> String {
    format!(
        "Look at the app \"{app}\" that runs on a phone. The lines in the file are from its log. \
         Find the cause and fix it."
    )
}

impl PhoneLog {
    pub(super) fn foot(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let count = self.shown.given().len();
        let session = self.cockpit.read(cx).session_of_the_panel()?;
        let agent = name_of(session.agent).filter(|_| count > 0)?;
        let label = match self.given.is_some() {
            true => say::services::in_the_field().to_owned(),
            false => say::services::give_to(agent),
        };
        let theme = cx.theme();
        let give = Button::new(ids::PHONE_LOG_GIVE)
            .label(label)
            .offered(theme.foreground, cx)
            .on_click(cx.listener(|this, _, _, cx| this.give(cx)));
        let told = SharedString::from(say::services::lines_without_keys(count));
        let foot = h_flex()
            .id(ids::PHONE_LOG_FOOT)
            .flex_none()
            .w_full()
            .py(space::S2)
            .gap(space::S3)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(told),
            )
            .child(give)
            .test_support();
        Some(foot.into_any_element())
    }

    pub fn give(&mut self, cx: &mut Context<Self>) {
        let Some((session, source)) = self.of.clone() else {
            return;
        };
        let given = self.shown.given();
        if given.is_empty() {
            return;
        }
        let lines: Vec<String> = given.into_iter().map(|entry| entry.told()).collect();
        let app = source.app().to_owned();
        let gift = Gift {
            kind: Kind::Log,
            name: format!("log of {app}"),
            from: format!("a phone, the app \"{app}\""),
            text: lines.join("\n"),
            hold_secrets: Vec::new(),
        };
        let Some(wraps) = self.cockpit.read(cx).wrap(session, gift, cx) else {
            return;
        };
        self.given = Some(cx.spawn(async move |this, cx| {
            let wrapped = wraps.await;
            let is_there = this.update(cx, |this, cx| match wrapped {
                Ok(wrapped) => {
                    let path = wrapped.file.to_string_lossy().into_owned();
                    let draft = enclosed::enclose(&asks(&app), [path]);
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.offer_draft(session, draft, cx));
                }
                Err(error) => tracing::warn!(%error, "a phone log was not given to the agent"),
            });
            if is_there.is_err() {
                return;
            }
            let stands = cx.background_executor().timer(services::GIVEN_STANDS);
            stands.await;
            let _ = this.update(cx, |this, cx| {
                this.given = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}
