mod ask;
mod course;
mod draft;
mod group;
mod kept;
mod proof;
mod touched;

#[cfg(test)]
mod tests;

pub use ask::VariantsDo;
pub use course::Course;
pub use draft::{
    FEWEST_VARIANTS, LEAST_SPACE, LONGEST_HINT, MOST_VARIANTS, VariantDraft, VariantsDraft,
};
pub use group::{Begins, GroupHeld, GroupState, Judging, Variant, VariantGroup, WhatIsJudged};
pub use kept::{COMES_BACK_FOR, Folder, Kept, LIES_FOR, WhyStays};
pub use proof::{
    NoPicture, Size, VariantCheck, VariantChecks, VariantPicture, VariantProof, first_words,
};
pub use touched::Touched;
