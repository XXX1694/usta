use std::borrow::Cow;
use std::io::Cursor;
use std::path::PathBuf;

use ade_draw::write::{Palette, on_ground, svg};
use ade_draw::{Body, Figure, Ink, Kind};
use ade_words as say;
use anyhow::{Context as _, Result};
use gpui_kit::{
    App, AppContext as _, AssetSource as _, ClipboardItem, Image, ImageFormat, SvgRenderer,
    SvgSize, Window,
};
use image::{DynamicImage, RgbaImage};

use super::ink::{self, hex};
use super::laid::{Laying, Sheet, lay};
use super::paint::sign;
use crate::assets::FineIcons;
use crate::look::{self, ActiveLook as _, Placed};
use crate::toasts::{self, Toast};

const ROOM: f32 = 600.0;
const SHARP: f32 = 2.0;
pub(crate) const FONT: &str =
    "-apple-system, '.SF NS', 'SF Pro Text', 'Helvetica Neue', Arial, sans-serif";
const MONO: &str = "ui-monospace, '.SF NS Mono', 'SF Mono', Menlo, monospace";

fn body_of(kind: Kind) -> Option<String> {
    let bytes = FineIcons.load(&sign(kind).path()).ok()??;
    let text = String::from_utf8(Cow::into_owned(bytes)).ok()?;
    let start = text.find('>')? + 1;
    let end = text.rfind("</svg>")?;
    Some(text.get(start..end)?.trim().to_owned())
}

fn written(sheet: &Sheet, figure: &Figure, cx: &App) -> String {
    if let Body::Picture(picture) = &sheet.drawing.body {
        let Placed { picture, ground } = look::place(cx.look(), picture.clone());
        let ground = ground.map_or_else(|| hex(Ink::Ground, cx), ink::written);
        return on_ground(&picture, &ground);
    }
    let palette = Palette {
        ink: &|own| hex(own, cx),
        sign: &body_of,
        font: FONT,
        mono: MONO,
    };
    svg(figure, &sheet.drawing.title, &palette)
}

pub(crate) fn png(text: &str, renderer: &SvgRenderer) -> Result<Vec<u8>> {
    let read = renderer.parse_svg(text.as_bytes())?;
    let image = renderer.render_parsed(&read, SvgSize::ScaleFactor(SHARP / 2.0))?;
    let size = image.size(0);
    let mut pixels = image.as_bytes(0).context("the picture is empty")?.to_vec();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let (width, height) = (size.width.0.try_into()?, size.height.0.try_into()?);
    let picture = RgbaImage::from_raw(width, height, pixels).context("the picture is torn")?;
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(picture).write_to(&mut bytes, image::ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

fn when_laid(
    sheet: &Sheet,
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(String, &mut Window, &mut App) + 'static,
) {
    match lay(sheet, ROOM, cx) {
        Laying::Done(figure) => {
            let text = written(sheet, &figure, cx);
            then(text, window, cx);
        }
        Laying::Soon(soon) => {
            let sheet = sheet.clone();
            window
                .spawn(cx, async move |cx| {
                    let figure = soon.await;
                    let _ = cx.update(|window, cx| {
                        let text = written(&sheet, &figure, cx);
                        then(text, window, cx);
                    });
                })
                .detach();
        }
    }
}

fn say(title: &'static str, error: &anyhow::Error, window: &mut Window, cx: &mut App) {
    let toast = Toast::error(error.to_string()).title(title).key("drawing");
    toasts::push(toast, window, cx);
}

pub(super) fn copy(sheet: &Sheet, window: &mut Window, cx: &mut App) {
    when_laid(sheet, window, cx, |text, window, cx| {
        let renderer = cx.svg_renderer();
        let drawn = cx.background_spawn(async move { png(&text, &renderer) });
        window
            .spawn(cx, async move |cx| {
                let drawn = drawn.await;
                let _ = cx.update(|window, cx| match drawn {
                    Ok(bytes) => {
                        let image = Image::from_bytes(ImageFormat::Png, bytes);
                        cx.write_to_clipboard(ClipboardItem::new_image(&image));
                    }
                    Err(error) => say(say::window::drawing_was_not_copied(), &error, window, cx),
                });
            })
            .detach();
    });
}

fn file_name(title: &str) -> String {
    let plain: String = title
        .chars()
        .map(|letter| {
            if letter.is_alphanumeric() {
                letter
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = plain.split_whitespace().take(8).collect();
    if words.is_empty() {
        "drawing.svg".to_owned()
    } else {
        format!("{}.svg", words.join(" "))
    }
}

pub(super) fn save(sheet: &Sheet, window: &mut Window, cx: &mut App) {
    let name = file_name(&sheet.drawing.title);
    when_laid(sheet, window, cx, move |text, window, cx| {
        let folder = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
        let chosen = cx.prompt_for_new_path(&folder.join("Downloads"), Some(&name));
        window
            .spawn(cx, async move |cx| {
                let Ok(Ok(Some(path))) = chosen.await else {
                    return;
                };
                let written = cx
                    .background_executor()
                    .spawn(async move { std::fs::write(&path, text) })
                    .await;
                if let Err(error) = written {
                    let _ = cx.update(|window, cx| {
                        say(
                            say::window::drawing_was_not_saved(),
                            &error.into(),
                            window,
                            cx,
                        )
                    });
                }
            })
            .detach();
    });
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;

    fn stored(text: &str) -> Sheet {
        Sheet::read(&serde_json::from_str(text).unwrap()).unwrap()
    }

    #[gpui_kit::test]
    fn a_copied_drawing_stands_on_the_page_and_has_its_words(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::apply(cx, false);
        });
        let diagram = include_str!("../../../ade-core/assets/drawings/states.json");
        let picture = include_str!("../../../ade-core/assets/drawings/cent.json");
        for (name, text) in [("a diagram", diagram), ("an illustration", picture)] {
            let sheet = stored(text);
            let bytes = cx.update(|cx| {
                let ruler = crate::drawing::ruler::Measured::with(
                    cx.text_system().clone(),
                    crate::drawing::ruler::Faces::of(cx),
                );
                let figure = sheet.drawing.figure(ROOM, &ruler);
                png(&written(&sheet, &figure, cx), &cx.svg_renderer()).unwrap()
            });
            let shown = image::load_from_memory(&bytes).unwrap().to_rgba8();
            let corner = shown.get_pixel(2, 2).0;
            assert_eq!(corner, [5, 5, 5, 255], "{name}");
            let bright = shown.pixels().filter(|dot| dot.0[0] > 200).count();
            assert!(bright > 400, "{name}: {bright} bright dots");
        }
    }

    #[test]
    fn a_file_is_named_after_what_it_shows() {
        assert_eq!(file_name("Usta: крейты / данные"), "Usta крейты данные.svg");
        assert_eq!(file_name("../.."), "drawing.svg");
    }

    #[test]
    fn every_sign_can_be_written_into_a_file() {
        for kind in Kind::ALL {
            let body = body_of(kind).unwrap();
            assert!(body.starts_with('<') && !body.contains("<svg"), "{body}");
        }
    }
}
