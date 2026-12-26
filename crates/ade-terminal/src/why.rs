#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    Person,
    Answer,
    Task,
    Mend,
    Reset,
    Repair,
    Said,
}

impl Why {
    pub fn begins_a_turn_for_usta(self) -> bool {
        !matches!(self, Why::Person | Why::Answer)
    }
}
