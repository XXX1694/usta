use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::{Area, Place};
use ade_mcp::{Act, Caller, Deed, News};

use super::super::crew::Crew;
use super::super::marks::Mark;
use super::super::pace::Next;
use super::super::track::Shown;
use super::MS;

pub(super) struct Play {
    pub(super) crew: Crew,
    pub(super) now: Instant,
    next: u64,
    calm: bool,
}

pub(super) fn area(x: f32, y: f32) -> Area {
    Area {
        left: x - 0.2,
        top: y - 0.03,
        width: 0.4,
        height: 0.06,
    }
}

pub(super) fn agent(name: Option<&str>) -> Caller {
    Caller {
        agent: name.map(str::to_owned),
        kind: name.map(|_| "qa".to_owned()),
    }
}

impl Play {
    pub(super) fn new(calm: bool) -> Self {
        Self {
            crew: Crew::default(),
            now: Instant::now(),
            next: 0,
            calm,
        }
    }

    pub(super) fn act(
        &mut self,
        by: Option<&str>,
        deed: Deed,
        at: Option<Area>,
        words: &str,
    ) -> u64 {
        self.began(by, true, deed, at, words)
    }

    pub(super) fn began(
        &mut self,
        by: Option<&str>,
        proven: bool,
        deed: Deed,
        area: Option<Area>,
        words: &str,
    ) -> u64 {
        self.next += 1;
        self.hear(News::Began(Arc::new(Act {
            id: self.next,
            screen: "phone".to_owned(),
            by: agent(by),
            proven,
            deed,
            area,
            words: words.to_owned(),
            named: words.split_once(' ').map(|(_, named)| named.to_owned()),
        })));
        self.next
    }

    pub(super) fn hear(&mut self, news: News) {
        self.crew.hear(news, self.now, self.calm);
    }

    pub(super) fn after(&mut self, pause: Duration) -> Vec<Shown> {
        self.now += pause;
        self.crew.look(self.now, self.calm).0
    }

    pub(super) fn next(&mut self) -> Next {
        self.crew.look(self.now, self.calm).1
    }

    pub(super) fn until_rest(&mut self) -> usize {
        let mut frames = 0;
        while self.next() == Next::Frame {
            self.after(MS * 16);
            frames += 1;
            assert!(frames < 200, "it never comes to rest");
        }
        frames
    }
}

pub(super) fn presses(shown: &Shown) -> usize {
    let press = |(mark, _): &&(Mark, f32)| matches!(mark, Mark::Press { .. });
    shown.marks.iter().filter(press).count()
}

pub(super) fn near(one: Place, other: Place) -> bool {
    (one.x - other.x).abs() < 1e-3 && (one.y - other.y).abs() < 1e-3
}
