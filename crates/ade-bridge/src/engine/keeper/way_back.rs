use std::sync::Arc;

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

pub(super) async fn closes(ways: &[WayBack]) {
    for way in ways {
        if !way.turns(Stage::Closed) {
            let mut stage = way.0.subscribe();
            let _ = stage.wait_for(|stage| *stage == Stage::Closed).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_way_back_that_waits_is_closed_and_one_that_goes_is_waited_for() {
        let (waits, goes) = (WayBack::default(), WayBack::default());
        assert!(goes.begins());
        let both = [waits.clone(), goes.clone()];
        let closing = tokio::spawn(async move { closes(&both).await });
        tokio::task::yield_now().await;
        assert!(!waits.begins(), "nobody goes back after that");
        assert!(!closing.is_finished());
        goes.ends();
        closing.await.unwrap();
        assert!(!goes.is_open());
    }
}
