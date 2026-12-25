use std::panic::Location;
use std::rc::Rc;

use gpui_kit::component::input::EditorState;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Edges, Element, ElementId, Entity,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Position, Style, Window, point,
    relative, size,
};

pub(super) type Face = Rc<dyn Fn(Pixels, Pixels, &mut Window, &mut App) -> AnyElement>;

pub(super) struct Block {
    pub(super) line: usize,
    pub(super) is_above: bool,
    pub(super) rows: usize,
    pub(super) face: Face,
}

pub(super) struct Beside {
    field: Entity<EditorState>,
    blocks: Vec<Block>,
}

pub(super) fn beside(field: &Entity<EditorState>, blocks: Vec<Block>) -> Beside {
    Beside {
        field: field.clone(),
        blocks,
    }
}

impl Beside {
    fn places(&self, cx: &App) -> Vec<(Bounds<Pixels>, Pixels, Pixels, Face)> {
        let field = self.field.read(cx);
        let Some(height) = field.line_height() else {
            return Vec::new();
        };
        let origin = field.text_origin_offset().unwrap_or_default();
        let place = |block: &Block| {
            let row = field.row_bounds(block.line)?;
            let room = height * block.rows as f32;
            let top = match block.is_above {
                true => row.top() - room,
                false => row.bottom(),
            };
            let bounds = Bounds::new(point(row.left(), top), size(row.size.width, room));
            Some((bounds, origin, height, Rc::clone(&block.face)))
        };
        self.blocks.iter().filter_map(place).collect()
    }
}

impl Element for Beside {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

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
            position: Position::Absolute,
            inset: Edges::all(Pixels::ZERO.into()),
            size: size(relative(1.).into(), relative(1.).into()),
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
    ) -> Vec<AnyElement> {
        let places = self.places(cx);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let near = places
                .into_iter()
                .filter(|(place, ..)| place.intersects(&bounds));
            let near: Vec<_> = near.collect();
            near.into_iter()
                .map(|(place, origin, height, face)| {
                    let mut block = face(origin, height, window, cx);
                    let room = place.size.map(AvailableSpace::Definite);
                    block.prepaint_as_root(place.origin, room, window, cx);
                    block
                })
                .collect()
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        blocks: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for block in blocks {
                block.paint(window, cx);
            }
        });
    }
}
