use std::iter::Sum;
use std::path::{Path, PathBuf};

use ade_bridge::{BridgeError, Does, Installer, Steps};
use ade_words as say;

use crate::format::home_path;

const EXCLUDE: &str = "info/exclude";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Farewell {
    pub back: usize,
    pub gone: usize,
    pub anew: usize,
    pub trimmed: usize,
    pub in_copies: usize,
    pub gone_in_copies: usize,
    pub folders: usize,
    pub unread: usize,
    pub line: usize,
    pub line_goes: usize,
    pub line_unmarked: usize,
    pub projects: usize,
    pub copies_unknown: usize,
    pub points: usize,
    pub points_go: usize,
    pub sessions: usize,
    pub not_copies: Vec<PathBuf>,
}

impl Farewell {
    pub(super) fn of(steps: Result<Steps, BridgeError>, projects: &[PathBuf]) -> Self {
        let Ok(steps) = steps else {
            return Self {
                unread: 1,
                projects: 1,
                ..Self::default()
            };
        };
        let (own, told) = (Installer::settings_path(steps.root()), steps.told());
        let is_of_a_copy = |path: &Path| path != own && path.file_name() == own.file_name();
        let of_a_copy = told.iter().filter(|step| is_of_a_copy(&step.path));
        let line_goes = told.iter().any(|step| step.path.ends_with(EXCLUDE));
        let (back, gone, anew, trimmed) = match steps.does_to(&own) {
            Some(Does::GivesBack) => (1, 0, 0, 0),
            Some(Does::Removes) => (0, 1, 0, 0),
            Some(Does::Changes | Does::Makes) => (0, 0, 1, 0),
            Some(Does::Trims) => (0, 0, 0, 1),
            None => (0, 0, 0, 0),
        };
        let is_unmarked = steps.keeps_an_unmarked_line_in_git();
        let said_with_the_file = back + gone + anew + trimmed > 0 && steps.keeps_the_line_in_git();
        let gone_in_copies = of_a_copy
            .clone()
            .filter(|step| step.does == Does::Removes)
            .count();
        let in_copies = of_a_copy.filter(|step| step.does != Does::Removes).count();
        let only_a_folder = gone == 0
            && own
                .parent()
                .is_some_and(|folder| steps.does_to(folder) == Some(Does::Removes));
        let unread = steps.unread_copies().len();
        Self {
            back,
            gone,
            anew,
            trimmed,
            in_copies,
            gone_in_copies,
            folders: usize::from(only_a_folder),
            unread,
            line: usize::from(
                steps.keeps_its_own_line_in_git() || said_with_the_file && !is_unmarked,
            ),
            line_unmarked: usize::from(said_with_the_file && is_unmarked),
            line_goes: usize::from(line_goes),
            projects: steps.stands_for(projects),
            copies_unknown: usize::from(steps.may_have_copies_nobody_finds() && !told.is_empty()),
            points: usize::from(steps.keeps_earlier_states()),
            points_go: usize::from(steps.takes_earlier_states()),
            sessions: 0,
            not_copies: steps.not_its_copies().to_vec(),
        }
    }

    pub fn files(&self) -> usize {
        self.back + self.gone + self.anew + self.trimmed + self.in_copies + self.gone_in_copies
    }

    pub fn projects(&self) -> usize {
        self.projects
    }

    pub fn asks_about_a_line(&self) -> bool {
        self.line_unmarked > 0
    }

    pub fn deletes_what_cannot_come_back(&self) -> bool {
        self.points_go > 0
    }

    pub fn told(&self) -> String {
        let said = |count: usize, words: fn(usize) -> String| (count > 0).then(|| words(count));
        let whole = [say::settings::leaves(), say::settings::lines_stay_out()];
        let apart = [
            said(self.gone, say::settings::go),
            said(self.anew, say::settings::written_anew),
            said(self.gone_in_copies, say::settings::go_in_copies),
            said(self.in_copies, say::settings::in_copies),
            said(self.folders, say::settings::folder_goes),
            said(self.unread, say::settings::stay_as_they_are),
            said(self.line_goes, say::settings::line_goes),
            said(self.line, say::settings::line_stays),
            said(self.line_unmarked, say::settings::line_unmarked),
            said(self.copies_unknown, say::settings::copies_unknown),
            said(self.points_go, say::settings::points_go),
            said(self.points, say::settings::points_stay),
            said(self.sessions, say::settings::sessions_go_on),
            self.told_of_the_strangers(),
        ];
        let apart: Vec<String> = apart.into_iter().flatten().collect();
        match (self.files(), apart.is_empty()) {
            (0, _) => apart.join("\n"),
            (_, true) => whole.join(" "),
            (_, false) => format!("{}\n\n{}", whole.join(" "), apart.join("\n")),
        }
    }

    fn told_of_the_strangers(&self) -> Option<String> {
        self.not_copies.first()?;
        let named: Vec<String> = self.not_copies.iter().map(|it| home_path(it)).collect();
        let said = say::settings::not_its_copies(self.not_copies.len());
        Some(format!("{said}\n{}", named.join("\n")))
    }

    pub fn told_of_one(&self) -> String {
        let only_unread = self.back + self.gone + self.anew + self.trimmed == 0
            && self.in_copies + self.gone_in_copies == 0
            && self.unread == 1;
        let settings = match self {
            Self { back: 1, .. } => say::projects::settings_come_back(),
            Self { gone: 1, .. } => say::projects::settings_go(),
            Self { anew: 1, .. } => say::projects::settings_written_anew(),
            Self { trimmed: 1, .. } => say::settings::leaves(),
            _ if only_unread => say::projects::settings_stay_as_they_are(),
            _ => say::projects::files_stay(),
        };
        let of_the_copies = match (self.gone_in_copies > 0, self.in_copies > 0) {
            (true, true) => Some(format!(
                "{} {}",
                say::projects::copies_go_too(),
                say::projects::copies_too()
            )),
            (true, false) => Some(say::projects::copies_go_too().to_owned()),
            (false, true) => Some(say::projects::copies_too().to_owned()),
            (false, false) => None,
        };
        let of_unread =
            (self.unread > 0 && !only_unread).then(|| say::settings::stay_as_they_are(self.unread));
        let of_the_line = match (self.line, self.line_unmarked) {
            (1.., _) => Some(say::projects::line_stays().to_owned()),
            (_, 1..) => Some(say::projects::line_unmarked().to_owned()),
            _ => None,
        };
        let of_unknown =
            (self.copies_unknown > 0).then(|| say::projects::copies_unknown().to_owned());
        let of_the_points = (self.points > 0).then(|| say::projects::points_stay().to_owned());
        let of_points_that_go = (self.points_go > 0).then(|| say::projects::points_go().to_owned());
        let more = of_the_copies
            .into_iter()
            .chain(of_unread)
            .chain(of_the_line)
            .chain(of_unknown)
            .chain(of_points_that_go)
            .chain(of_the_points)
            .chain(self.told_of_the_strangers());
        std::iter::once(settings.to_owned())
            .chain(more)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl Sum for Farewell {
    fn sum<I: Iterator<Item = Self>>(all: I) -> Self {
        all.fold(Self::default(), |sum, one| Self {
            back: sum.back + one.back,
            gone: sum.gone + one.gone,
            anew: sum.anew + one.anew,
            trimmed: sum.trimmed + one.trimmed,
            in_copies: sum.in_copies + one.in_copies,
            gone_in_copies: sum.gone_in_copies + one.gone_in_copies,
            folders: sum.folders + one.folders,
            unread: sum.unread + one.unread,
            line: sum.line + one.line,
            line_goes: sum.line_goes + one.line_goes,
            line_unmarked: sum.line_unmarked + one.line_unmarked,
            projects: sum.projects + one.projects,
            copies_unknown: sum.copies_unknown + one.copies_unknown,
            points: sum.points + one.points,
            points_go: sum.points_go + one.points_go,
            sessions: sum.sessions + one.sessions,
            not_copies: [sum.not_copies, one.not_copies].concat(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Farewell;

    #[test]
    fn one_project_names_unread_copies_beside_its_own_change() {
        let said = Farewell {
            gone: 1,
            unread: 2,
            ..Farewell::default()
        }
        .told_of_one();
        assert!(
            said.contains("only .claude/settings.local.json goes"),
            "{said}"
        );
        assert!(
            said.contains("2 files cannot be changed and stay as they are"),
            "{said}"
        );
    }

    #[test]
    fn one_project_names_both_kinds_of_copy_changes() {
        let said = Farewell {
            gone: 1,
            gone_in_copies: 1,
            in_copies: 1,
            ..Farewell::default()
        }
        .told_of_one();
        assert!(
            said.contains("files that held only Usta's lines go too"),
            "{said}"
        );
        assert!(said.contains("lose Usta's lines too"), "{said}");
    }
}
