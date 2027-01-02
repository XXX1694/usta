use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, DiffStat, GateStatus, PlanUsage, SessionTask, Spent, TaskSession,
    TextSize,
};
use ade_ui::look::ActiveLook as _;
use ade_ui::{Shell, ids, prefs};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, point, px, size};

use crate::support::pointer::{bounds, ground_on_top};
use crate::support::wakeups::{nudge, pass};
use crate::support::{feed, open, project, session};

pub(super) const SETTLED: usize = 90;
const AT_REST: usize = 120;

fn told(session: &TaskSession) -> BusEvent {
    BusEvent::Session(Arc::new(session.clone()))
}

pub(super) fn home<'a>(
    sessions: &[&TaskSession],
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = BusEvent::Project(Arc::new(project("harbor_app")));
    let events = [harbor]
        .into_iter()
        .chain(sessions.iter().map(|it| told(it)));
    feed(&shell, cx, events.collect());
    pass(SETTLED, cx);
    (shell, cx)
}

pub(super) fn said_in(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Vec<String> {
    let id = id.into();
    cx.update(|window, _| {
        let drawn = texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&id));
        own.map(|text| text.text().to_owned()).collect()
    })
}

fn four(harbor: &ade_core::Project) -> [TaskSession; 4] {
    let asks = session(harbor, "Biometric unlock", AgentStatus::NeedsYou);
    let waits = session(harbor, "Invoice table", AgentStatus::NeedsYou);
    let works = session(harbor, "Uneven splits", AgentStatus::Working);
    let ready = session(harbor, "Rate limit", AgentStatus::ReadyForReview);
    [asks, waits, works, ready]
}

#[gpui_kit::test]
fn the_overview_says_what_the_sessions_of_home_stand_at(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let [asks, _, mut works, mut ready] = four(&harbor);
    works.branch = Some("feature/uneven-splits".to_owned());
    works.gate_status = GateStatus::Failed;
    works.plan = Some(PlanUsage {
        five_hour_percent: Some(41),
        weekly_percent: Some(18),
        ..PlanUsage::default()
    });
    ready.branch = Some("feature/rate-limit".to_owned());
    ready.gate_status = GateStatus::Passed;
    let (shell, cx) = home(&[&asks, &works, &ready], cx);
    let checks = cx.update(|window, _| window.find(ids::HOME_CHECKS).label().map(str::to_owned));
    assert_eq!(
        checks.as_deref(),
        Some("1 of 2 passed"),
        "a check that fell is no pass"
    );
    assert_eq!(
        said_in(cx, ids::HOME_CHECKS),
        ["Checks failed in 1 session"],
        "the head says what they came to"
    );
    for with_a_branch in [&works, &ready] {
        let row = said_in(cx, ids::branch_on_home(with_a_branch.id));
        let name = with_a_branch.branch.clone().unwrap_or_default();
        assert!(row.contains(&name), "{row:?}");
    }
    let without = bounds(cx, ids::branch_on_home(asks.id));
    assert_eq!(without, None, "a session without a branch has no row");
    assert_eq!(
        bounds(cx, ids::HOME_SPEND),
        None,
        "the strip says the limits, and there is no cost"
    );
    ready.spent = Some(Spent {
        dollars: 2.5,
        ..Spent::default()
    });
    ready.touch();
    feed(&shell, cx, vec![told(&ready)]);
    pass(SETTLED, cx);
    let spend = said_in(cx, ids::HOME_SPEND);
    assert_eq!(spend.len(), 1, "{spend:?}");
    assert!(
        spend[0].contains("2.50"),
        "what these sessions cost: {spend:?}"
    );
}

#[gpui_kit::test]
fn the_capsule_of_a_lane_says_how_many_it_holds_as_the_sentence_does(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let [asks, waits, works, ready] = four(&harbor);
    let (_, cx) = home(&[&asks, &waits, &works, &ready], cx);
    let counts =
        ["needs-you", "working", "review"].map(|lane| said_in(cx, ids::home_section(lane)));
    assert_eq!(counts, [["2"], ["1"], ["1"]]);
    let sentence = said_in(cx, ids::HOME_HEADLINE).join(" ");
    assert!(sentence.starts_with("Two need you."), "{sentence}");
}

#[gpui_kit::test]
fn home_lies_on_the_glass_of_the_window_and_its_islands_ask_for_no_frames(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let [_, _, works, ready] = four(&harbor);
    let (_, cx) = home(&[&works, &ready], cx);
    let lanes = ["working", "review"].map(|lane| bounds(cx, ids::home_lane(lane)).unwrap());
    let island = bounds(cx, ids::home_card(works.id)).unwrap();
    let between = point(
        (lanes[0].right() + lanes[1].left()) / 2.,
        island.top() + island.size.height / 2.,
    );
    let glass = cx.update(|_, cx| cx.look().glass);
    assert_eq!(
        ground_on_top(cx, between),
        Some(glass.field.into()),
        "between two islands there is the field of the window, no sheet"
    );
    let under = point(island.left() + px(4.), island.bottom() + px(40.));
    assert_eq!(ground_on_top(cx, under), Some(glass.field.into()));
    let asked: usize = (0..AT_REST).map(|_| nudge(cx)).sum();
    assert_eq!(
        asked, 0,
        "an island at work and one that is ready stand still"
    );
}

#[gpui_kit::test]
fn past_eight_branches_the_overview_says_how_many_more(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let sessions: Vec<TaskSession> = (0..10)
        .map(|at| {
            let mut works = session(&harbor, &format!("Task {at}"), AgentStatus::Working);
            works.branch = Some(format!("feature/task-{at}"));
            works
        })
        .collect();
    let all: Vec<&TaskSession> = sessions.iter().collect();
    let (_, cx) = home(&all, cx);
    let rows = sessions.iter().filter(|session| {
        let row = ids::branch_on_home(session.id);
        cx.update(|window, _| window.try_find(row).is_some())
    });
    assert_eq!(rows.count(), 8, "eight branches at once");
    let said = said_in(cx, ids::HOME_BRANCHES);
    assert!(
        said.iter().any(|said| said == "2 more"),
        "the two that are left are counted: {said:?}"
    );
}

#[gpui_kit::test]
fn the_request_of_a_waiting_island_is_told_whole_under_the_pointer(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let asks = session(&harbor, "Biometric unlock", AgentStatus::NeedsYou);
    let mut waits = session(&harbor, "Invoice table", AgentStatus::NeedsYou);
    let whole = "Wants to install a package and run other commands, then rebuild the lockfile \
                 of the whole workspace and push it";
    waits.attention = Some(whole.to_owned());
    let (_, cx) = home(&[&asks, &waits], cx);
    let told = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let said = texts(window).into_iter();
            said.filter(|text| text.text() == whole).count()
        })
    };
    assert_eq!(told(cx), 1, "the island says it, cut to its lines");
    let words = ids::session_words("home", waits.id);
    cx.update(|window, cx| window.hover(words, cx));
    pass(1, cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    cx.run_until_parked();
    pass(2, cx);
    assert_eq!(told(cx), 2, "and the pointer is told all of it");
}

fn is_seen(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

#[gpui_kit::test]
fn a_branch_keeps_its_whole_name_and_its_count_of_lines_leaves_first(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let with_a_branch = |name: &str| {
        let mut works = session(&harbor, name, AgentStatus::Working);
        works.branch = Some(name.to_owned());
        works.slot = Some(1);
        works.diff = DiffStat {
            files: 2,
            added: 99,
            removed: 10,
        };
        works
    };
    let short = with_a_branch("feature/tax");
    let long = with_a_branch("feature/rate-limits-of-the-accounts");
    let (_, cx) = home(&[&short, &long], cx);
    assert!(is_seen(cx, ids::lines_of("overview", short.id)));
    assert!(!is_seen(cx, ids::lines_of("overview", long.id)));
    let of_the_long_one = ids::branch_on_home(long.id);
    let row = bounds(cx, of_the_long_one.clone()).unwrap();
    let words = cx.update(|window, _| {
        let words = texts(window).into_iter();
        let words = words.filter(|text| text.path().contains(&of_the_long_one));
        words.map(|text| text.bounds()).collect::<Vec<_>>()
    });
    let [name, state] = words[..] else {
        panic!("a name and a state: {words:?}")
    };
    assert!(name.right() <= state.left() && state.right() <= row.right());
}

#[gpui_kit::test]
fn the_road_of_steps_leaves_whole_and_the_time_stays_on_the_card(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let mut works = session(&harbor, "Uneven splits", AgentStatus::Working);
    works.tasks = (0..5).map(|at| SessionTask::new(format!("{at}"))).collect();
    works.slot = Some(1);
    works.diff = DiffStat {
        files: 2,
        added: 9999,
        removed: 1000,
    };
    let (_, cx) = home(&[&works], cx);
    let road = ids::road_of_steps("home", works.id);
    assert!(is_seen(cx, road.clone()));
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.text_size = TextSize::nearest(130)));
    cx.simulate_resize(size(px(1000.), px(700.)));
    pass(SETTLED, cx);
    assert!(!is_seen(cx, road));
    let card = bounds(cx, ids::home_card(works.id)).unwrap();
    let card_id = ids::home_card(works.id);
    let last = cx.update(|window, _| {
        let words = texts(window).into_iter();
        let words = words.filter(|text| text.visible() && text.path().contains(&card_id));
        words
            .map(|text| text.bounds().right())
            .fold(px(0.), |far, at| far.max(at))
    });
    assert!(last <= card.right() - px(12.), "{last:?} in {card:?}");
}
