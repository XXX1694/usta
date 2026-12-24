use super::Live;
use super::asks::{Answer, Ask};
use crate::visit::Visit;

impl Live {
    pub(super) fn is_asked_again(&mut self, visit: &Visit, answer: Answer) -> Option<Answer> {
        let known = self.asks.iter().position(|ask| ask.visit().is_about(visit));
        if let Some(at) = known {
            match &mut self.asks[at] {
                Ask::Permission {
                    visit: last,
                    answer: held @ Some(_),
                    ..
                }
                | Ask::Questions {
                    visit: last,
                    answer: held @ Some(_),
                    ..
                } => {
                    last.clone_from(visit);
                    if let Some(gone) = held.replace(answer) {
                        let _ = gone.send(None);
                    }
                    return None;
                }
                _ => {
                    self.asks.remove(at);
                }
            }
        }
        match self.gate.as_mut() {
            Some(run) => run.is_asked_again(visit, answer),
            None => Some(answer),
        }
    }
}
