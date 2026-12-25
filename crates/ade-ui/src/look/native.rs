#[cfg(target_os = "macos")]
mod of_macos {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization as _, NSAppearanceNameAqua,
        NSAppearanceNameDarkAqua, NSApplication,
    };

    use crate::offscreen;

    fn dress(appearance: impl FnOnce() -> Option<objc2::rc::Retained<NSAppearance>>) {
        if offscreen::is_driven() {
            return;
        }
        if let Some(main) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main).setAppearance(appearance().as_deref());
        }
    }

    pub(in crate::look) fn follows_macos(follows: bool) {
        if follows {
            dress(|| None);
        }
    }

    pub(in crate::look) fn is_always(dark: bool) {
        dress(|| {
            let name = match dark {
                true => unsafe { NSAppearanceNameDarkAqua },
                false => unsafe { NSAppearanceNameAqua },
            };
            NSAppearance::appearanceNamed(name)
        });
    }
}

#[cfg(target_os = "macos")]
pub(super) use of_macos::{follows_macos, is_always};

#[cfg(not(target_os = "macos"))]
pub(super) fn follows_macos(_: bool) {}

#[cfg(not(target_os = "macos"))]
pub(super) fn is_always(_: bool) {}
