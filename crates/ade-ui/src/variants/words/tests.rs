use std::collections::HashMap;

use ade_core::forecast::{Ground, NotKnown, OfAWindow, Span};
use ade_core::{ModelChoice, time};
use ade_words::{Tongue, said_in};

use super::*;

fn knows(low: f64, high: f64, used: u8) -> Forecast {
    Forecast {
        dollars: Some(Span { low: 3.3, high: 6. }),
        windows: vec![OfAWindow {
            window: PlanWindow::FiveHour,
            percent: Some(Span { low, high }),
            used: Some(used),
        }],
        not_known: Vec::new(),
        is_from_everywhere: false,
        pays_by_key: false,
        reserve: 20,
    }
}

fn both(told: &Forecast) -> [String; 2] {
    [Tongue::English, Tongue::Russian].map(|tongue| said_in(tongue, || forecast(told).text))
}

#[test]
fn what_it_takes_is_said_as_the_drawing_says_it() {
    assert_eq!(
        both(&knows(4.4, 8., 34)),
        [
            "About 4–8% of the 5-hour limit. Used now: 34%.",
            "Примерно 4–8\u{a0}% пятичасового лимита. Сейчас занято 34\u{a0}%.",
        ]
    );
    let near = knows(39.6, 52., 34);
    assert!(forecast(&near).is_near);
    assert_eq!(both(&near)[0], "About 39–52%, may reach your 20%.");
    let mut one_less = knows(3., 5., 34);
    one_less.not_known.push(NotKnown {
        no: 3,
        model: ModelChoice::Fable,
        finished: 0,
    });
    let expected = "About 3–5% of the 5-hour limit. Used now: 34%. \
        Without variant 3, Fable is not known yet.";
    assert_eq!(both(&one_less)[0], expected);
    let by_key = Forecast {
        pays_by_key: true,
        ..knows(0., 0., 0)
    };
    assert_eq!(both(&by_key), ["About $3–6.", "Примерно 3–6\u{a0}$."]);
}

#[test]
fn what_is_not_known_is_said_so() {
    let ground = Ground {
        prices: &HashMap::new(),
        steps: &[],
        seen: &[],
        pays_by_key: false,
        reserve: 20,
        now: time::now(),
    };
    let told = Forecast::of(&[ModelChoice::Opus; 2], &ground);
    assert_eq!(
        both(&told),
        [
            "Not known yet: 0 finished tasks on Opus, 5 are needed.",
            "Пока не знаем: на Opus закончено 0 задач, нужно 5.",
        ]
    );
    assert!(!forecast(&told).is_near);
}

#[test]
fn nothing_that_was_not_checked_says_that_it_passed() {
    for silent in [
        VariantChecks::NotYet,
        VariantChecks::NoneChosen,
        VariantChecks::NoneApproved,
        VariantChecks::BaseNotKnown,
        VariantChecks::FolderGone,
        VariantChecks::Ran(Vec::new()),
    ] {
        let (passed, text) = checks(&silent);
        assert_eq!(passed, None);
        assert!(!text.contains("passed"), "{text}");
    }
    let check = |name: &str, passed| VariantCheck {
        name: name.to_owned(),
        passed,
        how: String::new(),
    };
    let ran = VariantChecks::Ran(vec![check("tests", true), check("analyze", true)]);
    let passed = (Some(true), "tests, analyze passed".to_owned());
    assert_eq!(checks(&ran), passed);
    let ran = VariantChecks::Ran(vec![check("tests", true), check("analyze", false)]);
    assert_eq!(checks(&ran), (Some(false), "analyze failed".to_owned()));
}

#[test]
fn every_way_a_picture_or_a_copy_can_fail_has_words_of_its_own() {
    let whys = [
        NoPicture::ServerDidNotStart("port 42020 is taken".to_owned()),
        NoPicture::ServerDidNotStart(String::new()),
        NoPicture::AsksToSignIn,
        NoPicture::NoDevCommand,
        NoPicture::ScreensDidNotChange,
        NoPicture::SnapInPreview,
        NoPicture::NoBrowser,
        NoPicture::PageDidNotOpen("net::ERR".to_owned()),
        NoPicture::BaseNotKnown,
        NoPicture::FolderGone,
    ];
    let mut told: Vec<String> = whys.iter().map(no_picture).collect();
    let stays = [
        WhyStays::Changed,
        WhyStays::NotSaved("notes.mov".to_owned()),
        WhyStays::OwnFiles(vec!["notes.db".to_owned()]),
        WhyStays::LooseCommits,
        WhyStays::Failed("disk".to_owned()),
    ];
    told.extend(stays.iter().map(|why| why_it_stays(2, why)));
    let all = told.len();
    assert!(told.iter().all(|text| !text.is_empty()));
    told.sort();
    told.dedup();
    assert_eq!(told.len(), all);
}
