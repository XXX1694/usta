use std::thread;
use std::time::{Duration, Instant};

use super::link::Link;
use super::{QUICK, SLOW, input};
use crate::error::DeviceError;

const HOLDER: &str = ":id/compositor_view_holder\"";
const PAGE: &str = "class=\"android.webkit.WebView\"";
const PATIENT: u8 = 3;
const LOADS_WITHIN: Duration = Duration::from_secs(4);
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
    loads_within: Duration,
    misses: u8,
    since: Option<Instant>,
    nudges: u8,
}

fn without_its_page(hierarchy: &str) -> Option<&str> {
    let (before, _) = hierarchy.split_once(HOLDER)?;
    let (_, package) = before.rsplit_once('"')?;
    (!hierarchy.contains(PAGE) && !package.is_empty()).then_some(package)
}

impl PageWatch {
    pub(super) fn beside(reads_fast: bool) -> Self {
        Self {
            loads_within: if reads_fast {
                LOADS_WITHIN
            } else {
                Duration::ZERO
            },
            ..Self::default()
        }
    }

    pub(super) fn lost_in<'a>(&mut self, hierarchy: &'a str) -> Option<&'a str> {
        let Some(browser) = without_its_page(hierarchy) else {
            *self = Self {
                loads_within: self.loads_within,
                ..Self::default()
            };
            return None;
        };
        self.misses = self.misses.saturating_add(1);
        let since = *self.since.get_or_insert_with(Instant::now);
        let may_load = self.misses < PATIENT || since.elapsed() < self.loads_within;
        if may_load || self.nudges == MOST_NUDGES {
            return None;
        }
        self.misses = 0;
        self.since = None;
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

#[cfg(test)]
mod tests {
    use super::*;

    const LOST: &str = r#"<node resource-id="com.android.chrome:id/compositor_view_holder" />"#;

    #[test]
    fn a_page_read_fast_gets_the_time_to_load() {
        let mut slow = PageWatch::beside(false);
        assert_eq!(
            [(); 3].map(|()| slow.lost_in(LOST).is_some()),
            [false, false, true]
        );

        let mut fast = PageWatch::beside(true);
        assert!((0..50).all(|_| fast.lost_in(LOST).is_none()));
        fast.since = Instant::now().checked_sub(LOADS_WITHIN);
        assert_eq!(fast.lost_in(LOST), Some("com.android.chrome"));
        assert!(fast.lost_in(LOST).is_none(), "it waits again after a nudge");
    }
}
