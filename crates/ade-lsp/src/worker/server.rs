use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::Program;
use ade_files::RootWatch;
use serde_json::Value;

use super::Question;
use super::counted::Counted;
use crate::able::Able;
use crate::book::Book;
use crate::client::Client;
use crate::error::LspError;
use crate::life::{Keeper, Life};
use crate::pool::Standing;
use crate::process::Process;
use crate::recipe::Recipe;

#[derive(Default)]
pub(super) struct Server {
    pub(super) keeper: Keeper,
    pub(super) book: Book,
    pub(super) able: Able,
    pub(super) process: Option<Process>,
    pub(super) watch: Option<RootWatch>,
    pub(super) program: Option<Program>,
    pub(super) recipe: Option<Recipe>,
    pub(super) said: Vec<String>,
    pub(super) turn: u64,
    pub(super) questions: Vec<Question>,
    pub(super) errands: Vec<String>,
    pub(super) is_restless: bool,
    pub(super) is_silent: bool,
    pub(super) has_read: bool,
    pub(super) owes_a_check: bool,
    pub(super) sought_at: Duration,
    pub(super) pushed: HashMap<PathBuf, Counted>,
    pub(super) pulled: HashMap<PathBuf, Counted>,
    pub(super) looks_at: BTreeMap<PathBuf, Duration>,
}

impl Server {
    pub(super) fn standing(&self) -> Standing {
        match self.keeper.life() {
            Life::Ready if self.is_silent => Standing::Silent,
            Life::Ready if self.is_restless || !self.errands.is_empty() => Standing::Reading,
            Life::Ready => Standing::Ready,
            Life::Seeking | Life::Starting => Standing::Starting,
            Life::Asleep => Standing::Resting,
            Life::Missing => Standing::Missing {
                program: "",
                install: "",
            },
            Life::Fallen { again_at } => Standing::Fallen {
                starts_again: again_at.is_some(),
                said: self.said.clone(),
            },
        }
    }

    pub(super) fn client(&self) -> Option<&Client> {
        let process = self.process.as_ref();
        process
            .filter(|_| self.keeper.life() == Life::Ready)
            .map(|process| &process.client)
    }

    pub(super) fn tell(&self, method: &str, params: Option<&Value>) {
        if let (Some(client), Some(params)) = (self.client(), params) {
            client.tell(method, params);
        }
    }

    pub(super) fn asks(&self, question: Question) {
        let Question {
            path,
            ability,
            method,
            params,
            gives,
        } = question;
        let given = match (self.client(), self.book.page(&path)) {
            (Some(_), Some(_)) if !self.able.can(ability) => Err(LspError::Unable),
            (Some(client), Some(page)) => {
                let asked = client.ask(method, &params(page));
                Ok((asked, Arc::clone(&page.text)))
            }
            (None, _) => Err(LspError::Gone),
            (_, None) => Err(LspError::Nobody),
        };
        gives.send(given).ok();
    }

    pub(super) fn forgets_what_was_told(&mut self) {
        self.able = Able::default();
        self.errands.clear();
        self.is_restless = false;
        self.is_silent = false;
        self.has_read = false;
        self.owes_a_check = false;
        self.pushed.clear();
        self.pulled.clear();
        self.looks_at.clear();
    }

    pub(super) fn forgets_the_process(&mut self) {
        self.watch = None;
        self.forgets_what_was_told();
        for question in self.questions.drain(..) {
            question.gives.send(Err(LspError::Gone)).ok();
        }
    }
}
