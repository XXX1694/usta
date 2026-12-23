use crate::support::wakeups::pass;
use crate::support::{feed, frame, keys, open_on};
use ade_core::{
    BusEvent, EventBus, EventId, Scene, SessionId, Standing, TraceEvent, TracePayload, time,
};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::team::TeamView;
use ade_ui::{Shell, stage};
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    ElementId, Entity, Subscription, TestAppContext, VisualTestContext, Window, px, size,
};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

const SETTLED: usize = 90;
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

    pub fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        self.rest();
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

    pub fn glance(&mut self) -> (usize, bool) {
        self.team.read_with(self.cx, TeamView::at_a_glance)
    }

    pub fn question(&mut self) -> EventId {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap();
            told.awaiting_user().unwrap().key()
        })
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
        command.clone_into(&mut asked.as_mut().unwrap().text);
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
    }

    pub fn leave_the_chat_unrested(&mut self) {
        let id = self.shown();
        let first = self.cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.state().timeline(id).unwrap().items()[0].key()
        });
        let session = self
            .shell
            .read_with(self.cx, |shell, _| shell.session().clone());
        session.update(self.cx, |session, cx| assert!(session.go_to(first, cx)));
        frame(self.cx);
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
