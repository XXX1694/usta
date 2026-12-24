use std::thread;
use std::time::Duration;

use anyhow::{Context as _, Result};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{ClassType as _, msg_send};
use objc2_core_foundation::{CFRunLoop, kCFRunLoopCommonModes};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventSendOptions};

const ASKED: &str = "USTA_DRIVER_QUITS";
const STANDARD: u32 = u32::from_be_bytes(*b"aevt");
const QUITS: u32 = u32::from_be_bytes(*b"quit");
const REASON: u32 = u32::from_be_bytes(*b"why?");

pub fn as_told() {
    let Ok(told) = std::env::var(ASKED) else {
        return;
    };
    thread::spawn(move || {
        for order in told.split_whitespace() {
            if let Err(error) = quit_after(order) {
                eprintln!("usta: {ASKED}: {error:#}");
            }
        }
    });
}

fn quit_after(order: &str) -> Result<()> {
    let (after, reason) = order
        .split_once(':')
        .context("`<milliseconds>:<reason of four letters, or nothing>`")?;
    let reason = <[u8; 4]>::try_from(reason.as_bytes()).ok();
    thread::sleep(Duration::from_millis(after.parse()?));
    let main = CFRunLoop::main().context("no main run loop")?;
    let asks = RcBlock::new(move || {
        let sent =
            event(reason).sendEventWithOptions_timeout_error(NSAppleEventSendOptions::NoReply, 1.0);
        eprintln!("usta: asked itself to quit, {:?}", sent.err());
    });
    unsafe { main.perform_block(kCFRunLoopCommonModes.map(|mode| mode.as_ref()), Some(&asks)) };
    main.wake_up();
    Ok(())
}

fn event(reason: Option<[u8; 4]>) -> Retained<NSAppleEventDescriptor> {
    let to = NSAppleEventDescriptor::currentProcessDescriptor();
    let event: Retained<NSAppleEventDescriptor> = unsafe {
        msg_send![
            NSAppleEventDescriptor::class(),
            appleEventWithEventClass: STANDARD,
            eventID: QUITS,
            targetDescriptor: &*to,
            returnID: -1_i16,
            transactionID: 0_i32,
        ]
    };
    if let Some(reason) = reason {
        let reason = NSAppleEventDescriptor::descriptorWithEnumCode(u32::from_be_bytes(reason));
        let () = unsafe { msg_send![&event, setAttributeDescriptor: &*reason, forKeyword: REASON] };
    }
    event
}
