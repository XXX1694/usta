use std::collections::BTreeMap;

use ade_core::{DraftRefused, QueueAsk};
use tokio::sync::oneshot;
use uuid::Uuid;

use crate::wire::{Outfit, ToHost};

type Tell = oneshot::Sender<Result<(), DraftRefused>>;

#[derive(Default)]
pub(super) struct Queue {
    outfit: Option<Outfit>,
    asked: BTreeMap<Uuid, (QueueAsk, Tell)>,
}

impl Queue {
    pub(super) fn wears(&mut self, outfit: Outfit) -> ToHost {
        self.outfit = Some(outfit.clone());
        ToHost::Outfit(outfit)
    }

    pub(super) fn asks(&mut self, ask: QueueAsk, tell: Tell) -> ToHost {
        self.asked.insert(ask.request, (ask.clone(), tell));
        ToHost::Queue(ask)
    }

    pub(super) fn again(&self) -> Vec<ToHost> {
        let outfit = self.outfit.iter().cloned().map(ToHost::Outfit);
        let asked = self.asked.values().map(|(ask, _)| ask.clone());
        outfit.chain(asked.map(ToHost::Queue)).collect()
    }

    pub(super) fn hears(&mut self, request: Uuid, refused: Option<DraftRefused>) {
        if let Some((_, tell)) = self.asked.remove(&request) {
            let _ = tell.send(refused.map_or(Ok(()), Err));
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::QueueDo;

    use super::*;

    #[test]
    fn what_nobody_answered_is_asked_again_and_only_that() {
        let mut queue = Queue::default();
        let (tell, mut told) = oneshot::channel();
        let (first, second) = (
            QueueAsk::new(QueueDo::Pause),
            QueueAsk::new(QueueDo::Resume),
        );
        queue.asks(first.clone(), tell);
        queue.asks(second.clone(), oneshot::channel().0);
        queue.hears(first.request, Some(DraftRefused::Empty));
        assert_eq!(told.try_recv(), Ok(Err(DraftRefused::Empty)));
        assert_eq!(queue.again(), [ToHost::Queue(second)]);
    }
}
