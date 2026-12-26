use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Corners, Global, ObjectFit, Pixels, RenderImage, Window, canvas,
    deferred,
};

use crate::glass::TakesOff;
use crate::motion::{down_and_across, now, opened, progress};
use crate::tokens::motion::{OPENS, WORDS_COME, WORDS_WAIT};
use crate::tokens::radius;

const LANDS: Duration = OPENS.saturating_sub(WORDS_WAIT);

pub(crate) struct Lifted {
    file: PathBuf,
    from: Bounds<Pixels>,
    since: TakesOff,
}

impl Global for Lifted {}

pub(crate) fn lifts(file: &Path, from: Bounds<Pixels>, cx: &mut App) -> TakesOff {
    let since = TakesOff::default();
    cx.set_global(Lifted {
        file: file.to_path_buf(),
        from,
        since: since.clone(),
    });
    since
}

pub(super) fn in_flight(
    file: &Path,
    image: &Arc<RenderImage>,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let lifted = cx.try_global::<Lifted>().filter(|it| it.file == file)?;
    if cx.reduce_motion() {
        return None;
    }
    let at = now(cx);
    let since = lifted.since.get().unwrap_or(at);
    lifted.since.set(Some(since));
    let passed = at.saturating_duration_since(since);
    if passed >= OPENS {
        return None;
    }
    window.request_animation_frame();
    let (from, share, image) = (lifted.from, opened(passed), Arc::clone(image));
    let picture = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let place = down_and_across(from, bounds, share);
            let whole = ObjectFit::Cover.get_bounds(place, image.size(0));
            let corners = Corners::all(radius::LG);
            let painted = window.paint_image(place, whole, corners, image, 0, false);
            if let Err(error) = painted {
                tracing::debug!(%error, "a picture on its way was not painted");
            }
        },
    )
    .size_full();
    Some(deferred(picture).into_any_element())
}

pub(super) fn words_after(file: &Path, window: &Window, cx: &App) -> f32 {
    let lifted = cx.try_global::<Lifted>().filter(|it| it.file == file);
    let Some(lifted) = lifted.filter(|_| !cx.reduce_motion()) else {
        return 1.;
    };
    let lands = lifted.since.get().map(|since| since + LANDS);
    match lands.filter(|lands| *lands <= now(cx)) {
        Some(lands) => progress(true, Some(lands), WORDS_COME, window, cx),
        None => 0.,
    }
}
