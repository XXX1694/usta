use ade_core::MacNow;

use super::Lid;

#[derive(Default)]
pub struct MacLid;

pub struct NoLid;

impl Lid for NoLid {
    fn has_a_lid(&self) -> bool {
        false
    }

    fn mac(&self) -> MacNow {
        MacNow {
            has_another_display: None,
            is_plugged: None,
            is_hot: None,
        }
    }

    fn is_told(&mut self, _: bool) -> bool {
        false
    }
}

const FROM_THE_WALL: &str = "AC Power";

fn is_plugged(feeds: Option<String>) -> Option<bool> {
    feeds.map(|from| from == FROM_THE_WALL)
}

fn has_another_display(are_built_in: Option<Vec<bool>>) -> Option<bool> {
    are_built_in.map(|all| all.contains(&false))
}

fn is_hot(heat: Option<u64>) -> Option<bool> {
    heat.map(|heat| heat >= kernel::HEAVY)
}

impl Lid for MacLid {
    fn has_a_lid(&self) -> bool {
        kernel::has_a_lid()
    }

    fn mac(&self) -> MacNow {
        MacNow {
            has_another_display: has_another_display(kernel::displays()),
            is_plugged: is_plugged(kernel::feeds()),
            is_hot: is_hot(kernel::heat()),
        }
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
    use core_foundation::dictionary::CFMutableDictionaryRef;
    use core_foundation::string::{CFString, CFStringRef};

    pub(super) const HEAVY: u64 = 2;
    const POWER: &CStr = c"IOPMrootDomain";
    const HEAT: &CStr = c"com.apple.system.thermalpressurelevel";
    const LID: &str = "AppleClamshellState";
    const PM_SET_CLAMSHELL_SLEEP_STATE: u32 = 12;
    const MOST_DISPLAYS: usize = 16;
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
        fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
        fn IOPSGetProvidingPowerSourceType(info: CFTypeRef) -> CFStringRef;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGGetOnlineDisplayList(most: u32, found: *mut u32, count: *mut u32) -> i32;
        fn CGDisplayIsBuiltin(display: u32) -> u32;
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

    pub(super) fn has_a_lid() -> bool {
        let Some(power) = Power::found() else {
            return false;
        };
        let key = CFString::new(LID);
        let told = unsafe {
            IORegistryEntryCreateCFProperty(power.0, key.as_concrete_TypeRef(), null(), 0)
        };
        if told.is_null() {
            return false;
        }
        drop(unsafe { CFType::wrap_under_create_rule(told) });
        true
    }

    pub(super) fn feeds() -> Option<String> {
        let info = unsafe { IOPSCopyPowerSourcesInfo() };
        if info.is_null() {
            return None;
        }
        let info = unsafe { CFType::wrap_under_create_rule(info) };
        let from = unsafe { IOPSGetProvidingPowerSourceType(info.as_CFTypeRef()) };
        if from.is_null() {
            return None;
        }
        Some(unsafe { CFString::wrap_under_get_rule(from) }.to_string())
    }

    pub(super) fn displays() -> Option<Vec<bool>> {
        let (mut found, mut count) = ([0_u32; MOST_DISPLAYS], 0_u32);
        let most = u32::try_from(MOST_DISPLAYS).ok()?;
        let read = unsafe { CGGetOnlineDisplayList(most, found.as_mut_ptr(), &raw mut count) };
        if read != DONE {
            return None;
        }
        let found = found.get(..usize::try_from(count).ok()?)?;
        let is_built_in = |display: &u32| unsafe { CGDisplayIsBuiltin(*display) } != 0;
        Some(found.iter().map(is_built_in).collect())
    }

    pub(super) fn is_told(brings_sleep: bool) -> bool {
        let Some(door) = Door::opens() else {
            return false;
        };
        let (keeps_awake, mut answers) = (u64::from(!brings_sleep), 0);
        let told = unsafe {
            IOConnectCallScalarMethod(
                door.0,
                PM_SET_CLAMSHELL_SLEEP_STATE,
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

    pub(super) fn has_a_lid() -> bool {
        false
    }

    pub(super) fn feeds() -> Option<String> {
        None
    }

    pub(super) fn displays() -> Option<Vec<bool>> {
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
    fn this_mac_tells_its_heat_power_displays_and_lid_and_opens_the_door_of_its_power() {
        let lid = MacLid;
        assert!(kernel::heat().is_some_and(|heat| heat <= 4));
        let (first, second) = (lid.mac(), lid.mac());
        assert_eq!(first.is_plugged, second.is_plugged, "read twice");
        assert!(first.is_plugged.is_some());
        assert_eq!(first.has_another_display, second.has_another_display);
        assert_eq!(lid.has_a_lid(), lid.has_a_lid());
        assert!(kernel::Door::opens().is_some());
    }
}

#[cfg(test)]
mod unread {
    use super::*;

    #[test]
    fn what_cannot_be_read_is_never_called_safe_and_another_display_is_any_that_is_not_built_in() {
        assert_eq!(is_hot(None), None);
        assert_eq!(is_plugged(None), None);
        assert_eq!(is_plugged(Some("AC Power".to_owned())), Some(true));
        for other in ["Battery Power", "UPS Power", ""] {
            assert_eq!(is_plugged(Some(other.to_owned())), Some(false), "{other}");
        }
        assert_eq!(has_another_display(None), None);
        let alone = [vec![], vec![true]];
        assert_eq!(
            alone.map(|it| has_another_display(Some(it))),
            [Some(false); 2]
        );
        let beside = [vec![false], vec![true, false], vec![false, false]];
        assert_eq!(
            beside.map(|it| has_another_display(Some(it))),
            [Some(true); 3]
        );
        assert_eq!([0, 1].map(|heat| is_hot(Some(heat))), [Some(false); 2]);
        assert_eq!([2, 3, 4].map(|heat| is_hot(Some(heat))), [Some(true); 3]);
        let nobody = NoLid.mac();
        let read = [nobody.has_another_display, nobody.is_plugged, nobody.is_hot];
        assert_eq!(read, [None; 3]);
        assert!(!NoLid.has_a_lid());
    }
}
