use std::path::{Path, PathBuf};
use std::time::Instant;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, SharedString, Stateful, Task, Window, div};

use super::line::{Control, Line};
use crate::cockpit::Cockpit;
use crate::format::home_path;
use crate::motion::{self, Reveal};
use crate::page::{self, Aside};
use crate::tip;
use crate::toasts::{self, Toast};
use crate::tokens::press;
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{fill, ids};

struct Trusted {
    folders: Vec<PathBuf>,
    open: bool,
    since: Option<Instant>,
    _read: Task<()>,
}

impl Trusted {
    fn of(cx: &mut Context<Self>) -> Self {
        Self {
            folders: Vec::new(),
            open: false,
            since: None,
            _read: Self::reads(cx),
        }
    }

    fn reads(cx: &mut Context<Self>) -> Task<()> {
        let read = cx.background_spawn(async { ade_git::trusted_folders() });
        cx.spawn(async move |this, cx| {
            let folders = read.await;
            this.update(cx, |this, cx| {
                this.folders = folders;
                cx.notify();
            })
            .ok();
        })
    }

    fn turns(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        let at = motion::now(cx);
        self.since = Some(motion::turned_at(self.open, self.since, at));
        cx.notify();
    }
}

fn forget(
    trusted: &Entity<Trusted>,
    cockpit: &Entity<Cockpit>,
    folder: PathBuf,
    window: &mut Window,
    cx: &mut App,
) {
    let forgotten = cockpit.update(cx, |cockpit, cx| cockpit.forget_trust(folder, cx));
    let trusted = trusted.clone();
    window
        .spawn(cx, async move |cx| {
            let is_forgotten = forgotten.await;
            cx.update(|window, cx| {
                if !is_forgotten {
                    let title = say::settings::folder_is_still_trusted();
                    let toast = Toast::error(say::settings::answer_was_not_written());
                    toasts::push(toast.title(title).key(title), window, cx);
                }
                trusted.update(cx, |trusted, cx| trusted._read = Trusted::reads(cx));
            })
            .ok();
        })
        .detach();
}

fn line(
    trusted: &Entity<Trusted>,
    cockpit: &Entity<Cockpit>,
    folder: &Path,
    cx: &App,
) -> Stateful<Div> {
    let name = SharedString::from(home_path(folder));
    let (whole, spoken) = (name.clone(), say::settings::forget_this(&name));
    let (trusted, cockpit, gone) = (trusted.clone(), cockpit.clone(), folder.to_path_buf());
    let forgets = Button::new(ids::trusted_forget(folder))
        .label(say::settings::forget())
        .accessibility_label(spoken)
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(move |_, window, cx| forget(&trusted, &cockpit, gone.clone(), window, cx));
    page::entry(ids::trusted_folder(folder))
        .w_full()
        .child(
            div()
                .id(ids::setting_name(&name))
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(cx.theme().muted_foreground)
                .child(name)
                .tooltip(move |window, cx| tip::words(whole.clone()).build(window, cx)),
        )
        .child(forgets)
}

pub(super) fn rows(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Vec<Line> {
    let trusted = window.use_keyed_state(ids::SETTINGS_TRUSTED, cx, |_, cx| Trusted::of(cx));
    let known = trusted.read(cx);
    let (folders, open, since) = (known.folders.clone(), known.open, known.since);
    if folders.is_empty() {
        return Vec::new();
    }
    let chevron = inline_icon(match open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    let spoken = format!("{}, {}", say::settings::trusted_folders(), folders.len());
    let opener = trusted.clone();
    let count = Button::new(ids::SETTINGS_TRUSTED)
        .label(folders.len().to_string())
        .accessibility_label(spoken)
        .aria_expanded(open)
        .control(cx)
        .child(chevron.text_color(fill::idle(cx)))
        .mr(-press::PAD)
        .on_click(move |_, _, cx| opener.update(cx, Trusted::turns));
    let told = Aside::told(say::settings::trusted_folders_may());
    let row = Line::setting(
        say::settings::trusted_folders,
        told,
        Control::says([folders.len().to_string()], count),
        cx,
    );
    let reveal = Reveal::new(&ids::SETTINGS_TRUSTED_LIST.into(), open, since, window, cx);
    let folders_named = folders.iter().map(|folder| home_path(folder));
    let named = [say::settings::trusted_folders(), say::settings::forget()]
        .map(str::to_owned)
        .into_iter()
        .chain(folders_named)
        .collect::<Vec<_>>()
        .join("\n");
    let list = reveal.shown().then(|| {
        let lines = folders
            .iter()
            .map(|folder| line(&trusted, cockpit, folder, cx));
        let lines = v_flex().w_full().children(lines);
        let list = div().id(ids::SETTINGS_TRUSTED_LIST);
        Line::told(named, list.child(reveal.wrap(lines)))
    });
    [row].into_iter().chain(list).collect()
}
