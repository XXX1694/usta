mod before;
mod linked;
mod refusal;
mod settings;
mod sign;

pub use before::{LEAST, known_before};
pub use linked::linked_since;
pub use refusal::{asks_for_consent, refusal, said_by_claude};
pub use settings::turned_off_in;
pub(crate) use sign::{as_a_link, as_a_sign};
