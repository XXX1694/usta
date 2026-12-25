use std::collections::HashMap;

use ade_core::{Fact, SessionId, TaskSession};
use ade_words::Told;
use gpui_kit::{App, Window};

use super::SessionView;
use super::win::Win;
use crate::berkut::{Blink, Shown, Turn};
use crate::motion::now;

#[derive(Default)]
pub(super) struct Life {
    turns: HashMap<SessionId, Turn>,
    blinks: HashMap<SessionId, Blink>,
    pub(super) wins: HashMap<SessionId, Win>,
    pub(super) proof_open: Option<SessionId>,
}

fn passed<'a>(running: &str, mut all: impl ExactSizeIterator<Item = &'a str>) -> f32 {
    let count = all.len();
    let before = all.position(|check| check == running);
    before.map_or(0.0, |before| before as f32 / count as f32)
}

impl SessionView {
    fn checks_passed(&self, session: &TaskSession, cx: &App) -> f32 {
        let doing = session.doing();
        let (Some(project), Some(Fact::Told(Told::Checking { name }))) =
            (session.project_id, doing.map(|doing| doing.act))
        else {
            return 0.0;
        };
        let checks = self.cockpit.read(cx).approved_checks(project).iter();
        passed(&name, checks.map(|check| check.name.as_str()))
    }

    pub(super) fn sign_now(&mut self, session: &TaskSession, cx: &App) -> Shown {
        let (toil, done, at) = (session.toil(), self.checks_passed(session, cx), now(cx));
        let turns = self.life.turns.entry(session.id);
        let turn = turns.or_insert_with(|| Turn::new(toil, done, at));
        turn.sees(toil, done, at);
        turn.shown(at)
    }

    pub(super) fn lid_now(&mut self, session: SessionId, window: &Window, cx: &App) -> f32 {
        let at = now(cx);
        let blinks = self.life.blinks.entry(session);
        let lid = blinks.or_insert_with(|| Blink::new(at)).lid(at);
        match lid.filter(|_| !cx.reduce_motion()) {
            Some(lid) => {
                window.request_animation_frame();
                lid
            }
            None => 0.0,
        }
    }

    pub(super) fn sign_rests(&mut self, session: SessionId) {
        self.life.turns.remove(&session);
    }

    pub(super) fn eye_rests(&mut self, session: SessionId) {
        self.life.blinks.remove(&session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_ran_before_the_running_check_has_passed() {
        let all = ["tests", "lint", "types", "build"];
        for (running, share) in [
            ("tests", 0.0),
            ("types", 0.5),
            ("build", 0.75),
            ("new", 0.0),
        ] {
            assert_eq!(passed(running, all.into_iter()), share, "{running}");
        }
    }
}
