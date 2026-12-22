use std::cell::RefCell;
use std::ops::Range;
use std::panic;
use std::rc::Rc;

use gpui_kit::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign, TextRun,
    TextStyle, Window, point, relative, size,
};

use super::wrap::{Row, wrap};

pub type Highlights = Rc<[(Range<usize>, HighlightStyle)]>;

pub struct CodeText {
    text: SharedString,
    highlights: Highlights,
}

#[derive(Default)]
struct Wrapped {
    room: Option<Pixels>,
    rows: Vec<Row>,
}

pub struct Laid {
    line: ShapedLine,
    line_height: Pixels,
    wrapped: Rc<RefCell<Wrapped>>,
}

impl CodeText {
    pub fn new(text: SharedString, highlights: Highlights) -> Self {
        Self { text, highlights }
    }

    fn runs(&self, style: &TextStyle) -> Vec<TextRun> {
        let mut runs = Vec::new();
        let mut at = 0;
        for (range, highlight) in self.highlights.iter() {
            if at < range.start {
                runs.push(style.to_run(range.start - at));
            }
            runs.push(style.clone().highlight(*highlight).to_run(range.len()));
            at = range.end;
        }
        if at < self.text.len() {
            runs.push(style.to_run(self.text.len() - at));
        }
        runs
    }
}

impl Wrapped {
    fn fit(&mut self, line: &ShapedLine, room: Pixels) {
        if self.room != Some(room) {
            self.rows = wrap(line, room);
            self.room = Some(room);
        }
    }
}

impl Element for CodeText {
    type RequestLayoutState = Laid;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let line = window.text_system().shape_line(
            self.text.clone(),
            font_size,
            &self.runs(&text_style),
            None,
        );
        let wrapped = Rc::new(RefCell::new(Wrapped::default()));
        let laid = Laid {
            line: line.clone(),
            line_height,
            wrapped: Rc::clone(&wrapped),
        };
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, move |known, available, _, _| {
            let room = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
            });
            let Some(room) = room else {
                return size(line.width(), line_height);
            };
            let mut wrapped = wrapped.borrow_mut();
            wrapped.fit(&line, room);
            size(room, line_height * wrapped.rows.len() as f32)
        });
        (id, laid)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        _: &mut Window,
        _: &mut App,
    ) {
        laid.wrapped.borrow_mut().fit(&laid.line, bounds.size.width);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let wrapped = laid.wrapped.borrow();
        let mask = window.content_mask().bounds;
        let mut pieces = laid.line.cursor();
        for (index, row) in wrapped.rows.iter().enumerate() {
            let top = bounds.top() + laid.line_height * index as f32;
            if top > mask.bottom() {
                break;
            }
            let piece = if wrapped.rows.len() == 1 {
                laid.line.clone()
            } else {
                pieces.take_until(row.text.end)
            };
            if top + laid.line_height < mask.top() {
                continue;
            }
            let origin = point(bounds.left() + row.indent, top);
            if let Err(problem) =
                piece.paint(origin, laid.line_height, TextAlign::Left, None, window, cx)
            {
                tracing::debug!(%problem, "a code line was not painted");
            }
        }
    }
}
