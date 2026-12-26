use std::cell::Cell;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Guest, Store};
use ade_ui::editor::reasons::{Reason, Unsaved};
use ade_ui::quit::{self, Why};
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext};

use crate::editor_page::{Bench, bench};
use crate::quit_system::asked;
use crate::support::{cockpit, feed, frame, project, session, wait_until};

const A_PAUSE: Duration = Duration::from_millis(600);

impl Bench<'_> {
    fn asks(&mut self) -> bool {
        frame(self.cx);
        self.cx.update(|window, cx| window.has_active_dialog(cx))
    }

    fn answers(&mut self, button: &'static str) {
        self.cx.update(|window, cx| window.click(button, cx));
        frame(self.cx);
        frame(self.cx);
    }

    fn offers(&mut self) -> String {
        frame(self.cx);
        self.cx.update(|window, _| {
            let found = window.try_find(ids::QUESTION_ANSWER);
            let label = found.and_then(|found| found.label().map(ToString::to_string));
            label.unwrap_or_default()
        })
    }

    fn agents_outlive_the_window(&mut self) {
        self.cx.update(|_, cx| quit::plays_a_host(cx));
    }

    fn types_in(&mut self, name: &str) -> PathBuf {
        let path = self.file(name, "KEY=1\n");
        self.opens(&path);
        self.cx.simulate_input("mine");
        frame(self.cx);
        path
    }

    fn drafts(&self) -> usize {
        let folder = self.room.path().join("data").join("drafts");
        let files = fs::read_dir(folder).into_iter().flatten().flatten();
        let texts = files.filter(|file| {
            let held = fs::read(file.path()).unwrap_or_default();
            held.windows(4).any(|part| part == b"mine")
        });
        texts.count()
    }

    fn quits(&mut self, shell: &Entity<Shell>) -> bool {
        let cockpit = cockpit(shell, self.cx);
        let goes = self
            .cx
            .update(|window, cx| quit::request(&cockpit, window, cx));
        frame(self.cx);
        goes
    }

    fn knows_when_it_leaves(&mut self) -> Rc<Cell<bool>> {
        let (told, heard) = std::sync::mpsc::channel();
        let told = std::sync::Mutex::new(told);
        let has_left = Rc::new(Cell::new(false));
        self.cx.update(|_, cx| {
            let tells = move || told.lock().unwrap().send(()).is_ok();
            quit::end_runs_first(tells, cx);
        });
        let knows = Rc::clone(&has_left);
        let clock = self.cx.executor();
        self.cx
            .update(|_, cx| {
                cx.spawn(async move |_| {
                    while heard.try_recv().is_err() {
                        clock.timer(Duration::from_millis(10)).await;
                    }
                    knows.set(true);
                })
            })
            .detach();
        has_left
    }

    fn passes(&mut self, time: Duration) {
        self.cx.executor().advance_clock(time);
        frame(self.cx);
    }

    fn reasons(&self, path: &Path) -> Vec<Reason> {
        self.page.read_with(self.cx, |page, cx| {
            let document = page.document(path).expect("the tab is there");
            document.read(cx).reasons()
        })
    }
}

#[gpui_kit::test]
fn quitting_waits_for_the_last_letters(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    bench.types_in("total.txt");
    assert_eq!(bench.drafts(), 0, "the pause is not over");
    let ready = bench.cx.update(|_, cx| quit::ready_to_leave(cx));
    let ready = ready.expect("a text is not on the disk yet");
    let is_ready = Rc::new(Cell::new(false));
    let tells = Rc::clone(&is_ready);
    bench
        .cx
        .update(|_, cx| {
            cx.spawn(async move |_| {
                ready.await;
                tells.set(true);
            })
        })
        .detach();
    frame(bench.cx);
    assert!(is_ready.get());
    assert_eq!(bench.drafts(), 1);
    let again = bench.cx.update(|_, cx| quit::ready_to_leave(cx));
    assert!(again.is_none(), "there is nothing more to wait for");
}

fn quitting_asks_to_save(shell: &Entity<Shell>, mut bench: Bench<'_>) {
    let path = bench.types_in(".env");
    let has_left = bench.knows_when_it_leaves();
    assert!(!bench.quits(shell));
    assert!(bench.asks());
    bench.answers(ids::QUESTION_CANCEL);
    bench.passes(A_PAUSE);
    assert!(!has_left.get());
    assert_eq!(fs::read_to_string(&path).unwrap(), "KEY=1\n");

    assert!(!bench.quits(shell));
    bench.answers(ids::QUESTION_ANSWER);
    bench.passes(A_PAUSE);
    assert_eq!(fs::read_to_string(&path).unwrap(), "mineKEY=1\n");
    assert!(has_left.get(), "it was saved, so Usta quits");
}

#[gpui_kit::test]
fn quitting_asks_to_save_a_text_that_is_kept_nowhere(cx: &mut TestAppContext) {
    let (shell, bench) = bench(cx);
    quitting_asks_to_save(&shell, bench);
}

#[gpui_kit::test]
fn quitting_asks_to_save_also_when_agents_outlive_the_window(cx: &mut TestAppContext) {
    let (shell, mut bench) = bench(cx);
    bench.agents_outlive_the_window();
    quitting_asks_to_save(&shell, bench);
}

fn a_text_goes_without_a_trace(shell: &Entity<Shell>, mut bench: Bench<'_>) {
    let path = bench.types_in(".env");
    let has_left = bench.knows_when_it_leaves();
    assert!(!bench.quits(shell));
    bench.answers(ids::QUESTION_OTHER);
    bench.passes(A_PAUSE);
    assert!(has_left.get());
    assert_eq!(fs::read_to_string(&path).unwrap(), "KEY=1\n");
    assert_eq!(bench.drafts(), 0);
}

#[gpui_kit::test]
fn a_text_that_may_go_goes_without_a_trace(cx: &mut TestAppContext) {
    let (shell, bench) = bench(cx);
    a_text_goes_without_a_trace(&shell, bench);
}

#[gpui_kit::test]
fn a_text_that_may_go_goes_also_when_agents_outlive_the_window(cx: &mut TestAppContext) {
    let (shell, mut bench) = bench(cx);
    bench.agents_outlive_the_window();
    a_text_goes_without_a_trace(&shell, bench);
}

#[gpui_kit::test]
fn the_files_are_asked_about_first_and_the_agents_after_them(cx: &mut TestAppContext) {
    let (shell, mut bench) = bench(cx);
    bench.agents_outlive_the_window();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let cockpit = bench.cockpit.clone();
    cockpit.update(bench.cx, |cockpit, cx| cockpit.use_store(store, cx));
    let kiln = project("kiln");
    let guest = session(&kiln, "Round the total", AgentStatus::Working)
        .with_guest(Guest::named("gemini", "Gemini CLI"));
    let events = vec![
        BusEvent::Project(Arc::new(kiln)),
        BusEvent::Session(Arc::new(guest)),
    ];
    feed(&shell, bench.cx, events);
    let path = bench.types_in(".env");
    let has_left = bench.knows_when_it_leaves();

    assert!(!bench.quits(&shell));
    assert_eq!(bench.offers(), "Save");
    bench.answers(ids::QUESTION_OTHER);
    assert_eq!(bench.offers(), "Leave it working");
    bench.answers(ids::QUESTION_CANCEL);
    bench.passes(A_PAUSE);
    assert!(!has_left.get(), "a no to the second question is a no");

    assert!(!bench.quits(&shell));
    assert_eq!(bench.offers(), "Save", "the text is still there");
    bench.presses("enter");
    assert_eq!(fs::read_to_string(&path).unwrap(), "mineKEY=1\n");
    assert_eq!(bench.offers(), "Leave it working");
    assert!(!has_left.get());
    bench.answers(ids::QUESTION_ANSWER);
    bench.passes(A_PAUSE);
    assert!(has_left.get());
}

#[gpui_kit::test]
fn usta_stays_when_the_last_save_is_refused(cx: &mut TestAppContext) {
    let (shell, mut bench) = bench(cx);
    let path = bench.types_in(".env");
    let other = bench.file("other.txt", "one\n");
    bench.opens(&other);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let has_left = bench.knows_when_it_leaves();
    assert!(!bench.quits(&shell));
    bench.answers(ids::QUESTION_ANSWER);
    bench.passes(A_PAUSE);
    assert!(!has_left.get());
    assert_eq!(bench.front(), Some(path.clone()), "the text is in front");
    assert!(
        bench
            .reasons(&path)
            .contains(&Reason::NotSaved(Unsaved::NoAccess))
    );
}

#[gpui_kit::test]
fn the_mac_hears_of_an_unsaved_text_before_it_goes(cx: &mut TestAppContext) {
    let (shell, mut bench) = bench(cx);
    let path = bench.types_in(".env");
    let answer = asked(&shell, Why::LogOut, bench.cx);
    assert!(bench.asks());
    assert_eq!(answer.get(), None);
    bench.answers(ids::QUESTION_CANCEL);
    wait_until(bench.cx, "the Mac to hear a no", |_| answer.get().is_some());
    assert_eq!(answer.get(), Some(false));
    bench.presses("cmd-s");
    assert_eq!(fs::read_to_string(&path).unwrap(), "mineKEY=1\n");
    let answer = asked(&shell, Why::LogOut, bench.cx);
    assert_eq!(answer.get(), Some(true));
}

#[gpui_kit::test]
fn a_tab_whose_save_was_refused_stays_and_goes_on_listening(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.types_in(".env");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    bench.presses("cmd-w");
    assert!(bench.asks());
    bench.answers(ids::QUESTION_ANSWER);
    assert_eq!(bench.front(), Some(path.clone()));
    let refused = Reason::NotSaved(Unsaved::NoAccess);
    assert!(bench.reasons(&path).contains(&refused));
    assert!(bench.sees(ids::CODE_REASON));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    bench.presses("cmd-s");
    assert_eq!(fs::read_to_string(&path).unwrap(), "mineKEY=1\n");
    assert_eq!(bench.front(), Some(path), "a later save closes nothing");
}

#[gpui_kit::test]
fn a_saved_private_text_lets_its_tab_go(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.types_in(".env");
    bench.presses("cmd-w");
    bench.answers(ids::QUESTION_ANSWER);
    assert_eq!(fs::read_to_string(&path).unwrap(), "mineKEY=1\n");
    assert_eq!(bench.front(), None);
}

#[gpui_kit::test]
fn a_text_that_could_not_be_kept_comes_back_and_asks(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let drafts = bench.room.path().join("data").join("drafts");
    fs::remove_dir_all(&drafts).ok();
    fs::create_dir_all(bench.room.path().join("data")).unwrap();
    fs::write(&drafts, "no folder can be here").unwrap();
    let path = bench.types_in("total.txt");
    bench.presses("cmd-w");
    assert_eq!(bench.front(), Some(path.clone()), "nothing keeps this text");
    assert!(bench.asks());
    bench.answers(ids::QUESTION_OTHER);
    assert_eq!(bench.front(), None);
    assert_eq!(fs::read_to_string(&path).unwrap(), "KEY=1\n");
}

#[gpui_kit::test]
fn a_link_to_a_private_file_is_private(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let secret = bench.file(".env", "KEY=1\n");
    let link = bench.room.path().join("settings");
    symlink(&secret, &link).unwrap();
    bench.opens(&link);
    assert_eq!(bench.reasons(&link), [Reason::Private]);
    bench.cx.simulate_input("mine");
    frame(bench.cx);
    bench.presses("cmd-w");
    assert!(bench.asks());
    assert_eq!(bench.drafts(), 0);
}

#[gpui_kit::test]
fn a_tab_opened_again_at_once_has_all_its_letters(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.types_in("total.txt");
    let text = bench.cx.update(|window, cx| {
        bench.page.update(cx, |page, cx| {
            page.close(&path, window, cx);
            page.open(&path, ade_ui::editor::desk::How::ToStay, window, cx);
            let field = page.front().unwrap().read(cx).field();
            field.map(|field| field.read(cx).text().to_string())
        })
    });
    assert_eq!(text.as_deref(), Some("mineKEY=1\n"));
    frame(bench.cx);
    bench.presses("cmd-w");
    assert_eq!(bench.front(), None);
    assert_eq!(bench.drafts(), 1);
}
