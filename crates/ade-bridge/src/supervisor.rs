use std::any::Any;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::sync::watch;
#[cfg(test)]
use tokio::task::AbortHandle;
use tokio::task::{JoinError, JoinHandle, JoinSet};

use crate::rested::Unguarded;

const CALM: Duration = Duration::from_secs(60);
const FIRST_PAUSE: Duration = Duration::from_millis(200);
const LONGEST_PAUSE: Duration = Duration::from_secs(30);
const LONGEST_BEHIND_THE_DOOR: Duration = Duration::from_secs(1);
const LOOKS_EVERY: Duration = Duration::from_secs(5);
const MOST_SILENT: u32 = 3;
const ENDED: &str = "it ended by itself";
const SILENT: &str = "it did not answer";
const PANICKED: &str = "it panicked";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Door,
    Engine,
    Session,
    Proofs,
    Address,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    Done,
    Broken,
}

impl Part {
    fn longest_pause(self) -> Duration {
        match self {
            Part::Door => LONGEST_BEHIND_THE_DOOR,
            Part::Engine | Part::Session | Part::Proofs | Part::Address => LONGEST_PAUSE,
        }
    }

    fn hears_the_agents(self) -> bool {
        match self {
            Part::Door | Part::Engine => true,
            Part::Session | Part::Proofs | Part::Address => false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Falls {
    series: u32,
    #[serde(skip)]
    last: Option<Instant>,
    down: u32,
    said: String,
    muted: u32,
    is_misled: bool,
    unguarded: Vec<Unguarded>,
}

impl Falls {
    pub fn fell(&mut self, part: Part, said: &str, now: Instant) {
        let is_calm = self
            .last
            .is_none_or(|last| now.saturating_duration_since(last) >= CALM);
        self.series += u32::from(is_calm);
        self.last = Some(now);
        self.down += u32::from(part.hears_the_agents());
        self.muted += u32::from(part == Part::Session);
        said.clone_into(&mut self.said);
    }

    pub fn stands(&mut self, part: Part) {
        self.down -= u32::from(part.hears_the_agents() && self.down > 0);
        self.muted -= u32::from(part == Part::Session && self.muted > 0);
    }

    pub fn series(&self) -> u32 {
        self.series
    }

    pub fn is_deaf(&self) -> bool {
        self.down > 0
    }

    pub fn misses_a_session(&self) -> bool {
        self.muted > 0
    }

    pub fn address_changed(&mut self, is_changed: bool) -> bool {
        std::mem::replace(&mut self.is_misled, is_changed) != is_changed
    }

    pub fn is_misled(&self) -> bool {
        self.is_misled
    }

    pub fn rested(&mut self, rests: &[Unguarded]) -> bool {
        for rest in rests {
            rest.joins(&mut self.unguarded);
        }
        !rests.is_empty()
    }

    pub fn unguarded(&self) -> &[Unguarded] {
        &self.unguarded
    }

    pub fn said(&self) -> &str {
        &self.said
    }
}

pub(crate) type News = Arc<watch::Sender<Falls>>;

fn words_of(panic: &(dyn Any + Send)) -> &str {
    let whole = panic.downcast_ref::<String>().map(String::as_str);
    whole
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or(PANICKED)
}

fn why(ended: Result<Ended, JoinError>) -> String {
    match ended {
        Err(error) if error.is_panic() => words_of(&*error.into_panic()).to_owned(),
        _ => ENDED.to_owned(),
    }
}

pub(crate) struct Kept {
    task: Option<JoinHandle<()>>,
    #[cfg(test)]
    running: watch::Receiver<Option<AbortHandle>>,
}

impl Kept {
    #[cfg(test)]
    pub(crate) async fn falls(&mut self) {
        let running = self.running.wait_for(Option::is_some).await;
        let running = running.ok().and_then(|running| running.clone());
        if let Some(running) = running {
            running.abort();
        }
    }

    pub(crate) fn leave_alone(mut self) {
        self.task = None;
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

pub(crate) async fn always_beats() -> bool {
    true
}

async fn falls_silent<P: Future<Output = bool>>(pulse: &mut impl FnMut() -> P) {
    let mut silent = 0;
    while silent < MOST_SILENT {
        tokio::time::sleep(LOOKS_EVERY).await;
        silent = if pulse().await { 0 } else { silent + 1 };
    }
}

pub(crate) fn keep_up<W, P>(
    part: Part,
    news: News,
    mut pulse: impl FnMut() -> P + Send + 'static,
    mut begin: impl FnMut() -> W + Send + 'static,
) -> Kept
where
    W: Future<Output = Ended> + Send + 'static,
    P: Future<Output = bool> + Send + 'static,
{
    #[cfg(test)]
    let (shows, running_now) = watch::channel(None);
    let task = tokio::spawn(async move {
        let mut pause = Duration::ZERO;
        loop {
            let began = Instant::now();
            let mut running = JoinSet::new();
            let _handle = running.spawn(begin());
            #[cfg(test)]
            shows.send_replace(Some(_handle));
            let said = tokio::select! {
                ended = running.join_next() => match ended {
                    None | Some(Ok(Ended::Done)) => return,
                    Some(ended) => why(ended),
                },
                () = falls_silent(&mut pulse) => SILENT.to_owned(),
            };
            drop(running);
            if began.elapsed() >= CALM {
                pause = Duration::ZERO;
            }
            tracing::error!(
                ?part,
                ?pause,
                "a part of the bridge fell and is raised again"
            );
            news.send_modify(|falls| falls.fell(part, &said, Instant::now()));
            tokio::time::sleep(pause).await;
            news.send_modify(|falls| falls.stands(part));
            pause = (pause * 2).clamp(FIRST_PAUSE, part.longest_pause());
        }
    });
    Kept {
        task: Some(task),
        #[cfg(test)]
        running: running_now,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    #[tokio::test]
    async fn a_part_that_ends_or_panics_is_raised_each_time_after_a_longer_pause() {
        let news = News::default();
        let mut falls = news.subscribe();
        let begun = Arc::new(AtomicU32::new(0));
        let counted = Arc::clone(&begun);
        let kept = keep_up(Part::Proofs, news, always_beats, move || {
            let nth = counted.fetch_add(1, Ordering::SeqCst);
            async move {
                assert!(nth.is_multiple_of(2), "the odd ones panic");
                Ended::Broken
            }
        });
        tokio::time::sleep(Duration::from_millis(1_000)).await;
        drop(kept);
        let times = begun.load(Ordering::SeqCst);
        assert!((3..=4).contains(&times), "0, 200, 400, 800 ms: {times}");
        let told = falls.borrow_and_update().clone();
        assert_eq!(told.series(), 1);
        assert!(!told.is_deaf(), "a proof is not an ear");
    }

    #[tokio::test]
    async fn a_part_that_is_done_is_left_in_peace() {
        let news = News::default();
        let falls = news.subscribe();
        let mut kept = keep_up(Part::Session, news, always_beats, || async { Ended::Done });
        kept.task.take().unwrap().await.unwrap();
        assert_eq!(falls.borrow().series(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_part_that_says_nothing_is_raised_and_a_slow_one_is_not() {
        let news = News::default();
        let falls = news.subscribe();
        let begun = Arc::new(AtomicU32::new(0));
        let (counted, asked) = (Arc::clone(&begun), Arc::new(AtomicU32::new(0)));
        let _kept = keep_up(
            Part::Engine,
            news,
            move || {
                let nth = asked.fetch_add(1, Ordering::SeqCst);
                async move { nth < 6 && nth % 3 == 2 }
            },
            move || {
                counted.fetch_add(1, Ordering::SeqCst);
                std::future::pending()
            },
        );
        tokio::time::sleep(LOOKS_EVERY * 8 + LOOKS_EVERY / 2).await;
        assert_eq!(
            begun.load(Ordering::SeqCst),
            1,
            "two silent looks are not three"
        );
        tokio::time::sleep(LOOKS_EVERY).await;
        assert_eq!(begun.load(Ordering::SeqCst), 2);
        assert_eq!(falls.borrow().said(), SILENT);
    }

    #[test]
    fn falls_close_to_one_another_are_one_series() {
        let mut falls = Falls::default();
        let began = Instant::now();
        falls.fell(Part::Engine, "one", began);
        falls.fell(Part::Door, "two", began + CALM / 2);
        assert_eq!((falls.series(), falls.said()), (1, "two"));
        falls.stands(Part::Engine);
        assert!(falls.is_deaf());
        falls.stands(Part::Door);
        assert!(!falls.is_deaf());
        falls.fell(Part::Engine, "three", began + CALM * 2);
        assert_eq!(falls.series(), 2);
    }
}
