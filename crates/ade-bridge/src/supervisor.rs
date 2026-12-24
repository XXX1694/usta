use std::any::Any;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use tokio::task::{JoinError, JoinHandle, JoinSet};

const CALM: Duration = Duration::from_secs(60);
const FIRST_PAUSE: Duration = Duration::from_millis(200);
const LONGEST_PAUSE: Duration = Duration::from_secs(30);
const LONGEST_BEHIND_THE_DOOR: Duration = Duration::from_secs(1);
const ENDED: &str = "it ended by itself";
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

#[derive(Clone, Debug, Default)]
pub struct Falls {
    series: u32,
    last: Option<Instant>,
    down: u32,
    said: String,
    is_misled: bool,
}

impl Falls {
    pub fn fell(&mut self, part: Part, said: &str, now: Instant) {
        let is_calm = self
            .last
            .is_none_or(|last| now.saturating_duration_since(last) >= CALM);
        self.series += u32::from(is_calm);
        self.last = Some(now);
        self.down += u32::from(part.hears_the_agents());
        said.clone_into(&mut self.said);
    }

    pub fn stands(&mut self, part: Part) {
        self.down -= u32::from(part.hears_the_agents() && self.down > 0);
    }

    pub fn series(&self) -> u32 {
        self.series
    }

    pub fn is_deaf(&self) -> bool {
        self.down > 0
    }

    pub fn address_changed(&mut self, is_changed: bool) -> bool {
        std::mem::replace(&mut self.is_misled, is_changed) != is_changed
    }

    pub fn is_misled(&self) -> bool {
        self.is_misled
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

pub(crate) fn keep_up<W>(
    part: Part,
    news: News,
    mut begin: impl FnMut() -> W + Send + 'static,
) -> JoinHandle<()>
where
    W: Future<Output = Ended> + Send + 'static,
{
    tokio::spawn(async move {
        let mut pause = Duration::ZERO;
        loop {
            let began = Instant::now();
            let mut running = JoinSet::new();
            running.spawn(begin());
            let said = match running.join_next().await {
                None | Some(Ok(Ended::Done)) => return,
                Some(ended) => why(ended),
            };
            if began.elapsed() >= CALM {
                pause = Duration::ZERO;
            }
            tracing::error!(?part, %said, ?pause, "a part of the bridge fell and is raised again");
            news.send_modify(|falls| falls.fell(part, &said, Instant::now()));
            tokio::time::sleep(pause).await;
            news.send_modify(|falls| falls.stands(part));
            pause = (pause * 2).clamp(FIRST_PAUSE, part.longest_pause());
        }
    })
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
        let kept = keep_up(Part::Proofs, news, move || {
            let nth = counted.fetch_add(1, Ordering::SeqCst);
            async move {
                assert!(nth.is_multiple_of(2), "the odd ones panic");
                Ended::Broken
            }
        });
        tokio::time::sleep(Duration::from_millis(1_000)).await;
        kept.abort();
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
        let kept = keep_up(Part::Session, news, || async { Ended::Done });
        kept.await.unwrap();
        assert_eq!(falls.borrow().series(), 0);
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
