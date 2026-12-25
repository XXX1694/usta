use ade_core::{Forecast, PlanWindow};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Role, SharedString, TestSupportExt, div, relative};

use super::words;
use crate::theme::layout;
use crate::tokens::{Type, home, space};
use crate::{fill, ids};

const WHOLE: f32 = 100.;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    used: f32,
    comes: f32,
    kept: f32,
}

fn bar_of(forecast: &Forecast) -> Option<Bar> {
    if forecast.pays_by_key {
        return None;
    }
    let comes_to = |used: Option<u8>, high: Option<f64>| {
        f64::from(used.unwrap_or_default()) + high.unwrap_or_default()
    };
    let known = forecast.windows.iter();
    let known = known.filter(|it| it.used.is_some() && !matches!(it.window, PlanWindow::Model(_)));
    let nearest = known.reduce(|one, other| {
        let of = |it: &ade_core::forecast::OfAWindow| {
            comes_to(it.used, it.percent.map(|percent| percent.high))
        };
        match of(other) > of(one) {
            true => other,
            false => one,
        }
    })?;
    let used = f32::from(nearest.used?).min(WHOLE);
    let high = nearest.percent.map_or(0., |percent| percent.high as f32);
    Some(Bar {
        used,
        comes: high.min(WHOLE - used).max(0.),
        kept: WHOLE - f32::from(forecast.reserve).min(WHOLE),
    })
}

fn part_of(percent: f32) -> f32 {
    percent / WHOLE
}

fn drawn(bar: Bar, cx: &App) -> Div {
    let theme = cx.theme();
    let share = |percent: f32| relative(part_of(percent));
    div()
        .relative()
        .flex_none()
        .w(home::USED)
        .h(home::USED_LINE)
        .rounded_full()
        .overflow_x_hidden()
        .bg(theme.border)
        .child(
            h_flex()
                .size_full()
                .child(div().h_full().w(share(bar.used)).bg(theme.muted_foreground))
                .child(div().h_full().w(share(bar.comes)).bg(fill::off(cx))),
        )
        .child(
            div()
                .absolute()
                .left(share(bar.kept))
                .top_0()
                .w(layout::HAIRLINE)
                .h_full()
                .bg(theme.foreground),
        )
}

pub(crate) fn told(forecast: &Forecast, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let told = words::forecast(forecast);
    let text = SharedString::from(told.text);
    let ink = match told.is_near {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    v_flex()
        .id(ids::VARIANTS_FORECAST)
        .role(Role::Status)
        .aria_label(text.clone())
        .w_full()
        .gap(space::S2)
        .children(bar_of(forecast).map(|bar| drawn(bar, cx)))
        .child(
            div()
                .type_meta()
                .tabular()
                .text_color(ink)
                .child(text.clone())
                .test_text(text),
        )
        .test_support()
}

#[cfg(test)]
mod tests {
    use ade_core::forecast::{OfAWindow, Span};

    use super::*;

    fn forecast(used: u8, high: f64) -> Forecast {
        Forecast {
            dollars: None,
            windows: vec![OfAWindow {
                window: PlanWindow::FiveHour,
                percent: Some(Span { low: 1., high }),
                used: Some(used),
            }],
            not_known: Vec::new(),
            is_from_everywhere: false,
            pays_by_key: false,
            reserve: 20,
        }
    }

    #[test]
    fn the_bar_never_goes_past_its_end() {
        let usual = Bar {
            used: 34.,
            comes: 8.,
            kept: 80.,
        };
        assert_eq!(bar_of(&forecast(34, 8.)), Some(usual));
        let full = bar_of(&forecast(90, 52.)).unwrap();
        assert_eq!(full.used + full.comes, WHOLE);
        let mut by_key = forecast(0, 0.);
        by_key.pays_by_key = true;
        assert_eq!(bar_of(&by_key), None);
    }
}
