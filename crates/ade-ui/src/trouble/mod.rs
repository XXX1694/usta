mod acts;
pub(crate) mod guests;
pub mod report;
pub(crate) mod when;
mod words;

pub use acts::{Act, Acts, Case, acts};
pub use when::{countdown, reset_time};
pub use words::{Told, line, told, told_of};

pub const GO_ON: &str = "continue";
