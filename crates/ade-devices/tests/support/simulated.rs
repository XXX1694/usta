use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use ade_devices::ios::{IosDevice, SCREEN_FLAG, Simctl};
use ade_devices::live::{Act, Button, Front, Live, Pace, Phase, Place, Side, State, Touch, Turn};
use ade_devices::{Device, Target};

use super::eye::{Eye, told};

const PATIENCE: Duration = Duration::from_secs(300);
const COMES_WITHIN: Duration = Duration::from_secs(6);
pub const SETTLE: Duration = Duration::from_millis(1500);
pub const SETTINGS: &str = "com.apple.Preferences";
pub const SAFARI: &str = "com.apple.mobilesafari";
const FROM: f32 = 0.7;
const OLD_CLIP: &str = "an old clip";
const ROWS: [&str; 4] = ["Accessibility", "Camera", "StandBy", "Screen Time"];
const TYPED: &str = "Привет — мир";

pub struct Bench {
    pub udid: String,
    pub device: IosDevice,
    pub live: Live,
    pub eye: Eye,
}

pub fn hold(udid: &str) {
    let device = Simctl::locate().unwrap().attach(udid).unwrap();
    let live = device.live().unwrap();
    live.pace(Pace::Full);
    sleep(PATIENCE);
}

pub fn run() {
    let simctl = Simctl::locate().unwrap();
    let udid = std::env::var("USTA_SIMULATOR").expect("USTA_SIMULATOR names the simulator");
    let is_on = || {
        let known = simctl.simulators().unwrap();
        known.iter().any(|one| one.udid == udid && one.booted)
    };
    assert!(!is_on(), "{udid} already runs");
    simctl.boot(&udid, PATIENCE).unwrap();
    let driven = catch_unwind(AssertUnwindSafe(|| drive(&simctl, &udid)));
    simctl.shut_down(&udid).unwrap();
    assert!(!is_on());
    if let Err(panic) = driven {
        resume_unwind(panic);
    }
    sleep(Duration::from_secs(1));
    assert_eq!(helpers(&udid), [0; 0], "a helper outlived its screen");
}

fn drive(simctl: &Simctl, udid: &str) {
    let device = simctl.attach(udid).unwrap();
    let live = device.live().unwrap();
    let shape = live.shape().expect("the shape").clone();
    println!("--- {} {shape:?}", live.model());
    assert_eq!(live.model(), "iPhone 17 Pro");
    assert_eq!((shape.screen, shape.corner), ((402.0, 874.0), 62.0));
    assert_eq!(shape.front, Front::Island);
    assert_eq!(helpers(udid), [0; 0], "somebody looks already");
    live.pace(Pace::Full);
    let eye = Eye::on(&live);
    let mut bench = Bench {
        udid: udid.to_owned(),
        device,
        live,
        eye,
    };
    bench.is_live("first picture");
    let source = bench.live.status().borrow().source.clone();
    assert_eq!(source.not_the_best, None);
    bench.eye.save("home");
    bench.scrolls_by_a_lone_notch();
    bench.moves();
    bench.answers();
    bench.types();
    bench.turns();
    bench.presses();
    bench.gestures();
    bench.survives_a_killed_helper();
    bench.falls_back_and_returns();
    bench.survives_a_shutdown(simctl);
    bench.leaves_nothing_behind();
}

impl Bench {
    fn is_live(&self, what: &str) -> Duration {
        self.eye.wait(what, 60, |eye| {
            eye.state() == State::Live && eye.shown() > 0
        })
    }

    pub fn touch(&self, phase: Phase, at: Place) {
        self.act(Act::Touch(Touch::one(phase, at)));
    }

    pub fn act(&self, act: Act) {
        self.live.hand().send(act);
    }

    pub fn tap(&self, at: Place) {
        self.touch(Phase::Down, at);
        sleep(Duration::from_millis(60));
        self.touch(Phase::Up, at);
        sleep(SETTLE);
    }

    pub fn outline(&mut self) -> String {
        self.device.tree().unwrap().outline()
    }

    pub fn place(&mut self, line_with: &str) -> Place {
        self.place_of_one(&[line_with])
    }

    fn place_of_one(&mut self, lines_with: &[&str]) -> Place {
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

    fn sees(&mut self, words: &str) {
        let outline = self.outline();
        assert!(outline.contains(words), "no {words} in\n{outline}");
    }

    fn moves(&mut self) {
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
        self.eye.quiet();
        self.eye.forget();
        sleep(Duration::from_secs(2));
        println!("=== still: {} pictures in 2 s", self.eye.shown());
        self.eye.forget();
        let begun = Instant::now();
        self.touch(Phase::Down, Place::new(0.5, FROM));
        while begun.elapsed() < Duration::from_secs(5) {
            let wave = (begun.elapsed().as_secs_f32() * std::f32::consts::PI).cos();
            let at = Place::new(0.5, FROM - 0.17 * (1.0 - wave) / 2.0);
            self.touch(Phase::Move, at);
            sleep(Duration::from_millis(16));
        }
        self.touch(Phase::Up, Place::new(0.5, FROM));
        let seconds = begun.elapsed().as_secs_f64();
        let fresh = self.eye.fresh();
        let rate = fresh.len() as f64 / seconds;
        println!(
            "=== moving: {rate:.1} new pictures a second of {:.1} shown",
            self.eye.shown() as f64 / seconds
        );
        let gaps = fresh
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).as_secs_f64() * 1000.0);
        told("between new pictures, ms", gaps.collect());
        assert!(rate >= 30.0, "{rate}");
    }

    fn answers(&mut self) {
        let mut y = FROM;
        self.touch(Phase::Down, Place::new(0.5, y));
        for _ in 0..4 {
            sleep(Duration::from_millis(20));
            y -= 0.012;
            self.touch(Phase::Move, Place::new(0.5, y));
        }
        let mut late = Vec::new();
        let mut way = 1.0;
        for step in 0..40_u64 {
            self.eye.quiet();
            sleep(Duration::from_millis((step * 7) % 17));
            if y < FROM - 0.28 {
                way = -1.0;
            } else if y > FROM - 0.07 {
                way = 1.0;
            }
            y -= way * 0.017;
            self.eye.forget();
            let sent = Instant::now();
            self.touch(Phase::Move, Place::new(0.5, y));
            while self.eye.fresh().is_empty() && sent.elapsed() < Duration::from_millis(600) {
                sleep(Duration::from_micros(200));
            }
            if let Some(seen) = self.eye.fresh().first() {
                late.push((*seen - sent).as_secs_f64() * 1000.0);
            }
        }
        self.touch(Phase::Up, Place::new(0.5, y));
        assert!(
            late.len() >= 36,
            "only {} touches were answered",
            late.len()
        );
        let (_, p95) = told("touch to changed pixels, ms", late);
        assert!(p95 < 150.0, "{p95}");
    }

    fn types(&mut self) {
        sleep(SETTLE);
        let before = self.clip(None);
        self.clip(Some(OLD_CLIP));
        let field = self.place("textbox");
        self.tap(field);
        self.act(Act::Text("ok ".to_owned()));
        self.act(Act::Text(TYPED.to_owned()));
        sleep(Duration::from_secs(1));
        self.sees(TYPED);
        sleep(Duration::from_secs(2));
        assert_eq!(self.clip(None), OLD_CLIP);
        self.clip(Some(&before));
        println!("--- typed, pasted, and the old clipboard is back");
        let close = self.place("button \"close\"");
        self.tap(close);
    }

    fn clip(&self, text: Option<&str>) -> String {
        let verb = if text.is_some() { "pbcopy" } else { "pbpaste" };
        let mut child = Command::new("xcrun")
            .args(["simctl", verb, &self.udid])
            .env("LC_ALL", "en_US.UTF-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut pipe = child.stdin.take().unwrap();
        std::io::Write::write_all(&mut pipe, text.unwrap_or_default().as_bytes()).unwrap();
        drop(pipe);
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    }

    fn turns(&mut self) {
        self.device.open(SAFARI).unwrap();
        sleep(SETTLE);
        for (side, turn) in [
            (Side::Left, Turn::Quarter),
            (Side::Left, Turn::ThreeQuarters),
        ] {
            self.act(Act::Turn(side));
            self.eye
                .wait("a turn", 10, |eye| eye.picture().turn == turn);
            sleep(SETTLE);
            let bookmarks = self.place_of_one(&["button \"Bookmarks\"", "image \"bookmark\""]);
            self.tap(bookmarks);
            self.sees("Reading List");
            self.eye.save(&format!("{turn:?}"));
            let cancel = self.place("button \"Cancel\"");
            self.tap(cancel);
        }
        self.act(Act::Turn(Side::Left));
        self.eye
            .wait("upright", 10, |eye| eye.picture().turn == Turn::Upright);
    }

    fn presses(&mut self) {
        self.act(Act::Button(Button::Home));
        sleep(SETTLE);
        self.sees("button \"Safari\"");
        self.act(Act::Button(Button::Lock));
        sleep(SETTLE);
        self.sees("Swipe up to unlock");
        self.act(Act::Button(Button::Home));
        sleep(SETTLE);
        self.act(Act::Button(Button::Home));
        sleep(SETTLE);
        self.sees("button \"Safari\"");
    }

    fn kill_the_helper(&self, what: &str) {
        let known = helpers(&self.udid);
        assert_eq!(known.len(), 1, "{known:?}");
        kill(known[0]);
        let status = self.live.status();
        self.eye.wait(what, 30, |eye| {
            let now = helpers(&self.udid);
            let another = now.len() == 1 && now != known;
            let instead = status.borrow().source.not_the_best.is_some();
            if !(another || instead) {
                eye.forget();
            }
            (another || instead) && eye.state() == State::Live && eye.shown() > 0
        });
    }

    fn survives_a_killed_helper(&mut self) {
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
        self.touch(Phase::Down, Place::new(0.5, FROM));
        sleep(Duration::from_millis(50));
        self.kill_the_helper("a picture after the helper was killed");
        sleep(SETTLE);
        let (name, row) = self.a_row_in_the_middle();
        self.tap(row);
        self.sees(&format!("heading \"{name}\""));
    }

    pub fn a_row_in_the_middle(&mut self) -> (&'static str, Place) {
        let outline = self.outline();
        let line = |name: &str| format!("button \"{name}\"");
        ROWS.into_iter()
            .filter(|name| outline.contains(&line(name)))
            .map(|name| (name, self.place(&line(name))))
            .find(|(_, place)| (0.25..0.8).contains(&place.y))
            .expect("a row in the middle")
    }

    fn falls_back_and_returns(&mut self) {
        for _ in 0..3 {
            self.kill_the_helper("a picture after another kill");
        }
        let status = self.live.status();
        let source = status.borrow().source.clone();
        println!("--- now {source:?}");
        assert!(source.not_the_best.is_some());
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
        self.eye.save("fallback");
        let back = self.place("button \"Settings\"");
        self.eye.forget();
        self.tap(back);
        println!("=== fallback: {} pictures after a tap", self.eye.shown());
        self.sees("heading \"Settings\"");
        self.live.restart();
        self.eye.wait("the best way again", 20, |eye| {
            status.borrow().source.not_the_best.is_none() && eye.state() == State::Live
        });
    }

    fn survives_a_shutdown(&mut self, simctl: &Simctl) {
        sleep(SETTLE);
        simctl.shut_down(&self.udid).unwrap();
        self.eye.wait("the loss", 5, |eye| {
            matches!(eye.state(), State::Lost { retrying: true, .. })
        });
        println!("--- {:?}", self.eye.state());
        sleep(SETTLE);
        self.eye.forget();
        simctl.boot(&self.udid, PATIENCE).unwrap();
        self.is_live("a picture after the new boot");
        assert_eq!(helpers(&self.udid).len(), 1);
    }

    fn leaves_nothing_behind(self) {
        self.live.close();
        let begun = Instant::now();
        while !helpers(&self.udid).is_empty() {
            assert!(
                begun.elapsed() < Duration::from_secs(3),
                "the helper stayed"
            );
            sleep(Duration::from_millis(10));
        }
        println!("--- the helper left after {:?}", begun.elapsed());
        let mut usta = Command::new(std::env::current_exe().unwrap())
            .args(["--hold", &self.udid])
            .spawn()
            .unwrap();
        while helpers(&self.udid).is_empty() {
            assert!(
                begun.elapsed() < Duration::from_secs(20),
                "no second helper"
            );
            sleep(Duration::from_millis(20));
        }
        sleep(Duration::from_secs(1));
        kill(usta.id());
        usta.wait().unwrap();
        let begun = Instant::now();
        while !helpers(&self.udid).is_empty() {
            assert!(begun.elapsed() < Duration::from_secs(3), "it outlived Usta");
            sleep(Duration::from_millis(10));
        }
        println!("--- after SIGKILL of Usta: {:?}", begun.elapsed());
    }
}

fn helpers(udid: &str) -> Vec<u32> {
    let wanted = format!("{SCREEN_FLAG} {udid}");
    let said = Command::new("pgrep")
        .args(["-f", "--", &wanted])
        .output()
        .unwrap();
    String::from_utf8_lossy(&said.stdout)
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect()
}

fn kill(process: u32) {
    let done = Command::new("kill")
        .args(["-9", &process.to_string()])
        .status();
    assert!(done.unwrap().success());
}
