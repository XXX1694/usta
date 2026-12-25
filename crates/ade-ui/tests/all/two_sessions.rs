use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, Beside, BusEvent, EventBus, Layout, Project, SessionId, TaskSession};
use ade_ui::cockpit::{Cockpit, Half};
use ade_ui::{Shell, ids, layout_memory};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ClipboardItem, ElementId, Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size,
};

use crate::support::agent::{permission, ready, start, status, write, written};
use crate::support::kept::{BESIDE, choose};
use crate::support::keys::{bind, press};
use crate::support::pointer::{bounds, carry, click_twice, drop_on};
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{
    agent_says, agent_screen, feed, frame, open, open_on, open_session, project, session,
    use_fake_agent, wait_until,
};

const STANDS: usize = 40;
const ESC: &str = "^[";

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    harbor: Project,
    splits: TaskSession,
    table: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn two(harbor: &Project) -> [TaskSession; 2] {
    [
        session(harbor, "Uneven splits", AgentStatus::Working),
        session(harbor, "Invoice table", AgentStatus::Working),
    ]
}

fn told(harbor: &Project, sessions: &[TaskSession]) -> Vec<BusEvent> {
    let project = BusEvent::Project(Arc::new(harbor.clone()));
    let sessions = sessions.iter().cloned();
    let sessions = sessions.map(|session| BusEvent::Session(Arc::new(session)));
    std::iter::once(project).chain(sessions).collect()
}

fn side_by_side(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    let harbor = project("harbor_app");
    let [splits, table] = two(&harbor);
    feed(&shell, cx, told(&harbor, &[splits.clone(), table.clone()]));
    open_session(&shell, cx, splits.id);
    cockpit.update(cx, |cockpit, cx| cockpit.open_beside(table.id, cx));
    pass(STANDS, cx);
    Desk {
        shell,
        cockpit,
        harbor,
        splits,
        table,
        cx,
    }
}

fn stand(
    cockpit: &Entity<Cockpit>,
    cx: &VisualTestContext,
) -> (Option<SessionId>, Option<SessionId>) {
    cockpit.read_with(cx, |cockpit, _| {
        let (front, beside) = (cockpit.shown_session(), cockpit.beside_shown());
        match cockpit.front_half() {
            Half::Left => (front, beside),
            Half::Right => (beside, front),
        }
    })
}

impl Desk<'_> {
    fn active(&self) -> Option<SessionId> {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.shown_session())
    }

    fn stand(&self) -> (Option<SessionId>, Option<SessionId>) {
        stand(&self.cockpit, self.cx)
    }

    fn width(&mut self, id: impl Into<ElementId>) -> f32 {
        let id = id.into();
        self.cx
            .update(|window, _| window.find(id).bounds().size.width.into())
    }

    fn has(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn draft_of(&self, id: SessionId) -> Option<String> {
        self.shell.read_with(self.cx, |shell, cx| {
            shell.session().read(cx).draft_of(id, cx)
        })
    }
}

#[gpui_kit::test]
fn two_sessions_share_the_middle_and_the_columns_beside_give_way(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let both = (Some(desk.splits.id), Some(desk.table.id));
    assert_eq!(desk.stand(), both);
    for (window, each) in [(1440., 588.), (1000., 500.), (880., 440.)] {
        desk.cx.simulate_resize(size(px(window), px(700.)));
        pass(STANDS, desk.cx);
        let widths = [desk.width(ids::CHAT_FRONT), desk.width(ids::CHAT_BESIDE)];
        assert_eq!(widths, [each; 2], "in a window of {window}");
    }
    desk.cx.simulate_resize(size(px(1440.), px(900.)));
    press(desk.cx, "cmd-j");
    pass(STANDS, desk.cx);
    let widths = [desk.width(ids::CHAT_FRONT), desk.width(ids::CHAT_BESIDE)];
    assert_eq!(widths, [480.; 2], "the sidebar went for the panel");
    assert_eq!(desk.stand(), both);
}

#[gpui_kit::test]
fn the_first_click_only_makes_a_column_active(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let head = desk.cx.update(|window, _| {
        let closes = window.within(ids::CHAT_BESIDE).find(ids::CHAT_CLOSE);
        closes.bounds().center()
    });
    desk.cx.simulate_click(head, Modifiers::default());
    pass(STANDS, desk.cx);
    let both = (Some(desk.splits.id), Some(desk.table.id));
    assert_eq!(desk.stand(), both, "nothing was closed");
    assert_eq!(desk.active(), Some(desk.table.id));

    desk.cx.simulate_click(head, Modifiers::default());
    pass(STANDS, desk.cx);
    assert_eq!(
        desk.active(),
        Some(desk.splits.id),
        "the second click closes"
    );
    assert!(!desk.has(ids::CHAT_BESIDE));
}

#[gpui_kit::test]
fn keys_and_the_list_lead_from_column_to_column(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let both = (Some(desk.splits.id), Some(desk.table.id));
    press(desk.cx, "cmd-alt-right");
    assert_eq!((desk.active(), desk.stand()), (both.1, both));
    press(desk.cx, "cmd-alt-right");
    assert_eq!((desk.active(), desk.stand()), (both.1, both));
    press(desk.cx, "cmd-alt-left");
    assert_eq!((desk.active(), desk.stand()), (both.0, both));

    open_session(&desk.shell, desk.cx, desk.table.id);
    assert_eq!((desk.active(), desk.stand()), (both.1, both), "never twice");
    let third = session(&desk.harbor, "Empty state", AgentStatus::Working);
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Session(Arc::new(third.clone()))],
    );
    open_session(&desk.shell, desk.cx, third.id);
    assert_eq!(desk.stand(), (both.0, Some(third.id)));

    press(desk.cx, "cmd-shift-\\");
    pass(STANDS, desk.cx);
    assert_eq!(desk.active(), both.0);
    press(desk.cx, "cmd-\\");
    pass(STANDS, desk.cx);
    assert_eq!(
        desk.stand(),
        (both.0, Some(third.id)),
        "the one just closed"
    );

    press(desk.cx, "cmd-shift-h");
    assert!(!desk.has(ids::CHAT_BESIDE));
    open_session(&desk.shell, desk.cx, desk.splits.id);
    assert_eq!(desk.stand(), (both.0, Some(third.id)), "both come back");
}

#[gpui_kit::test]
fn a_session_opens_beside_from_its_menu_and_by_a_click_with_option(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let (splits, table) = (Some(desk.splits.id), desk.table.id);
    let third = session(&desk.harbor, "Empty state", AgentStatus::Working);
    let told = vec![BusEvent::Session(Arc::new(third.clone()))];
    feed(&desk.shell, desk.cx, told);
    choose(desk.cx, third.id, BESIDE);
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, Some(third.id)));

    desk.cx.update(|window, cx| {
        window.click_with_modifiers(ids::sidebar_session(table), Modifiers::alt(), cx);
    });
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, Some(table)));
}

#[gpui_kit::test]
fn a_row_carried_to_the_right_half_of_the_chat_opens_there(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let (splits, table) = (Some(desk.splits.id), desk.table.id);
    press(desk.cx, "cmd-alt-right");
    press(desk.cx, "cmd-shift-\\");
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, None));
    let row = bounds(desk.cx, ids::sidebar_session(table)).unwrap();
    let head = bounds(desk.cx, ids::SESSION_HEAD).unwrap();
    let middle = head.bottom() + px(260.);
    let left = point(head.left() + head.size.width * 0.25, middle);
    carry(desk.cx, row.center(), left);
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, None), "the left half takes nothing");

    let right = point(head.right() - head.size.width * 0.2, middle);
    carry(desk.cx, row.center(), right);
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, Some(table)));
    assert!(
        !desk.has(ids::CHAT_LANDING),
        "the outline goes with the row"
    );
}

#[gpui_kit::test]
fn the_border_goes_with_the_pointer_and_two_clicks_share_evenly(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let border = bounds(desk.cx, ids::CHAT_BORDER).unwrap().center();
    carry(desk.cx, border, border + point(px(100.), px(0.)));
    pass(STANDS, desk.cx);
    let (left, right) = (desk.width(ids::CHAT_FRONT), desk.width(ids::CHAT_BESIDE));
    assert!(
        (left - 688.).abs() < 3. && (left + right - 1176.).abs() < 1.,
        "{left}, {right}"
    );
    let far = border - point(px(900.), px(0.));
    let border = bounds(desk.cx, ids::CHAT_BORDER).unwrap().center();
    carry(desk.cx, border, far);
    pass(STANDS, desk.cx);
    assert_eq!(desk.width(ids::CHAT_FRONT), 440., "never narrower");

    let border = bounds(desk.cx, ids::CHAT_BORDER).unwrap().center();
    click_twice(desk.cx, border);
    pass(STANDS, desk.cx);
    assert_eq!(desk.width(ids::CHAT_FRONT), 588.);
}

#[gpui_kit::test]
fn a_card_in_the_quiet_column_is_answered_by_the_second_click(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let table = desk.table.id;
    permission(&desk.shell, table, desk.cx);
    let_cards_rest(desk.cx);
    let card = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(table).unwrap();
        timeline.awaiting_user().unwrap().key()
    });
    let allow = ids::permission_action(card, "allow");
    let place = bounds(desk.cx, allow.clone()).expect("the card is seen whole");
    let is_sent = |cx: &mut VisualTestContext| {
        desk.shell
            .read_with(cx, |shell, cx| shell.session().read(cx).has_replied(card))
    };
    desk.cx.simulate_click(place.center(), Modifiers::default());
    pass(STANDS, desk.cx);
    assert!(!is_sent(desk.cx), "the first click only turns to it");
    assert_eq!(desk.active(), Some(table));

    let_cards_rest(desk.cx);
    let place = bounds(desk.cx, allow).unwrap();
    desk.cx.simulate_click(place.center(), Modifiers::default());
    assert!(is_sent(desk.cx));
}

#[gpui_kit::test]
fn who_waits_in_the_other_column_is_reached_there(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let table = desk.table.id;
    status(&desk.shell, table, AgentStatus::NeedsYou, desk.cx);
    press(desk.cx, "cmd-shift-a");
    let both = (Some(desk.splits.id), Some(desk.table.id));
    assert_eq!((desk.active(), desk.stand()), (both.1, both));
}

#[gpui_kit::test]
fn what_is_typed_and_pasted_stays_with_the_active_session(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let (splits, table) = (desk.splits.id, desk.table.id);
    press(desk.cx, "cmd-l");
    desk.cx.update(|window, cx| window.input("round up", cx));
    let clip = ClipboardItem::new_string(" to a cent".to_owned());
    desk.cx.update(|_, cx| cx.write_to_clipboard(clip));
    press(desk.cx, "cmd-v");
    assert_eq!(written(&desk.shell, desk.cx), "round up to a cent");
    assert_eq!(desk.draft_of(table), None);

    press(desk.cx, "cmd-alt-right");
    assert_eq!(written(&desk.shell, desk.cx), "");
    assert_eq!(desk.draft_of(splits).as_deref(), Some("round up to a cent"));
    desk.cx.update(|window, cx| window.input("sticky", cx));
    press(desk.cx, "cmd-alt-left");
    assert_eq!(written(&desk.shell, desk.cx), "round up to a cent");
    assert_eq!(desk.draft_of(table).as_deref(), Some("sticky"));
}

#[gpui_kit::test]
fn a_file_dropped_on_the_other_column_goes_to_the_active_one(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let files = vec![PathBuf::from("/work/harbor_app/lib/split.dart")];
    drop_on(desk.cx, ids::CHAT_COVER, files.clone());
    pass(STANDS, desk.cx);
    let attached = |id: SessionId| {
        desk.shell
            .read_with(desk.cx, |shell, cx| shell.session().read(cx).attached(id))
    };
    assert_eq!(attached(desk.splits.id), files);
    assert!(attached(desk.table.id).is_empty());
}

#[gpui_kit::test]
fn enter_and_stop_reach_only_the_active_agent(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, first) = ready(&shell, folder.path(), cx);
    let second = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the second agent to start", |cx| {
        agent_screen(&shell, second, cx).contains("ready")
    });
    agent_says(&shell, cx, second, ade_core::PermissionMode::Default);
    cockpit.update(cx, |cockpit, cx| cockpit.open_beside(first, cx));
    pass(STANDS, cx);
    assert_eq!(stand(&cockpit, cx), (Some(second), Some(first)));

    write(cx, "round it up", "enter");
    wait_until(cx, "the words to reach the agent", |cx| {
        agent_screen(&shell, second, cx).contains("round it up")
    });
    for id in [first, second] {
        status(&shell, id, AgentStatus::Working, cx);
    }
    write(cx, "", "escape");
    wait_until(cx, "the escape to reach the agent", |cx| {
        agent_screen(&shell, second, cx).contains(ESC)
    });
    let quiet = agent_screen(&shell, first, cx);
    assert!(!quiet.contains("round it up") && !quiet.contains(ESC));
}

#[gpui_kit::test]
fn a_column_closes_with_its_session_and_the_other_stays(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let (splits, table) = (desk.splits.id, desk.table.id);
    press(desk.cx, "cmd-shift-\\");
    pass(STANDS, desk.cx);
    assert_eq!((desk.active(), desk.stand().0), (Some(table), None));
    let is_there = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        cockpit.state().session(splits).is_some()
    });
    assert!(is_there, "its agent goes on");

    press(desk.cx, "cmd-\\");
    pass(STANDS, desk.cx);
    let both = (Some(table), Some(splits));
    assert_eq!((desk.active(), desk.stand()), (Some(table), both));
    feed(&desk.shell, desk.cx, vec![BusEvent::SessionDeleted(table)]);
    pass(STANDS, desk.cx);
    assert_eq!(desk.active(), Some(splits));
    frame(desk.cx);
}

#[gpui_kit::test]
fn two_sessions_are_there_again_after_a_restart(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let [splits, table] = two(&harbor);
    let kept = Beside {
        session: table.id,
        other: splits.id,
        share: 0.5,
        is_right: true,
    };
    let layout = Layout {
        beside: Some(kept.clone()),
        ..Layout::default()
    };
    cx.update(|cx| layout_memory::install(None, layout, cx));
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    let both = (Some(splits.id), Some(table.id));
    feed(&shell, cx, told(&harbor, &[splits, table.clone()]));
    let remembered = cx.update(|_, cx| layout_memory::current(cx).beside);
    assert_eq!(remembered, Some(kept), "before anything is opened");
    open_session(&shell, cx, table.id);
    assert_eq!(stand(&cockpit, cx), both);
}
