use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Arc;
use std::time::Duration;

use ade_devices::android::Sdk;
use ade_devices::{Device, DeviceError};
use ade_mcp::{Listed, Machine};
use gpui_kit::TestAppContext;

use super::live::desk_on;
use super::simulator::{answers, flows};

const AVD: &str = "Pixel_9_Pro_API35";
const SETTINGS: &str = "com.android.settings/.homepage.SettingsHomepageActivity";
const PATIENCE: Duration = Duration::from_secs(240);
const WARM: Duration = Duration::from_secs(30);

struct Emulated {
    sdk: Sdk,
    serial: String,
}

impl Machine for Emulated {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        let mut device = self.sdk.attach(&self.serial)?;
        device.open(SETTINGS)?;
        Ok(Box::new(device))
    }
}

#[gpui_kit::test]
#[ignore = "boots the real emulator: cargo test -p ade-ui --test perf emulator -- --ignored --nocapture"]
fn a_moved_finger_is_seen_in_the_panel_on_a_real_emulator(cx: &mut TestAppContext) {
    let sdk = Sdk::locate().unwrap();
    let serial = sdk.boot(AVD, PATIENCE).unwrap();
    let machine = Emulated {
        sdk: sdk.clone(),
        serial: serial.clone(),
    };
    let measured = catch_unwind(AssertUnwindSafe(|| {
        std::thread::sleep(WARM);
        let mut desk = desk_on(cx, 1, Arc::new(machine));
        let screen = desk.screens[0].clone();
        let source = screen.read_with(desk.cx, |screen, _| {
            screen.live().status().borrow().source.clone()
        });
        assert_eq!(source.not_the_best, None);
        std::thread::sleep(Duration::from_secs(2));
        answers(&mut desk, "hand_to_painted_picture_android_emulator");
        flows(&mut desk);
        screen.read_with(desk.cx, |screen, _| screen.live().close());
    }));
    sdk.shut_down(&serial).unwrap();
    if let Err(panic) = measured {
        resume_unwind(panic);
    }
}
