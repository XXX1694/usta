use ade_core::{AgentStatus, SessionId};
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::{Notification, NotificationDelivery};
use gpui_kit::{Context, Window};

use super::Shell;
use crate::cockpit::{CenterView, Change};
use crate::notify::Note;
use crate::sounds::{self, Person, Sound};
use crate::toasts::{self, Toast};
use crate::{ids, prefs};

struct SessionNote;
struct DeniedInVain;

fn waits(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::NeedsYou | AgentStatus::GateFailed | AgentStatus::Failed
    )
}

impl Shell {
    pub(super) fn announce(&mut self, change: Change, window: &mut Window, cx: &mut Context<Self>) {
        let id = match change {
            Change::Session(id) | Change::PrNeedsYou(id) => id,
            Change::SessionRemoved(id) => {
                toasts::dismiss_key(&toasts::of_session(id), cx);
                return self.notifier.forget(id);
            }
            Change::RanAllTheSame(id) => return self.tells_what_ran_all_the_same(id, window, cx),
            _ => return,
        };
        let view = self.cockpit.read(cx);
        let Some(session) = view.state().session(id).cloned() else {
            return;
        };
        let open = view.is_in_sight(id);
        let watching = open && window.is_window_active();
        let listed = view.view() == CenterView::Home || view.sidebar_shown();
        let of_the_pr = matches!(change, Change::PrNeedsYou(_));
        let told = view.pr_told(id).filter(|_| of_the_pr);
        if !waits(session.agent_status) && !of_the_pr {
            toasts::dismiss_question(id, cx);
        }
        let note = match told {
            Some((_, message)) => Some(Note {
                title: session.shown_title().to_owned(),
                message,
                urgent: true,
            }),
            None if of_the_pr => None,
            None => self.notifier.session(&session),
        };
        let Some(note) = note else {
            return;
        };
        if watching {
            return;
        }
        let status = match of_the_pr {
            true => AgentStatus::NeedsYou,
            false => session.agent_status,
        };
        if let Some(sound) = Sound::of(status, note.urgent) {
            let person = match window.is_window_active() {
                true => Person::Here,
                false => Person::Away,
            };
            sounds::ring(sound, person, cx);
        }
        let cockpit = self.cockpit.clone();
        if !listed && !open {
            self.toast(&note, id, window, cx);
        }
        if prefs::read(cx).system_notifications {
            if note.urgent {
                window.request_attention();
            }
            let system = Notification::info(note.message)
                .id1::<SessionNote>(ids::session_note(id))
                .title(note.title)
                .delivery(NotificationDelivery::System)
                .on_click(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| cockpit.open_what_waits(id, cx));
                });
            window.push_notification(system, cx);
        }
    }

    fn tells_what_ran_all_the_same(
        &self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.cockpit.read(cx).state().session(id).cloned();
        let Some(session) = session.filter(|_| prefs::read(cx).system_notifications) else {
            return;
        };
        window.request_attention();
        let cockpit = self.cockpit.clone();
        let system = Notification::info(say::phone::ran_all_the_same())
            .id1::<DeniedInVain>(ids::session_note(id))
            .title(session.shown_title().to_owned())
            .delivery(NotificationDelivery::System)
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
            });
        window.push_notification(system, cx);
    }

    pub(super) fn drop_toasts_of_the_open_session(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let in_sight = [view.shown_session(), view.beside_shown()];
        for open in in_sight.into_iter().flatten() {
            toasts::dismiss_key(&toasts::of_session(open), cx);
        }
    }

    fn toast(&self, note: &Note, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let opener = self.cockpit.clone();
        let toast = if note.urgent {
            Toast::warning(note.message.clone())
        } else {
            Toast::info(note.message.clone())
        };
        toasts::push(
            toast
                .about_session(id, note.urgent)
                .title(note.title.clone())
                .on_click(move |_, cx| {
                    opener.update(cx, |cockpit, cx| cockpit.open_what_waits(id, cx));
                }),
            window,
            cx,
        );
    }
}
