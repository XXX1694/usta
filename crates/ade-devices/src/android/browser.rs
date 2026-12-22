use std::thread;
use std::time::Duration;

use super::link::Link;
use super::{QUICK, SLOW, input};
use crate::error::DeviceError;

const HOLDER: &str = ":id/compositor_view_holder\"";
const PAGE: &str = "class=\"android.webkit.WebView\"";
const PATIENT: u8 = 3;
const MOST_NUDGES: u8 = 2;
const AWAY: Duration = Duration::from_millis(300);
const BACK: Duration = Duration::from_millis(800);
const HOME: [&str; 6] = [
    "am",
    "start",
    "-a",
    "android.intent.action.MAIN",
    "-c",
    "android.intent.category.HOME",
];

#[derive(Default)]
pub(super) struct PageWatch {
    misses: u8,
    nudges: u8,
}

fn without_its_page(hierarchy: &str) -> Option<&str> {
    let (before, _) = hierarchy.split_once(HOLDER)?;
    let (_, package) = before.rsplit_once('"')?;
    (!hierarchy.contains(PAGE) && !package.is_empty()).then_some(package)
}

impl PageWatch {
    pub(super) fn lost_in<'a>(&mut self, hierarchy: &'a str) -> Option<&'a str> {
        let Some(browser) = without_its_page(hierarchy) else {
            *self = Self::default();
            return None;
        };
        self.misses = self.misses.saturating_add(1);
        if self.misses < PATIENT || self.nudges == MOST_NUDGES {
            return None;
        }
        self.misses = 0;
        self.nudges += 1;
        Some(browser)
    }
}

pub(super) fn wake(link: &Link, browser: &str) -> Result<(), DeviceError> {
    link.shell(&HOME, QUICK)?;
    thread::sleep(AWAY);
    let words = input::opening(browser)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    link.shell(&words, SLOW)?;
    thread::sleep(BACK);
    Ok(())
}
