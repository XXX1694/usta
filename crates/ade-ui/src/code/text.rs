use std::cell::RefCell;
use std::ops::Range;
use std::panic;
use std::rc::Rc;

use gpui_kit::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, HighlightStyle, Hsla,
    InspectorElementId, LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign, TextRun,
    TextStyle, UnderlineStyle, Window, fill, point, px, relative, size,
};

use super::wrap::{Row, wrap};
use crate::tokens::space;

pub type Highlights = Rc<[(Range<usize>, HighlightStyle)]>;

pub struct Margin {
    pub number: Option<u32>,
    pub number_color: Hsla,
    pub number_end: Pixels,
    pub sign: &'static str,
    pub sign_color: Hsla,
    pub text_start: Pixels,
    pub text_end: Pixels,
}

struct Lead {
    line: ShapedLine,
    left: Pixels,
}

pub struct CodeText {
    text: SharedString,
    highlights: Highlights,
    margin: Option<Margin>,
    found: Vec<(Range<usize>, Hsla)>,
}

#[derive(Default)]
struct Wrapped {
    room: Option<Pixels>,
    rows: Vec<Row>,
}

pub struct Laid {
    line: ShapedLine,
    line_height: Pixels,
    text_start: Pixels,
    beside: Pixels,
    leads: Vec<Lead>,
    wrapped: Rc<RefCell<Wrapped>>,
}

impl CodeText {
    pub fn new(text: SharedString, highlights: Highlights) -> Self {
        Self {
            text,
            highlights,
            margin: None,
            found: Vec::new(),
        }
    }

    pub fn with_found(mut self, found: Vec<(Range<usize>, Hsla)>) -> Self {
        self.found = found;
        self
    }

    fn lights(&self, line: &ShapedLine, row: Range<usize>) -> Vec<(Range<Pixels>, Hsla)> {
        let begins = line.x_for_index(row.start);
        let within = self.found.iter().filter_map(|(place, ink)| {
            let from = place.start.max(row.start);
            let to = place.end.min(row.end);
            let across = line.x_for_index(from) - begins..line.x_for_index(to) - begins;
            (from < to).then_some((across, *ink))
        });
        within.collect()
    }

    pub fn with_a_link(mut self, place: Range<usize>, line: UnderlineStyle) -> Self {
        if self.highlights.is_empty() && self.text.get(place.clone()).is_some() {
            let underlined = HighlightStyle {
                underline: Some(line),
                ..HighlightStyle::default()
            };
            self.highlights = Rc::from([(place, underlined)]);
        }
        self
    }

    pub fn with_margin(mut self, margin: Margin) -> Self {
        self.margin = Some(margin);
        self
    }

    fn leads(&self, style: &TextStyle, font_size: Pixels, window: &Window) -> Vec<Lead> {
        let Some(margin) = &self.margin else {
            return Vec::new();
        };
        let shape = |text: SharedString, color: Hsla| {
            let run = TextRun {
                color,
                ..style.to_run(text.len())
            };
            window
                .text_system()
                .shape_line(text, font_size, &[run], None)
        };
        let number = margin.number.map(|number| {
            let line = shape(number.to_string().into(), margin.number_color);
            let left = margin.number_end - line.width();
            Lead { line, left }
        });
        let sign = (!margin.sign.is_empty()).then(|| Lead {
            line: shape(margin.sign.into(), margin.sign_color),
            left: margin.number_end + space::S1,
        });
        number.into_iter().chain(sign).collect()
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
        let (text_start, text_end) = self.margin.as_ref().map_or((px(0.), px(0.)), |margin| {
            (margin.text_start, margin.text_end)
        });
        let beside = text_start + text_end;
        let laid = Laid {
            line: line.clone(),
            line_height,
            text_start,
            beside,
            leads: self.leads(&text_style, font_size, window),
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
                return size(line.width() + beside, line_height);
            };
            let mut wrapped = wrapped.borrow_mut();
            wrapped.fit(&line, room - beside);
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
        laid.wrapped
            .borrow_mut()
            .fit(&laid.line, bounds.size.width - laid.beside);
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
        let height = laid.line_height;
        for (index, row) in wrapped.rows.iter().enumerate() {
            let top = bounds.top() + height * index as f32;
            let left = bounds.left() + laid.text_start + row.indent;
            for (across, ink) in self.lights(&laid.line, row.text.clone()) {
                let origin = point(left + across.start, top);
                let extent = size(across.end - across.start, height);
                window.paint_quad(fill(Bounds::new(origin, extent), ink));
            }
        }
        let mut draw = |line: &ShapedLine, left: Pixels, top: Pixels| {
            if top > mask.bottom() || top + height < mask.top() {
                return;
            }
            let origin = point(bounds.left() + left, top);
            if let Err(problem) = line.paint(origin, height, TextAlign::Left, None, window, cx) {
                tracing::debug!(%problem, "a code line was not painted");
            }
        };
        for lead in &laid.leads {
            draw(&lead.line, lead.left, bounds.top());
        }
        if let [only] = wrapped.rows.as_slice() {
            draw(&laid.line, laid.text_start + only.indent, bounds.top());
            return;
        }
        let mut pieces = laid.line.cursor();
        for (index, row) in wrapped.rows.iter().enumerate() {
            let piece = pieces.take_until(row.text.end);
            let top = bounds.top() + height * index as f32;
            draw(&piece, laid.text_start + row.indent, top);
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{Density, TEXT_SIZES};
    use gpui_kit::prelude::*;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{Context, Render, TestAppContext, TestSupportExt, div};

    use crate::code::code_block;
    use crate::detail::{DetailLine, LineTone};
    use crate::tokens::scale::{set_density, set_scale};
    use crate::tokens::{size, space};

    use super::*;

    const LINES: usize = 7;

    struct Block;

    impl Render for Block {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let lines = [(); LINES].map(|()| DetailLine::new("npm test", LineTone::Plain));
            let block = div()
                .id("block")
                .flex_none()
                .child(code_block(&lines, None, cx));
            div().flex().items_start().child(block.test_support())
        }
    }

    #[gpui_kit::test]
    fn code_is_as_tall_as_its_lines_are_counted(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (block, cx) = cx.add_window_view(|_, _| Block);
        for density in Density::ALL {
            for percent in TEXT_SIZES {
                set_density(density);
                set_scale(f32::from(percent) / 100.);
                block.update(cx, |_, cx| cx.notify());
                let tall = cx.update(|window, cx| {
                    window.render_frame(cx);
                    window.find("block").bounds().size.height
                });
                let counted = space::S2 * 2. + size::CODE_LINE.lines(LINES as f32);
                assert_eq!(tall, counted, "{density:?} at {percent}");
            }
        }
        set_density(Density::Usual);
        set_scale(1.);
    }
}
