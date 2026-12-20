use std::path::PathBuf;
use std::time::Duration;

use ade_core::Prefs;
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

#[derive(Default)]
struct AppPrefs {
    current: Prefs,
    file: Option<PathBuf>,
    problem: Option<SharedString>,
    unsaved: bool,
    saving: Option<Task<()>>,
}

impl Global for AppPrefs {}

pub fn install(loaded: Loaded, cx: &mut App) {
    cx.set_global(AppPrefs {
        current: loaded.prefs,
        file: loaded.file,
        problem: loaded.problem.map(SharedString::from),
        unsaved: false,
        saving: None,
    });
    cx.on_app_quit(|cx| {
        let kept = unsaved(cx).map(|(file, chosen)| {
            cx.background_spawn(async move {
                if let Err(error) = chosen.save(&file) {
                    tracing::warn!(%error, "the settings were not saved at quit");
                }
            })
        });
        async move {
            if let Some(kept) = kept {
                kept.await;
            }
        }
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
    prefs.unsaved = prefs.file.is_some();
    let saving = prefs.file.is_some().then(|| {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let Some((file, chosen)) = cx.update(unsaved) else {
                return;
            };
            let saved = cx.background_spawn(async move { chosen.save(&file) }).await;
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

fn unsaved(cx: &mut App) -> Option<(PathBuf, Prefs)> {
    let prefs = cx.default_global::<AppPrefs>();
    if !prefs.unsaved {
        return None;
    }
    prefs.unsaved = false;
    prefs.file.clone().map(|file| (file, prefs.current))
}
