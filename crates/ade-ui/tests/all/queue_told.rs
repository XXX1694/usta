use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, MOST_COPIES, Project, QueueDraft, QueueReason, QueueStep, QueuedTask, TaskSession,
    time,
};
use ade_ui::ids;
use ade_words::{self as say, Tongue, here};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::support::{feed, frame, open, project};

const UNTIL_A_TOOLTIP_SHOWS: Duration = Duration::from_secs(2);
const WIDE: f32 = 1440.;
const NARROW: f32 = 880.;

fn looked_at(holder: &BusEvent) -> BusEvent {
    let BusEvent::QueueTask(task) = holder else {
        panic!("{holder:?}");
    };
    let mut seen = QueuedTask::clone(task);
    seen.seen_at = Some(time::now());
    BusEvent::QueueTask(Arc::new(seen))
}

fn holds_a_copy(project: &Project, slot: u8) -> [BusEvent; 2] {
    let draft = QueueDraft::new(project.id, format!("Receipts {slot}"));
    let mut task = QueuedTask::new(draft, u32::from(slot) + 1, time::now());
    let mut session = TaskSession::new("Receipts", "", "/work/harbor_app");
    (session.project_id, session.slot) = (Some(project.id), Some(slot));
    let step = match slot {
        0 => QueueStep::Done,
        _ => QueueStep::Asked,
    };
    (task.step, task.session_id) = (step, Some(session.id));
    [
        BusEvent::Session(Arc::new(session)),
        BusEvent::QueueTask(Arc::new(task)),
    ]
}

fn said_under(cx: &mut VisualTestContext, id: ElementId) -> Vec<String> {
    cx.update(|window, _| {
        let said = texts(window).into_iter();
        let said = said.filter(|text| text.path().contains(&id));
        said.map(|text| text.text().to_owned()).collect()
    })
}

#[gpui_kit::test]
fn a_task_that_waits_for_a_copy_says_all_of_it_in_the_tooltip_of_its_row(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let draft = QueueDraft::new(harbor.id, "Trip export with one row per expense");
    let mut waiting = QueuedTask::new(draft, 0, time::now());
    waiting.reason = Some(QueueReason::NoSpace);
    let mut known = vec![BusEvent::Project(Arc::new(harbor.clone()))];
    known.extend((0..MOST_COPIES).flat_map(|slot| holds_a_copy(&harbor, slot)));
    known.push(BusEvent::QueueTask(Arc::new(waiting.clone())));
    let one_of_them = looked_at(&known[2]);
    feed(&shell, cx, known);
    let most = usize::from(MOST_COPIES);
    let row = ids::queue_task(waiting.id);

    for tongue in Tongue::ALL {
        let _here = here(tongue);
        let (short, whole) = (
            say::queue::no_copy_yet_short(most),
            say::queue::no_copy_yet(most.to_string()),
        );
        for width in [WIDE, NARROW] {
            cx.simulate_resize(size(px(width), px(900.)));
            frame(cx);
            cx.update(|window, cx| window.hover(ids::queue_words(waiting.id), cx));
            frame(cx);
            cx.executor().advance_clock(UNTIL_A_TOOLTIP_SHOWS);
            frame(cx);
            let row = said_under(cx, row.clone());
            assert!(row.contains(&short), "{tongue:?} at {width}: {row:?}");
            let told = said_under(cx, ElementId::from(ids::QUEUE_TASK_TOLD));
            assert_eq!(told, [whole.as_str()], "{tongue:?} at {width}");
        }
    }

    let _here = here(Tongue::English);
    feed(&shell, cx, vec![one_of_them]);
    frame(cx);
    let told = said_under(cx, ElementId::from(ids::QUEUE_TASK_TOLD));
    assert_eq!(
        told,
        [say::queue::no_space_yet()],
        "the pointer did not move"
    );
}
