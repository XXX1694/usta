use ade_core::{BusSubscription, DemoFeed, EventBus};
use anyhow::{Context as _, Result};
use gpui_kit::component::TitleBar;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::Notification;
use gpui_kit::{
    App, AppContext as _, Bounds, KeyBinding, TaskExt as _, WindowBounds, WindowOptions, actions,
    size,
};
use tokio::task::JoinHandle;

use crate::launch::Launch;
use crate::shell::Shell;
use crate::theme::layout;
use crate::{assets, new_session, projects, smoke, storage, terminal, theme};

actions!(usta, [Quit, ToggleTerminal, NewSession]);

const BUS_CAPACITY: usize = 8_192;
const BACKGROUND_THREADS: usize = 2;

type Storage = Option<JoinHandle<Result<()>>>;

pub fn run(launch: Launch) -> Result<()> {
    init_tracing();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(BACKGROUND_THREADS)
        .thread_name("usta-background")
        .enable_time()
        .build()
        .context("starting the background runtime")?;
    let bus = EventBus::new(BUS_CAPACITY);
    let subscription = bus.subscribe();
    let demo = launch
        .demo
        .then(|| runtime.spawn(DemoFeed::new(bus.clone()).run()));
    let storage = launch
        .store_path()
        .map(|path| storage::start(runtime.handle(), bus.clone(), path));
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| start(launch, subscription, bus, storage, cx));
    if let Some(demo) = demo {
        demo.abort();
    }
    Ok(())
}

fn init_tracing() {
    let installed = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .try_init();
    if let Err(error) = installed {
        eprintln!("usta: logging is off: {error}");
    }
}

fn start(
    launch: Launch,
    subscription: BusSubscription,
    bus: EventBus,
    storage: Storage,
    cx: &mut App,
) {
    gpui_kit::init(cx);
    let bundled_fonts = match assets::register_fonts(cx) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "bundled fonts were not registered, falling back to system fonts");
            false
        }
    };
    theme::apply(cx, bundled_fonts);
    terminal::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewSession, None),
        KeyBinding::new("ctrl-`", ToggleTerminal, None),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    open_main_window(launch, subscription, bus, storage, cx);
}

fn open_main_window(
    launch: Launch,
    subscription: BusSubscription,
    bus: EventBus,
    storage: Storage,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)),
        focus: !launch.smoke,
        show: true,
        ..TitleBar::window_options()
    };
    let folders = launch.projects.clone();
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        if launch.smoke {
            smoke::arm(window, cx);
        }
        let shell = cx.new(|cx| Shell::new(Some(subscription), Some(bus), window, cx));
        let cockpit = shell.read(cx).cockpit().clone();
        if !launch.smoke {
            cockpit.update(cx, |cockpit, cx| cockpit.probe_agents(cx));
        }
        let handle = window.window_handle();
        let toggled = cockpit.clone();
        cx.on_action(move |_: &ToggleTerminal, cx| {
            handle
                .update(cx, |_, window, cx| {
                    toggled.update(cx, |cockpit, cx| cockpit.toggle_terminal(window, cx));
                })
                .ok();
        });
        cx.on_action(move |_: &NewSession, cx| {
            handle
                .update(cx, |_, window, cx| {
                    new_session::open(&cockpit, None, window, cx);
                })
                .ok();
        });
        shell
    });
    cx.spawn(async move |cx| {
        let (window, shell) = opened.await?;
        let problem = match storage {
            Some(storage) => match storage.await {
                Ok(Ok(())) => None,
                Ok(Err(error)) => Some(format!("{error:#}")),
                Err(error) => Some(error.to_string()),
            },
            None => None,
        };
        window.update(cx, |_, window, cx| {
            if let Some(problem) = problem {
                tracing::error!(%problem, "the store is not available");
                let note = Notification::error(format!("Nothing will be saved: {problem}"));
                window.push_notification(note.autohide(false), cx);
            }
            let cockpit = shell.read(cx).cockpit().clone();
            for folder in folders {
                let folder = std::path::absolute(&folder).unwrap_or(folder);
                projects::add(&cockpit, folder, window, cx, |_, _, _| {}).detach();
            }
        })
    })
    .detach_and_log_err(cx);
}
