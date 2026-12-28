use ade_core::MacNow;

use super::Lid;
use crate::awake::is_on_battery;

#[derive(Default)]
pub struct MacLid;

pub struct NoLid;

impl Lid for NoLid {
    fn mac(&self) -> MacNow {
        MacNow {
            is_plugged: false,
            is_hot: false,
        }
    }

    fn brings_sleep(&self) -> Option<bool> {
        None
    }

    fn is_told(&mut self, _: bool) -> bool {
        false
    }
}

impl Lid for MacLid {
    fn mac(&self) -> MacNow {
        MacNow {
            is_plugged: !is_on_battery(),
            is_hot: kernel::heat().is_some_and(|heat| heat >= kernel::HEAVY),
        }
    }

    fn brings_sleep(&self) -> Option<bool> {
        kernel::brings_sleep()
    }

    fn is_told(&mut self, brings_sleep: bool) -> bool {
        kernel::is_told(brings_sleep)
    }
}

#[cfg(target_os = "macos")]
mod kernel {
    use std::ffi::{CStr, c_char, c_int};
    use std::ptr::{null, null_mut};

    use core_foundation::base::{CFType, CFTypeRef, TCFType as _};
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::CFMutableDictionaryRef;
    use core_foundation::string::{CFString, CFStringRef};

    pub(super) const HEAVY: u64 = 2;
    const POWER: &CStr = c"IOPMrootDomain";
    const HEAT: &CStr = c"com.apple.system.thermalpressurelevel";
    const BRINGS_SLEEP: &str = "AppleClamshellCausesSleep";
    const SLEEP_OF_THE_LID: u32 = 12;
    const DONE: i32 = 0;

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
        fn IOServiceGetMatchingService(port: u32, matching: CFMutableDictionaryRef) -> u32;
        fn IORegistryEntryCreateCFProperty(
            entry: u32,
            key: CFStringRef,
            allocator: *const u8,
            options: u32,
        ) -> CFTypeRef;
        fn IOObjectRelease(object: u32) -> i32;
        fn IOServiceOpen(service: u32, task: u32, kind: u32, door: *mut u32) -> i32;
        fn IOServiceClose(door: u32) -> i32;
        fn IOConnectCallScalarMethod(
            door: u32,
            selector: u32,
            given: *const u64,
            given_count: u32,
            answer: *mut u64,
            answer_count: *mut u32,
        ) -> i32;
    }

    unsafe extern "C" {
        static mach_task_self_: u32;
        fn notify_register_check(name: *const c_char, token: *mut c_int) -> u32;
        fn notify_get_state(token: c_int, state: *mut u64) -> u32;
        fn notify_cancel(token: c_int) -> u32;
    }

    struct Power(u32);

    impl Power {
        fn found() -> Option<Self> {
            let found =
                unsafe { IOServiceGetMatchingService(0, IOServiceMatching(POWER.as_ptr())) };
            (found != 0).then_some(Self(found))
        }
    }

    impl Drop for Power {
        fn drop(&mut self) {
            unsafe { IOObjectRelease(self.0) };
        }
    }

    pub(super) struct Door(u32);

    impl Door {
        pub(super) fn opens() -> Option<Self> {
            let power = Power::found()?;
            let mut door = 0;
            let opened = unsafe { IOServiceOpen(power.0, mach_task_self_, 0, &raw mut door) };
            (opened == DONE).then_some(Self(door))
        }
    }

    impl Drop for Door {
        fn drop(&mut self) {
            unsafe { IOServiceClose(self.0) };
        }
    }

    pub(super) fn heat() -> Option<u64> {
        let (mut token, mut heat) = (0, 0);
        if unsafe { notify_register_check(HEAT.as_ptr(), &raw mut token) } != 0 {
            return None;
        }
        let read = unsafe { notify_get_state(token, &raw mut heat) };
        unsafe { notify_cancel(token) };
        (read == 0).then_some(heat)
    }

    pub(super) fn brings_sleep() -> Option<bool> {
        let power = Power::found()?;
        let key = CFString::new(BRINGS_SLEEP);
        let told = unsafe {
            IORegistryEntryCreateCFProperty(power.0, key.as_concrete_TypeRef(), null(), 0)
        };
        if told.is_null() {
            return None;
        }
        let told = unsafe { CFType::wrap_under_create_rule(told) };
        Some(told.downcast::<CFBoolean>()?.into())
    }

    pub(super) fn is_told(brings_sleep: bool) -> bool {
        let Some(door) = Door::opens() else {
            return false;
        };
        let (keeps_awake, mut answers) = (u64::from(!brings_sleep), 0);
        let told = unsafe {
            IOConnectCallScalarMethod(
                door.0,
                SLEEP_OF_THE_LID,
                &raw const keeps_awake,
                1,
                null_mut(),
                &raw mut answers,
            )
        };
        told == DONE
    }
}

#[cfg(not(target_os = "macos"))]
mod kernel {
    pub(super) const HEAVY: u64 = 2;

    pub(super) fn heat() -> Option<u64> {
        None
    }

    pub(super) fn brings_sleep() -> Option<bool> {
        None
    }

    pub(super) fn is_told(_: bool) -> bool {
        false
    }
}

#[cfg(test)]
#[cfg(target_os = "macos")]
mod tests {
    use super::*;

    #[test]
    fn this_mac_tells_its_heat_and_its_lid_and_opens_the_door_of_its_power() {
        let lid = MacLid;
        assert!(kernel::heat().is_some_and(|heat| heat <= 4));
        assert_eq!(lid.mac().is_plugged, !is_on_battery());
        let (first, second) = (lid.brings_sleep(), lid.brings_sleep());
        assert_eq!(first, second, "read twice, changed nothing");
        assert!(kernel::Door::opens().is_some());
    }
}
