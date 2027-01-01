use serde::{Deserialize, Serialize};

use super::QueuedTask;
use crate::forge::{Author, IssueLink, Standing};
use crate::session::title_of;
use crate::strangers::Strangers;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskIssue {
    pub link: IssueLink,
    pub author: Author,
    pub text: String,
    pub branch: String,
}

impl TaskIssue {
    pub fn others(&self) -> Option<Strangers> {
        let is_mine = self.author.standing == Standing::Me;
        (!is_mine).then(|| Strangers::person(&self.author.login))
    }
}

impl QueuedTask {
    pub fn name(&self) -> String {
        let untouched = self.issue.as_ref().map(|issue| &issue.link);
        let untouched = untouched.filter(|link| self.text.trim() == link.asks_for_work());
        match untouched.filter(|link| !link.title.trim().is_empty()) {
            Some(link) => {
                let title = title_of(&link.title).unwrap_or_default();
                format!("{title} #{}", link.id.number)
            }
            None => title_of(&self.text).unwrap_or_else(|| self.text.trim().to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::{IssueId, Repo};
    use crate::queue::QueueDraft;
    use crate::{ProjectId, time};

    fn issue(standing: Standing) -> TaskIssue {
        let repo = Repo::at("https://github.com/harbor/app").unwrap();
        TaskIssue {
            link: IssueLink {
                id: IssueId { repo, number: 12 },
                title: "Percent field accepts 120".to_owned(),
                closed_at: None,
                told_at: None,
            },
            author: Author {
                login: "devon".to_owned(),
                standing,
            },
            text: "Type 120.".to_owned(),
            branch: "issue-12-percent-field-accepts".to_owned(),
        }
    }

    fn task(text: &str) -> QueuedTask {
        let mut draft = QueueDraft::new(ProjectId::new(), text);
        draft.issue = Some(Box::new(issue(Standing::Outsider)));
        QueuedTask::new(draft, 0, time::now())
    }

    #[test]
    fn a_task_is_called_by_its_issue_until_the_person_writes_more() {
        assert_eq!(
            task("Work on issue 12").name(),
            "Percent field accepts 120 #12"
        );
        let more = "Work on issue 12, the server only";
        assert_eq!(task(more).name(), more);
    }

    #[test]
    fn only_the_text_of_somebody_else_is_watched() {
        assert_eq!(issue(Standing::Me).others(), None);
        let others = issue(Standing::Insider).others().unwrap();
        assert!(others.are_watched());
    }
}
