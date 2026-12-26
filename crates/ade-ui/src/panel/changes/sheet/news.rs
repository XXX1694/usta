use ade_core::forge::{Pr, Proven, Stands};
use ade_words as say;

use super::super::next::{Foot, Next};
use crate::forge::PrStep;

pub(super) fn news_of(pr: &Pr) -> Option<String> {
    Some(match pr.stands() {
        Stands::Conflicts => say::pr::news_conflicts(&pr.base),
        Stands::Failed(checks) => match checks.as_slice() {
            [check] => say::pr::news_one_failed(check),
            many => say::pr::news_failed(many.len()),
        },
        Stands::ChangesAsked(people) => match people.as_slice() {
            [who] => say::pr::news_one_asks(who),
            _ => say::pr::news_changes_asked().to_owned(),
        },
        Stands::Checking { .. } => say::pr::news_checking().to_owned(),
        Stands::Ready {
            proven: Proven::All,
            ..
        } => say::pr::news_passed().to_owned(),
        _ => return None,
    })
}

pub(in crate::panel::changes) fn tells_it_all(pr: &Pr, foot: &Foot) -> bool {
    let is_fixed = foot.next == Some(Next::Pr(PrStep::StopFixing));
    let is_old = foot.pr.as_ref().is_some_and(|line| line.is_dim());
    news_of(pr).is_some() && !is_fixed && !is_old
}
