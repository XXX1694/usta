#[cfg(all(feature = "driver", debug_assertions))]
mod clock;
#[cfg(all(feature = "driver", debug_assertions))]
mod film;
#[cfg(all(feature = "driver", debug_assertions))]
mod order;
#[cfg(all(feature = "driver", debug_assertions))]
mod platform;
#[cfg(all(feature = "driver", debug_assertions))]
mod script;

use std::ffi::OsStr;

use anyhow::{Result, bail};
use gpui_kit::{App, Application, Window};

#[cfg(all(feature = "driver", debug_assertions))]
pub use script::Script;

const ASKED: &str = "GPUI_KIT_DRIVER";
const SCRIPT: &str = "USTA_SCRIPT";
const ABLE: bool = cfg!(all(feature = "driver", debug_assertions));

pub fn check() -> Result<()> {
    allowed(
        std::env::var_os(ASKED).as_deref(),
        std::env::var_os(SCRIPT).as_deref(),
        ABLE,
    )
}

fn allowed(asked: Option<&OsStr>, script: Option<&OsStr>, able: bool) -> Result<()> {
    let given = |name: Option<&OsStr>| name.is_some_and(|name| !name.is_empty());
    if (given(asked) || given(script)) && !able {
        bail!(
            "{ASKED} asks for a run without a window, but this build has no driver and would open \
             a real one. Build it with: cargo build -p ade-ui --features driver"
        );
    }
    if given(script) && !given(asked) {
        bail!("{SCRIPT} needs {ASKED}=socket:<path> beside it, or a real window would open");
    }
    Ok(())
}

#[cfg(not(all(feature = "driver", debug_assertions)))]
pub enum Script {}

#[cfg(not(all(feature = "driver", debug_assertions)))]
impl Script {
    pub fn play(self, _: &mut App) {
        match self {}
    }
}

#[cfg(not(all(feature = "driver", debug_assertions)))]
pub fn application() -> Result<(Application, Option<Script>)> {
    Ok((gpui_kit::application(), None))
}

#[cfg(all(feature = "driver", debug_assertions))]
pub fn application() -> Result<(Application, Option<Script>)> {
    let Some(from) = std::env::var(SCRIPT).ok().filter(|from| !from.is_empty()) else {
        return Ok((gpui_kit::application(), None));
    };
    let real = gpui_kit::platform::current_platform(false);
    let patience = real.background_executor();
    let (platform, clock) = platform::Scripted::over(real);
    let script = Script::read(&from, clock, patience)?;
    Ok((Application::with_platform(platform), Some(script)))
}

pub fn keep_the_pointer_out(window: &mut Window, cx: &mut App) {
    if !ABLE || std::env::var_os(ASKED).is_none_or(|asked| asked.is_empty()) {
        return;
    }
    ignore_the_mouse();
    window.defer(cx, |window, cx| {
        let aside = gpui_kit::MouseMoveEvent {
            position: gpui_kit::point(gpui_kit::px(1.), gpui_kit::px(1.)),
            ..Default::default()
        };
        window.dispatch_event(gpui_kit::PlatformInput::MouseMove(aside), cx);
    });
}

#[cfg(all(feature = "driver", target_os = "macos"))]
fn ignore_the_mouse() {
    let Some(main_thread) = objc2::MainThreadMarker::new() else {
        return;
    };
    let app = objc2_app_kit::NSApplication::sharedApplication(main_thread);
    for window in app.windows() {
        window.setIgnoresMouseEvents(true);
    }
}

#[cfg(not(all(feature = "driver", target_os = "macos")))]
fn ignore_the_mouse() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_without_the_driver_never_opens_a_window_for_a_script() {
        let stdin = OsStr::new("stdin");
        assert!(allowed(Some(stdin), None, false).is_err());
        assert!(allowed(Some(stdin), None, true).is_ok());
        assert!(allowed(Some(OsStr::new("")), None, false).is_ok());
        assert!(allowed(None, None, false).is_ok());
    }

    #[test]
    fn a_script_of_our_own_never_runs_without_the_driver_beside_it() {
        let (socket, script) = (OsStr::new("socket:/tmp/u.sock"), OsStr::new("-"));
        assert!(allowed(Some(socket), Some(script), true).is_ok());
        assert!(allowed(None, Some(script), true).is_err());
        assert!(allowed(None, Some(script), false).is_err());
    }
}
