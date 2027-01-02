use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusQueue, BusRecv, Checkpoint, CheckpointNews, EventBus, EventId,
    GoBack, Moment, Project, TaskSession, TextSize, TraceEvent, TraceKind, TracePayload,
};
use ade_git::Checkpoints;
use ade_ui::cockpit::{BackStands, NoPoint};
use ade_ui::{Shell, command_palette, ids, text_size};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, has_focus, press};
use crate::support::repo::Repo;
use crate::support::services::is_there as sees;
use crate::support::settings::click;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{cockpit, command, feed, frame, open_on, trace, wait_until};

struct Desk {
    repo: Repo,
    shell: Entity<Shell>,
    session: TaskSession,
    message: TraceEvent,
    point: String,
    wanted: BusQueue,
}

impl Desk {
    fn kept(&self) -> Checkpoints {
        Checkpoints::of(&self.repo.root, &self.session.id.to_string()).unwrap()
    }

    fn wants(&mut self, cx: &mut VisualTestContext) -> GoBack {
        let mut found = None;
        wait_until(cx, "the return to be asked for", |_| {
            if let Some(BusEvent::GoBack(wanted)) = self.wanted.try_recv() {
                found = Some(GoBack::clone(&wanted));
            }
            found.is_some()
        });
        found.unwrap()
    }

    fn goes_back(&self, wanted: &GoBack, cx: &mut VisualTestContext) -> EventId {
        let seen = wanted.seen.as_deref();
        let went = self
            .kept()
            .go_back_as_seen(&wanted.checkpoint, seen, &wanted.leave)
            .unwrap();
        let row = trace(&self.session, TraceKind::ToolCall, "Return")
            .with_payload(TracePayload::WentBack {
                to: self.message.started_at,
                before: went.saved.clone(),
            })
            .finished();
        let id = row.id;
        let news = Arc::new(CheckpointNews::WentBack(went));
        let told = vec![
            BusEvent::Trace(Arc::new(row)),
            BusEvent::Checkpoint(self.session.id, news),
        ];
        feed(&self.shell, cx, told);
        id
    }
}

fn desk(cx: &mut TestAppContext) -> (Desk, &mut VisualTestContext) {
    cx.executor().allow_parking();
    let bus = EventBus::new(256);
    let wanted = bus.queue(|event| matches!(event, BusEvent::GoBack(_)));
    let (shell, cx) = open_on(cx, &bus);
    let repo = Repo::new();
    repo.write("cart.rs", "one\n");
    repo.write("old.rs", "old\n");
    repo.commit_all("shop");
    let project = Project::new("shop", &repo.root);
    let session = TaskSession::new("Add coupons", "", &repo.root).with_project(project.id);
    let kept = Checkpoints::of(&repo.root, &session.id.to_string()).unwrap();
    let point = kept.take("Add coupons").unwrap().id;
    let text = "Add coupons".to_owned();
    let message = trace(&session, TraceKind::Prompt, "Add coupons")
        .with_payload(TracePayload::Text { text })
        .finished();
    repo.write("cart.rs", "one\nand a coupon\n");
    repo.write("coupon.rs", "a coupon\n");
    kept.mark(Moment::After).unwrap();
    repo.write("old.rs", "old, and mine\n");
    repo.write("notes.md", "my notes\n");
    let pushed = command(&session, "git push origin main");
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(project)),
            BusEvent::Session(Arc::new(session.clone())),
            BusEvent::Trace(Arc::new(message.clone())),
            BusEvent::Trace(Arc::new(pushed)),
        ],
    );
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.open_session(session.id, cx));
    frame(cx);
    let desk = Desk {
        repo,
        shell,
        session,
        message,
        point,
        wanted,
    };
    wait_until(cx, "the points to be read", |cx| {
        cockpit(&desk.shell, cx)
            .read_with(cx, |cockpit, _| cockpit.point_before(&desk.message).is_ok())
    });
    (desk, cx)
}

fn asks_to_go_back(desk: &Desk, cx: &mut VisualTestContext) {
    let known = cockpit(&desk.shell, cx);
    cx.update(|window, cx| command_palette::open(&known, window, cx));
    frame(cx);
    cx.update(|window, cx| window.input("go back", cx));
    frame(cx);
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the files to be compared", |cx| sees(ids::BACK_YES, cx));
}

#[gpui_kit::test]
fn a_message_brings_the_files_back_and_leaves_what_the_person_wrote(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    assert!(sees(ids::back_hour(desk.message.id), cx));
    asks_to_go_back(&desk, cx);
    for (group, file) in [
        ("change", "cart.rs"),
        ("go", "coupon.rs"),
        ("mine", "old.rs"),
        ("mine", "notes.md"),
    ] {
        assert!(sees(ids::back_group(group), cx), "{group}");
        assert!(sees(ids::back_file(group, file), cx), "{group} {file}");
    }
    assert!(!sees(ids::back_file("change", "old.rs"), cx));

    click(ids::BACK_YES, cx);
    let wanted = desk.wants(cx);
    assert_eq!(wanted.checkpoint, desk.point);
    let mut left = wanted.leave.clone();
    left.sort();
    assert_eq!(left, ["notes.md", "old.rs"]);
    desk.goes_back(&wanted, cx);
    assert_eq!(desk.repo.read("cart.rs"), "one\n");
    assert_eq!(desk.repo.read("old.rs"), "old, and mine\n");
    assert!(sees(ids::SESSION_WENT_BACK, cx));

    let saved = cockpit(&desk.shell, cx).read_with(cx, |cockpit, _| {
        match cockpit.how_the_return_stands(desk.session.id) {
            Some(BackStands::Went { went, .. }) => went.saved.id.clone(),
            other => panic!("{other:?}"),
        }
    });
    desk.repo.write("notes.md", "more notes\n");
    click(ids::SESSION_BACK_UNDO, cx);
    let undo = desk.wants(cx);
    assert_eq!(undo.checkpoint, saved);
    assert_eq!(undo.leave, ["notes.md"], "written after the return");
    desk.goes_back(&undo, cx);
    assert_eq!(desk.repo.read("cart.rs"), "one\nand a coupon\n");
    assert_eq!(desk.repo.read("notes.md"), "more notes\n");
}

#[gpui_kit::test]
fn a_file_that_changes_while_somebody_looks_brings_a_new_list(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    asks_to_go_back(&desk, cx);
    assert!(!sees(ids::BACK_CHANGED, cx));
    desk.repo.write("late.md", "written meanwhile\n");
    click(ids::BACK_YES, cx);
    wait_until(cx, "the new list", |cx| sees(ids::BACK_CHANGED, cx));
    assert!(sees(ids::back_file("mine", "late.md"), cx));
    assert!(desk.wanted.try_recv().is_none(), "nothing went back");
    std::thread::sleep(std::time::Duration::from_millis(350));
    frame(cx);
    click(ids::BACK_YES, cx);
    assert!(desk.wants(cx).leave.contains(&"late.md".to_owned()));
}

#[gpui_kit::test]
fn nothing_goes_back_under_an_agent_at_work(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    asks_to_go_back(&desk, cx);
    let mut working = desk.session.clone();
    working.agent_status = AgentStatus::Working;
    working.touch();
    let event = BusEvent::Session(Arc::new(working));
    feed(&desk.shell, cx, vec![event]);
    click(ids::BACK_YES, cx);
    for _ in 0..10 {
        frame(cx);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(desk.wanted.try_recv().is_none());
    assert!(!sees(ids::BACK_WITH_MINE, cx));
}

#[gpui_kit::test]
fn a_message_without_a_point_says_why(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let mut older = trace(&desk.session, TraceKind::Prompt, "Long ago").finished();
    older.started_at -= chrono::TimeDelta::days(40);
    let why = cockpit(&desk.shell, cx).read_with(cx, |cockpit, _| {
        cockpit.point_before(&older).map(|point| point.id.clone())
    });
    assert_eq!(why, Err(NoPoint::NotKept));
    let deeds = cockpit(&desk.shell, cx).read_with(cx, |cockpit, _| {
        cockpit.deeds_since(desk.session.id, desk.message.started_at)
    });
    assert_eq!(deeds, ["sent commits to the server"]);
}

#[gpui_kit::test]
fn the_row_of_a_return_leads_to_what_was_before_it(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    asks_to_go_back(&desk, cx);
    click(ids::BACK_YES, cx);
    let wanted = desk.wants(cx);
    let row = desk.goes_back(&wanted, cx);
    let (known, session) = (cockpit(&desk.shell, cx), desk.session.id);
    wait_until(cx, "the point before the return to be known", |cx| {
        known.read_with(cx, |cockpit, _| {
            let stands = cockpit.how_the_return_stands(session);
            let Some(BackStands::Went { went, .. }) = stands else {
                return false;
            };
            cockpit.point_kept(session, &went.saved.id).is_some()
        })
    });
    pass(UNTIL_IT_STANDS, cx);
    click(ids::timeline_row(row), cx);
    wait_until(cx, "the files to be compared", |cx| sees(ids::BACK_YES, cx));
    assert!(sees(ids::back_file("change", "cart.rs"), cx));
    assert!(sees(ids::back_file("come-again", "coupon.rs"), cx));
}

#[gpui_kit::test]
fn the_sign_of_a_message_is_reached_by_keys(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    bind(&desk.shell, cx);
    press(cx, "cmd-l");
    for _ in 0..12 {
        if has_focus(cx, ids::FEED_KEYS) {
            break;
        }
        press(cx, "shift-tab");
    }
    press(cx, "home");
    frame(cx);
    let here = desk
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).feed_stop());
    assert_eq!(here, Some(desk.message.id));
    press(cx, "tab");
    assert!(has_focus(cx, ids::prompt_change(desk.message.id)));
    for width in [1440., 1000., 880.] {
        cx.simulate_resize(size(px(width), px(800.)));
        frame(cx);
        let bounds = |id: ElementId, cx: &mut VisualTestContext| {
            cx.update(|window, _| window.try_find(id).unwrap().bounds())
        };
        let column = bounds(ids::SESSION_TIMELINE.into(), cx);
        let pencil = bounds(ids::prompt_change(desk.message.id), cx);
        let way_back = bounds(ids::back_sign(desk.message.id), cx);
        assert!(
            pencil.left() >= column.left(),
            "{width} {pencil:?} {column:?}"
        );
        assert!(
            pencil.right() <= way_back.left(),
            "{width} {pencil:?} {way_back:?}"
        );
        assert!(way_back.right() <= column.right(), "{width} {way_back:?}");
    }
    press(cx, "tab");
    assert!(has_focus(cx, ids::back_sign(desk.message.id)));
    press(cx, "enter");
    wait_until(cx, "the files to be compared", |cx| sees(ids::BACK_YES, cx));
}

#[gpui_kit::test]
fn an_undo_that_cannot_be_compared_touches_nothing(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    asks_to_go_back(&desk, cx);
    click(ids::BACK_YES, cx);
    let wanted = desk.wants(cx);
    desk.goes_back(&wanted, cx);
    desk.repo
        .write("cart.rs", "one\nwritten after the return\n");
    let (git, away) = (desk.repo.root.join(".git"), desk.repo.root.join("away"));
    std::fs::rename(&git, &away).unwrap();
    click(ids::SESSION_BACK_UNDO, cx);
    let (known, session) = (cockpit(&desk.shell, cx), desk.session.id);
    wait_until(cx, "the undo to be refused", |cx| {
        known.read_with(cx, |cockpit, _| {
            let stands = cockpit.how_the_return_stands(session);
            matches!(
                stands,
                Some(BackStands::Went {
                    was_not_compared: true,
                    ..
                })
            )
        })
    });
    assert!(desk.wanted.try_recv().is_none(), "nothing went back");
    std::fs::rename(&away, &git).unwrap();
    click(ids::SESSION_BACK_UNDO, cx);
    let undo = desk.wants(cx);
    assert!(undo.seen.is_some(), "it is compared again");
    assert!(undo.leave.contains(&"cart.rs".to_owned()));
}

#[gpui_kit::test]
fn enter_does_what_the_main_button_says(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    asks_to_go_back(&desk, cx);
    press(cx, "enter");
    let wanted = desk.wants(cx);
    assert_eq!(wanted.checkpoint, desk.point);
    assert!(wanted.leave.contains(&"notes.md".to_owned()), "mine stay");
    desk.goes_back(&wanted, cx);
    assert!(sees(ids::SESSION_WENT_BACK, cx));
}

#[gpui_kit::test]
fn enter_waits_while_the_main_button_rests(cx: &mut TestAppContext) {
    let (mut desk, cx) = desk(cx);
    asks_to_go_back(&desk, cx);
    let mut working = desk.session.clone();
    working.agent_status = AgentStatus::Working;
    working.touch();
    feed(&desk.shell, cx, vec![BusEvent::Session(Arc::new(working))]);
    press(cx, "enter");
    pass(UNTIL_IT_STANDS, cx);
    assert!(desk.wanted.try_recv().is_none());
    assert!(sees(ids::BACK_YES, cx), "the question stays open");
}

#[gpui_kit::test]
fn the_answers_stand_in_the_smallest_window(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    for at in 0..14 {
        desk.repo.write(&format!("page{at}.rs"), "written since\n");
    }
    cx.simulate_resize(size(px(880.), px(640.)));
    frame(cx);
    asks_to_go_back(&desk, cx);
    pass(UNTIL_IT_STANDS, cx);
    let bounds = |id: ElementId, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(id).unwrap().bounds())
    };
    let answer = bounds(ids::BACK_YES.into(), cx);
    let list = bounds(ids::BACK_LIST.into(), cx);
    assert!(answer.bottom() < px(640.), "{answer:?}");
    assert!(list.bottom() <= answer.top(), "{list:?} {answer:?}");
    let mine = bounds(ids::back_group("mine"), cx);
    assert!(mine.top() >= list.top() && mine.top() < list.top() + px(8.));
    let deleted = bounds(ids::back_group("go"), cx);
    let restored = bounds(ids::back_group("change"), cx);
    assert!(deleted.top() < list.bottom(), "{deleted:?} {list:?}");
    assert!(deleted.bottom() <= restored.top(), "it is told first");
}

#[gpui_kit::test]
fn what_is_written_over_is_in_sight_beside_what_stays(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.repo.write(".gitignore", ".env\n");
    desk.repo.write(".env", "KEY=1\n");
    desk.repo.write("page.rs", "written since\n");
    cx.update(|_, cx| text_size::follow(TextSize::nearest(130), cx));
    cx.simulate_resize(size(px(880.), px(684.)));
    frame(cx);
    asks_to_go_back(&desk, cx);
    pass(UNTIL_IT_STANDS, cx);
    let bounds = |id: ElementId, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(id).unwrap().bounds())
    };
    let list = bounds(ids::BACK_LIST.into(), cx);
    let over = bounds(ids::back_group("change"), cx);
    assert!(over.bottom() <= list.bottom(), "{over:?} {list:?}");
    let stays = bounds(ids::back_group("stay"), cx);
    assert!(stays.size.height < over.size.height, "it is one line");
    assert!(!sees(ids::BACK_STAYS, cx));
    click(ids::back_more("stay"), cx);
    frame(cx);
    assert!(
        sees(ids::back_file("stay", ".env"), cx),
        "a press unfolds it"
    );
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}

#[gpui_kit::test]
fn a_point_taken_while_the_list_is_read_is_not_lost(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let session = desk.session.id;
    let known = cockpit(&desk.shell, cx);
    let point = known.read_with(cx, |it, _| it.point_kept(session, &desk.point).cloned());
    let late = Checkpoint {
        id: "taken-meanwhile".to_owned(),
        taken_at: ade_core::time::now(),
        ..point.unwrap()
    };
    let went = desk.kept().go_back_as_seen(&desk.point, None, &[]).unwrap();
    let saved = went.saved.id.clone();
    let news = [
        CheckpointNews::WentBack(went),
        CheckpointNews::Taken(late.clone()),
    ];
    let told = news.map(|news| BusRecv::Event(BusEvent::Checkpoint(session, Arc::new(news))));
    known.update(cx, |it, cx| it.receive(told.into(), cx));
    wait_until(cx, "the list to be read again", |cx| {
        known.read_with(cx, |it, _| it.point_kept(session, &saved).is_some())
    });
    known.read_with(cx, |it, _| {
        assert!(it.point_kept(session, &late.id).is_some(), "it was lost");
        assert!(it.point_kept(session, &desk.point).is_some());
    });
}
