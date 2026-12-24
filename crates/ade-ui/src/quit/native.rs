use std::mem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use gpui_kit::Window;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{MainThreadMarker, ffi, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationTerminateReply, NSWindow};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::Why;

const DELEGATE: &std::ffi::CStr = c"GPUIApplicationDelegate";
const RETURNS_A_REPLY: &std::ffi::CStr = c"Q@:@";
const STANDARD: u32 = u32::from_be_bytes(*b"aevt");
const QUITS: u32 = u32::from_be_bytes(*b"quit");
const REASON: u32 = u32::from_be_bytes(*b"why?");
const REASONS: [(&[u8; 4], Why); 6] = [
    (b"logo", Why::LogOut),
    (b"rlgo", Why::LogOut),
    (b"rrst", Why::Restart),
    (b"rest", Why::Restart),
    (b"rsdn", Why::ShutDown),
    (b"shut", Why::ShutDown),
];

type Terminates = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> usize;

static LISTENER: Mutex<Option<UnboundedSender<Why>>> = Mutex::new(None);
static IS_OPEN: AtomicBool = AtomicBool::new(false);
static WAITS: AtomicBool = AtomicBool::new(false);
static LEAVES: AtomicBool = AtomicBool::new(false);

pub(super) fn stands_at_the_door() -> bool {
    let Some(delegate) = AnyClass::get(DELEGATE) else {
        return false;
    };
    let answers = unsafe { mem::transmute::<Terminates, Imp>(should_terminate) };
    let added = unsafe {
        ffi::class_addMethod(
            std::ptr::from_ref(delegate).cast_mut(),
            sel!(applicationShouldTerminate:),
            answers,
            RETURNS_A_REPLY.as_ptr(),
        )
    };
    added.as_bool()
}

pub(super) fn unfolds(window: &Window) {
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    let view = handle.ns_view.cast::<AnyObject>();
    let native: Option<Retained<NSWindow>> = unsafe { msg_send![view.as_ref(), window] };
    if let Some(native) = native.filter(|native| native.isMiniaturized()) {
        native.deminiaturize(None);
    }
}

pub(super) fn opens() {
    IS_OPEN.store(true, Ordering::SeqCst);
}

pub(super) fn listens() -> Option<UnboundedReceiver<Why>> {
    if !IS_OPEN.load(Ordering::SeqCst) {
        return None;
    }
    let (tells, told) = unbounded_channel();
    *LISTENER.lock().unwrap_or_else(PoisonError::into_inner) = Some(tells);
    Some(told)
}

pub(super) fn answers(goes: bool) {
    LEAVES.store(goes, Ordering::SeqCst);
    WAITS.store(false, Ordering::SeqCst);
    if let Some(main_thread) = MainThreadMarker::new() {
        NSApplication::sharedApplication(main_thread).replyToApplicationShouldTerminate(goes);
    }
}

extern "C-unwind" fn should_terminate(_: &AnyObject, _: Sel, _: *mut AnyObject) -> usize {
    let reply = match why_the_system_asks() {
        Some(why) => reply_to(why),
        None => NSApplicationTerminateReply::TerminateNow,
    };
    reply.0
}

fn reply_to(why: Why) -> NSApplicationTerminateReply {
    if LEAVES.load(Ordering::SeqCst) {
        return NSApplicationTerminateReply::TerminateNow;
    }
    if WAITS.swap(true, Ordering::SeqCst) {
        return NSApplicationTerminateReply::TerminateCancel;
    }
    let listener = LISTENER.lock().unwrap_or_else(PoisonError::into_inner);
    let is_heard = listener.as_ref().is_some_and(|to| to.send(why).is_ok());
    if is_heard {
        return NSApplicationTerminateReply::TerminateLater;
    }
    WAITS.store(false, Ordering::SeqCst);
    NSApplicationTerminateReply::TerminateNow
}

fn why_the_system_asks() -> Option<Why> {
    let event = NSAppleEventManager::sharedAppleEventManager().currentAppleEvent()?;
    let (class, id): (u32, u32) =
        unsafe { (msg_send![&event, eventClass], msg_send![&event, eventID]) };
    (class == STANDARD && id == QUITS).then(|| reason_in(&event))
}

fn reason_in(event: &NSAppleEventDescriptor) -> Why {
    let told: Option<Retained<NSAppleEventDescriptor>> = unsafe {
        let attribute: Option<_> = msg_send![event, attributeDescriptorForKeyword: REASON];
        attribute.or_else(|| msg_send![event, paramDescriptorForKeyword: REASON])
    };
    let code = told.map_or(0, |told| match told.typeCodeValue() {
        0 => told.enumCodeValue(),
        code => code,
    });
    REASONS
        .iter()
        .find(|(known, _)| u32::from_be_bytes(**known) == code)
        .map_or(Why::Asked, |(_, why)| *why)
}

#[cfg(test)]
mod tests {
    use objc2::ClassType as _;

    use super::*;

    fn asked_with(kind: Option<&[u8; 4]>) -> Why {
        let event: Retained<NSAppleEventDescriptor> = unsafe {
            msg_send![
                NSAppleEventDescriptor::class(),
                appleEventWithEventClass: STANDARD,
                eventID: QUITS,
                targetDescriptor: None::<&NSAppleEventDescriptor>,
                returnID: -1_i16,
                transactionID: 0_i32,
            ]
        };
        if let Some(kind) = kind {
            let reason = NSAppleEventDescriptor::descriptorWithEnumCode(u32::from_be_bytes(*kind));
            let () =
                unsafe { msg_send![&event, setAttributeDescriptor: &*reason, forKeyword: REASON] };
        }
        reason_in(&event)
    }

    #[test]
    fn the_reason_of_the_system_is_read() {
        assert_eq!(asked_with(None), Why::Asked);
        assert_eq!(asked_with(Some(b"quia")), Why::Asked);
        for (kind, why) in REASONS {
            assert_eq!(asked_with(Some(kind)), why);
        }
    }

    #[test]
    fn the_delegate_of_gpui_gets_an_answer_of_ours() {
        let _ = stands_at_the_door();
        let delegate = AnyClass::get(DELEGATE).unwrap();
        let method = delegate
            .instance_method(sel!(applicationShouldTerminate:))
            .unwrap();
        let ours = unsafe { mem::transmute::<Terminates, Imp>(should_terminate) };
        assert_eq!(method.implementation() as usize, ours as usize);
    }
}
