use std::ptr::{self, NonNull};

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchQueueAttr, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{msg_send, sel};
use objc2_core_foundation::CFRetained;
use objc2_foundation::{NSArray, NSDictionary, NSError, NSString, NSUUID};
use objc2_io_surface::{IOSurface, IOSurfaceRef};

use super::blocks::{Described, Framed, Notified, Surfaced};

use super::super::fault::Fault;
use super::frameworks::Frameworks;
use super::proxy;
use crate::live::Pace;

const MAIN_SCREEN: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Frame,
    Surface,
    Gone,
    Turned(u32),
    State(u64),
    Pace(Pace),
}

pub(super) struct Simulator {
    pub(super) device: Retained<AnyObject>,
    queue: DispatchRetained<DispatchQueue>,
}

unsafe impl Send for Simulator {}
unsafe impl Sync for Simulator {}
unsafe impl Send for Screen {}
unsafe impl Send for Watch {}

pub(super) struct Watch {
    screen: Retained<AnyObject>,
    token: Retained<NSUUID>,
}

impl Simulator {
    pub(super) fn find(frameworks: &Frameworks, udid: &str) -> Result<Self, Fault> {
        let class = AnyClass::get(c"SimServiceContext")
            .ok_or_else(|| Fault::Missing("SimServiceContext".to_owned()))?;
        let folder = NSString::from_str(&frameworks.developer);
        let mut error: *mut NSError = ptr::null_mut();
        let context: Option<Retained<AnyObject>> = unsafe {
            msg_send![class, sharedServiceContextForDeveloperDir: &*folder, error: &mut error]
        };
        let context = context.ok_or_else(|| refused("the simulator service", error))?;
        let devices: Option<Retained<AnyObject>> =
            unsafe { msg_send![&*context, defaultDeviceSetWithError: &mut error] };
        let devices = devices.ok_or_else(|| refused("the device set", error))?;
        let known: Retained<NSDictionary<NSUUID, AnyObject>> =
            unsafe { msg_send![&*devices, devicesByUDID] };
        let wanted = NSUUID::from_string(&NSString::from_str(udid))
            .ok_or_else(|| Fault::Broken(format!("there is no simulator {udid}")))?;
        let device = known
            .objectForKey(&wanted)
            .ok_or_else(|| Fault::Broken(format!("there is no simulator {udid}")))?;
        Ok(Self {
            device,
            queue: DispatchQueue::new("dev.usta.live", DispatchQueueAttr::SERIAL),
        })
    }

    pub(super) fn state(&self) -> u64 {
        unsafe { msg_send![&*self.device, state] }
    }

    pub(super) fn follow_state(&self, tell: impl Fn(Change) + 'static) {
        let device = self.device.clone();
        let handler = RcBlock::with_encoding::<_, _, _, Notified>(move |_: *mut NSDictionary| {
            let state: u64 = unsafe { msg_send![&*device, state] };
            tell(Change::State(state));
        });
        let _: u64 = unsafe {
            msg_send![&*self.device, registerNotificationHandlerOnQueue: &*self.queue, handler: &*handler]
        };
    }

    pub(super) fn screen(&self) -> Result<Screen, Fault> {
        let io: Option<Retained<AnyObject>> = unsafe { msg_send![&*self.device, io] };
        let io = io.ok_or_else(|| Fault::NotReady("the simulator has no screen yet".into()))?;
        let ports: Retained<NSArray<AnyObject>> = unsafe { msg_send![&*io, ioPorts] };
        ports
            .iter()
            .filter_map(|port| unsafe { proxy::object(&port, sel!(descriptor)) })
            .find(|found| is_main(found))
            .map(|descriptor| Screen { descriptor })
            .ok_or_else(|| Fault::NotReady("the simulator has no main screen".to_owned()))
    }

    pub(super) fn watch(&self, screen: &Screen, tell: impl Fn(Change) + Clone + 'static) -> Watch {
        let token = NSUUID::new();
        let (framed, surfaced, turned) = (tell.clone(), tell.clone(), tell);
        let frame = RcBlock::with_encoding::<_, _, _, Framed>(move || framed(Change::Frame));
        let surfaces = RcBlock::with_encoding::<_, _, _, Surfaced>(
            move |plain: *mut IOSurface, _: *mut IOSurface| {
                surfaced(if plain.is_null() {
                    Change::Gone
                } else {
                    Change::Surface
                });
            },
        );
        let properties =
            RcBlock::with_encoding::<_, _, _, Described>(move |now: *mut AnyObject| {
                if let Some(now) = unsafe { now.as_ref() } {
                    turned(Change::Turned(unsafe {
                        proxy::number(now, sel!(uiOrientation))
                    }));
                }
            });
        let with = [
            proxy::pointer(&*token),
            proxy::pointer(&*self.queue),
            proxy::pointer(&*frame),
            proxy::pointer(&*surfaces),
            proxy::pointer(&*properties),
        ];
        unsafe {
            proxy::tell_five(
                &screen.descriptor,
                sel!(registerScreenCallbacksWithUUID:callbackQueue:frameCallback:surfacesChangedCallback:propertiesChangedCallback:),
                with,
            );
        }
        Watch {
            screen: screen.descriptor.clone(),
            token,
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        let token = proxy::pointer(&*self.token);
        unsafe {
            proxy::tell(
                &self.screen,
                sel!(unregisterScreenCallbacksWithUUID:),
                token,
            );
        }
    }
}

pub(super) struct Screen {
    descriptor: Retained<AnyObject>,
}

impl Screen {
    pub(super) fn surface(&self) -> Option<CFRetained<IOSurfaceRef>> {
        let surface = unsafe { proxy::object(&self.descriptor, sel!(framebufferSurface)) }?;
        let same = NonNull::from(&*surface).cast::<IOSurfaceRef>();
        Some(unsafe { CFRetained::retain(same) })
    }

    pub(super) fn orientation(&self) -> u32 {
        property(&self.descriptor, sel!(uiOrientation)).unwrap_or_default()
    }
}

fn property(descriptor: &AnyObject, selector: Sel) -> Option<u32> {
    unsafe {
        let properties = proxy::object(descriptor, sel!(screenProperties))?;
        Some(proxy::number(&properties, selector))
    }
}

fn is_main(descriptor: &AnyObject) -> bool {
    proxy::answers(descriptor, sel!(framebufferSurface))
        && proxy::answers(descriptor, sel!(screenProperties))
        && property(descriptor, sel!(screenID)) == Some(MAIN_SCREEN)
}

fn refused(what: &str, error: *mut NSError) -> Fault {
    let why = unsafe { error.as_ref() }
        .map(|error| error.localizedDescription().to_string())
        .unwrap_or_else(|| "no reason given".to_owned());
    Fault::NotReady(format!("{what} did not answer: {why}"))
}
