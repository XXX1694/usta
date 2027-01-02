use std::fs;
use std::path::{Path, PathBuf};

use ade_core::week::{Opened, Week, WeekAsk};
use ade_core::{AgentStatus, Store, TextSize, time};
use ade_ui::cockpit::{Chapter, PanelTab};
use ade_ui::prefs::Loaded;
use ade_ui::{command_palette, ids, prefs, text_size};
use chrono::{DateTime, Local, TimeZone, Utc};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::queue_form::{opens_the_form, paused_queue};
use crate::settings_islands::words_at_the_right_end_on_one_line;
use crate::support::kept::{Kept, kept, open};
use crate::support::settings::click;
use crate::support::tried::Tried;
use crate::support::{cockpit, frame, session, wait_until};

const COUNTER: &str = "src/release/count.rs";
const OF_THE_WEEK: [&str; 6] = ["week", "Opened", "WeekAsk", "Store", "store", "pen"];

pub fn noon(day: u32) -> DateTime<Utc> {
    let here = Local.with_ymd_and_hms(2026, 12, day, 12, 0, 0);
    here.unwrap().with_timezone(&Utc)
}

fn this_week() -> Week {
    Week::of(time::now(), &Local)
}

fn times_in(store: &Store, week: Week, what: Opened) -> u32 {
    let all = store.opened_by_week().unwrap();
    let mut found = all
        .iter()
        .filter(|one| one.week == week && one.what == what);
    found.next().map_or(0, |one| one.times)
}

pub fn settings_that_cannot_be_read(cx: &mut VisualTestContext) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(&file, "{ oops").unwrap();
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file.clone())), cx));
    assert!(cx.update(|_, cx| prefs::fault(cx).is_some()));
    (folder, file)
}

pub fn are_repaired(file: &Path, cx: &mut VisualTestContext) {
    fs::write(file, "{}").unwrap();
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file.to_owned())), cx));
    assert!(cx.update(|_, cx| prefs::fault(cx).is_none()));
}

fn times(kept: &Kept, what: Opened) -> u32 {
    times_in(&kept.store, this_week(), what)
}

fn opens(kept: &Kept, week: Week, opened: Opened, times: u32) {
    for _ in 0..times {
        let ask = WeekAsk::Opened { week, opened };
        kept.store.keeps_of_the_week(&ask).unwrap();
    }
}

pub fn label(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Option<String> {
    let id = id.into();
    cx.update(|window, _| window.try_find(id)?.label().map(str::to_owned))
}

pub fn is_there(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

pub fn copied(cx: &mut VisualTestContext) -> String {
    let text = cx.update(|_, cx| cx.read_from_clipboard()?.text());
    text.unwrap_or_default()
}

pub fn at_the_chapter(shell: &gpui_kit::Entity<ade_ui::Shell>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1000.), px(4000.)));
    cockpit(shell, cx).update(cx, |cockpit, cx| cockpit.show_a_chapter(Chapter::Here, cx));
    wait_until(cx, "the chapter of what stays here", |cx| {
        is_there(cx, ids::SETTINGS_COUNTS_OPENED)
    });
}

#[gpui_kit::test]
fn an_opening_is_counted_once_and_staying_open_adds_nothing(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    let coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
    let (shell, cx) = open(cx, &kept, &[&coupons]);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_session(coupons.id, cx));
    frame(cx);
    assert!(kept.store.opened_by_week().unwrap().is_empty());
    let tabs = [
        PanelTab::Preview,
        PanelTab::Preview,
        PanelTab::Commits,
        PanelTab::Preview,
    ];
    for tab in tabs {
        cockpit.update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
        frame(cx);
    }
    wait_until(cx, "the tabs to be counted", |_| {
        times(&kept, Opened::Preview) == 2 && times(&kept, Opened::Commits) == 1
    });
    for _ in 0..2 {
        cockpit.update(cx, |cockpit, cx| cockpit.show_code(cx));
        frame(cx);
    }
    wait_until(cx, "the editor to be counted", |_| {
        times(&kept, Opened::Editor) == 1
    });
    for _ in 0..2 {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.show_home(cx);
            cockpit.open_board(cx);
            cockpit.open_board(cx);
        });
        frame(cx);
    }
    wait_until(cx, "the board to be counted", |_| {
        times(&kept, Opened::Board) == 2
    });
    cx.update(|window, cx| command_palette::open(&cockpit, window, cx));
    frame(cx);
    wait_until(cx, "the palette to be counted", |_| {
        times(&kept, Opened::Palette) == 1
    });
    frame(cx);
    let all = kept.store.opened_by_week().unwrap();
    let sum: u32 = all.iter().map(|one| one.times).sum();
    assert_eq!(sum, 7, "{all:?}");
    assert!(all.iter().all(|one| one.week == this_week()));
}

#[gpui_kit::test]
fn the_comparison_the_phone_and_the_services_are_counted_at_their_doors(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    let tried = Tried::so_many(2);
    let (shell, cx) = tried.opens(cx);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(kept.store.clone(), cx));
    for _ in 0..2 {
        tried.compares(&shell, cx);
    }
    wait_until(cx, "the comparison to be counted", |_| {
        times(&kept, Opened::Variants) == 1
    });
    let first = tried.sessions[0].id;
    let (ear, _) = tokio::sync::mpsc::unbounded_channel();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.stand_in([first], ear, cx);
        cockpit.offer_the_phone();
    });
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.sends_to_the_phone(first, window, cx)
        });
    });
    wait_until(cx, "the phone to be counted", |_| {
        times(&kept, Opened::Phone) == 1
    });
    cockpit.update(cx, |cockpit, cx| cockpit.show_services(cx));
    wait_until(cx, "the services to be counted", |_| {
        times(&kept, Opened::Services) == 1
    });
    let all = kept.store.opened_by_week().unwrap();
    assert_eq!(all.len(), 3, "{all:?}");
}

#[gpui_kit::test]
fn the_switch_stops_the_counting_and_a_second_press_forgets(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    let coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
    let (shell, cx) = open(cx, &kept, &[&coupons]);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    opens(&kept, this_week(), Opened::Preview, 3);
    at_the_chapter(&shell, cx);
    let row = ids::opened_in_week(this_week().first_day().to_string());
    wait_until(cx, "the week on the page", |cx| is_there(cx, row.clone()));
    assert!(
        !is_there(cx, ids::SETTINGS_FORGET_OPENED),
        "nothing is forgotten while Usta counts"
    );
    click(ids::SETTINGS_COUNTS_OPENED, cx);
    assert!(!cx.update(|_, cx| prefs::current(cx).counts_what_opens));
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Commits, cx);
        cockpit.open_board(cx);
        cockpit.show_a_chapter(Chapter::Here, cx);
    });
    frame(cx);
    assert_eq!(kept.store.opened_by_week().unwrap().len(), 1, "as it was");
    assert_eq!(times(&kept, Opened::Preview), 3, "what was counted stays");
    click(ids::SETTINGS_FORGET_OPENED, cx);
    click(ids::QUESTION_ANSWER, cx);
    wait_until(cx, "the numbers to be forgotten", |cx| {
        kept.store.opened_by_week().unwrap().is_empty() && !is_there(cx, row.clone())
    });
    assert!(!is_there(cx, ids::SETTINGS_FORGET_OPENED));
    assert!(
        is_there(cx, ids::SETTINGS_OPENED),
        "the page says that nothing is counted"
    );
    click(ids::SETTINGS_COUNTS_OPENED, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_board(cx));
    wait_until(cx, "the counting to go on", |_| {
        times(&kept, Opened::Board) == 1
    });
}

#[gpui_kit::test]
fn nothing_is_counted_while_the_settings_cannot_be_read(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    let coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
    let (shell, cx) = open(cx, &kept, &[&coupons]);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    let (_folder, file) = settings_that_cannot_be_read(cx);
    let counts = cx.update(|_, cx| prefs::current(cx).counts_what_opens);
    assert!(counts, "the switch itself stands as usual");
    cockpit.update(cx, |cockpit, cx| cockpit.open_board(cx));
    frame(cx);
    assert!(
        kept.store.opened_by_week().unwrap().is_empty(),
        "nobody could switch it off"
    );
    are_repaired(&file, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_home(cx);
        cockpit.open_board(cx);
    });
    wait_until(cx, "the counting to go on", |_| {
        times(&kept, Opened::Board) >= 1
    });
    assert_eq!(times(&kept, Opened::Board), 1);
}

#[gpui_kit::test]
fn the_page_shows_the_weeks_and_copies_them_as_plain_text(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    let (this, last) = (this_week(), this_week().earlier(1));
    opens(&kept, last, Opened::Editor, 2);
    opens(&kept, last, Opened::Phone, 1);
    opens(&kept, this, Opened::Preview, 4);
    opens(&kept, this, Opened::Queue, 12);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    at_the_chapter(&shell, cx);
    let text = "Usta: what was opened on this Mac, by week\n\
                Week of Dec 28: New task 12, Preview 4\n\
                Week of Dec 21: Editor 2, Send to phone 1";
    wait_until(cx, "the weeks on the page", |cx| {
        label(cx, ids::SETTINGS_OPENED).as_deref() == Some(text)
    });
    for week in [this, last] {
        assert!(is_there(
            cx,
            ids::opened_in_week(week.first_day().to_string())
        ));
    }
    assert!(words_at_the_right_end_on_one_line(cx) > 0);
    click(ids::SETTINGS_COPY_OPENED, cx);
    assert_eq!(copied(cx), text);
}

#[gpui_kit::test]
fn the_form_of_the_queue_is_counted_by_the_host_that_keeps_the_history(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    let kept = stand.cockpit.read_with(cx, |cockpit, _| cockpit.store());
    let kept = kept.expect("the window reads the history of its host");
    wait_until(cx, "the host to count the form", |_| {
        times_in(&kept, this_week(), Opened::Queue) == 1
    });
    assert_eq!(kept.schema_version().unwrap(), 22, "no step was added");
}

#[test]
fn the_open_counter_reads_nothing_of_what_stays_here() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(COUNTER);
    let source = fs::read_to_string(&file).unwrap();
    let written = source.split("#[cfg(test)]").next().unwrap();
    assert!(
        written.contains("fn asks_for(file: &str)"),
        "{COUNTER} was read"
    );
    let is_of_a_name = |letter: char| letter.is_alphanumeric() || letter == '_';
    let names: Vec<&str> = written.split(|letter| !is_of_a_name(letter)).collect();
    for name in OF_THE_WEEK {
        assert!(!names.contains(&name), "the open counter names {name}");
    }
}

#[gpui_kit::test]
fn weeks_that_have_no_room_leave_whole_and_the_newest_stay(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    let weeks: Vec<Week> = (0..8).map(|back| this_week().earlier(back)).collect();
    for week in &weeks {
        opens(&kept, *week, Opened::Preview, 1);
    }
    let (shell, cx) = open(cx, &kept, &[]);
    cx.executor().allow_parking();
    cx.update(|_, cx| text_size::follow(TextSize::nearest(130), cx));
    at_the_chapter(&shell, cx);
    cx.simulate_resize(size(px(880.), px(4000.)));
    let row = |week: &Week| ids::opened_in_week(week.first_day().to_string());
    wait_until(cx, "the weeks on the page", |cx| {
        is_there(cx, row(&weeks[0]))
    });
    frame(cx);
    let (page, heads) = cx.update(|window, _| {
        let heads = weeks.iter().map(|week| window.find(row(week)).bounds());
        let heads: Vec<_> = heads.collect();
        (window.find(ids::SETTINGS_OPENED).bounds(), heads)
    });
    let first = heads[0];
    let seen = heads.iter().take_while(|head| head.top() == first.top());
    let seen: Vec<_> = seen.collect();
    assert!((3..8).contains(&seen.len()), "{heads:?}");
    assert!(
        first.left() > page.left() + page.size.width / 4.,
        "{heads:?}"
    );
    assert!(
        seen.iter()
            .all(|head| head.right() <= page.right() + px(0.5))
    );
    for pair in seen.windows(2) {
        assert!(pair[0].right() <= pair[1].left(), "{heads:?}");
    }
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}
