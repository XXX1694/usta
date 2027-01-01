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
    use std::collections::VecDeque;

    use ade_core::forge::{Author, IssueId, IssueLink, Repo, Standing};
    use ade_core::{
        ProjectId, QueueDo, QueueDraft, QueueTaskId, QueuedTask, RoutineDays, RoutineDo,
        RoutineDraft, Store, TaskIssue, time,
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
                told_at: None,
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

    struct Dice(u64);

    impl Dice {
        fn throws(&mut self, sides: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(self.0 >> 33).unwrap() % sides
        }
    }

    fn is_done(store: &Store, said: &ToHost) -> Option<Uuid> {
        let ToHost::Queue(ask) = said else {
            return None;
        };
        let QueueDo::Add(draft) = &ask.wants else {
            return None;
        };
        let task = QueuedTask::new(draft.clone(), 0, time::now());
        store.put_in_the_queue(&task, ask.request).unwrap();
        Some(ask.request)
    }

    #[test]
    fn a_task_whose_answer_got_lost_is_added_once() {
        for seed in 0..200 {
            let mut dice = Dice(seed);
            let store = Store::open_in_memory().unwrap();
            let mut queue = Queue::default();
            let (mut way, mut answers) = (VecDeque::new(), VecDeque::new());
            let mut tells = Vec::new();
            for _ in 0..60 {
                match dice.throws(8) {
                    0 => {
                        answers.clear();
                        way = queue.again(BUILD).into();
                    }
                    1 | 2 => {
                        let draft = QueueDraft::new(ProjectId::new(), format!("{}", tells.len()));
                        let (tell, told) = oneshot::channel();
                        tells.push(told);
                        way.extend(queue.asks(QueueAsk::new(QueueDo::Add(draft)), tell, BUILD));
                    }
                    3..=5 => answers.extend(way.pop_front().and_then(|it| is_done(&store, &it))),
                    _ => answers
                        .pop_front()
                        .into_iter()
                        .for_each(|it| queue.hears(it, None)),
                }
            }
            for said in queue.again(BUILD) {
                let request = is_done(&store, &said).unwrap();
                queue.hears(request, None);
            }
            let kept = store.queue().unwrap();
            let mut added: Vec<usize> = kept.iter().map(|it| it.text.parse().unwrap()).collect();
            added.sort_unstable();
            assert!(added.into_iter().eq(0..tells.len()), "seed {seed}");
            let answered = tells.iter_mut().all(|told| told.try_recv() == Ok(Ok(())));
            assert!(answered, "everybody who asked was answered, seed {seed}");
        }
    }
}
