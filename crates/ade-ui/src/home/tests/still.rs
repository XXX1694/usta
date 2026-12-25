use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::time::Duration;

use ade_core::{
    AgentKind, AgentStatus, BusRecv, Density, DiffStat, SessionId, SessionTask, TaskSession,
    TaskState, time,
};
use ade_words::{Tongue, here};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{Modifiers, TestAppContext, WeakEntity, px, size as sized};

use super::{Desk, LONGEST_WALK, RESTED, TICK, desk, edited, told};
use crate::home::PLACE;
use crate::home::row::Row;
use crate::home::shown::Shown;
use crate::{ids, prefs, text_size};

const WAITING: usize = 5;
const UNTIL_AGES_GROW: Duration = Duration::from_secs(21);
const A_MOMENT: Duration = Duration::from_millis(100);

type Rows = Rc<RefCell<HashMap<SessionId, WeakEntity<Row>>>>;

#[derive(Clone, Copy)]
pub(super) enum Who {
    Works,
    Waits(usize),
    Ready,
}

pub(super) struct Watched<'a> {
    desk: Desk<'a>,
    rows: Rows,
    works: TaskSession,
    waits: Vec<TaskSession>,
    ready: TaskSession,
    drawn: BTreeSet<SessionId>,
    read: BTreeMap<SessionId, Vec<String>>,
    now: DateTime<Utc>,
    tongue: Option<Box<dyn Any>>,
}

#[derive(Debug, PartialEq)]
struct Picture {
    elements: BTreeSet<String>,
    fills: Vec<String>,
}

fn step(title: &str, state: TaskState) -> SessionTask {
    SessionTask {
        state,
        ..SessionTask::new(title)
    }
}

pub(super) fn watched(cx: &mut TestAppContext) -> Watched<'_> {
    let now = time::now();
    time::hold(now);
    let rows = Rows::default();
    let born = Rc::clone(&rows);
    cx.update(|cx| {
        let watch = cx.observe_new::<Row>(move |row, _, cx| {
            born.borrow_mut().insert(row.shown.id, cx.weak_entity());
        });
        watch.detach();
    });
    let desk = desk(cx);
    let own = DiffStat {
        added: 12,
        removed: 3,
        files: 2,
    };
    let mut works = desk.session("Uneven splits", AgentStatus::Working);
    works = works.with_diff(own).with_tasks(vec![
        step("Read the sheet", TaskState::Done),
        step("Count the items", TaskState::InProgress),
        step("Write the test", TaskState::Pending),
    ]);
    works.slot = Some(1);
    works.turn_started_at = Some(now - TimeDelta::minutes(5));
    let mut ready = desk.session("Rate limits", AgentStatus::ReadyForReview);
    ready = ready.with_diff(own);
    ready.rested_at = Some(now - TimeDelta::minutes(3));
    let waits = (0..WAITING).map(|at| {
        let mut waits = desk.session(&format!("Choose port {at}"), AgentStatus::NeedsYou);
        waits.attention = Some(format!("Wants port 80{at}0"));
        waits
    });
    let waits: Vec<TaskSession> = waits.collect();
    let mut watched = Watched {
        desk,
        rows,
        works,
        waits,
        ready,
        drawn: BTreeSet::new(),
        read: BTreeMap::new(),
        now,
        tongue: None,
    };
    let all = watched.waits.iter().chain([&watched.works, &watched.ready]);
    let mut events: Vec<_> = all.map(told).collect();
    events.push(edited(&watched.ready));
    watched.desk.hears(events);
    watched
}

impl Watched<'_> {
    pub(super) fn of(&self, who: Who) -> &TaskSession {
        match who {
            Who::Works => &self.works,
            Who::Waits(at) => &self.waits[at],
            Who::Ready => &self.ready,
        }
    }

    fn shown(&mut self, who: Who) -> Shown {
        let row = self.rows.borrow()[&self.of(who).id].upgrade();
        let row = row.expect("the row is on Home");
        row.read_with(self.desk.cx, |row, _| row.shown.clone())
    }

    fn notes_what_was_drawn(&mut self) {
        let drawn = self.desk.cx.update(|window, _| texts(window));
        for id in self.rows.borrow().keys() {
            let card = ids::home_card(*id);
            let own = drawn.iter().filter(|text| text.path().contains(&card));
            let own: Vec<String> = own.map(|text| text.text().to_owned()).collect();
            if !own.is_empty() {
                self.drawn.insert(*id);
                self.read.insert(*id, own);
            }
        }
    }

    fn settles(&mut self) {
        self.notes_what_was_drawn();
        while self.desk.cx.executor().tick() {
            self.notes_what_was_drawn();
        }
    }

    pub(super) fn turns(&mut self, who: Who, change: impl FnOnce(&mut TaskSession)) {
        let session = match who {
            Who::Works => &mut self.works,
            Who::Waits(at) => &mut self.waits[at],
            Who::Ready => &mut self.ready,
        };
        change(session);
        session.updated_at += TimeDelta::milliseconds(1);
        let event = BusRecv::Event(told(session));
        let cockpit = self.desk.shell.read_with(self.desk.cx, |shell, _| {
            let cockpit = shell.cockpit();
            cockpit.clone()
        });
        cockpit.update(self.desk.cx, |cockpit, cx| cockpit.receive(vec![event], cx));
        self.settles();
    }

    fn lives_for(&mut self, time: Duration) {
        for _ in 0..time.as_millis() / A_MOMENT.as_millis() {
            self.desk.cx.executor().advance_clock(A_MOMENT);
            self.settles();
        }
    }

    fn glides(&mut self) {
        for _ in 0..RESTED {
            self.desk.cx.executor().advance_clock(TICK);
            self.desk
                .cx
                .update(|window, cx| window.simulate_next_frame(cx));
            self.settles();
        }
    }

    fn chooses(&mut self, change: impl FnOnce(&mut ade_core::Prefs)) {
        self.desk.cx.update(|_, cx| prefs::change(cx, change));
        self.settles();
    }

    fn is_made(&mut self, width: f32, height: f32) {
        self.desk.cx.simulate_resize(sized(px(width), px(height)));
        self.settles();
    }

    fn points_at(&mut self, who: Who) {
        let card = ids::home_card(self.of(who).id);
        let place = self
            .desk
            .cx
            .update(|window, _| window.find(card).bounds().center());
        let none = Modifiers::none();
        self.desk.cx.simulate_mouse_move(place, None, none);
        self.settles();
    }

    fn the_keyboard_comes_to(&mut self, who: Who) {
        let row = ids::session_menu(PLACE, self.of(who).id);
        for _ in 0..LONGEST_WALK {
            if self.desk.is_on(row.clone()) {
                return;
            }
            self.desk.press("tab");
        }
        panic!("Tab never reached the rows");
    }

    pub(super) fn stops_moving(&mut self) {
        self.chooses(|prefs| prefs.reduce_motion = Some(true));
    }

    pub(super) fn rests(&mut self, ticks: usize) {
        self.desk.pass(ticks);
        self.notes_what_was_drawn();
        for _ in 0..2 {
            self.drawn.clear();
            self.desk.shell.update(self.desk.cx, |_, cx| cx.notify());
            self.settles();
        }
    }

    fn picture(&mut self) -> Picture {
        self.desk.cx.update(|window, _| {
            let elements = window.elements();
            let fills = window.painted_quads().into_iter().map(|quad| {
                format!(
                    "{:?} {:?} {:?} {:?} {:?} {:?}",
                    quad.bounds,
                    quad.content_mask,
                    quad.background,
                    quad.border_color,
                    quad.corner_radii,
                    quad.border_widths
                )
            });
            let mut fills: Vec<String> = fills.collect();
            fills.sort_unstable();
            Picture {
                elements: elements.iter().map(|it| format!("{it:?}")).collect(),
                fills,
            }
        })
    }

    pub(super) fn is_as_fresh_as_a_full_redraw(&mut self, after: &str) {
        let kept = self.picture();
        self.desk.cx.update(|window, cx| window.render_frame(cx));
        let drawn = self.picture();
        let stale: Vec<_> = kept
            .elements
            .symmetric_difference(&drawn.elements)
            .collect();
        assert!(stale.is_empty(), "stale after {after}: {stale:#?}");
        assert_eq!(kept.fills, drawn.fills, "stale colours after {after}");
    }
}

macro_rules! compared {
    ($was:expr, $is:expr; $($field:ident)*) => {{
        let Shown { $($field),* } = $was;
        [$((stringify!($field), *$field != $is.$field)),*]
    }};
}

fn turned(was: &Shown, is: &Shown) -> [(&'static str, bool); 14] {
    compared!(was, is; id agent section sign is_seen name text spoken steps changed way age leaf hand)
}

struct Fact {
    name: &'static str,
    of: Who,
    before: fn(&mut Watched<'_>),
    change: fn(&mut Watched<'_>),
    is_visible: bool,
}

const fn fact(name: &'static str, of: Who, change: fn(&mut Watched<'_>)) -> Fact {
    Fact {
        name,
        of,
        before: |_| {},
        change,
        is_visible: true,
    }
}

const FACTS: [Fact; 18] = [
    fact("the step", Who::Works, |it| {
        it.turns(Who::Works, |session| {
            session.tasks[1].state = TaskState::Done;
            session.tasks[2].state = TaskState::InProgress;
        });
    }),
    fact("the figures of the change", Who::Works, |it| {
        it.turns(Who::Works, |session| session.diff.added = 40);
    }),
    fact("the question", Who::Waits(3), |it| {
        it.turns(Who::Waits(3), |session| {
            session.attention = Some("Wants to read the keys".to_owned());
        });
    }),
    fact("the name", Who::Works, |it| {
        it.turns(Who::Works, |session| session.title = "The bill".to_owned());
    }),
    fact("the time", Who::Works, |it| {
        time::hold(it.now + TimeDelta::minutes(10));
        it.lives_for(UNTIL_AGES_GROW);
    }),
    Fact {
        is_visible: false,
        ..fact("the agent", Who::Works, |it| {
            it.turns(Who::Works, |session| session.agent = AgentKind::Shell);
        })
    },
    Fact {
        is_visible: false,
        ..fact("a look at the result", Who::Ready, |it| {
            let seen = it.now + TimeDelta::minutes(20);
            it.turns(Who::Ready, |session| session.seen_at = Some(seen));
        })
    },
    fact("the order", Who::Waits(4), |it| {
        it.turns(Who::Waits(1), |session| {
            session.agent_status = AgentStatus::Idle;
        });
        it.glides();
    }),
    fact("the section", Who::Ready, |it| {
        it.turns(Who::Ready, |session| {
            session.agent_status = AgentStatus::GateFailed;
        });
        it.glides();
    }),
    fact("a pointer", Who::Works, |it| it.points_at(Who::Works)),
    fact("a pointer that went on", Who::Works, |it| {
        it.points_at(Who::Waits(4));
    }),
    Fact {
        before: |it| it.the_keyboard_comes_to(Who::Waits(0)),
        ..fact("the keyboard", Who::Waits(2), |it| {
            it.desk.cx.simulate_keystrokes("down");
            it.settles();
        })
    },
    fact("the theme", Who::Works, |it| {
        it.chooses(|prefs| prefs.look.theme = Some("light".to_owned()));
    }),
    fact("the accent", Who::Works, |it| {
        it.chooses(|prefs| prefs.look.accent = Some("#a377ee".to_owned()));
    }),
    fact("the tongue", Who::Waits(4), |it| {
        it.tongue = Some(Box::new(here(Tongue::Russian)));
        it.desk.cx.update(|_, cx| cx.refresh_windows());
        it.settles();
    }),
    fact("the size of the text", Who::Works, |it| {
        it.desk.cx.update(|_, cx| text_size::larger(cx));
        it.settles();
    }),
    fact("the density", Who::Works, |it| {
        it.chooses(|prefs| prefs.density = Density::Roomy);
    }),
    fact("the width", Who::Works, |it| it.is_made(880., 640.)),
];

#[gpui_kit::test]
fn a_row_changes_with_every_fact_it_shows(cx: &mut TestAppContext) {
    let mut home = watched(cx);
    let mut told = BTreeSet::new();
    for fact in FACTS {
        (fact.before)(&mut home);
        home.rests(RESTED);
        let (id, name) = (home.of(fact.of).id, fact.name);
        assert!(!home.drawn.contains(&id), "nothing moved before {name}");
        let was = home.shown(fact.of);
        let before = (home.picture(), home.read[&id].clone());
        (fact.change)(&mut home);
        assert!(home.drawn.contains(&id), "the row was not drawn for {name}");
        let is = home.shown(fact.of);
        if fact.is_visible {
            let after = (home.picture(), home.read[&id].clone());
            assert_ne!(before, after, "{name} is not on the screen");
        }
        home.is_as_fresh_as_a_full_redraw(name);
        let turned = turned(&was, &is).into_iter();
        told.extend(turned.filter(|(_, is_new)| *is_new).map(|(field, _)| field));
    }
    let shown = home.shown(Who::Works);
    let all = turned(&shown, &shown).map(|(field, _)| field);
    let untold: Vec<_> = all.iter().filter(|field| !told.contains(*field)).collect();
    assert_eq!(untold, [&"id"], "a fact of a row that nothing here changes");
}
