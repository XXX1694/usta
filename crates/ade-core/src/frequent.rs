use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ids::{ProjectId, SavedPromptId};
use crate::prefs::{PrefsError, replace_file};
use crate::veil::{Values, without_keys};

pub const SAVED_PROMPTS_FILE: &str = "saved-prompts.json";
pub const MOST_SAVED_PROMPTS: usize = 200;
const LONGEST: usize = 20_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedPrompt {
    pub id: SavedPromptId,
    #[serde(default)]
    pub project: Option<ProjectId>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotSaved {
    #[error("there is nothing to save")]
    Empty,
    #[error("the text looks like it holds a key")]
    HoldsAKey,
    #[error("the text is too long")]
    TooLong,
    #[error("there are too many saved prompts")]
    TooMany,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedPrompts(Vec<SavedPrompt>);

fn holds_a_key(text: &str) -> bool {
    Values::default().veiled(text).is_some() || without_keys(text).lines().ne(text.lines())
}

impl SavedPrompt {
    pub fn title(&self) -> &str {
        let mut lines = self.text.lines().map(str::trim);
        lines.find(|line| !line.is_empty()).unwrap_or_default()
    }

    pub fn is_for(&self, project: Option<ProjectId>) -> bool {
        self.project.is_none() || self.project == project
    }
}

impl SavedPrompts {
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(written) = serde_json::from_str::<Vec<Value>>(&text) else {
            let aside = path.with_extension("unread.json");
            std::fs::rename(path, aside).ok();
            return Self::default();
        };
        let mut known = BTreeSet::new();
        let read = written.into_iter();
        let read = read.filter_map(|value| serde_json::from_value::<SavedPrompt>(value).ok());
        Self(read.filter(|prompt| known.insert(prompt.id)).collect())
    }

    pub fn save(&self, path: &Path) -> Result<(), PrefsError> {
        replace_file(path, &self.0)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, id: SavedPromptId) -> Option<&SavedPrompt> {
        self.0.iter().find(|prompt| prompt.id == id)
    }

    pub fn offered(&self, project: Option<ProjectId>) -> impl Iterator<Item = &SavedPrompt> {
        let all = self.0.iter();
        all.filter(move |prompt| prompt.is_for(project))
    }

    pub fn keep(
        &mut self,
        text: &str,
        project: Option<ProjectId>,
    ) -> Result<SavedPromptId, NotSaved> {
        let text = text.trim();
        if text.is_empty() {
            return Err(NotSaved::Empty);
        }
        if text.chars().count() > LONGEST {
            return Err(NotSaved::TooLong);
        }
        if holds_a_key(text) {
            return Err(NotSaved::HoldsAKey);
        }
        let mut all = self.0.iter();
        if let Some(known) = all.find(|known| known.text == text && known.project == project) {
            return Ok(known.id);
        }
        if self.0.len() >= MOST_SAVED_PROMPTS {
            return Err(NotSaved::TooMany);
        }
        let prompt = SavedPrompt {
            id: SavedPromptId::new(),
            project,
            text: text.to_owned(),
        };
        let id = prompt.id;
        self.0.insert(0, prompt);
        Ok(id)
    }

    pub fn forget(&mut self, id: SavedPromptId) -> Option<(usize, SavedPrompt)> {
        let at = self.0.iter().position(|prompt| prompt.id == id)?;
        Some((at, self.0.remove(at)))
    }

    pub fn put_back(&mut self, at: usize, prompt: SavedPrompt) {
        if self.get(prompt.id).is_none() {
            self.0.insert(at.min(self.0.len()), prompt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prompt_is_kept_for_all_projects_or_for_one_and_only_once() {
        let mut prompts = SavedPrompts::default();
        let (shop, bank) = (ProjectId::new(), ProjectId::new());
        let everywhere = prompts.keep("  Run the checks \n", None).unwrap();
        let here = prompts.keep("Deploy to staging", Some(shop)).unwrap();
        assert_eq!(prompts.keep("Run the checks", None), Ok(everywhere));
        let offered = |project| prompts.offered(project).map(|it| it.id).collect::<Vec<_>>();
        assert_eq!(offered(Some(shop)), [here, everywhere]);
        assert_eq!(offered(Some(bank)), [everywhere]);
        assert_eq!(offered(None), [everywhere]);
    }

    #[test]
    fn what_looks_like_a_key_and_what_is_empty_is_not_kept() {
        let mut prompts = SavedPrompts::default();
        let key = format!("deploy with sk-ant-api03-{}", "aB3dE5fG7h".repeat(4));
        assert_eq!(prompts.keep(&key, None), Err(NotSaved::HoldsAKey));
        assert_eq!(prompts.keep(" \n", None), Err(NotSaved::Empty));
        let long = "word ".repeat(LONGEST);
        assert_eq!(prompts.keep(&long, None), Err(NotSaved::TooLong));
        assert!(prompts.is_empty());
        let words = "Fix the total in src/cart.rs,\n\nthen run `cargo test`\tand say why";
        assert!(prompts.keep(words, None).is_ok());
    }

    #[test]
    fn a_forgotten_prompt_comes_back_to_its_place() {
        let mut prompts = SavedPrompts::default();
        for text in ["one", "two", "three"] {
            prompts.keep(text, None).unwrap();
        }
        let before = prompts.clone();
        let two = prompts.offered(None).nth(1).unwrap().id;
        let (at, gone) = prompts.forget(two).unwrap();
        assert_eq!(prompts.offered(None).count(), 2);
        prompts.put_back(at, gone.clone());
        prompts.put_back(at, gone);
        assert_eq!(prompts, before);
    }

    #[test]
    fn prompts_live_in_a_file_and_a_broken_file_is_not_lost() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(SAVED_PROMPTS_FILE);
        assert!(SavedPrompts::load(&file).is_empty());
        let mut prompts = SavedPrompts::default();
        prompts.keep("Run the checks", None).unwrap();
        prompts.save(&file).unwrap();
        assert_eq!(SavedPrompts::load(&file), prompts);

        std::fs::write(&file, "not json").unwrap();
        let mut broken = SavedPrompts::load(&file);
        assert!(broken.is_empty());
        broken.keep("Again", None).unwrap();
        broken.save(&file).unwrap();
        let aside = file.with_extension("unread.json");
        assert_eq!(std::fs::read_to_string(aside).unwrap(), "not json");
        assert_eq!(SavedPrompts::load(&file).offered(None).count(), 1);
    }
}
