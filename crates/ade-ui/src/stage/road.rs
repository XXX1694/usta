use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ade_core::SessionId;
use gpui_kit::{Context, Task};

use super::git::{Made, made_of, on_the_road};
use super::{Stage, forge};
use crate::cockpit::Cockpit;
use crate::tokens::motion::STEP;
use crate::tokens::waits;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Place {
    Edited,
    Committed,
    Pushed,
    Checked,
    Proven,
    Merged,
}

const PLACES: [Place; 6] = [
    Place::Edited,
    Place::Committed,
    Place::Pushed,
    Place::Checked,
    Place::Proven,
    Place::Merged,
];

#[derive(Clone, Default)]
pub(super) struct Way(Arc<AtomicUsize>);

impl Way {
    pub(super) fn stands_at(&self) -> Place {
        let place = PLACES.get(self.0.load(Ordering::SeqCst));
        place.copied().unwrap_or(Place::Merged)
    }

    pub(super) fn comes_to(&self, place: Place) {
        let at = PLACES.iter().position(|known| *known == place);
        self.0.store(at.unwrap_or_default(), Ordering::SeqCst);
    }
}

#[derive(Default)]
pub(super) struct Walk {
    session: Option<SessionId>,
    pub(super) way: Way,
    made: Option<Made>,
    checks: Option<Task<()>>,
}

fn show(
    cockpit: &mut Cockpit,
    session: SessionId,
    walk: (Place, &Made),
    cx: &mut Context<Cockpit>,
) {
    let Some(known) = cockpit.state().session(session).cloned() else {
        return;
    };
    let mut view = on_the_road(&known, walk.1, walk.0 >= Place::Pushed);
    forge::has_an_address(&mut view);
    cockpit.show_git(known.project_root.clone(), view, cx);
    cockpit.look_at_the_pr_again(session);
}

impl Stage {
    pub(super) fn walks(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.walk.session = Some(session);
        self.cockpit
            .update(cx, |cockpit, _| cockpit.may_walk(session));
        let (way, cockpit) = (self.walk.way.clone(), self.cockpit.clone());
        self.walk.checks = Some(cx.spawn(async move |_, cx| {
            while way.stands_at() < Place::Merged {
                let wait = match way.stands_at() {
                    Place::Proven => STEP,
                    _ => waits::CHECKS_OF_THE_DEMO,
                };
                cx.background_executor().timer(wait).await;
                if way.stands_at() == Place::Checked {
                    way.comes_to(Place::Proven);
                    cockpit.update(cx, |cockpit, _| cockpit.look_at_the_pr_again(session));
                }
            }
            cockpit.update(cx, |cockpit, cx| cockpit.pretends_a_merge(cx));
        }));
    }

    pub(super) fn is_on_the_road(&self, session: SessionId) -> bool {
        self.walk.session == Some(session)
    }

    pub(super) fn commits_on_the_road(
        &mut self,
        session: SessionId,
        message: &str,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        let view = known.and_then(|session| cockpit.git_of(session));
        let Some(made) = view.map(|view| made_of(message, view.stat())) else {
            return;
        };
        self.walk.made = Some(made);
        self.goes_to(Place::Committed, session, cx);
    }

    pub(super) fn goes_to(&mut self, place: Place, session: SessionId, cx: &mut Context<Self>) {
        self.walk.way.comes_to(place);
        let Some(made) = self.walk.made.clone() else {
            return;
        };
        self.cockpit
            .update(cx, |cockpit, cx| show(cockpit, session, (place, &made), cx));
    }
}
