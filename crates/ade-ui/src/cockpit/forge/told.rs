use ade_core::forge::PrId;
use ade_forge::Place;

pub(super) struct Told {
    pub(super) place: Option<Place>,
    pub(super) head: Option<String>,
    pub(super) ahead: u32,
    pub(super) named: Option<PrId>,
}

impl Told {
    pub(super) fn is_a_push_after(&self, before: Option<&Self>) -> bool {
        let is_sent = self.ahead == 0 && self.place.as_ref().is_some_and(|it| it.is_pushed);
        let has_moved = |before: &Self| {
            let is_here = before.place == self.place && before.head.is_some();
            before.ahead > 0 || is_here && before.head != self.head
        };
        is_sent && before.is_some_and(has_moved)
    }
}

#[cfg(test)]
mod tests {
    use ade_core::forge::Repo;

    use super::*;

    fn told(head: &str, ahead: u32, is_pushed: bool) -> Told {
        let place = Place {
            repo: Repo::at("git@github.com:harbor/app.git").unwrap(),
            branch: "feature/uneven-splits".to_owned(),
            root: "/work/harbor".into(),
            is_pushed,
        };
        Told {
            place: Some(place),
            head: Some(head.to_owned()),
            ahead,
            named: None,
        }
    }

    #[test]
    fn a_push_is_seen_whether_the_commit_was_seen_before_it_or_not() {
        let sent = told("b", 0, true);
        assert!(sent.is_a_push_after(Some(&told("b", 1, true))));
        assert!(
            sent.is_a_push_after(Some(&told("a", 0, true))),
            "a commit and a push in one command"
        );
        assert!(!sent.is_a_push_after(Some(&told("b", 0, true))));
        assert!(!sent.is_a_push_after(None), "Usta has only begun to look");
        assert!(!told("b", 1, true).is_a_push_after(Some(&told("a", 0, true))));
        assert!(!told("b", 0, false).is_a_push_after(Some(&told("a", 0, false))));
    }
}
