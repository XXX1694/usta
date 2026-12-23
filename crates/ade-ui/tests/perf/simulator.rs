use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::ios::{SCREEN_FLAG, Simctl};
use ade_devices::live::Phase;
use ade_devices::{Device, DeviceError, Program};
use ade_mcp::{Listed, Machine};
use gpui_kit::TestAppContext;

use super::Frames;
use super::live::{Desk, desk_on};

const WANTED: &str = "USTA_SIMULATOR";
const SETTINGS: &str = "com.apple.Preferences";
const PATIENCE: Duration = Duration::from_secs(300);
const STILL: Duration = Duration::from_millis(250);
const STEP: f32 = 0.017;
const LOWEST: f32 = 0.7;
const HIGHEST: f32 = 0.42;

struct Simulated {
    simctl: Simctl,
    udid: String,
}

impl Machine for Simulated {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        let mut device = self.simctl.attach(&self.udid)?;
        device.open(SETTINGS)?;
        Ok(Box::new(device))
    }
}

impl Desk<'_> {
    fn number(&mut self) -> Option<u64> {
        self.cx.run_until_parked();
        self.screens[0].read_with(self.cx, |screen, _| screen.number())
    }

    fn quiet(&mut self) {
        let (mut known, mut since) = (self.number(), Instant::now());
        while since.elapsed() < STILL {
            std::thread::sleep(Duration::from_millis(5));
            let now = self.number();
            if now != known {
                (known, since) = (now, Instant::now());
            }
        }
    }
}

pub fn answers(desk: &mut Desk<'_>, name: &'static str) {
    let mut delay = Frames::new(name);
    let (mut y, mut way) = (LOWEST, -1.);
    desk.touch(Phase::Down, y);
    for _ in 0..4 {
        std::thread::sleep(Duration::from_millis(20));
        y -= 0.012;
        desk.touch(Phase::Move, y);
    }
    for at in 0..60_u64 {
        desk.quiet();
        std::thread::sleep(Duration::from_millis((at * 7) % 17));
        if !(HIGHEST..LOWEST - 0.05).contains(&y) {
            way = if y < HIGHEST { 1. } else { -1. };
        }
        y += way * STEP;
        let before = desk.number();
        let sent = Instant::now();
        desk.touch(Phase::Move, y);
        while desk.number() == before && sent.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_micros(200));
        }
        delay.took.push(sent.elapsed());
    }
    desk.touch(Phase::Cancel, y);
    let p95 = delay.report();
    assert!(p95 < Duration::from_millis(150), "took {p95:?}");
}

pub fn flows(desk: &mut Desk<'_>) {
    desk.quiet();
    let begun = Instant::now();
    let (mut painted, mut last, mut moves) = (0, desk.number(), 0);
    desk.touch(Phase::Down, LOWEST);
    while begun.elapsed() < Duration::from_secs(4) {
        if begun.elapsed() >= Duration::from_millis(16) * moves {
            let wave = 1. - (begun.elapsed().as_secs_f32() * std::f32::consts::PI).cos();
            desk.touch(Phase::Move, LOWEST - 0.17 * wave / 2.);
            moves += 1;
        }
        let now = desk.number();
        painted += u32::from(now != last);
        last = now;
        std::thread::sleep(Duration::from_micros(500));
    }
    desk.touch(Phase::Cancel, LOWEST);
    let rate = f64::from(painted) / begun.elapsed().as_secs_f64();
    println!("painted pictures a second of a scrolled screen: {rate:.1}");
    assert!(rate >= 30., "{rate}");
}

#[gpui_kit::test]
#[ignore = "boots a real iPhone simulator: USTA_SIMULATOR=<udid> cargo test -p ade-ui --test perf simulator -- --ignored --nocapture"]
fn a_moved_finger_is_seen_in_the_panel_on_a_real_simulator(cx: &mut TestAppContext) {
    let udid = std::env::var(WANTED).expect("USTA_SIMULATOR names the simulator");
    let usta = Program::at(env!("CARGO_BIN_EXE_ade-ui")).with(&[SCREEN_FLAG]);
    let simctl = Simctl::locate().unwrap().screened_by(usta);
    simctl.boot(&udid, PATIENCE).unwrap();
    let machine = Simulated {
        simctl: simctl.clone(),
        udid: udid.clone(),
    };
    let measured = catch_unwind(AssertUnwindSafe(|| {
        let mut desk = desk_on(cx, 1, Arc::new(machine));
        let screen = desk.screens[0].clone();
        let source = screen.read_with(desk.cx, |screen, _| {
            screen.live().status().borrow().source.clone()
        });
        assert_eq!(source.not_the_best, None);
        std::thread::sleep(Duration::from_secs(2));
        answers(&mut desk, "hand_to_painted_picture_ios_simulator");
        flows(&mut desk);
        screen.read_with(desk.cx, |screen, _| screen.live().close());
    }));
    simctl.shut_down(&udid).unwrap();
    if let Err(panic) = measured {
        resume_unwind(panic);
    }
}
