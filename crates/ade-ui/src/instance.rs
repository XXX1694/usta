use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, disk};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme as _, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, IntoElement, SharedString, Window, WindowBounds, WindowOptions, div, size,
};

use crate::format::home_path;
use crate::page::hint;
use crate::theme::layout;
use crate::tokens::{self, Type, space};
use crate::widgets::agent_mark;
use crate::words::Words as _;
use crate::{assets, ids, offscreen, shortcuts, theme};

const LOCK_FILE: &str = "usta.lock";
const LOOKS_AGAIN: u32 = 25;
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(10);
const TITLE: &str = "Usta is already running";

pub struct Instance {
    _lock: Option<File>,
}

pub fn claim(folder: &Path) -> Option<Instance> {
    match lock(folder) {
        Ok(file) => Some(Instance { _lock: Some(file) }),
        Err(TryLockError::WouldBlock) => None,
        Err(TryLockError::Error(error)) => {
            tracing::warn!(%error, folder = %folder.display(), "the data folder could not be locked");
            Some(Instance { _lock: None })
        }
    }
}

pub(crate) fn lock_of(folder: &Path) -> PathBuf {
    folder.join(LOCK_FILE)
}

fn lock(folder: &Path) -> Result<File, TryLockError> {
    let file = open(folder).map_err(TryLockError::Error)?;
    asked_more_than_once(|| file.try_lock(), || thread::sleep(BETWEEN_TWO_LOOKS))?;
    Ok(file)
}

fn asked_more_than_once(
    mut tries: impl FnMut() -> Result<(), TryLockError>,
    mut waits: impl FnMut(),
) -> Result<(), TryLockError> {
    let mut looks = 0;
    loop {
        match tries() {
            Err(TryLockError::WouldBlock) if looks < LOOKS_AGAIN => {
                looks += 1;
                waits();
            }
            answered => return answered,
        }
    }
}

fn open(folder: &Path) -> io::Result<File> {
    disk::create_own_folder(folder)?;
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_of(folder))
}

pub fn taken_message(folder: &Path) -> String {
    format!(
        "It uses {}. Go to its window, or quit it and open Usta again.",
        home_path(folder)
    )
}

pub struct Refusal {
    message: SharedString,
}

impl Refusal {
    pub fn new(folder: &Path) -> Self {
        Self {
            message: taken_message(folder).into(),
        }
    }
}

impl Render for Refusal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let sign = h_flex()
            .h(tokens::size::HEADLINE)
            .flex_none()
            .w(tokens::size::ICON)
            .child(agent_mark(
                AgentKind::Claude,
                AgentStatus::Idle,
                true,
                ids::REFUSAL_MARK,
                cx,
            ));
        let quit = Button::new(ids::REFUSAL_QUIT)
            .label("Quit this one")
            .commit(false, cx)
            .on_click(|_, _, cx| cx.quit());
        let words = v_flex()
            .flex_1()
            .min_w_0()
            .items_start()
            .gap(space::S2)
            .child(div().type_title().child(TITLE))
            .child(hint(self.message.clone(), cx))
            .child(div().pt(space::S3).child(quit));
        v_flex()
            .size_full()
            .justify_end()
            .px(space::S8)
            .pb(space::S8)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S5)
                    .child(sign)
                    .child(words),
            )
    }
}

pub fn refuse(folder: &Path) -> anyhow::Result<()> {
    let folder = folder.to_path_buf();
    let (application, script) = offscreen::application()?;
    application
        .with_assets(crate::assets::FineIcons)
        .run(move |cx| {
            open_refusal(&folder, cx);
            if let Some(script) = script {
                script.play(cx);
            }
        });
    Ok(())
}

fn open_refusal(folder: &Path, cx: &mut App) {
    gpui_kit::init(cx);
    let bundled_fonts = assets::register_fonts(cx).is_ok();
    theme::apply(cx, bundled_fonts);
    shortcuts::bind_keys(cx);
    cx.on_action(|_: &shortcuts::Quit, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    let bounds = Bounds::centered(
        None,
        size(layout::REFUSAL_WIDTH, layout::REFUSAL_HEIGHT),
        cx,
    );
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        is_resizable: false,
        ..TitleBar::window_options()
    };
    let view = Refusal::new(folder);
    let opened = gpui_kit::open_window(options, cx, move |_, cx| cx.new(|_| view));
    cx.spawn(async move |cx| {
        if opened.await.is_err() {
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
    cx.activate(true);
}

#[cfg(test)]
mod tests;
