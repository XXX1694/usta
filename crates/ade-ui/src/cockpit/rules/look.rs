use std::path::{Path, PathBuf};

use ade_core::EventId;
use ade_git::files_of;
use ade_project::knowledge::{
    Knowledge, Meets, NewRule, Places, SaidByUsta, is_a_rule_of, kept_of, knowledge, refused_rules,
    remember_kept, was_refused,
};

use super::RuleStands;
use crate::cockpit::Person;
use crate::demo_ground::DemoGround;

const FENCE: &str = "---\n";

#[derive(Clone)]
pub(super) struct Ground {
    pub(super) root: PathBuf,
    pub(super) project: String,
    pub(super) home: Option<PathBuf>,
    pub(super) person: Option<Person>,
    pub(super) demo: Option<DemoGround>,
}

pub(super) struct Looked {
    pub(super) meets: Meets,
    pub(super) is_refused: bool,
    pub(super) kept: Option<PathBuf>,
}

fn words_in(file: &Path) -> Option<String> {
    let whole = std::fs::read_to_string(file).ok()?;
    let head = whole.strip_prefix(FENCE);
    let head = head.and_then(|rest| rest.split_once(&format!("\n{FENCE}")));
    let words = head.map_or(whole.as_str(), |(_, words)| words);
    NewRule::of(words, []).map(|rule| rule.text)
}

pub(super) fn as_it_is_kept(stands: &RuleStands, rule: NewRule) -> NewRule {
    let words = match stands {
        RuleStands::Kept(file) => words_in(file),
        _ => None,
    };
    NewRule {
        text: words.unwrap_or(rule.text),
        ..rule
    }
}

impl Ground {
    pub(super) fn in_the_demo(mut self) -> Self {
        if let Some(demo) = &self.demo {
            self.root = demo.root.clone();
            let home = demo.person.clone();
            self.person = Some(Person { home, config: None });
        }
        self
    }

    fn known(&self) -> Knowledge {
        let nobody = self.root.join(".ade").join("nobody");
        let home = self.person.as_ref().map_or(&nobody, |person| &person.home);
        let config = self.person.as_ref().and_then(|it| it.config.as_deref());
        let places = Places::around(&self.root, home, config);
        let tree = files_of(&places.root).unwrap_or_default();
        let nothing = SaidByUsta {
            texts: &[],
            hook_mark: "",
            servers: &[],
        };
        knowledge(&places, &tree, &nothing)
    }

    pub(super) fn refused(&self) -> Vec<String> {
        let home = self.home.as_deref();
        home.map(|home| refused_rules(home, &self.project))
            .unwrap_or_default()
    }

    fn holds(&self, file: &Path, rule: &NewRule) -> bool {
        let root = self.root.canonicalize();
        let root = root.as_deref().unwrap_or(&self.root);
        let written = std::fs::read_to_string(file).unwrap_or_default();
        is_a_rule_of(root, file) && written == rule.written()
    }

    pub(super) fn look(&self, rule: &NewRule) -> Looked {
        if let Some(demo) = &self.demo {
            demo.stand();
        }
        let meets = rule.meets(&self.known());
        let kept = match &meets {
            Meets::TheSame(spot) if self.holds(&spot.file, rule) => Some(spot.file.clone()),
            _ => None,
        };
        Looked {
            is_refused: was_refused(&self.refused(), &rule.text),
            meets,
            kept,
        }
    }

    fn answered(&self, offer: EventId) -> Option<RuleStands> {
        let home = self.home.as_deref()?;
        let file = kept_of(home, &self.project, &offer.to_string())?;
        let root = self.root.canonicalize().ok()?;
        let file = file.canonicalize().ok();
        let file = file.filter(|file| is_a_rule_of(&root, file));
        Some(file.map_or(RuleStands::Gone, RuleStands::Kept))
    }

    pub(super) fn stands(&self, offer: Option<EventId>, rule: &NewRule) -> RuleStands {
        if let Some(answered) = offer.and_then(|offer| self.answered(offer)) {
            return answered;
        }
        if rule.text.is_empty() {
            return RuleStands::Open(Meets::Nothing);
        }
        match self.look(rule) {
            looked if looked.is_refused && offer.is_some() => RuleStands::Gone,
            Looked {
                kept: Some(file), ..
            } => RuleStands::Kept(file),
            looked => RuleStands::Open(looked.meets),
        }
    }

    pub(super) fn remembers(&self, offer: EventId, file: &Path) {
        let Some(home) = &self.home else {
            return;
        };
        if let Err(error) = remember_kept(home, &self.project, &offer.to_string(), file) {
            tracing::warn!(%error, "a kept rule could not be remembered");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_rule_is_told_in_the_words_of_its_file() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("rule.md");
        for paths in [vec![], vec!["src/**".to_owned()]] {
            let edited = NewRule::of("Keep out of the build", paths).unwrap();
            std::fs::write(&file, edited.written()).unwrap();
            let offered = NewRule::of("Never touch the build", []).unwrap();
            let kept = as_it_is_kept(&RuleStands::Kept(file.clone()), offered.clone());
            assert_eq!(kept.text, edited.text);
            assert_eq!(as_it_is_kept(&RuleStands::Gone, offered.clone()), offered);
        }
    }
}
