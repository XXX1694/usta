use ade_core::week::{Answer, Opened, Times, Week, by_week};
use ade_words as say;
use chrono::{Datelike, Local, NaiveDate};
use gpui_kit::SharedString;

pub(crate) struct WeekTold {
    pub(crate) key: String,
    pub(crate) name: SharedString,
    pub(crate) date: SharedString,
    pub(crate) opened: SharedString,
    counted: Vec<(Opened, u32)>,
}

impl WeekTold {
    pub(crate) fn times(&self, what: Opened) -> Option<u32> {
        let found = self.counted.iter().find(|(known, _)| *known == what);
        found.map(|(_, times)| *times)
    }
}

pub(crate) struct PartTold {
    pub(crate) what: Opened,
    pub(crate) name: SharedString,
}

pub(crate) struct AnswerTold {
    pub(crate) at: i64,
    pub(crate) day: SharedString,
    pub(crate) words: SharedString,
}

pub(crate) struct Told {
    pub(crate) this: Week,
    pub(crate) weeks: Vec<WeekTold>,
    pub(crate) parts: Vec<PartTold>,
    pub(crate) opened: SharedString,
    pub(crate) opened_sought: SharedString,
    pub(crate) answers: Vec<AnswerTold>,
    pub(crate) answered: SharedString,
    pub(crate) answered_sought: SharedString,
}

pub(super) fn name_of(what: Opened) -> &'static str {
    match what {
        Opened::Queue => say::queue::new_task(),
        Opened::Preview => say::cockpit::preview(),
        Opened::Editor => say::vim::editor(),
        Opened::Phone => say::phone::send(),
        Opened::Board => say::commands::device_board(),
        Opened::Voice => say::week::voice(),
        Opened::Variants => say::week::variants(),
        Opened::Changes => say::cockpit::changes(),
        Opened::Terminal => say::cockpit::terminal(),
        Opened::Team => say::cockpit::team(),
        Opened::Commits => say::commands::commits(),
        Opened::Files => say::code::files(),
        Opened::Services => say::menu::services(),
        Opened::Palette => say::week::palette(),
    }
}

pub(crate) fn what_is_counted() -> String {
    let parts: Vec<&str> = Opened::ALL.into_iter().map(name_of).collect();
    say::week::counts_stay(parts.join(", "))
}

fn date(day: NaiveDate) -> String {
    say::figures::day(day.month0() as usize, day.day())
}

fn parts_told(weeks: &[WeekTold]) -> Vec<PartTold> {
    let total = |what: Opened| -> u32 { weeks.iter().filter_map(|week| week.times(what)).sum() };
    let mut parts: Vec<Opened> = Opened::ALL
        .into_iter()
        .filter(|it| total(*it) > 0)
        .collect();
    parts.sort_by_key(|what| std::cmp::Reverse(total(*what)));
    let told = parts.into_iter().map(|what| PartTold {
        what,
        name: name_of(what).into(),
    });
    told.collect()
}

fn sought(heading: fn() -> &'static str, text: &str) -> SharedString {
    format!("{}\n{text}", heading()).to_lowercase().into()
}

fn weeks_told(all: &[Times], this: Week) -> (Vec<WeekTold>, String) {
    let mut text = say::week::numbers_told().to_owned();
    let told = by_week(all, this).into_iter().map(|(week, counted)| {
        let each = counted.iter();
        let each = each.map(|(what, times)| format!("{} {times}", name_of(*what)));
        let opened = each.collect::<Vec<_>>().join(", ");
        let date = date(week.first_day());
        let dated = say::week::week_of(&date);
        text.push_str(&format!("\n{dated}: {opened}"));
        let name = match week == this {
            true => say::week::this_week().to_owned(),
            false => dated,
        };
        WeekTold {
            key: week.first_day().to_string(),
            name: name.into(),
            date: date.into(),
            opened: opened.into(),
            counted,
        }
    });
    (told.collect(), text)
}

fn answers_told(all: &[Answer]) -> (Vec<AnswerTold>, String) {
    let mut text = say::week::answers_told().to_owned();
    let told = all.iter().map(|answer| {
        let day = answer.at.with_timezone(&Local).date_naive();
        let day = say::figures::day_in_full(day.month0() as usize, day.day());
        let words = answer.words.in_the_clear();
        text.push_str(&format!("\n{day}: {words}"));
        AnswerTold {
            at: answer.at.timestamp_millis(),
            day: day.into(),
            words: words.to_owned().into(),
        }
    });
    (told.collect(), text)
}

impl Told {
    pub(crate) fn of(opened: &[Times], answers: &[Answer], this: Week) -> Self {
        let (weeks, opened) = weeks_told(opened, this);
        let (answers, answered) = answers_told(answers);
        let parts = parts_told(&weeks);
        Self {
            this,
            parts,
            weeks,
            opened_sought: sought(say::week::copy_the_numbers, &opened),
            opened: opened.into(),
            answers,
            answered_sought: sought(say::week::copy_the_answers, &answered),
            answered: answered.into(),
        }
    }
}
