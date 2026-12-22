use std::thread::sleep;
use std::time::{Duration, Instant};

use ade_devices::live::{Act, Pace, Phase, Place, Roll, Touch, Wheel};
use ade_devices::{Device, Target};

use super::simulated::{Bench, SAFARI, SETTINGS, SETTLE};

const SECOND: Duration = Duration::from_secs(1);
const FRAME: Duration = Duration::from_millis(16);
const COMES_WITHIN: Duration = Duration::from_secs(6);

impl Bench {
    pub fn place(&mut self, line_with: &str) -> Place {
        self.place_of_one(&[line_with])
    }

    pub fn place_of_one(&mut self, lines_with: &[&str]) -> Place {
        let begun = Instant::now();
        let line = loop {
            let outline = self.outline();
            let mut lines = outline.lines();
            let found = lines.find(|line| lines_with.iter().any(|words| line.contains(words)));
            if let Some(line) = found {
                break line.to_owned();
            }
            let left = begun.elapsed() < COMES_WITHIN;
            assert!(left, "no {lines_with:?} in\n{outline}");
            sleep(Duration::from_millis(100));
        };
        let reference = line[line.rfind('[').unwrap() + 1..line.len() - 1].to_owned();
        let area = self.device.place_of(&Target::Element(reference)).unwrap();
        area.center()
    }

    pub fn gestures(&mut self) {
        self.takes_a_touch_back();
        self.pinches();
        self.goes_slower_and_rests();
    }

    pub fn scrolls_by_a_lone_notch(&mut self) {
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
        self.eye.quiet();
        let long = self.place("button \"Accessibility\"");
        self.tap(long);
        for by in [-0.12, -0.06, 0.06] {
            let row = "button \"Motion\"";
            let before = self.place(row);
            self.act(Act::Wheel(Wheel {
                at: Place::MIDDLE,
                by: (0.0, by),
                roll: Roll::Notch,
            }));
            sleep(SETTLE);
            let moved = self.place(row).y - before.y;
            println!("=== a lone notch of {by} moved the list by {moved:.3}");
            assert!((moved - by).abs() < 0.01, "{moved}");
        }
        let back = self.place("button \"Settings\"");
        self.tap(back);
    }

    fn takes_a_touch_back(&mut self) {
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
        let (name, row) = self.a_row_in_the_middle();
        self.touch(Phase::Down, row);
        sleep(Duration::from_millis(60));
        self.touch(Phase::Cancel, row);
        sleep(SETTLE);
        let outline = self.outline();
        assert!(
            !outline.contains(&format!("heading \"{name}\"")),
            "{outline}"
        );
        println!("--- a cancelled touch pressed nothing");
    }

    fn pinches(&mut self) {
        self.device.open(SAFARI).unwrap();
        sleep(SETTLE);
        let fingers = |reach: f32| {
            let first = Place::new(0.5 - reach, 0.45 - reach / 2.0);
            (first, Place::new(0.5 + reach, 0.45 + reach / 2.0))
        };
        for step in 0..=30_u8 {
            let phase = if step == 0 { Phase::Down } else { Phase::Move };
            let (first, second) = fingers(0.3 - 0.27 * f32::from(step) / 30.0);
            self.act(Act::Touch(Touch::two(phase, first, second)));
            sleep(FRAME);
        }
        let (first, second) = fingers(0.03);
        self.act(Act::Touch(Touch::two(Phase::Up, first, second)));
        sleep(SETTLE);
        let done = self.place("button \"Done\"");
        println!("--- two fingers closed the page into the overview");
        self.tap(done);
    }

    fn goes_slower_and_rests(&mut self) {
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
        for (pace, most) in [(Pace::Low, 8), (Pace::Paused, 1)] {
            self.live.pace(pace);
            sleep(Duration::from_millis(300));
            self.eye.forget();
            self.drag_for(SECOND);
            let shown = self.eye.shown();
            println!("=== {pace:?}: {shown} pictures in a second of dragging");
            assert!(shown <= most, "{shown}");
            assert!(shown > 0 || pace == Pace::Paused);
        }
        self.eye.forget();
        self.live.pace(Pace::Full);
        self.eye
            .wait("a picture after the rest", 5, |eye| eye.shown() > 0);
    }

    fn drag_for(&self, time: Duration) {
        let steps = (time.as_millis() / FRAME.as_millis()) as u16;
        let at = |step: u16| Place::new(0.5, 0.7 - 0.2 * f32::from(step) / f32::from(steps));
        self.touch(Phase::Down, at(0));
        for step in 1..=steps {
            self.touch(Phase::Move, at(step));
            sleep(FRAME);
        }
        self.touch(Phase::Cancel, at(steps));
    }
}
