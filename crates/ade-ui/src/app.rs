use ade_core::{BusSubscription, DemoFeed, EventBus};
use anyhow::{Context as _, Result};
use gpui_kit::component::TitleBar;
use gpui_kit::{
    App, AppContext as _, Bounds, KeyBinding, TaskExt as _, WindowBounds, WindowOptions, actions,
    size,
};

use crate::launch::Launch;
use crate::shell::Shell;
use crate::theme::layout;
use crate::{assets, smoke, theme};

actions!(usta, [Quit]);

const BUS_CAPACITY: usize = 8_192;
const BACKGROUND_THREADS: usize = 2;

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
    let demo = runtime.spawn(DemoFeed::new(bus.clone()).run());
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| start(launch, subscription, bus, cx));
    demo.abort();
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

fn start(launch: Launch, subscription: BusSubscription, bus: EventBus, cx: &mut App) {
    gpui_kit::init(cx);
    let bundled_fonts = match assets::register_fonts(cx) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "bundled fonts were not registered, falling back to system fonts");
            false
        }
    };
    theme::apply(cx, bundled_fonts);
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    open_main_window(launch, subscription, bus, cx);
}

fn open_main_window(launch: Launch, subscription: BusSubscription, bus: EventBus, cx: &mut App) {
    let bounds = Bounds::centered(None, size(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)),
        focus: !launch.smoke,
        show: true,
        ..TitleBar::window_options()
    };
    gpui_kit::open_window(options, cx, move |window, cx| {
        if launch.smoke {
            smoke::arm(window, cx);
        }
        cx.new(|cx| Shell::new(Some(subscription), Some(bus), window, cx))
    })
    .detach_and_log_err(cx);
}
