use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Waits,
    Goes,
    Closed,
}

#[derive(Clone, Debug, Default)]
pub(super) struct WayBack(Arc<watch::Sender<Stage>>);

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

    pub(super) fn ends(&self) {
        self.0.send_replace(Stage::Closed);
    }

    pub(super) fn is_open(&self) -> bool {
        *self.0.borrow() != Stage::Closed
    }
}

pub(super) async fn closes(ways: &[WayBack], within: Duration) -> bool {
    let all = async {
        for way in ways {
            if !way.turns(Stage::Closed) {
                let mut stage = way.0.subscribe();
                let _ = stage.wait_for(|stage| *stage == Stage::Closed).await;
            }
        }
    };
    tokio::time::timeout(within, all).await.is_ok()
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
}
