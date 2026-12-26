use ade_core::forge::PrId;
use ade_forge::asks::{harmless, short};
use ade_words as say;

use super::name_of;

const LINE: &str = "\n";

pub(crate) fn to_fix_the_check(pr: &PrId, head: &str, check: &str) -> String {
    [
        say::pr::fix_the_check(harmless(check)),
        say::pr::it_failed_on(name_of(pr), short(head)),
    ]
    .join(LINE)
}

pub(crate) fn to_answer_the_comments(pr: &PrId, is_one: bool) -> String {
    match is_one {
        true => say::pr::answer_the_comment(name_of(pr)),
        false => say::pr::answer_the_comments(name_of(pr)),
    }
}

pub(crate) fn about_conflicts(pr: &PrId, base: &str) -> String {
    [
        say::pr::settle_the_conflicts(name_of(pr), base),
        say::pr::how_to_settle_them(base),
    ]
    .join(LINE)
}
