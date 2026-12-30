use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Folder, Kept, QueueDraft, QueueStep, QueuedTask, SessionId,
    VariantPicture, time,
};
use ade_git::Met;
use ade_ui::cockpit::{Between, CenterView};
use ade_ui::{Shell, ids};
use chrono::TimeDelta;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::press;
use crate::support::pointer::{bounds, click_on};
use crate::support::triage::{KEY, asks};
use crate::support::tried::{Tried, WIDTHS};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{cockpit, feed, frame, session};

fn view(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> CenterView {
    cockpit(shell, cx).read_with(cx, |it, _| it.view())
}

fn words(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let drawn = gpui_kit::base::test_support::texts(window);
        let told: Vec<String> = drawn.iter().map(|it| it.text().to_owned()).collect();
        told.join("|")
    })
}

fn told_on_home(session: SessionId, cx: &mut VisualTestContext) -> String {
    let row = ids::session_words("home", session);
    cx.update(|window, _| {
        let drawn = gpui_kit::base::test_support::texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&row));
        own.map(|text| text.text().to_owned()).collect()
    })
}

fn click(cx: &mut VisualTestContext, id: impl Into<gpui_kit::ElementId>) {
    let at = bounds(cx, id).expect("it stands on the page").center();
    click_on(cx, at);
    frame(cx);
}

#[gpui_kit::test]
fn three_variants_are_one_line_and_one_who_needs_you(cx: &mut TestAppContext) {
    use QueueStep as Step;
    for (steps, judged, needs_you) in [
        ([Step::Done, Step::Asked, Step::Working], false, 1),
        ([Step::Working, Step::Working, Step::Working], false, 0),
        ([Step::Done, Step::Working, Step::Failed], false, 0),
        ([Step::Done, Step::Done, Step::Done], true, 0),
        ([Step::Failed, Step::Stopped, Step::Failed], true, 1),
    ] {
        let mut tried = Tried::so_many(3);
        tried.goes(&steps);
        if judged {
            tried.is_judged();
        }
        let mut window = TestAppContext::clone(cx);
        let (shell, cx) = tried.opens(&mut window);
        let cards = tried.group.variants.iter();
        let cards = cards.filter(|it| {
            let told = ids::session_menu("home", it.session);
            bounds(cx, told).is_some()
        });
        assert_eq!(cards.count(), 1, "{steps:?}: one line on Home");
        let (counted, queued) = cockpit(&shell, cx).read_with(cx, |it, _| {
            let state = it.state();
            (state.needs_you_count(), state.queue().tasks().len())
        });
        assert_eq!(counted, needs_you, "{steps:?}");
        assert_eq!(queued, 0, "its tasks are not told in the queue as well");
        if needs_you == 0 && !judged {
            let variants = tried.group.variants.iter();
            let told: String = variants.map(|it| told_on_home(it.session, cx)).collect();
            assert!(told.contains("3 variants"), "{steps:?}: {told}");
        }
        cx.update(|window, _| window.remove_window());
        cx.run_until_parked();
    }
}

#[gpui_kit::test]
fn the_open_pill_of_a_variants_group_stays_chosen(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    let ordinary = session(&tried.harbor, "Ordinary work", AgentStatus::Idle);
    let (shell, cx) = tried.opens(cx);
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(ordinary.clone()))],
    );
    pass(UNTIL_IT_STANDS, cx);
    tried.compares(&shell, cx);
    let face = cockpit(&shell, cx).read_with(cx, |it, _| {
        it.state()
            .ways()
            .face_of(tried.group.id)
            .map(|face| face.id)
    });
    let face = face.expect("a group keeps one face");
    let selected = |cx: &mut VisualTestContext, id: SessionId| {
        cx.update(|window, _| window.find(ids::pill(id)).selected())
    };
    assert_eq!(selected(cx, face), Some(true));
    assert!(bounds(cx, ids::STRIP_PLATE).is_some());
    assert_eq!(selected(cx, ordinary.id), Some(false));
    for variant in &tried.group.variants {
        if variant.session != face {
            assert!(
                bounds(cx, ids::pill(variant.session)).is_none(),
                "the rest stand behind the face"
            );
        }
    }
}

#[gpui_kit::test]
fn a_click_on_the_line_compares_and_the_chat_leads_back(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    let (shell, cx) = tried.opens(cx);
    let first = tried.group.variants[0].session;
    click(cx, ids::home_card(first));
    assert_eq!(view(&shell, cx), CenterView::Variants(tried.group.id));
    frame(cx);
    click(cx, ids::variant_chat(2));
    assert_eq!(view(&shell, cx), CenterView::Session);
    let shown = cockpit(&shell, cx).read_with(cx, |it, _| it.shown_session());
    assert_eq!(shown, Some(tried.group.variants[1].session));
    frame(cx);
    click(cx, ids::VARIANTS_BACK);
    assert_eq!(view(&shell, cx), CenterView::Variants(tried.group.id));
}

#[gpui_kit::test]
fn the_columns_stand_side_by_side_at_every_width(cx: &mut TestAppContext) {
    for many in [2_usize, 3, 4] {
        let mut tried = Tried::so_many(many);
        tried.goes(&vec![QueueStep::Done; many]).is_judged();
        for variant in &mut tried.group.variants {
            variant.hint = "Keep the split inside the table ".repeat(62);
        }
        let mut window = TestAppContext::clone(cx);
        let (shell, cx) = tried.opens(&mut window);
        tried.compares(&shell, cx);
        for width in WIDTHS {
            cx.simulate_resize(size(px(width), px(640.)));
            frame(cx);
            frame(cx);
            let foot = |cx: &mut VisualTestContext, no: u8| {
                bounds(cx, ids::variant_take(no)).expect("Take this is in sight")
            };
            let last = u8::try_from(many).unwrap();
            for no in 1..=last {
                let (head, take) = (bounds(cx, ids::variant_head(no)).unwrap(), foot(cx, no));
                assert!(head.right() <= px(width), "{many} at {width}");
                assert!(take.bottom() <= px(640.), "{many} at {width}");
                let has_a_chat = bounds(cx, ids::variant_chat(no)).is_some();
                assert!(
                    has_a_chat,
                    "without a list beside it the page has room for it: {many} at {width}"
                );
                if no > 1 {
                    let before = bounds(cx, ids::variant_head(no - 1)).unwrap();
                    assert!(before.right() < head.left(), "{many} at {width}");
                    assert_eq!(before.size.width, head.size.width);
                    assert_eq!(before.top(), head.top());
                }
            }
        }
        cx.update(|window, _| window.remove_window());
        cx.run_until_parked();
    }
}

#[gpui_kit::test]
fn what_decides_stands_first_and_above_the_buttons(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    pass(UNTIL_IT_STANDS, cx);
    let rows = ["head", "checks", "size", "said", "picture"];
    let rows = rows.map(|row| bounds(cx, ids::variant_row(row)).unwrap());
    assert!(rows.windows(2).all(|two| two[0].bottom() <= two[1].top()));
    let take = bounds(cx, ids::variant_take(1)).unwrap();
    assert!(rows[2].bottom() < take.top(), "{:?} {take:?}", rows[2]);
}

#[gpui_kit::test]
fn a_picture_that_comes_last_moves_nothing(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    for variant in &mut tried.group.variants {
        variant.proof.picture = VariantPicture::NotYet;
    }
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    let below = |cx: &mut VisualTestContext| bounds(cx, ids::variant_row("time")).unwrap().top();
    let before = below(cx);
    tried.group.variants[1].proof.picture = VariantPicture::Taken {
        file: "demo/variant-1.svg".to_owned(),
        at: time::now(),
    };
    feed(&shell, cx, vec![tried.told()]);
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(below(cx), before);
}

#[gpui_kit::test]
fn take_this_asks_only_while_somebody_works_and_takes_one(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done, QueueStep::Done, QueueStep::Working]);
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    let asks = |cx: &mut VisualTestContext| cx.update(|window, cx| window.has_active_dialog(cx));
    let taking = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.variants().read(cx).taking())
    };
    click(cx, ids::variant_take(2));
    assert!(asks(cx), "the third is still at work");
    assert_eq!(taking(cx), None);
    press(cx, "escape");
    pass(UNTIL_IT_STANDS, cx);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    feed(&shell, cx, vec![tried.told()]);
    frame(cx);
    click(cx, ids::variant_take(2));
    assert!(!asks(cx));
    assert_eq!(taking(cx), Some(2));
    click(cx, ids::variant_take(1));
    assert_eq!(taking(cx), Some(2), "one is taken, not two");
    tried.group.takes(Some(2), time::now());
    feed(&shell, cx, vec![tried.told()]);
    frame(cx);
    assert_eq!(view(&shell, cx), CenterView::Session);
    let shown = cockpit(&shell, cx).read_with(cx, |it, _| it.shown_session());
    assert_eq!(shown, Some(tried.group.variants[1].session));
    frame(cx);
    assert!(bounds(cx, ids::VARIANTS_STRIP).is_some());
    assert!(bounds(cx, ids::VARIANTS_RETHINK).is_some());
    let listed = cockpit(&shell, cx).read_with(cx, |it, _| it.listed_sessions());
    for lost in [0, 2] {
        assert!(!listed.contains(&tried.group.variants[lost].session));
    }
}

#[gpui_kit::test]
fn a_finished_variant_that_works_again_is_not_stopped_without_a_word(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    let (shell, cx) = tried.opens(cx);
    tried.sessions[0].agent_status = AgentStatus::Working;
    tried.sessions[0].turn_started_at = Some(time::now() + TimeDelta::minutes(1));
    tried.group.is_judged = false;
    let works = BusEvent::Session(Arc::new(tried.sessions[0].clone()));
    feed(&shell, cx, vec![works, tried.told()]);
    pass(UNTIL_IT_STANDS, cx);
    let lead = tried.sessions[0].id;
    let told = told_on_home(lead, cx);
    assert!(told.contains("3 variants, 2 finished"), "{told}");
    tried.compares(&shell, cx);
    let asks = |cx: &mut VisualTestContext| cx.update(|window, cx| window.has_active_dialog(cx));
    click(cx, ids::variant_take(1));
    assert!(!asks(cx), "who works again is not taken yet");
    click(cx, ids::variant_take(2));
    assert!(asks(cx));
    let page = shell.read_with(cx, |shell, _| shell.variants().clone());
    assert_eq!(page.read_with(cx, |page, _| page.taking()), None);
}

#[gpui_kit::test]
fn a_folder_that_did_not_come_back_is_told_and_may_be_tried_again(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(2);
    tried.goes(&[QueueStep::Done; 2]).is_judged();
    tried.group.takes(Some(1), time::now());
    tried.group.variants[1].folder = Folder::Gone(time::now());
    tried.group.variants[1].kept = Some(Kept {
        point: "1".to_owned(),
        print: "tree".to_owned(),
        left_out: Vec::new(),
        branch: Some("task/two".to_owned()),
        made_its_branch: true,
        head: None,
        leaves_at: time::now(),
    });
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    let taking = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.variants().read(cx).taking())
    };
    click(cx, ids::variant_take(2));
    assert_eq!(taking(cx), Some(2));
    tried.group.variants[1].folder = Folder::NotBack(time::now());
    feed(&shell, cx, vec![tried.told()]);
    frame(cx);
    assert_eq!(taking(cx), None);
    let page = words(cx);
    assert!(page.contains("could not be made again"), "{page}");
    click(cx, ids::variant_take(2));
    assert_eq!(taking(cx), Some(2), "and may be tried again");
}

#[gpui_kit::test]
fn a_key_alone_never_takes_a_variant(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    for key in ["1", "2", "right", "left", "3"] {
        press(cx, key);
        frame(cx);
        let page = shell.read_with(cx, |shell, _| shell.variants().clone());
        assert_eq!(page.read_with(cx, |page, _| page.taking()), None, "{key}");
        assert_eq!(view(&shell, cx), CenterView::Variants(tried.group.id));
    }
    press(cx, "enter");
    frame(cx);
    let shown = cockpit(&shell, cx).read_with(cx, |it, _| it.shown_session());
    assert_eq!(shown, Some(tried.group.variants[2].session));
}

#[gpui_kit::test]
fn variants_of_one_task_do_not_collide_with_each_other(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(2);
    tried.goes(&[QueueStep::Working; 2]);
    let folders = ["/slots/one", "/slots/two"];
    for (session, folder) in tried.sessions.iter_mut().zip(folders) {
        session.project_root = folder.into();
    }
    let (shell, cx) = tried.opens(cx);
    let found = |cx: &mut VisualTestContext| {
        let between = Between {
            roots: folders.map(Into::into),
            files: Arc::new([Met {
                path: "lib/total.dart".to_owned(),
                places: 2,
            }]),
        };
        cockpit(&shell, cx).update(cx, |it, cx| {
            it.show_collisions(vec![between], cx);
            it.collisions().len()
        })
    };
    assert_eq!(found(cx), 0);
    feed(&shell, cx, vec![BusEvent::VariantsGone(tried.group.id)]);
    assert_eq!(found(cx), 1, "two usual sessions do");
}

#[gpui_kit::test]
fn the_pass_over_what_waits_opens_the_chat_of_the_variant_that_asks(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done, QueueStep::Asked, QueueStep::Working]);
    let (shell, cx) = tried.opens(cx);
    let asking = tried.sessions[1].clone();
    let card = asks(&asking, "Bash", "npm install");
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    let waiting = cockpit(&shell, cx).read_with(cx, |it, _| it.all_that_waits());
    let waiting: Vec<_> = waiting.iter().map(|matter| matter.session).collect();
    assert_eq!(waiting, [asking.id], "the group waits once");
    press(cx, KEY);
    frame(cx);
    let shown = cockpit(&shell, cx).read_with(cx, |it, _| it.shown_session());
    assert_eq!(shown, Some(asking.id));
}

#[gpui_kit::test]
fn a_group_that_is_gone_leads_home(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(2);
    tried.goes(&[QueueStep::Done; 2]).is_judged();
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    feed(&shell, cx, vec![BusEvent::VariantsGone(tried.group.id)]);
    frame(cx);
    assert_eq!(view(&shell, cx), CenterView::Home);
}

#[gpui_kit::test]
fn an_ordinary_task_beside_a_group_stays_in_the_queue(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(2);
    tried.goes(&[QueueStep::Working; 2]);
    let other = QueuedTask::new(QueueDraft::new(tried.harbor.id, "Receipts"), 9, time::now());
    let (shell, cx) = tried.opens(cx);
    feed(
        &shell,
        cx,
        vec![BusEvent::QueueTask(Arc::new(other.clone()))],
    );
    frame(cx);
    assert!(bounds(cx, ids::queue_task(other.id)).is_some());
}
