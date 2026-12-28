use crate::support::island;
use crate::support::wakeups::{live_for, pass};
use crate::support::{feed, frame, keys, open_on, trace};
use ade_core::{
    AgentStatus, BusEvent, EventBus, EventId, Scene, SessionId, Standing, TaskSession,
    TimelineItem, ToolStatus, TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::team::TeamView;
use ade_ui::{Shell, ids, stage};
use chrono::TimeDelta;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    App, ElementId, Entity, Pixels, Subscription, TestAppContext, VisualTestContext, Window, px,
    size,
};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const SETTLED: usize = 90;
const MOST_TABS: usize = 120;
pub const BEATS: usize = 25;
pub const WIDE: (f32, f32) = (1440., 900.);
pub const NARROW: (f32, f32) = (880., 640.);

pub struct Set<'a> {
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
    pub team: Entity<TeamView>,
    pub bus: EventBus,
    pub cx: &'a mut VisualTestContext,
}

const NOTES_OVER_A_CARD: usize = 40;

pub fn set(scene: Scene, (width, height): (f32, f32), cx: &mut TestAppContext) -> Set<'_> {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(width), px(height)));
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(scene, &shell, toolbox, &bus, cx);
    });
    frame(cx);
    let cockpit = keys::bind(&shell, cx);
    let team = shell.read_with(cx, |shell, cx| shell.panel().read(cx).team().clone());
    let mut set = Set {
        shell,
        cockpit,
        team,
        bus,
        cx,
    };
    set.rest();
    set
}

impl Set<'_> {
    pub fn rest(&mut self) {
        pass(SETTLED, self.cx);
    }

    pub fn shown(&mut self) -> SessionId {
        let shown = |cockpit: &Cockpit, _: &_| cockpit.shown_session();
        self.cockpit.read_with(self.cx, shown).unwrap()
    }

    pub fn key(&mut self, at: usize) -> EventId {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let team = cockpit.state().team(id).unwrap();
            team.picture(time::now()).members[at].key().unwrap()
        })
    }

    pub fn standing(&mut self, at: usize) -> Standing {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let team = cockpit.state().team(id).unwrap();
            team.picture(time::now()).members[at].standing()
        })
    }

    pub fn standing_of(&mut self, key: EventId) -> Standing {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let team = cockpit.state().team(id).unwrap();
            let picture = team.picture(time::now());
            picture.who(Some(key)).unwrap().standing()
        })
    }

    pub fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        self.rest();
    }

    pub fn hover(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.hover(id, cx));
        frame(self.cx);
        frame(self.cx);
    }

    pub fn told_time(&mut self, at: usize) -> String {
        let key = self.key(at);
        self.hover(ids::team_member(Some(key)));
        live_for(Duration::from_millis(700), self.cx);
        self.label(ids::team_spent(Some(key)))
    }

    pub fn press(&mut self, key: &str) {
        keys::press(self.cx, key);
        self.rest();
    }

    pub fn cue(&mut self, times: usize) {
        for _ in 0..times {
            self.cx.update(|_, cx| {
                let stage = stage::current(cx).expect("a scene is set");
                assert!(stage.update(cx, |stage, cx| stage.cue(cx)));
            });
            frame(self.cx);
        }
    }

    pub fn label(&mut self, id: impl Into<ElementId>) -> String {
        let id = id.into();
        let label = |window: &mut Window| window.find(id).label().unwrap_or_default().to_owned();
        self.cx.update(|window, _| label(window))
    }

    pub fn sees_words(&mut self, label: &str) -> bool {
        let seen = |window: &mut Window| window.try_find_by_label(label).is_some();
        self.cx.update(|window, _| seen(window))
    }

    pub fn at_work(&mut self) -> usize {
        self.team.read_with(self.cx, TeamView::at_work)
    }

    pub fn question(&mut self) -> EventId {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap();
            told.awaiting_user().unwrap().key()
        })
    }

    pub fn tab_to(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        let is_there = |window: &mut Window| {
            let found = window.try_find(id.clone());
            found.is_some_and(|found| found.focused() == Some(true))
        };
        for _ in 0..MOST_TABS {
            if self.cx.update(|window, _| is_there(window)) {
                return;
            }
            keys::press(self.cx, "tab");
            frame(self.cx);
        }
        panic!("Tab never reaches {id:?}");
    }

    pub fn cues_left(&mut self) -> usize {
        let left = |cx: &App| stage::current(cx).unwrap().read(cx).cues_left();
        self.cx.update(|_, cx| left(cx))
    }

    pub fn stands(&mut self, status: AgentStatus, why: &str) {
        self.stands_with(|session| {
            session.agent_status = status;
            session.attention = Some(why.to_owned());
        });
    }

    pub fn stands_with(&mut self, edit: impl FnOnce(&mut TaskSession)) {
        let id = self.shown();
        let mut now = self.cockpit.read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        });
        edit(&mut now);
        now.updated_at += TimeDelta::milliseconds(5);
        feed(&self.shell, self.cx, vec![BusEvent::Session(Arc::new(now))]);
        self.rest();
    }

    pub fn main_runs(&mut self, command: &str) {
        let id = self.shown();
        let session = self.cockpit.read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        });
        let runs = TracePayload::Command {
            command: command.to_owned(),
            exit_code: None,
            output: String::new(),
        };
        let event = trace(&session, TraceKind::Command, command).with_payload(runs);
        let event = event.with_timestamps(time::now(), None);
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        self.rest();
    }

    pub fn main_ends_with(&mut self, words: &str) {
        let id = self.shown();
        let mut last = self.cockpit.read_with(self.cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap();
            let said = told.items().iter().rev().find_map(|item| match item {
                TimelineItem::Text(event) => Some(TraceEvent::clone(event)),
                _ => None,
            });
            said.unwrap()
        });
        last.payload = TracePayload::Text {
            text: words.to_owned(),
        };
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(last))]);
        self.rest();
    }

    pub fn begins_another_team(&mut self) {
        let id = self.shown();
        let session = self.cockpit.read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        });
        let launch = TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: serde_json::json!({ "description": "Write the docs" }),
            output: Some(r#"{"status":"async_launched","agentId":"other"}"#.to_owned()),
            status: ToolStatus::Completed,
        };
        let told = [
            trace(&session, TraceKind::Prompt, "Now the docs"),
            trace(&session, TraceKind::Subagent, "Write the docs").with_payload(launch),
        ];
        let after = time::now() + TimeDelta::seconds(30);
        let told = told.into_iter().enumerate().map(|(at, event)| {
            let at = after + TimeDelta::seconds(at as i64);
            BusEvent::Trace(Arc::new(event.with_timestamps(at, Some(at))))
        });
        feed(&self.shell, self.cx, told.collect());
        self.rest();
    }

    pub fn narrows_unrested(&mut self, panel: Pixels) {
        self.cockpit
            .update(self.cx, |cockpit, cx| cockpit.size_panel(panel, cx));
        frame(self.cx);
        let is_as_wide = |window: &mut Window| {
            let gaps = px(island::at_the_side(f32::from(window.viewport_size().width)));
            window.find(ids::TEAM).bounds().size.width == panel - gaps
        };
        assert!(self.cx.update(|window, _| is_as_wide(window)), "it moved");
    }

    pub fn widens_to(&mut self, panel: Pixels) {
        self.narrows_unrested(panel);
        self.rest();
    }

    pub fn turn_to(&mut self, tab: PanelTab) {
        self.cockpit
            .update(self.cx, |cockpit, cx| cockpit.show_panel(tab, cx));
        frame(self.cx);
        frame(self.cx);
    }

    pub fn asks_for(&mut self, card: EventId, command: &str) {
        let id = self.shown();
        let mut event = self.cockpit.read_with(self.cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap();
            TraceEvent::clone(told.event(card).unwrap())
        });
        let TracePayload::Permission { asked, detail, .. } = &mut event.payload else {
            panic!("not a permission");
        };
        command.clone_into(detail);
        let asked = asked.as_mut().unwrap();
        command.clone_into(&mut asked.text);
        asked.wish = Some(Box::new(ade_core::wish::of(command)));
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
    }

    pub fn somebody_else_asks(&mut self, card: EventId, whose: usize) -> EventId {
        let (id, key) = (self.shown(), self.key(whose));
        let mut event = self.cockpit.read_with(self.cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap();
            TraceEvent::clone(told.event(card).unwrap())
        });
        event.id = EventId::new();
        event.parent_id = Some(key);
        event.agent_id = None;
        event.started_at += TimeDelta::seconds(1);
        let another = event.id;
        let TracePayload::Permission { request_id, .. } = &mut event.payload else {
            panic!("not a permission");
        };
        *request_id = another.to_string();
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        another
    }

    pub fn leave_the_chat_unrested(&mut self) {
        let id = self.shown();
        let session = self.cockpit.read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        });
        let notes = (0..NOTES_OVER_A_CARD).map(|at| {
            let note = trace(&session, TraceKind::Message, &format!("note {at}"));
            BusEvent::Trace(Arc::new(note.finished()))
        });
        feed(&self.shell, self.cx, notes.collect());
        let view = self
            .shell
            .read_with(self.cx, |shell, _| shell.session().clone());
        view.update(self.cx, |view, cx| view.jump_to_latest(cx));
        frame(self.cx);
    }

    pub fn leave_the_end(&mut self) {
        self.leave_the_chat_unrested();
        self.rest();
    }

    pub fn tab(&mut self) -> PanelTab {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.panel_tab())
    }

    pub fn opened(&mut self) -> Option<Option<EventId>> {
        self.team.read_with(self.cx, |team, _| team.opened())
    }

    pub fn wakeups(&mut self) -> (Rc<Cell<usize>>, Subscription) {
        let count = Rc::new(Cell::new(0));
        let heard = Rc::clone(&count);
        let team = self.team.clone();
        let watching = self
            .cx
            .update(|_, cx| cx.observe(&team, move |_, _| heard.set(heard.get() + 1)));
        (count, watching)
    }
}
