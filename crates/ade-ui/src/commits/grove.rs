use std::ops::Range;
use std::panic::Location;
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Style, Window, point, relative, size,
};

use super::arriving::Arriving;
use super::look::Look;
use super::paint::Rows;

type Build = Box<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement>>;

pub(super) struct Grove {
    look: Rc<Look>,
    arriving: Arriving,
    build: Build,
}

pub(super) struct Planted {
    seen: Range<usize>,
    rows: Vec<AnyElement>,
}

pub(super) fn grove(
    look: Rc<Look>,
    arriving: Arriving,
    build: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement> + 'static,
) -> Grove {
    Grove {
        look,
        arriving,
        build: Box::new(build),
    }
}

impl Grove {
    fn rows(&self, seen: Range<usize>, bounds: Bounds<Pixels>) -> Rows<'_> {
        Rows {
            look: &self.look,
            seen,
            origin: bounds.origin,
            arriving: &self.arriving,
        }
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
        let style = Style {
            size: size(relative(1.).into(), self.look.shape.whole().into()),
            flex_shrink: 0.,
            ..Style::default()
        };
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
        let (least, most) = self.arriving.late(&self.look.shape);
        let seen = self.look.shape.seen(
            view.top() - bounds.top() + least,
            view.bottom() - bounds.top() + most,
        );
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
