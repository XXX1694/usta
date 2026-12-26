use std::sync::Arc;

use ade_bridge::broke::Finding;
use ade_core::{
    AgentStatus, BusEvent, GateStatus, Moment, Project, Scene, SessionId, TaskSession,
    TimelineItem, TraceEvent, TraceKind, TracePayload,
};
use ade_git::Checkpoints;
use ade_project::{Approvals, Check, Gates};
use ade_ui::closed::as_in_a_release;
use ade_ui::cockpit::{Cockpit, Hunt};
use ade_ui::workline::Sign;
use ade_ui::{Shell, ids, stage};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use tempfile::TempDir;

use crate::support::repo::Repo;
use crate::support::{
    cockpit, feed, frame, open, open_on, session, trace, use_plain_shell, wait_until,
};

const GREEN: &str = "test ! -e total.txt";

struct Desk {
    repo: Repo,
    _home: TempDir,
    cockpit: Entity<Cockpit>,
    session: SessionId,
}

fn sees(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn click(id: impl Into<ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

fn fell(session: &TaskSession, run: &str) -> TraceEvent {
    trace(session, TraceKind::GateCheck, "tests")
        .with_payload(TracePayload::Gate {
            check: "tests".to_owned(),
            command: run.to_owned(),
            status: GateStatus::Failed,
            output: "1 failed".to_owned(),
            ended: None,
        })
        .finished()
}

impl Desk {
    fn hunt(&self, cx: &mut VisualTestContext) -> Option<Hunt> {
        self.cockpit.read_with(cx, |cockpit, _| {
            Some(cockpit.hunted(self.session)?.hunt.clone())
        })
    }

    fn left_apart(&self) -> usize {
        let apart = std::fs::read_dir(self.repo.base.join("apart"));
        apart.map_or(0, Iterator::count)
    }
}

fn desk<'a>(run: &str, cx: &'a mut TestAppContext) -> (Desk, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let (repo, home) = (Repo::new(), TempDir::new().unwrap());
    let project = Project::new("harbor", &repo.root);
    let mut known = session(&project, "Add coupons", AgentStatus::GateFailed);
    known.project_root.clone_from(&repo.root);
    known.gate_status = GateStatus::Failed;
    let kept = Checkpoints::of(&repo.root, &known.id.to_string()).unwrap();
    for (message, file) in [
        ("Add coupons", "coupons.txt"),
        ("Show the total", "total.txt"),
        ("Tidy the names", "names.txt"),
    ] {
        kept.take(message).unwrap();
        repo.write(file, message);
        kept.mark(Moment::After).unwrap();
    }
    let gates = Gates::of([Check::new("tests", run)]);
    let approvals = Approvals::at(home.path());
    approvals.approve(project.id, &gates).unwrap();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().clone();
        terminals.update(cx, |terminals, _| terminals.set_shell("/bin/sh"));
        cockpit.use_home(home.path().to_path_buf(), cx);
        cockpit.use_worktrees(Some(repo.base.join("worktrees")));
    });
    let red = fell(&known, run);
    let events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(known.clone())),
        BusEvent::Trace(Arc::new(red)),
    ];
    feed(&shell, cx, events);
    cockpit.update(cx, |cockpit, cx| cockpit.open_session(known.id, cx));
    let desk = Desk {
        repo,
        _home: home,
        cockpit,
        session: known.id,
    };
    wait_until(cx, "the search to be offered", |cx| {
        sees(ids::BROKE_FIND, cx)
    });
    (desk, cx)
}

#[gpui_kit::test]
fn a_red_check_leads_to_the_message_that_broke_it_and_back_before_it(cx: &mut TestAppContext) {
    let (desk, cx) = desk(GREEN, cx);
    let before = desk.repo.git(&["status", "--porcelain"]);
    click(ids::BROKE_FIND, cx);
    wait_until(cx, "the message to be named", |cx| {
        sees(ids::BROKE_BACK, cx)
    });
    let Some(Hunt::Over(Finding::Broke(found))) = desk.hunt(cx) else {
        panic!("nobody was named");
    };
    assert_eq!(found.turns.len(), 1);
    assert_eq!(found.turns[0].message.note, "Show the total");
    assert_eq!(desk.repo.git(&["status", "--porcelain"]), before);
    assert_eq!(desk.left_apart(), 0);
    assert!(sees(ids::broke_place(0), cx) && sees(ids::broke_place(3), cx));

    click(ids::BROKE_EDITS, cx);
    let list = ids::BROKE_DIFF_LIST;
    wait_until(cx, "the edits to be read", |cx| sees(list, cx));
    assert!(sees(ids::commit_file("total.txt"), cx));
    assert!(!sees(ids::commit_file("names.txt"), cx));
    click(ids::BROKE_DIFF_CLOSE, cx);
    click(ids::BROKE_BACK, cx);
    wait_until(cx, "the files to be compared", |cx| sees(ids::BACK_YES, cx));
    assert!(sees(ids::back_file("go", "total.txt"), cx));
}

#[gpui_kit::test]
fn a_search_can_be_called_off_and_leaves_nothing(cx: &mut TestAppContext) {
    let (desk, cx) = desk("sleep 300; false", cx);
    click(ids::BROKE_FIND, cx);
    wait_until(cx, "the first run", |cx| {
        matches!(desk.hunt(cx), Some(Hunt::Runs { .. }))
    });
    assert!(sees(ids::BROKE_TRACK, cx));
    assert!(desk.left_apart() > 0, "it works in a copy");
    click(ids::BROKE_STOP, cx);
    wait_until(cx, "the offer to come back", |cx| sees(ids::BROKE_FIND, cx));
    assert_eq!(desk.hunt(cx), Some(Hunt::Offered));
    assert_eq!(desk.left_apart(), 0);
}

#[gpui_kit::test]
fn a_check_that_is_green_again_offers_no_search(cx: &mut TestAppContext) {
    let (desk, cx) = desk(GREEN, cx);
    let known = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    let mut green = known;
    green.gate_status = GateStatus::Passed;
    green.agent_status = AgentStatus::ReadyForReview;
    green.touch();
    desk.cockpit.update(cx, |cockpit, cx| {
        let event = BusEvent::Session(Arc::new(green));
        cockpit.receive(vec![ade_core::BusRecv::Event(event)], cx);
    });
    wait_until(cx, "the offer to go", |cx| !sees(ids::BROKE_FIND, cx));
}

#[gpui_kit::test]
fn every_scene_of_the_search_shows_its_place(cx: &mut TestAppContext) {
    for (scene, id) in [
        (Scene::Broke, ids::BROKE_FIND),
        (Scene::BrokeSeeks, ids::BROKE_STOP),
        (Scene::BrokeFound, ids::BROKE_BACK),
        (Scene::BrokeUnsteady, ids::BROKE_AGAIN),
    ] {
        ade_core::time::hold(Scene::held_at());
        let bus = ade_core::EventBus::new(1_024);
        let (shell, cx) = open_on(cx, &bus);
        cx.executor().allow_parking();
        cx.update(|_, cx| {
            stage::set(scene, &shell, stage::scene_toolbox(), &bus, cx);
        });
        frame(cx);
        assert!(sees(id, cx), "{}", scene.name());
        assert!(sees(ids::BROKE, cx));
    }
}

#[gpui_kit::test]
fn a_place_of_the_search_leads_to_its_message(cx: &mut TestAppContext) {
    as_in_a_release(|| leads_to_its_message(cx));
}

fn leads_to_its_message(cx: &mut TestAppContext) {
    ade_core::time::hold(Scene::held_at());
    let bus = ade_core::EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(880.), px(640.)));
    cx.update(|_, cx| {
        stage::set(Scene::BrokeFound, &shell, stage::scene_toolbox(), &bus, cx);
    });
    frame(cx);
    assert!(sees(ids::BROKE_LEGEND, cx));
    let asked: Vec<_> = cockpit(&shell, cx).read_with(cx, |cockpit, _| {
        let session = cockpit.shown_session().unwrap();
        let items = cockpit.state().timeline(session).unwrap().items().iter();
        let prompts = items.filter(|item| matches!(item, TimelineItem::Prompt(_)));
        prompts.map(TimelineItem::key).collect()
    });
    let top = |id, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(id).map(|found| found.bounds().top()))
    };
    let feed = top(ids::SESSION_TIMELINE.into(), cx).unwrap();
    click(ids::broke_place(1), cx);
    frame(cx);
    let led_to = top(ids::prompt(asked[0]), cx).expect("the first message is drawn");
    assert!(led_to >= feed, "{led_to:?} under {feed:?}");
}

fn staged(scene: Scene, cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    ade_core::time::hold(Scene::held_at());
    let bus = ade_core::EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1000.), px(700.)));
    cx.update(|_, cx| {
        stage::set(scene, &shell, stage::scene_toolbox(), &bus, cx);
    });
    frame(cx);
    (shell, cx)
}

#[gpui_kit::test]
fn the_search_walks_over_the_line_of_work(cx: &mut TestAppContext) {
    let (shell, cx) = staged(Scene::BrokeSeeks, cx);
    let line = shell.read_with(cx, |shell, cx| shell.session().read(cx).line().clone());
    assert!(sees(ids::LINE, cx) && sees(ids::BROKE_STOP, cx));
    assert!(!sees(ids::BROKE_TRACK, cx), "one scale is enough");
    let ring = cx.update(|window, cx| line.read(cx).sought(window, cx));
    let count = line.read_with(cx, |line, cx| line.drawn(cx).unwrap().marks.len());
    let ring = ring.expect("the ring is on its way");
    assert!(ring >= 0. && ring < count as f32, "{ring} of {count}");
}

#[gpui_kit::test]
fn what_broke_it_is_ringed_between_the_green_and_the_red(cx: &mut TestAppContext) {
    let (shell, cx) = staged(Scene::BrokeFound, cx);
    let line = shell.read_with(cx, |shell, cx| shell.session().read(cx).line().clone());
    assert!(!sees(ids::BROKE_LEGEND, cx) && sees(ids::BROKE_BACK, cx));
    let ring = cx.update(|window, cx| line.read(cx).sought(window, cx));
    let at = ring.expect("one message is named") as usize;
    let drawn = line.read_with(cx, |line, cx| line.drawn(cx).unwrap());
    assert_eq!(drawn.marks[at].sign, Sign::Fell);
    assert_eq!(drawn.marks[at - 1].sign, Sign::Passed);
}
