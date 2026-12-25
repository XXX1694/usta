use ade_core::Surface;
use gpui_kit::{Action, Context, Window};

use super::Bar;
use super::cell::What;
use crate::cockpit::PanelTab;
use crate::release;
use crate::shortcuts::{
    GoToLine, NextNeedsYou, NextPlace, OpenSettings, ShowChanges, ToggleCommits,
};

impl Bar {
    pub(super) fn key_of(&self, what: What) -> Option<Box<dyn Action>> {
        match what {
            What::Settings => Some(Box::new(OpenSettings)),
            What::Branch => Some(Box::new(ToggleCommits)),
            What::Changes | What::Pr => Some(Box::new(ShowChanges)),
            What::Server => Some(Box::new(NextPlace)),
            What::Place => Some(Box::new(GoToLine)),
            What::Agents => (!self.facts.agents.waiting.is_empty())
                .then(|| Box::new(NextNeedsYou) as Box<dyn Action>),
            _ => None,
        }
    }

    pub(super) fn acts(&mut self, what: What, window: &mut Window, cx: &mut Context<Self>) {
        match what {
            What::Settings => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.show_settings(cx)),
            What::Branch => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
                self.sidebar
                    .update(cx, |sidebar, cx| sidebar.focus_commits(window, cx));
            }
            What::Fault | What::Checks | What::Context => self.opens(what, window, cx),
            What::Changes => window.dispatch_action(Box::new(ShowChanges), cx),
            What::Pr => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx)),
            What::Server => window.dispatch_action(Box::new(NextPlace), cx),
            What::Place => window.dispatch_action(Box::new(GoToLine), cx),
            What::Services => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_panel(PanelTab::Preview, cx);
                cockpit.show_services(cx);
            }),
            What::Port => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_panel(PanelTab::Preview, cx);
                cockpit.show_surface(Surface::Web, cx);
            }),
            What::Queue => self.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx)),
            What::Agents if self.facts.agents.waiting.is_empty() => {
                self.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx))
            }
            What::Agents => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_next_pending(cx));
                self.session
                    .update(cx, |session, cx| session.reach_request(window, cx));
            }
            What::Plan => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.show_usage(cx)),
            What::Version if self.facts.offered.is_some() => {
                let cockpit = self.cockpit.clone();
                release::takes(&cockpit, window, cx);
            }
            What::Version => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.show_the_version(cx)),
        }
    }
}
