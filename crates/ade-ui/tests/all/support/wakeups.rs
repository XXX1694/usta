use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_ui::Shell;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Entity, Subscription, VisualTestContext};

const UNTIL_CARDS_REST: usize = 40;
pub const UNTIL_IT_STANDS: usize = 28;
const LONGEST_FADE: Duration = Duration::from_secs(5);
const ONLY_A_HANG_TAKES: Duration = Duration::from_secs(120);
pub const TICK: Duration = Duration::from_micros(16_667);

type Heard = Rc<RefCell<Vec<Instant>>>;

pub struct Wakeups {
    heard: Heard,
    since: Instant,
    _watching: Vec<Subscription>,
}

impl Wakeups {
    pub fn count(&self) -> usize {
        self.heard.borrow().len()
    }

    pub fn frames(&self) -> usize {
        let heard = self.heard.borrow();
        let frame = |at: &Instant| (*at - self.since).as_nanos() / TICK.as_nanos();
        heard.iter().map(frame).collect::<BTreeSet<_>>().len()
    }
}

fn tally<W: 'static>(entity: &Entity<W>, heard: &Heard, cx: &mut App) -> Subscription {
    let heard = heard.clone();
    cx.observe(entity, move |_, cx| {
        heard.borrow_mut().push(cx.background_executor().now());
    })
}

pub fn watch(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Wakeups {
    let heard = Heard::default();
    let (home, (sidebar, strip), center, panel, project) = shell.read_with(cx, |shell, _| {
        (
            shell.home().clone(),
            (shell.sidebar().clone(), shell.strip().clone()),
            shell.session().clone(),
            shell.panel().clone(),
            shell.project().clone(),
        )
    });
    let watching = cx.update(|_, cx| {
        vec![
            tally(shell, &heard, cx),
            tally(&home, &heard, cx),
            tally(&sidebar, &heard, cx),
            tally(&strip, &heard, cx),
            tally(&center, &heard, cx),
            tally(&panel, &heard, cx),
            tally(&project, &heard, cx),
        ]
    });
    Wakeups {
        heard,
        since: cx.executor().now(),
        _watching: watching,
    }
}

pub fn live_for(time: Duration, cx: &mut VisualTestContext) {
    for at in 0..time.as_millis() {
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        if at.is_multiple_of(TICK.as_millis()) {
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }
}

pub fn live_until(
    cx: &mut VisualTestContext,
    what: &str,
    mut missing: impl FnMut(&mut VisualTestContext) -> Option<String>,
) {
    let hangs = Instant::now() + ONLY_A_HANG_TAKES;
    loop {
        live_for(TICK, cx);
        cx.update(|window, cx| window.render_frame(cx));
        let Some(missing) = missing(cx) else {
            return;
        };
        assert!(
            Instant::now() < hangs,
            "timed out waiting for {what}: {missing}"
        );
        std::thread::sleep(TICK);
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

pub fn let_the_toolkit_rest(cx: &mut VisualTestContext) {
    let began = Instant::now();
    while began.elapsed() < LONGEST_FADE && nudge(cx) > 0 {
        std::thread::sleep(TICK);
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
    }
}

pub fn let_cards_rest(cx: &mut VisualTestContext) {
    pass(UNTIL_CARDS_REST, cx);
}
