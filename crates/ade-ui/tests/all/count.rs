use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ade_core::counted::{Counted, Mark};
use ade_core::time;
use ade_core::{AgentStatus, BusEvent};
use ade_release::{Fault, Release};
use ade_ui::release::count::{self, Counts, PAGE};
use ade_ui::release::{self, Hands, Heard, Way};
use ade_ui::shortcuts::OpenSettings;
use ade_ui::{ids, layout_memory, news, prefs};
use ade_words::{Tongue, here};
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::keys::bind;
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::{feed, frame, open, project, session};

const SATURDAY: &str = "2026-12-26T09:00:00Z";
const A_DAY: i64 = 24;

#[derive(Clone, Default)]
struct GitHub {
    asked: Arc<Mutex<Vec<Mark>>>,
    versions: Arc<Mutex<Vec<String>>>,
    is_away: Arc<Mutex<bool>>,
    proofs: Arc<AtomicUsize>,
    is_a_build_of_somebody: bool,
}

impl GitHub {
    fn counts(&self) -> Counts {
        let (own, proved, version) = (self.clone(), self.clone(), self.clone());
        Counts {
            is_official: Arc::new(move || {
                proved.proofs.fetch_add(1, Ordering::SeqCst);
                !proved.is_a_build_of_somebody
            }),
            adds: Arc::new(move |mark| {
                own.asked.lock().unwrap().push(mark);
                !*own.is_away.lock().unwrap()
            }),
            adds_the_version: Arc::new(move |tag| {
                version.versions.lock().unwrap().push(tag);
                !*version.is_away.lock().unwrap()
            }),
        }
    }

    fn proofs(&self) -> usize {
        self.proofs.load(Ordering::SeqCst)
    }

    fn asked(&self) -> Vec<Mark> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }

    fn versions(&self) -> Vec<String> {
        std::mem::take(&mut *self.versions.lock().unwrap())
    }

    fn goes_away(&self, is_away: bool) {
        *self.is_away.lock().unwrap() = is_away;
    }
}

fn pass(step: TimeDelta, cx: &mut VisualTestContext) {
    time::hold(time::now() + step);
    cx.executor().advance_clock(step.to_std().unwrap());
    cx.run_until_parked();
}

fn minutes(count: i64, cx: &mut VisualTestContext) {
    (0..count).for_each(|_| pass(TimeDelta::minutes(1), cx));
}

fn hours(count: i64, cx: &mut VisualTestContext) {
    (0..count).for_each(|_| pass(TimeDelta::hours(1), cx));
}

fn kept(cx: &mut VisualTestContext) -> Counted {
    cx.update(|_, cx| layout_memory::current(cx).counted)
}

fn shows(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

fn counts<'a>(
    github: &GitHub,
    cx: &'a mut TestAppContext,
) -> (gpui_kit::Entity<ade_ui::Shell>, &'a mut VisualTestContext) {
    time::hold(SATURDAY.parse().unwrap());
    let counts = github.counts();
    cx.update(|cx| count::count(counts, cx));
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.update(|window, _| window.activate_window());
    frame(cx);
    (shell, cx)
}

fn is_told(cx: &mut VisualTestContext) {
    let an_hour_ago = time::now().timestamp() - 3_600;
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| kept.counted.told_at = Some(an_hour_ago));
    });
}

fn is_not_told(cx: &mut VisualTestContext) {
    cx.update(|_, cx| layout_memory::change(cx, |kept| kept.counted = Counted::default()));
}

fn settings(cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1000.), px(4000.)));
    cx.update(|window, cx| window.dispatch_action(Box::new(OpenSettings), cx));
    frame(cx);
}

#[gpui_kit::test]
fn a_day_of_use_is_one_visit_however_long_it_lasts(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    minutes(1, cx);
    assert_eq!(github.asked(), Mark::ALL);
    hours(14, cx);
    assert!(github.asked().is_empty(), "once a day is enough");
    hours(A_DAY, cx);
    assert_eq!(github.asked(), [Mark::Day], "Sunday is of the same week");
    hours(A_DAY, cx);
    assert_eq!(github.asked(), [Mark::Day, Mark::Week], "Monday");
    assert_eq!(github.proofs(), 3, "the signature is looked at once a day");
}

#[gpui_kit::test]
fn a_build_usta_has_not_signed_never_asks_and_says_nothing(cx: &mut TestAppContext) {
    let github = GitHub {
        is_a_build_of_somebody: true,
        ..GitHub::default()
    };
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    hours(3 * A_DAY, cx);
    assert!(github.asked().is_empty());
    assert_eq!(github.proofs(), 1);
    assert_eq!(kept(cx).day, None);
    frame(cx);
    assert!(shows(cx, ids::HOME_WELCOME) && !shows(cx, ids::COUNT_TOLD));
}

#[gpui_kit::test]
fn switched_off_is_not_one_request(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    settings(cx);
    click(ids::SETTINGS_COUNT, cx);
    assert!(!cx.update(|_, cx| prefs::current(cx).counts_me));
    hours(3 * A_DAY, cx);
    assert!(github.asked().is_empty());
    assert_eq!(github.proofs(), 0);
    click(ids::SETTINGS_COUNT, cx);
    minutes(1, cx);
    assert_eq!(github.asked(), Mark::ALL, "and on again");
}

#[gpui_kit::test]
fn nobody_is_counted_before_the_line_was_on_the_screen(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_not_told(cx);
    hours(2 * A_DAY, cx);
    assert!(github.asked().is_empty());
}

#[gpui_kit::test]
fn a_home_with_sessions_still_says_the_counter_once(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (shell, cx) = counts(&github, cx);
    is_not_told(cx);
    let harbor = project("harbor");
    let working = session(&harbor, "Uneven splits", AgentStatus::Working);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(std::sync::Arc::new(harbor)),
            BusEvent::Session(std::sync::Arc::new(working)),
        ],
    );
    frame(cx);
    assert!(!shows(cx, ids::HOME_WELCOME), "sessions are already there");
    assert!(
        shows(cx, ids::COUNT_TOLD),
        "the line must reach who skipped Welcome"
    );
    assert!(kept(cx).told_at.is_some());
    minutes(11, cx);
    assert_eq!(github.asked(), Mark::ALL);
}

#[gpui_kit::test]
fn the_first_screen_says_it_and_leaves_ten_minutes_to_switch_it_off(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    assert!(shows(cx, ids::HOME_WELCOME) && shows(cx, ids::COUNT_TOLD));
    minutes(9, cx);
    assert!(github.asked().is_empty(), "there is still time");
    minutes(2, cx);
    assert_eq!(github.asked(), Mark::ALL);
}

#[gpui_kit::test]
fn the_line_is_seen_whole_in_the_smallest_window_in_every_tongue(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        cx.update(|window, _| window.refresh());
        frame(cx);
        let line = bounds(cx, ids::COUNT_TOLD).unwrap();
        assert!(line.bottom() <= px(640.), "{tongue:?}: {line:?}");
        assert!(line.right() <= px(880.), "{tongue:?}: {line:?}");
    }
}

#[gpui_kit::test]
fn without_a_connection_it_is_silent_until_the_next_day(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    github.goes_away(true);
    hours(5, cx);
    assert_eq!(github.asked(), [Mark::Day], "one try");
    assert_eq!(kept(cx).week, None);
    github.goes_away(false);
    hours(5, cx);
    assert!(github.asked().is_empty(), "not again today");
    hours(5, cx);
    assert_eq!(github.asked(), Mark::ALL);
}

#[gpui_kit::test]
fn a_window_nobody_looks_at_is_not_a_day_of_use(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    cx.deactivate_window();
    hours(2 * A_DAY, cx);
    assert!(github.asked().is_empty());
}

#[gpui_kit::test]
fn a_window_that_does_not_count_says_nothing_of_it(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    frame(cx);
    assert!(shows(cx, ids::HOME_WELCOME));
    assert!(!shows(cx, ids::COUNT_TOLD));
    assert_eq!(kept(cx), Counted::default());
}

#[gpui_kit::test]
fn what_is_new_says_it_once(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    let here = Release::tagged("v0.7.0-beta.34").unwrap();
    is_not_told(cx);
    for is_first in [true, false] {
        cx.update(|window, cx| {
            layout_memory::change(cx, |kept| kept.release_seen = None);
            news::show_once(&here, true, window, cx);
        });
        frame(cx);
        assert!(shows(cx, ids::NEWS_DONE));
        let told =
            cx.update(|window, _| window.within(ids::NEWS).try_find(ids::COUNT_TOLD).is_some());
        assert_eq!(told, is_first);
        assert!(kept(cx).told_at.is_some());
        click(ids::NEWS_DONE, cx);
    }
}

#[gpui_kit::test]
fn settings_lead_to_the_open_numbers(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    settings(cx);
    click(ids::SETTINGS_HOW_MANY, cx);
    assert_eq!(cx.opened_url().as_deref(), Some(PAGE));
}

fn watches(version: &str, build: &str, cx: &mut VisualTestContext) {
    let hands = Hands {
        finds: Arc::new(|| Way::Itself),
        brings: Arc::new(|_, _, _| Err(Fault::Damaged)),
        ..Hands::default()
    };
    let door: release::Door = Arc::new(|| Heard::Nobody);
    cx.update(|_, cx| release::watch(version, Some(build), door, hands, cx));
}

#[gpui_kit::test]
fn a_version_is_asked_once_after_the_day_marks(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    watches("0.12.0", "39", cx);
    minutes(1, cx);
    assert_eq!(github.asked(), Mark::ALL);
    assert_eq!(github.versions(), ["0.12.0-beta.39"]);
    assert_eq!(kept(cx).version.as_deref(), Some("0.12.0-beta.39"));
    hours(A_DAY, cx);
    assert_eq!(github.asked(), [Mark::Day]);
    assert!(github.versions().is_empty(), "once per tag");
}

#[gpui_kit::test]
fn a_version_waits_the_ten_minutes_to_switch_the_counter_off(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    watches("0.12.0", "39", cx);
    minutes(9, cx);
    assert!(github.asked().is_empty());
    assert!(github.versions().is_empty());
    minutes(2, cx);
    assert_eq!(github.asked(), Mark::ALL);
    assert_eq!(github.versions(), ["0.12.0-beta.39"]);
}

#[gpui_kit::test]
fn a_version_that_did_not_come_through_is_not_asked_again(cx: &mut TestAppContext) {
    let github = GitHub::default();
    let (_shell, cx) = counts(&github, cx);
    is_told(cx);
    watches("0.12.0", "39", cx);
    github.goes_away(true);
    minutes(1, cx);
    assert_eq!(github.asked(), [Mark::Day], "day fails first");
    assert!(
        github.versions().is_empty(),
        "version waits for the day marks"
    );
    minutes(1, cx);
    assert_eq!(github.versions(), ["0.12.0-beta.39"]);
    assert_eq!(kept(cx).version.as_deref(), Some("0.12.0-beta.39"));
    github.goes_away(false);
    hours(A_DAY, cx);
    assert_eq!(github.asked(), Mark::ALL);
    assert!(github.versions().is_empty(), "one try per tag");
}
