use std::collections::HashMap;

use ade_core::ProjectId;

#[derive(Default)]
pub(super) struct Surveys(HashMap<ProjectId, Option<bool>>);

impl Surveys {
    pub(super) fn begin(&mut self, project: ProjectId, measure: bool) -> bool {
        match self.0.get_mut(&project) {
            Some(asked) => {
                *asked = Some(measure || asked.unwrap_or_default());
                false
            }
            None => {
                self.0.insert(project, None);
                true
            }
        }
    }

    pub(super) fn is_under_way(&self, project: ProjectId) -> bool {
        self.0.contains_key(&project)
    }

    pub(super) fn end(&mut self, project: ProjectId) -> Option<bool> {
        self.0.remove(&project).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_survey_asked_for_during_another_is_made_after_it() {
        let (harbor, atlas) = (ProjectId::new(), ProjectId::new());
        let mut surveys = Surveys::default();
        assert!(surveys.begin(harbor, true));
        assert!(!surveys.begin(harbor, false));
        assert!(surveys.begin(atlas, false));
        assert_eq!(surveys.end(harbor), Some(false));
        assert_eq!(surveys.end(atlas), None);
        assert!(surveys.begin(harbor, false));
    }

    #[test]
    fn one_survey_answers_everyone_who_asked_and_measures_if_anyone_did() {
        let harbor = ProjectId::new();
        let mut surveys = Surveys::default();
        assert!(surveys.begin(harbor, false));
        assert!(!surveys.begin(harbor, true));
        assert!(!surveys.begin(harbor, false));
        assert_eq!(surveys.end(harbor), Some(true));
    }
}
