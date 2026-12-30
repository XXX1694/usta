use super::stage::{NARROW, WIDE, set};
use crate::support::pointer::bounds;
use crate::support::wakeups::live_for;
use ade_core::{AgentStatus, Scene, SessionId, time};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{ids, stage};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, TestAppContext, px};
use std::time::Duration;

#[gpui_kit::test]
fn a_session_without_a_team_has_no_tab_for_it(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert_eq!(set.tab(), PanelTab::Team);
    let other = set.cockpit.read_with(set.cx, |cockpit, cx| {
        assert_eq!(cockpit.panel_tabs(cx).count(), 6);
        let state = cockpit.state();
        let alone = |id: &SessionId| state.team(*id).is_none();
        state.sessions().iter().map(|it| it.id).find(alone).unwrap()
    });
    set.cockpit
        .update(set.cx, |cockpit, cx| cockpit.open_session(other, cx));
    set.rest();
    assert_eq!(set.tab(), PanelTab::Changes);
    let tabs = |cockpit: &Cockpit, cx: &App| cockpit.panel_tabs(cx).count();
    assert_eq!(
        set.cockpit.read_with(set.cx, tabs),
        5,
        "Changes, Preview, Terminal, Commits and Files"
    );
    assert!(!set.sees(ids::TEAM));
}

#[gpui_kit::test]
fn a_member_opens_with_its_report_and_leads_to_the_chat(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let storage = set.key(0);
    assert!(!set.sees(ids::TEAM_PAGE));
    set.click(ids::team_member(Some(storage)));
    assert!(set.sees(ids::TEAM_PAGE));
    assert!(set.sees(ids::team_file("lib/receipts/receipt_store.dart")));
    assert!(set.sees(ids::TEAM_CHANGES));

    set.click(ids::TEAM_IN_CHAT);
    let unfolded = set.shell.read_with(set.cx, |shell, cx| {
        shell.session().read(cx).is_expanded(storage)
    });
    assert!(unfolded, "its block in the chat is open");
    assert!(set.sees(ids::subagent(storage)), "and it is in sight");

    set.click(ids::TEAM_BACK);
    assert_eq!(set.opened(), None);
}

#[gpui_kit::test]
fn the_chat_leads_to_the_team_while_it_is_out_of_sight(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert!(!set.sees(ids::SESSION_TEAM), "it is beside the chat");
    set.press("cmd-shift-g");
    assert_eq!(set.tab(), PanelTab::Changes);
    let lead = set.key(0);
    set.click(ids::crew(lead));
    assert!(set.sees(ids::SESSION_TEAM));
    set.click(ids::SESSION_TEAM);
    assert_eq!(set.tab(), PanelTab::Team);
    set.press("cmd-shift-g");
    set.press("cmd-shift-t");
    assert_eq!(set.tab(), PanelTab::Team);
    set.click(ids::team_member(None));
    set.press("escape");
    assert_eq!(set.opened(), None, "the key brought the keyboard along");
}

#[gpui_kit::test]
fn a_file_of_two_agents_is_named_and_opens_its_changes(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let shared = ids::team_file("lib/expenses/expense.dart");
    assert!(set.sees(shared.clone()));
    set.click(shared);
    assert_eq!(set.tab(), PanelTab::Changes);
}

#[gpui_kit::test]
fn fifteen_agents_and_one_fit_a_narrow_window(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let main = ids::team_member(None);
    assert!(set.sees(main.clone()));
    let within = set.cx.update(|window, _| {
        let row = window.find(main).bounds();
        row.right() <= window.viewport_size().width && row.size.width > px(300.)
    });
    assert!(within);
    for _ in 0..20 {
        set.team.update(set.cx, |_, cx| cx.notify());
    }
    set.rest();
    let (last, nested) = (set.key(14), set.key(5));
    set.press("cmd-shift-t");
    set.press("end");
    set.press("up");
    set.press("enter");
    assert_eq!(set.opened(), None, "the last ones stood under a fold");
    set.press("end");
    set.press("up");
    set.press("enter");
    assert_eq!(set.opened(), Some(Some(last)));
    set.press("escape");
    set.press("home");
    for _ in 0..3 {
        set.press("down");
    }
    set.press("enter");
    assert_eq!(
        set.opened(),
        Some(Some(nested)),
        "whoever was called by another stands under it"
    );
}

#[gpui_kit::test]
fn one_number_of_agents_stands_on_the_screen(cx: &mut TestAppContext) {
    let mut crowd = set(Scene::TeamCrowd, WIDE, cx);
    assert_eq!(crowd.at_work(), 6, "three of nine only wait");
    let under_the_chat = crowd.label(ids::SESSION_THINKING);
    assert_eq!(under_the_chat, "Claude is waiting for agents");
    let main = crowd.label(ids::team_member(None));
    assert_eq!(main, "Main agent, Waits for agents");
    let lead = crowd.key(0);
    let told = [
        ids::crew(lead),
        ids::crew_told(lead),
        ids::TEAM_FIGURES.into(),
    ];
    for id in told {
        let told = crowd.label(id);
        assert!(!told.contains("5 agents"), "{told}");
    }
}

#[gpui_kit::test]
fn the_chat_and_the_team_call_an_agent_by_one_name(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let left = set
        .cx
        .update(|_, cx| stage::current(cx).unwrap().read(cx).cues_left());
    set.cue(left);
    set.rest();
    let lead = set.key(0);
    set.click(ids::crew(lead));
    for (at, name) in ["Builder 1", "Builder 2", "Builder 3", "Tester"]
        .into_iter()
        .enumerate()
    {
        let key = set.key(at);
        let in_the_chat = set.label(ids::subagent(key));
        let in_the_team = set.label(ids::team_member(Some(key)));
        assert!(in_the_chat.starts_with(name), "{in_the_chat}");
        assert!(in_the_team.starts_with(name), "{in_the_team}");
    }
    assert_eq!(set.told_time(0), "1m 24s");
}

#[gpui_kit::test]
fn a_long_report_of_the_check_does_not_bury_the_list(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamLong, NARROW, cx);
    let left = set
        .cx
        .update(|_, cx| stage::current(cx).unwrap().read(cx).cues_left());
    set.cue(left);
    set.rest();
    let last = ids::team_member(Some(set.key(3)));
    let (found, row, window) = set.cx.update(|window, _| {
        let found = window.find(ids::TEAM_FOUND).bounds();
        let row = window.find(last).bounds();
        (found, row, window.viewport_size())
    });
    assert!(found.size.height < px(110.), "{:?}", found.size.height);
    assert!(row.bottom() < window.height, "the last agent is in sight");
}

#[gpui_kit::test]
fn a_session_that_stands_still_has_nobody_at_work(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let why = "2 checks still fail";
    set.stands(AgentStatus::GateFailed, why);
    assert_eq!(set.at_work(), 0);
    assert!(set.label(ids::team_member(None)).contains(why));
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(5), set.cx);
    assert_eq!(count.get(), 0, "nothing works, so nothing wakes");
}

#[gpui_kit::test]
fn the_filter_of_the_messages_goes_with_its_team(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let left = set.cues_left();
    set.cue(left);
    set.rest();
    let first = set.key(0);
    set.team
        .update(set.cx, |team, cx| team.show_only_of(Some(first), cx));
    assert!(set.team.read_with(set.cx, |team, _| team.is_filtered()));
    set.begins_another_team();
    assert!(!set.team.read_with(set.cx, |team, _| team.is_filtered()));
}

#[gpui_kit::test]
fn a_turn_the_person_stopped_is_told_as_stopped(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.stands_with(|session| {
        session.agent_status = AgentStatus::Idle;
        session.activity = Some("Interrupted".to_owned());
    });
    let main = set.label(ids::team_member(None));
    assert!(main.contains("Stopped"), "{main}");
    assert_eq!(set.at_work(), 0);
}

fn opens_in_sight(window: (f32, f32), cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, window, cx);
    let lead = set.key(0);
    set.click(ids::crew(lead));
    let crew = set.cockpit.read_with(set.cx, |cockpit, _| {
        let session = cockpit.shown_session().unwrap();
        let team = cockpit.state().team(session).unwrap();
        let picture = team.picture(time::now());
        let keys = picture.members.iter().filter_map(|member| member.key());
        keys.collect::<Vec<_>>()
    });
    let feed = bounds(set.cx, ids::SESSION_TIMELINE).unwrap();
    let head = bounds(set.cx, ids::crew(lead)).unwrap();
    let rows = crew.into_iter();
    let rows = rows.filter_map(|key| bounds(set.cx, ids::subagent(key)));
    let ends = rows.map(|row| row.bottom()).max().unwrap();
    assert!(head.top() >= feed.top(), "{head:?} in {feed:?}");
    assert!(
        ends <= feed.bottom() || head.top() - feed.top() < px(40.),
        "it ends at {ends:?}, begins at {head:?}, in {feed:?}"
    );
}

#[gpui_kit::test]
fn an_opened_list_ends_in_sight(cx: &mut TestAppContext) {
    opens_in_sight(WIDE, cx);
}

#[gpui_kit::test]
fn an_opened_list_longer_than_the_chat_begins_on_top(cx: &mut TestAppContext) {
    opens_in_sight(NARROW, cx);
}
