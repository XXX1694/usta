use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use ade_bridge::Bridge;
use ade_core::{BusSubscription, DemoFeed, EventBus, Layout, Scene, time};
use ade_mcp::Toolbox;
use anyhow::{Context as _, Result};
use gpui_kit::{
    App, AppContext as _, Bounds, Entity, TaskExt as _, Window, WindowBounds, WindowOptions, size,
};
use tokio::task::JoinHandle;

use crate::cockpit::Cockpit;
use crate::column_head;
use crate::demo;
use crate::glass;
use crate::instance;
use crate::launch::Launch;
use crate::offscreen;
use crate::shell::Shell;
use crate::stage;
use crate::storage::Stored;
use crate::terminals::ToolServer;
use crate::theme::layout;
use crate::toasts::{self, Toast};
use crate::{
    assets, gallery, layout_memory, prefs, projects, quit, shortcuts, smoke, storage, terminal,
    theme, tools,
};

const APP_ID: &str = "dev.usta.app";
const APP_NAME: &str = "Usta";
const BUS_CAPACITY: usize = 8_192;
const BACKGROUND_THREADS: usize = 2;

struct Feeds {
    subscription: BusSubscription,
    bus: EventBus,
    storage: Option<JoinHandle<Result<Stored>>>,
    bridge: Option<Result<Bridge, String>>,
    tooling: Option<Tooling>,
    pretend: Option<Toolbox>,
}

struct Tooling {
    toolbox: Toolbox,
    server: Option<ToolServer>,
}

pub fn run(launch: Launch) -> Result<()> {
    if let Some(proxying) = &launch.proxy {
        return tools::serve(proxying);
    }
    if let Some(screening) = &launch.screen {
        return ade_devices::ios::serve_screen(&screening.simulator, &screening.port)
            .context("showing the simulator's screen");
    }
    offscreen::check()?;
    init_tracing();
    if launch.scene.is_some() {
        time::hold(Scene::held_at());
    }
    let claimed = match launch.bridge_home() {
        Some(home) => match instance::claim(&home) {
            Some(claimed) => Some(claimed),
            None => {
                eprintln!("usta: {}", instance::taken_message(&home));
                return instance::refuse(&home);
            }
        },
        None => None,
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(BACKGROUND_THREADS)
        .thread_name("usta-background")
        .enable_io()
        .enable_time()
        .build()
        .context("starting the background runtime")?;
    let bus = EventBus::new(BUS_CAPACITY);
    let subscription = bus.subscribe();
    let pretend = launch.demo.then(|| match launch.scene {
        Some(scene) => stage::toolbox_for(scene),
        None => stage::demo_toolbox(&bus),
    });
    let demo = pretend
        .clone()
        .filter(|_| launch.scene.is_none())
        .map(|toolbox| {
            runtime.spawn(stage::hand_out(bus.subscribe(), toolbox));
            runtime.spawn(DemoFeed::new(bus.clone()).run())
        });
    let served = launch.bridge_home().map(|home| {
        let toolbox = Toolbox::new(bus.clone(), &home);
        let bridge = runtime
            .block_on(Bridge::start_serving(
                &home,
                bus.clone(),
                Arc::new(toolbox.clone()),
            ))
            .map_err(|error| error.to_string());
        let server = std::env::current_exe()
            .ok()
            .map(|program| ToolServer { program, home });
        (bridge, Tooling { toolbox, server })
    });
    let (bridge, tooling) = served.unzip();
    let storage = launch
        .store_path()
        .map(|path| storage::start(runtime.handle(), bus.clone(), path));
    let feeds = Feeds {
        subscription,
        bus,
        storage,
        bridge,
        tooling,
        pretend,
    };
    let chosen = prefs::Loaded::read(launch.prefs_file());
    let layout_file = launch.layout_file();
    let kept = layout_file
        .as_deref()
        .map_or_else(Layout::default, Layout::load);
    let (application, script) = offscreen::application()?;
    application
        .with_assets(crate::assets::FineIcons)
        .run(move |cx| {
            layout_memory::install(layout_file, kept, cx);
            start(launch, feeds, chosen, cx);
            if let Some(script) = script {
                script.play(cx);
            }
        });
    if let Some(demo) = demo {
        demo.abort();
    }
    drop(claimed);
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

fn start(launch: Launch, feeds: Feeds, chosen: prefs::Loaded, cx: &mut App) {
    cx.set_app_identity(APP_ID, APP_NAME);
    gpui_kit::init(cx);
    prefs::install(chosen, cx);
    let bundled_fonts = match assets::register_fonts(cx) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "bundled fonts were not registered, falling back to system fonts");
            false
        }
    };
    theme::apply(cx, bundled_fonts);
    terminal::bind_keys(cx);
    glass::bind_keys(cx);
    shortcuts::bind_keys(cx);
    shortcuts::bind_application(cx);
    cx.set_menus(shortcuts::menus());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    if launch.gallery {
        gallery::open(launch.smoke, cx);
        return;
    }
    if launch.demo && launch.scene.is_none() {
        demo::stand_here(cx);
    } else if !launch.smoke {
        demo::open_through(demo::another_usta, cx);
    }
    open_main_window(launch, feeds, cx);
}

fn connect(
    cockpit: &Entity<Cockpit>,
    bridge: Option<Result<Bridge, String>>,
    stored: Option<Result<Stored, String>>,
    home: Option<PathBuf>,
    tooling: Option<Tooling>,
    window: &mut Window,
    cx: &mut App,
) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.read_the_store(false, cx);
        if let Some(home) = home {
            cockpit.use_home(home, cx);
        }
    });
    let mut kept = None;
    match stored {
        Some(Ok(stored)) => {
            let store = Arc::clone(&stored.store);
            cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
            let stored = Arc::new(stored);
            quit::save_first(Arc::clone(&stored), cx);
            kept = Some(stored);
        }
        Some(Err(problem)) => {
            tracing::error!(%problem, "the store is not available");
            toasts::push(
                Toast::error(format!("Nothing will be saved: {problem}")),
                window,
                cx,
            );
        }
        None => {}
    }
    let (mut running, mut closing) = (None, None);
    match bridge {
        Some(Ok(bridge)) => {
            let installer = bridge.installer();
            cockpit.update(cx, |cockpit, cx| cockpit.use_hooks(installer, cx));
            running = Some(bridge);
            if let Some(Tooling { toolbox, server }) = tooling {
                closing = Some(toolbox.clone());
                let playing = toolbox.clone();
                quit::end_runs_first(move || playing.end_runs(), cx);
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.use_tools(toolbox, server, cx);
                    cockpit.probe_devices(cx);
                });
            }
        }
        Some(Err(problem)) => {
            tracing::error!(%problem, "the Claude Code bridge did not start");
            toasts::push(
                Toast::error(format!("Claude Code events are off: {problem}")),
                window,
                cx,
            );
        }
        None => {}
    }
    let leaving = Rc::new(RefCell::new((kept, running, closing)));
    cx.on_app_quit(move |cx| {
        ade_project::gates::stop_all();
        let (stored, bridge, toolbox) = leaving.take();
        let saved = stored.map(|stored| cx.background_spawn(storage::put_away(stored)));
        let retired = quit::at_once(move || {
            if let Some(toolbox) = toolbox {
                toolbox.close_all();
            }
            drop(bridge);
        });
        async move {
            if let Some(saved) = saved {
                saved.await;
            }
            retired.await;
        }
    })
    .detach();
}

fn open_main_window(launch: Launch, feeds: Feeds, cx: &mut App) {
    let Feeds {
        subscription,
        bus,
        storage,
        bridge,
        tooling,
        pretend,
    } = feeds;
    let usual = || {
        let size = size(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
        (None, Bounds::centered(None, size, cx))
    };
    let (display_id, bounds) = layout_memory::restored(layout_memory::current(cx).window, cx)
        .map_or_else(usual, |(display, bounds)| (Some(display), bounds));
    let options = WindowOptions {
        display_id,
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)),
        focus: !launch.smoke,
        show: true,
        inactive_frame_interval: None,
        ..column_head::window_options()
    };
    let folders = launch.projects.clone();
    let home = launch.bridge_home();
    let worktrees = launch.worktrees_home();
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        if launch.smoke {
            smoke::arm(window, cx);
        }
        offscreen::put_the_pointer_aside(window, cx);
        let shell = cx.new(|cx| Shell::new(Some(subscription), Some(bus.clone()), window, cx));
        let cockpit = shell.read(cx).cockpit().clone();
        let reading = launch.store_path().is_some();
        cockpit.update(cx, |cockpit, cx| cockpit.read_the_store(reading, cx));
        if !launch.smoke && launch.scene.is_none() {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.read_greetings_from(ade_bridge::config_file());
                cockpit.feel_the_connection(std::sync::Arc::new(ade_bridge::reaches_claude));
                cockpit.check_readiness(cx);
            });
        }
        match (pretend, launch.scene) {
            (Some(toolbox), Some(scene)) => stage::set(scene, &shell, toolbox, &bus, cx),
            (Some(toolbox), None) => {
                cockpit.update(cx, |cockpit, cx| cockpit.use_tools(toolbox, None, cx));
            }
            (None, _) => {}
        }
        shortcuts::bind(&shell, window, cx);
        if let Some(problem) = prefs::problem(cx) {
            toasts::push(
                Toast::error(format!("Settings were not read: {problem}")),
                window,
                cx,
            );
        }
        shell
    });
    cx.spawn(async move |cx| {
        let (window, shell) = opened.await?;
        let stored = match storage {
            Some(storage) => Some(match storage.await {
                Ok(Ok(stored)) => Ok(stored),
                Ok(Err(error)) => Err(format!("{error:#}")),
                Err(error) => Err(error.to_string()),
            }),
            None => None,
        };
        window.update(cx, |_, window, cx| {
            let cockpit = shell.read(cx).cockpit().clone();
            cockpit.update(cx, |cockpit, _| cockpit.use_worktrees(worktrees));
            connect(&cockpit, bridge, stored, home, tooling, window, cx);
            for folder in folders {
                let folder = std::path::absolute(&folder).unwrap_or(folder);
                projects::add(&cockpit, folder, window, cx, |_, _, _| {}).detach();
            }
        })
    })
    .detach_and_log_err(cx);
}
