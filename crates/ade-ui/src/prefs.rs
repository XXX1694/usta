use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;

use ade_core::{Prefs, PrefsError, guard, set_aside, time};
use ade_words as say;
use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::{App, AppContext as _, Global, Task, Window};

use crate::desk;
use crate::fault::{Fault, about_settings};
use crate::look;
use crate::look::shelf::{self, Shelf};
use crate::offscreen;
use crate::outbox::Outbox;
use crate::shortcuts;
use crate::sight;
use crate::text_size;
use crate::toasts::{self, Toast};
use crate::tongue;

pub const SAVE_DELAY: Duration = Duration::from_millis(400);
const LOOKS_EVERY: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    Mistake {
        file: PathBuf,
        line: usize,
        said: String,
    },
    Closed {
        file: PathBuf,
        said: String,
    },
    NotSaved {
        file: PathBuf,
        said: String,
    },
}

impl From<PrefsError> for Problem {
    fn from(error: PrefsError) -> Self {
        let said = error.to_string();
        match error {
            PrefsError::Parse { path, source } => Problem::Mistake {
                file: path,
                line: source.line().max(1),
                said,
            },
            PrefsError::Read { path, .. } => Problem::Closed { file: path, said },
            PrefsError::Write { path, .. } => Problem::NotSaved { file: path, said },
        }
    }
}

impl Problem {
    fn unread(&self) -> Option<&PathBuf> {
        match self {
            Problem::Mistake { file, .. } | Problem::Closed { file, .. } => Some(file),
            Problem::NotSaved { .. } => None,
        }
    }
}

pub struct Loaded {
    pub prefs: Prefs,
    pub file: Option<PathBuf>,
    pub problem: Option<Problem>,
    pub themes: Shelf,
}

impl Loaded {
    pub fn read(file: Option<PathBuf>) -> Self {
        let themes = Shelf::beside(file.as_deref());
        let Some(file) = file else {
            return Self {
                prefs: Prefs::default(),
                file: None,
                problem: None,
                themes,
            };
        };
        match Prefs::load(&file) {
            Ok(prefs) => Self {
                prefs,
                file: Some(file),
                problem: None,
                themes,
            },
            Err(error) => Self {
                prefs: Prefs::default(),
                file: None,
                problem: Some(error.into()),
                themes,
            },
        }
    }
}

#[derive(Default)]
pub(crate) struct AppPrefs {
    current: Prefs,
    file: Option<PathBuf>,
    problem: Option<Problem>,
    outbox: Outbox<Prefs>,
    saving: Option<Task<()>>,
    looking: Option<Task<()>>,
}

impl Global for AppPrefs {}

pub fn install(loaded: Loaded, cx: &mut App) {
    shelf::put_up(loaded.themes, cx);
    follow_motion(loaded.prefs.reduce_motion, cx);
    tongue::follow(loaded.prefs.tongue, cx);
    text_size::follow(loaded.prefs.text_size, cx);
    text_size::follow_density(loaded.prefs.density, cx);
    desk::follow(loaded.prefs.glass, cx);
    guard::turn(loaded.prefs.asks_before_final);
    cx.set_global(AppPrefs {
        current: loaded.prefs,
        file: loaded.file,
        problem: loaded.problem,
        outbox: Outbox::default(),
        saving: None,
        looking: None,
    });
    look_for_the_repair(cx);
    cx.on_app_quit(|cx| {
        let outbox = cx.default_global::<AppPrefs>().outbox.clone();
        cx.background_spawn(async move {
            if let Some(Err(error)) = outbox.write() {
                tracing::warn!(%error, "the settings were not saved at quit");
            }
        })
    })
    .detach();
}

fn follow_motion(chosen: Option<bool>, cx: &mut App) {
    let pretended = offscreen::pretended_motion().map(|is_whole| !is_whole);
    let preference = match chosen.or(pretended) {
        None => ReduceMotionPreference::System,
        Some(true) => ReduceMotionPreference::Reduce,
        Some(false) => ReduceMotionPreference::Allow,
    };
    set_reduce_motion_preference(preference, cx);
}

pub fn current(cx: &App) -> Prefs {
    read(cx).clone()
}

pub fn read(cx: &App) -> &Prefs {
    static USUAL: LazyLock<Prefs> = LazyLock::new(Prefs::default);
    cx.try_global::<AppPrefs>()
        .map_or_else(|| &*USUAL, |prefs| &prefs.current)
}

pub fn fault(cx: &App) -> Option<Fault> {
    let prefs = cx.try_global::<AppPrefs>()?;
    prefs.problem.as_ref().map(about_settings)
}

fn look_for_the_repair(cx: &mut App) {
    let problem = &cx.default_global::<AppPrefs>().problem;
    let Some(file) = problem.as_ref().and_then(Problem::unread).cloned() else {
        return;
    };
    let looking = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(LOOKS_EVERY).await;
            cx.update(sight::returns).await;
            let wanted = file.clone();
            let read = cx.background_spawn(async move { Prefs::load(&wanted) });
            match read.await {
                Ok(prefs) => return cx.update(|cx| take(prefs, file, cx)),
                Err(error) => cx.update(|cx| tell(error.into(), cx)),
            }
        }
    });
    cx.default_global::<AppPrefs>().looking = Some(looking);
}

fn tell(problem: Problem, cx: &mut App) {
    let prefs = cx.default_global::<AppPrefs>();
    if prefs.problem.as_ref() != Some(&problem) {
        prefs.problem = Some(problem);
        cx.refresh_windows();
    }
}

fn take(current: Prefs, file: PathBuf, cx: &mut App) {
    follow_motion(current.reduce_motion, cx);
    tongue::follow(current.tongue, cx);
    text_size::follow(current.text_size, cx);
    text_size::follow_density(current.density, cx);
    desk::follow(current.glass, cx);
    look::follow(&current.look, cx);
    guard::turn(current.asks_before_final);
    let prefs = cx.default_global::<AppPrefs>();
    prefs.current = current;
    prefs.file = Some(file);
    prefs.problem = None;
    shortcuts::follow(cx);
    cx.refresh_windows();
}

pub(crate) fn begin_anew(window: &mut Window, cx: &mut App) {
    let prefs = cx.default_global::<AppPrefs>();
    let current = prefs.current.clone();
    let unread = prefs.problem.as_ref().and_then(Problem::unread).cloned();
    let Some(file) = unread else {
        return;
    };
    prefs.looking = None;
    let wanted = file.clone();
    let anew = current.clone();
    let begun = cx.background_spawn(async move {
        let kept = set_aside(&wanted, time::now()).map_err(|source| PrefsError::Write {
            path: wanted.clone(),
            source,
        })?;
        anew.save(&wanted).map(|()| kept)
    });
    window
        .spawn(cx, async move |cx| {
            let begun = begun.await;
            cx.update(|window, cx| match begun {
                Ok(kept) => {
                    take(current, file, cx);
                    let name = kept.file_name().unwrap_or_default().to_string_lossy();
                    let toast = Toast::info(name.into_owned())
                        .title(say::window::your_old_settings_are())
                        .key(say::window::your_old_settings_are())
                        .on_click(move |_, cx| cx.reveal_path(&kept));
                    toasts::push(toast, window, cx);
                }
                Err(error) => {
                    tracing::warn!(%error, "the old settings could not be put aside");
                    look_for_the_repair(cx);
                }
            })
            .ok();
        })
        .detach();
}

pub fn change(cx: &mut App, edit: impl FnOnce(&mut Prefs)) {
    let prefs = cx.default_global::<AppPrefs>();
    let mut wanted = prefs.current.clone();
    edit(&mut wanted);
    let mut wanted = wanted.within_limits();
    wanted.forget_what_was_chosen_since(&prefs.current);
    if wanted == prefs.current {
        return;
    }
    let tongue_changed = prefs.current.tongue != wanted.tongue;
    let motion_changed = prefs.current.reduce_motion != wanted.reduce_motion;
    let look_changed = prefs.current.look != wanted.look;
    let text_changed = prefs.current.text_size != wanted.text_size;
    let keys_changed = prefs.current.keys != wanted.keys;
    let density_changed = prefs.current.density != wanted.density;
    let glass_changed = prefs.current.glass != wanted.glass;
    prefs.current = wanted.clone();
    guard::turn(wanted.asks_before_final);
    if motion_changed {
        follow_motion(wanted.reduce_motion, cx);
    }
    if tongue_changed {
        tongue::follow(wanted.tongue, cx);
    }
    if look_changed {
        look::follow(&wanted.look, cx);
    }
    if text_changed {
        text_size::follow(wanted.text_size, cx);
    }
    if keys_changed {
        shortcuts::follow(cx);
    }
    if density_changed {
        text_size::follow_density(wanted.density, cx);
    }
    if glass_changed {
        desk::follow(wanted.glass, cx);
    }
    let prefs = cx.default_global::<AppPrefs>();
    let (file, outbox) = (prefs.file.clone(), prefs.outbox.clone());
    let saving = file.map(|file| {
        outbox.put(file, wanted);
        cx.spawn(async move |cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let written = cx.background_spawn(async move { outbox.write() }).await;
            let Some(saved) = written else {
                return;
            };
            cx.update(|cx| {
                let prefs = cx.default_global::<AppPrefs>();
                prefs.problem = saved.err().map(Problem::from);
                cx.refresh_windows();
            });
        })
    });
    cx.default_global::<AppPrefs>().saving = saving;
    cx.refresh_windows();
}
