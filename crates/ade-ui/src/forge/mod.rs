use std::path::PathBuf;

use ade_forge::OnThisMac;

mod files;
mod line;
mod mend;
mod mood;
mod sign;

pub(crate) use ade_forge::asks::{
    Label, about_conflicts, closes, name_of_the_file, quoted, text_of_an_issue, work_on,
};
pub(crate) use files::told_by_its_file;
pub(crate) use line::{PrLine, PrOther, PrStep, name_of};
pub(crate) use mend::in_short;
pub use mood::PrMood;
pub(crate) use sign::{PrSign, sign};

pub(crate) fn doors_of_this_mac(shell: impl Into<PathBuf>) -> OnThisMac {
    OnThisMac::new(shell, ade_git::is_in_the_history)
}
