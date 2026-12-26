use super::*;

#[test]
fn checks_are_told_once_and_the_pr_speaks_for_them() {
    let both = |stand, stands, tells_checks| {
        let facts = in_the_chat(|chat| {
            chat.checks = Some(Checks {
                stand,
                sentence: None,
                line: None,
            });
            chat.pr = Some(Pr {
                name: "PR 42".to_owned(),
                line: "PR 42: checks passed".to_owned(),
                tip: String::new(),
                stands,
                tells_checks,
            });
        });
        let [cell, _] = said(&facts, What::Checks);
        cell.is_some()
    };
    let fell = Checked::Failed(1);
    for stand in [Checked::Unknown, Checked::Passed, Checked::Going] {
        assert!(!both(stand, Fares::Ready, true), "{stand:?}");
        assert!(both(stand, Fares::Calm, false), "a PR without checks");
    }
    assert!(!both(fell, Fares::Broken, true), "a fall is told once");
    assert!(both(fell, Fares::Ready, true), "and is never hidden");
}

#[test]
fn a_pr_that_goes_by_itself_leaves_and_a_broken_one_keeps_its_name() {
    let pr = |stands, line: &str| {
        in_the_chat(|chat| {
            chat.pr = Some(Pr {
                name: "PR 42".to_owned(),
                line: line.to_owned(),
                tip: line.to_owned(),
                stands,
                tells_checks: false,
            });
        })
    };
    let [calm, _] = said(&pr(Fares::Calm, "PR 42, checks: 3 of 7"), What::Pr).map(Option::unwrap);
    assert_eq!(calm.goes, Some(Turn::CalmPr));
    let [broken, _] =
        said(&pr(Fares::Broken, "PR 42: 1 check failed"), What::Pr).map(Option::unwrap);
    assert_eq!(broken.runs[0].sign, Some(Sign::Failed));
    let (turn, runs) = broken.shorter.unwrap();
    assert_eq!((turn, runs[0].text.as_str()), (Turn::WordsOfThePr, "PR 42"));
    assert_eq!(runs[0].sign, Some(Sign::Failed));
}
