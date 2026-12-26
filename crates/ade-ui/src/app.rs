use std::path::PathBuf;

use ade_core::journal::Pen;
use ade_core::{BusSubscription, EventBus, Layout, Scene, allow_many_files, journal, time};
use ade_mcp::Toolbox;
use anyhow::{Context as _, Result};
use gpui_kit::{
    App, AppContext as _, Bounds, Entity, TaskExt as _, Window, WindowBounds, WindowOptions, size,
};

use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::{Layer as _, SubscriberExt as _};
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::closed::{self, Part};
use crate::cockpit::{Cockpit, Person};
use crate::column_head;
use crate::demo;
use crate::demo_ground::DemoGround;
use crate::glass;
use crate::hearing::{Ear, Heard, Hears};
use crate::instance;
use crate::launch::Launch;
use crate::look;
use crate::news;
use crate::offscreen;
use crate::shell::Shell;
use crate::sounds;
use crate::stage;
use crate::storage::{Keeper, Shut, Stored};
use crate::terminals;
use crate::theme::layout;
use crate::tongue;
use crate::trouble::report::Versions;
use crate::{
    about, assets, carried, gallery, hearing, history, layout_memory, prefs, projects, quit,
    release, shortcuts, smoke, storage, terminal, theme, tips, tools,
};

const APP_ID: &str = "dev.usta.app";
const APP_NAME: &str = "Usta";
const BUS_CAPACITY: usize = 8_192;
const BACKGROUND_THREADS: usize = 2;

struct Feeds {
    subscription: BusSubscription,
    bus: EventBus,
    keeper: Option<Keeper>,
    hearing: Option<(Result<Hears, String>, Ear)>,
    pretend: Option<Toolbox>,
    host: Option<std::sync::Arc<ade_host::Link>>,
}

pub fn run(launch: Launch) -> Result<()> {
    if launch.only_begins {
        return Ok(());
    }
    if let Some(proxying) = &launch.proxy {
        return tools::serve(proxying);
    }
    if let Some(screening) = &launch.screen {
        return ade_devices::ios::serve_screen(&screening.simulator, &screening.port)
            .context("showing the simulator's screen");
    }
    if let Some(board) = &launch.fetch {
        return carried::serve(board).context("reading the pasteboard");
    }
    if let Some(folder) = &launch.sounds {
        return sounds::write_into(folder).context("writing the sounds");
    }
    offscreen::check()?;
    if let Some(plan) = &launch.finish {
        return release::finish(plan);
    }
    init_tracing();
    ade_core::ready_to_fork();
    if let Err(error) = allow_many_files() {
        tracing::warn!(%error, "the limit of open files stays as it was");
    }
    if launch.scene.is_some() {
        time::hold_for_all(Scene::held_at());
    }
    let claimed = match launch.bridge_home() {
        Some(home) => match release::claimed_in_turn(&home) {
            Some(claimed) => Some(claimed),
            None => {
                eprintln!("usta: {}", instance::taken_message(&home));
                return instance::refuse(&home);
            }
        },
        None => None,
    };
    release::looks_after_a_new_version(&launch);
    begin_the_journal(launch.journal_folder());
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
        None => stage::scene_toolbox(),
    });
    let host = launch.bridge_home().zip(launch.store_path());
    let host = host.and_then(|(home, store)| {
        terminals::link_to_the_host(
            runtime.handle(),
            &home,
            &store,
            &bus,
            closed::agents_outlive_the_window(),
        )
    });
    let hearing = launch.bridge_home().map(|home| {
        let ear = Ear::new(runtime.handle(), bus.clone(), home);
        match &host {
            Some(host) => (Ok(Hears::AtTheHost(std::sync::Arc::clone(host))), ear),
            None => (runtime.block_on(ear.listen()).map(Hears::from), ear),
        }
    });
    let keeper = launch
        .store_path()
        .map(|path| Keeper::new(runtime.handle(), bus.clone(), path).at_the_host(host.clone()));
    let feeds = Feeds {
        subscription,
        bus,
        keeper,
        hearing,
        pretend,
        host,
    };
    let chosen = prefs::Loaded::read(launch.prefs_file());
    let layout_file = launch.layout_file();
    let kept = layout_file
        .as_deref()
        .map_or_else(Layout::default, Layout::load);
    let (application, script) = offscreen::application()?;
    quit::stand_at_the_door();
    application
        .with_assets(crate::assets::FineIcons)
        .run(move |cx| {
            layout_memory::install(layout_file, kept, cx);
            start(launch, feeds, chosen, cx);
            if let Some(script) = script {
                script.play(cx);
            }
        });
    drop(claimed);
    Ok(())
}

fn init_tracing() {
    let to_the_terminal = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_filter(LevelFilter::INFO);
    let installed = tracing_subscriber::registry()
        .with(to_the_terminal)
        .with(Pen::layer())
        .try_init();
    if let Err(error) = installed {
        eprintln!("usta: logging is off: {error}");
    }
}

fn begin_the_journal(folder: Option<PathBuf>) {
    let Some(folder) = folder else {
        return;
    };
    let begun = journal::begin(
        &folder,
        &format!("Usta {} starts", env!("CARGO_PKG_VERSION")),
    );
    if let Err(error) = begun {
        tracing::warn!(%error, "there is no journal");
    }
}

fn start(launch: Launch, feeds: Feeds, chosen: prefs::Loaded, cx: &mut App) {
    cx.set_app_identity(APP_ID, APP_NAME);
    gpui_kit::init(cx);
    tongue::learn_from_macos(cx);
    prefs::install(chosen, cx);
    let bundled_fonts = match assets::register_fonts(cx) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "bundled fonts were not registered, falling back to system fonts");
            false
        }
    };
    theme::apply(cx, bundled_fonts);
    cx.on_app_quit(|_| async { journal::tell("Usta quits") })
        .detach();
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
        demo::open_through(demo::another_usta, cx);
    } else if !launch.smoke {
        demo::open_through(demo::another_usta, cx);
        if launch.scene.is_none() || offscreen::wants_tips() {
            tips::begin(cx);
        }
        if !offscreen::is_driven() {
            sounds::play_aloud(cx);
        }
    }
    if let Some(room) = launch.update_room() {
        release::has_to_tidy_first(cx);
        release::unfolds(&room, cx);
    }
    learn_the_version(release::hands_for(&launch), cx);
    open_main_window(launch, feeds, cx);
}

fn learn_the_version(hands: Option<release::Hands>, cx: &App) {
    let read = cx.background_spawn(async { Versions::read(None) });
    let watched = release::door().zip(hands);
    cx.spawn(async move |cx| {
        let versions = read.await;
        cx.update(|cx| {
            journal::tell(&versions.line());
            if let Some((door, hands)) = watched {
                release::watch(&versions.usta, versions.build.as_deref(), door, hands, cx);
            }
            about::stand(versions, cx);
        });
    })
    .detach();
}

fn connect(
    cockpit: &Entity<Cockpit>,
    hearing: Option<(Result<Hears, String>, Ear)>,
    stored: Option<(Result<Stored, Shut>, Keeper)>,
    home: Option<PathBuf>,
    (person, ground): (Option<Person>, Option<DemoGround>),
    window: &mut Window,
    cx: &mut App,
) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.read_the_store(false, cx);
        if let Some(home) = home {
            cockpit.use_home(home, cx);
        }
        cockpit.use_person(person);
        cockpit.use_demo_ground(ground);
    });
    let kept = history::Kept::default();
    if let Some((stored, keeper)) = stored {
        history::settle(cockpit, stored, keeper, &kept, window, cx);
    }
    let heard = Heard::default();
    if let Some((bridge, ear)) = hearing {
        hearing::settle(cockpit, bridge, ear, &heard, cx);
    }
    cx.on_app_quit(move |cx| {
        ade_project::gates::stop_all();
        ade_core::end_all_flows();
        let (stored, (bridge, toolbox)) = (kept.take(), heard.take());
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
        keeper,
        hearing,
        pretend,
        host,
    } = feeds;
    let copies = keeper.as_ref().map(Keeper::copies);
    let opened_store = keeper.as_ref().map(Keeper::open);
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
    let person = launch.person();
    let ground = launch
        .demo
        .then(|| DemoGround::in_folder(&std::env::temp_dir()));
    let inbox = home.clone();
    let worktrees = launch.worktrees_home();
    let updates = launch.update_room();
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        if launch.smoke {
            smoke::arm(window, cx);
        }
        offscreen::put_the_pointer_aside(window, cx);
        window
            .observe_window_appearance(|_, cx| {
                let choice = prefs::read(cx).look.clone();
                look::follow(&choice, cx);
            })
            .detach();
        let shell = cx.new(|cx| Shell::new(Some(subscription), Some(bus.clone()), window, cx));
        let cockpit = shell.read(cx).cockpit().clone();
        let reading = launch.store_path().is_some();
        cockpit.update(cx, |cockpit, cx| {
            cockpit.read_the_store(reading, cx);
            if let Some(host) = host {
                let terminals = cockpit.terminals().clone();
                terminals.update(cx, |terminals, _| terminals.live_at(host));
            }
            if let Some(copies) = copies {
                cockpit.tell_of_a_copy(copies, cx);
            }
        });
        if !launch.smoke && !launch.demo {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.read_greetings_from(ade_bridge::config_file());
                cockpit.feel_the_connection(std::sync::Arc::new(ade_bridge::reaches_claude));
                cockpit.check_readiness(cx);
                cockpit.look_where_usta_stands(cx);
                if Part::Links.is_open() {
                    cockpit.follow_the_prs_of_this_mac(cx);
                }
            });
        }
        match (pretend, launch.scene) {
            (Some(toolbox), Some(scene)) => {
                stage::set(scene, &shell, toolbox, &bus, cx);
                stage::remembers(scene, &cockpit, cx);
            }
            (Some(toolbox), None) if launch.smoke => {
                cockpit.update(cx, |cockpit, cx| cockpit.use_tools(toolbox, None, cx));
            }
            (Some(toolbox), None) => stage::begin(&shell, toolbox, &bus, window, cx),
            (None, _) => {}
        }
        shortcuts::bind(&shell, window, cx);
        let opened = shell.clone();
        cx.defer(move |cx| opened.update(cx, |shell, cx| shell.restores_the_panel(cx)));
        carried::install(inbox.as_deref(), window, cx);
        shell
    });
    cx.spawn(async move |cx| {
        let (window, shell) = opened.await?;
        let stored = match opened_store {
            Some(opened) => Some(opened.await),
            None => None,
        };
        window.update(cx, |_, window, cx| {
            let cockpit = shell.read(cx).cockpit().clone();
            cockpit.update(cx, |cockpit, cx| {
                cockpit.use_worktrees(worktrees);
                cockpit.clears_old_copies(cx);
            });
            shell.update(cx, |shell, cx| {
                shell.keeps_code_at(home.as_deref(), window, cx)
            });
            connect(
                &cockpit,
                hearing,
                stored.zip(keeper),
                home,
                (person, ground),
                window,
                cx,
            );
            if let Some(updates) = updates {
                release::begins_here(&cockpit, updates, window, cx);
                news::soon(window, cx);
            }
            for folder in folders {
                let folder = std::path::absolute(&folder).unwrap_or(folder);
                projects::add(&cockpit, folder, window, cx).detach();
            }
        })
    })
    .detach_and_log_err(cx);
}
