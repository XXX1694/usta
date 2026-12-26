use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Folder, GroupState, Kept, NoPicture, Project, QueueDraft, QueueStep,
    QueuedTask, Size, TaskSession, VariantCheck, VariantChecks, VariantDraft, VariantGroup,
    VariantGroupId, VariantPicture, VariantsDraft, time,
};
use ade_git::Met;
use ade_ui::cockpit::{Between, CenterView};
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::triage::{KEY, asks};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{cockpit, feed, frame, open, project, session};

const WIDTHS: [f32; 3] = [1440., 1000., 880.];

struct Tried {
    harbor: Project,
    group: VariantGroup,
    tasks: Vec<QueuedTask>,
    sessions: Vec<TaskSession>,
}

impl Tried {
    fn so_many(many: usize) -> Self {
        let harbor = project("harbor_app");
        let each = vec![VariantDraft::default(); many];
        let draft = VariantsDraft::new(harbor.id, "Uneven splits", each);
        let base = ("7c2e91a0d4".to_owned(), Some("main".to_owned()));
        let made = VariantGroup::of(VariantGroupId::new(), &draft, base, 0, time::now());
        let (mut group, tasks) = made;
        group.has_copies = true;
        let sessions = group.variants.iter().map(|variant| {
            session(&harbor, "Uneven splits", AgentStatus::Working).with_id(variant.session)
        });
        Self {
            sessions: sessions.collect(),
            harbor,
            group,
            tasks,
        }
    }

    fn goes(&mut self, steps: &[QueueStep]) -> &mut Self {
        for (at, step) in steps.iter().enumerate() {
            let variant = &mut self.group.variants[at];
            variant.course = variant.course.clone().goes(*step, time::now());
            variant.proof.ended = step.is_over().then_some(*step);
            self.sessions[at].agent_status = match step {
                QueueStep::Asked => AgentStatus::NeedsYou,
                step if step.is_over() => AgentStatus::Done,
                _ => AgentStatus::Working,
            };
        }
        self
    }

    fn is_judged(&mut self) -> &mut Self {
        for variant in &mut self.group.variants {
            variant.proof.checks = VariantChecks::Ran(vec![VariantCheck {
                name: "tests".to_owned(),
                passed: variant.no != 2,
                how: String::new(),
            }]);
            variant.proof.size = Some(Size {
                files: 8,
                added: 99,
                removed: 10,
            });
            variant.proof.picture = VariantPicture::Missing(NoPicture::NoDevCommand);
        }
        (self.group.state, self.group.is_judged) = (GroupState::Ready, true);
        self
    }

    fn told(&self) -> BusEvent {
        BusEvent::Variants(Arc::new(self.group.clone()))
    }

    fn events(&self) -> Vec<BusEvent> {
        let sessions = self.sessions.iter().cloned().map(Arc::new);
        let tasks = self.tasks.iter().cloned().map(Arc::new);
        let mut events = vec![BusEvent::Project(Arc::new(self.harbor.clone()))];
        events.extend(sessions.map(BusEvent::Session));
        events.extend(tasks.map(BusEvent::QueueTask));
        events.push(self.told());
        events
    }

    fn opens<'a>(&self, cx: &'a mut TestAppContext) -> (Entity<Shell>, &'a mut VisualTestContext) {
        let (shell, cx) = open(cx, None);
        bind(&shell, cx);
        feed(&shell, cx, self.events());
        cx.simulate_resize(size(px(WIDTHS[0]), px(900.)));
        pass(UNTIL_IT_STANDS, cx);
        (shell, cx)
    }

    fn compares(&self, shell: &Entity<Shell>, cx: &mut VisualTestContext) {
        cockpit(shell, cx).update(cx, |it, cx| it.open_variants(self.group.id, cx));
        frame(cx);
        frame(cx);
    }
}

fn view(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> CenterView {
    cockpit(shell, cx).read_with(cx, |it, _| it.view())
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
        cx.update(|window, _| window.remove_window());
        cx.run_until_parked();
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
fn a_picture_that_comes_last_moves_nothing(cx: &mut TestAppContext) {
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    for variant in &mut tried.group.variants {
        variant.proof.picture = VariantPicture::NotYet;
    }
    let (shell, cx) = tried.opens(cx);
    tried.compares(&shell, cx);
    let below = |cx: &mut VisualTestContext| bounds(cx, ids::variant_row("checks")).unwrap().top();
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
    let page = cx.update(|window, _| {
        let drawn = gpui_kit::base::test_support::texts(window);
        let told: Vec<String> = drawn.iter().map(|it| it.text().to_owned()).collect();
        told.join("|")
    });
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
            files: vec![Met {
                path: "lib/total.dart".to_owned(),
                places: 2,
            }],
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
    let folder = tried.group.variants[0].folder.clone();
    assert_eq!(folder, Folder::Here);
}
