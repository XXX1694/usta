use std::thread;
use std::time::Duration;

use anyhow::{Context as _, Result};
use objc2::rc::Retained;
use objc2::{ClassType as _, msg_send};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventSendOptions};

const ASKED: &str = "USTA_DRIVER_QUITS";
const STANDARD: &[u8; 4] = b"aevt";
const QUITS: &[u8; 4] = b"quit";
const REASON: &[u8; 4] = b"why?";

pub fn as_told() {
    let Ok(told) = std::env::var(ASKED) else {
        return;
    };
    thread::spawn(move || {
        for order in told.split_whitespace() {
            if let Err(error) = quit(order) {
                eprintln!("usta: {ASKED}: {error:#}");
            }
        }
    });
}

fn quit(order: &str) -> Result<()> {
    let (after, reason) = order
        .split_once(':')
        .context("`<milliseconds>:<reason of four letters, or nothing>`")?;
    thread::sleep(Duration::from_millis(after.parse()?));
    let own = std::process::id().try_into()?;
    let to = NSAppleEventDescriptor::descriptorWithProcessIdentifier(own);
    let event: Retained<NSAppleEventDescriptor> = unsafe {
        msg_send![
            NSAppleEventDescriptor::class(),
            appleEventWithEventClass: u32::from_be_bytes(*STANDARD),
            eventID: u32::from_be_bytes(*QUITS),
            targetDescriptor: &*to,
            returnID: -1_i16,
            transactionID: 0_i32,
        ]
    };
    if let Ok(reason) = <[u8; 4]>::try_from(reason.as_bytes()) {
        let reason = NSAppleEventDescriptor::descriptorWithEnumCode(u32::from_be_bytes(reason));
        let keyword = u32::from_be_bytes(*REASON);
        let () =
            unsafe { msg_send![&event, setAttributeDescriptor: &*reason, forKeyword: keyword] };
    }
    event
        .sendEventWithOptions_timeout_error(NSAppleEventSendOptions::NoReply, 1.0)
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    Ok(())
}
