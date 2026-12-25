use std::path::PathBuf;
use std::sync::Arc;

use ade_core::pointed;
use ade_core::{EventBus, SessionId, enclosed};
use ade_mcp::{DemoMachine, Toolbox};
use ade_ui::Shell;
use ade_ui::cockpit::PanelTab;
use ade_ui::{closed, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point};
use serde_json::json;
use tempfile::TempDir;

use crate::support::{cockpit, feed, frame, open_on, open_session, world};

const PHONE: &str = "ios:harbor-phone";
const POINTS: (f32, f32) = (402., 874.);

struct Desk<'a> {
    shell: Entity<Shell>,
    session: SessionId,
    cx: &'a mut VisualTestContext,
    _home: TempDir,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    desk_with(true, cx)
}

fn desk_with(has_a_home: bool, cx: &mut TestAppContext) -> Desk<'_> {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, session, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    let toolbox = Toolbox::on(bus, home.path(), Arc::new(DemoMachine::default()));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        if has_a_home {
            cockpit.use_home(home.path().to_path_buf(), cx);
        }
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let started = toolbox.call(session.id, "device_start", json!({ "device": PHONE }));
    let started = runtime.block_on(started);
    assert!(!started.failed, "{}", started.text);
    let mut desk = Desk {
        shell,
        session: session.id,
        cx,
        _home: home,
    };
    desk.waits_for("the phone", |desk| desk.can_point());
    desk
}

impl Desk<'_> {
    fn waits_for(&mut self, what: &str, done: impl Fn(&mut Desk<'_>) -> bool) {
        let begun = std::time::Instant::now();
        loop {
            self.cx.run_until_parked();
            frame(self.cx);
            if done(self) {
                return;
            }
            assert!(begun.elapsed().as_secs() < 20, "timed out: {what}");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    fn can_point(&mut self) -> bool {
        self.cx
            .update(|window, _| window.try_find(ids::PREVIEW_POINT).is_some())
    }

    fn at(&mut self, x: f32, y: f32) -> Point<Pixels> {
        let (shell, session) = (self.shell.clone(), self.session);
        let picture = self.cx.update(|_, cx| {
            let screens = shell.read(cx).panel().read(cx).screens(session);
            screens[0].read(cx).picture_bounds().unwrap()
        });
        let (across, down) = (x / POINTS.0, y / POINTS.1);
        picture.origin + point(picture.size.width * across, picture.size.height * down)
    }

    fn points_at(&mut self, x: f32, y: f32) {
        let before = self.attached().len();
        self.cx.simulate_keystrokes("cmd-shift-s");
        self.waits_for("the mode", |desk| desk.points());
        let place = self.at(x, y);
        self.cx.simulate_click(place, Modifiers::none());
        self.waits_for("the element in the message", |desk| {
            desk.attached().len() > before
        });
    }

    fn points(&mut self) -> bool {
        let shell = self.shell.clone();
        self.cx
            .update(|_, cx| shell.read(cx).panel().read(cx).points(cx))
    }

    fn attached(&mut self) -> Vec<PathBuf> {
        let (shell, session) = (self.shell.clone(), self.session);
        self.cx
            .update(|_, cx| shell.read(cx).session().read(cx).attached(session))
    }

    fn message(&mut self) -> String {
        let shell = self.shell.clone();
        self.cx
            .update(|_, cx| shell.read(cx).session().read(cx).message(cx))
    }
}

fn words_beside(picture: &std::path::Path) -> String {
    let words = pointed::words_of(picture.to_str().unwrap()).unwrap();
    std::fs::read_to_string(words).unwrap()
}

#[gpui_kit::test]
fn a_click_on_a_button_puts_it_into_the_message_and_sends_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.points_at(200., 630.);
    assert!(!desk.points());
    let files = desk.attached();
    let told = words_beside(&files[0]);
    assert!(told.contains("Element: button \"Sign in\""), "{told}");
    assert!(told.contains("the screen of Harbor phone (ios)"), "{told}");
    assert!(told.contains("ref e5"), "{told}");
    let shot = image::open(&files[0]).unwrap();
    assert!(shot.width() > 900 && shot.height() < 400, "only the button");

    desk.cx.simulate_input("larger");
    let message = desk.message();
    let opened = enclosed::opened(&message);
    assert_eq!(opened.words, "larger", "the caret stands in the message");
    assert_eq!(opened.files, [files[0].to_str().unwrap()]);
    assert_eq!(
        message.matches("@\"").count(),
        2,
        "the words and the picture"
    );

    desk.points_at(80., 370.);
    assert_eq!(desk.attached().len(), 2, "a second one goes beside it");
    assert_eq!(enclosed::opened(&desk.message()).words, "larger");
}

#[gpui_kit::test]
fn the_demo_that_keeps_nothing_can_be_pointed_at_too(cx: &mut TestAppContext) {
    let mut desk = desk_with(false, cx);
    desk.points_at(200., 630.);
    let files = desk.attached();
    assert!(words_beside(&files[0]).contains("Sign in"));
    std::fs::remove_dir_all(files[0].parent().unwrap()).unwrap();
}

#[gpui_kit::test]
fn the_password_never_comes_into_the_message(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    for (x, y) in [(200., 530.), (200., 465.), (200., 760.)] {
        desk.points_at(x, y);
    }
    let files = desk.attached();
    let told: Vec<String> = files.iter().map(|file| words_beside(file)).collect();
    assert!(
        told[0].contains("Element: textbox \"Password\""),
        "{}",
        told[0]
    );
    assert!(told[0].contains("Usta left it out"), "{}", told[0]);
    assert!(!told[1].contains("Usta left it out"), "{}", told[1]);
    assert!(told[2].contains("Element: screen"), "{}", told[2]);
    let covered = |file: &PathBuf| {
        let shot = image::open(file).unwrap().into_rgb8();
        shot.pixels().filter(|pixel| pixel.0 == [128; 3]).count()
    };
    assert!(covered(&files[0]) > 1062 * 156 / 2, "the field itself");
    assert!(
        covered(&files[2]) > 50_000,
        "and on the whole screen, made smaller"
    );
}

#[gpui_kit::test]
fn a_release_has_no_way_to_point_until_its_door_is_open(cx: &mut TestAppContext) {
    let is_open = closed::as_in_a_release(|| closed::Part::Point.is_open());
    let mut desk = desk(cx);
    let shown = closed::as_in_a_release(|| {
        frame(desk.cx);
        desk.can_point()
    });
    assert_eq!(shown, is_open);
}
