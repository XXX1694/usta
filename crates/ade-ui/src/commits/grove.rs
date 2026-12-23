use std::ops::Range;
use std::panic::Location;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Style, Window, point, relative, size,
};

use super::look::Look;
use super::paint::Rows;

type Build = Box<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement>>;

pub(super) struct Grove {
    look: Rc<Look>,
    shifted: (usize, Pixels),
    build: Build,
}

pub(super) struct Planted {
    seen: Range<usize>,
    rows: Vec<AnyElement>,
}

pub(super) fn grove(
    look: Rc<Look>,
    shifted: (usize, Pixels),
    build: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement> + 'static,
) -> Grove {
    Grove {
        look,
        shifted,
        build: Box::new(build),
    }
}

impl Grove {
    fn rows(&self, seen: Range<usize>, bounds: Bounds<Pixels>) -> Rows<'_> {
        Rows {
            look: &self.look,
            seen,
            origin: bounds.origin,
            shifted: self.shifted,
        }
    }
}

impl IntoElement for Grove {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Grove {
    type RequestLayoutState = ();
    type PrepaintState = Planted;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size = size(relative(1.).into(), self.look.shape.whole().into());
        style.flex_shrink = 0.;
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Planted {
        let view = window.content_mask().bounds;
        let (from, by) = self.shifted;
        let late = if from < usize::MAX { by } else { Pixels::ZERO };
        let seen = self
            .look
            .shape
            .seen(view.top() - bounds.top(), view.bottom() - bounds.top() + late);
        let mut rows = (self.build)(seen.clone(), window, cx);
        let planted = self.rows(seen.clone(), bounds);
        for (at, row) in seen.clone().zip(&mut rows) {
            let room = size(bounds.size.width, self.look.shape.height(at));
            let corner = point(bounds.left(), planted.top(at));
            row.prepaint_as_root(corner, room.map(AvailableSpace::Definite), window, cx);
        }
        Planted { seen, rows }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        planted: &mut Planted,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in &mut planted.rows {
            row.paint(window, cx);
        }
        self.rows(planted.seen.clone(), bounds).paint(window, cx);
    }
}
