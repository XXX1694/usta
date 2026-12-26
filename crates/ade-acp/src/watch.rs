use std::collections::{HashMap, HashSet};

use crate::allow::What;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Seen {
    Fine,
    Unasked,
    Another { asked: What, ran: What },
}

#[derive(Default)]
pub(crate) struct Watch {
    allowed: HashMap<String, Vec<What>>,
    ours: HashSet<String>,
    noticed: HashSet<String>,
    pub(crate) is_alarmed: bool,
}

impl Watch {
    pub(crate) fn is_allowed(&mut self, call: &str, what: Vec<What>) {
        self.allowed.insert(call.to_owned(), what);
    }

    pub(crate) fn was_done_by_us(&mut self, what: &What) {
        self.ours.insert(what.told());
    }

    pub(crate) fn was_allowed(&self, call: &str) -> bool {
        self.allowed.contains_key(call)
    }

    pub(crate) fn looks(&mut self, call: &str, now: &[What], acts: bool, lasting: &[What]) -> Seen {
        if self.noticed.contains(call) {
            return Seen::Fine;
        }
        let seen = match self.allowed.get(call) {
            Some(asked) if !asked.is_empty() => {
                let other = now.iter().find(|what| !asked.contains(what));
                other.map_or(Seen::Fine, |ran| Seen::Another {
                    asked: asked[0].clone(),
                    ran: ran.clone(),
                })
            }
            Some(_) if now.is_empty() => Seen::Fine,
            None if !acts => Seen::Fine,
            _ => {
                let is_known =
                    |what: &What| self.ours.contains(&what.told()) || lasting.contains(what);
                match !now.is_empty() && now.iter().all(is_known) {
                    true => Seen::Fine,
                    false => Seen::Unasked,
                }
            }
        };
        if seen != Seen::Fine {
            self.noticed.insert(call.to_owned());
        }
        seen
    }

    pub(crate) fn turn_is_over(&mut self) {
        self.allowed.clear();
        self.ours.clear();
        self.noticed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(command: &str) -> What {
        What::Command(command.to_owned())
    }

    #[test]
    fn what_was_allowed_is_fine_and_something_else_is_told_once() {
        let mut watch = Watch::default();
        watch.is_allowed("a", vec![runs("make test")]);
        assert_eq!(
            watch.looks("a", &[runs("make test")], true, &[]),
            Seen::Fine
        );
        let other = watch.looks("a", &[runs("make ship")], true, &[]);
        assert_eq!(
            other,
            Seen::Another {
                asked: runs("make test"),
                ran: runs("make ship"),
            }
        );
        assert_eq!(
            watch.looks("a", &[runs("make ship")], true, &[]),
            Seen::Fine
        );
    }

    #[test]
    fn a_deed_nobody_asked_about_is_noticed_unless_it_went_through_us() {
        let mut watch = Watch::default();
        let lasting = [runs("make lint")];
        watch.was_done_by_us(&runs("make test"));
        for known in ["make test", "make lint"] {
            assert_eq!(
                watch.looks(known, &[runs(known)], true, &lasting),
                Seen::Fine
            );
        }
        assert_eq!(
            watch.looks("b", &[runs("make")], true, &lasting),
            Seen::Unasked
        );
        assert_eq!(watch.looks("c", &[], true, &lasting), Seen::Unasked);
        assert_eq!(watch.looks("d", &[], false, &lasting), Seen::Fine);
    }

    #[test]
    fn a_yes_to_who_did_not_say_what_covers_nothing_that_comes_to_light() {
        let mut watch = Watch::default();
        watch.is_allowed("a", Vec::new());
        assert_eq!(watch.looks("a", &[], true, &[]), Seen::Fine);
        assert_eq!(watch.looks("a", &[runs("make")], true, &[]), Seen::Unasked);
    }
}
