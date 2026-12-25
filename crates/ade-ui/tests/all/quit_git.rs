use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use ade_core::SessionId;
use ade_ui::Shell;
use ade_ui::cockpit::{Cockpit, GitAction};
use ade_ui::quit::{self, Why};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Context, Entity, TestAppContext, VisualTestContext};

use crate::quit_system::{SYSTEM, asked, asks};
use crate::support::repo::{commit_all, git, write};
use crate::support::{open, wait_until, yard};

struct Stage {
    desk: yard::Desk,
    session: SessionId,
    slot: PathBuf,
}

fn nobody_waits(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    for why in SYSTEM {
        let answer = asked(shell, why, cx);
        assert!(!asks(cx), "{why:?}");
        assert_eq!(answer.get(), Some(true), "{why:?}");
    }
}

fn with_a_feature(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Stage {
    let desk = yard::desk(shell, cx);
    assert!(desk.start("usta/one", cx));
    let (session, slot) = desk.started(None, cx);
    write(&slot, "feature.txt", "feature\n");
    commit_all(&slot, "feature");
    desk.finish(session, cx);
    nobody_waits(shell, cx);
    Stage {
        desk,
        session,
        slot,
    }
}

impl Stage {
    fn the_mac_waits_while(
        &self,
        begins: impl FnOnce(&mut Cockpit, &mut Context<Cockpit>) -> bool,
        title: &str,
        cx: &mut VisualTestContext,
    ) {
        let cockpit = &self.desk.cockpit;
        let answer = Rc::new(Cell::new(None));
        let heard = Rc::clone(&answer);
        cx.update(|window, cx| {
            assert!(cockpit.update(cx, begins));
            assert_eq!(quit::parting_of(cockpit, Why::Asked, cx), None);
            for why in SYSTEM {
                let parting = quit::parting_of(cockpit, why, cx).expect("git is at work");
                assert_eq!(
                    parting.note,
                    "It can stay half done. Cancel lets it finish."
                );
                if why == Why::LogOut {
                    assert_eq!(parting.title, title);
                }
            }
            let goes = quit::may_go(cockpit, Why::LogOut, window, cx);
            assert!(!window.has_active_dialog(cx), "it may end in a moment");
            cx.spawn(async move |_| heard.set(Some(goes.await)))
                .detach();
        });
        wait_until(cx, "git to finish", |cx| {
            !cockpit.read_with(cx, |cockpit, _| cockpit.git_busy(self.session))
        });
        cx.executor().advance_clock(Duration::from_millis(200));
        wait_until(cx, "the Mac to go on", |_| answer.get().is_some());
        assert_eq!(answer.get(), Some(true));
        assert!(!asks(cx));
    }
}

#[gpui_kit::test]
fn a_commit_that_is_being_made_makes_the_mac_wait(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let stage = with_a_feature(&shell, cx);
    write(&stage.slot, "mine.txt", "mine\n");
    let cockpit = stage.desk.cockpit.clone();
    wait_until(cx, "the file to be seen", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(stage.session).unwrap();
            let view = cockpit.git_of(session);
            view.is_some_and(|git| git.files.len() == 1)
        })
    });
    let session = stage.session;
    let commits = move |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
        cockpit.git_act(session, GitAction::Commit("Mine".to_owned()), cx)
    };
    stage.the_mac_waits_while(commits, "A commit stops when you log out", cx);
    assert_eq!(git(&stage.slot, &["log", "-1", "--format=%s"]), "Mine");
    nobody_waits(&shell, cx);
}

#[gpui_kit::test]
fn a_merge_that_is_being_made_makes_the_mac_wait(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let stage = with_a_feature(&shell, cx);
    let session = stage.session;
    let merges =
        move |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| cockpit.merge_slot(session, cx);
    stage.the_mac_waits_while(merges, "A merge stops when you log out", cx);
    assert_eq!(stage.desk.repo.read("feature.txt"), "feature\n");
    nobody_waits(&shell, cx);
}
