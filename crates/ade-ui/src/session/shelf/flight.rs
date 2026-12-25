use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Corners, Global, ObjectFit, Pixels, RenderImage, Window, canvas,
    deferred, point,
};

use crate::motion::{now, opened};
use crate::tokens::motion::OPENS;
use crate::tokens::radius;

pub(crate) struct Lifted {
    file: PathBuf,
    from: Bounds<Pixels>,
    since: Cell<Option<Instant>>,
}

impl Global for Lifted {}

pub(crate) fn lifts(file: &Path, from: Bounds<Pixels>, cx: &mut App) {
    cx.set_global(Lifted {
        file: file.to_path_buf(),
        from,
        since: Cell::new(None),
    });
}

fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, share: f32) -> Bounds<Pixels> {
    let on_the_way = |one: Pixels, other: Pixels| one + (other - one) * share;
    Bounds::from_corners(
        point(
            on_the_way(from.left(), to.left()),
            on_the_way(from.top(), to.top()),
        ),
        point(
            on_the_way(from.right(), to.right()),
            on_the_way(from.bottom(), to.bottom()),
        ),
    )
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
            let place = between(from, bounds, share);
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

#[cfg(test)]
mod tests {
    use gpui_kit::{px, size};

    use super::*;

    #[test]
    fn a_picture_leaves_from_its_place_and_ends_on_the_tile() {
        let phone = Bounds::new(point(px(700.), px(300.)), size(px(110.), px(18.)));
        let tile = Bounds::new(point(px(80.), px(600.)), size(px(56.), px(56.)));
        assert_eq!(between(phone, tile, 0.), phone);
        assert_eq!(between(phone, tile, 1.), tile);
        let half = between(phone, tile, 0.5);
        assert!(half.left() < phone.left() && half.left() > tile.left());
    }
}
