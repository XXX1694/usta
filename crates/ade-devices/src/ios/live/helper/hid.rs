use std::ffi::c_void;
use std::{mem, ptr};

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
use objc2::{msg_send, sel};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_foundation::NSError;

use super::super::fault::Fault;
use super::frameworks::{Frameworks, HID_CLIENT};
use super::simulator::Simulator;
use crate::live::{Button, Phase, Place, Touch};

type MouseMessage =
    unsafe extern "C" fn(*const CGPoint, *const CGPoint, u32, u64, CGSize, u32) -> *mut u8;
type ButtonMessage = unsafe extern "C" fn(u32, u32, u32) -> *mut u8;
type SendMessage = unsafe extern "C-unwind" fn(
    *const AnyObject,
    Sel,
    *mut u8,
    Bool,
    *const AnyObject,
    *const AnyObject,
);
type KeyMessage = unsafe extern "C" fn(u32, u32) -> *mut u8;

const DIGITIZER: u32 = 0x32;
const HARDWARE: u32 = 0x33;
const PRESSED: u64 = 1;
const LIFTED: u64 = 2;
const DOWN: u32 = 1;
const UP: u32 = 2;
const HOME: u32 = 0;
const LOCK: u32 = 1;
const PAYLOAD: usize = 0xa0;
const PAYLOAD_SIZE_AT: usize = 0x18;
const PAYLOADS_AT: usize = 0x1c;
const KIND_AT: usize = 0x20;
const MASK_AT: usize = 0x38;
const ACROSS_AT: usize = 0x3c;
const DOWNWARDS_AT: usize = 0x44;
const TARGET_AT: usize = 0x6c;
const TOUCH_KIND: u32 = 0xb;
const TOUCHING: u32 = 0x3;
const MOVING: u32 = 0x4;
const CANCELLED: u32 = 0x83;
const WHOLE: CGSize = CGSize {
    width: 1.0,
    height: 1.0,
};

pub(super) struct Hands {
    client: Retained<AnyObject>,
    mouse: MouseMessage,
    button: ButtonMessage,
    key: KeyMessage,
}

unsafe impl Send for Hands {}

impl Hands {
    pub(super) fn over(frameworks: &Frameworks, simulator: &Simulator) -> Result<Self, Fault> {
        let class = AnyClass::get(HID_CLIENT)
            .ok_or_else(|| Fault::Missing("the input client".to_owned()))?;
        let mut error: *mut NSError = ptr::null_mut();
        let client: Option<Retained<AnyObject>> = unsafe {
            let empty: Allocated<AnyObject> = msg_send![class, alloc];
            msg_send![empty, initWithDevice: &*simulator.device, error: &mut error]
        };
        let client =
            client.ok_or_else(|| Fault::NotReady("the simulator takes no input yet".to_owned()))?;
        let hands = unsafe {
            Self {
                client,
                mouse: mem::transmute::<*mut c_void, MouseMessage>(
                    frameworks.symbol(c"IndigoHIDMessageForMouseNSEvent")?,
                ),
                button: mem::transmute::<*mut c_void, ButtonMessage>(
                    frameworks.symbol(c"IndigoHIDMessageForButton")?,
                ),
                key: mem::transmute::<*mut c_void, KeyMessage>(
                    frameworks.symbol(c"IndigoHIDMessageForKeyboardArbitrary")?,
                ),
            }
        };
        hands.rehearse()?;
        Ok(hands)
    }

    pub(super) fn touch(&self, touch: Touch) -> Result<(), Fault> {
        self.send(self.touch_message(touch)?);
        Ok(())
    }

    pub(super) fn press(&self, button: Button) {
        let code = match button {
            Button::Home => HOME,
            Button::Lock => LOCK,
            Button::Back | Button::Recents | Button::Louder | Button::Quieter => return,
        };
        for way in [DOWN, UP] {
            self.send(unsafe { (self.button)(code, way, HARDWARE) });
        }
    }

    pub(super) fn key(&self, usage: u32, down: bool) {
        self.send(unsafe { (self.key)(usage, if down { DOWN } else { UP }) });
    }

    fn touch_message(&self, touch: Touch) -> Result<*mut u8, Fault> {
        let point = |at: Place| CGPoint {
            x: f64::from(at.x),
            y: f64::from(at.y),
        };
        let first = point(touch.first);
        let second = touch.second.map(point);
        let second = second.as_ref().map_or(ptr::null(), ptr::from_ref);
        let (event, mask) = match touch.phase {
            Phase::Down => (PRESSED, None),
            Phase::Move => (PRESSED, Some(MOVING)),
            Phase::Up => (LIFTED, None),
            Phase::Cancel => (LIFTED, Some(CANCELLED)),
        };
        let message = unsafe { (self.mouse)(&first, second, DIGITIZER, event, WHOLE, 0) };
        if message.is_null() {
            return Err(Fault::Broken("no touch message was made".to_owned()));
        }
        if let Some(mask) = mask {
            let payloads = usize::from(unsafe { *message.add(PAYLOADS_AT) });
            for payload in 0..payloads {
                write(message, MASK_AT + payload * PAYLOAD, mask);
            }
        }
        Ok(message)
    }

    fn rehearse(&self) -> Result<(), Fault> {
        let message = self.touch_message(Touch::one(Phase::Down, Place::new(0.25, 0.75)))?;
        let found = (
            read::<u32>(message, PAYLOAD_SIZE_AT) as usize,
            read::<u32>(message, KIND_AT),
            read::<u32>(message, MASK_AT),
            read::<f64>(message, ACROSS_AT),
            read::<f64>(message, DOWNWARDS_AT),
            read::<u32>(message, TARGET_AT),
        );
        unsafe { libc::free(message.cast()) };
        let expected = (PAYLOAD, TOUCH_KIND, TOUCHING, 0.25, 0.75, DIGITIZER);
        if found == expected {
            return Ok(());
        }
        Err(Fault::Changed {
            what: "the layout of a touch",
            expected: format!("{expected:?}"),
            found: format!("{found:?}"),
        })
    }

    fn send(&self, message: *mut u8) {
        if message.is_null() {
            return;
        }
        let send: SendMessage = unsafe { mem::transmute(objc2::ffi::objc_msgSend as *const ()) };
        unsafe {
            send(
                &*self.client,
                sel!(sendWithMessage:freeWhenDone:completionQueue:completion:),
                message,
                Bool::YES,
                ptr::null(),
                ptr::null(),
            );
        }
    }
}

fn read<T: Copy>(message: *const u8, at: usize) -> T {
    unsafe { message.add(at).cast::<T>().read_unaligned() }
}

fn write(message: *mut u8, at: usize, value: u32) {
    unsafe { message.add(at).cast::<u32>().write_unaligned(value) }
}
