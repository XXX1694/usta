use std::io;
use std::path::Path;

use crate::drafts::{Drafts, Left};
use crate::kept::{Kept, Torn};

#[derive(Debug)]
pub struct AtStart {
    pub torn: Vec<Torn>,
    pub left: Vec<Left>,
}

pub fn at_start(
    kept: &Kept,
    drafts: &Drafts,
    into_the_bin: impl Fn(&Path) -> io::Result<()>,
) -> AtStart {
    let torn = kept.after_a_crash();
    kept.tidy();
    drafts.tidy(into_the_bin);
    AtStart {
        torn,
        left: drafts.left(),
    }
}
