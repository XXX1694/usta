use std::sync::Arc;

use ade_devices::Device;
use ade_devices::android::Sdk;
use ade_devices::live::{Act, Live, Phase, Picture, Pixels, Place, State, Touch};

use super::emulator::{Emulator, Shown};
use super::{Fake, Script, Stage, says};

pub const DISCOVERY: &str = "-s emulator-5554 emu avd discoverypath";
pub const STARTED: &str = "-s emulator-5554 shell getprop sys.boot_completed";
pub const DUMP: &str = "-s emulator-5554 exec-out uiautomator dump /dev/tty";

pub struct Rig {
    pub live: Live,
    pub device: Box<dyn Device>,
    pub adb: Fake,
    pub stage: Stage,
}

pub const PASTE: &str = "-s emulator-5554 shell input keyevent 279";
pub const TAP: &str = "-s emulator-5554 shell input tap 540 706";

pub fn attached(emulator: &Emulator) -> Rig {
    let page = include_str!("../../fixtures/login_dump.xml");
    attached_showing(emulator, page)
}

pub fn attached_showing(emulator: &Emulator, page: &str) -> Rig {
    let stage = Stage::open();
    attached_through(emulator, page, stage.fake("adb"), stage)
}

pub fn attached_through(emulator: &Emulator, page: &str, adb: Script, stage: Stage) -> Rig {
    let path = format!("{}\r\nOK\r\n", emulator.discovery.display());
    let adb = adb
        .on(STARTED, says("1\n"))
        .on(DISCOVERY, says(&path))
        .on(DUMP, says(page))
        .on(PASTE, says(""))
        .on(TAP, says(""))
        .build();
    let device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    Rig {
        live: device.live().unwrap(),
        device: Box::new(device),
        adb,
        stage,
    }
}

pub fn state(live: &Live) -> State {
    live.status().borrow().state.clone()
}

pub fn newest(live: &Live) -> Option<Arc<Picture>> {
    live.pictures().borrow().clone()
}

pub fn shade(live: &Live) -> Option<u8> {
    let picture = newest(live)?;
    let Pixels::Rgba { memory, .. } = &picture.pixels else {
        return None;
    };
    memory.bytes().first().copied()
}

pub fn finger(phase: Phase, x: f32, y: f32) -> Act {
    Act::Touch(Touch::one(phase, Place::new(x, y)))
}

pub fn sideways(shade: u8) -> Shown {
    Shown {
        size: (256, 128),
        rotation: 1,
        shade,
    }
}
