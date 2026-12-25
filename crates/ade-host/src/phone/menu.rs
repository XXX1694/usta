use ade_terminal::reading::Reading;

const ANSWERED_AFTER: u8 = 4;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Menu {
    looks_without: u8,
}

impl Menu {
    pub(super) fn is_answered(&mut self, reading: Reading) -> bool {
        match reading {
            Reading::Asks => self.looks_without = 0,
            Reading::Rests => self.looks_without += 1,
            Reading::Unclear => {}
        }
        self.looks_without >= ANSWERED_AFTER
    }
}
