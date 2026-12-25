use std::time::Instant;

use gpui_kit::{AnyElement, App, ElementId, Window};

use crate::motion::{Reveal, now};
use crate::tokens::motion::OPENS;

const AT_ONCE: usize = 3;

#[derive(Default)]
pub(super) struct Came(Vec<(u64, Instant)>);

impl Came {
    pub(super) fn sees(&mut self, before: &[u64], names: &[u64], now: Instant) {
        let is_new = |name: &&u64| !before.contains(name);
        let new: Vec<u64> = names.iter().filter(is_new).copied().collect();
        self.0
            .retain(|(_, at)| now.saturating_duration_since(*at) < OPENS);
        if !before.is_empty() && new.len() <= AT_ONCE {
            self.0.extend(new.into_iter().map(|name| (name, now)));
        }
    }

    pub(super) fn forget(&mut self) {
        self.0.clear();
    }

    pub(super) fn passed(&self, name: u64, now: Instant) -> u128 {
        let came = self.0.iter().find(|(known, _)| *known == name);
        let passed = came.map(|(_, at)| now.saturating_duration_since(*at));
        passed.map_or(0, |passed| 1 + passed.min(OPENS).as_millis())
    }

    pub(super) fn opens(
        &self,
        name: Option<&u64>,
        file: AnyElement,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let came = self.0.iter().find(|(known, _)| Some(known) == name);
        let still = came.filter(|(_, at)| now(cx).saturating_duration_since(*at) < OPENS);
        let Some((name, since)) = still.filter(|_| !cx.reduce_motion()) else {
            return file;
        };
        let id = ElementId::from(("came", *name));
        Reveal::new(&id, true, Some(*since), window, cx).wrap(file)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_few_files_open_their_place_and_many_are_simply_there() {
        let begun = Instant::now();
        let mut came = Came::default();
        came.sees(&[], &[1], begun);
        assert!(came.0.is_empty(), "the first one has the page for itself");
        came.sees(&[1], &[1, 2, 3], begun);
        assert_eq!(came.0.len(), 2);
        came.sees(&[1, 2, 3], &[1, 2, 3, 4, 5, 6, 7], begun);
        assert_eq!(came.0.len(), 2, "four at once do not queue");
        let half = begun + OPENS / 2;
        assert_ne!(came.passed(2, begun), came.passed(2, half));
        let over = begun + OPENS + Duration::from_millis(1);
        came.sees(&[1, 2, 3], &[1, 2, 3], over);
        assert!(came.0.is_empty());
        assert_eq!(came.passed(2, half), 0, "it is measured once more");
    }
}
