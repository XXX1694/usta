use crate::scenario::Platform;

const RAM_SHARE: f32 = 0.5;
const CORE_SHARE: f32 = 0.75;
const MOST: usize = 12;
const PRESSURE: &std::ffi::CStr = c"kern.memorystatus_vm_pressure_level";
const MEMORY: &std::ffi::CStr = c"hw.memsize";
const CORES: &std::ffi::CStr = c"hw.ncpu";
const CALM: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cost {
    pub gigabytes: f32,
    pub cores: f32,
}

pub fn cost_of(platform: Platform) -> Cost {
    let (gigabytes, cores) = match platform {
        Platform::Ios => (4.8, 1.0),
        Platform::Android => (8.7, 2.0),
        Platform::Web => (0.5, 0.3),
    };
    Cost { gigabytes, cores }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limit {
    pub gigabytes: f32,
    pub cores: f32,
}

fn counted(count: usize, one: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {one}{ending}")
}

impl Limit {
    pub fn of_this_mac() -> Self {
        let bytes = sysctl::<u64>(MEMORY).unwrap_or(16 << 30);
        let cores = sysctl::<i32>(CORES).unwrap_or(8);
        Self {
            gigabytes: bytes as f32 / (1_u64 << 30) as f32,
            cores: cores as f32,
        }
    }

    pub fn holds(self, going: &[Platform], more: Platform) -> bool {
        if going.is_empty() {
            return true;
        }
        let all = going.iter().copied().chain([more]);
        let (mut gigabytes, mut cores) = (0.0, 0.0);
        for cost in all.map(cost_of) {
            gigabytes += cost.gigabytes;
            cores += cost.cores;
        }
        going.len() < MOST
            && gigabytes <= self.gigabytes * RAM_SHARE
            && cores <= self.cores * CORE_SHARE
    }

    pub fn most_of(self, platform: Platform) -> usize {
        let mut going = Vec::new();
        while self.holds(&going, platform) && going.len() < MOST {
            going.push(platform);
        }
        going.len()
    }

    pub fn words(self) -> String {
        let most = Platform::ALL.map(|platform| self.most_of(platform));
        format!(
            "This Mac runs about {}, {} or {} at once, in half of its memory.",
            counted(most[0], "simulator"),
            counted(most[1], "emulator"),
            counted(most[2], "web page")
        )
    }
}

pub fn memory_is_short() -> bool {
    sysctl::<i32>(PRESSURE).is_some_and(|level| level > CALM)
}

#[cfg(target_os = "macos")]
fn sysctl<T: Copy + Default>(name: &std::ffi::CStr) -> Option<T> {
    let mut value = T::default();
    let mut size = size_of::<T>();
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&raw mut value).cast(),
            &raw mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (status == 0 && size == size_of::<T>()).then_some(value)
}

#[cfg(not(target_os = "macos"))]
fn sysctl<T: Copy + Default>(_: &std::ffi::CStr) -> Option<T> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heard::left_in_english;

    #[test]
    fn one_lane_always_fits_and_a_mix_fits_until_half_the_memory_is_taken() {
        let small = Limit {
            gigabytes: 16.0,
            cores: 8.0,
        };
        assert!(small.holds(&[], Platform::Android));
        assert!(!small.holds(&[Platform::Android], Platform::Web));
        assert!(small.holds(&[Platform::Ios], Platform::Web));
        let large = Limit {
            gigabytes: 48.0,
            cores: 14.0,
        };
        let trio = [Platform::Ios, Platform::Android];
        assert!(large.holds(&trio, Platform::Web));
        let words = large.words();
        assert_eq!(
            words,
            "This Mac runs about 5 simulators, 2 emulators or 12 web pages at once, in half of its memory."
        );
        assert!(left_in_english(&words, &["Mac"]).is_empty());
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn this_mac_says_what_it_has() {
        let told = |name: &str| -> f32 {
            let asked = std::process::Command::new("/usr/sbin/sysctl")
                .args(["-n", name])
                .output()
                .unwrap();
            let number = String::from_utf8(asked.stdout).unwrap();
            number.trim().parse().unwrap()
        };
        let limit = Limit::of_this_mac();
        let has = Limit {
            gigabytes: told("hw.memsize") / (1_u64 << 30) as f32,
            cores: told("hw.logicalcpu"),
        };
        assert_eq!(limit, has);
        assert!(limit.most_of(Platform::Web) >= 1);
    }
}
