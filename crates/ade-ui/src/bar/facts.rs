mod chat;
mod machine;

use ade_core::{SessionId, time};
use gpui_kit::{App, Entity};

pub use self::chat::{Branch, Chat, Checks, Context, Fares, Port, Pr, Server};
pub use self::machine::{Agents, Goes, InTheWay, Limit, Limits, Queue, Services};
use crate::about;
use crate::cockpit::{CenterView, Cockpit};
pub use crate::evidence::Checked;
use crate::panel::ServicesView;
use crate::release::{self, Offered};
use crate::tokens::strip;

fn session_of_the_line(cockpit: &Cockpit) -> Option<SessionId> {
    let is_in_the_editor = cockpit.view() == CenterView::Code;
    let edited = cockpit.selected_session().filter(|_| is_in_the_editor);
    cockpit
        .shown_session()
        .or_else(|| edited.map(|session| session.id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub server: Option<String>,
    pub errors: usize,
    pub first_error: Option<String>,
    pub place: Option<Spot>,
    pub mode: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub is_at_home: bool,
    pub is_in_settings: bool,
    pub in_the_way: Option<InTheWay>,
    pub chat: Option<Chat>,
    pub reading: Option<Reading>,
    pub services: Option<Services>,
    pub queue: Option<Queue>,
    pub missed: usize,
    pub agents: Agents,
    pub limits: Limits,
    pub version: String,
    pub offered: Option<Offered>,
}

impl Facts {
    pub fn has_a_fault_of_the_app(&self) -> bool {
        matches!(self.in_the_way, Some(InTheWay::App(_)))
    }

    pub fn must_be_told(&self) -> bool {
        self.has_a_fault_of_the_app() || self.missed > 0 || self.queue.is_some()
    }

    pub fn of(cockpit: &Entity<Cockpit>, services: &Entity<ServicesView>, cx: &App) -> Self {
        let view = cockpit.read(cx);
        let said_above = view.fit_widths().window >= strip::LIMITS_FROM;
        let plan = view.state().plan();
        let limits = plan.map_or_else(Limits::default, |plan| Limits::of(plan, view, time::now()));
        let limits = match said_above && !limits.is_nearly_spent() {
            true => Limits::default(),
            false => limits,
        };
        Self {
            is_at_home: view.view() == CenterView::Home,
            is_in_settings: view.view() == CenterView::Settings,
            in_the_way: InTheWay::of(view, cx),
            chat: Chat::of(view, cx),
            reading: None,
            services: Services::of(services, view, cx),
            queue: Queue::of(view),
            missed: usize::try_from(view.skipped_events()).unwrap_or(usize::MAX),
            agents: Agents::beside_the_strip(view),
            limits,
            version: about::number(cx),
            offered: release::offered(cockpit, cx).filter(|_| release::has_room(cx)),
        }
    }
}
