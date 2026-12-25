use super::{Door, Power};

#[derive(Default)]
pub(crate) struct MacDoor {
    held: Option<u32>,
}

impl Door for MacDoor {
    fn power(&self) -> Power {
        mac::power()
    }

    fn keeps(&mut self) -> bool {
        let before = self.held.take();
        self.held = mac::keeps();
        if let Some(before) = before {
            mac::lets_go(before);
        }
        self.held.is_some()
    }

    fn lets_go(&mut self) {
        if let Some(held) = self.held.take() {
            mac::lets_go(held);
        }
    }
}

impl Drop for MacDoor {
    fn drop(&mut self) {
        self.lets_go();
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;
    use std::ptr::null;
    use std::time::Duration;

    use core_foundation::array::{CFArray, CFArrayRef};
    use core_foundation::base::{CFType, CFTypeRef, TCFType as _};
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::number::CFNumber;
    use core_foundation::string::{CFString, CFStringRef};

    use super::Power;

    const HELD_FOR: Duration = Duration::from_secs(15 * 60);
    const KIND: &str = "PreventUserIdleSystemSleep";
    const NAME: &str = "Usta: agents at work";
    const WHEN_IT_ENDS: &str = "TimeoutActionRelease";
    const FROM_THE_WALL: &str = "AC Power";
    const LEFT: &str = "Current Capacity";
    const WHOLE: &str = "Max Capacity";

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithDescription(
            kind: CFStringRef,
            name: CFStringRef,
            details: CFStringRef,
            reason: CFStringRef,
            bundle: CFStringRef,
            timeout: f64,
            action: CFStringRef,
            id: *mut u32,
        ) -> i32;
        fn IOPMAssertionRelease(id: u32) -> i32;
        fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
        fn IOPSCopyPowerSourcesList(info: CFTypeRef) -> CFArrayRef;
        fn IOPSGetProvidingPowerSourceType(info: CFTypeRef) -> CFStringRef;
        fn IOPSGetPowerSourceDescription(info: CFTypeRef, source: CFTypeRef) -> CFDictionaryRef;
    }

    pub(super) fn keeps() -> Option<u32> {
        let (kind, name) = (CFString::new(KIND), CFString::new(NAME));
        let action = CFString::new(WHEN_IT_ENDS);
        let mut id = 0;
        let done = unsafe {
            IOPMAssertionCreateWithDescription(
                kind.as_concrete_TypeRef(),
                name.as_concrete_TypeRef(),
                null(),
                null(),
                null(),
                HELD_FOR.as_secs_f64(),
                action.as_concrete_TypeRef(),
                &raw mut id,
            )
        };
        (done == 0).then_some(id)
    }

    pub(super) fn lets_go(id: u32) {
        unsafe { IOPMAssertionRelease(id) };
    }

    pub(super) fn power() -> Power {
        let unknown = Power {
            is_plugged: true,
            percent: None,
        };
        let info = unsafe { IOPSCopyPowerSourcesInfo() };
        if info.is_null() {
            return unknown;
        }
        let info = unsafe { CFType::wrap_under_create_rule(info) };
        let from = unsafe { IOPSGetProvidingPowerSourceType(info.as_CFTypeRef()) };
        if from.is_null() {
            return unknown;
        }
        let from = unsafe { CFString::wrap_under_get_rule(from) };
        Power {
            is_plugged: from.to_string() == FROM_THE_WALL,
            percent: percent(&info),
        }
    }

    fn percent(info: &CFType) -> Option<u8> {
        let sources = unsafe { IOPSCopyPowerSourcesList(info.as_CFTypeRef()) };
        if sources.is_null() {
            return None;
        }
        let sources: CFArray<*const c_void> = unsafe { CFArray::wrap_under_create_rule(sources) };
        let first = *sources.iter().next()?;
        let told = unsafe { IOPSGetPowerSourceDescription(info.as_CFTypeRef(), first) };
        if told.is_null() {
            return None;
        }
        let told: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_get_rule(told) };
        let number = |name: &str| {
            let found = told.find(&CFString::new(name))?;
            found.downcast::<CFNumber>()?.to_i32()
        };
        let (left, whole) = (number(LEFT)?, number(WHOLE)?);
        let share = i64::from(left) * 100 / i64::from(whole.max(1));
        u8::try_from(share.clamp(0, 100)).ok()
    }
}

#[cfg(not(target_os = "macos"))]
mod mac {
    use super::Power;

    pub(super) fn keeps() -> Option<u32> {
        None
    }

    pub(super) fn lets_go(_: u32) {}

    pub(super) fn power() -> Power {
        Power {
            is_plugged: true,
            percent: None,
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::process::Command;

    use super::*;

    fn told_by_the_mac() -> Vec<String> {
        let told = Command::new("/usr/bin/pmset")
            .args(["-g", "assertions"])
            .output()
            .unwrap();
        let own = format!("pid {}(", std::process::id());
        let lines = String::from_utf8_lossy(&told.stdout).into_owned();
        let lines = lines.lines().filter(|line| line.contains(&own));
        let of_this_kind = lines.filter(|line| line.contains("PreventUserIdleSystemSleep"));
        of_this_kind.map(str::to_owned).collect()
    }

    #[test]
    fn the_mac_says_who_keeps_it_awake_and_forgets_it_when_it_is_over() {
        let mut door = MacDoor::default();
        assert_eq!(told_by_the_mac(), Vec::<String>::new());
        assert!(door.keeps());
        assert!(door.keeps(), "kept anew");
        let told = told_by_the_mac();
        assert_eq!(told.len(), 1, "one line for one host: {told:?}");
        assert!(told[0].contains("Usta: agents at work"), "{told:?}");
        door.lets_go();
        assert_eq!(told_by_the_mac(), Vec::<String>::new());
        assert!(door.keeps());
        drop(door);
        assert_eq!(told_by_the_mac(), Vec::<String>::new());
    }

    #[test]
    fn the_power_of_this_mac_can_be_asked() {
        let power = MacDoor::default().power();
        assert!(power.percent.is_none_or(|percent| percent <= 100));
        assert!(power.is_plugged || power.percent.is_some(), "{power:?}");
    }
}
