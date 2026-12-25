use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, FontWeight, Pixels, Window};

const WIDEST: &str = "0";

pub(super) fn at_its_widest(told: &str) -> String {
    told.replace(|letter: char| letter.is_ascii_digit(), WIDEST)
}

pub(crate) fn width_of(
    text: &str,
    size: Pixels,
    weight: FontWeight,
    window: &Window,
    cx: &App,
) -> f32 {
    let text = text.replace('\n', " ");
    let mut style = window.text_style();
    style.font_family = cx.theme().font_family.clone();
    style.font_weight = weight;
    let run = style.to_run(text.len());
    let system = window.text_system();
    let line = system.shape_line(text.into(), size, &[run], None);
    f32::from(line.width())
}

pub(super) fn as_many_as_fit(
    parts: &[String],
    room: f32,
    (size, window, cx): (Pixels, &Window, &App),
) -> String {
    let told = |count: usize| parts[..count].join(", ");
    let fits = |told: &String| {
        let told = at_its_widest(told);
        width_of(&told, size, FontWeight::NORMAL, window, cx) <= room
    };
    let counts = (1..=parts.len()).rev();
    counts.map(told).find(fits).unwrap_or_default()
}
