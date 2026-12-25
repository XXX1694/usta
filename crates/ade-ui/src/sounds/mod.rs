#[cfg(target_os = "macos")]
mod mac;
mod tone;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

use ade_core::AgentStatus;
use ade_words as say;
use gpui_kit::{App, Global, Task};

use self::tone::{A5, D4, D5, D6, FS5, Note, Tune};
use crate::prefs;

pub const GATHERS: Duration = Duration::from_millis(1_500);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sound {
    Done,
    Victory,
    Error,
    Waiting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Person {
    Here,
    Away,
}

type Plays = Arc<dyn Fn(Sound, Person) + Send + Sync>;

#[derive(Default)]
struct Bell {
    plays: Option<Plays>,
    next: Option<Sound>,
    gathers: Option<Task<()>>,
}

impl Global for Bell {}

const fn note(at: f32, high: f32, loud: f32, fades: f32) -> Note {
    Note {
        at,
        high,
        loud,
        fades,
    }
}

static WAITING: Tune = Tune {
    long: 0.52,
    notes: &[note(0.0, D5, 0.9, 0.11), note(0.14, A5, 1.0, 0.14)],
};
static DONE: Tune = Tune {
    long: 0.50,
    notes: &[note(0.0, A5, 0.8, 0.08), note(0.11, D5, 1.0, 0.14)],
};
static ERROR: Tune = Tune {
    long: 0.46,
    notes: &[note(0.0, D4, 1.0, 0.06), note(0.17, D4, 1.0, 0.10)],
};
static VICTORY: Tune = Tune {
    long: 0.60,
    notes: &[
        note(0.0, D5, 0.8, 0.09),
        note(0.09, FS5, 0.85, 0.09),
        note(0.18, A5, 0.9, 0.09),
        note(0.27, D6, 0.75, 0.13),
    ],
};

impl Sound {
    pub const ALL: [Self; 4] = [Self::Done, Self::Victory, Self::Error, Self::Waiting];

    pub fn of(status: AgentStatus, is_urgent: bool) -> Option<Self> {
        match status {
            AgentStatus::NeedsYou if is_urgent => Some(Self::Waiting),
            AgentStatus::GateFailed | AgentStatus::Failed => Some(Self::Error),
            AgentStatus::ReadyForReview | AgentStatus::Idle | AgentStatus::Done => Some(Self::Done),
            AgentStatus::NeedsYou | AgentStatus::Working => None,
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Self::Done => "usta-done.wav",
            Self::Victory => "usta-victory.wav",
            Self::Error => "usta-error.wav",
            Self::Waiting => "usta-waiting.wav",
        }
    }

    fn tune(self) -> &'static Tune {
        match self {
            Self::Done => &DONE,
            Self::Victory => &VICTORY,
            Self::Error => &ERROR,
            Self::Waiting => &WAITING,
        }
    }

    pub fn wav(self) -> Vec<u8> {
        self.tune().wav()
    }
}

pub fn write_into(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut written = Sound::ALL.iter();
    written.try_for_each(|sound| fs::write(folder.join(sound.file()), sound.wav()))
}

pub fn play_through(plays: impl Fn(Sound, Person) + Send + Sync + 'static, cx: &mut App) {
    cx.default_global::<Bell>().plays = Some(Arc::new(plays));
}

pub(crate) fn play_aloud(cx: &mut App) {
    #[cfg(target_os = "macos")]
    play_through(mac::play, cx);
    #[cfg(not(target_os = "macos"))]
    play_through(|_, _| {}, cx);
}

pub fn ring(sound: Sound, person: Person, cx: &mut App) {
    if !prefs::read(cx).sounds {
        return;
    }
    let bell = cx.default_global::<Bell>();
    bell.next = bell.next.max(Some(sound));
    if bell.gathers.is_some() {
        return;
    }
    let gathers = cx.spawn(async move |cx| {
        cx.background_executor().timer(GATHERS).await;
        cx.update(|cx| rings(person, cx));
    });
    cx.default_global::<Bell>().gathers = Some(gathers);
}

fn rings(person: Person, cx: &mut App) {
    let is_on = prefs::read(cx).sounds;
    let bell = cx.default_global::<Bell>();
    let next = bell.next.take().filter(|_| is_on);
    let plays = bell.plays.clone();
    if let Some(gathered) = bell.gathers.take() {
        gathered.detach();
    }
    if let Some((sound, plays)) = next.zip(plays) {
        plays(sound, person);
    }
}

pub(crate) fn listen(cx: &mut App) {
    if let Some(plays) = cx.default_global::<Bell>().plays.clone() {
        plays(Sound::Waiting, Person::Here);
    }
}

pub(crate) fn turn(cx: &mut App) -> &'static str {
    prefs::change(cx, |prefs| prefs.sounds = !prefs.sounds);
    match prefs::read(cx).sounds {
        true => say::commands::sounds_are_on(),
        false => say::commands::sounds_are_off(),
    }
}
