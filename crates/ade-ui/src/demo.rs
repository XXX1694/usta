use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;

use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Global, TestSupportExt, Window, div};

use crate::ids;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, press, size, space};
use crate::words::Words as _;

const FLAG: &str = "--demo";
const OPENER: &str = "/usr/bin/open";
const INSIDE_A_BUNDLE: &str = "Contents/MacOS";
const KEY: &str = "demo";

type Door = Arc<dyn Fn() -> io::Result<()> + Send + Sync>;

#[derive(Clone, Default)]
struct Demo {
    here: bool,
    door: Option<Door>,
}

impl Global for Demo {}

fn known(cx: &App) -> Demo {
    cx.try_global::<Demo>().cloned().unwrap_or_default()
}

pub fn stand_here(cx: &mut App) {
    cx.default_global::<Demo>().here = true;
}

pub(crate) fn is_here(cx: &App) -> bool {
    known(cx).here
}

pub fn open_through(door: impl Fn() -> io::Result<()> + Send + Sync + 'static, cx: &mut App) {
    cx.default_global::<Demo>().door = Some(Arc::new(door));
}

pub(crate) fn can_be_seen(cx: &App) -> bool {
    known(cx).door.is_some()
}

pub(crate) fn bundle_of(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    folder
        .ends_with(INSIDE_A_BUNDLE)
        .then(|| folder.ancestors().nth(2).map(Path::to_path_buf))?
}

fn command_for(program: &Path) -> Command {
    match bundle_of(program) {
        Some(bundle) => {
            let mut command = Command::new(OPENER);
            command.arg("-n").arg(bundle).args(["--args", FLAG]);
            command
        }
        None => {
            let mut command = Command::new(program);
            command.arg(FLAG);
            command
        }
    }
}

pub(crate) fn another_usta() -> io::Result<()> {
    let mut command = command_for(&std::env::current_exe()?);
    let mut child = ade_core::takes_nothing_along(&mut command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

pub(crate) fn enter(window: &mut Window, cx: &mut App) {
    let Some(door) = known(cx).door else {
        return;
    };
    toasts::push(
        Toast::info(say::window::demo_opens_in_window()).key(KEY),
        window,
        cx,
    );
    let opened = cx.background_spawn(async move { door() });
    window
        .spawn(cx, async move |cx| {
            let Err(error) = opened.await else {
                return;
            };
            cx.update(|window, cx| {
                let toast = Toast::error(error.to_string())
                    .title(say::window::demo_did_not_open())
                    .key(KEY);
                toasts::push(toast, window, cx);
            })
            .ok();
        })
        .detach();
}

pub(crate) fn refuses(window: &mut Window, cx: &mut App) -> bool {
    let here = known(cx).here;
    if here {
        toasts::push(
            Toast::info(say::window::this_is_demo_close()).key(KEY),
            window,
            cx,
        );
    }
    here
}

pub(crate) fn strip(cx: &App) -> Option<AnyElement> {
    let leave = Button::new(ids::DEMO_LEAVE)
        .label(say::window::close_demo())
        .offered(cx.theme().foreground, cx)
        .on_click(|_, _, cx| cx.quit());
    known(cx).here.then(|| {
        h_flex()
            .id(ids::DEMO_STRIP)
            .flex_none()
            .w_full()
            .h(size::HEAD)
            .justify_center()
            .gap(space::S4)
            .px(press::PAD)
            .border_t_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .child(say::window::this_is_demo_nothing()),
            )
            .child(div().flex_none().child(leave))
            .test_support()
            .into_any_element()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(program: &str) -> Vec<String> {
        let command = command_for(Path::new(program));
        std::iter::once(command.get_program())
            .chain(command.get_args())
            .map(|word| word.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn an_installed_usta_is_opened_once_more_as_an_app() {
        assert_eq!(
            words("/Applications/Usta.app/Contents/MacOS/ade-ui"),
            [
                "/usr/bin/open",
                "-n",
                "/Applications/Usta.app",
                "--args",
                "--demo"
            ]
        );
    }

    #[test]
    fn a_program_outside_a_bundle_starts_itself() {
        assert_eq!(
            words("/work/usta/target/debug/ade-ui"),
            ["/work/usta/target/debug/ade-ui", "--demo"]
        );
    }
}
