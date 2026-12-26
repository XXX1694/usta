use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Layout, Project, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{Shell, layout_memory};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::repo::Repo;
use crate::support::{
    cockpit, command, feed, frame, open, open_session, project, session, trace, wait_until,
};

struct Desk<'a> {
    cockpit: Entity<Cockpit>,
    shell: Entity<Shell>,
    works: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk<'a>(cx: &'a mut TestAppContext, layout: Layout, wide: f32) -> Desk<'a> {
    cx.update(|cx| layout_memory::install(None, layout, cx));
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(wide), px(900.)));
    let harbor = project("harbor_app");
    let works = session(&harbor, "Basket total", AgentStatus::Working);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(works.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, works.id);
    let cockpit = cockpit(&shell, cx);
    Desk {
        cockpit,
        shell,
        works,
        cx,
    }
}

fn edit(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::FileEdit, "Edit cart.js (+1 −0)")
        .with_payload(TracePayload::FileEdit {
            path: "cart.js".to_owned(),
            added: 1,
            removed: 0,
            diff: "+one".to_owned(),
        })
        .finished()
}

impl Desk<'_> {
    fn tell(&mut self, event: TraceEvent) {
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        frame(self.cx);
    }

    fn panel(&mut self) -> (bool, PanelTab) {
        self.cockpit.read_with(self.cx, |cockpit, _| {
            (cockpit.panel_shown(), cockpit.panel_tab())
        })
    }
}

#[gpui_kit::test]
fn on_a_fresh_install_the_side_panel_comes_with_the_first_changed_file(cx: &mut TestAppContext) {
    let mut desk = desk(cx, Layout::fresh(), 1440.);
    assert!(!desk.panel().0);
    desk.tell(command(&desk.works.clone(), "ls"));
    assert!(!desk.panel().0, "a command that only looks changes nothing");
    desk.tell(edit(&desk.works.clone()));
    assert_eq!(desk.panel(), (true, PanelTab::Changes));
    let kept = desk.cx.update(|_, cx| layout_memory::current(cx));
    assert!(!kept.panel_waits && !kept.panel_hidden);

    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
    desk.tell(edit(&desk.works.clone()));
    assert!(!desk.panel().0, "it comes by itself once");
}

#[gpui_kit::test]
fn a_terminal_looked_at_and_closed_does_not_end_the_waiting(cx: &mut TestAppContext) {
    let mut desk = desk(cx, Layout::fresh(), 1440.);
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Terminal, cx);
        cockpit.toggle_panel(cx);
    });
    frame(desk.cx);
    assert!(!desk.panel().0);
    desk.tell(edit(&desk.works.clone()));
    assert_eq!(desk.panel(), (true, PanelTab::Changes));
}

#[gpui_kit::test]
fn an_open_terminal_is_not_turned_into_changes(cx: &mut TestAppContext) {
    let mut desk = desk(cx, Layout::fresh(), 1440.);
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Terminal, cx);
    });
    desk.tell(edit(&desk.works.clone()));
    assert_eq!(desk.panel(), (true, PanelTab::Terminal));
    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
    desk.tell(edit(&desk.works.clone()));
    assert!(!desk.panel().0, "he saw the count and closed the panel");
}

#[gpui_kit::test]
fn a_kept_layout_stays_as_the_person_left_it(cx: &mut TestAppContext) {
    let hidden = Layout {
        panel_hidden: true,
        ..Layout::default()
    };
    let mut desk = desk(cx, hidden, 1440.);
    desk.tell(edit(&desk.works.clone()));
    assert!(!desk.panel().0);
}

#[gpui_kit::test]
fn the_panel_does_not_come_by_itself_where_it_would_push_something_out(cx: &mut TestAppContext) {
    let mut desk = desk(cx, Layout::fresh(), 880.);
    desk.tell(edit(&desk.works.clone()));
    assert!(!desk.panel().0);
    let sidebar = |desk: &mut Desk<'_>| {
        desk.cockpit
            .read_with(desk.cx, |cockpit, _| cockpit.sidebar_shown())
    };
    assert!(sidebar(&mut desk));
    desk.cx.simulate_resize(size(px(1440.), px(900.)));
    frame(desk.cx);
    desk.tell(edit(&desk.works.clone()));
    assert_eq!(desk.panel(), (true, PanelTab::Changes));
    assert!(sidebar(&mut desk));
}

#[gpui_kit::test]
fn files_that_a_command_of_the_agent_made_bring_the_panel_too(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write("mine.txt", "the person's own unfinished file\n");
    cx.update(|cx| layout_memory::install(None, Layout::fresh(), cx));
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = Project::new("harbor", &repo.root);
    let works = session(&harbor, "Basket total", AgentStatus::Working);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(works.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, works.id);
    let cockpit = cockpit(&shell, cx);
    let files = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(works.id).unwrap();
            cockpit.git_of(session).map(|git| git.files.len())
        })
    };
    wait_until(cx, "git to be read", |cx| files(cx) == Some(1));
    let shown =
        |cx: &mut VisualTestContext| cockpit.read_with(cx, |cockpit, _| cockpit.panel_shown());
    assert!(!shown(cx), "what was there before is not the agent's work");
    repo.write("made.txt", "by the agent\n");
    wait_until(cx, "the panel", |cx| shown(cx));
}

fn on_a_repository(cx: &mut TestAppContext, wide: f32) -> (Repo, Desk<'_>) {
    let repo = Repo::new();
    cx.update(|cx| layout_memory::install(None, Layout::default(), cx));
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(wide), px(700.)));
    let harbor = Project::new("harbor", &repo.root);
    let works = session(&harbor, "Basket total", AgentStatus::Working);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(works.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, works.id);
    let cockpit = cockpit(&shell, cx);
    let mut desk = Desk {
        cockpit,
        shell,
        works,
        cx,
    };
    desk.waits_for_files(0);
    (repo, desk)
}

impl Desk<'_> {
    fn waits_for_files(&mut self, many: usize) {
        let (cockpit, id) = (self.cockpit.clone(), self.works.id);
        wait_until(self.cx, "git to be read", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                let session = cockpit.state().session(id).unwrap();
                let git = cockpit.git_of(session);
                git.is_some_and(|git| git.files.len() == many)
            })
        });
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn an_empty_panel_is_folded_in_a_small_window_until_the_first_change(cx: &mut TestAppContext) {
    let (repo, mut desk) = on_a_repository(cx, 1000.);
    assert!(!desk.panel().0, "there is nothing to read in it");
    repo.write("made.txt", "by the agent\n");
    desk.waits_for_files(1);
    assert_eq!(desk.panel(), (true, PanelTab::Changes));
}

#[gpui_kit::test]
fn an_empty_panel_stays_where_there_is_room(cx: &mut TestAppContext) {
    let (_repo, mut desk) = on_a_repository(cx, 1440.);
    assert!(desk.panel().0);
    desk.cx.simulate_resize(size(px(880.), px(640.)));
    frame(desk.cx);
    assert!(!desk.panel().0);
}

#[gpui_kit::test]
fn an_empty_panel_the_person_opened_or_closed_is_left_alone(cx: &mut TestAppContext) {
    let (repo, mut desk) = on_a_repository(cx, 880.);
    let turns = |desk: &mut Desk<'_>| {
        desk.cockpit
            .update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
        frame(desk.cx);
    };
    turns(&mut desk);
    assert_eq!(desk.panel(), (true, PanelTab::Changes), "it was asked for");
    turns(&mut desk);
    assert!(!desk.panel().0);
    repo.write("made.txt", "by the agent\n");
    desk.waits_for_files(1);
    assert!(!desk.panel().0, "it was closed by hand");
}

#[gpui_kit::test]
fn only_a_commit_made_since_makes_a_push_worth_offering(cx: &mut TestAppContext) {
    let repo = Repo::new();
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let harbor = Project::new("harbor", &repo.root);
    let works = session(&harbor, "Basket total", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(works.clone())),
    ];
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    let new_commits = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(works.id).unwrap();
            let is_read = cockpit.git_of(session).is_some();
            is_read.then(|| cockpit.has_new_commits(session))
        })
    };
    wait_until(cx, "git to be read", |cx| new_commits(cx).is_some());
    assert_eq!(new_commits(cx), Some(false));
    repo.write("cart.js", "one\n");
    repo.commit_all("a cart");
    wait_until(cx, "the commit", |cx| new_commits(cx) == Some(true));
}
