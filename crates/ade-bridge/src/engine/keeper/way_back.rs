use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Waits,
    Goes,
    Closed,
    GaveWay,
}

impl Stage {
    fn is_over(self) -> bool {
        matches!(self, Stage::Closed | Stage::GaveWay)
    }
}

#[derive(Clone, Debug, Default)]
pub(in crate::engine) struct WayBack(Arc<watch::Sender<Stage>>);

impl WayBack {
    fn turns(&self, to: Stage) -> bool {
        self.0.send_if_modified(|stage| {
            let is_free = *stage == Stage::Waits;
            if is_free {
                *stage = to;
            }
            is_free
        })
    }

    pub(super) fn begins(&self) -> bool {
        self.turns(Stage::Goes)
    }

    fn ends(&self) {
        self.0.send_replace(Stage::Closed);
    }

    pub(super) fn ends_with(&self) -> Walk {
        Walk(self.clone())
    }

    pub(super) fn gave_way(&self) -> bool {
        *self.0.borrow() == Stage::GaveWay
    }

    pub(in crate::engine) fn is_open(&self) -> bool {
        !self.0.borrow().is_over()
    }

    #[cfg(test)]
    pub(in crate::engine) async fn goes(&self) {
        let mut stage = self.0.subscribe();
        let _ = stage.wait_for(|stage| *stage == Stage::Goes).await;
    }
}

pub(super) struct Walk(WayBack);

impl Drop for Walk {
    fn drop(&mut self) {
        self.0.ends();
    }
}

async fn all_are_over(ways: &[WayBack], within: Duration, ends_as: Stage) -> bool {
    let all = async {
        for way in ways {
            if !way.turns(ends_as) {
                let mut stage = way.0.subscribe();
                let _ = stage.wait_for(|stage| stage.is_over()).await;
            }
        }
    };
    tokio::time::timeout(within, all).await.is_ok()
}

fn none_goes(ways: &[WayBack], ends_as: Stage) -> bool {
    let still_goes = |way: &&WayBack| !way.turns(ends_as) && way.is_open();
    ways.iter().filter(still_goes).count() == 0
}

pub(super) fn close_at_once(ways: &[WayBack]) -> bool {
    none_goes(ways, Stage::Closed)
}

pub(super) fn give_way_at_once(ways: &[WayBack]) -> bool {
    none_goes(ways, Stage::GaveWay)
}

pub(super) async fn closes(ways: &[WayBack], within: Duration) -> bool {
    all_are_over(ways, within, Stage::Closed).await
}

pub(super) async fn give_way(ways: &[WayBack], within: Duration) -> bool {
    all_are_over(ways, within, Stage::GaveWay).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_way_back_that_waits_is_closed_and_one_that_goes_is_waited_for() {
        let (waits, goes) = (WayBack::default(), WayBack::default());
        assert!(goes.begins());
        let both = [waits.clone(), goes.clone()];
        assert!(!closes(&both, Duration::from_millis(10)).await);
        assert!(!waits.begins(), "nobody goes back after that");
        goes.ends();
        assert!(closes(&both, Duration::from_millis(10)).await);
        assert!(!goes.is_open());
    }

    #[tokio::test]
    async fn a_way_back_knows_that_it_gave_way_to_a_neighbour() {
        let (waits, goes) = (WayBack::default(), WayBack::default());
        assert!(goes.begins());
        let both = [waits.clone(), goes.clone()];
        assert!(!give_way(&both, Duration::from_millis(10)).await);
        assert!(waits.gave_way() && !waits.is_open() && !waits.begins());
        assert!(
            !goes.gave_way() && goes.is_open(),
            "it is not stopped half way"
        );
        goes.ends();
        assert!(give_way(&both, Duration::from_millis(10)).await);
    }

    #[test]
    fn at_once_every_way_that_waits_is_ended_and_one_that_goes_is_named() {
        let (waits, goes, later) = (WayBack::default(), WayBack::default(), WayBack::default());
        assert!(goes.begins());
        let all = [waits.clone(), goes.clone(), later.clone()];
        assert!(!give_way_at_once(&all), "one of them goes");
        assert!(waits.gave_way() && later.gave_way(), "also the one after");
        assert!(goes.is_open() && !goes.gave_way());
        goes.ends();
        assert!(give_way_at_once(&all) && close_at_once(&all));
        let own = WayBack::default();
        assert!(close_at_once(std::slice::from_ref(&own)));
        assert!(
            !own.gave_way() && !own.begins(),
            "it was closed, not given way"
        );
    }

    #[test]
    fn a_way_back_ends_with_the_walk_that_was_on_it() {
        let goes = WayBack::default();
        let walk = goes.ends_with();
        assert!(goes.begins() && goes.is_open());
        drop(walk);
        assert!(!goes.is_open() && !goes.gave_way());
    }
}
