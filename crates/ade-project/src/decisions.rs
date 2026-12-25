use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ade_core::veil::without_keys;

use crate::config::write_inside;
use crate::error::ProjectError;
use crate::frontmatter::{quoted, split, value_in};
use crate::kit::latin_slug;
use crate::safe::leads_outside;

const FOLDER: &str = ".ade/decisions";
const LONGEST_NAME: usize = 60;
const NO_NAME: &str = "decision";
const WHY: &str = "Why:";
const HIDDEN: &str = "•••";
const MOST_NAMESAKES: usize = 99;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionStatus {
    Accepted,
    Replaced(Option<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeIn {
    pub session: String,
    pub event: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub file: PathBuf,
    pub title: String,
    pub date: String,
    pub status: DecisionStatus,
    pub made_in: Option<MadeIn>,
    pub what: String,
    pub why: Option<String>,
    pub replaces: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewDecision {
    pub title: String,
    pub what: String,
    pub why: String,
    pub date: String,
    pub made_in: Option<MadeIn>,
    pub replaces: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decided {
    pub file: PathBuf,
    pub leaves_the_earlier: bool,
}

pub fn decisions(root: &Path) -> Vec<Decision> {
    let Ok(entries) = fs::read_dir(root.join(FOLDER)) else {
        return Vec::new();
    };
    let mut found: Vec<Decision> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|file| file.extension().is_some_and(|kind| kind == "md"))
        .filter_map(|file| {
            let text = fs::read_to_string(&file).ok()?;
            Some(read(file, &text))
        })
        .collect();
    mark_the_replaced(&mut found);
    found.sort_by(|left, right| (&right.date, &right.file).cmp(&(&left.date, &left.file)));
    found
}

pub fn mark_the_replaced(known: &mut [Decision]) {
    let pairs: Vec<(String, String)> = known
        .iter()
        .filter_map(|by| Some((by.replaces.clone()?, file_name(&by.file))))
        .collect();
    for one in known.iter_mut() {
        let name = file_name(&one.file);
        let by = pairs.iter().find(|(before, _)| *before == name);
        if let (Some((_, by)), DecisionStatus::Accepted) = (by, &one.status) {
            one.status = DecisionStatus::Replaced(Some(by.clone()));
        }
    }
}

fn file_name(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

pub fn keys_to_cut(new: &NewDecision) -> usize {
    let hidden = |text: &str| text.matches(HIDDEN).count();
    [&new.title, &new.what, &new.why]
        .into_iter()
        .map(|text| hidden(&without_keys(text)).saturating_sub(hidden(text)))
        .sum()
}

fn read(file: PathBuf, text: &str) -> Decision {
    let (head, body) = split(text).unwrap_or(("", text));
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let value = |key: &str| value_in(head, key).filter(|value| !value.is_empty());
    let made_in = value("from").and_then(|from| {
        let (session, event) = from.split_once('/')?;
        Some(MadeIn {
            session: session.to_owned(),
            event: event.to_owned(),
        })
    });
    let status = match value("status").as_deref() {
        Some("replaced") => DecisionStatus::Replaced(value("by")),
        _ => DecisionStatus::Accepted,
    };
    let (what, why) = match body.rsplit_once(&format!("\n{WHY}")) {
        Some((what, why)) => (what, Some(why.trim().to_owned())),
        None => (body, None),
    };
    Decision {
        title: value("title").unwrap_or_else(|| stem.into_owned()),
        date: value("date").unwrap_or_default(),
        status,
        made_in,
        what: what.trim().to_owned(),
        why: why.filter(|why| !why.is_empty()),
        replaces: value("replaces"),
        file,
    }
}

pub fn decide(root: &Path, new: &NewDecision) -> Result<Decided, ProjectError> {
    let title = without_keys(&new.title.split_whitespace().collect::<Vec<_>>().join(" "));
    let what = without_keys(new.what.trim());
    let why = without_keys(new.why.trim());
    if title.is_empty() || what.is_empty() {
        return Err(ProjectError::Invalid(
            "a decision needs a title and a text".to_owned(),
        ));
    }
    let file = free_name(root, &new.date, &title)?;
    let from = new.made_in.as_ref().map_or_else(String::new, |made_in| {
        format!("from: {}/{}\n", made_in.session, made_in.event)
    });
    let earlier = new.replaces.as_deref();
    let replaces = earlier.map_or_else(String::new, |earlier| {
        format!("replaces: {}\n", quoted(&file_name(earlier)))
    });
    let why_told = match why.is_empty() {
        true => String::new(),
        false => format!("\n{WHY} {why}\n"),
    };
    let text = format!(
        "---\ntitle: {}\ndate: {}\nstatus: accepted\n{from}{replaces}---\n{what}\n{why_told}",
        quoted(&title),
        new.date
    );
    write_inside(root, &file, &text)?;
    let folder = root.join(FOLDER);
    let is_ours = |earlier: &&Path| earlier.starts_with(&folder) && !leads_outside(root, earlier);
    let ours = earlier.filter(is_ours);
    if let Some(earlier) = ours {
        replace_by(root, earlier, &file)?;
    }
    Ok(Decided {
        file,
        leaves_the_earlier: earlier.is_some() && ours.is_none(),
    })
}

fn free_name(root: &Path, date: &str, title: &str) -> Result<PathBuf, ProjectError> {
    let folder = root.join(FOLDER);
    let slug = latin_slug(title).unwrap_or_else(|| NO_NAME.to_owned());
    let whole = format!("{date}-{slug}");
    let whole: String = whole.chars().take(LONGEST_NAME).collect();
    let name = whole.trim_end_matches('-');
    (1..=MOST_NAMESAKES)
        .map(|number| match number {
            1 => folder.join(format!("{name}.md")),
            number => folder.join(format!("{name}-{number}.md")),
        })
        .find(|file| fs::symlink_metadata(file).is_err())
        .ok_or_else(|| ProjectError::Invalid(format!("there are too many decisions named {name}")))
}

fn replace_by(root: &Path, before: &Path, after: &Path) -> Result<(), ProjectError> {
    let text = match fs::read_to_string(before) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(ProjectError::Unreadable {
                path: before.to_path_buf(),
                source,
            });
        }
    };
    let by = file_name(after);
    let told = format!("status: replaced\nby: {by}");
    let text = match split(&text) {
        Some((head, body)) => {
            let kept = head
                .lines()
                .filter(|line| !line.starts_with("status:") && !line.starts_with("by:"));
            let head = kept.chain(told.lines()).collect::<Vec<_>>().join("\n");
            format!("---\n{head}\n---\n{body}")
        }
        None => format!("---\n{told}\n---\n{text}"),
    };
    write_inside(root, before, &text)
}

impl Decision {
    pub fn is_about(&self, words: &str) -> bool {
        let words = words.to_lowercase();
        let whole = [
            self.title.as_str(),
            self.what.as_str(),
            self.why.as_deref().unwrap_or_default(),
        ]
        .join("\n")
        .to_lowercase();
        let mut words = words.split_whitespace().peekable();
        words.peek().is_some() && words.all(|word| whole.contains(word))
    }

    pub fn as_a_rule(&self) -> String {
        let name = self.file.file_name().unwrap_or_default().to_string_lossy();
        format!("- {} ({FOLDER}/{name})", self.title)
    }
}
