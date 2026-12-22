use std::fs::{self, File, TryLockError};
use std::io;
use std::path::Path;

use ade_core::{AgentKind, AgentStatus};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, IntoElement, SharedString, Window, WindowBounds, WindowOptions, div, size,
};

use crate::format::home_path;
use crate::theme::layout;
use crate::tokens::{self, Type, space};
use crate::widgets::agent_mark;
use crate::{assets, ids, offscreen, shortcuts, theme};

const LOCK_FILE: &str = "usta.lock";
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

fn lock(folder: &Path) -> Result<File, TryLockError> {
    let file = open(folder).map_err(TryLockError::Error)?;
    file.try_lock()?;
    Ok(file)
}

fn open(folder: &Path) -> io::Result<File> {
    fs::create_dir_all(folder)?;
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(LOCK_FILE))
}

pub fn taken_message(folder: &Path) -> String {
    format!(
        "Another Usta is using {}. Use its window, or quit it and open Usta again.",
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
        v_flex()
            .size_full()
            .justify_end()
            .p(space::S5)
            .gap(space::S5)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                h_flex()
                    .items_start()
                    .gap(space::S4)
                    .child(h_flex().h(tokens::size::TILE_SM).child(agent_mark(
                        AgentKind::Claude,
                        AgentStatus::Idle,
                        true,
                        ids::REFUSAL_MARK,
                        cx,
                    )))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(space::S1)
                            .child(div().type_title().font_semibold().child(TITLE))
                            .child(
                                div()
                                    .type_meta()
                                    .text_color(theme.muted_foreground)
                                    .child(self.message.clone()),
                            ),
                    ),
            )
            .child(
                h_flex().justify_end().child(
                    Button::new(ids::REFUSAL_QUIT)
                        .primary()
                        .label("Quit this one")
                        .on_click(|_, _, cx| cx.quit()),
                ),
            )
    }
}

pub fn refuse(folder: &Path) -> anyhow::Result<()> {
    let folder = folder.to_path_buf();
    let (application, script) = offscreen::application()?;
    application
        .with_assets(gpui_kit::assets::AllAssets)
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
