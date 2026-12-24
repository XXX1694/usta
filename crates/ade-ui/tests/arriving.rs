#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, EventId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use support::wakeups::pass;
use support::{cockpit, command, feed, open, open_session, project, session, trace};

const SETTLED: usize = 60;
const SAID: &str = "The total ignored the count, so a basket of three showed the price of one.";

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    drawn: Rc<Cell<usize>>,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Basket total", AgentStatus::Idle);
    let first = message(&busy, "Reading the checkout flow.");
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(busy.clone())),
            BusEvent::Trace(Arc::new(first)),
        ],
    );
    open_session(&shell, cx, busy.id);
    pass(SETTLED, cx);
    let chat = shell.read_with(cx, |shell, _| shell.session().clone());
    let drawn = Rc::new(Cell::new(0));
    let count = Rc::clone(&drawn);
    cx.update(|_, cx| {
        cx.observe(&chat, move |_, _| count.set(count.get() + 1))
            .detach();
    });
    Desk {
        shell,
        session: busy,
        drawn,
        cx,
    }
}

fn message(of: &TaskSession, text: &str) -> TraceEvent {
    trace(of, TraceKind::Message, "Said")
        .with_payload(TracePayload::Text {
            text: text.to_owned(),
        })
        .finished()
}

impl Desk<'_> {
    fn tell(&mut self, told: Vec<TraceEvent>) {
        let told = told.into_iter();
        let events = told.map(|event| BusRecv::Event(BusEvent::Trace(Arc::new(event))));
        cockpit(&self.shell, self.cx).update(self.cx, |cockpit, cx| {
            cockpit.receive(events.collect(), cx);
        });
    }

    fn shows(&mut self, said: &str) -> usize {
        self.cx.update(|window, _| {
            let drawn = texts(window);
            drawn.iter().filter(|text| text.text() == said).count()
        })
    }
}

#[gpui_kit::test]
fn a_message_is_there_whole_in_its_first_frame_and_drawn_once(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let said = message(&desk.session, SAID);
    desk.tell(vec![said]);
    assert_eq!(desk.shows(SAID), 1, "the first frame lacks the words");
    let told = desk.drawn.get();
    desk.cx.run_until_parked();
    assert_eq!(desk.drawn.get(), told, "the same words are drawn again");
}

#[gpui_kit::test]
fn a_burst_of_messages_is_drawn_once(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let words: Vec<String> = (0..7).map(|at| format!("{SAID} And {at} more.")).collect();
    let burst = words.iter().map(|text| message(&desk.session, text));
    let burst = burst.collect();
    desk.tell(burst);
    for text in &words {
        assert_eq!(desk.shows(text), 1, "{text}");
    }
    let told = desk.drawn.get();
    desk.cx.run_until_parked();
    assert_eq!(desk.drawn.get(), told);
}

fn tool(of: &TaskSession, at: usize) -> TraceEvent {
    let text = format!("make part-{at}");
    let mut step = command(of, &text);
    if at.is_multiple_of(2) {
        step = message(of, &text);
    }
    step
}

impl Desk<'_> {
    fn heights(&mut self, rows: &[EventId]) -> Vec<f32> {
        self.cx.update(|window, _| {
            let height = |id: &EventId| {
                let row = window.try_find(ids::timeline_row(*id));
                let row = row.or_else(|| window.try_find(ids::timeline_event(*id)));
                row.map_or(0., |row| {
                    if row.visible() {
                        f32::from(row.bounds().size.height)
                    } else {
                        0.
                    }
                })
            };
            rows.iter().map(height).collect()
        })
    }
}

#[gpui_kit::test]
fn a_few_rows_open_and_many_are_simply_there(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let few: Vec<TraceEvent> = (0..2).map(|at| tool(&desk.session, at)).collect();
    let ids: Vec<EventId> = few.iter().map(|event| event.id).collect();
    desk.tell(few);
    assert_eq!(desk.heights(&ids), [0., 0.], "they open");
    pass(SETTLED, desk.cx);
    assert!(desk.heights(&ids).iter().all(|height| *height > 10.));

    let many: Vec<TraceEvent> = (2..9).map(|at| tool(&desk.session, at)).collect();
    let ids: Vec<EventId> = many.iter().map(|event| event.id).collect();
    desk.tell(many);
    let there = desk.heights(&ids);
    assert!(there.iter().all(|height| *height > 10.), "{there:?}");
}

fn seen_of_the_rule(cx: &mut VisualTestContext) -> Option<f32> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let painted = window.painted_quads().into_iter();
        let parts: Vec<_> = painted
            .filter(|quad| {
                let size = quad.bounds.size;
                let is_thin = (size.width.0 - 2. * scale).abs() < 0.5;
                is_thin && size.height.0 > 10. * scale && !quad.background.is_transparent()
            })
            .collect();
        let whole = parts.first()?.bounds;
        let bottoms = parts
            .iter()
            .map(|part| part.content_mask.bounds.bottom().0.min(whole.bottom().0));
        let seen = bottoms.fold(whole.top().0, f32::max) - whole.top().0;
        Some(seen / whole.size.height.0)
    })
}

#[gpui_kit::test]
fn what_the_person_said_is_never_seen_cut_in_half(cx: &mut TestAppContext) {
    const THE_MOTION: usize = 27;
    let mut desk = desk(cx);
    let said = trace(&desk.session, TraceKind::Prompt, "Explain what this does").finished();
    desk.tell(vec![said]);
    for frame in 0..THE_MOTION {
        pass(1, desk.cx);
        let seen = seen_of_the_rule(desk.cx);
        assert!(
            seen.is_none_or(|seen| seen > 0.92),
            "{seen:?} in frame {frame}"
        );
    }
    assert_eq!(seen_of_the_rule(desk.cx), Some(1.0), "the motion is over");
}
