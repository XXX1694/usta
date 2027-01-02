use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;

use ade_core::Telling;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Global, Role, TestSupportExt, Window, deferred, div};

use crate::ids;
use crate::look::ActiveLook as _;
use crate::motion::entering_in;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, motion, press, size, space};
use crate::words::Words as _;

const FLAG: &str = "--demo";
const OPENER: &str = "/usr/bin/open";
const INSIDE_A_BUNDLE: &str = "Contents/MacOS";
const KEY: &str = "demo";
const OVER_THE_DIALOGS: usize = 20;

type Door = Arc<dyn Fn() -> io::Result<()> + Send + Sync>;
type Begins = fn(&str, &mut App);

#[derive(Clone, Default)]
struct Demo {
    here: bool,
    door: Option<Door>,
    begins: Option<Begins>,
    told: Telling,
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

pub(crate) fn waits_for_a_start(begins: Begins, cx: &mut App) {
    let demo = cx.default_global::<Demo>();
    demo.begins = Some(begins);
    demo.told = Telling::Gives;
}

pub(crate) fn is_waiting(cx: &App) -> bool {
    cx.try_global::<Demo>()
        .is_some_and(|demo| demo.begins.is_some())
}

pub(crate) fn begin(task: &str, cx: &mut App) {
    if let Some(begins) = cx.default_global::<Demo>().begins.take() {
        begins(task, cx);
    }
}

pub(crate) fn tells(telling: Telling, cx: &mut App) {
    cx.default_global::<Demo>().told = telling;
    cx.refresh_windows();
}

pub(crate) fn tells_of_the_queue(cx: &App) -> bool {
    let demo = cx.try_global::<Demo>();
    demo.is_some_and(|demo| demo.here && demo.told == Telling::Sleeps)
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
    let refused = is_here(cx);
    if refused {
        toasts::push(
            Toast::info(say::window::this_is_demo_close()).key(KEY),
            window,
            cx,
        );
    }
    refused
}

fn line(told: Telling) -> &'static str {
    match told {
        Telling::Gives => say::demo::you_give(),
        Telling::Works => say::demo::they_work(),
        Telling::Oversees => say::demo::you_see_all(),
        Telling::Checks => say::demo::they_check(),
        Telling::Sleeps => say::demo::they_work_at_night(),
        Telling::Wakes => say::demo::you_read_the_morning(),
        Telling::Calls => say::demo::they_call(),
        Telling::Ready => say::demo::you_commit(),
        Telling::Over => say::demo::it_is_done(),
    }
}

fn plays_again(window: &mut Window, cx: &mut App) {
    let Some(door) = known(cx).door else {
        return;
    };
    let opened = cx.background_spawn(async move { door() });
    window
        .spawn(cx, async move |cx| {
            let opened = opened.await;
            cx.update(|window, cx| match opened {
                Ok(()) => cx.quit(),
                Err(error) => {
                    let toast = Toast::error(error.to_string())
                        .title(say::window::demo_did_not_open())
                        .key(KEY);
                    toasts::push(toast, window, cx);
                }
            })
            .ok();
        })
        .detach();
}

fn ways_on(demo: &Demo, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let leave = Button::new(ids::DEMO_LEAVE).on_click(|_, _, cx| cx.quit());
    if demo.told != Telling::Over {
        return h_flex().child(
            leave
                .label(say::window::close_demo())
                .offered(cx.theme().foreground, cx),
        );
    }
    let again = Button::new(ids::DEMO_AGAIN)
        .label(say::demo::watch_again())
        .word(quiet, cx)
        .on_click(|_, window, cx| plays_again(window, cx));
    h_flex()
        .gap(space::S2)
        .when(demo.door.is_some(), |ways| ways.child(again))
        .child(leave.label(say::demo::on_your_project()).commit(false, cx))
}

pub(crate) fn strip(cx: &App) -> Option<AnyElement> {
    let demo = known(cx);
    demo.here.then(|| {
        let told = line(demo.told);
        let line = div()
            .id(ids::DEMO_TOLD)
            .min_w_0()
            .truncate()
            .type_body()
            .role(Role::Status)
            .aria_label(told)
            .child(told)
            .test_support();
        let comes = ids::demo_act(demo.told as usize);
        let strip = h_flex()
            .id(ids::DEMO_STRIP)
            .flex_none()
            .w_full()
            .h(size::HEAD)
            .justify_center()
            .gap(space::S4)
            .px(press::PAD)
            .border_t_1()
            .border_color(cx.look().glass.hair)
            .bg(cx.look().glass.chrome)
            .child(entering_in(
                motion::WORDS_COME,
                div().min_w_0().child(line),
                comes,
                cx,
            ))
            .child(ways_on(&demo, cx).flex_none())
            .test_support();
        deferred(strip)
            .with_priority(OVER_THE_DIALOGS)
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
