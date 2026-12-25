use std::time::Duration;

use crate::aim::is_an_input;
use crate::compare::Seen;
use crate::outcome::{Done, Outcome};
use crate::state::{Difference, DifferenceIs, RunState};

const MOST_MISSING: usize = 3;
const TIMES_SLOWER: f64 = 3.0;
const WORTH_SAYING: Duration = Duration::from_secs(2);

struct Lane<'a> {
    at: usize,
    name: &'a str,
    platform: &'a str,
    done: Option<&'a Done>,
}

pub(crate) fn compare(
    run: &mut RunState,
    done: &[Vec<Option<Done>>],
    step: usize,
    own_targets: bool,
) {
    let mut each = run.lanes.iter().zip(done);
    if each.any(|(lane, done)| !lane.state.is_over() && done[step].is_none()) {
        return;
    }
    let lanes: Vec<Lane> = run
        .lanes
        .iter()
        .zip(done)
        .enumerate()
        .map(|(at, (lane, done))| Lane {
            at,
            name: &lane.name,
            platform: &lane.platform,
            done: done[step].as_ref(),
        })
        .collect();
    let found = between(step, &lanes);
    run.differences.retain(|known| known.step != step);
    for it in found {
        let by_design = own_targets && it.is == DifferenceIs::Text;
        let is_told = run
            .differences
            .iter()
            .any(|known| known.step < step && known.lane == it.lane && known.words == it.words);
        if !by_design && !is_told {
            run.differences.push(it);
        }
    }
    run.differences
        .sort_by_key(|known| (known.step, known.lane));
}

fn between(step: usize, lanes: &[Lane<'_>]) -> Vec<Difference> {
    let reached: Vec<(&Lane, &Done)> = lanes
        .iter()
        .filter_map(|lane| Some((lane, lane.done?)))
        .filter(|(_, done)| done.outcome != Outcome::Stopped)
        .collect();
    if reached.len() < 2 {
        return Vec::new();
    }
    let mut found = results(step, &reached);
    found.extend(texts(step, &reached));
    let passed: Vec<_> = reached
        .iter()
        .copied()
        .filter(|(_, done)| !matches!(done.outcome, Outcome::Failed(_)))
        .collect();
    found.extend(missing(step, &reached));
    found.extend(times(step, &passed));
    found
}

fn said(step: usize, lane: &Lane, is: DifferenceIs, words: String) -> Difference {
    Difference {
        step,
        lane: lane.at,
        is,
        words,
    }
}

fn results(step: usize, lanes: &[(&Lane, &Done)]) -> Vec<Difference> {
    let failed = |done: &Done| matches!(done.outcome, Outcome::Failed(_));
    let failures = lanes.iter().filter(|(_, done)| failed(done)).count();
    if failures == 0 || failures == lanes.len() {
        return Vec::new();
    }
    let others = lanes.len() - failures;
    let on = if others == 1 { "lane" } else { "lanes" };
    lanes
        .iter()
        .filter_map(|(lane, done)| match &done.outcome {
            Outcome::Failed(why) => {
                let words = format!("{}: {why}. It passed on {others} other {on}.", lane.name);
                Some(said(step, lane, DifferenceIs::Result, words))
            }
            _ => None,
        })
        .collect()
}

fn the_rest(lanes: usize) -> &'static str {
    if lanes == 2 {
        "the other"
    } else {
        "the others"
    }
}

fn shown_by(seen: &Seen) -> String {
    let (name, value) = (seen.name.as_str(), seen.value.as_str());
    if is_an_input(&seen.role) {
        return value.to_owned();
    }
    let parts = [name, if value == name { "" } else { value }];
    let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(", ")
}

fn texts(step: usize, lanes: &[(&Lane, &Done)]) -> Vec<Difference> {
    let shown: Vec<(&Lane, String)> = lanes
        .iter()
        .filter_map(|(lane, done)| {
            let seen = done.seen.as_ref()?;
            let text = shown_by(seen);
            Some((*lane, text))
        })
        .collect();
    let Some(usual) = most_common(shown.iter().map(|(_, text)| text.as_str())) else {
        return Vec::new();
    };
    shown
        .iter()
        .filter(|(_, text)| *text != usual)
        .map(|(lane, text)| {
            let shows = |text: &str| {
                if text.is_empty() {
                    "no text".to_owned()
                } else {
                    format!("\"{text}\"")
                }
            };
            let words = format!(
                "{} shows {}, {} {}.",
                lane.name,
                shows(text),
                the_rest(shown.len()),
                shows(&usual)
            );
            said(step, lane, DifferenceIs::Text, words)
        })
        .collect()
}

fn most_common<'a>(texts: impl Iterator<Item = &'a str> + Clone) -> Option<String> {
    let count = |wanted: &str| texts.clone().filter(|text| *text == wanted).count();
    let mut best: Option<(&str, usize)> = None;
    for text in texts.clone() {
        let times = count(text);
        if best.is_none_or(|(_, most)| times > most) {
            best = Some((text, times));
        }
    }
    best.map(|(text, _)| text.to_owned())
}

fn missing(step: usize, lanes: &[(&Lane, &Done)]) -> Vec<Difference> {
    let platforms = lanes.iter().map(|(lane, _)| lane.platform);
    let one_kind = platforms
        .clone()
        .all(|kind| Some(kind) == platforms.clone().next());
    if lanes.len() < 3 && !one_kind {
        return Vec::new();
    }
    let mut found = Vec::new();
    for (lane, done) in lanes {
        let others: Vec<&Done> = lanes
            .iter()
            .filter(|(other, _)| other.at != lane.at)
            .map(|(_, done)| *done)
            .collect();
        let Some((first, rest)) = others.split_first() else {
            continue;
        };
        let lacking: Vec<String> = first
            .on_screen
            .iter()
            .filter(|name| rest.iter().all(|other| other.on_screen.contains(name)))
            .filter(|name| !done.on_screen.contains(name))
            .map(|name| format!("\"{}\"", crate::aim::short(name)))
            .collect();
        if lacking.is_empty() || done.on_screen.is_empty() {
            continue;
        }
        let more = lacking.len().saturating_sub(MOST_MISSING);
        let rest = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        let shown = lacking[..lacking.len().min(MOST_MISSING)].join(", ");
        let words = format!(
            "{} does not show {shown}{rest}, {}.",
            lane.name,
            if lanes.len() == 2 {
                "the other does"
            } else {
                "the others do"
            }
        );
        found.push(said(step, lane, DifferenceIs::Missing, words));
    }
    found
}

fn times(step: usize, lanes: &[(&Lane, &Done)]) -> Vec<Difference> {
    let mut found = Vec::new();
    for (lane, done) in lanes {
        let mut others: Vec<Duration> = lanes
            .iter()
            .filter(|(other, _)| other.at != lane.at && other.platform == lane.platform)
            .map(|(_, done)| done.took)
            .collect();
        others.sort();
        let Some(usual) = others.get(others.len() / 2).copied() else {
            continue;
        };
        let slow = done.took.as_secs_f64() > usual.as_secs_f64() * TIMES_SLOWER;
        if slow && done.took.saturating_sub(usual) >= WORTH_SAYING {
            let words = format!(
                "{} took {:.0} s, {} about {:.0} s.",
                lane.name,
                done.took.as_secs_f32(),
                the_rest(others.len() + 1),
                usual.as_secs_f32()
            );
            found.push(said(step, lane, DifferenceIs::Time, words));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heard::left_in_english;

    fn done(outcome: Outcome, seconds: u64, name: &str, on_screen: &[&str]) -> Done {
        Done {
            outcome,
            took: Duration::from_secs(seconds),
            seen: Some(Seen {
                role: "text".to_owned(),
                name: name.to_owned(),
                value: String::new(),
            }),
            on_screen: on_screen.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    fn words(lanes: [(&str, &str, &Done); 3]) -> Vec<String> {
        let mut at = 0;
        let lanes = lanes.map(|(name, platform, done)| {
            at += 1;
            Lane {
                at: at - 1,
                name,
                platform,
                done: Some(done),
            }
        });
        let found = between(4, &lanes);
        assert!(found.iter().all(|found| found.step == 4));
        let found: Vec<String> = found.into_iter().map(|found| found.words).collect();
        for told in &found {
            assert!(
                left_in_english(told, &["looked", "for"]).is_empty(),
                "{told}"
            );
        }
        found
    }

    #[test]
    fn what_one_lane_does_alone_is_said_with_its_name() {
        let usual = done(Outcome::Passed, 1, "12 ₸", &["Cart", "Pay", "12 ₸"]);
        let other = done(Outcome::Passed, 9, "12.00 ₸", &["Cart", "12.00 ₸"]);
        let failed = done(
            Outcome::Failed("looked for x".to_owned()),
            9,
            "12 ₸",
            &["Cart"],
        );
        assert!(
            words([
                ("A", "ios", &usual),
                ("B", "ios", &usual),
                ("C", "ios", &usual)
            ])
            .is_empty()
        );
        assert_eq!(
            words([
                ("A", "ios", &usual),
                ("B", "ios", &usual),
                ("C", "ios", &other)
            ]),
            [
                "C shows \"12.00 ₸\", the others \"12 ₸\".",
                "C does not show \"Pay\", \"12 ₸\", the others do.",
                "C took 9 s, the others about 1 s.",
            ]
        );
        let told = words([
            ("A", "ios", &usual),
            ("B", "web", &usual),
            ("C", "android", &failed),
        ]);
        assert_eq!(told[0], "C: looked for x. It passed on 2 other lanes.");
        assert!(told.iter().all(|told| !told.contains(" took ")), "{told:?}");
    }

    #[test]
    fn a_label_told_in_another_way_is_no_difference() {
        let seen = |role: &str, name: &str, value: &str| Done {
            seen: Some(Seen {
                role: role.to_owned(),
                name: name.to_owned(),
                value: value.to_owned(),
            }),
            ..done(Outcome::Passed, 1, "", &[])
        };
        let (web, ios) = (seen("text", "Paid", ""), seen("text", "Paid", "Paid"));
        assert!(
            words([
                ("A", "web", &web),
                ("B", "ios", &ios),
                ("C", "android", &web)
            ])
            .is_empty()
        );
        let named = seen("textbox", "Passenger", "");
        let unnamed = seen("textbox", "", "");
        let filled = seen("textbox", "", "Aigerim");
        let lanes = |last| {
            [
                ("A", "web", &named),
                ("B", "ios", &named),
                ("C", "android", last),
            ]
        };
        assert!(words(lanes(&unnamed)).is_empty());
        assert_eq!(
            words(lanes(&filled)),
            ["C shows \"Aigerim\", the others no text."]
        );
    }

    #[test]
    fn two_different_platforms_are_not_blamed_for_their_own_furniture() {
        let safari = done(Outcome::Passed, 1, "Cart", &["Cart", "Reload"]);
        let page = done(Outcome::Passed, 1, "Cart", &["Cart"]);
        let lane = |at, platform, done| Lane {
            at,
            name: platform,
            platform,
            done: Some(done),
        };
        assert!(between(0, &[lane(0, "ios", &safari), lane(1, "web", &page)]).is_empty());
        let same = between(0, &[lane(0, "ios", &safari), lane(1, "ios", &page)]);
        assert_eq!(same.len(), 1);
    }
}
