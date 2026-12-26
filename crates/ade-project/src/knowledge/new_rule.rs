use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use ade_core::asked::revealed;
use ade_core::veil::without_keys;

use super::alike::are_alike;
use super::clash::{About, Clash, Spot, met_by};
use super::source::{Loads, Owner, Sort, Source};
use super::sources::Knowledge;
use crate::config::write_inside;
use crate::error::ProjectError;
use crate::frontmatter::quoted;
use crate::kit::latin_slug;
use crate::safe::leads_outside;

pub const RULES: &str = ".claude/rules";
pub const LONGEST_RULE: usize = 400;
const MOST_PATHS: usize = 8;
const WORDS_OF_A_NAME: usize = 6;
const NO_NAME: &str = "rule";
const NEW: &str = "new rule";
const MOST_NAMESAKES: usize = 99;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewRule {
    pub text: String,
    pub paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meets {
    Nothing,
    TheSame(Spot),
    Against(Clash),
}

impl NewRule {
    pub fn of(text: &str, paths: impl IntoIterator<Item = String>) -> Option<Self> {
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let words = words.trim_start_matches(['-', '*', '+', '#', '>', ' ']);
        let text = without_keys(&revealed(words.trim()));
        let mut kept: Vec<String> = Vec::new();
        for path in paths.into_iter().filter_map(|path| pattern(&path)) {
            if !kept.contains(&path) && kept.len() < MOST_PATHS {
                kept.push(path);
            }
        }
        (!text.is_empty()).then_some(Self { text, paths: kept })
    }

    pub fn length(&self) -> usize {
        self.text.chars().count()
    }

    pub fn is_too_long(&self) -> bool {
        self.length() > LONGEST_RULE
    }

    fn source(&self) -> Source {
        let loads = match self.paths.is_empty() {
            true => Loads::AtStart,
            false => Loads::OnTouch(self.paths.clone()),
        };
        Source::new(Sort::Rules, Owner::Project, NEW, loads)
    }

    pub fn meets(&self, known: &Knowledge) -> Meets {
        let source = self.source();
        let found = met_by(known, &source, self.text.clone(), |line| {
            are_alike(line, &self.text)
        });
        match found {
            Some(clash) if matches!(clash.about, About::Twice { .. }) => {
                let spot = clash.spots.into_iter().next();
                spot.map_or(Meets::Nothing, Meets::TheSame)
            }
            Some(clash) => Meets::Against(clash),
            None => Meets::Nothing,
        }
    }

    pub fn written(&self) -> String {
        if self.paths.is_empty() {
            return format!("{}\n", self.text);
        }
        let paths = self.paths.iter();
        let paths: String = paths
            .map(|path| format!("  - {}\n", quoted(path)))
            .collect();
        format!("---\npaths:\n{paths}---\n\n{}\n", self.text)
    }

    pub fn keep(&self, root: &Path) -> Result<PathBuf, ProjectError> {
        if self.is_too_long() {
            let why = format!("a rule takes at most {LONGEST_RULE} characters");
            return Err(ProjectError::Invalid(why));
        }
        let file = self.free_name(root)?;
        write_inside(root, &file, &self.written())?;
        Ok(file)
    }

    fn free_name(&self, root: &Path) -> Result<PathBuf, ProjectError> {
        let words = self.text.split_whitespace().take(WORDS_OF_A_NAME);
        let words = words.collect::<Vec<_>>().join(" ");
        let name = latin_slug(&words).unwrap_or_else(|| NO_NAME.to_owned());
        let folder = root.join(RULES);
        (1..=MOST_NAMESAKES)
            .map(|number| match number {
                1 => folder.join(format!("{name}.md")),
                number => folder.join(format!("{name}-{number}.md")),
            })
            .find(|file| fs::symlink_metadata(file).is_err())
            .ok_or_else(|| ProjectError::Invalid(format!("there are too many rules named {name}")))
    }
}

fn pattern(path: &str) -> Option<String> {
    let path = path.trim().trim_start_matches("./");
    let is_plain = !path.is_empty() && !path.chars().any(char::is_control);
    let stays = Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    (is_plain && stays).then(|| path.to_owned())
}

pub fn is_a_rule_of(root: &Path, file: &Path) -> bool {
    let is_markdown = file.extension().is_some_and(|kind| kind == "md");
    let stays = !file.components().any(|part| part == Component::ParentDir);
    let is_there = file.starts_with(root.join(RULES));
    is_markdown && stays && is_there && !leads_outside(root, file)
}

pub fn forget_rule(
    root: &Path,
    file: &Path,
    trash: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), ProjectError> {
    if !is_a_rule_of(root, file) {
        return Err(ProjectError::LeadsOutside {
            path: file.to_path_buf(),
        });
    }
    trash(file).map_err(|source| ProjectError::Unwritable {
        path: file.to_path_buf(),
        source,
    })
}
