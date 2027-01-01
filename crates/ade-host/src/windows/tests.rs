use std::collections::VecDeque;

use ade_core::{QueueRules, SessionId};

use super::*;
use crate::letters::Letters;
use crate::wire::ToHost;

const DAYS: u64 = 1_000;
const ROUNDS: usize = 150;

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

enum Answer {
    Heard(u64),
    Refused(u64),
}

struct Day {
    dice: Dice,
    windows: Windows,
    clerk: Clerk,
    window: WindowId,
    letters: Letters,
    on_the_way: VecDeque<(u64, Vec<u8>)>,
    on_the_old_line: VecDeque<(u64, Vec<u8>)>,
    answers: VecDeque<Answer>,
    said: Vec<SessionId>,
    refused: usize,
    lost: usize,
}

impl Day {
    fn begins(seed: u64, bus: &EventBus) -> Self {
        let mut day = Self {
            dice: Dice(seed),
            windows: Windows::on(bus.clone()),
            clerk: Clerk::sits_down(bus.clone(), None, None),
            window: WindowId::new(),
            letters: Letters::default(),
            on_the_way: VecDeque::new(),
            on_the_old_line: VecDeque::new(),
            answers: VecDeque::new(),
            said: Vec::new(),
            refused: 0,
            lost: 0,
        };
        day.connects_again();
        day
    }

    fn connects_again(&mut self) {
        let left = std::mem::take(&mut self.on_the_way);
        if self.dice.throws(2) == 0 {
            self.on_the_old_line = left;
        }
        self.answers.clear();
        let mut told = None;
        let outbox = Arc::<Outbox>::default();
        let ledger = self.clerk.ledger();
        let welcome = |heard, refused: Vec<u64>, _| {
            told = Some((heard, refused));
            ToWindow::Heard(heard)
        };
        self.windows.welcomes(self.window, &outbox, ledger, welcome);
        let (heard, refused) = told.unwrap();
        self.lost += self.letters.were_refused(&refused).len();
        for said in self.letters.again(heard) {
            self.sends(said);
        }
    }

    fn sends(&mut self, said: ToHost) {
        let ToHost::Publish(number, written) = said else {
            unreachable!("a letter is published");
        };
        self.on_the_way.push_back((number, written));
    }

    fn says(&mut self) {
        let event = if self.dice.throws(5) == 0 {
            self.refused += 1;
            BusEvent::QueueState(Arc::new(QueueRules::default()))
        } else {
            let session = SessionId::new();
            self.said.push(session);
            BusEvent::SessionDeleted(session)
        };
        let letter = self.letters.writes(&event).unwrap();
        self.sends(letter);
    }

    fn arrives(&mut self) {
        let Some((number, written)) = self.on_the_way.pop_front() else {
            return;
        };
        let window = Some(self.window);
        let answer = match self.windows.says(window, number, &written, &self.clerk) {
            Ok(heard) => Answer::Heard(heard),
            Err(_) => Answer::Refused(number),
        };
        self.answers.push_back(answer);
    }

    fn arrives_late(&mut self) {
        if let Some((number, written)) = self.on_the_old_line.pop_front() {
            let window = Some(self.window);
            let _ = self.windows.says(window, number, &written, &self.clerk);
        }
    }

    fn is_answered(&mut self) {
        match self.answers.pop_front() {
            Some(Answer::Heard(number)) => self.letters.were_heard(number),
            Some(Answer::Refused(number)) => {
                self.lost += usize::from(self.letters.was_refused(number).is_some());
            }
            None => {}
        }
    }

    fn passes(&mut self) {
        for _ in 0..ROUNDS {
            match self.dice.throws(14) {
                0 => self.connects_again(),
                1..=4 => self.says(),
                5..=8 => self.arrives(),
                9 | 10 => self.arrives_late(),
                _ => self.is_answered(),
            }
        }
        self.connects_again();
        while !self.on_the_way.is_empty() || !self.answers.is_empty() {
            self.arrives();
            self.is_answered();
        }
    }
}

#[tokio::test]
async fn a_line_that_breaks_anywhere_loses_no_word_and_says_none_twice() {
    for seed in 0..DAYS {
        let bus = EventBus::default();
        let mut heard = bus.queue(|event| matches!(event, BusEvent::SessionDeleted(_)));
        let mut day = Day::begins(seed, &bus);
        day.passes();
        assert!(day.letters.is_empty(), "nothing waits, seed {seed}");
        assert_eq!(day.lost, day.refused, "each refusal is told once, {seed}");
        day.clerk.finishes().await;
        let mut taken = Vec::new();
        while taken.len() < day.said.len() {
            let Some(BusEvent::SessionDeleted(session)) = heard.recv().await else {
                unreachable!("only these were waited for");
            };
            taken.push(session);
        }
        assert_eq!(taken, day.said, "in their order, seed {seed}");
        let after = SessionId::new();
        bus.publish(BusEvent::SessionDeleted(after));
        let next = heard.recv().await;
        assert!(
            matches!(next, Some(BusEvent::SessionDeleted(it)) if it == after),
            "one was said twice, seed {seed}"
        );
    }
}
