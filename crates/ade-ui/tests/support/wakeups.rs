use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use ade_ui::Shell;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Entity, Subscription, VisualTestContext};

const UNTIL_CARDS_REST: usize = 40;
pub const TICK: Duration = Duration::from_micros(16_667);

pub struct Wakeups {
    count: Rc<Cell<usize>>,
    _watching: Vec<Subscription>,
}

impl Wakeups {
    pub fn count(&self) -> usize {
        self.count.get()
    }
}

fn tally<W: 'static>(entity: &Entity<W>, count: &Rc<Cell<usize>>, cx: &mut App) -> Subscription {
    let count = count.clone();
    cx.observe(entity, move |_, _| count.set(count.get() + 1))
}

pub fn watch(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Wakeups {
    let count = Rc::new(Cell::new(0));
    let (sidebar, center, panel, project) = shell.read_with(cx, |shell, _| {
        (
            shell.sidebar().clone(),
            shell.session().clone(),
            shell.panel().clone(),
            shell.project().clone(),
        )
    });
    let watching = cx.update(|_, cx| {
        vec![
            tally(shell, &count, cx),
            tally(&sidebar, &count, cx),
            tally(&center, &count, cx),
            tally(&panel, &count, cx),
            tally(&project, &count, cx),
        ]
    });
    Wakeups {
        count,
        _watching: watching,
    }
}

pub fn nudge(cx: &mut VisualTestContext) -> usize {
    cx.executor().advance_clock(TICK);
    cx.update(|window, cx| window.simulate_next_frame(cx))
}

pub fn pass(ticks: usize, cx: &mut VisualTestContext) -> usize {
    let mut requested = 0;
    for _ in 0..ticks {
        requested += nudge(cx);
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
    }
    requested
}

pub fn let_cards_rest(cx: &mut VisualTestContext) {
    pass(UNTIL_CARDS_REST, cx);
}
