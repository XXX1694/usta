use ade_core::goal::GoalEnd;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalNews {
    Set,
    GoesOn,
    Ended(GoalEnd),
}
