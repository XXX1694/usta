use std::collections::BTreeSet;
use std::time::Duration;

use ade_bridge::readiness::ClaudeCode;
use ade_core::{
    AgentStatus, EventBus, QuestionAnswer, QueueStep, SessionId, TracePayload, UserReply,
};
use ade_ui::cockpit::{CenterView, Cockpit, GitAction, PanelTab};
use ade_ui::{Shell, demo, ids, stage};
use ade_words::demo as words;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::{frame, open_on};

const A_STEP: Duration = Duration::from_millis(500);
const A_MINUTE: Duration = Duration::from_secs(60);
const LONGEST: usize = 100;

pub(crate) struct Set<'a> {
    pub(crate) shell: Entity<Shell>,
    pub(crate) cockpit: Entity<Cockpit>,
    bus: EventBus,
    pub(crate) cx: &'a mut VisualTestContext,
}

pub(crate) fn begin(cx: &mut TestAppContext) -> Set<'_> {
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
        demo::stand_here(cx);
        stage::begin(&shell, stage::scene_toolbox(), &bus, window, cx);
    });
    frame(cx);
    Set {
        shell,
        cockpit,
        bus,
        cx,
    }
}

impl Set<'_> {
    pub(crate) fn commits(&mut self) {
        let star = self.star().unwrap();
        self.cockpit.update(self.cx, |cockpit, cx| {
            assert!(cockpit.git_act(star, GitAction::Commit("Too early".to_owned()), cx));
        });
        frame(self.cx);
    }

    fn files(&mut self) -> usize {
        let star = self.star().unwrap();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let session = cockpit.state().session(star).unwrap();
            cockpit.git_of(session).map_or(0, |git| git.files.len())
        })
    }

    pub(crate) fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    pub(crate) fn told(&mut self) -> String {
        self.cx.update(|window, _| {
            let line = window.find(ids::DEMO_TOLD);
            line.label().unwrap_or_default().to_owned()
        })
    }

    pub(crate) fn star(&mut self) -> Option<SessionId> {
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let sessions = cockpit.state().sessions().iter();
            let mut ours = sessions.filter(|it| it.title.starts_with("Face ID"));
            ours.next().map(|session| session.id)
        })
    }

    pub(crate) fn status(&mut self) -> AgentStatus {
        let star = self.star().expect("the session has begun");
        self.cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.state().session(star).unwrap().agent_status
        })
    }

    pub(crate) fn until(&mut self, what: &str, is_so: impl Fn(&mut Self) -> bool) {
        for _ in 0..LONGEST {
            if is_so(self) {
                return;
            }
            self.cx.executor().advance_clock(A_STEP);
            frame(self.cx);
        }
        panic!("{what} never came");
    }

    pub(crate) fn starts(&mut self) {
        press(self.cx, "enter");
        self.until("the session", |set| set.star().is_some());
    }

    fn place(&mut self) -> (CenterView, PanelTab) {
        self.cockpit
            .read_with(self.cx, |cockpit, _| (cockpit.view(), cockpit.panel_tab()))
    }

    pub(crate) fn answers(&mut self) {
        let star = self.star().unwrap();
        let request_id = self.cockpit.read_with(self.cx, |cockpit, _| {
            let card = cockpit.state().timeline(star).unwrap().awaiting_user();
            let key = card.expect("the agent asks").key();
            let event = cockpit.state().timeline(star).unwrap().event(key).unwrap();
            match &event.payload {
                TracePayload::Question { request_id, .. } => request_id.clone(),
                other => panic!("{other:?}"),
            }
        });
        self.bus.publish_reply(UserReply::Question {
            session_id: star,
            request_id,
            answer: QuestionAnswer::Chosen { index: 0 },
        });
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn the_demo_begins_with_a_task_that_only_wants_enter(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    assert!(set.cx.update(|window, cx| window.has_active_dialog(cx)));
    assert!(set.star().is_none());
    let first = set.told();
    set.starts();
    assert!(!set.cx.update(|window, cx| window.has_active_dialog(cx)));
    assert_eq!(set.place().0, CenterView::Session);
    set.until("the next line", |set| set.told() != first);
}

#[gpui_kit::test]
fn a_demo_nobody_touches_begins_by_itself(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    assert!(set.told().contains("Press Start"), "the button is named");
    set.until("the session", |set| set.star().is_some());
    assert!(!set.cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_task_a_person_writes_is_not_started_for_him(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    press(set.cx, "end");
    set.cx.simulate_input(" and");
    for _ in 0..40 {
        set.cx.executor().advance_clock(A_STEP);
        frame(set.cx);
    }
    assert!(set.star().is_none(), "he is still writing");
}

#[gpui_kit::test]
fn the_demo_waits_for_the_two_things_a_person_decides(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    set.starts();
    set.until("the phone", |set| set.place().1 == PanelTab::Preview);
    set.until("the question", |set| set.status() == AgentStatus::NeedsYou);
    assert_eq!(
        set.place().0,
        CenterView::Home,
        "the question comes to Home"
    );
    for _ in 0..60 {
        set.cx.executor().advance_clock(A_STEP);
        frame(set.cx);
    }
    assert_eq!(
        set.status(),
        AgentStatus::NeedsYou,
        "nobody answers for you"
    );

    set.answers();
    set.until("the end of the work", |set| {
        set.status() == AgentStatus::ReadyForReview
    });
    assert_eq!(set.place(), (CenterView::Session, PanelTab::Changes));
    assert!(
        !set.sees(ids::DEMO_AGAIN),
        "it is not over before the commit"
    );

    let star = set.star().unwrap();
    let written = set.shell.read_with(set.cx, |shell, cx| {
        let composer = shell.session().read(cx).composer().read(cx);
        composer.value().to_string()
    });
    assert_eq!(written, "", "nothing is put into the message to the agent");
    set.until("the name of the commit", |set| {
        set.cx.update(|window, _| {
            let commit = window.try_find(ids::CHANGES_COMMIT);
            commit.is_some_and(|commit| commit.disabled() != Some(true))
        })
    });
    set.cx
        .update(|window, cx| window.click(ids::CHANGES_COMMIT, cx));
    frame(set.cx);
    set.until("the last line", |set| set.status() == AgentStatus::Done);
    let is_clean = set.cockpit.read_with(set.cx, |cockpit, _| {
        let session = cockpit.state().session(star).unwrap();
        cockpit.git_of(session).unwrap().files.is_empty()
    });
    assert!(is_clean, "what was committed is no change any more");
    let pushes = set.cockpit.read_with(set.cx, |cockpit, _| {
        let session = cockpit.state().session(star).unwrap();
        cockpit.git_of(session).unwrap().remote
    });
    assert!(
        !pushes,
        "the one thing left to do is the person's own project"
    );
    assert!(set.sees(ids::DEMO_LEAVE));
}

#[gpui_kit::test]
fn the_overview_the_phone_and_the_night_are_seen_in_a_minute_nobody_touches(
    cx: &mut TestAppContext,
) {
    let mut set = begin(cx);
    let began = set.cx.executor().now();
    set.until("the overview", |set| set.told() == words::you_see_all());
    assert_eq!(set.place().0, CenterView::Home);
    let projects = set.cockpit.read_with(set.cx, |cockpit, _| {
        let sessions = cockpit.state().sessions().iter();
        let of = sessions.filter(|session| session.is_active());
        let of: BTreeSet<_> = of.map(|session| session.project_id).collect();
        of.len()
    });
    assert!(projects > 2, "the agents of {projects} projects");

    set.until("the phone", |set| set.place().1 == PanelTab::Preview);
    assert_eq!(set.place().0, CenterView::Session);

    set.until("the evening", |set| {
        set.told() == words::they_work_at_night()
    });
    assert_eq!(set.place().0, CenterView::Home);
    let night = set.cockpit.read_with(set.cx, |cockpit, _| {
        let tasks = cockpit.state().queue().tasks().iter();
        tasks.map(|task| (task.id, task.step)).collect::<Vec<_>>()
    });
    assert_eq!(night.len(), 3);
    for (id, step) in &night {
        assert_eq!(*step, QueueStep::Waiting);
        assert!(set.sees(ids::queue_task(*id)), "it stands in the queue");
    }

    set.until("the morning", |set| {
        set.told() == words::you_read_the_morning()
    });
    let is_a_night = set.cockpit.read_with(set.cx, |cockpit, _| {
        cockpit
            .absence()
            .is_some_and(|absence| absence.is_a_night())
    });
    assert!(is_a_night, "at any hour the demo is watched");
    for (id, _) in &night {
        assert!(set.sees(ids::queue_over(*id)), "its end is told");
    }

    set.until("the question", |set| set.status() == AgentStatus::NeedsYou);
    let took = set.cx.executor().now() - began;
    assert!(took < A_MINUTE, "{took:?} and nobody touched it");
}

#[gpui_kit::test]
fn a_person_who_went_elsewhere_is_not_carried_away(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    set.starts();
    press(set.cx, "cmd-,");
    assert_eq!(set.place().0, CenterView::Settings);
    set.until("the phone line", |set| {
        set.told() == ade_words::demo::they_check()
    });
    assert_eq!(set.place().0, CenterView::Settings);
    set.until("the question", |set| set.status() == AgentStatus::NeedsYou);
    assert_eq!(set.place().0, CenterView::Settings, "through every act");
}

#[gpui_kit::test]
fn a_commit_before_its_time_changes_nothing_of_the_story(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    set.starts();
    set.until("the first file", |set| set.files() > 0);
    let files = set.files();
    set.commits();
    assert_eq!(set.files(), files, "the work of the agent stays in sight");
    assert_eq!(set.status(), AgentStatus::Working);

    set.until("the question", |set| set.status() == AgentStatus::NeedsYou);
    set.commits();
    for _ in 0..20 {
        set.cx.executor().advance_clock(A_STEP);
        frame(set.cx);
    }
    assert_eq!(set.status(), AgentStatus::NeedsYou, "it is no answer");

    set.answers();
    set.until("the end of the work", |set| {
        set.status() == AgentStatus::ReadyForReview
    });
    assert_eq!(set.files(), 4);
    set.commits();
    set.until("the last line", |set| set.status() == AgentStatus::Done);
    assert_eq!(set.files(), 0);
}

#[gpui_kit::test]
fn a_demo_that_waits_for_start_opens_no_folder_and_no_terminal(cx: &mut TestAppContext) {
    let set = begin(cx);
    press(set.cx, "escape");
    press(set.cx, "cmd-o");
    assert!(!set.cx.did_prompt_for_paths());
    press(set.cx, "cmd-n");
    assert!(set.cx.update(|window, cx| window.has_active_dialog(cx)));

    let mut set = set;
    set.starts();
    let before = set.place();
    for keys in ["ctrl-`", "ctrl-shift-`", "cmd-r"] {
        press(set.cx, keys);
        assert_eq!(set.place(), before, "{keys} leads to no terminal");
    }
}

#[gpui_kit::test]
fn the_demo_asks_for_no_claude_code(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    set.cockpit
        .update(set.cx, |cockpit, cx| cockpit.check_readiness(cx));
    for _ in 0..8 {
        set.cx.executor().advance_clock(A_STEP);
        frame(set.cx);
    }
    let known = set
        .cockpit
        .read_with(set.cx, |cockpit, _| cockpit.readiness().claude.clone());
    assert!(matches!(known, ClaudeCode::Found(_)), "{known:?}");
    assert!(!set.sees(ids::NEW_SESSION_IN_THE_WAY));
    set.starts();
}
