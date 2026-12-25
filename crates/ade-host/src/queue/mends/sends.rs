use ade_core::enclosed::enclose;
use ade_core::forge::Try;
use ade_core::given::{self, Given};
use ade_core::{QueueSend, SendState, SendWhy, TaskSession, TerminalId, time};
use ade_forge::Fall;
use ade_forge::asks::to_mend;
use tokio::task::spawn_blocking;

use super::super::Word;
use super::MendWord;
use crate::own_words::OwnWords;
use crate::queue::drive::Drive;

fn send(key: String) -> QueueSend {
    QueueSend {
        key,
        task_id: None,
        run: 0,
        why: SendWhy::Repair,
        state: SendState::Planned,
        prompt_id: None,
        planned_at: time::now(),
        typed_at: None,
        heard_at: None,
    }
}

impl Drive {
    pub(super) async fn sends_the_logs(
        &mut self,
        session: &TaskSession,
        terminal: TerminalId,
        made: Try,
    ) {
        let id = session.id;
        let Some(mend) = self.mends.known.get(&id) else {
            return;
        };
        let falls: Vec<Fall> = mend.falls_here().to_vec();
        let key = mend.repair.key(&made.head);
        let checks: Vec<&str> = made.fell.iter().map(|fell| fell.check.as_str()).collect();
        let words = to_mend(&mend.repair.pr, &made.head, &checks);
        let data = self.grounds.data.clone();
        let written = spawn_blocking(move || {
            let files = falls.iter().map(|fall| {
                let given = Given {
                    name: &fall.label.name,
                    from: &fall.label.from,
                    what: &fall.log,
                };
                given::write(&data, id, given)
            });
            files.collect::<Result<Vec<_>, _>>()
        });
        let files = match written.await {
            Ok(Ok(files)) => files,
            Ok(Err(error)) => {
                tracing::warn!(%error, "a log for the agent was not written");
                return;
            }
            Err(_) => return,
        };
        let text = enclose(&words, files.iter().map(|file| file.to_string_lossy()));
        if let Some(mend) = self.mends.known.get_mut(&id) {
            mend.is_sending = true;
            mend.typed = Some(text.clone());
        }
        let (desk, own, session) = (self.desk.clone(), self.own.clone(), session.clone());
        tokio::spawn(async move {
            let words = OwnWords::of_a_repair(text);
            let how = desk.delivers(send(key), &words, terminal, &session).await;
            let _ = own.send(Word::Mend(MendWord::Sent(id, made, how)));
        });
    }
}
