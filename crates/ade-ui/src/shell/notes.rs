use ade_core::{AgentStatus, SessionId, VariantGroup, time};
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::{Notification, NotificationDelivery};
use gpui_kit::{Context, Window};

use super::Shell;
use crate::cockpit::{CenterView, Change, name_of};
use crate::notify::Note;
use crate::sounds::{self, Person, Sound};
use crate::toasts::{self, Toast};
use crate::variants::words::told_in_a_list;
use crate::{ids, prefs};

struct SessionNote;
struct DeniedInVain;

fn waits(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::NeedsYou | AgentStatus::GateFailed | AgentStatus::Failed
    )
}

fn of_a_variant(group: &VariantGroup, session: SessionId, message: String) -> String {
    match group.of_session(session) {
        Some(variant) => say::variants::of_one(variant.no, message),
        None => message,
    }
}

impl Shell {
    fn announce_the_variants(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let ways = view.state().ways();
        let open = ways.groups().iter().filter(|group| !group.is_decided());
        let mut told = Vec::new();
        for group in open {
            let of_the_group = SessionId::from_uuid(group.id.as_uuid());
            let face = ways.face_of(group.id);
            let Some(face) = face.filter(|it| it.agent_status != AgentStatus::NeedsYou) else {
                continue;
            };
            let line = told_in_a_list(face, view, time::now());
            let same = face.as_ref().clone().with_id(of_the_group);
            let note = self.notifier.session(&same);
            let message = line.and_then(|line| line.said());
            if let Some((note, message)) = note.zip(message) {
                told.push((face.id, Note { message, ..note }));
            }
        }
        let is_seen = |view: CenterView| matches!(view, CenterView::Variants(_));
        let is_watched = is_seen(view.view()) && window.is_window_active();
        let is_listed = view.view() == CenterView::Home || view.sidebar_shown();
        for (id, note) in told {
            if !is_watched && !is_listed {
                self.toast(&note, id, window, cx);
            }
            if !is_watched && prefs::read(cx).system_notifications {
                self.tells_the_mac(note, id, window, cx);
            }
        }
    }

    pub(super) fn announce(&mut self, change: Change, window: &mut Window, cx: &mut Context<Self>) {
        if change == Change::Ways {
            return self.announce_the_variants(window, cx);
        }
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
        let group = view.state().ways().open_one(id).cloned();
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
        let group = group.as_deref();
        let note = match group {
            None => note,
            Some(_) if session.agent_status != AgentStatus::NeedsYou => None,
            Some(group) => note.map(|note| Note {
                title: name_of(group),
                message: of_a_variant(group, id, note.message),
                ..note
            }),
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
        if !listed && !open {
            self.toast(&note, id, window, cx);
        }
        if prefs::read(cx).system_notifications {
            self.tells_the_mac(note, id, window, cx);
        }
    }

    fn tells_the_mac(
        &self,
        note: Note,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if note.urgent {
            window.request_attention();
        }
        let cockpit = self.cockpit.clone();
        let system = Notification::info(note.message)
            .id1::<SessionNote>(ids::session_note(id))
            .title(note.title)
            .delivery(NotificationDelivery::System)
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_what_waits(id, cx));
            });
        window.push_notification(system, cx);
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
