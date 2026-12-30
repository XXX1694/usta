use ade_core::{BusEvent, BusRecv, EventBus, SessionId, Shows, Staged, minute, time};
use ade_mcp::Toolbox;
use ade_words as say;
use gpui_kit::{App, Context, Entity, Window};

use super::git::{Made, made_of};
use super::{Cast, Stage, current, phones, show_git};
use crate::cockpit::{CenterView, Cockpit, PanelTab};
use crate::demo;
use crate::new_session;
use crate::shell::Shell;

const FIRST_PROJECT: usize = 0;

#[derive(Clone, Copy, PartialEq)]
struct Stand(CenterView, Option<SessionId>, PanelTab);

impl Stand {
    fn of(cockpit: &Cockpit) -> Self {
        Self(cockpit.view(), cockpit.shown_session(), cockpit.panel_tab())
    }
}

#[derive(Default)]
pub(super) struct Minute {
    star: Option<SessionId>,
    left_at: Option<Stand>,
    made: Option<Made>,
}

pub fn begin(
    shell: &Entity<Shell>,
    toolbox: Toolbox,
    bus: &EventBus,
    window: &mut Window,
    cx: &mut App,
) {
    let Staged {
        events,
        turns,
        player,
        ..
    } = minute(time::now());
    let cast = Cast {
        events,
        turns,
        closed_at: None,
        player,
    };
    let stage = super::stand(cast, shell, toolbox, bus, cx);
    stage.update(cx, |stage, _| stage.minute = Some(Minute::default()));
    super::put(stage, cx);
    demo::waits_for_a_start(begins, cx);
    let cockpit = shell.read(cx).cockpit().clone();
    window.defer(cx, move |window, cx| {
        let project = cockpit.read(cx).state().projects().get(FIRST_PROJECT);
        let project = project.map(|project| project.id);
        new_session::open_with(&cockpit, project, say::demo::minute_task(), window, cx);
    });
}

fn begins(task: &str, cx: &mut App) {
    if let Some(stage) = current(cx) {
        stage.update(cx, |stage, cx| stage.begins(task, cx));
    }
}

impl Stage {
    fn begins(&mut self, task: &str, cx: &mut Context<Self>) {
        let Some((star, events)) = self.player.begins(task) else {
            return;
        };
        if let Err(error) = self.agents.lend(star, phones::PHONE) {
            tracing::warn!(%error, "the demo phone was not handed over");
        }
        self.phone = Some(star);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.receive(events.into_iter().map(BusRecv::Event).collect(), cx);
            cockpit.stand_in_too(star, cx);
            cockpit.holds_commits_of(star, true);
            show_git(cockpit, star, cx);
            cockpit.watch_devices(star, cx);
            cockpit.show_panel(PanelTab::Changes, cx);
            cockpit.open_session(star, cx);
        });
        let left_at = Stand::of(self.cockpit.read(cx));
        self.minute = Some(Minute {
            star: Some(star),
            left_at: Some(left_at),
            made: None,
        });
        self.go_on(star, cx);
    }

    pub(super) fn shows(&mut self, place: Shows, cx: &mut Context<Self>) {
        let Some(minute) = &mut self.minute else {
            return;
        };
        let Some(star) = minute.star else {
            return;
        };
        let stands = Stand::of(self.cockpit.read(cx));
        let is_with_the_star = stands.0 == CenterView::Session && stands.1 == Some(star);
        let is_followed = is_with_the_star || minute.left_at == Some(stands);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.holds_commits_of(star, place != Shows::Changes);
            if !is_followed {
                return;
            }
            match place {
                Shows::Home => return cockpit.show_home(cx),
                Shows::Chat => {}
                Shows::Phone => cockpit.show_panel(PanelTab::Preview, cx),
                Shows::Changes => cockpit.show_panel(PanelTab::Changes, cx),
            }
            cockpit.open_session(star, cx);
        });
        if is_followed {
            minute.left_at = Some(Stand::of(self.cockpit.read(cx)));
        }
    }

    pub(super) fn commits(&mut self, session: SessionId, message: &str, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        let view = known.and_then(|session| cockpit.git_of(session));
        let made = view.map(|view| made_of(message, view));
        let Some(minute) = &mut self.minute else {
            return;
        };
        if minute.star != Some(session) {
            return;
        }
        minute.made = made;
        self.player.goes_on();
        self.go_on(session, cx);
    }

    pub(super) fn made_by(&self, session: SessionId) -> Option<Made> {
        let minute = self.minute.as_ref()?;
        let made = minute.made.as_ref();
        made.filter(|_| minute.star == Some(session)).cloned()
    }
}

pub(super) fn sessions_in(events: &[BusEvent]) -> Vec<SessionId> {
    let sessions = events.iter().filter_map(|event| match event {
        BusEvent::Session(session) if session.is_active() => Some(session.id),
        _ => None,
    });
    sessions.collect()
}
