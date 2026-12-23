use std::ffi::{CStr, CString, c_char, c_void};
use std::process::{Command, Stdio};

use objc2::runtime::{AnyClass, AnyProtocol, Bool, Sel};
use objc2::sel;

use super::super::fault::Fault;

const CORE: &str = "/Library/Developer/PrivateFrameworks/CoreSimulator.framework/CoreSimulator";
const KIT: &str = "Library/PrivateFrameworks/SimulatorKit.framework/SimulatorKit";
pub(super) const HID_CLIENT: &CStr = c"_TtC12SimulatorKit24SimDeviceLegacyHIDClient";

const SCREEN_CALLBACKS: &str = "v56@0:8@\"NSUUID\"16@\"NSObject<OS_dispatch_queue>\"24@?<v@?>32@?<v@?@\"IOSurface\"@\"IOSurface\">40@?<v@?@\"<SimScreenProperties>\">48";
const TOUCH_FIELDS: &str = "{_touch_event=IIIdddddIIIIIdddddI}";
const MESSAGE_HEAD: &str = "v44@0:8^{IndigoHIDMessageStruct={?=IIIIIi}IC[0{?=IQI(_event=";

unsafe extern "C" {
    fn _protocol_getMethodTypeEncoding(
        protocol: *const AnyProtocol,
        selector: Sel,
        required: Bool,
        instance: Bool,
    ) -> *const c_char;
}

pub(super) struct Frameworks {
    pub(super) developer: String,
    kit: *mut c_void,
}

impl Frameworks {
    pub(super) fn load() -> Result<Self, Fault> {
        let developer = developer_folder()?;
        open(CORE)?;
        let kit = open(&format!("{developer}/{KIT}"))?;
        let loaded = Self { developer, kit };
        loaded.check()?;
        Ok(loaded)
    }

    pub(super) fn symbol(&self, name: &CStr) -> Result<*mut c_void, Fault> {
        let found = unsafe { libc::dlsym(self.kit, name.as_ptr()) };
        if found.is_null() {
            return Err(Fault::Missing(name.to_string_lossy().into_owned()));
        }
        Ok(found)
    }

    fn check(&self) -> Result<(), Fault> {
        has(
            c"SimServiceContext",
            sel!(sharedServiceContextForDeveloperDir:error:),
            true,
        )?;
        has(
            c"SimServiceContext",
            sel!(defaultDeviceSetWithError:),
            false,
        )?;
        has(c"SimDeviceSet", sel!(devicesByUDID), false)?;
        has(c"SimDevice", sel!(io), false)?;
        has(c"SimDevice", sel!(state), false)?;
        has(c"SimDevice", sel!(lookup:error:), false)?;
        has(
            c"SimDevice",
            sel!(registerNotificationHandlerOnQueue:handler:),
            false,
        )?;
        has(HID_CLIENT, sel!(initWithDevice:error:), false)?;
        let send = has(
            HID_CLIENT,
            sel!(sendWithMessage:freeWhenDone:completionQueue:completion:),
            false,
        )?;
        same("the touch message", MESSAGE_HEAD, &send, |found| {
            found.starts_with(MESSAGE_HEAD) && found.contains(TOUCH_FIELDS)
        })?;
        let screen =
            AnyProtocol::get(c"SimScreen").ok_or_else(|| Fault::Missing("SimScreen".to_owned()))?;
        let said = unsafe {
            let said = _protocol_getMethodTypeEncoding(
                screen,
                sel!(registerScreenCallbacksWithUUID:callbackQueue:frameCallback:surfacesChangedCallback:propertiesChangedCallback:),
                Bool::YES,
                Bool::YES,
            );
            if said.is_null() {
                String::new()
            } else {
                CStr::from_ptr(said).to_string_lossy().into_owned()
            }
        };
        same("the screen callbacks", SCREEN_CALLBACKS, &said, |found| {
            found == SCREEN_CALLBACKS
        })
    }
}

fn same(
    what: &'static str,
    expected: &str,
    found: &str,
    fits: impl Fn(&str) -> bool,
) -> Result<(), Fault> {
    if fits(found) {
        return Ok(());
    }
    Err(Fault::Changed {
        what,
        expected: expected.to_owned(),
        found: found.to_owned(),
    })
}

fn has(class: &CStr, selector: Sel, on_class: bool) -> Result<String, Fault> {
    let named = || class.to_string_lossy().into_owned();
    let found = AnyClass::get(class).ok_or_else(|| Fault::Missing(named()))?;
    let method = if on_class {
        found.class_method(selector)
    } else {
        found.instance_method(selector)
    };
    let method = method.ok_or_else(|| Fault::Missing(format!("{} {selector}", named())))?;
    let encoding = unsafe { objc2::ffi::method_getTypeEncoding(method) };
    if encoding.is_null() {
        return Ok(String::new());
    }
    Ok(unsafe { CStr::from_ptr(encoding) }
        .to_string_lossy()
        .into_owned())
}

fn developer_folder() -> Result<String, Fault> {
    if let Ok(chosen) = std::env::var("DEVELOPER_DIR") {
        return Ok(chosen);
    }
    let mut asked = Command::new("/usr/bin/xcode-select");
    let said = ade_core::output_of(asked.arg("-p").stdin(Stdio::null()))?;
    let folder = String::from_utf8_lossy(&said.stdout).trim().to_owned();
    if folder.is_empty() {
        return Err(Fault::Missing("developer folder".to_owned()));
    }
    Ok(folder)
}

fn open(path: &str) -> Result<*mut c_void, Fault> {
    let spelled = CString::new(path).unwrap_or_default();
    let handle = unsafe { libc::dlopen(spelled.as_ptr(), libc::RTLD_NOW) };
    if !handle.is_null() {
        return Ok(handle);
    }
    let why = unsafe { libc::dlerror() };
    let why = if why.is_null() {
        "no reason given".to_owned()
    } else {
        unsafe { CStr::from_ptr(why) }
            .to_string_lossy()
            .into_owned()
    };
    Err(Fault::NotLoaded(path.to_owned(), why))
}
