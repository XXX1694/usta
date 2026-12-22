use std::path::PathBuf;
use std::time::Duration;

use ade_core::Prefs;
use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::{App, AppContext as _, Global, SharedString, Task};

use crate::outbox::Outbox;

pub const SAVE_DELAY: Duration = Duration::from_millis(400);
const NOT_KEPT: &str = "Changes made now are not kept";

pub struct Loaded {
    pub prefs: Prefs,
    pub file: Option<PathBuf>,
    pub problem: Option<String>,
}

impl Loaded {
    pub fn read(file: Option<PathBuf>) -> Self {
        let Some(file) = file else {
            return Self {
                prefs: Prefs::default(),
                file: None,
                problem: None,
            };
        };
        match Prefs::load(&file) {
            Ok(prefs) => Self {
                prefs,
                file: Some(file),
                problem: None,
            },
            Err(error) => Self {
                prefs: Prefs::default(),
                file: None,
                problem: Some(format!("{error}. {NOT_KEPT}.")),
            },
        }
    }
}

#[derive(Default)]
struct AppPrefs {
    current: Prefs,
    file: Option<PathBuf>,
    problem: Option<SharedString>,
    outbox: Outbox<Prefs>,
    saving: Option<Task<()>>,
}

impl Global for AppPrefs {}

pub fn install(loaded: Loaded, cx: &mut App) {
    follow_motion(loaded.prefs.reduce_motion, cx);
    cx.set_global(AppPrefs {
        current: loaded.prefs,
        file: loaded.file,
        problem: loaded.problem.map(SharedString::from),
        outbox: Outbox::default(),
        saving: None,
    });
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
    let preference = match chosen {
        None => ReduceMotionPreference::System,
        Some(true) => ReduceMotionPreference::Reduce,
        Some(false) => ReduceMotionPreference::Allow,
    };
    set_reduce_motion_preference(preference, cx);
}

pub fn current(cx: &App) -> Prefs {
    cx.try_global::<AppPrefs>()
        .map_or_else(Prefs::default, |prefs| prefs.current)
}

pub fn problem(cx: &App) -> Option<SharedString> {
    cx.try_global::<AppPrefs>()
        .and_then(|prefs| prefs.problem.clone())
}

pub fn change(cx: &mut App, edit: impl FnOnce(&mut Prefs)) {
    let prefs = cx.default_global::<AppPrefs>();
    let mut wanted = prefs.current;
    edit(&mut wanted);
    let wanted = wanted.within_limits();
    if wanted == prefs.current {
        return;
    }
    let motion_changed = prefs.current.reduce_motion != wanted.reduce_motion;
    prefs.current = wanted;
    if motion_changed {
        follow_motion(wanted.reduce_motion, cx);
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
                prefs.problem = saved
                    .err()
                    .map(|error| SharedString::from(format!("{error}. {NOT_KEPT}.")));
                cx.refresh_windows();
            });
        })
    });
    cx.default_global::<AppPrefs>().saving = saving;
    cx.refresh_windows();
}
