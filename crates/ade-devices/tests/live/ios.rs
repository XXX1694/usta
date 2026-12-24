use std::env;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use ade_devices::ios::{Boots, IosDevice, Simctl, Simulator};
use ade_devices::{Device, FrameFormat, Key, Target, find_program};

const PNG: [u8; 4] = [0x89, b'P', b'N', b'G'];
const PATIENCE: Duration = Duration::from_secs(300);
const SETTLE: Duration = Duration::from_secs(2);
const SETTINGS: &str = "com.apple.Preferences";
const SAFARI: &str = "com.apple.mobilesafari";
const WANTED: &str = "USTA_SIMULATOR";

fn reference(outline: &str, line_with: &str) -> String {
    let line = outline
        .lines()
        .find(|line| line.contains(line_with))
        .unwrap_or_else(|| panic!("no {line_with} in\n{outline}"));
    let from = line.rfind('[').unwrap() + 1;
    line[from..line.len() - 1].to_owned()
}

fn screen(device: &mut IosDevice, what: &str) -> String {
    sleep(SETTLE);
    let outline = device.tree().unwrap().outline();
    println!("--- {what}\n{outline}");
    outline
}

fn tap(device: &mut IosDevice, outline: &str, line_with: &str) {
    let reference = reference(outline, line_with);
    device.tap(&Target::Element(reference)).unwrap();
}

fn sides(png: &[u8]) -> (u32, u32) {
    let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (side(16), side(20))
}

fn turn(direction: &str, udid: &str) {
    let axe = find_program("axe", &[]).unwrap();
    let turned = Command::new(axe)
        .args(["rotate", direction, "--udid", udid])
        .status()
        .unwrap();
    assert!(turned.success(), "the simulator did not turn {direction}");
}

fn read_and_type(device: &mut IosDevice) {
    device.open(SETTINGS).unwrap();
    let settings = screen(device, "settings");
    assert!(settings.contains("- button \"General\""), "{settings}");

    tap(device, &settings, "textbox");
    sleep(SETTLE);
    device
        .type_text("Привет, мир — it's 100% & \"ok\"", None)
        .unwrap();
    let typed = screen(device, "typed");
    assert!(typed.contains("Привет, мир — it's 100%"), "{typed}");
    device.key(Key::Backspace).unwrap();
    let shorter = screen(device, "one letter less");
    assert!(shorter.contains("100% & \\\"ok\" ["), "{shorter}");
    tap(device, &shorter, "button \"close\"");
    sleep(SETTLE);
    let empty = screen(device, "settings once more");
    tap(device, &empty, "textbox");
    sleep(SETTLE);
    device.type_text("-5 and two ", None).unwrap();
    device.type_text("spaces", None).unwrap();
    let kept = screen(device, "a space at the end");
    assert!(kept.contains("-5 and two spaces"), "{kept}");
    tap(device, &kept, "button \"close\"");
}

fn read_switches_and_scroll(device: &mut IosDevice) {
    let settings = screen(device, "settings again");
    tap(device, &settings, "button \"Accessibility\"");
    let accessibility = screen(device, "accessibility");
    tap(device, &accessibility, "button \"Motion");
    let motion = screen(device, "motion");
    assert!(
        motion.contains("switch \"Reduce Motion\" value="),
        "{motion}"
    );
    device.tap(&Target::Point { x: 38, y: 84 }).unwrap();
    let back = screen(device, "back by a point");
    assert!(back.contains("button \"Motion"), "{back}");

    device.swipe((201, 700), (201, 300)).unwrap();
    let scrolled = screen(device, "scrolled");
    assert_ne!(scrolled, back);
}

fn turn_and_look(device: &mut IosDevice, udid: &str) {
    let shot = device.screenshot().unwrap();
    assert_eq!(shot.format, FrameFormat::Png);
    assert!(shot.bytes.starts_with(&PNG) && shot.bytes.len() > 10_000);
    let (width, height) = sides(&shot.bytes);
    assert!(width < height);

    device.open(SAFARI).unwrap();
    sleep(SETTLE);
    let (across, down) = device.touch_size().unwrap();
    assert!(across < down);
    turn("left", udid);
    let landscape = catch_unwind(AssertUnwindSafe(|| {
        assert_eq!(device.touch_size().unwrap(), (down, across));
        let turned = device.screenshot().unwrap();
        assert_eq!(sides(&turned.bytes), (height, width));
    }));
    turn("right", udid);
    landscape.unwrap();
    assert_eq!(device.touch_size().unwrap(), (across, down));
}

fn drive(simctl: &Simctl, udid: &str) {
    let mut device = simctl.attach(udid).unwrap();
    read_and_type(&mut device);
    read_switches_and_scroll(&mut device);
    turn_and_look(&mut device, udid);

    let unknown = device.open("com.example.usta.not.installed").unwrap_err();
    println!("--- unknown app: {unknown}");
    assert!(unknown.to_string().contains("is installed"), "{unknown}");
    device.key(Key::Home).unwrap();
    let home = screen(&mut device, "home");
    assert!(home.contains("button \"Safari\""), "{home}");
}

fn chosen(simctl: &Simctl) -> Simulator {
    let known = simctl.simulators().unwrap();
    let wanted = env::var(WANTED).ok();
    known
        .into_iter()
        .find(|simulator| match &wanted {
            Some(udid) => simulator.udid.eq_ignore_ascii_case(udid),
            None => simulator.name.contains("iPhone"),
        })
        .expect("an iPhone simulator")
}

#[test]
#[ignore = "boots a real iPhone simulator for a minute: USTA_SIMULATOR=<udid> cargo test -p ade-devices --test live ios:: -- --ignored --nocapture"]
fn a_real_simulator_is_booted_driven_and_shut_down() {
    let _alone = crate::alone();
    let simctl = Simctl::locate().unwrap();
    assert!(simctl.has_axe());
    let simulator = chosen(&simctl);
    assert!(!simulator.booted, "{} already runs", simulator.name);

    simctl.boot(&simulator.udid, PATIENCE).unwrap();
    println!("--- booted {}", simulator.name);
    simctl.boot(&simulator.udid, PATIENCE).unwrap();

    let driven = catch_unwind(AssertUnwindSafe(|| drive(&simctl, &simulator.udid)));
    simctl.shut_down(&simulator.udid).unwrap();
    simctl.shut_down(&simulator.udid).unwrap();
    assert!(!chosen(&simctl).booted);
    let off = simctl
        .attach(&simulator.udid)
        .unwrap()
        .screenshot()
        .unwrap_err();
    println!("--- off: {off}");
    assert!(off.to_string().contains("is not booted"), "{off}");
    if let Err(panic) = driven {
        resume_unwind(panic);
    }
}

#[test]
#[ignore = "boots a real iPhone simulator for half a minute: USTA_SIMULATOR=<udid> cargo test -p ade-devices --test live left_on -- --ignored --nocapture"]
fn a_real_simulator_left_on_goes_off_at_the_next_start() {
    let _alone = crate::alone();
    let folder = tempfile::tempdir().unwrap();
    let notes = folder.path().join("simulators.json");
    let usta = || {
        Simctl::locate()
            .unwrap()
            .noting(Boots::noted_in(notes.clone()))
    };
    let simulator = chosen(&usta());
    assert!(!simulator.booted, "{} already runs", simulator.name);
    usta().boot(&simulator.udid, PATIENCE).unwrap();
    println!("--- noted {}", std::fs::read_to_string(&notes).unwrap());

    usta().end_what_was_left_on();
    let is_off = !chosen(&usta()).booted;
    usta().shut_down(&simulator.udid).unwrap();

    assert!(is_off, "it was left on");
    let left = std::fs::read_to_string(&notes).unwrap();
    assert!(!left.contains(&simulator.udid), "{left}");
}
