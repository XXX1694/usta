use std::time::SystemTime;

use ade_core::time;
use ade_project::knowledge::{
    About, Clash, Loads, Measure, NotLoaded, NoteKind, Owner, Source, about,
};
use ade_words as say;
use ade_words::figures::grouped;
use chrono::DateTime;

use crate::format::{age, is_now};
use crate::trouble::reset_time;

pub(super) fn owner(owner: &Owner) -> String {
    match owner {
        Owner::Organization => say::knowledge::of_the_organization().to_owned(),
        Owner::Mine => say::knowledge::mine().to_owned(),
        Owner::Project => say::knowledge::of_the_project().to_owned(),
        Owner::MineHere => say::knowledge::mine_here().to_owned(),
        Owner::Plugin(name) => say::knowledge::of_a_plugin(name),
        Owner::Usta => say::knowledge::usta().to_owned(),
    }
}

pub(super) fn label(source: &Source, names: impl Fn(&std::path::Path) -> String) -> String {
    match &source.included {
        Some(included) => say::knowledge::from_a_line(names(&included.by), grouped(included.line)),
        None => owner(&source.owner),
    }
}

pub(super) fn loaded(at: SystemTime) -> String {
    say::knowledge::loaded_at(reset_time(DateTime::from(at), time::now()))
}

pub(super) fn age_of(at: SystemTime) -> String {
    let (since, now) = (DateTime::from(at), time::now());
    match is_now(since, now) {
        true => say::session::just_now().to_owned(),
        false => age(since, now),
    }
}

pub(super) fn weight(tokens: usize) -> String {
    say::knowledge::about(grouped(about(tokens)))
}

pub(super) fn why(why: NotLoaded) -> &'static str {
    match why {
        NotLoaded::Excluded => say::knowledge::excluded(),
        NotLoaded::TooBig => say::knowledge::too_big(),
        NotLoaded::TooDeep => say::knowledge::too_deep(),
        NotLoaded::WaitsForApproval => say::knowledge::waits_for_approval(),
        NotLoaded::NotTrusted => say::knowledge::not_trusted(),
        NotLoaded::SwitchedOff => say::knowledge::switched_off(),
        NotLoaded::ByHandOnly => say::knowledge::by_hand_only(),
        NotLoaded::Overshadowed => say::knowledge::overshadowed(),
        NotLoaded::Unreadable => say::knowledge::unreadable(),
        NotLoaded::Unknown => say::knowledge::not_named(),
    }
}

pub(super) fn not_loaded(source: &Source) -> Option<String> {
    match source.loads {
        Loads::Not(NotLoaded::Unknown) => Some(why(NotLoaded::Unknown).to_owned()),
        Loads::Not(reason) => Some(say::knowledge::did_not_load(why(reason))),
        _ => None,
    }
}

pub(super) fn kind(kind: NoteKind) -> &'static str {
    match kind {
        NoteKind::AboutYou => say::knowledge::about_you(),
        NoteKind::HowToWork => say::knowledge::how_to_work(),
        NoteKind::AboutTheProject => say::knowledge::about_the_project(),
        NoteKind::WhereToLook => say::knowledge::where_to_look(),
    }
}

fn code(text: &str) -> String {
    format!("`{text}`")
}

pub(super) fn clash(clash: &Clash) -> String {
    let file = || clash.spots.first().map_or("", |spot| spot.name.as_str());
    match &clash.about {
        About::Opposed { what } => say::knowledge::disagree(code(what)),
        About::Allowed { command } => say::knowledge::settings_allow(code(command)),
        About::Numbers { of, first, second } => match of {
            Measure::Indent => say::knowledge::two_indents(first, second),
            Measure::LineLength => say::knowledge::two_line_lengths(first, second),
            Measure::FileLength => say::knowledge::two_file_lengths(first, second),
        },
        About::NoFile { path } => say::knowledge::there_is_no(code(path)),
        About::NoCommand { command, place } => {
            say::knowledge::no_such_command(code(command), place)
        }
        About::OtherManager { said, used } => {
            say::knowledge::other_manager(said.name(), used.name())
        }
        About::Dead { pattern } => say::knowledge::no_file_fits(code(pattern)),
        About::Twice { more: 0 } => say::knowledge::same_line().to_owned(),
        About::Twice { more } => say::knowledge::same_lines(more + 1),
        About::ManyLines { lines, advice } => {
            say::knowledge::many_lines(file(), grouped(*lines), grouped(*advice))
        }
        About::ManyLetters { letters, advice } => {
            say::knowledge::many_letters(file(), grouped(*letters), grouped(*advice))
        }
        About::LongMemory { left_out } => say::knowledge::end_is_not_read(*left_out),
        About::ManySkills { tokens, most } => {
            say::knowledge::many_skills(grouped(about(*tokens)), grouped(*most))
        }
        About::ManyAgents { tokens, most } => {
            say::knowledge::many_agents(grouped(about(*tokens)), grouped(*most))
        }
    }
}
