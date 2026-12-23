mod acts;
pub mod report;
mod when;
mod words;

pub use acts::{Act, Acts, acts};
pub use when::{countdown, reset_time};
pub use words::{Told, line, told};

pub const GO_ON: &str = "continue";
