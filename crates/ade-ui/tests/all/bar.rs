use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, DiffStat, Ended, GateStatus, PlanUsage, Proof, ProvenChange,
    ProvenCheck, TaskSession, ToolStatus, TraceKind, TracePayload, time,
};
use ade_git::{ChangeKind, FileDiff, Snapshot};
use ade_ui::bar::cell::What;
use ade_ui::cockpit::{CenterView, Cockpit, GitView, PanelTab};
use ade_ui::{Shell, ids, prefs};
use ade_words::{Tongue, here};
use chrono::TimeDelta;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, Subscription, TestAppContext, VisualTestContext, px, size};

use crate::own_process::ran_in_its_own_process;
use crate::support::keys::{bind, has_focus, press};
use crate::support::settings::click;
use crate::support::wakeups::{TICK, let_cards_rest, pass};
use crate::support::{command, feed, frame, open, open_session, project, session, trace};

const BRANCH: &str = "feature/uneven-splits";

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    chat: TaskSession,
    asks: TaskSession,
    drawn: Rc<Cell<usize>>,
    _counts: Subscription,
    cx: &'a mut VisualTestContext,
}

fn plan(five_hours: u8) -> PlanUsage {
    PlanUsage {
        five_hour_percent: Some(five_hours),
        weekly_percent: Some(12),
        five_hour_resets_at: Some(time::now() + TimeDelta::hours(2)),
        weekly_resets_at: None,
    }
}

fn git(root: &Path, added: u32, ahead: u32) -> GitView {
    let file = FileDiff {
        path: "lib/bill.dart".to_owned(),
        old_path: None,
        kind: ChangeKind::Modified,
        staged: false,
        added,
        removed: 9,
        binary: false,
        too_large: false,
        not_here: false,
        stamp: None,
        hunks: Vec::new(),
    };
    GitView {
        snapshot: Snapshot {
            root: root.to_owned(),
            branch: Some(BRANCH.to_owned()),
            head: Some("3f9c2ab".to_owned()),
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: Some("origin/feature".to_owned()),
            ahead,
            behind: 0,
            files: Vec::new(),
        },
        files: vec![file],
        base: Some("main".to_owned()),
        unmerged: 0,
        remote: true,
        server: Some("GitHub"),
        repo: None,
        under_way: None,
        merging: None,
        made: Vec::new(),
        earlier: Vec::new(),
    }
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut chat = session(&harbor, "Uneven splits", AgentStatus::Working);
    chat.project_root = "/work/uneven".into();
    chat.plan = Some(plan(41));
    let asks = session(&harbor, "Coupons", AgentStatus::NeedsYou);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(asks.clone())),
        BusEvent::Session(Arc::new(chat.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, chat.id);
    let root = chat.project_root.clone();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_git(root.clone(), git(&root, 61, 1), cx);
    });
    let drawn = Rc::new(Cell::new(0));
    let bar = shell.read_with(cx, |shell, _| shell.bar().clone());
    let seen = Rc::clone(&drawn);
    let counts = cx.update(|_, cx| cx.observe(&bar, move |_, _| seen.set(seen.get() + 1)));
    let mut desk = Desk {
        shell,
        cockpit,
        chat,
        asks,
        drawn,
        _counts: counts,
        cx,
    };
    desk.rests();
    desk
}

impl Desk<'_> {
    fn rests(&mut self) {
        let_cards_rest(self.cx);
        pass(60, self.cx);
    }

    fn drawn_after(&mut self, change: impl FnOnce(&mut Self)) -> usize {
        self.rests();
        self.drawn.set(0);
        change(self);
        self.cx.run_until_parked();
        self.drawn.get()
    }

    fn says(&mut self, id: &'static str) -> String {
        self.cx.update(|window, _| {
            let texts = texts(window).into_iter();
            let own = texts.filter(|text| text.path().contains(&ElementId::from(id)));
            let own: Vec<String> = own.map(|text| text.text().to_string()).collect();
            own.join(" ")
        })
    }

    fn spoken(&mut self, id: &'static str) -> String {
        self.cx.update(|window, _| {
            let found = window.find(id);
            found.label().map(ToString::to_string).unwrap_or_default()
        })
    }

    fn shows(&mut self, id: &'static str) -> bool {
        self.cx
            .update(|window, _| window.try_find(id).is_some_and(|it| it.visible()))
    }

    fn edits(&mut self, added: u32) {
        let root = self.chat.project_root.clone();
        self.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.show_git(root.clone(), git(&root, added, 1), cx);
        });
    }

    fn turns(&mut self, turn: impl FnOnce(&mut TaskSession)) {
        turn(&mut self.chat);
        self.chat.touch();
        self.chat.updated_at += TimeDelta::milliseconds(5);
        let event = BusEvent::Session(Arc::new(self.chat.clone()));
        feed(&self.shell, self.cx, vec![event]);
    }

    fn view(&mut self) -> CenterView {
        self.cockpit.read_with(self.cx, |cockpit, _| cockpit.view())
    }
}

#[gpui_kit::test]
fn the_bar_says_where_i_am_and_how_the_machine_is(cx: &mut TestAppContext) {
    if ran_in_its_own_process() {
        return;
    }
    let mut desk = desk(cx);
    assert_eq!(desk.says(ids::BAR_BRANCH), format!("{BRANCH} ↑1"));
    assert_eq!(desk.says(ids::BAR_CHANGES), "1 file +61 −9");
    assert_eq!(
        desk.says(ids::BAR_AGENTS),
        "1 working",
        "who needs the person is said once, in the strip"
    );
    assert!(desk.shows(ids::TITLE_WAITING) && desk.shows(ids::STRIP_LIMITS));
    assert!(!desk.shows(ids::BAR_PLAN), "the strip says the limits");
    desk.cx.simulate_resize(size(px(980.), px(900.)));
    desk.rests();
    assert!(!desk.shows(ids::STRIP_LIMITS));
    assert_eq!(
        desk.says(ids::BAR_PLAN),
        "Limit: 5h 41% · week 12%",
        "where the strip has no room for them the bar says them"
    );
    desk.cx.simulate_resize(size(px(1440.), px(900.)));
    desk.rests();
    assert_eq!(desk.says(ids::BAR_VERSION), env!("CARGO_PKG_VERSION"));
    let branch = desk.spoken(ids::BAR_BRANCH);
    assert_eq!(branch, format!("Branch {BRANCH}, 1 commit not pushed"));
    let (bar, window) = desk.cx.update(|window, _| {
        let bar = window.find(ids::BAR).bounds();
        (bar, window.viewport_size())
    });
    assert_eq!((bar.size.height, bar.size.width), (px(24.), window.width));
    assert_eq!(bar.bottom(), window.height);

    let _in_russian = here(Tongue::Russian);
    desk.cockpit.update(desk.cx, |_, cx| cx.notify());
    desk.rests();
    assert_eq!(desk.says(ids::BAR_AGENTS), "1 работает");
    assert_eq!(
        desk.spoken(ids::BAR_CHANGES),
        "Правки, 1 файл, добавлено 61, удалено 9"
    );
}

#[gpui_kit::test]
fn the_bar_is_drawn_only_when_its_own_fact_changes(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let steps = desk.drawn_after(|desk| {
        for line in ["flutter analyze", "flutter test", "dart fix"] {
            let step = command(&desk.chat, line);
            feed(&desk.shell, desk.cx, vec![BusEvent::Trace(Arc::new(step))]);
        }
    });
    assert_eq!(steps, 0, "what the agent does is not a fact of the bar");
    let panel = desk.drawn_after(|desk| {
        desk.cockpit
            .update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
    });
    assert_eq!(panel, 0);
    assert!(desk.drawn_after(|desk| desk.edits(75)) > 0);
    let limit = desk.drawn_after(|desk| desk.turns(|chat| chat.plan = Some(plan(93))));
    assert!(limit > 0, "a limit that is nearly spent comes into the bar");
    let rested = desk.drawn_after(|desk| {
        desk.turns(|chat| chat.agent_status = AgentStatus::Idle);
    });
    assert!(rested > 0);
}

#[gpui_kit::test]
fn a_bar_at_rest_asks_for_no_frame(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.turns(|chat| chat.agent_status = AgentStatus::Idle);
    desk.rests();
    let drawn = desk.drawn_after(|desk| {
        for _ in 0..180 {
            desk.cx.executor().advance_clock(TICK);
            desk.cx.update(|window, cx| window.simulate_next_frame(cx));
            desk.cx.run_until_parked();
        }
    });
    assert_eq!(drawn, 0);
}

#[gpui_kit::test]
fn edits_are_counted_once_a_second(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(70);
    frame(desk.cx);
    desk.edits(75);
    desk.edits(80);
    frame(desk.cx);
    assert!(desk.spoken(ids::BAR_CHANGES).contains("70 added"));
    desk.cx
        .executor()
        .advance_clock(Duration::from_millis(1_050));
    desk.rests();
    assert_eq!(desk.says(ids::BAR_CHANGES), "1 file +80 −9");
}

#[gpui_kit::test]
fn each_cell_opens_its_own_place(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    click(ids::TITLE_WAITING, desk.cx);
    let shown = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(shown, Some(desk.asks.id), "to the one who waits");

    open_session(&desk.shell, desk.cx, desk.chat.id);
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Preview, cx)
    });
    click(ids::BAR_CHANGES, desk.cx);
    let tab = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.panel_tab());
    assert_eq!(tab, PanelTab::Changes);

    click(ids::STRIP_LIMITS, desk.cx);
    assert_eq!(desk.view(), CenterView::Settings);
    assert!(!desk.shows(ids::BAR_BRANCH), "no chat, no branch");
    open_session(&desk.shell, desk.cx, desk.chat.id);
    click(ids::BAR_VERSION, desk.cx);
    pass(6, desk.cx);
    let (page, chapter) = desk.cx.update(|window, _| {
        let of = |id| window.find(id).bounds();
        (of(ids::SETTINGS_SCROLL), of(ids::SETTINGS_USTA_CHAPTER))
    });
    assert!(chapter.top() < page.center().y && chapter.bottom() > page.top());
}

#[gpui_kit::test]
fn f6_leads_into_the_bar_and_escape_back(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    press(desk.cx, "cmd-l");
    let held = desk.cx.update(|window, cx| window.focused(cx));
    press(desk.cx, "f6");
    assert!(has_focus(desk.cx, ids::BAR_SETTINGS));
    press(desk.cx, "right");
    assert!(has_focus(desk.cx, ids::BAR_BRANCH));
    press(desk.cx, "end");
    assert!(has_focus(desk.cx, ids::BAR_VERSION));
    press(desk.cx, "left");
    assert!(has_focus(desk.cx, ids::BAR_AGENTS));
    press(desk.cx, "escape");
    assert_eq!(desk.cx.update(|window, cx| window.focused(cx)), held);
    press(desk.cx, "f6");
    assert!(has_focus(desk.cx, ids::BAR_AGENTS), "where it was left");
    press(desk.cx, "home");
    press(desk.cx, "enter");
    assert_eq!(desk.view(), CenterView::Settings);
}

#[gpui_kit::test]
fn a_hidden_bar_leaves_the_gear_to_the_projects_and_the_counter_to_the_strip(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    assert!(desk.shows(ids::TITLE_WAITING), "the strip counts who waits");
    desk.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.status_bar = false);
    });
    desk.rests();
    assert!(!desk.shows(ids::BAR));
    assert!(
        desk.shows(ids::TITLE_WAITING),
        "with the bar and without it"
    );
    assert!(!desk.shows(ids::SIDEBAR_SETTINGS));
    crate::support::kept::call_the_projects(&desk.shell, desk.cx);
    assert!(
        desk.shows(ids::SIDEBAR_SETTINGS),
        "Settings stand at the foot of the projects"
    );
    crate::support::kept::send_the_projects_away(&desk.shell, desk.cx);
    press(desk.cx, "f6");
    desk.rests();
    assert!(desk.shows(ids::BAR), "its key brings it back");
}

#[gpui_kit::test]
fn every_cell_stays_inside_the_window(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    for width in [1440., 1184., 1000., 880.] {
        desk.cx.simulate_resize(size(px(width), px(700.)));
        desk.rests();
        let cells = desk.shell.read_with(desk.cx, |shell, cx| {
            let row = shell.bar().read(cx).row().clone();
            row.cells().map(|cell| cell.what).collect::<Vec<What>>()
        });
        let mut before = px(0.);
        for what in cells {
            let Some(cell) = desk
                .cx
                .update(|window, _| window.try_find(what.id()).map(|it| it.bounds()))
            else {
                continue;
            };
            assert!(cell.left() >= before, "{what:?} at {width}");
            before = cell.right();
        }
        assert!(before <= px(width - 12.), "{before} at {width}");
    }
}

#[gpui_kit::test]
fn a_simple_question_does_not_repeat_the_last_pass_in_the_bar(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let at = time::now();
    let mut proof = Proof::begins(desk.chat.id, "Uneven splits", at);
    proof.changes.push(ProvenChange {
        path: "src/bill.rs".to_owned(),
        added: 4,
        removed: 1,
    });
    proof.checks.push(ProvenCheck {
        name: "tests".to_owned(),
        command: "flutter test".to_owned(),
        passed: true,
        ended: Some(Ended::Passed),
        at,
        started_at: at,
        is_outdated: false,
        is_from_earlier: false,
        suites: Vec::new(),
        is_part: false,
    });
    desk.turns(|chat| {
        chat.agent_status = AgentStatus::ReadyForReview;
        chat.gate_status = GateStatus::Passed;
        chat.diff = DiffStat {
            added: 61,
            removed: 9,
            files: 1,
        };
    });
    feed(&desk.shell, desk.cx, vec![BusEvent::Proof(Arc::new(proof))]);
    desk.rests();
    assert_eq!(desk.says(ids::BAR_CHECKS), "Tests passed");

    let root = desk.chat.project_root.clone();
    let mut clean = git(&root, 0, 1);
    clean.files.clear();
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_git(root.clone(), clean, cx);
    });
    time::hold(at + TimeDelta::seconds(2));
    desk.turns(|chat| {
        chat.diff = DiffStat::default();
    });
    let question = trace(&desk.chat, TraceKind::Prompt, "What does this file do?");
    let mut read = trace(&desk.chat, TraceKind::ToolCall, "");
    read.payload = TracePayload::Tool {
        tool: "Read".to_owned(),
        input: serde_json::json!({ "file_path": "src/bill.rs" }),
        output: Some(String::new()),
        status: ToolStatus::Completed,
    };
    feed(
        &desk.shell,
        desk.cx,
        vec![
            BusEvent::Trace(Arc::new(question)),
            BusEvent::Trace(Arc::new(read)),
        ],
    );
    desk.rests();
    assert!(!desk.shows(ids::BAR_CHECKS));
}
