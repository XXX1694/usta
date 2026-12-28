use gpui_kit::{App, WindowAppearance};

pub(super) fn is_night(cx: &App) -> bool {
    of_the_system().unwrap_or_else(|| {
        matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        )
    })
}

#[cfg(target_os = "macos")]
fn of_the_system() -> Option<bool> {
    let main = objc2::MainThreadMarker::new()?;
    let app = objc2_app_kit::NSApplication::sharedApplication(main);
    is_nearer_to_night(&app.effectiveAppearance())
}

#[cfg(target_os = "macos")]
fn is_nearer_to_night(worn: &objc2_app_kit::NSAppearance) -> Option<bool> {
    use objc2_app_kit::{NSAppearanceNameAqua, NSAppearanceNameDarkAqua};
    use objc2_foundation::NSArray;

    let (day, night) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let nearest = worn.bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[day, night]))?;
    Some(&*nearest == night)
}

#[cfg(not(target_os = "macos"))]
fn of_the_system() -> Option<bool> {
    None
}

#[cfg(target_os = "macos")]
pub(crate) fn eyes() -> Option<(bool, bool)> {
    objc2::MainThreadMarker::new()?;
    let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
    Some((
        workspace.accessibilityDisplayShouldReduceTransparency(),
        workspace.accessibilityDisplayShouldIncreaseContrast(),
    ))
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn eyes() -> Option<(bool, bool)> {
    None
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use objc2_app_kit::{
        NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSAppearanceNameVibrantDark,
        NSAppearanceNameVibrantLight,
    };

    use super::*;

    #[test]
    fn every_appearance_is_nearer_to_the_day_or_to_the_night() {
        let names = unsafe {
            [
                (NSAppearanceNameAqua, false),
                (NSAppearanceNameVibrantLight, false),
                (NSAppearanceNameDarkAqua, true),
                (NSAppearanceNameVibrantDark, true),
            ]
        };
        for (name, is_night) in names {
            let worn = NSAppearance::appearanceNamed(name).unwrap();
            assert_eq!(is_nearer_to_night(&worn), Some(is_night), "{name}");
        }
    }
}
