use gpui_kit::Entity;

use super::Shell;
use crate::board::BoardPage;
use crate::cockpit::Cockpit;
use crate::commits::Chronicle;
use crate::editor::page::CodePage;
use crate::panel::Panel;
use crate::project::ProjectView;
use crate::session::SessionView;
use crate::sidebar::Sidebar;

impl Shell {
    pub fn cockpit(&self) -> &Entity<Cockpit> {
        &self.cockpit
    }

    pub fn sidebar(&self) -> &Entity<Sidebar> {
        &self.sidebar
    }

    pub fn session(&self) -> &Entity<SessionView> {
        &self.session
    }

    pub fn panel(&self) -> &Entity<Panel> {
        &self.panel
    }

    pub fn project(&self) -> &Entity<ProjectView> {
        &self.project
    }

    pub fn chronicle(&self) -> &Entity<Chronicle> {
        &self.chronicle
    }

    pub fn board(&self) -> &Entity<BoardPage> {
        &self.board
    }

    pub fn code(&self) -> &Entity<CodePage> {
        &self.code
    }
}
