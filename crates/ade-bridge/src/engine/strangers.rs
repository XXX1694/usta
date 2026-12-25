use ade_core::strangers::Strangers;
use ade_core::wish::Wish;
use serde_json::Value;

use super::Live;
use crate::describe::wants;
use crate::foreign::{brought, does_more_than_read};

impl Live {
    pub(super) fn meets(&mut self, others: &Strangers) {
        self.session.strangers.get_or_insert_default().meet(others);
    }

    pub(super) fn reads_what_others_wrote(&mut self, tool: &str, input: &Value) {
        if let Some(others) = brought(tool, input) {
            self.meets(&others);
        }
    }

    pub(super) fn trusts_the_text(&mut self) {
        if let Some(strangers) = &mut self.session.strangers {
            strangers.trust();
        }
    }

    pub(super) fn wish_for(&self, tool: &str, input: &Value, replaces: bool) -> Wish {
        let place = self.place();
        let wish = wants(tool, input, replaces, place);
        let strangers = self.session.strangers.as_ref();
        let strangers = strangers.filter(|strangers| strangers.are_watched());
        match strangers.filter(|_| does_more_than_read(tool, input, place)) {
            Some(strangers) => wish.beside(strangers.clone()),
            None => wish,
        }
    }
}
