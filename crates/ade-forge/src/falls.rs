use ade_core::forge::{Fell, Pr};
use ade_core::given::{self, Cleaned};
use ade_core::lack::Lack;
use ade_core::veil::Values;

use crate::asks::Label;
use crate::cut::cut;
use crate::door::Door;

const NEAR: usize = 1;
const MOST_LOGS: usize = 3;

#[derive(Clone, Debug)]
pub struct Fall {
    pub fell: Fell,
    pub label: Label,
    pub log: Cleaned,
}

pub fn falls_of(door: &dyn Door, pr: &Pr, values: &Values) -> Result<Vec<Fall>, Lack> {
    let mut falls = Vec::new();
    let failed = pr.failed().filter_map(|check| Some((check, check.job?)));
    for (check, job) in failed.take(MOST_LOGS) {
        let log = door.log(&pr.id, job)?;
        let Some(found) = cut(&String::from_utf8_lossy(&log), NEAR) else {
            continue;
        };
        let log = given::log(&found.text, values);
        let label = Label::of_a_check(&pr.id, &pr.head, &check.name, &log.text);
        let fell = Fell::of(check, &log.text);
        falls.extend(fell.map(|fell| Fall { fell, label, log }));
    }
    Ok(falls)
}
