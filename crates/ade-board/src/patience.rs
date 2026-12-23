use std::time::{Duration, Instant};

use ade_devices::Node;

use crate::compare::fingerprint;

const BUSY: [&str; 3] = ["progress", "activityindicator", "busyindicator"];

#[derive(Clone, Copy, Debug)]
pub struct Patience {
    pub find: Duration,
    pub check: Duration,
    pub quiet: Duration,
    pub pause: Duration,
    pub still: Option<Duration>,
}

impl Patience {
    pub fn of_a_list() -> Self {
        Self {
            find: Duration::from_secs(6),
            check: Duration::from_secs(4),
            quiet: Duration::from_secs(4),
            pause: Duration::from_millis(60),
            still: Some(Duration::from_secs(2)),
        }
    }
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            find: Duration::from_secs(12),
            check: Duration::from_secs(6),
            quiet: Duration::from_secs(8),
            pause: Duration::from_millis(250),
            still: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Stillness {
    since: Option<(u64, Instant)>,
}

fn is_busy(page: &Node) -> bool {
    BUSY.iter().any(|busy| page.role.contains(busy)) || page.children.iter().any(is_busy)
}

impl Stillness {
    pub(crate) fn lasts(&mut self, page: &Node) -> Duration {
        let now = Instant::now();
        let print = fingerprint(page);
        let known = self.since.filter(|(known, _)| *known == print);
        let since = known
            .filter(|_| !is_busy(page))
            .map_or(now, |(_, since)| since);
        self.since = Some((print, since));
        now.duration_since(since)
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    const PAUSE: Duration = Duration::from_millis(5);

    fn page(role: &str, name: &str) -> Node {
        Node {
            role: role.to_owned(),
            name: name.to_owned(),
            ..Node::default()
        }
    }

    #[test]
    fn a_screen_is_still_as_long_as_nothing_on_it_changes_and_nothing_loads() {
        let mut stillness = Stillness::default();
        let mut lasts = |page: &Node| {
            thread::sleep(PAUSE);
            stillness.lasts(page)
        };
        let settings = page("page", "Settings");
        assert_eq!(lasts(&settings), Duration::ZERO);
        assert!(lasts(&settings) >= PAUSE);
        assert!(lasts(&settings) >= PAUSE * 2);
        assert_eq!(lasts(&page("page", "General")), Duration::ZERO);
        let loading = Node {
            children: vec![page("progressbar", "")],
            ..settings
        };
        lasts(&loading);
        assert_eq!(lasts(&loading), Duration::ZERO);
    }
}
