use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::task::{Context, Poll};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use ade_core::Program;
use ade_files::{Span, Spans};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::applying::Applying;
use crate::ask::{Lead, Mistake, Symbol, Target, Told, symbols, targets, told};
use crate::book::Page;
use crate::client::Asked;
use crate::error::LspError;
use crate::offer::{Offer, Offers, Rewritten, formed, offers, rewritten, spans};
use crate::place::Lines;
use crate::recipe::{Recipe, Tongue};
use crate::uri;
use crate::worker::{Job, Question, Worker};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub root: PathBuf,
    pub tongue: Tongue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    Missing {
        program: &'static str,
        install: &'static str,
    },
    Starting,
    Reading,
    Ready,
    Silent,
    Resting,
    Fallen {
        starts_again: bool,
        said: Vec<String>,
    },
}

#[derive(Debug)]
pub enum Event {
    Standing(Key, Standing),
    Mistakes {
        path: PathBuf,
        of: Arc<str>,
        mistakes: Vec<Mistake>,
    },
    Rewrites(Result<Vec<Rewritten>, LspError>, Applying),
}

pub type Finds = Box<dyn Fn(&Key, &Recipe) -> Option<Program> + Send + Sync>;

pub const PATIENCE: Duration = Duration::from_secs(30);

pub struct Ways {
    pub finds: Finds,
    pub at_most: usize,
    pub patience: Duration,
}

type Reads<T> = Box<dyn FnOnce(Value, &str) -> Result<T, LspError> + Send>;

enum Waits {
    ToAsk(oneshot::Receiver<Result<(Asked, Arc<str>), LspError>>),
    ToHear(Asked, Arc<str>),
}

pub struct Answer<T> {
    waits: Waits,
    reads: Option<Reads<T>>,
}

pub struct Servers {
    jobs: Sender<Job>,
    worker: Option<JoinHandle<()>>,
}

impl<T> Future for Answer<T> {
    type Output = Result<T, LspError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        loop {
            match &mut self.waits {
                Waits::ToAsk(asked) => match Pin::new(asked).poll(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(Ok(Ok((asked, text)))) => self.waits = Waits::ToHear(asked, text),
                    Poll::Ready(Ok(Err(error))) => return Poll::Ready(Err(error)),
                    Poll::Ready(Err(_)) => return Poll::Ready(Err(LspError::Gone)),
                },
                Waits::ToHear(asked, text) => {
                    let Poll::Ready(answer) = Pin::new(asked).poll(cx) else {
                        return Poll::Pending;
                    };
                    let text = Arc::clone(text);
                    let reads = self.reads.take();
                    return Poll::Ready(answer.and_then(|answer| {
                        let reads = reads.ok_or(LspError::Odd)?;
                        reads(answer, &text)
                    }));
                }
            }
        }
    }
}

impl<T> Unpin for Answer<T> {}

impl<T> Answer<T> {
    pub fn wait(mut self) -> Result<T, LspError> {
        let (_, never) = oneshot::channel();
        let (asked, text) = match std::mem::replace(&mut self.waits, Waits::ToAsk(never)) {
            Waits::ToAsk(asked) => asked.blocking_recv().map_err(|_| LspError::Gone)??,
            Waits::ToHear(asked, text) => (asked, text),
        };
        let reads = self.reads.take().ok_or(LspError::Odd)?;
        reads(asked.wait()?, &text)
    }
}

fn at(page: &Page, path: &Path, offset: usize) -> Value {
    json!({
        "textDocument": { "uri": uri::of(path) },
        "position": Lines::of(&page.text).position(offset).told(),
    })
}

impl Servers {
    pub fn new(ways: Ways, tells: impl Fn(Event) + Send + Sync + 'static) -> Self {
        let (jobs, to_do) = channel();
        let worker = Worker::new(ways, jobs.clone(), Arc::new(tells));
        Self {
            jobs,
            worker: Some(thread::spawn(move || worker.works(&to_do))),
        }
    }

    fn sends(&self, job: Job) {
        self.jobs.send(job).ok();
    }

    pub fn opens(
        &self,
        path: &Path,
        within: &Path,
        text: impl FnOnce() -> Arc<str> + Send + 'static,
    ) {
        self.sends(Job::Opens {
            path: path.to_owned(),
            within: within.to_owned(),
            text: Box::new(text),
        });
    }

    pub fn changes(&self, path: &Path, text: impl FnOnce() -> Arc<str> + Send + 'static) {
        self.sends(Job::Changes {
            path: path.to_owned(),
            text: Box::new(text),
        });
    }

    pub fn is_saved(&self, path: &Path) {
        self.sends(Job::IsSaved(path.to_owned()));
    }

    pub fn closes(&self, path: &Path) {
        self.sends(Job::Closes(path.to_owned()));
    }

    pub fn changed_on_the_disk(&self, paths: Vec<PathBuf>) {
        self.sends(Job::ChangedOnTheDisk(paths));
    }

    pub fn agents_work_in(&self, folders: BTreeSet<PathBuf>) {
        self.sends(Job::AgentsWorkIn(folders));
    }

    pub fn asks_again(&self, key: Key) {
        self.sends(Job::AsksAgain(key));
    }

    pub fn seeks_again(&self, key: Key) {
        self.sends(Job::SeeksAgain(key));
    }

    pub fn leaves(&self, root: &Path, within: Duration) -> oneshot::Receiver<()> {
        let (gives, given) = oneshot::channel();
        self.sends(Job::Leaves {
            root: root.to_owned(),
            within,
            gives,
        });
        given
    }

    pub fn leaves_what_is_gone(&self) {
        self.sends(Job::LeavesTheGone);
    }

    pub(crate) fn asks<T>(
        &self,
        path: &Path,
        (ability, method): (&'static str, &'static str),
        params: impl FnOnce(&Page) -> Value + Send + 'static,
        reads: impl FnOnce(Value, &str) -> T + Send + 'static,
    ) -> Answer<T> {
        self.asks_and_judges(path, (ability, method), params, move |answer, text| {
            Ok(reads(answer, text))
        })
    }

    fn asks_and_judges<T>(
        &self,
        path: &Path,
        (ability, method): (&'static str, &'static str),
        params: impl FnOnce(&Page) -> Value + Send + 'static,
        reads: impl FnOnce(Value, &str) -> Result<T, LspError> + Send + 'static,
    ) -> Answer<T> {
        let (gives, given) = oneshot::channel();
        self.sends(Job::Asks(Question {
            path: path.to_owned(),
            ability,
            method,
            params: Box::new(params),
            gives,
        }));
        Answer {
            waits: Waits::ToAsk(given),
            reads: Some(Box::new(reads)),
        }
    }

    pub fn leads(&self, path: &Path, offset: usize, to: Lead) -> Answer<Vec<Target>> {
        let of = path.to_owned();
        let params = move |page: &Page| {
            let mut params = at(page, &of, offset);
            if to == Lead::References {
                params["context"] = json!({ "includeDeclaration": false });
            }
            params
        };
        self.asks(path, (to.ability(), to.method()), params, |answer, _| {
            targets(&answer)
        })
    }

    pub fn tells_of(&self, path: &Path, offset: usize) -> Answer<Option<Told>> {
        let of = path.to_owned();
        self.asks(
            path,
            ("hoverProvider", "textDocument/hover"),
            move |page| at(page, &of, offset),
            |answer, text| told(&answer, text),
        )
    }

    pub fn symbols(&self, path: &Path) -> Answer<Vec<Symbol>> {
        let (of, read) = (path.to_owned(), path.to_owned());
        self.asks(
            path,
            ("documentSymbolProvider", "textDocument/documentSymbol"),
            move |_| json!({ "textDocument": { "uri": uri::of(&of) } }),
            move |answer, _| symbols(&answer, &read),
        )
    }

    pub fn symbols_named(&self, beside: &Path, typed: &str) -> Answer<Vec<Symbol>> {
        let (typed, read) = (typed.to_owned(), beside.to_owned());
        self.asks(
            beside,
            ("workspaceSymbolProvider", "workspace/symbol"),
            move |_| json!({ "query": typed }),
            move |answer, _| symbols(&answer, &read),
        )
    }

    pub fn offers(&self, path: &Path, offset: usize) -> Answer<Offers> {
        const INVOKED: u8 = 1;
        let of = path.to_owned();
        let params = move |page: &Page| {
            let mut params = at(page, &of, offset);
            params["context"] = json!({ "triggerKind": INVOKED });
            params
        };
        self.asks(
            path,
            ("completionProvider", "textDocument/completion"),
            params,
            |answer, text| offers(&answer, text),
        )
    }

    pub fn brings_along(&self, path: &Path, offer: &Offer) -> Answer<Vec<Span>> {
        let raw = offer.raw.clone();
        self.asks(
            path,
            ("completionProvider", "completionItem/resolve"),
            move |_| raw,
            |answer, text| spans(answer.get("additionalTextEdits"), &Lines::of(text)),
        )
    }

    pub fn renames(&self, path: &Path, offset: usize, name: &str) -> Answer<Vec<Rewritten>> {
        let (of, name) = (path.to_owned(), name.to_owned());
        let params = move |page: &Page| {
            let mut params = at(page, &of, offset);
            params["newName"] = json!(name);
            params
        };
        let asked = ("renameProvider", "textDocument/rename");
        self.asks_and_judges(path, asked, params, |answer, _| rewritten(&answer))
    }

    pub fn forms(&self, path: &Path, tab: usize, by_spaces: bool) -> Answer<Spans> {
        let of = path.to_owned();
        let params = move |_: &Page| {
            json!({
                "textDocument": { "uri": uri::of(&of) },
                "options": { "tabSize": tab, "insertSpaces": by_spaces },
            })
        };
        let asked = ("documentFormattingProvider", "textDocument/formatting");
        self.asks(path, asked, params, |answer, text| formed(&answer, text))
    }

    pub fn ends(mut self) {
        self.sends(Job::Ends);
        if let Some(worker) = self.worker.take() {
            worker.join().ok();
        }
    }
}

impl Drop for Servers {
    fn drop(&mut self) {
        self.sends(Job::Ends);
    }
}
