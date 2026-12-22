use std::sync::Arc;

use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Div, Hsla, Pixels, RenderImage, SharedString, Window,
    canvas, div, fill, outline, point, size,
};

use super::touch::content;
use crate::tokens::{Type, ease_out, phone, space};

struct Key {
    left: bool,
    from: f32,
    tall: f32,
}

const KEYS: [Key; 4] = [
    Key {
        left: true,
        from: 0.175,
        tall: 0.035,
    },
    Key {
        left: true,
        from: 0.24,
        tall: 0.065,
    },
    Key {
        left: true,
        from: 0.325,
        tall: 0.065,
    },
    Key {
        left: false,
        from: 0.27,
        tall: 0.105,
    },
];

fn grown(bounds: Bounds<Pixels>, by: Pixels) -> Bounds<Pixels> {
    Bounds::new(
        point(bounds.origin.x - by, bounds.origin.y - by),
        size(bounds.size.width + by * 2., bounds.size.height + by * 2.),
    )
}

fn draw_line(screen: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    let bezel = screen.size.width * phone::BEZEL;
    let body = grown(screen, bezel);
    let corner = screen.size.width * phone::CORNER + bezel;
    window.paint_quad(
        outline(body, ink, BorderStyle::Solid)
            .corner_radii(corner)
            .border_widths(phone::LINE),
    );
    for key in &KEYS {
        let x = if key.left {
            body.origin.x - phone::KEY_GAP - phone::LINE
        } else {
            body.origin.x + body.size.width + phone::KEY_GAP
        };
        let at = point(x, body.origin.y + body.size.height * key.from);
        let bar = Bounds::new(at, size(phone::LINE, body.size.height * key.tall));
        window.paint_quad(fill(bar, ink).corner_radii(phone::LINE / 2.));
    }
}

fn draw_eye(screen: Bounds<Pixels>, island: bool, ink: Hsla, window: &mut Window) {
    let wide = screen.size.width;
    let (width, height, top) = if island { phone::ISLAND } else { phone::HOLE };
    let (width, height) = (wide * width, wide * height);
    let at = point(
        screen.origin.x + (wide - width) / 2.,
        screen.origin.y + wide * top,
    );
    let eye = Bounds::new(at, size(width, height));
    window.paint_quad(fill(eye, ink).corner_radii(height / 2.));
}

fn draw_screen(
    screen: Bounds<Pixels>,
    corner: Pixels,
    picture: Arc<RenderImage>,
    window: &mut Window,
) {
    let painted = window.paint_image(screen, screen, Corners::all(corner), picture, 0, false);
    if let Err(error) = painted {
        tracing::debug!(%error, "the screen of the device was not painted");
    }
}

fn layer() -> Div {
    div().absolute().top_0().left_0().size_full()
}

pub(super) fn drawn(picture: Arc<RenderImage>, platform: &str, arrived: f32, cx: &App) -> Div {
    let extent = picture.size(0);
    let image = (extent.width.0 as f32, extent.height.0 as f32);
    let line = cx.theme().muted_foreground.opacity(phone::INK);
    let glass = cx.theme().overlay.opacity(1.0);
    let handheld = platform != "web" && image.1 > image.0 * phone::TALL;
    let island = platform == "ios";
    let first = (arrived / phone::LINE_FIRST).min(1.0);
    let then = ((arrived - phone::LINE_FIRST) / (1.0 - phone::LINE_FIRST)).max(0.0);
    let body = handheld.then(|| {
        let painted = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| draw_line(content(bounds, image), line, window),
        );
        layer().opacity(first).child(painted.size_full())
    });
    let screen = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let screen = content(bounds, image);
            if !handheld {
                return draw_screen(screen, Pixels::ZERO, picture, window);
            }
            draw_screen(screen, screen.size.width * phone::CORNER, picture, window);
            draw_eye(screen, island, glass, window);
        },
    );
    layer()
        .children(body)
        .child(layer().opacity(ease_out(then)).child(screen.size_full()))
}

pub(super) fn caption(name: &str, system: &str, cx: &App) -> Div {
    h_flex()
        .flex_none()
        .w_full()
        .justify_center()
        .gap(space::S2)
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(crate::fill::soft(cx))
                .child(SharedString::from(name.to_owned())),
        )
        .child(
            div()
                .flex_none()
                .child(SharedString::from(system.to_owned())),
        )
}
