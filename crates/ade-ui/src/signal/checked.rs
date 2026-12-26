use ade_core::TaskSession;

use super::{Around, Files};
use crate::evidence::{Checked, Judged};

pub(super) fn touched_nothing(around: &Around) -> bool {
    around.turn.files == Files::Untouched && !around.holds_its_work
}

pub(crate) fn judged(around: &Around) -> Option<&Judged> {
    let is_about_this = around.is_proven_anew || !touched_nothing(around);
    around.judged.as_deref().filter(|_| is_about_this)
}

pub(super) fn checked(session: &TaskSession, around: &Around) -> Option<Checked> {
    let judged = judged(around);
    let checked = Checked::of(session, judged, around.pass_is_over);
    checked.filter(|checked| {
        let says_nothing = *checked == Checked::Unknown && judged.is_none();
        !(says_nothing && touched_nothing(around))
    })
}

pub(super) fn was_checked_before(around: &Around) -> bool {
    touched_nothing(around) && around.turn.passed.is_empty() && judged(around).is_none()
}

pub(crate) fn came_of_the_turn(session: &TaskSession, around: &Around) -> Option<Checked> {
    let is_of_the_turn =
        |checked: &Checked| *checked != Checked::Passed || !was_checked_before(around);
    checked(session, around).filter(is_of_the_turn)
}
