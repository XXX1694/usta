use super::*;
use crate::bar::cell::Run;
use crate::release::Offered;

#[test]
fn a_new_version_is_a_bright_verb() {
    let facts = Facts {
        version: "0.7.0".to_owned(),
        offered: Some(Offered {
            lead: None,
            text: "Update to 0.7.1".to_owned(),
            shorter: Some("Update".to_owned()),
            spoken: "Usta 0.7.1, New version".to_owned(),
            why: None,
        }),
        ..Facts::default()
    };
    let [cell, _] = said(&facts, What::Version).map(Option::unwrap);
    assert!(cell.runs[0].is_bright);
    assert_eq!(cell.runs[0].sign, Some(Sign::Feather));
    assert_eq!(cell.shorter.unwrap().0, Turn::LongWords);
}

#[test]
fn a_version_that_is_ready_says_so_before_its_verb() {
    let facts = Facts {
        version: "0.8.0".to_owned(),
        offered: Some(Offered {
            lead: Some("Usta 0.9 is ready".to_owned()),
            text: "Restart".to_owned(),
            shorter: Some("Restart".to_owned()),
            spoken: "Usta 0.9 is ready".to_owned(),
            why: None,
        }),
        ..Facts::default()
    };
    let [cell, _] = said(&facts, What::Version).map(Option::unwrap);
    assert_eq!(cell.shown(), "Usta 0.9 is ready Restart");
    let looks = |run: &Run| (run.sign, run.is_bright);
    let looks: Vec<_> = cell.runs.iter().map(looks).collect();
    assert_eq!(looks, [(Some(Sign::Feather), false), (None, true)]);
    let (_, shorter) = cell.shorter.unwrap();
    assert_eq!(shorter, [Run::bright("Restart").signed(Sign::Feather)]);
}
