use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::fact::Line;
use crate::model::Effort;
use crate::rested::let_go;
use crate::session::{AgentStatus, DiffStat, GateStatus, PermissionMode, TaskSession};
use crate::strangers::Strangers;
use crate::trouble::Trouble;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "to", rename_all = "snake_case")]
pub enum SessionChange {
    Settled {
        status: AgentStatus,
        note: Line,
        trouble: Option<Trouble>,
    },
    LetGo,
    Noted(Line),
    Eased,
    Mode(PermissionMode),
    Effort(Effort),
    Model(String),
    Git {
        branch: String,
        diff: DiffStat,
    },
    Root(PathBuf),
    Reads(Strangers),
}

impl SessionChange {
    pub fn on(&self, known: &TaskSession) -> Option<TaskSession> {
        let mut session = known.clone();
        match self {
            SessionChange::Settled {
                status,
                note,
                trouble,
            } => {
                let is_so = known.agent_status == *status
                    && known.activity.as_deref() == Some(note.text())
                    && known.trouble == *trouble;
                if is_so {
                    return None;
                }
                session.agent_status = *status;
                session.may_have_come_to_rest(known.agent_status);
                if status.is_ended() && known.gate_status == GateStatus::Running {
                    session.gate_status = GateStatus::NotRun;
                }
                session.does(note.clone());
                session.asks_for_nothing();
                session.trouble.clone_from(trouble);
            }
            SessionChange::LetGo => {
                if !known.is_active() {
                    return None;
                }
                session = let_go(session);
            }
            SessionChange::Noted(note) => session.does(note.clone()),
            SessionChange::Eased => {
                let trouble = session.trouble.as_mut()?;
                if trouble.is_over {
                    return None;
                }
                trouble.is_over = true;
            }
            SessionChange::Mode(mode) => {
                session.permission_mode = *mode;
                session.agent_mode = None;
            }
            SessionChange::Effort(effort) => {
                if known.effort == Some(*effort) {
                    return None;
                }
                session.effort = Some(*effort);
            }
            SessionChange::Model(model) => session.model = Some(model.clone()),
            SessionChange::Git { branch, diff } => {
                if known.branch.as_ref() == Some(branch) && known.diff == *diff {
                    return None;
                }
                session.branch = Some(branch.clone());
                session.diff = *diff;
            }
            SessionChange::Reads(others) => {
                let strangers = session.strangers.get_or_insert_default();
                strangers.meet(others);
                if session.strangers == known.strangers {
                    return None;
                }
            }
            SessionChange::Root(root) => {
                session.project_root.clone_from(root);
                return Some(session);
            }
        }
        session.touch();
        Some(session)
    }
}

#[cfg(test)]
mod tests {
    use ade_words::Told;

    use super::*;
    use crate::trouble::Cause;

    fn known() -> TaskSession {
        let mut session = TaskSession::new("Checkout", "Fix it", "/work/harbor");
        session.agent_status = AgentStatus::Working;
        session.gate_status = GateStatus::Running;
        session
    }

    #[test]
    fn a_change_touches_what_it_names_and_leaves_the_rest_to_others() {
        let known = known();
        let changes = [
            SessionChange::Noted(Told::Resuming.into()),
            SessionChange::Mode(PermissionMode::Plan),
            SessionChange::Effort(Effort::Max),
            SessionChange::Model("Opus".to_owned()),
            SessionChange::Git {
                branch: "fix".to_owned(),
                diff: DiffStat {
                    added: 1,
                    removed: 2,
                    files: 3,
                },
            },
            SessionChange::Reads(Strangers::person("devon")),
            SessionChange::Root("/work/other".into()),
        ];
        let mut all = known.clone();
        for change in &changes {
            let mut other = change.on(&known).unwrap();
            assert_ne!(other, known, "{change:?}");
            other.updated_at = known.updated_at;
            let told = serde_json::to_string(change).unwrap();
            let read: SessionChange = serde_json::from_str(&told).unwrap();
            assert_eq!(&read, change);
            all = change.on(&all).unwrap();
        }
        assert_eq!(all.effort, Some(Effort::Max));
        assert_eq!(all.permission_mode, PermissionMode::Plan);
        assert_eq!(all.branch.as_deref(), Some("fix"));
        assert_eq!(all.agent_status, known.agent_status);
        assert_eq!(all.title, known.title);
    }

    #[test]
    fn text_of_somebody_new_takes_the_trust_away_and_known_text_does_not() {
        let by = |login: &str| SessionChange::Reads(Strangers::person(login));
        let mut read = by("devon").on(&known()).unwrap();
        assert!(read.strangers.as_ref().unwrap().are_watched());
        read.strangers.as_mut().unwrap().trust();
        assert_eq!(by("devon").on(&read), None);
        let read = by("maria").on(&read).unwrap();
        assert!(read.strangers.unwrap().are_watched());
    }

    #[test]
    fn what_is_so_already_is_no_change() {
        let trouble = Trouble::new(Cause::Cut);
        let settled = SessionChange::Settled {
            status: AgentStatus::Failed,
            note: Told::EndedWhenUstaQuit.into(),
            trouble: Some(trouble),
        };
        let once = settled.on(&known()).unwrap();
        assert_eq!(once.gate_status, GateStatus::NotRun, "nobody runs it now");
        assert_eq!(settled.on(&once), None);
        let eased = SessionChange::Eased.on(&once).unwrap();
        assert!(
            eased
                .trouble
                .as_ref()
                .is_some_and(|trouble| trouble.is_over)
        );
        assert_eq!(SessionChange::Eased.on(&eased), None);
        assert_eq!(SessionChange::Eased.on(&known()), None);
        let effort = SessionChange::Effort(Effort::Low);
        assert_eq!(effort.on(&effort.on(&eased).unwrap()), None);
    }
}
