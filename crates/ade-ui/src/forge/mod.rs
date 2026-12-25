use std::path::PathBuf;

use ade_forge::OnThisMac;

mod asks;
mod line;
mod sign;

pub(crate) use asks::about_conflicts;
pub(crate) use line::{PrLine, PrOther, PrStep};
pub(crate) use sign::sign;

pub(crate) fn doors_of_this_mac(shell: impl Into<PathBuf>) -> OnThisMac {
    OnThisMac::new(shell, ade_git::is_in_the_history)
}
