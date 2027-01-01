#[cfg(all(feature = "driver", debug_assertions))]
mod clock;
#[cfg(all(feature = "driver", debug_assertions))]
mod film;
#[cfg(all(feature = "driver", debug_assertions, target_os = "macos"))]
mod gift;
#[cfg(all(feature = "driver", debug_assertions, target_os = "macos"))]
mod leave;
#[cfg(all(feature = "driver", debug_assertions))]
mod order;
#[cfg(all(feature = "driver", debug_assertions))]
mod platform;
#[cfg(all(feature = "driver", debug_assertions))]
mod script;
#[cfg(all(feature = "driver", debug_assertions))]
mod spacious;
#[cfg(all(feature = "driver", debug_assertions))]
mod theme;

use std::ffi::OsStr;

use ade_core::{Density, Glass, TextSize};
use ade_release::Web;
use ade_words::Tongue;
use anyhow::{Result, bail};
use gpui_kit::{App, Application, Window};

use crate::desk::{Eyes, StandIn};
use crate::look::Look;

#[cfg(all(feature = "driver", debug_assertions))]
pub use script::Script;

const ASKED: &str = "GPUI_KIT_DRIVER";
const BOARD: &str = "USTA_DRIVER_BOARD";
const SCRIPT: &str = "USTA_SCRIPT";
const RELEASE: &str = "USTA_DRIVER_RELEASE";
const UPDATES: &str = "USTA_DRIVER_UPDATES";
const TEAM: &str = "USTA_DRIVER_TEAM";
const OWN_PAGE: &str = "http://127.0.0.1:";
const LOOK: &str = "USTA_LOOK";
const TEXT: &str = "USTA_TEXT";
const TONGUE: &str = "USTA_TONGUE";
const DENSITY: &str = "USTA_DENSITY";
const MOTION: &str = "USTA_MOTION";
const TIPS: &str = "USTA_TIPS";
const CROWD: &str = "USTA_CROWD";
const CROWD_AT_MOST: usize = 60;
const DESK: &str = "USTA_DESK";
const GLASS: &str = "USTA_GLASS";
const TRANSPARENCY: &str = "USTA_TRANSPARENCY";
const CONTRAST: &str = "USTA_CONTRAST";
#[cfg(all(feature = "driver", debug_assertions))]
const STRETCH: &str = "USTA_STRETCH";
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
    if !is_driven() {
        return Ok((gpui_kit::application(), None));
    }
    #[cfg(target_os = "macos")]
    leave::as_told();
    theme::wear(&pretended_look().unwrap_or_default())?;
    let real = gpui_kit::platform::current_platform(false);
    let Some(from) = std::env::var(SCRIPT).ok().filter(|from| !from.is_empty()) else {
        let platform = platform::Unseen::over(real);
        return Ok((Application::with_platform(platform), None));
    };
    let patience = real.background_executor();
    let (platform, clock) = platform::Unseen::by_the_clock(real);
    let script = Script::read(&from, clock, patience)?;
    Ok((Application::with_platform(platform), Some(script)))
}

pub fn is_driven() -> bool {
    ABLE && std::env::var_os(ASKED).is_some_and(|asked| !asked.is_empty())
}

pub fn holds_the_clock(is_a_scene: bool, is_a_demo: bool) -> bool {
    held(is_a_scene, is_a_demo, is_driven())
}

fn held(is_a_scene: bool, is_a_demo: bool, is_driven: bool) -> bool {
    is_a_scene || (is_a_demo && is_driven)
}

pub fn pasteboard(general: impl FnOnce() -> String) -> Option<String> {
    match is_driven() {
        true => std::env::var(BOARD).ok(),
        false => Some(general()),
    }
}

pub fn pretended_release() -> Option<String> {
    let tag = std::env::var(RELEASE).ok()?;
    (is_driven() && !tag.is_empty()).then_some(tag)
}

pub fn pretended_web() -> Option<Web> {
    let home = std::env::var(UPDATES).ok()?;
    let is_own = is_driven() && home.starts_with(OWN_PAGE) && home.ends_with('/');
    is_own.then_some(Web {
        home,
        speaks: "=http",
    })
}

pub fn pretended_team() -> Option<String> {
    let team = std::env::var(TEAM).ok()?;
    let is_plain = team.bytes().all(|letter| letter.is_ascii_alphanumeric());
    (is_driven() && !team.is_empty() && is_plain).then_some(team)
}

pub fn pretended_tongue() -> Option<Tongue> {
    let code = std::env::var(TONGUE).ok()?;
    is_driven().then(|| Tongue::of_code(&code)).flatten()
}

pub fn wants_tips() -> bool {
    is_driven() && std::env::var_os(TIPS).is_some_and(|value| !value.is_empty())
}

pub fn pretended_crowd() -> Option<usize> {
    let more: usize = std::env::var(CROWD).ok()?.parse().ok()?;
    (is_driven() && more > 0).then_some(more.min(CROWD_AT_MOST))
}

pub fn pretended_look() -> Option<String> {
    let id = std::env::var(LOOK).ok()?;
    is_driven().then_some(id)
}

#[cfg(all(feature = "driver", debug_assertions))]
pub fn pretended_theme() -> Option<&'static Look> {
    theme::worn()
}

#[cfg(not(all(feature = "driver", debug_assertions)))]
pub fn pretended_theme() -> Option<&'static Look> {
    None
}

pub fn pretended_text() -> Option<TextSize> {
    let percent = std::env::var(TEXT).ok()?.parse().ok()?;
    is_driven().then(|| TextSize::nearest(percent))
}

pub fn pretended_density() -> Option<Density> {
    let name = std::env::var(DENSITY).ok()?;
    let known = match name.as_str() {
        "tight" => Density::Tight,
        "roomy" => Density::Roomy,
        _ => Density::Usual,
    };
    is_driven().then_some(known)
}

pub fn pretended_motion() -> Option<bool> {
    let motion = std::env::var(MOTION).ok()?;
    is_driven().then(|| motion == "whole")
}

pub fn pretended_desk() -> Option<StandIn> {
    if !is_driven() {
        return None;
    }
    Some(match std::env::var(DESK).as_deref() {
        Ok("white") => StandIn::White,
        Ok("black") => StandIn::Black,
        _ => StandIn::Picture,
    })
}

pub fn pretended_glass() -> Option<Glass> {
    let stop = std::env::var(GLASS).ok()?;
    let known = match stop.as_str() {
        "clear" => Glass::Clear,
        "off" => Glass::Off,
        _ => Glass::Tinted,
    };
    is_driven().then_some(known)
}

pub fn pretended_eyes() -> Option<Eyes> {
    let told = |name: &str, word: &str| std::env::var(name).is_ok_and(|said| said == word);
    is_driven().then(|| Eyes {
        less_clear: told(TRANSPARENCY, "reduced"),
        more_contrast: told(CONTRAST, "more"),
    })
}

pub fn is_scripted() -> bool {
    is_driven() && std::env::var_os(SCRIPT).is_some_and(|script| !script.is_empty())
}

pub fn is_looked_at(window: &Window) -> bool {
    window.is_window_active() || is_scripted()
}

pub fn bring_forward(window: &Window, cx: &App) {
    cx.activate(true);
    if !is_driven() {
        window.activate_window();
    }
}

pub fn put_the_pointer_aside(window: &mut Window, cx: &mut App) {
    if !is_driven() {
        return;
    }
    window.defer(cx, |window, cx| {
        let aside = gpui_kit::MouseMoveEvent {
            position: gpui_kit::point(gpui_kit::px(1.), gpui_kit::px(1.)),
            ..Default::default()
        };
        window.dispatch_event(gpui_kit::PlatformInput::MouseMove(aside), cx);
    });
}

#[cfg(all(feature = "driver", debug_assertions, target_os = "macos"))]
fn veil() {
    let Some(main_thread) = objc2::MainThreadMarker::new() else {
        return;
    };
    let app = objc2_app_kit::NSApplication::sharedApplication(main_thread);
    for window in app.windows() {
        window.setIgnoresMouseEvents(true);
        window.setAlphaValue(0.0);
    }
}

#[cfg(all(feature = "driver", debug_assertions, not(target_os = "macos")))]
fn veil() {}

#[cfg(all(feature = "driver", debug_assertions))]
pub fn stretched(length: std::time::Duration) -> std::time::Duration {
    static BY: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let by = *BY.get_or_init(|| {
        std::env::var(STRETCH)
            .ok()
            .and_then(|by| by.parse().ok())
            .filter(|by: &f32| by.is_finite() && *by >= 1.0)
            .unwrap_or(1.0)
    });
    length.mul_f32(by)
}

#[cfg(not(all(feature = "driver", debug_assertions)))]
pub fn stretched(length: std::time::Duration) -> std::time::Duration {
    length
}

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

    #[test]
    fn a_driven_story_holds_its_clock_as_a_scene_does_and_a_story_for_a_person_runs_by_the_wall() {
        let (a_scene, a_demo, driven) = (true, true, true);
        assert!(held(a_scene, a_demo, !driven));
        assert!(held(a_scene, a_demo, driven));
        assert!(held(!a_scene, a_demo, driven));
        assert!(!held(!a_scene, a_demo, !driven));
        assert!(!held(!a_scene, !a_demo, driven));
    }

    #[test]
    fn every_window_comes_through_this_door() {
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut folders = vec![source.clone()];
        let mut files = Vec::new();
        while let Some(folder) = folders.pop() {
            let entries = std::fs::read_dir(&folder).into_iter().flatten().flatten();
            for path in entries.map(|entry| entry.path()) {
                if path.is_dir() {
                    folders.push(path);
                } else {
                    files.push(path);
                }
            }
        }
        assert!(files.len() > 100);
        let doors = [
            "gpui_kit::application()",
            "current_platform(",
            "with_platform(",
            ".activate_window()",
            ".toggle_fullscreen()",
        ];
        let away = source.join("offscreen");
        for file in files.iter().filter(|file| !file.starts_with(&away)) {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            for door in doors {
                assert!(!text.contains(door), "{} uses {door}", file.display());
            }
        }
    }
}
