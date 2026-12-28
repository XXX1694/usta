use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use ade_core::forge::{Followed, Repo};
use ade_core::{
    AgentKind, AgentStatus, BusEvent, Density, QueueDraft, QueueStep, QueuedTask, TaskState,
    TraceEvent, TraceKind, TracePayload, time,
};
use ade_words::{Tongue, here};
use chrono::TimeDelta;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;
use serde_json::json;

use super::RESTED;
use super::watched::{Watched, Who, watched};
use crate::home::shown::Shown;
use crate::{ids, text_size};

const UNTIL_AGES_GROW: Duration = Duration::from_secs(21);

macro_rules! compared {
    ($was:expr, $is:expr; $($field:ident)*) => {{
        let Shown { $($field),* } = $was;
        [$((stringify!($field), *$field != $is.$field)),*]
    }};
}

fn turned(was: &Shown, is: &Shown) -> [(&'static str, bool); 16] {
    compared!(was, is; id agent section sign is_seen name place waits text spoken steps work changed way age hand)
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

fn pr_that(says: &str, review: &str) -> Followed {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    let mut followed = Followed::found(&id, "feature/splits");
    let seen = json!({
        "url": id.page(), "id": id, "title": "Rate limits", "state": "open",
        "is_draft": false, "head": "1a2b3c4d5e6f", "branch": "feature/splits", "base": "main",
        "from_a_fork": false, "joins": "yes", "gate": "open", "review": review,
        "checks": [{ "name": "test", "group": "ci", "outcome": says }],
        "files": 8, "added": 99, "removed": 10, "commit_count": 3,
        "changed_at": "2026-12-24T17:39:09Z",
    });
    followed.seen = Some(serde_json::from_value(seen).unwrap());
    followed
}

fn follows(it: &mut Watched<'_>, says: &str, review: &str) {
    let followed = Arc::new(pr_that(says, review));
    it.hears(BusEvent::Forge(it.of(Who::Ready).id, Some(followed)));
}

const FACTS: [Fact; 21] = [
    fact("a request on the line", Who::Works, |it| {
        let of = it.of(Who::Works).clone();
        let asked = TraceEvent::new(of.id, of.stage, "claude", TraceKind::Prompt, "Round it");
        let text = "Round it".to_owned();
        let asked = asked.with_payload(TracePayload::Text { text }).finished();
        it.hears(BusEvent::Trace(Arc::new(asked)));
    }),
    fact("the step", Who::Works, |it| {
        it.turns(Who::Works, |session| {
            session.tasks[1].state = TaskState::Done;
            session.tasks[2].state = TaskState::InProgress;
        });
    }),
    fact("the figures of the change", Who::Ready, |it| {
        it.turns(Who::Ready, |session| session.diff.added = 40);
    }),
    fact("the question", Who::Waits(3), |it| {
        it.turns(Who::Waits(3), |session| {
            session.attention = Some("Wants to read the keys".to_owned());
        });
    }),
    fact("the project", Who::Works, |it| {
        let mut project = it.desk.project.clone();
        project.name = "harbour".to_owned();
        it.hears(BusEvent::Project(Arc::new(project)));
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
    fact("the pull request", Who::Ready, |it| {
        follows(it, "failed", "not_needed");
        it.glides();
    }),
    fact("the way to the pull request", Who::Ready, |it| {
        follows(it, "passed", "changes_requested");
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
    Fact {
        is_visible: false,
        ..fact("the accent", Who::Works, |it| {
            it.chooses(|prefs| prefs.look.accent = Some("#a377ee".to_owned()));
        })
    },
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
];

#[gpui_kit::test]
fn an_island_is_as_fresh_as_a_full_redraw_when_the_window_is_made_narrow(cx: &mut TestAppContext) {
    let mut home = watched(cx);
    home.rests(RESTED);
    let card = ids::home_card(home.of(Who::Works).id);
    let width = |home: &mut Watched<'_>| {
        let card = card.clone();
        let wide = |window: &mut gpui_kit::Window| window.find(card).bounds().size.width;
        home.desk.cx.update(|window, _| wide(window))
    };
    let was = width(&mut home);
    home.is_made(880., 640.);
    assert_ne!(width(&mut home), was, "its lane has another width");
    home.is_as_fresh_as_a_full_redraw("the width");
}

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

#[gpui_kit::test]
fn a_session_the_queue_tells_of_is_a_row_again_once_it_was_seen(cx: &mut TestAppContext) {
    let mut home = watched(cx);
    home.stops_moving();
    home.rests(1);
    let ready = home.of(Who::Ready).clone();
    let project = ready.project_id.unwrap();
    let draft = QueueDraft::new(project, "Limit the rate");
    let mut task = QueuedTask::new(draft, 0, home.now);
    (task.session_id, task.step) = (Some(ready.id), QueueStep::Done);
    task.ended_at = Some(home.now);
    let is_a_row = |home: &mut Watched<'_>| home.desk.sees(ids::home_card(ready.id));
    assert!(is_a_row(&mut home));

    home.hears(BusEvent::QueueTask(Arc::new(task.clone())));
    assert!(!is_a_row(&mut home), "the news of the night tells of it");
    home.is_as_fresh_as_a_full_redraw("a task of the night has ended");

    home.rests(1);
    task.seen_at = Some(home.now);
    home.hears(BusEvent::QueueTask(Arc::new(task)));
    assert!(is_a_row(&mut home));
    assert!(home.drawn.contains(&ready.id));
    home.is_as_fresh_as_a_full_redraw("the news of the night were seen");
}

#[gpui_kit::test]
fn a_screen_reader_hears_a_row_that_rests(cx: &mut TestAppContext) {
    let mut home = watched(cx);
    home.stops_moving();
    home.desk.cx.simulate_accessibility_activation();
    home.rests(1);
    let told = home.shown(Who::Works).spoken;
    let heard = home
        .desk
        .cx
        .update(|window, _| window.debug_a11y_tree_json());
    assert!(heard.is_some_and(|tree| tree.contains(&*told)), "{told}");
}
