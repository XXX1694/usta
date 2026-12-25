use ade_core::{AgentKind, Guest, TaskSession, time};
use gpui_kit::SharedString;

use super::stands::{Line, Stands, sign};
use crate::cockpit::{Cockpit, Link};
use crate::trouble::guests::{acts_of_a_guest, command_for, told_of_a_guest};
use crate::trouble::{Act, Case};

pub(super) fn guest_of(session: &TaskSession) -> Option<&Guest> {
    let guest = session.guest.as_ref();
    guest.filter(|_| session.agent == AgentKind::Acp)
}

pub(super) fn stands_of(cockpit: &Cockpit, session: &TaskSession, guest: &Guest) -> Option<Stands> {
    if cockpit.has_open_card(session.id) {
        return None;
    }
    let trouble = session.trouble.as_ref()?;
    let case = Case {
        runs: cockpit.has_a_guest(session.id),
        returns: cockpit.returns(session.id),
        ..Case::default()
    };
    let now = time::now();
    let mut acts = acts_of_a_guest(trouble, now, case);
    acts.main = acts
        .main
        .filter(|act| *act != Act::SeeChanges || !cockpit.sees_the_changes(session.id));
    Some(Stands {
        told: told_of_a_guest(trouble, guest, now, case),
        acts,
        sign: sign(trouble, now),
        waits: true,
    })
}

pub(super) fn line_of(cockpit: &Cockpit, session: &TaskSession) -> Option<Line> {
    if cockpit.has_a_guest(session.id) {
        return match cockpit.agent_link(session) {
            Link::Starting | Link::Slow => Some(Line::AgentStarts),
            _ => None,
        };
    }
    if session.trouble.is_some() {
        return None;
    }
    match (cockpit.returns(session.id), session.prompt.is_empty()) {
        (true, _) => Some(Line::Ended),
        (false, true) => Some(Line::NeverBegun),
        (false, false) => Some(Line::StaysToRead),
    }
}

pub(super) fn what_to_run(session: &TaskSession) -> Option<SharedString> {
    let (trouble, guest) = (session.trouble.as_ref()?, guest_of(session)?);
    command_for(trouble, guest).map(SharedString::from)
}
