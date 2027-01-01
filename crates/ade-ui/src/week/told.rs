use ade_core::week::{Answer, Opened, Times, Week, by_week};
use ade_words as say;
use chrono::{Datelike, Local, NaiveDate};

pub(crate) struct WeekTold {
    pub(crate) key: String,
    pub(crate) name: String,
    pub(crate) dated: String,
    pub(crate) opened: String,
}

pub(crate) struct AnswerTold {
    pub(crate) at: i64,
    pub(crate) day: String,
    pub(crate) words: String,
}

fn name_of(what: Opened) -> &'static str {
    match what {
        Opened::Queue => say::week::night_queue(),
        Opened::Preview => say::cockpit::preview(),
        Opened::Editor => say::vim::editor(),
        Opened::Phone => say::week::phone(),
        Opened::Board => say::commands::device_board(),
        Opened::Voice => say::week::voice(),
        Opened::Variants => say::week::variants(),
        Opened::Changes => say::cockpit::changes(),
        Opened::Terminal => say::cockpit::terminal(),
        Opened::Team => say::cockpit::team(),
        Opened::Commits => say::commands::commits(),
        Opened::Files => say::code::files(),
        Opened::Services => say::menu::services(),
        Opened::Palette => say::commands::command_palette(),
    }
}

fn beginning(day: NaiveDate) -> String {
    let day = say::figures::day(day.month0() as usize, day.day());
    say::week::week_of(day)
}

pub(crate) fn weeks_told(all: &[Times], this: Week) -> Vec<WeekTold> {
    let told = by_week(all, this).into_iter().map(|(week, counted)| {
        let each = counted.into_iter();
        let each = each.map(|(what, times)| format!("{} {times}", name_of(what)));
        let dated = beginning(week.first_day());
        let name = match week == this {
            true => say::week::this_week().to_owned(),
            false => dated.clone(),
        };
        WeekTold {
            key: week.first_day().to_string(),
            name,
            dated,
            opened: each.collect::<Vec<_>>().join(", "),
        }
    });
    told.collect()
}

pub(crate) fn opened_as_text(weeks: &[WeekTold]) -> String {
    let heading = [say::week::opened_by_week().to_owned()].into_iter();
    let lines = weeks
        .iter()
        .map(|week| format!("{}: {}", week.dated, week.opened));
    heading.chain(lines).collect::<Vec<_>>().join("\n")
}

pub(crate) fn answers_told(all: &[Answer]) -> Vec<AnswerTold> {
    let told = all.iter().map(|answer| {
        let day = answer.at.with_timezone(&Local).date_naive();
        AnswerTold {
            at: answer.at.timestamp_millis(),
            day: say::figures::day_in_full(day.month0() as usize, day.day()),
            words: answer.words.clone(),
        }
    });
    told.collect()
}

pub(crate) fn answers_as_text(answers: &[AnswerTold]) -> String {
    let heading = [say::week::answers_told().to_owned()].into_iter();
    let lines = answers
        .iter()
        .map(|answer| format!("{}: {}", answer.day, answer.words));
    heading.chain(lines).collect::<Vec<_>>().join("\n")
}
