use std::time::Instant;

use ade_core::{QueueDo, VariantGroup, VariantsDo, VariantsDraft};

use super::{PATIENCE, Yard};

impl Yard {
    pub async fn tries(&mut self, draft: VariantsDraft) -> VariantGroup {
        let text = draft.text.clone();
        self.asks(QueueDo::Variants(VariantsDo::Add(Box::new(draft))))
            .await;
        self.until_ways("the group to be there", |group| group.text == text)
            .await
    }

    pub fn ways_told(&self) -> &[VariantGroup] {
        &self.ways
    }

    pub async fn until_ways(
        &mut self,
        what: &str,
        is_so: impl Fn(&VariantGroup) -> bool,
    ) -> VariantGroup {
        let begun = Instant::now();
        loop {
            if let Some(found) = self.ways.last().filter(|group| is_so(group)) {
                return found.clone();
            }
            let is_late = begun.elapsed() >= PATIENCE;
            let last = self.ways.last();
            assert!(!is_late, "{what}: {last:#?}\n{}", self.how_it_stands());
            self.hears().await;
        }
    }
}
