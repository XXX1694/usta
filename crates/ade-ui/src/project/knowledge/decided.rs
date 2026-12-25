use std::path::Path;

use ade_project::DecisionStatus;
use ade_project::knowledge::Owner;
use ade_words as say;
use ade_words::figures::grouped;

use super::line::{Act, Fold, Line, Opens, Section, key_of};
use super::lines::Unfolded;
use crate::cockpit::KeptDecision;
use crate::decisions::day_of;

const LAST: &str = "rule";

pub(super) fn whole_of(file: &Path) -> [u64; 2] {
    let id = id_of(file);
    [key_of(&id), key_of(&format!("{id}-{LAST}"))]
}

fn id_of(file: &Path) -> String {
    format!("decision-{}", file.display())
}

pub(super) fn decided(unfolded: &Unfolded, section: Section) -> Vec<Line> {
    if unfolded.decided.is_empty() {
        return Vec::new();
    }
    let is_open = unfolded.folds.contains(&Fold::Decisions);
    let fold = Fold::Decisions;
    let mut told = vec![Line {
        is_open: Some(is_open),
        label: Some(grouped(unfolded.decided.len())),
        ..Line::new(fold.id(), section, fold.title(), Act::Fold(fold))
    }];
    if !is_open {
        return told;
    }
    for (kept, has_place) in unfolded.decided {
        let file = &kept.decision.file;
        let id = id_of(file);
        let is_open = unfolded.decision == Some(file.as_path());
        told.push(Line {
            is_inside: true,
            is_open: Some(is_open),
            is_missing: kept.decision.status != DecisionStatus::Accepted,
            label: Some(day_of(&kept.decision.date)).filter(|date| !date.is_empty()),
            note: replaced(kept, unfolded),
            ..Line::new(
                &id,
                section,
                &kept.decision.title,
                Act::Decision(file.clone()),
            )
        });
        if is_open {
            told.extend(unfolded_one(kept, *has_place, &id, section));
        }
    }
    told
}

fn replaced(kept: &KeptDecision, unfolded: &Unfolded) -> Option<String> {
    let DecisionStatus::Replaced(by) = &kept.decision.status else {
        return None;
    };
    let by = by.as_deref()?;
    let is_by = |other: &&(std::sync::Arc<KeptDecision>, bool)| {
        let name = other.0.decision.file.file_name();
        name.is_some_and(|name| name == by)
    };
    let title = unfolded.decided.iter().find(is_by);
    let title = title.map_or(by, |(other, _)| other.decision.title.as_str());
    Some(say::knowledge::replaced_by(title))
}

fn unfolded_one(kept: &KeptDecision, has_place: bool, id: &str, section: Section) -> Vec<Line> {
    let decision = &kept.decision;
    let line = |name: &str, said: String, act: Act| Line {
        is_inside: true,
        is_a_word: true,
        ..Line::new(format!("{id}-{name}"), section, said, act)
    };
    let long = |name: &str, said: String| Line {
        is_long: true,
        is_a_word: false,
        ..line(name, said, Act::Nothing)
    };
    let mut told = vec![Line {
        is_said: true,
        ..long("what", decision.what.clone())
    }];
    if let Some(why) = &decision.why {
        let why = [say::knowledge::why_is_it_so(), why].join(": ");
        told.push(long("why", why));
    }
    told.push(match &decision.made_in {
        Some(made_in) if has_place => line(
            "place",
            say::knowledge::where_it_was_made().to_owned(),
            Act::Place(made_in.clone(), decision.title.clone()),
        ),
        _ => line(
            "place",
            say::knowledge::not_on_this_mac().to_owned(),
            Act::Nothing,
        ),
    });
    told.push(line(
        "file",
        say::knowledge::open_the_file().to_owned(),
        Act::Open(Opens {
            name: decision.title.clone(),
            file: Some(decision.file.clone()),
            text: None,
            owner: Owner::Project,
            line: 1,
            adds: None,
        }),
    ));
    told.push(line(
        LAST,
        say::knowledge::add_to_claude_md().to_owned(),
        Act::AddRule(decision.as_a_rule()),
    ));
    told
}
