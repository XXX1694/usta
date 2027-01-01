use ade_core::week::Opened;
use ade_core::{ProjectId, SessionId, VariantGroupId};
use ade_words as say;
use gpui_kit::{App, Context, FocusHandle};

use super::{Cockpit, HomeKey};
use crate::closed::Part;
use crate::demo;
use crate::look::shelf;
pub use crate::settings::chapters::{Chapter, Lead};
use crate::tips::{self, Tip};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CenterView {
    #[default]
    Home,
    Session,
    Project(ProjectId),
    Board,
    Variants(VariantGroupId),
    Code,
    Settings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelTab {
    #[default]
    Changes,
    Preview,
    Terminal,
    Team,
    Chat,
    Commits,
    Files,
}

impl PanelTab {
    pub const ALL: [PanelTab; 6] = [
        PanelTab::Changes,
        PanelTab::Preview,
        PanelTab::Terminal,
        PanelTab::Team,
        PanelTab::Commits,
        PanelTab::Files,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PanelTab::Changes => say::cockpit::changes(),
            PanelTab::Preview => say::cockpit::preview(),
            PanelTab::Terminal => say::cockpit::terminal(),
            PanelTab::Team => say::cockpit::team(),
            PanelTab::Chat => say::code::chat(),
            PanelTab::Commits => say::commands::commits(),
            PanelTab::Files => say::code::files(),
        }
    }

    pub fn opened(self) -> Option<Opened> {
        match self {
            PanelTab::Changes => Some(Opened::Changes),
            PanelTab::Preview => Some(Opened::Preview),
            PanelTab::Terminal => Some(Opened::Terminal),
            PanelTab::Team => Some(Opened::Team),
            PanelTab::Chat => None,
            PanelTab::Commits => Some(Opened::Commits),
            PanelTab::Files => Some(Opened::Files),
        }
    }

    pub fn is_of_the_project(self) -> bool {
        matches!(self, PanelTab::Commits | PanelTab::Files)
    }

    pub fn kept(self) -> Option<String> {
        let name = match self {
            PanelTab::Changes => "changes",
            PanelTab::Preview => "preview",
            PanelTab::Terminal => "terminal",
            PanelTab::Team => "team",
            PanelTab::Chat => return None,
            PanelTab::Commits => "commits",
            PanelTab::Files => "files",
        };
        Some(name.to_owned())
    }

    pub fn from_kept(name: &str) -> Option<Self> {
        match name {
            "changes" => Some(PanelTab::Changes),
            "preview" => Some(PanelTab::Preview),
            "terminal" => Some(PanelTab::Terminal),
            "team" => Some(PanelTab::Team),
            "commits" => Some(PanelTab::Commits),
            "files" => Some(PanelTab::Files),
            _ => None,
        }
    }
}

impl Cockpit {
    pub fn review_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.show_panel(PanelTab::Changes, cx);
        self.open_session(id, cx);
    }

    pub fn panel_tabs(&self, cx: &App) -> impl Iterator<Item = PanelTab> + use<> {
        let is_a_demo = demo::is_here(cx);
        let without_a_session = matches!(self.view, CenterView::Home | CenterView::Project(_));
        let is_beside_one = self.panel_is_apart() || !without_a_session;
        let has_a_team = self.team_of_the_panel().is_some() && is_beside_one;
        let has_a_session = self.session_of_the_panel().is_some() && is_beside_one;
        let is_there = move |tab: &PanelTab| match tab {
            PanelTab::Team => has_a_team,
            PanelTab::Terminal => has_a_session && !is_a_demo,
            PanelTab::Chat | PanelTab::Changes | PanelTab::Preview => has_a_session,
            PanelTab::Commits => true,
            PanelTab::Files => Part::Code.is_open(),
        };
        let chat = self.may_have_the_chat_aside().then_some(PanelTab::Chat);
        chat.into_iter()
            .chain(PanelTab::ALL.into_iter().filter(is_there))
    }

    pub fn show_team(&mut self, cx: &mut Context<Self>) -> bool {
        let has_a_team = self.shown_session().is_some() && self.team().is_some();
        if has_a_team {
            self.show_panel(PanelTab::Team, cx);
        }
        has_a_team
    }

    pub fn page_focus(&self) -> &FocusHandle {
        &self.page_focus
    }

    pub fn show_home(&mut self, cx: &mut Context<Self>) {
        self.leave_commit(cx);
        if self.view != CenterView::Home {
            self.view = CenterView::Home;
            self.keep_looking(cx);
            self.look_at_the_ground(cx);
            cx.notify();
        }
    }

    pub fn open_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        match self.state.ways().open_one(id).map(|group| group.id) {
            Some(group) => self.open_variants(group, cx),
            None => self.open_chat(id, cx),
        }
    }

    pub fn open_chat(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let Some(session) = self.state.session(id) else {
            return;
        };
        if self.selected != Some(id) && HomeKey::of(session) == HomeKey::NeedsYou {
            tips::followed(Tip::NextNeedsYou, cx);
        }
        if self.turns_to(id) {
            self.terminal_maximized = false;
        }
        self.look_for_a_terminal(cx);
        self.turn_from_commit();
        self.takes_the_panel_back();
        self.view = CenterView::Session;
        for id in self.in_use() {
            self.load_history(id, cx);
        }
        self.sees(&[id], cx);
        self.look_at_the_ground(cx);
        self.follow_git(&[], cx);
        self.review_its_worktree(id, cx);
        self.show_the_first_work(cx);
        cx.notify();
    }

    pub fn show_settings(&mut self, cx: &mut Context<Self>) {
        self.leave_commit(cx);
        if self.view != CenterView::Settings {
            self.before_settings = self.view;
            self.view = CenterView::Settings;
            shelf::learn_the_fonts(cx);
            self.sees_what_is_left_of_usta(cx);
            cx.notify();
        }
    }

    pub fn leave_settings(&mut self, cx: &mut Context<Self>) {
        if self.view != CenterView::Settings {
            return;
        }
        let chat = self.selected.filter(|id| self.state.session(*id).is_some());
        match (self.before_settings, chat) {
            (CenterView::Session, Some(chat)) => self.open_chat(chat, cx),
            (CenterView::Project(id), _) if self.state.project(id).is_some() => {
                self.open_project(id, cx);
            }
            (view @ (CenterView::Board | CenterView::Code), _) => {
                self.view = view;
                cx.notify();
            }
            _ => self.show_home(cx),
        }
    }

    pub fn show_usage(&mut self, cx: &mut Context<Self>) {
        self.show_a_chapter(Chapter::Usage, cx);
    }

    pub fn show_connections_of(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let connections = self.connections().clone();
        connections.update(cx, |connections, cx| connections.choose(project, cx));
        self.show_a_chapter(Chapter::Connections, cx);
    }

    pub fn show_the_version(&mut self, cx: &mut Context<Self>) {
        self.show_a_chapter(Chapter::Usta, cx);
    }

    pub fn show_a_chapter(&mut self, chapter: Chapter, cx: &mut Context<Self>) {
        self.leads_to = Some(Lead::To(chapter));
        self.show_settings(cx);
        cx.notify();
    }

    pub fn seek_a_setting(&mut self, cx: &mut Context<Self>) {
        if self.view == CenterView::Settings {
            self.leads_to = Some(Lead::Search);
            cx.notify();
        }
    }

    pub(crate) fn leads_to(&mut self) -> Option<Lead> {
        self.leads_to.take()
    }

    pub fn listed_sessions(&self) -> Vec<SessionId> {
        let mut listed = Vec::new();
        for group in self.listed_groups() {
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
        let mut listed = self.listed_sessions();
        for cut in self.state.cut_off() {
            if !listed.contains(&cut.id) {
                listed.push(cut.id);
            }
        }
        let in_group = |key: HomeKey| -> Vec<SessionId> {
            listed
                .iter()
                .copied()
                .filter(|id| {
                    self.state
                        .session(*id)
                        .is_some_and(|session| self.state.section_of(session) == key)
                })
                .collect()
        };
        let mut waiting = in_group(HomeKey::NeedsYou);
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
        let is_shown = self.view == CenterView::Session || self.shows_the_chat_aside();
        self.selected.filter(|_| is_shown)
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
