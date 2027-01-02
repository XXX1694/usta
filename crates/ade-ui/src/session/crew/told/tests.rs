use ade_words::{Tongue, here};

use super::*;

fn crew(standings: &[(&str, Standing)]) -> Vec<Named> {
    let named = standings.iter();
    named
        .map(|(name, standing)| ((*name).to_owned(), *standing))
        .collect()
}

fn whole(standings: &[(&str, Standing)], form: Form) -> String {
    let Head {
        bright,
        quiet,
        failed,
    } = head(&crew(standings), form);
    let parts = [Some(bright), Some(quiet), failed].into_iter().flatten();
    parts
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" | ")
}

#[test]
fn whoever_works_is_named_and_the_word_never_goes() {
    use Standing::*;
    let three = [
        ("Builder 1", Works),
        ("Builder 2", Starts),
        ("Reviewer", Works),
    ];
    let one_done = [("Builder 1", Works), ("Builder 2", Works), ("Tester", Done)];
    let asks = [
        ("Builder 1", Done),
        ("Builder 2", AsksYou),
        ("Builder 3", Works),
        ("Tester", Works),
    ];
    let mut many: Vec<(&str, Standing)> = vec![("Builder 1", Works), ("Builder 2", Works)];
    many.extend([("Explorer", Works); 5]);
    many.extend([("Tester", Done); 3]);
    let failed = [("Builder 1", Works), ("Tester", Failed)];
    for (crew, english, russian) in [
        (
            &three[..],
            "Builder 1, Builder 2, Reviewer | at work",
            "Builder 1, Builder 2, Reviewer | работают",
        ),
        (
            &one_done,
            "Builder 1, Builder 2 | at work, 1 done",
            "Builder 1, Builder 2 | работают, 1 закончил",
        ),
        (
            &asks,
            "Builder 2 | needs you. Builder 3, Tester at work, 1 done",
            "Builder 2 | ждёт вас. Builder 3, Tester работают, 1 закончил",
        ),
        (
            &many,
            "Builder 1, Builder 2 and 5 more | at work, 3 done",
            "Builder 1, Builder 2 и ещё 5 | работают, 3 закончили",
        ),
        (
            &failed,
            "Builder 1 | at work | Tester failed",
            "Builder 1 | работает | Tester не справился",
        ),
    ] {
        for (tongue, wanted) in [(Tongue::English, english), (Tongue::Russian, russian)] {
            let _here = here(tongue);
            assert_eq!(whole(crew, Form::Whole), wanted);
        }
    }
}

#[test]
fn what_is_over_is_told_by_its_end() {
    use Standing::*;
    let done = [("Builder", Done), ("Tester", Done), ("Reviewer", Done)];
    assert_eq!(whole(&done, Form::Whole), "3 agents | done");
    let _here = here(Tongue::Russian);
    assert_eq!(whole(&done, Form::Whole), "3 агента | закончили");
    drop(_here);
    let mixed = [("Builder", Done), ("Tester", Failed), ("Reviewer", Stopped)];
    assert_eq!(
        whole(&mixed, Form::Whole),
        "3 agents | 1 done, 1 stopped | Tester failed"
    );
    let waits = [("Planner", Waits), ("Tester", Done)];
    assert_eq!(
        whole(&waits, Form::Whole),
        "Planner | waits for other agents, 1 done"
    );
}

#[test]
fn a_narrow_line_counts_before_it_leaves_anybody_out() {
    use Standing::*;
    let crew = [("Builder 1", Works), ("Builder 2", Works), ("Tester", Done)];
    assert_eq!(whole(&crew, Form::Counts), "2 agents | at work, 1 done");
    assert_eq!(whole(&crew, Form::Short), "2 agents | at work");
    assert_eq!(whole(&crew, Form::Least), "2 at work");
    let failed = [("Builder 1", Works), ("Tester", Failed)];
    assert_eq!(whole(&failed, Form::Least), "1 at work | 1 failed");
    let _here = here(Tongue::Russian);
    assert_eq!(whole(&failed, Form::Least), "1 работает | 1 не справился");
    drop(_here);
    let asks = [
        ("Builder 2", AsksYou),
        ("Builder 3", Works),
        ("Tester", Works),
    ];
    for form in [Form::Counts, Form::Least] {
        assert_eq!(whole(&asks, form), "Builder 2 | needs you. 2 at work");
    }
}

#[test]
fn who_waits_for_others_is_the_first_to_be_left_out() {
    use Standing::*;
    let crew = [
        ("Planner", Waits),
        ("Builder", Works),
        ("Tester", Done),
        ("Writer", Failed),
    ];
    let told = |form| whole(&crew, form);
    assert_eq!(
        told(Form::Whole),
        "Builder | at work, 1 done, 1 waits for others | Writer failed"
    );
    assert_eq!(
        told(Form::Names),
        "Builder | at work, 1 done | Writer failed"
    );
    let _here = here(Tongue::Russian);
    assert_eq!(
        told(Form::Whole),
        "Builder | работает, 1 закончил, 1 ждёт других | Writer не справился"
    );
}

#[test]
fn the_signs_are_of_those_the_bright_words_name() {
    use Standing::*;
    for (standings, bright) in [
        (&[Done, AsksYou, Works, Waits][..], &[AsksYou][..]),
        (&[Done, Works, Starts, Waits], &[Works, Starts]),
        (&[Done, Waits, Failed], &[Waits]),
        (&[Done, Done], &[Done, Done]),
        (&[Done, Failed], &[Done, Failed]),
    ] {
        let crew: Vec<(&str, Standing)> = standings.iter().map(|it| ("Agent", *it)).collect();
        let is_bright = is_told_brightly(&self::crew(&crew));
        let shown: Vec<Standing> = standings
            .iter()
            .copied()
            .filter(|it| is_bright(*it))
            .collect();
        assert_eq!(shown, bright, "{standings:?}");
    }
}

#[test]
fn a_reader_of_the_screen_hears_everybody() {
    use Standing::*;
    let mut crowd = vec![("Explorer", Works); 6];
    crowd.push(("Tester", AsksYou));
    let told = spoken(&self::crew(&crowd));
    assert_eq!(told.matches("at work").count(), 6);
    assert!(told.ends_with("Tester needs you"), "{told}");
}

#[test]
fn the_narrowest_line_counts_who_waits_who_works_and_who_failed() {
    use Standing::*;
    let _here = here(Tongue::Russian);
    let crew = crew(&[
        ("Сборщик 2", AsksYou),
        ("Сборщик 3", Works),
        ("Тестер", Failed),
    ]);
    assert_eq!(
        whole_of(&crew, Form::Least),
        "Сборщик 2 | ждёт вас. 1 работает | 1 не справился",
        "the name of the one that failed goes first"
    );
    assert_eq!(
        whole_of(&crew, Form::Counted),
        "1 ждёт вас, 1 работает | 1 не справился"
    );
    for form in Form::FROM_THE_WIDEST {
        let told = whole_of(&crew, form);
        assert!(told.contains("работает"), "{form:?}: {told}");
    }
}

fn whole_of(crew: &[Named], form: Form) -> String {
    let head = head(crew, form);
    let parts = [Some(head.bright), Some(head.quiet), head.failed];
    let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" | ")
}
