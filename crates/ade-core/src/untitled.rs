use ade_words as say;

use crate::session::TaskSession;

pub const UNTITLED: &str = "New session";

impl TaskSession {
    pub fn shown_title(&self) -> &str {
        let has_no_name = self.given_title.is_none() && self.title == UNTITLED;
        match has_no_name {
            true => say::labels::a_new_session(),
            false => &self.title,
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn a_session_without_a_name_is_called_in_the_tongue_of_the_window() {
        let mut session = TaskSession::new(UNTITLED, "", "/work/harbor");
        assert_eq!(session.shown_title(), UNTITLED);
        let russian =
            |session: &TaskSession| said_in(Tongue::Russian, || session.shown_title().to_owned());
        assert_eq!(russian(&session), "Новая сессия");
        assert_eq!(session.title, UNTITLED, "what is kept does not change");
        session.given_title = Some(UNTITLED.to_owned());
        assert_eq!(russian(&session), UNTITLED);
        assert_eq!(russian(&TaskSession::new("Кеш", "", "/work/harbor")), "Кеш");
    }
}
