use std::path::PathBuf;

use ade_core::{Layout, WindowPlace, time};
use gpui_kit::{App, AppContext as _, Bounds, DisplayId, Global, Pixels, Size, Task, Window, px};

use crate::outbox::Outbox;
use crate::prefs::SAVE_DELAY;
use crate::theme::layout;

#[derive(Default)]
struct AppLayout {
    current: Layout,
    file: Option<PathBuf>,
    outbox: Outbox<Layout>,
    saving: Option<Task<()>>,
}

impl Global for AppLayout {}

impl AppLayout {
    fn is_closed(&mut self) {
        let now = time::now().timestamp_millis();
        self.current.left_at.get_or_insert(now);
        if let Some(file) = self.file.clone() {
            self.outbox.put(file, self.current.clone());
        }
    }
}

pub fn install(file: Option<PathBuf>, current: Layout, cx: &mut App) {
    cx.set_global(AppLayout {
        current,
        file,
        ..AppLayout::default()
    });
    cx.on_app_quit(|cx| {
        let kept = cx.default_global::<AppLayout>();
        kept.is_closed();
        let outbox = kept.outbox.clone();
        cx.background_spawn(async move {
            if let Some(Err(error)) = outbox.write() {
                tracing::warn!(%error, "the window layout was not saved at quit");
            }
        })
    })
    .detach();
}

pub fn current(cx: &App) -> Layout {
    cx.try_global::<AppLayout>()
        .map_or_else(Layout::default, |kept| kept.current.clone())
}

pub fn change(cx: &mut App, edit: impl FnOnce(&mut Layout)) {
    let kept = cx.default_global::<AppLayout>();
    let mut wanted = kept.current.clone();
    edit(&mut wanted);
    if wanted == kept.current {
        return;
    }
    kept.current = wanted.clone();
    let Some(file) = kept.file.clone() else {
        return;
    };
    let outbox = kept.outbox.clone();
    outbox.put(file, wanted);
    let saving = cx.spawn(async move |cx| {
        cx.background_executor().timer(SAVE_DELAY).await;
        let written = cx.background_spawn(async move { outbox.write() }).await;
        if let Some(Err(error)) = written {
            tracing::warn!(%error, "the window layout was not saved");
        }
    });
    cx.default_global::<AppLayout>().saving = Some(saving);
}

pub fn sidebar_width(kept: &Layout) -> Pixels {
    width_within(
        kept.sidebar_width,
        layout::SIDEBAR_RANGE,
        layout::SIDEBAR_WIDTH,
    )
}

pub fn panel_width(kept: &Layout) -> Pixels {
    width_within(kept.panel_width, layout::PANEL_RANGE, layout::PANEL_WIDTH)
}

fn width_within(kept: Option<f32>, range: std::ops::Range<Pixels>, usual: Pixels) -> Pixels {
    kept.filter(|width| width.is_finite())
        .map_or(usual, |width| px(width).clamp(range.start, range.end))
}

pub fn place_of(window: &Window, cx: &App) -> Option<WindowPlace> {
    let display = window.display(cx)?.uuid().ok()?.to_string();
    let bounds = window.window_bounds().get_bounds();
    Some(WindowPlace {
        display,
        x: bounds.origin.x.into(),
        y: bounds.origin.y.into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    })
}

fn least_window() -> Size<Pixels> {
    gpui_kit::size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)
}

pub fn placed_on(place: &WindowPlace, screen: Size<Pixels>) -> Option<Bounds<Pixels>> {
    placed_at_least(place, least_window(), screen)
}

fn placed_at_least(
    place: &WindowPlace,
    least: Size<Pixels>,
    screen: Size<Pixels>,
) -> Option<Bounds<Pixels>> {
    let figures = [place.x, place.y, place.width, place.height];
    if !figures.iter().all(|figure| figure.is_finite()) {
        return None;
    }
    let width = px(place.width).max(least.width).min(screen.width);
    let height = px(place.height).max(least.height).min(screen.height);
    let (x, y) = (px(place.x), px(place.y));
    let seen = (x + width).min(screen.width) - x.max(px(0.));
    let reachable = seen >= layout::REACHABLE_WIDTH
        && y >= px(0.)
        && y <= screen.height - layout::REACHABLE_HEIGHT;
    reachable.then(|| Bounds {
        origin: gpui_kit::point(x, y),
        size: gpui_kit::size(width, height),
    })
}

pub fn restored(place: Option<WindowPlace>, cx: &App) -> Option<(DisplayId, Bounds<Pixels>)> {
    restored_at_least(place, least_window(), cx)
}

pub fn restored_at_least(
    place: Option<WindowPlace>,
    least: Size<Pixels>,
    cx: &App,
) -> Option<(DisplayId, Bounds<Pixels>)> {
    let place = place?;
    let display = cx.displays().into_iter().find(|display| {
        display
            .uuid()
            .is_ok_and(|uuid| uuid.to_string() == place.display)
    })?;
    let bounds = placed_at_least(&place, least, display.bounds().size)?;
    Some((display.id(), bounds))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(x: f32, y: f32, width: f32, height: f32) -> WindowPlace {
        WindowPlace {
            display: "main".to_owned(),
            x,
            y,
            width,
            height,
        }
    }

    fn screen() -> Size<Pixels> {
        gpui_kit::size(px(1512.), px(982.))
    }

    #[test]
    fn a_window_that_was_on_screen_comes_back_where_it_was() {
        let bounds = placed_on(&place(40., 60., 1200., 800.), screen()).unwrap();
        assert_eq!(bounds.origin, gpui_kit::point(px(40.), px(60.)));
        assert_eq!(bounds.size, gpui_kit::size(px(1200.), px(800.)));
    }

    #[test]
    fn a_window_nobody_could_reach_falls_back_to_the_default() {
        for lost in [
            place(2000., 60., 1200., 800.),
            place(-1150., 60., 1200., 800.),
            place(40., -30., 1200., 800.),
            place(40., 970., 1200., 800.),
            place(f32::NAN, 60., 1200., 800.),
        ] {
            assert_eq!(placed_on(&lost, screen()), None, "{lost:?}");
        }
    }

    #[test]
    fn a_size_outside_the_screen_or_the_minimum_is_brought_back_within() {
        let large = placed_on(&place(0., 30., 4000., 3000.), screen()).unwrap();
        assert_eq!(large.size, screen());
        let small = placed_on(&place(0., 30., 10., 10.), screen()).unwrap();
        assert_eq!(
            small.size,
            gpui_kit::size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)
        );
    }
}
