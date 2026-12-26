use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use ade_core::forge::{Followed, Kind, Pr, PrId};
use ade_core::ids::SessionId;
use ade_core::lack::Lack;
use ade_core::time;

use super::rota::{Ask, News, Place, Rota};
use crate::door::{Door, Read};

const LOOKS_AT_LEAST: Duration = Duration::from_secs(60);

pub trait Doors: Send + Sync {
    fn door(&self, kind: Kind) -> Result<Arc<dyn Door>, Lack>;
    fn is_in_the_history(&self, root: &Path, sha: &str) -> bool;

    fn can_install(&self) -> bool {
        false
    }
}

enum Word {
    LooksAt(SessionId, Option<Place>),
    Remembers(SessionId, Box<Followed>),
    Shows(Option<SessionId>),
    Window(bool),
    Numbered(SessionId, PrId),
    Pushed(SessionId),
    WaitsForNewChecks(SessionId, String),
    Again(SessionId),
    Soon(PrId, Vec<i64>),
    Found(SessionId, Place, Result<Vec<PrId>, Lack>),
    Read(PrId, Box<Result<Read<Pr>, Lack>>),
    Leaves,
}

pub struct Keeper {
    tells: Sender<Word>,
}

impl Keeper {
    pub fn start(doors: Arc<dyn Doors>, hears: impl Fn(News) + Send + 'static) -> io::Result<Self> {
        let (tells, words) = channel();
        let answers = tells.clone();
        thread::Builder::new()
            .name("usta-forge".to_owned())
            .spawn(move || keeps(&doors, &answers, &words, &hears))?;
        Ok(Self { tells })
    }

    fn tell(&self, word: Word) {
        self.tells.send(word).ok();
    }

    pub fn looks_at(&self, session: SessionId, place: Option<Place>) {
        self.tell(Word::LooksAt(session, place));
    }

    pub fn remembers(&self, session: SessionId, followed: Followed) {
        self.tell(Word::Remembers(session, Box::new(followed)));
    }

    pub fn shows(&self, session: Option<SessionId>) {
        self.tell(Word::Shows(session));
    }

    pub fn window(&self, is_open: bool) {
        self.tell(Word::Window(is_open));
    }

    pub fn numbered(&self, session: SessionId, id: PrId) {
        self.tell(Word::Numbered(session, id));
    }

    pub fn waits_for_new_checks(&self, session: SessionId, head: String) {
        self.tell(Word::WaitsForNewChecks(session, head));
    }

    pub fn pushed(&self, session: SessionId) {
        self.tell(Word::Pushed(session));
    }

    pub fn soon(&self, pr: PrId, seconds: Vec<i64>) {
        self.tell(Word::Soon(pr, seconds));
    }

    pub fn again(&self, session: SessionId) {
        self.tell(Word::Again(session));
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.tell(Word::Leaves);
    }
}

fn answer(doors: &dyn Doors, ask: Ask) -> Word {
    match ask {
        Ask::Find { session, place } => {
            let is_known = |sha: &str| doors.is_in_the_history(&place.root, sha);
            let door = doors.door(place.repo.kind);
            let found = door.and_then(|door| door.find(&place.repo, &place.branch, &is_known));
            Word::Found(session, place, found)
        }
        Ask::Read { pr, known } => {
            let door = doors.door(pr.repo.kind);
            let read = door.and_then(|door| door.read(&pr, known.as_ref()));
            Word::Read(pr, Box::new(read))
        }
    }
}

fn refused(ask: Ask, lack: Lack) -> Word {
    match ask {
        Ask::Find { session, place } => Word::Found(session, place, Err(lack)),
        Ask::Read { pr, .. } => Word::Read(pr, Box::new(Err(lack))),
    }
}

fn asks(doors: &Arc<dyn Doors>, answers: &Sender<Word>, ask: Ask) {
    let (doors, tells, asked) = (Arc::clone(doors), answers.clone(), ask.clone());
    let started = thread::Builder::new()
        .name("usta-forge-asks".to_owned())
        .spawn(move || {
            tells.send(answer(&*doors, asked)).ok();
        });
    if let Err(error) = started {
        let lack = Lack::Said(error.to_string());
        answers.send(refused(ask, lack)).ok();
    }
}

fn takes(rota: &mut Rota, word: Word) -> Vec<News> {
    let now = time::now();
    match word {
        Word::LooksAt(session, place) => return rota.looks_at(session, place),
        Word::Numbered(session, id) => return rota.numbered(session, id),
        Word::Found(session, place, found) => return rota.found(session, &place, found, now),
        Word::Read(pr, read) => return rota.read(&pr, *read, now),
        Word::Remembers(session, followed) => rota.remembers(session, *followed),
        Word::Shows(session) => rota.shows(session, now),
        Word::Window(is_open) => rota.window(is_open),
        Word::WaitsForNewChecks(session, head) => {
            return rota.waits_for_new_checks(session, &head, now);
        }
        Word::Pushed(session) => rota.pushed(session, now),
        Word::Again(session) => rota.again(session, now),
        Word::Soon(pr, seconds) => rota.soon(&pr, &seconds, now),
        Word::Leaves => {}
    }
    Vec::new()
}

fn keeps(
    doors: &Arc<dyn Doors>,
    answers: &Sender<Word>,
    words: &Receiver<Word>,
    hears: &dyn Fn(News),
) {
    let mut rota = Rota::default();
    loop {
        let now = time::now();
        for ask in rota.due(now) {
            asks(doors, answers, ask);
        }
        let word = match rota.next(time::now()) {
            Some(at) => {
                let wait = (at - time::now()).to_std().unwrap_or_default();
                words.recv_timeout(wait.min(LOOKS_AT_LEAST))
            }
            None => words.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match word {
            Ok(Word::Leaves) | Err(RecvTimeoutError::Disconnected) => return,
            Ok(word) => takes(&mut rota, word).into_iter().for_each(hears),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}
