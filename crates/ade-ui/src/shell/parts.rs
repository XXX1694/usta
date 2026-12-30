use std::path::Path;

use gpui_kit::{Context, Entity, Window};

use super::Shell;
use crate::bar::Bar;
use crate::board::BoardPage;
use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::commits::Chronicle;
use crate::editor::page::CodePage;
use crate::home::Home;
use crate::panel::{Panel, Trees};
use crate::project::ProjectView;
use crate::session::SessionView;
use crate::sidebar::Sidebar;
use crate::strip::Strip;
use crate::variants::VariantsPage;

impl Shell {
    pub fn cockpit(&self) -> &Entity<Cockpit> {
        &self.cockpit
    }

    pub fn home(&self) -> &Entity<Home> {
        &self.home
    }

    pub fn sidebar(&self) -> &Entity<Sidebar> {
        &self.sidebar
    }

    pub fn strip(&self) -> &Entity<Strip> {
        &self.strip
    }

    pub fn bar(&self) -> &Entity<Bar> {
        &self.bar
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

    pub fn trees(&self) -> &Trees {
        &self.trees
    }

    pub fn chronicle(&self) -> &Entity<Chronicle> {
        &self.chronicle
    }

    pub fn board(&self) -> &Entity<BoardPage> {
        &self.board
    }

    pub fn variants(&self) -> &Entity<VariantsPage> {
        &self.variants
    }

    pub fn code(&self) -> &Entity<CodePage> {
        &self.code
    }

    pub(crate) fn keeps_code_at(
        &self,
        home: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(home) = home.filter(|_| Part::Code.is_open()) {
            self.code
                .update(cx, |code, cx| code.keeps_at(home, window, cx));
        }
    }
}
