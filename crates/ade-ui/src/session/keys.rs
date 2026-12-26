use ade_core::{AgentKind, ModelChoice, SettingKind, TaskSession};
use gpui_kit::{Context, Window};

use super::SessionView;
use super::slash;

pub fn next_after<T: PartialEq + Copy>(items: &[T], current: Option<T>) -> Option<T> {
    let at = current.and_then(|current| items.iter().position(|item| *item == current));
    match at {
        Some(at) => items.get((at + 1) % items.len()).copied(),
        None => items.first().copied(),
    }
}

impl SessionView {
    fn shown_and_ready(&self, cx: &Context<Self>) -> Option<TaskSession> {
        let cockpit = self.cockpit.read(cx);
        let id = cockpit.shown_session()?;
        let session = TaskSession::clone(cockpit.state().session(id)?);
        cockpit.send_block(cx).is_none().then_some(session)
    }

    pub fn cycle_mode(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let Some(session) = cockpit
            .shown_session()
            .and_then(|id| cockpit.state().session(id))
            .cloned()
        else {
            return;
        };
        if session.agent == AgentKind::Acp {
            return self.cycles_for_the_guest(&session, SettingKind::Mode, cx);
        }
        if session.agent != AgentKind::Claude || !cockpit.can_switch_mode(session.id, cx) {
            return;
        }
        let modes = cockpit.offered_modes(session.permission_mode);
        let Some(next) = next_after(&modes, Some(session.permission_mode)) else {
            return;
        };
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.switch_mode(session.id, next, cx);
        });
    }

    pub fn cycle_model(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.shown_and_ready(cx) else {
            return;
        };
        match session.agent {
            AgentKind::Claude => {}
            AgentKind::Acp => {
                return self.cycles_for_the_guest(&session, SettingKind::Model, cx);
            }
            AgentKind::Codex | AgentKind::Shell => return,
        }
        let current = session.model.as_deref().and_then(ModelChoice::named);
        if let Some(next) = next_after(&ModelChoice::ALL, current) {
            self.run_command(&slash::model_command(next), cx);
        }
    }

    pub fn open_effort(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown_and_ready(cx) else {
            return;
        };
        match session.agent {
            AgentKind::Acp => self.cycles_for_the_guest(&session, SettingKind::Effort, cx),
            AgentKind::Claude if !self.effort.open => self.effort_opened(true, window, cx),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_choice_wraps_and_starts_from_the_first() {
        assert_eq!(next_after(&[1, 2, 3], Some(1)), Some(2));
        assert_eq!(next_after(&[1, 2, 3], Some(3)), Some(1));
        assert_eq!(next_after(&[1, 2, 3], None), Some(1));
        assert_eq!(next_after(&[1, 2, 3], Some(9)), Some(1));
        assert_eq!(next_after::<u8>(&[], None), None);
    }
}
