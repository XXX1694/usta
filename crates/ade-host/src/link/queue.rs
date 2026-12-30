use std::collections::BTreeMap;

use ade_core::{DraftRefused, QueueAsk};
use tokio::sync::oneshot;
use uuid::Uuid;

use crate::serve::BUILD;
use crate::wire::{Outfit, ToHost};

type Tell = oneshot::Sender<Result<(), DraftRefused>>;

fn is_lost_on(build: &str, ask: &QueueAsk) -> bool {
    build != BUILD && ask.wants.is_lost_on_an_earlier_host()
}

#[derive(Default)]
pub(super) struct Queue {
    outfit: Option<Outfit>,
    asked: BTreeMap<Uuid, (QueueAsk, Tell)>,
}

impl Queue {
    pub(super) fn wears(&mut self, outfit: Outfit) -> ToHost {
        self.outfit = Some(outfit.clone());
        ToHost::Outfit(outfit)
    }

    pub(super) fn keeps(&mut self, ask: QueueAsk, tell: Tell) {
        self.asked.insert(ask.request, (ask, tell));
    }

    pub(super) fn asks(&mut self, ask: QueueAsk, tell: Tell, build: &str) -> Option<ToHost> {
        if is_lost_on(build, &ask) {
            let _ = tell.send(Err(DraftRefused::HostIsEarlier));
            return None;
        }
        self.keeps(ask.clone(), tell);
        Some(ToHost::Queue(ask))
    }

    pub(super) fn again(&mut self, build: &str) -> Vec<ToHost> {
        let lost = self
            .asked
            .extract_if(.., |_, (ask, _)| is_lost_on(build, ask));
        for (_, (_, tell)) in lost {
            let _ = tell.send(Err(DraftRefused::HostIsEarlier));
        }
        let outfit = self.outfit.iter().cloned().map(ToHost::Outfit);
        let asked = self.asked.values().map(|(ask, _)| ask.clone());
        outfit.chain(asked.map(ToHost::Queue)).collect()
    }

    pub(super) fn hears(&mut self, request: Uuid, refused: Option<DraftRefused>) {
        if let Some((_, tell)) = self.asked.remove(&request) {
            let _ = tell.send(refused.map_or(Ok(()), Err));
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::forge::{Author, IssueId, IssueLink, Repo, Standing};
    use ade_core::{
        ProjectId, QueueDo, QueueDraft, QueueTaskId, RoutineDays, RoutineDo, RoutineDraft,
        TaskIssue,
    };

    use super::*;

    #[test]
    fn what_nobody_answered_is_asked_again_and_only_that() {
        let mut queue = Queue::default();
        let (tell, mut told) = oneshot::channel();
        let (first, second) = (
            QueueAsk::new(QueueDo::Pause),
            QueueAsk::new(QueueDo::Resume),
        );
        queue.asks(first.clone(), tell, BUILD);
        queue.asks(second.clone(), oneshot::channel().0, BUILD);
        queue.hears(first.request, Some(DraftRefused::Empty));
        assert_eq!(told.try_recv(), Ok(Err(DraftRefused::Empty)));
        assert_eq!(queue.again(BUILD), [ToHost::Queue(second)]);
    }

    const EARLIER: &str = "0.0.1";

    fn plain() -> QueueDraft {
        QueueDraft::new(ProjectId::new(), "Round the total")
    }

    fn from_an_issue() -> QueueDraft {
        let repo = Repo::at("git@github.com:harbor/app.git").unwrap();
        let issue = TaskIssue {
            link: IssueLink {
                id: IssueId { repo, number: 12 },
                title: "Percent".to_owned(),
                closed_at: None,
            },
            author: Author {
                login: "devon".to_owned(),
                standing: Standing::Outsider,
            },
            text: "Type 120.".to_owned(),
            branch: "issue-12".to_owned(),
        };
        QueueDraft {
            issue: Some(Box::new(issue)),
            ..plain()
        }
    }

    fn at_nine(task: QueueDraft) -> RoutineDo {
        RoutineDo::Add(RoutineDraft {
            task,
            days: RoutineDays::Every,
            clock: chrono::NaiveTime::MIN,
        })
    }

    #[test]
    fn an_earlier_host_is_not_asked_for_what_it_would_lose() {
        for (wants, is_lost) in [
            (QueueDo::Several(vec![plain(), plain()]), true),
            (QueueDo::Add(from_an_issue()), true),
            (QueueDo::Edit(QueueTaskId::new(), from_an_issue()), true),
            (QueueDo::Routine(at_nine(from_an_issue())), true),
            (QueueDo::Add(plain()), false),
            (QueueDo::Routine(at_nine(plain())), false),
            (QueueDo::Resume, false),
        ] {
            let (mut queue, ask) = (Queue::default(), QueueAsk::new(wants));
            let (tell, mut told) = oneshot::channel();
            let said = queue.asks(ask.clone(), tell, EARLIER);
            assert_eq!(said.is_none(), is_lost, "{ask:?}");
            let refused = told.try_recv().ok();
            let expected = is_lost.then_some(Err(DraftRefused::HostIsEarlier));
            assert_eq!(refused, expected, "{ask:?}");
            assert_eq!(queue.again(BUILD).is_empty(), is_lost, "not sent later");
            assert!(queue.asks(ask, oneshot::channel().0, BUILD).is_some());
        }
    }

    #[test]
    fn what_waited_for_a_host_is_refused_when_an_earlier_one_answers() {
        let mut queue = Queue::default();
        let (tell, mut told) = oneshot::channel();
        let pause = QueueAsk::new(QueueDo::Pause);
        queue.keeps(QueueAsk::new(QueueDo::Several(vec![plain()])), tell);
        queue.keeps(pause.clone(), oneshot::channel().0);
        assert_eq!(queue.again(EARLIER), [ToHost::Queue(pause.clone())]);
        assert_eq!(told.try_recv(), Ok(Err(DraftRefused::HostIsEarlier)));
        assert_eq!(queue.again(BUILD), [ToHost::Queue(pause)]);
    }
}
