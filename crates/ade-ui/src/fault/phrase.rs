use std::fmt;
use std::sync::Arc;

use ade_words::{Tongue, said_in};

#[derive(Clone)]
pub(crate) struct Phrase(Arc<dyn Fn() -> String + Send + Sync>);

impl Phrase {
    pub(crate) fn say(&self) -> String {
        (self.0)()
    }

    fn in_english(&self) -> String {
        said_in(Tongue::English, || self.say())
    }
}

impl fmt::Debug for Phrase {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.in_english().fmt(out)
    }
}

impl PartialEq for Phrase {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.in_english() == other.in_english()
    }
}

pub(crate) trait Phrased {
    fn phrase(self) -> Phrase;
}

impl Phrased for Phrase {
    fn phrase(self) -> Phrase {
        self
    }
}

impl Phrased for &'static str {
    fn phrase(self) -> Phrase {
        (move || self).phrase()
    }
}

impl<F, T> Phrased for F
where
    F: Fn() -> T + Send + Sync + 'static,
    T: Into<String>,
{
    fn phrase(self) -> Phrase {
        Phrase(Arc::new(move || self().into()))
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{self as say, here};

    use super::*;

    #[test]
    fn a_phrase_is_said_in_the_tongue_of_the_moment() {
        let disk = "Archive".to_owned();
        let phrase = (move || say::fault::disk_not_connected(&disk)).phrase();
        let same = "The disk Archive is not connected".phrase();
        assert_eq!(phrase.say(), "The disk Archive is not connected");
        let _here = here(Tongue::Russian);
        assert_eq!(phrase.say(), "Диск Archive не подключён");
        assert_eq!(phrase, same);
        assert_ne!(phrase, "Another disk".phrase());
    }
}
