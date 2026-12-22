use std::panic::Location;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Length, Pixels, Style, Window, div, relative, size,
};

type Build = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

pub struct Lazy {
    height: Option<Pixels>,
    always: bool,
    build: Option<Build>,
    row: Option<AnyElement>,
}

pub fn lazy(
    height: impl Into<Option<Pixels>>,
    always: bool,
    build: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
) -> Lazy {
    Lazy {
        height: height.into(),
        always,
        build: Some(Box::new(build)),
        row: None,
    }
}

fn is_near(row: Bounds<Pixels>, view: Bounds<Pixels>) -> bool {
    row.bottom() >= view.top() - row.size.height && row.top() <= view.bottom() + row.size.height
}

impl Element for Lazy {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
        let build = self.build.take_if(|_| self.height.is_none());
        self.row = build.map(|build| build(window, cx));
        if let Some(row) = &mut self.row {
            return (row.request_layout(window, cx), ());
        }
        let mut style = Style::default();
        let height = self.height.map_or(Length::Auto, Length::from);
        style.size = size(relative(1.).into(), height);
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
    ) {
        if let Some(row) = &mut self.row {
            row.prepaint(window, cx);
            return;
        }
        let is_wanted = self.always || window.is_a11y_active();
        if !is_wanted && !is_near(bounds, window.content_mask().bounds) {
            return;
        }
        let room = bounds.size.map(AvailableSpace::Definite);
        self.row = self.build.take().map(|build| {
            let row = div().size_full().child(build(window, cx));
            let mut row = row.into_any_element();
            row.prepaint_as_root(bounds.origin, room, window, cx);
            row
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(row) = &mut self.row {
            row.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px};

    use super::*;

    #[test]
    fn only_rows_in_or_beside_the_view_are_built() {
        let row =
            |top: f32, height: f32| Bounds::new(point(px(0.), px(top)), size(px(10.), px(height)));
        let view = row(100., 200.);
        assert!(is_near(row(150., 40.), view));
        assert!(is_near(row(30., 40.), view), "the next one up");
        assert!(is_near(row(330., 40.), view), "the next one down");
        assert!(!is_near(row(0., 40.), view));
        assert!(!is_near(row(400., 40.), view));
    }
}
