use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, ContextUsage, PlanUsage, Project, TaskSession, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, ElementId, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::wakeups::pass;
use crate::support::{cockpit, command, feed, frame, open, open_session, project, session, trace};

const ARRIVED: usize = 40;
const LONG: &str = "Rewrite the onboarding flow so that a person who never saw the product understands the pricing page";

fn resize(cx: &mut VisualTestContext, width: f32, height: f32) {
    cx.simulate_resize(size(px(width), px(height)));
    for _ in 0..3 {
        frame(cx);
    }
}

fn bounds(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    cx.update(|window, _| window.find(id).bounds())
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

struct Desk<'a> {
    shell: Entity<Shell>,
    project: Project,
    session: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk<'a>(cx: &'a mut TestAppContext, title: &str, status: AgentStatus) -> Desk<'a> {
    let (shell, cx) = open(cx, None);
    let project = project("harbor_app");
    let mut session = session(&project, title, status).with_branch("feature/biometric-unlock");
    session.context = Some(ContextUsage {
        used_tokens: 28_400,
        window_tokens: 200_000,
    });
    session.plan = Some(PlanUsage {
        five_hour_percent: Some(41),
        weekly_percent: Some(18),
        ..PlanUsage::default()
    });
    resize(cx, 1440., 900.);
    let mut desk = Desk {
        shell,
        project,
        session,
        cx,
    };
    desk.publish();
    let id = desk.session.id;
    open_session(&desk.shell, desk.cx, id);
    desk
}

impl Desk<'_> {
    fn publish(&mut self) {
        self.session.touch();
        let events = vec![
            BusEvent::Project(Arc::new(self.project.clone())),
            BusEvent::Session(Arc::new(self.session.clone())),
        ];
        feed(&self.shell, self.cx, events);
    }

    fn tell(&mut self, events: impl IntoIterator<Item = TraceEvent>) {
        let events = events
            .into_iter()
            .map(|event| BusEvent::Trace(Arc::new(event)))
            .collect();
        feed(&self.shell, self.cx, events);
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn the_title_the_words_the_cards_and_the_composer_share_one_left_line(cx: &mut TestAppContext) {
    let mut desk = desk(cx, "Biometric unlock", AgentStatus::Working);
    let said = trace(&desk.session, TraceKind::Message, "On it.").finished();
    let launch = trace(&desk.session, TraceKind::Subagent, "Add the port").with_payload(
        TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: serde_json::json!({}),
            output: None,
            status: ade_core::ToolStatus::Running,
        },
    );
    let (words, block) = (said.id, launch.id);
    desk.tell([said, launch]);
    let line = bounds(desk.cx, ids::COMPOSER).left();
    assert_eq!(bounds(desk.cx, ids::SESSION_NAME).left(), line);
    assert_eq!(bounds(desk.cx, ids::timeline_event(words)).left(), line);
    let reach_of_the_hover_fill = px(8.);
    assert_eq!(
        bounds(desk.cx, ids::subagent(block)).left(),
        line - reach_of_the_hover_fill
    );
}

#[gpui_kit::test]
fn a_long_title_takes_the_room_the_facts_leave(cx: &mut TestAppContext) {
    let desk = desk(cx, LONG, AgentStatus::NeedsYou);
    for (width, least) in [(1440., 400.), (1000., 150.)] {
        resize(desk.cx, width, 700.);
        let name = bounds(desk.cx, ids::SESSION_NAME);
        assert!(name.size.width >= px(least), "{name:?} at {width}");
        assert!(name.right() <= bounds(desk.cx, ids::SESSION_PANEL_TOGGLE).left());
    }
    assert!(
        shows(desk.cx, ids::TITLE_WAITING),
        "the counter says that somebody waits"
    );
    assert!(!shows(desk.cx, ids::SESSION_STATUS), "and says it once");
    assert!(
        !shows(desk.cx, ids::SESSION_PIN),
        "the pin gives its room to the title"
    );
}

#[gpui_kit::test]
fn the_composer_does_not_move_when_the_agent_starts_or_stops(cx: &mut TestAppContext) {
    let mut desk = desk(cx, "Biometric unlock", AgentStatus::Idle);
    let ran = command(&desk.session, "make");
    desk.tell([ran]);
    let resting = bounds(desk.cx, ids::COMPOSER);
    let feed = bounds(desk.cx, ids::SESSION_TIMELINE);
    desk.session.agent_status = AgentStatus::Working;
    desk.publish();
    assert!(shows(desk.cx, ids::SESSION_THINKING));
    assert_eq!(bounds(desk.cx, ids::COMPOSER), resting);
    assert_eq!(bounds(desk.cx, ids::SESSION_TIMELINE), feed);
}

#[gpui_kit::test]
fn the_context_sits_in_the_composer_at_every_width(cx: &mut TestAppContext) {
    let desk = desk(cx, "Biometric unlock", AgentStatus::Idle);
    for width in [1440., 1000., 880.] {
        resize(desk.cx, width, 700.);
        let composer = bounds(desk.cx, ids::COMPOSER);
        let figure = bounds(desk.cx, ids::USAGE_CONTEXT);
        let send = bounds(desk.cx, ids::COMPOSER_SEND);
        assert!(composer.contains(&figure.center()), "at {width}");
        assert!(figure.right() <= send.left(), "at {width}");
        assert!(send.right() <= composer.right(), "at {width}");
    }
}

#[gpui_kit::test]
fn the_field_says_why_it_waits_while_a_card_is_open(cx: &mut TestAppContext) {
    let mut desk = desk(cx, "Biometric unlock", AgentStatus::NeedsYou);
    let said = |desk: &mut Desk<'_>| {
        desk.shell.read_with(desk.cx, |shell, cx| {
            shell.session().read(cx).placeholder().to_owned()
        })
    };
    assert_eq!(said(&mut desk), "Message Claude Code");
    let asked = |answer| TracePayload::Question {
        request_id: "q1".to_owned(),
        question: "Which store?".to_owned(),
        options: vec!["Keychain".to_owned()],
        answer,
        about: Vec::new(),
        settled: None,
    };
    let card = trace(&desk.session, TraceKind::Question, "Which store?");
    desk.tell([card.clone().with_payload(asked(None))]);
    assert_eq!(said(&mut desk), "Answer above first");
    let skipped = Some(ade_core::QuestionAnswer::Skipped);
    desk.tell([card.with_payload(asked(skipped)).finished()]);
    assert_eq!(said(&mut desk), "Message Claude Code");
}

#[gpui_kit::test]
fn opening_a_step_near_the_end_does_not_lose_the_end_for_good(cx: &mut TestAppContext) {
    let mut desk = desk(cx, "Biometric unlock", AgentStatus::Working);
    let ran = command(&desk.session, "make");
    let row = ran.id;
    desk.tell([ran]);
    pass(ARRIVED, desk.cx);
    desk.cx
        .update(|window, cx| window.click(ids::timeline_row(row), cx));
    for _ in 0..12 {
        frame(desk.cx);
        desk.cx
            .executor()
            .advance_clock(std::time::Duration::from_millis(40));
    }
    frame(desk.cx);
    assert!(!shows(desk.cx, ids::JUMP_TO_LATEST), "all of it fits");
    let notes: Vec<TraceEvent> = (0..40)
        .map(|at| trace(&desk.session, TraceKind::Message, &format!("note {at}")).finished())
        .collect();
    let last = notes.last().unwrap().id;
    desk.tell(notes);
    assert!(
        shows(desk.cx, ids::timeline_event(last)),
        "it still follows"
    );
    let shown = cockpit(&desk.shell, desk.cx).read_with(desk.cx, |cockpit, _| cockpit.selected());
    assert_eq!(shown, Some(desk.session.id));
}

#[gpui_kit::test]
fn a_long_name_keeps_to_one_line_over_its_project_and_branch(cx: &mut TestAppContext) {
    let desk = desk(cx, LONG, AgentStatus::Idle);
    for (width, height) in [(1440., 900.), (1000., 700.), (880., 640.)] {
        resize(desk.cx, width, height);
        let head = bounds(desk.cx, ids::SESSION_HEAD);
        let name = bounds(desk.cx, ids::SESSION_NAME);
        assert!(name.size.height < px(45.), "{width}: {name:?}");
        assert!(name.top() >= head.top() && name.bottom() <= head.bottom());
    }
}
