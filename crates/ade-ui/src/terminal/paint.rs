use ade_terminal::{Cursor, CursorShape, Rgb, RowRange, Snapshot, Span, Style};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, BorderStyle, Bounds, Font, FontFeatures, Hsla, PaintQuad, Pixels, Point, ShapedLine,
    SharedString, Size, StrikethroughStyle, TextAlign, TextRun, UnderlineStyle, Window, fill, font,
    outline, point, px, size,
};

use super::palette::hsla;
use crate::prefs;
use crate::theme::{MONO_FONT, TERMINAL_FONT, layout};

#[derive(Clone)]
pub(super) struct Metrics {
    pub font: Font,
    pub font_size: Pixels,
    pub cell: Size<Pixels>,
}

impl Metrics {
    pub(super) fn measure(window: &Window, cx: &App) -> Self {
        let theme = cx.theme();
        let family = if theme.mono_font_family == MONO_FONT {
            TERMINAL_FONT.into()
        } else {
            theme.mono_font_family.clone()
        };
        let mut face = font(family);
        face.features = FontFeatures::disable_ligatures();
        let font_size = px(prefs::read(cx).terminal_font_size);
        let text = window.text_system();
        let advance = text
            .advance(text.resolve_font(&face), font_size, 'm')
            .map_or(font_size * layout::TERMINAL_CELL_ASPECT, |advance| {
                advance.width
            });
        let width = px(f32::from(advance).round().max(1.));
        let height = px((f32::from(font_size) * layout::TERMINAL_LINE_HEIGHT).round());
        Self {
            font: face,
            font_size,
            cell: size(width, height),
        }
    }
}

pub(super) struct Scene<'a> {
    pub snapshot: &'a Snapshot,
    pub origin: Point<Pixels>,
    pub metrics: &'a Metrics,
    pub focused: bool,
    pub marked: &'a str,
    pub selection: Hsla,
    pub underlined: &'a [RowRange],
}

#[derive(Default)]
struct Layer {
    quads: Vec<PaintQuad>,
    lines: Vec<(Point<Pixels>, ShapedLine)>,
}

pub(super) struct Frame {
    line_height: Pixels,
    layers: [Layer; 2],
}

impl Frame {
    pub(super) fn build(scene: &Scene<'_>, window: &Window) -> Self {
        let mut base = Layer::default();
        for (row, spans) in scene.snapshot.lines.iter().enumerate() {
            for span in spans {
                if let Some(background) = span.background {
                    base.quads.push(fill(
                        scene.cells(row, span.column, span.cells),
                        hsla(background),
                    ));
                }
                if is_visible(span) {
                    base.lines.push((
                        scene.at(row, span.column),
                        scene.shape(
                            &span.text,
                            span.foreground,
                            span.style,
                            span.monospace,
                            window,
                        ),
                    ));
                }
            }
        }
        for range in &scene.snapshot.selection {
            let cells = range.end.saturating_sub(range.start);
            base.quads.push(fill(
                scene.cells(range.row, range.start, cells),
                scene.selection,
            ));
        }
        for range in scene.underlined {
            base.quads.push(scene.underline(*range));
        }
        let top = scene
            .snapshot
            .cursor
            .map(|cursor| scene.cursor(cursor, window))
            .unwrap_or_default();
        Self {
            line_height: scene.metrics.cell.height,
            layers: [base, top],
        }
    }

    pub(super) fn paint(self, window: &mut Window, cx: &mut App) {
        for layer in self.layers {
            for quad in layer.quads {
                window.paint_quad(quad);
            }
            for (origin, line) in layer.lines {
                if let Err(error) =
                    line.paint(origin, self.line_height, TextAlign::Left, None, window, cx)
                {
                    tracing::debug!(%error, "a terminal line was not painted");
                }
            }
        }
    }
}

impl Scene<'_> {
    fn at(&self, row: usize, column: usize) -> Point<Pixels> {
        let cell = self.metrics.cell;
        point(
            self.origin.x + cell.width * column as f32,
            self.origin.y + cell.height * row as f32,
        )
    }

    fn cells(&self, row: usize, column: usize, count: usize) -> Bounds<Pixels> {
        let cell = self.metrics.cell;
        Bounds::new(
            self.at(row, column),
            size(cell.width * count as f32, cell.height),
        )
    }

    fn underline(&self, range: RowRange) -> PaintQuad {
        let cells = range.end.saturating_sub(range.start);
        let mut line = self.cells(range.row, range.start, cells);
        line.origin.y += line.size.height - layout::HAIRLINE;
        line.size.height = layout::HAIRLINE;
        fill(line, hsla(self.snapshot.foreground))
    }

    fn shape(
        &self,
        text: &str,
        color: Rgb,
        style: Style,
        monospace: bool,
        window: &Window,
    ) -> ShapedLine {
        let color = hsla(color);
        let mut face = self.metrics.font.clone();
        if style.bold {
            face = face.bold();
        }
        if style.italic {
            face = face.italic();
        }
        let run = TextRun {
            len: text.len(),
            font: face,
            color,
            background_color: None,
            underline: style.underline.then_some(UnderlineStyle {
                thickness: layout::HAIRLINE,
                color: Some(color),
                wavy: false,
            }),
            strikethrough: style.strikeout.then_some(StrikethroughStyle {
                thickness: layout::HAIRLINE,
                color: Some(color),
            }),
        };
        window.text_system().shape_line(
            SharedString::from(text.to_owned()),
            self.metrics.font_size,
            &[run],
            monospace.then_some(self.metrics.cell.width),
        )
    }

    fn cursor(&self, cursor: Cursor, window: &Window) -> Layer {
        let snapshot = self.snapshot;
        let color = hsla(snapshot.cursor_color);
        let width = if cursor.wide { 2 } else { 1 };
        let block = self.cells(cursor.row, cursor.column, width);
        let stroke = layout::TERMINAL_CURSOR_STROKE;
        let mut layer = Layer::default();
        if !self.marked.is_empty() {
            let composing = Style {
                underline: true,
                ..Style::default()
            };
            let cells = self.marked.chars().count().max(1);
            layer.quads.push(fill(
                self.cells(cursor.row, cursor.column, cells),
                hsla(snapshot.background),
            ));
            layer.lines.push((
                block.origin,
                self.shape(self.marked, snapshot.foreground, composing, false, window),
            ));
            return layer;
        }
        if !self.focused {
            layer.quads.push(outline(block, color, BorderStyle::Solid));
            return layer;
        }
        match cursor.shape {
            CursorShape::Block => {
                layer.quads.push(fill(block, color));
                if let Some(span) = snapshot.span_at(cursor.row, cursor.column) {
                    let under = glyph_at(span, cursor.column);
                    if !under.trim().is_empty() {
                        layer.lines.push((
                            block.origin,
                            self.shape(&under, snapshot.background, span.style, false, window),
                        ));
                    }
                }
            }
            CursorShape::Underline => {
                let origin = point(block.origin.x, block.origin.y + block.size.height - stroke);
                layer.quads.push(fill(
                    Bounds::new(origin, size(block.size.width, stroke)),
                    color,
                ));
            }
            CursorShape::Beam => {
                layer.quads.push(fill(
                    Bounds::new(block.origin, size(stroke, block.size.height)),
                    color,
                ));
            }
            CursorShape::Hollow => layer.quads.push(outline(block, color, BorderStyle::Solid)),
        }
        layer
    }
}

fn is_visible(span: &Span) -> bool {
    span.style.underline || span.style.strikeout || !span.text.trim().is_empty()
}

fn glyph_at(span: &Span, column: usize) -> String {
    if !span.monospace {
        return span.text.clone();
    }
    span.text
        .chars()
        .nth(column.saturating_sub(span.column))
        .map(String::from)
        .unwrap_or_default()
}
