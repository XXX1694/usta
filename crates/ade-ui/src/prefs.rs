use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_core::{Prefs, PrefsError};
use gpui_kit::{App, AppContext as _, Global, SharedString, Task};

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

#[derive(Clone, Default)]
struct Outbox {
    waiting: Arc<Mutex<Option<(PathBuf, Prefs)>>>,
    writing: Arc<Mutex<()>>,
}

impl Outbox {
    fn put(&self, file: PathBuf, chosen: Prefs) {
        *held(&self.waiting) = Some((file, chosen));
    }

    fn write(&self) -> Option<Result<(), PrefsError>> {
        let _writing = held(&self.writing);
        let (file, chosen) = held(&self.waiting).take()?;
        Some(chosen.save(&file))
    }
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct AppPrefs {
    current: Prefs,
    file: Option<PathBuf>,
    problem: Option<SharedString>,
    outbox: Outbox,
    saving: Option<Task<()>>,
}

impl Global for AppPrefs {}

pub fn install(loaded: Loaded, cx: &mut App) {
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
    prefs.current = wanted;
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
