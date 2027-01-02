use std::path::PathBuf;
use std::sync::Arc;

use ade_board::{LaneState, Look, Pair, Rect, RunIs, RunState, Stands, StepState, changed, pairs};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession, enclosed};
use ade_ui::Shell;
use ade_ui::cockpit::Comparison;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Entity, Keystroke, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size,
};
use image::{Rgb, RgbImage};
use tempfile::TempDir;

use crate::support::{cockpit, feed, frame, open, open_session, project, session};

const SIZE: (u32, u32) = (300, 650);
const BUTTON: Rect = Rect {
    left: 30,
    top: 400,
    right: 270,
    bottom: 450,
};

struct Desk<'a> {
    shell: Entity<Shell>,
    session: SessionId,
    home: TempDir,
    project: ade_core::ProjectId,
    run: Arc<RunState>,
    by: String,
    cx: &'a mut VisualTestContext,
}

fn screen(button: [u8; 3]) -> RgbImage {
    RgbImage::from_fn(SIZE.0, SIZE.1, |x, y| match (x, y) {
        (30..270, 400..450) => Rgb(button),
        _ => Rgb([250, 250, 250]),
    })
}

fn look(home: &TempDir, name: &str, picture: &RgbImage) -> Look {
    let file = home.path().join(name);
    picture.save(&file).unwrap();
    Look {
        file,
        size: picture.dimensions(),
        ..Look::default()
    }
}

fn lane(name: &str, platform: &str, looks: Vec<Look>) -> LaneState {
    LaneState {
        name: name.to_owned(),
        platform: platform.to_owned(),
        steps: looks
            .into_iter()
            .map(|look| StepState {
                look: Some(look),
                ..StepState::default()
            })
            .collect(),
        ..LaneState::default()
    }
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let home = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let harbor = project("harbor_app");
    let done: TaskSession = session(&harbor, "Bigger button", AgentStatus::Done);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Session(Arc::new(done.clone())),
        ],
    );
    open_session(&shell, cx, done.id);
    let (old, new) = (screen([20, 20, 20]), screen([30, 90, 220]));
    let place = home.path().to_path_buf();
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.use_home(place, cx));
    let before = |name: &str| look(&home, name, &old);
    let after = |name: &str| look(&home, name, &new);
    let run = RunState {
        id: "20261226-0300-pay-aaaaaa".to_owned(),
        owner: done.id.to_string(),
        scenario: "Pay".to_owned(),
        is: RunIs::Passed,
        steps: vec!["The cart".to_owned(), "The receipt".to_owned()],
        lanes: vec![
            lane(
                "iPhone 17 Pro",
                "ios",
                vec![after("i1.png"), after("i2.png")],
            ),
            lane(
                "Pixel 9 Pro",
                "android",
                vec![after("a1.png"), before("a2.png")],
            ),
        ],
        ..RunState::default()
    };
    let known = [
        (0, 0, Some(before("i1-before.png"))),
        (0, 1, None),
        (1, 0, Some(before("a1-before.png"))),
        (1, 1, Some(before("a2-before.png"))),
    ];
    let pairs = known.map(|(lane, step, before)| {
        let after = run.lanes[lane].steps[step].look.clone().unwrap();
        let read = |look: &Look| image::open(&look.file).unwrap().into_rgb8();
        let stands = match &before {
            None => Stands::First,
            Some(before) => match changed(&read(before), &read(&after), &[]) {
                places if places.is_empty() => Stands::Same,
                places => Stands::Changed(places),
            },
        };
        Pair {
            lane,
            step,
            before,
            after,
            stands,
        }
    });
    let run = Arc::new(run);
    let comparison = Comparison::new(Arc::clone(&run), pairs.to_vec());
    let id = done.id;
    let copy = || done.project_root.display().to_string();
    let by = done.branch.clone().unwrap_or_else(copy);
    cockpit(&shell, cx).update(cx, |cockpit, cx| {
        cockpit.shows_the_looks(id, comparison, cx);
    });
    frame(cx);
    Desk {
        shell,
        session: id,
        home,
        project: harbor.id,
        run,
        by,
        cx,
    }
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

    fn has(&mut self, id: impl Into<gpui_kit::ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn click(&mut self, id: impl Into<gpui_kit::ElementId>) {
        let id = id.into();
        frame(self.cx);
        self.cx.update(|window, cx| window.click(id, cx));
        frame(self.cx);
    }

    fn opens(&mut self) {
        self.click(ids::looks_line(self.session));
        self.waits_for("the curtain", |desk| desk.has(ids::LOOK_CURTAIN));
    }

    fn open_looks(&mut self) -> Vec<(usize, usize)> {
        let (id, shell) = (self.session, self.shell.clone());
        cockpit(&shell, self.cx).read_with(self.cx, |cockpit, _| {
            let session = cockpit.state().session(id).unwrap();
            let comparison = cockpit.looks_of(session).unwrap();
            comparison
                .open()
                .map(|judged| (judged.pair.lane, judged.pair.step))
                .collect()
        })
    }

    fn plays(&mut self, scenario: &str, stands: &[Stands], unseen: usize) {
        let after = self.run.lanes[0].steps[0].look.clone().unwrap();
        let known = stands.len();
        let steps = (0..known + unseen).map(|step| StepState {
            no_look: (step >= known).then(|| "The run did not get there".to_owned()),
            ..StepState::default()
        });
        let run = RunState {
            id: format!("20261226-0400-{scenario}"),
            owner: self.session.to_string(),
            scenario: scenario.to_owned(),
            is: RunIs::Passed,
            steps: (0..known + unseen).map(|at| format!("Step {at}")).collect(),
            lanes: vec![LaneState {
                name: "iPhone 17 Pro".to_owned(),
                platform: "ios".to_owned(),
                steps: steps.collect(),
                ..LaneState::default()
            }],
            ..RunState::default()
        };
        let pairs = stands.iter().enumerate().map(|(step, stands)| Pair {
            lane: 0,
            step,
            before: Some(after.clone()),
            after: after.clone(),
            stands: stands.clone(),
        });
        let comparison = Comparison::new(Arc::new(run), pairs.collect());
        let id = self.session;
        cockpit(&self.shell, self.cx).update(self.cx, |cockpit, cx| {
            cockpit.shows_the_looks(id, comparison, cx);
        });
        frame(self.cx);
    }

    fn line(&mut self) -> String {
        let id = ids::looks_line(self.session);
        self.cx.update(|window, _| {
            let line = window.find(id);
            line.label().map(ToString::to_string).unwrap_or_default()
        })
    }

    fn accepted(&self) -> PathBuf {
        let looks = self.home.path().join("looks");
        looks.join(self.project.to_string())
    }
}

#[gpui_kit::test]
fn the_end_of_a_turn_tells_of_changed_screens_and_a_press_accepts_one(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    assert!(desk.has(ids::looks_line(desk.session)));
    assert!(!desk.has(ids::LOOK_CURTAIN), "closed until it is wanted");
    assert_eq!(desk.open_looks(), [(0, 0), (0, 1), (1, 0)]);
    desk.opens();
    desk.click(ids::LOOK_RIGHT);
    desk.waits_for("the look to be kept", |desk| desk.open_looks().len() == 2);
    assert_eq!(desk.open_looks(), [(0, 1), (1, 0)]);
    let stands = |desk: &Desk<'_>| -> Vec<Stands> {
        let pairs = pairs(&desk.run, &desk.accepted(), &desk.by).into_iter();
        pairs.map(|pair| pair.stands).collect()
    };
    let now = stands(&desk);
    assert_eq!(now[0], Stands::Same, "the next run is compared with it");
    assert_eq!(now[1..], [Stands::First, Stands::First, Stands::First]);

    desk.click(ids::LOOK_ALL);
    desk.waits_for("all to be kept", |desk| desk.open_looks().is_empty());
    desk.waits_for("the view to fold", |desk| !desk.has(ids::LOOK_CURTAIN));
    assert!(desk.has(ids::looks_line(desk.session)));
}

#[gpui_kit::test]
fn in_a_low_window_the_screens_stay_on_the_island_and_scroll(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.opens();
    desk.cx.simulate_resize(size(px(880.), px(480.)));
    for _ in 0..3 {
        frame(desk.cx);
    }
    let (island, foot, accepts) = desk.cx.update(|window, _| {
        let island = window.find(ids::ISLAND_CHAT).bounds();
        let foot = window.find(ids::CHAT_FOOT).bounds();
        (island, foot, window.find(ids::LOOK_RIGHT).bounds())
    });
    assert!(foot.bottom() <= island.bottom(), "{foot:?} in {island:?}");
    assert!(accepts.bottom() > foot.bottom(), "the rest is scrolled to");
}

#[gpui_kit::test]
fn mending_puts_both_pictures_into_the_message_and_sends_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.opens();
    desk.click(ids::LOOK_FIX);
    let (shell, id) = (desk.shell.clone(), desk.session);
    let attached = move |desk: &mut Desk<'_>| {
        let shell = shell.clone();
        desk.cx
            .update(|_, cx| shell.read(cx).session().read(cx).attached(id))
    };
    desk.waits_for("the pictures", |desk| attached(desk).len() == 1);
    let file = attached(&mut desk).remove(0);
    let both = image::open(&file).unwrap();
    assert!(both.width() > SIZE.0 * 2, "before and after");
    let words = ade_core::pointed::words_of(file.to_str().unwrap()).unwrap();
    let told = std::fs::read_to_string(words).unwrap();
    assert!(told.contains("30, 400, 240 x 50"), "{told}");
    let shell = desk.shell.clone();
    let message = desk
        .cx
        .update(|_, cx| shell.read(cx).session().read(cx).message(cx));
    assert_eq!(enclosed::opened(&message).words, "");
    assert_eq!(desk.open_looks().len(), 3, "nothing was decided");
}

#[gpui_kit::test]
fn the_curtain_goes_with_the_pointer_and_with_the_keys(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.opens();
    let bounds = desk
        .cx
        .update(|window, _| window.find(ids::LOOK_CURTAIN).bounds());
    let shell = desk.shell.clone();
    let share = move |desk: &mut Desk<'_>| {
        let shell = shell.clone();
        desk.cx
            .update(|_, cx| shell.read(cx).session().read(cx).curtain_at(cx))
    };
    desk.waits_for("the pictures", |desk| share(desk).is_some());
    let middle = share(&mut desk).unwrap();
    assert!((middle - 0.5).abs() < 0.02, "over the button: {middle}");
    let none = Modifiers::none();
    let from = bounds.center();
    desk.cx.simulate_mouse_down(from, MouseButton::Left, none);
    let to = from - point(px(40.), px(0.));
    desk.cx.simulate_mouse_move(to, MouseButton::Left, none);
    desk.cx.simulate_mouse_up(to, MouseButton::Left, none);
    let left = share(&mut desk).unwrap();
    assert!(left < 0.4, "{left}");
    desk.cx.simulate_keystrokes("right right");
    let right = share(&mut desk).unwrap();
    assert!((right - left - 0.1).abs() < 0.01, "{right}");
    desk.cx.simulate_keystrokes("space");
    assert!((share(&mut desk).unwrap() - 1.0).abs() < f32::EPSILON);
    assert_eq!(BUTTON.width(), 240);
}

#[gpui_kit::test]
fn a_second_scenario_of_the_turn_does_not_say_that_all_is_as_before(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    assert!(desk.line().starts_with("2 screens look different"));
    desk.plays("Sign in", &[Stands::Same, Stands::Same], 0);
    let line = desk.line();
    assert!(line.starts_with("2 screens look different"), "{line}");
    assert_eq!(desk.open_looks().len(), 3);
    desk.plays("Pay", &[Stands::Same, Stands::Same], 0);
    assert_eq!(
        desk.open_looks(),
        [(1, 0)],
        "the phone that was not played again"
    );
}

#[gpui_kit::test]
fn screens_without_a_picture_are_told_and_nothing_is_green(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.plays("Sign in", &[Stands::Same], 3);
    let line = desk.line();
    assert!(line.contains("3 without a picture"), "{line}");
    assert!(line.contains("The run did not get there"), "{line}");
    desk.opens();
    desk.click(ids::LOOK_ALL);
    desk.waits_for("all to be kept", |desk| desk.open_looks().is_empty());
    let line = desk.line();
    assert!(line.starts_with("Compared 5 of 8 screens"), "{line}");
}

#[gpui_kit::test]
fn a_second_enter_does_not_accept_a_screen_nobody_has_seen(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.opens();
    let curtain = |window: &mut gpui_kit::Window| window.find(ids::LOOK_CURTAIN).bounds();
    let place = desk.cx.update(|window, _| curtain(window)).center();
    desk.cx.simulate_click(place, Modifiers::none());
    let enter = Keystroke::parse("enter").unwrap();
    let again = enter.clone();
    desk.cx
        .update(|window, cx| window.dispatch_keystroke(enter, cx));
    while desk.open_looks().len() == 3 {
        assert!(desk.cx.executor().tick(), "the first one was never kept");
    }
    desk.cx
        .update(|window, cx| window.dispatch_keystroke(again, cx));
    desk.waits_for("the next pictures", |desk| {
        let shell = desk.shell.clone();
        let share = desk
            .cx
            .update(|_, cx| shell.read(cx).session().read(cx).curtain_at(cx));
        share.is_some()
    });
    assert_eq!(desk.open_looks().len(), 2);
    desk.cx.simulate_keystrokes("enter");
    desk.waits_for("the next one to be kept", |desk| {
        desk.open_looks().len() == 1
    });
}
