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

pub(super) fn fits(
    told: &str,
    room: f32,
    (size, window, cx): (Pixels, &Window, &App),
) -> bool {
    width_of(&at_its_widest(told), size, FontWeight::NORMAL, window, cx) <= room
}

pub(super) fn as_many_as_fit<R: Ord + Copy>(
    parts: &[(R, String)],
    room: f32,
    measured: (Pixels, &Window, &App),
) -> String {
    let mut by_rank: Vec<usize> = (0..parts.len()).collect();
    by_rank.sort_by_key(|at| parts[*at].0);
    let told = |count: usize| {
        let mut kept = by_rank[..count].to_vec();
        kept.sort_unstable();
        let kept = kept.into_iter().map(|at| parts[at].1.as_str());
        kept.collect::<Vec<_>>().join(", ")
    };
    let counts = (1..=parts.len()).rev();
    counts
        .map(told)
        .find(|told| fits(told, room, measured))
        .unwrap_or_default()
}
