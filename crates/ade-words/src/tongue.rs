use std::cell::Cell;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU8, Ordering};

pub const KAZAKH_IS_READY: bool = false;

static SPOKEN: AtomicU8 = AtomicU8::new(0);

thread_local! {
    static HERE: Cell<Option<Tongue>> = const { Cell::new(None) };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tongue {
    #[default]
    English,
    Russian,
    Kazakh,
}

impl Tongue {
    pub const ALL: [Tongue; 3] = [Tongue::English, Tongue::Russian, Tongue::Kazakh];

    pub fn code(self) -> &'static str {
        match self {
            Tongue::English => "en",
            Tongue::Russian => "ru",
            Tongue::Kazakh => "kk",
        }
    }

    pub fn of_code(code: &str) -> Option<Self> {
        let short = code.split(['-', '_']).next().unwrap_or(code);
        Self::ALL
            .into_iter()
            .find(|tongue| tongue.code().eq_ignore_ascii_case(short))
    }

    pub fn own_name(self) -> &'static str {
        match self {
            Tongue::English => "English",
            Tongue::Russian => "Русский",
            Tongue::Kazakh => "Қазақша",
        }
    }

    pub fn is_ready(self) -> bool {
        self != Tongue::Kazakh || KAZAKH_IS_READY
    }

    pub fn says_the_verb_last(self) -> bool {
        self == Tongue::Kazakh
    }

    pub fn is_whole(self) -> bool {
        let at = usize::from(self.at());
        crate::ALL.iter().all(|entry| !entry.said[at].is_empty())
    }

    fn at(self) -> u8 {
        match self {
            Tongue::English => 0,
            Tongue::Russian => 1,
            Tongue::Kazakh => 2,
        }
    }
}

pub fn tongue() -> Tongue {
    if let Some(here) = HERE.get() {
        return here;
    }
    match SPOKEN.load(Ordering::Relaxed) {
        1 => Tongue::Russian,
        2 => Tongue::Kazakh,
        _ => Tongue::English,
    }
}

pub fn speak(tongue: Tongue) {
    SPOKEN.store(tongue.at(), Ordering::Relaxed);
}

#[must_use = "the tongue is spoken only while this is held"]
pub struct Here {
    before: Option<Tongue>,
    _on_this_thread: PhantomData<*const ()>,
}

pub fn here(tongue: Tongue) -> Here {
    Here {
        before: HERE.replace(Some(tongue)),
        _on_this_thread: PhantomData,
    }
}

impl Drop for Here {
    fn drop(&mut self) {
        HERE.set(self.before);
    }
}

pub fn said_in<T>(tongue: Tongue, say: impl FnOnce() -> T) -> T {
    let _here = here(tongue);
    say()
}

pub(crate) fn pick(said: [&'static str; 3]) -> &'static str {
    said[usize::from(tongue().at())]
}
