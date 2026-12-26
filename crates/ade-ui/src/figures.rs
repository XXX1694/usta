mod roll;

use std::panic::Location;

use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ContentMask, Div, Element, ElementId, Entity, GlobalElementId, Hsla,
    InspectorElementId, LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign, TextRun,
    Window, div, point, px, size,
};

use self::roll::{Roll, Wheel, wheels};
use crate::format::tokens;
use crate::motion::{now, opened};
use crate::tokens::{Type, space};

const MINUS: &str = "−";

pub struct Figures {
    id: ElementId,
    text: SharedString,
}

pub struct Seen {
    roll: Roll,
    width: Pixels,
    before: ShapedLine,
    after: ShapedLine,
}

pub fn figures(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Figures {
    Figures {
        id: id.into(),
        text: text.into(),
    }
}

pub fn count(id: impl Into<ElementId>, count: usize) -> Figures {
    figures(id, count.to_string())
}

fn signed(id: &ElementId, sign: &'static str, count: u32, said: String, ink: Hsla) -> Option<Div> {
    let id = ElementId::NamedChild(id.clone().into(), sign.into());
    (count > 0).then(|| {
        div()
            .text_color(ink)
            .child(figures(id, format!("{sign}{said}")))
    })
}

fn pair(added: Option<Div>, removed: Option<Div>, cx: &App) -> Div {
    h_flex()
        .gap(space::S1)
        .flex_none()
        .font_family(cx.theme().mono_font_family.clone())
        .type_code()
        .children(added)
        .children(removed)
}

pub fn stat(id: &ElementId, added: u32, removed: u32, cx: &App) -> Div {
    let theme = cx.theme();
    let part = |sign, count: u32, ink| signed(id, sign, count, count.to_string(), ink);
    let plus = part("+", added, theme.success);
    pair(plus, part(MINUS, removed, theme.danger), cx)
}

pub fn quiet_stat(id: &ElementId, added: u32, removed: u32, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let part = |sign, count: u32| signed(id, sign, count, tokens(u64::from(count)), quiet);
    pair(part("+", added), part(MINUS, removed), cx)
}

fn shaped(text: &str, window: &Window) -> ShapedLine {
    let style = window.text_style();
    let size = style.font_size.to_pixels(window.rem_size());
    let run: TextRun = style.to_run(text.len());
    let system = window.text_system();
    system.shape_line(SharedString::from(text.to_owned()), size, &[run], None)
}

impl Figures {
    fn rolled(&self, window: &mut Window, cx: &mut App) -> Roll {
        let text = self.text.clone();
        let state: Entity<Roll> =
            window.use_keyed_state(self.id.clone(), cx, |_, _| Roll::still(text));
        let (now, still) = (now(cx), cx.reduce_motion());
        state.update(cx, |roll, _| {
            roll.follow(&self.text, now, still);
            roll.clone()
        })
    }
}

impl Element for Figures {
    type RequestLayoutState = Seen;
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
    ) -> (LayoutId, Seen) {
        let roll = self.rolled(window, cx);
        let (before, after) = (shaped(&roll.before, window), shaped(&roll.shown, window));
        let passed = roll.passed(now(cx));
        let share = passed.map_or(1.0, opened);
        let width = before.width() + (after.width() - before.width()) * share;
        let style = Style {
            size: size(width.into(), window.line_height().into()),
            flex_shrink: 0.,
            ..Style::default()
        };
        let layout = window.request_layout(style, [], cx);
        (
            layout,
            Seen {
                roll,
                width,
                before,
                after,
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        seen: &mut Seen,
        window: &mut Window,
        cx: &mut App,
    ) {
        if seen.roll.passed(now(cx)).is_some() {
            window.request_animation_frame();
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        seen: &mut Seen,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = window.line_height();
        let Some(passed) = seen.roll.passed(now(cx)) else {
            put(&seen.after, bounds.origin, height, window, cx);
            return;
        };
        let (old, new) = (&seen.before, &seen.after);
        let place = |line: &ShapedLine, at: usize, leads: bool| match leads {
            true => bounds.left() + line.x_for_index(at),
            false => bounds.left() + seen.width - (line.width() - line.x_for_index(at)),
        };
        let grows = seen.roll.grows();
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for Wheel {
                before,
                after,
                leads,
                turned,
            } in wheels(&seen.roll.before, &seen.roll.shown, passed)
            {
                let way = if grows { height } else { -height };
                let parts = [
                    before.map(|at| (at, &seen.roll.before, old, -way * turned)),
                    after.map(|at| (at, &seen.roll.shown, new, way * (1.0 - turned))),
                ];
                for (at, text, line, lower) in parts.into_iter().flatten() {
                    let is_away = lower.abs() >= height - px(0.1);
                    let Some(letter) = text[at..].chars().next().filter(|_| !is_away) else {
                        continue;
                    };
                    let mut bytes = [0; 4];
                    let glyph = shaped(letter.encode_utf8(&mut bytes), window);
                    let spot = point(place(line, at, leads), bounds.top() + lower);
                    put(&glyph, spot, height, window, cx);
                }
            }
        });
    }
}

fn put(
    line: &ShapedLine,
    at: gpui_kit::Point<Pixels>,
    height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    if let Err(error) = line.paint(at, height, TextAlign::Left, None, window, cx) {
        tracing::warn!(%error, "a figure was not painted");
    }
}
