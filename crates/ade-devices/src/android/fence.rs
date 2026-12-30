use std::thread;
use std::time::{Duration, Instant};

use super::link::Link;
use super::{QUICK, input};
use crate::error::DeviceError;

const COMES_WITHIN: Duration = Duration::from_secs(4);
const LOOK_AGAIN: Duration = Duration::from_millis(150);
const IN_FRONT: &str = "dumpsys window | grep -e mCurrentFocus -e mFocusedApp";
const FOCUSED_APP: &str = "mFocusedApp=";
const FOCUSED_WINDOW: &str = "mCurrentFocus=Window{";
const OF_THE_SYSTEM: [&str; 6] = [
    "NotificationShade",
    "StatusBar",
    "Keyguard",
    "Bouncer",
    "GlobalActions",
    "VolumeDialog",
];
const ITS_FLAGS: &str = "lags=[";
const FOR_DEVELOPERS: &str = "DEBUGGABLE";
const ONLY_APPS: &str = "This is the phone of a person. On it open_app takes the package name of \
                         the app of this project, nothing else.";
const NOTHING_OPENED: &str = "This is the phone of a person. Open the app of this project with \
                              open_app first.";

#[derive(Debug, Default)]
pub(super) struct Fence {
    app: Option<String>,
}

fn is_somebody_elses(package: &str) -> DeviceError {
    DeviceError::Refused(format!(
        "{package} is not a debug build. This is the phone of a person: only the app of this \
         project may be used on it, and the person runs it there with Run."
    ))
}

fn left(app: &str, shown: Option<&str>) -> DeviceError {
    let shown = shown.unwrap_or("something else");
    DeviceError::Refused(format!(
        "The phone shows {shown}, not {app}. This is the phone of a person: go back with \
         open_app, or ask the person to do this step."
    ))
}

fn package_in_front(said: &str) -> Option<&str> {
    let mut of_apps = said.lines().filter(|line| line.contains(FOCUSED_APP));
    of_apps.find_map(|line| {
        let mut words = line.split([' ', '{', '}']);
        let component = words.find(|word| word.contains('/'))?;
        component.split('/').next()
    })
}

fn window_in_front(said: &str) -> Option<&str> {
    said.lines().find_map(|line| {
        let (_, window) = line.split_once(FOCUSED_WINDOW)?;
        let window = window.trim_end().trim_end_matches('}');
        window.splitn(3, ' ').nth(2)
    })
}

fn owner_of(window: &str) -> Option<&str> {
    let (package, _) = window.split_once('/')?;
    package.rsplit([':', ' ']).next()
}

fn is_the_app_in_front(said: &str, app: &str) -> bool {
    let its_window = window_in_front(said).is_some_and(|window| match owner_of(window) {
        Some(package) => package == app,
        None => !OF_THE_SYSTEM.iter().any(|name| window.contains(name)),
    });
    its_window && package_in_front(said) == Some(app)
}

fn shown_in(said: &str) -> Option<&str> {
    let window = window_in_front(said).map(|window| owner_of(window).unwrap_or(window));
    window.or_else(|| package_in_front(said))
}

pub(super) fn is_for_developers(link: &Link, package: &str) -> Result<(), DeviceError> {
    let said = link.shell(&["dumpsys", "package", package], QUICK)?;
    let mut flags = said.lines().filter(|line| line.contains(ITS_FLAGS));
    match flags.any(|line| line.contains(FOR_DEVELOPERS)) {
        true => Ok(()),
        false => Err(is_somebody_elses(package)),
    }
}

impl Fence {
    pub(super) fn may_open<'a>(
        &self,
        link: &Link,
        target: &'a str,
    ) -> Result<&'a str, DeviceError> {
        let package =
            input::package_of(target).ok_or_else(|| DeviceError::Refused(ONLY_APPS.to_owned()))?;
        is_for_developers(link, package)?;
        Ok(package)
    }

    pub(super) fn is_around(&mut self, package: &str) {
        self.app = Some(package.to_owned());
    }

    pub(super) fn holds(&self, package: &str) -> bool {
        self.app.as_deref() == Some(package)
    }

    pub(super) fn has_the_app_in_front(&self, link: &Link) -> Result<(), DeviceError> {
        let app = self
            .app
            .as_deref()
            .ok_or_else(|| DeviceError::Refused(NOTHING_OPENED.to_owned()))?;
        let begun = Instant::now();
        loop {
            let said = match link.shell(&[IN_FRONT], QUICK) {
                Ok(said) => said,
                Err(silent) if silent.failed_silently() => String::new(),
                Err(other) => return Err(other),
            };
            if is_the_app_in_front(&said, app) {
                return Ok(());
            }
            if begun.elapsed() >= COMES_WITHIN {
                return Err(left(app, shown_in(&said)));
            }
            thread::sleep(LOOK_AGAIN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_in_front_is_read_from_what_the_window_manager_prints() {
        for said in [
            "  mFocusedApp=ActivityRecord{6b1d0c5 u0 com.example.shop/.MainActivity t123}\n",
            "  mFocusedApp=null\n  mFocusedApp=ActivityRecord{6b1d0c5 u0 com.example.shop/.MainActivity} t9}\n",
            "mFocusedApp=AppWindowToken{4a2 token=Token{88f ActivityRecord{1c u0 com.example.shop/.Main t4}}}",
        ] {
            assert_eq!(package_in_front(said), Some("com.example.shop"), "{said}");
        }
        assert_eq!(package_in_front("mFocusedApp=null"), None);
    }

    #[test]
    fn only_a_window_of_the_app_lets_an_agent_touch() {
        const APP: &str = "com.example.shop";
        let said = |window: &str| {
            format!(
                "  mCurrentFocus={window}\n  mFocusedApp=ActivityRecord{{6b1 u0 {APP}/.Main t9}}\n"
            )
        };
        for window in [
            "Window{4f1 u0 com.example.shop/com.example.shop.MainActivity}",
            "Window{4f1 u0 PopupWindow:9c1d2}",
            "Window{4f1 u0 Pop-Up Window}",
            "Window{4f1 u0 Panel:com.example.shop/com.example.shop.MainActivity}",
        ] {
            assert!(is_the_app_in_front(&said(window), APP), "{window}");
        }
        for (window, shown) in [
            ("Window{4f1 u0 NotificationShade}", "NotificationShade"),
            ("Window{4f1 u0 StatusBar}", "StatusBar"),
            ("Window{4f1 u0 Keyguard}", "Keyguard"),
            ("Window{4f1 u0 Bouncer}", "Bouncer"),
            (
                "Window{4f1 u0 com.whatsapp/com.whatsapp.Main}",
                "com.whatsapp",
            ),
            ("null", APP),
        ] {
            let said = said(window);
            assert!(!is_the_app_in_front(&said, APP), "{window}");
            assert_eq!(shown_in(&said), Some(shown));
        }
        assert!(!is_the_app_in_front(
            "mCurrentFocus=Window{4f1 u0 PopupWindow:9c1d2}\nmFocusedApp=null",
            APP
        ));
    }
}
