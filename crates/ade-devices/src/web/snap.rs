use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use super::{GLANCE, WebDevice};
use crate::device::Device as _;
use crate::error::DeviceError;

const QUIET_FOR: Duration = Duration::from_secs(1);
const NOT_LONGER_THAN: Duration = Duration::from_secs(10);
const WANTS_A_PASSWORD: &str = "[...document.querySelectorAll('input[type=password]')]\
    .some(field => field.getClientRects().length > 0)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapped {
    pub png: Vec<u8>,
    pub asks_to_sign_in: bool,
}

impl WebDevice {
    pub fn snaps(
        &mut self,
        address: &str,
        (width, height): (u32, u32),
    ) -> Result<Snapped, DeviceError> {
        let metrics = json!({
            "width": width,
            "height": height,
            "deviceScaleFactor": 1,
            "mobile": false,
        });
        self.ask("Emulation.setDeviceMetricsOverride", metrics)?;
        self.open(address)?;
        self.waits_for_silence();
        let asked = json!({ "expression": WANTS_A_PASSWORD, "returnByValue": true });
        let told = self.ask("Runtime.evaluate", asked)?;
        Ok(Snapped {
            asks_to_sign_in: told["result"]["value"].as_bool() == Some(true),
            png: self.screenshot()?.bytes,
        })
    }

    fn waits_for_silence(&self) {
        let deadline = Instant::now() + NOT_LONGER_THAN;
        while Instant::now() < deadline {
            let inbox = self.wire.inbox();
            if inbox.closed || inbox.crashed || inbox.is_quiet_for(QUIET_FOR) {
                return;
            }
            drop(inbox);
            thread::sleep(GLANCE);
        }
    }
}
