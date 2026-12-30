use std::path::Path;

use ade_core::given::{self, Given};
use ade_core::{QueueReason, QueuedTask, SessionId, TaskIssue};
use ade_forge::asks::{name_of_the_file, text_of_an_issue};

use super::drive::{Drive, said};

pub(super) fn is_given(
    issue: &TaskIssue,
    (data, root): (&Path, &Path),
    session: SessionId,
) -> Result<(), QueueReason> {
    let (name, from) = name_of_the_file(&issue.link.id, &issue.author);
    let text = text_of_an_issue(&issue.link.title, &issue.text);
    let what = given::letter(&text, &ade_git::secrets_of(root));
    let given = Given {
        name: &name,
        from: &from,
        what: &what,
    };
    let written = given::write_once(data, session, given);
    written
        .map(drop)
        .map_err(|error| QueueReason::Copy(error.to_string()))
}

impl Drive {
    pub(super) async fn links_the_issue(&self, task: &QueuedTask, session: SessionId) {
        let Some(link) = task.issue.as_ref().map(|issue| issue.link.clone()) else {
            return;
        };
        let kept = self
            .desk
            .asks(move |store| store.keep_issue(session, &link));
        said(kept.await);
    }
}
