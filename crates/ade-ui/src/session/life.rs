use std::collections::HashMap;

use ade_core::{Fact, GateStatus, SessionId, TaskSession, Timeline, TracePayload};
use ade_words::Told;
use gpui_kit::{App, Entity, Window};

use super::SessionView;
use super::win::Win;
use crate::before::Judging;
use crate::berkut::{Blink, Shown, Turn};
use crate::motion::now;

#[derive(Default)]
pub(super) struct Life {
    turns: HashMap<SessionId, Turn>,
    blinks: HashMap<SessionId, Blink>,
    pub(super) wins: HashMap<SessionId, Win>,
    pub(super) proof_open: Option<SessionId>,
    pub(super) looks_open: Option<Entity<Judging>>,
}

fn passed(running: &str, all: &[&str], has_passed: impl Fn(&str) -> bool) -> f32 {
    let before = all.iter().take_while(|check| **check != running);
    if before.clone().count() == all.len() {
        return 0.0;
    }
    let passed = before.filter(|check| has_passed(check)).count();
    passed as f32 / all.len() as f32
}

fn has_passed(timeline: &Timeline, name: &str) -> bool {
    let last = timeline
        .checks()
        .rev()
        .find_map(|event| match &event.payload {
            TracePayload::Gate { check, status, .. } if check == name => Some(*status),
            _ => None,
        });
    last == Some(GateStatus::Passed)
}

impl SessionView {
    fn checks_passed(&self, session: &TaskSession, cx: &App) -> f32 {
        let doing = session.doing();
        let (Some(project), Some(Fact::Told(Told::Checking { name }))) =
            (session.project_id, doing.map(|doing| doing.act))
        else {
            return 0.0;
        };
        let cockpit = self.cockpit.read(cx);
        let Some(timeline) = cockpit.state().timeline(session.id) else {
            return 0.0;
        };
        let checks = cockpit.approved_checks(project).iter();
        let checks: Vec<&str> = checks.map(|check| check.name.as_str()).collect();
        passed(&name, &checks, |check| has_passed(timeline, check))
    }

    pub(super) fn sign_now(&mut self, session: &TaskSession, cx: &App) -> Shown {
        let (toil, done, at) = (session.toil(), self.checks_passed(session, cx), now(cx));
        let turns = self.life.turns.entry(session.id);
        let turn = turns.or_insert_with(|| Turn::new(toil, done, at));
        turn.follows(toil, done, at, cx.reduce_motion())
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
    fn only_a_check_that_passed_fills_the_head() {
        let all = ["tests", "lint", "types", "build"];
        let green = |check: &str| check != "lint";
        for (running, share) in [
            ("tests", 0.0),
            ("lint", 0.25),
            ("types", 0.25),
            ("build", 0.5),
            ("new", 0.0),
        ] {
            assert_eq!(passed(running, &all, green), share, "{running}");
        }
    }
}
