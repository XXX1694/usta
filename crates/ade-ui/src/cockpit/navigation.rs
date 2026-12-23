use ade_core::SessionId;
use gpui_kit::Context;

use super::{CenterView, Cockpit, HomeKey, sidebar_groups};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelTab {
    #[default]
    Changes,
    Preview,
    Terminal,
}

impl PanelTab {
    pub const ALL: [PanelTab; 3] = [PanelTab::Changes, PanelTab::Preview, PanelTab::Terminal];

    pub fn label(self) -> &'static str {
        match self {
            PanelTab::Changes => "Changes",
            PanelTab::Preview => "Preview",
            PanelTab::Terminal => "Terminal",
        }
    }
}

impl Cockpit {
    pub fn show_home(&mut self, cx: &mut Context<Self>) {
        if self.view != CenterView::Home {
            self.view = CenterView::Home;
            self.keep_looking(cx);
            self.look_at_the_ground(cx);
            cx.notify();
        }
    }

    pub fn open_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.state.session(id).is_none() {
            return;
        }
        if self.selected.replace(id) != Some(id) {
            self.terminal_maximized = false;
        }
        self.view = CenterView::Session;
        self.load_history(id, cx);
        self.look_at_the_ground(cx);
        self.follow_git(&[], cx);
        self.review_its_worktree(id, cx);
        cx.notify();
    }

    pub fn show_settings(&mut self, cx: &mut Context<Self>) {
        if self.view != CenterView::Settings {
            self.view = CenterView::Settings;
            cx.notify();
        }
    }

    pub fn listed_sessions(&self) -> Vec<SessionId> {
        let mut listed = Vec::new();
        for group in sidebar_groups(&self.state, &self.pinned, "") {
            for session in group.sessions {
                if !listed.contains(&session.id) {
                    listed.push(session.id);
                }
            }
        }
        listed
    }

    pub fn open_listed(&mut self, place: usize, cx: &mut Context<Self>) {
        if let Some(id) = self.listed_sessions().get(place).copied() {
            self.open_session(id, cx);
        }
    }

    pub fn step_session(&mut self, by: isize, cx: &mut Context<Self>) {
        let listed = self.listed_sessions();
        if let Some(next) = stepped(&listed, self.shown_session(), by) {
            self.open_session(next, cx);
        }
    }

    pub fn open_next_pending(&mut self, cx: &mut Context<Self>) {
        let listed = self.listed_sessions();
        let in_group = |key: HomeKey| -> Vec<SessionId> {
            listed
                .iter()
                .copied()
                .filter(|id| {
                    self.state
                        .session(*id)
                        .is_some_and(|session| HomeKey::of(session) == key)
                })
                .collect()
        };
        let cut_off = self
            .state
            .cut_off()
            .filter(|session| HomeKey::of(session) == HomeKey::NeedsYou)
            .map(|session| session.id);
        let mut waiting = in_group(HomeKey::NeedsYou);
        waiting.extend(
            cut_off
                .filter(|id| !listed.contains(id))
                .collect::<Vec<_>>(),
        );
        if waiting.is_empty() {
            waiting = in_group(HomeKey::Review);
        }
        let after = self
            .shown_session()
            .and_then(|shown| listed.iter().position(|id| *id == shown));
        let next = waiting
            .iter()
            .copied()
            .find(|id| listed.iter().position(|known| known == id) > after)
            .or_else(|| waiting.first().copied());
        if let Some(next) = next {
            self.open_session(next, cx);
        }
    }

    pub fn shown_session(&self) -> Option<SessionId> {
        self.selected.filter(|_| self.view == CenterView::Session)
    }
}

fn stepped(listed: &[SessionId], from: Option<SessionId>, by: isize) -> Option<SessionId> {
    let count = isize::try_from(listed.len())
        .ok()
        .filter(|count| *count > 0)?;
    let at = from.and_then(|from| listed.iter().position(|id| *id == from));
    let next = match at.and_then(|at| isize::try_from(at).ok()) {
        Some(at) => (at + by).rem_euclid(count),
        None if by < 0 => count - 1,
        None => 0,
    };
    listed.get(usize::try_from(next).ok()?).copied()
}
