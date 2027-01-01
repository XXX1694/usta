mod ground;

use ade_words as say;
use gpui_kit::base::{Tab, Tabs};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, FontWeight, Hsla, Pixels, SharedString, Window, div, px};

use self::ground::Marked;
use crate::agent_look::Sign;
use crate::figures::count as rolled;
use crate::fill;
use crate::team::measure::width_of;
use crate::tokens::{Type, face, inner_ring, radius, size, space, toc::HOVERED};

pub struct Segment {
    label: SharedString,
    shorter: Option<SharedString>,
    count: Option<(usize, Hsla)>,
    missing: Option<&'static str>,
    signs: Vec<Sign>,
    about: SharedString,
}

impl Segment {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            shorter: None,
            count: None,
            missing: None,
            signs: Vec::new(),
            about: SharedString::default(),
        }
    }

    pub fn or_shorter(mut self, label: impl Into<SharedString>) -> Self {
        self.shorter = Some(label.into());
        self
    }

    pub fn counted(mut self, count: usize, color: Hsla) -> Self {
        self.count = (count > 0).then_some((count, color));
        self
    }

    pub fn about(mut self, whose: impl ToString) -> Self {
        self.about = whose.to_string().into();
        self
    }

    fn figure(&self, track: &'static str) -> ElementId {
        let own = ElementId::from((ElementId::from(track), self.label.clone()));
        ElementId::from((own, self.about.clone()))
    }

    pub fn worked_on_by(mut self, signs: Vec<Sign>) -> Self {
        self.signs = signs;
        self
    }

    pub fn missing(mut self, why: Option<&'static str>) -> Self {
        self.missing = why;
        self
    }

    fn width(&self, window: &Window, cx: &App) -> Pixels {
        let text = |text: &str, weight| width_of(text, face::META.px(), weight, window, cx);
        let signs = (size::DOT + space::S1) * self.signs.len() as f32;
        let count = self.count.map_or(Pixels::ZERO, |(count, _)| {
            px(text(&count.to_string(), FontWeight::NORMAL)) + space::S1
        });
        px(text(&self.label, FontWeight::MEDIUM)) + signs + count
    }

    fn spoken(&self) -> SharedString {
        match self.missing {
            Some(why) => format!("{}, {why}", self.label).into(),
            None if self.signs.is_empty() => self.label.clone(),
            None => format!("{}, {}", self.label, say::window::an_agent_works_here()).into(),
        }
    }
}

pub fn fits_at_its_shortest(segments: &[Segment], room: Pixels, window: &Window, cx: &App) -> bool {
    let words = segments.iter().map(|segment| {
        let word = segment.shorter.as_ref().unwrap_or(&segment.label);
        let signs = (size::DOT + space::S1) * segment.signs.len() as f32;
        px(width_of(
            word,
            face::META.px(),
            FontWeight::MEDIUM,
            window,
            cx,
        )) + signs
    });
    let air = air_between(segments.len(), space::S1);
    words.fold(air, |sum, word| sum + word) <= room
}

fn air_between(count: usize, pad: Pixels) -> Pixels {
    (pad * 2. + space::S1) * count.saturating_sub(1) as f32
}

fn usual_pad() -> Pixels {
    space::S2 + space::S0_5
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Spread {
    Content(Pixels),
    Lane,
}

pub fn segmented(
    id: &'static str,
    segments: impl IntoIterator<Item = Segment>,
    selected: usize,
    pick: impl Fn(&usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> Tabs {
    let spread = Spread::Content(usual_pad());
    track(id, segments, selected, spread, pick, cx).flex_none()
}

pub fn segmented_within(
    room: Pixels,
    id: &'static str,
    segments: impl IntoIterator<Item = Segment>,
    selected: usize,
    pick: impl Fn(&usize, &mut Window, &mut App) + Clone + 'static,
    (window, cx): (&Window, &App),
) -> Tabs {
    let mut segments: Vec<Segment> = segments.into_iter().collect();
    let fits = |segments: &[Segment], pad: Pixels| {
        let words = segments.iter().map(|segment| segment.width(window, cx));
        let air = air_between(segments.len(), pad);
        words.fold(air, |sum, word| sum + word) <= room
    };
    let pad = match fits(&segments, usual_pad()) {
        true => usual_pad(),
        false => space::S1,
    };
    if !fits(&segments, pad) {
        segments.iter_mut().for_each(|segment| segment.count = None);
    }
    if !fits(&segments, pad) {
        for segment in &mut segments {
            let shorter = segment.shorter.take();
            segment.label = shorter.unwrap_or_else(|| segment.label.clone());
        }
    }
    track(id, segments, selected, Spread::Content(pad), pick, cx).flex_none()
}

pub fn segmented_lane(
    id: &'static str,
    segments: impl IntoIterator<Item = Segment>,
    selected: usize,
    pick: impl Fn(&usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> Tabs {
    track(id, segments, selected, Spread::Lane, pick, cx).w_full()
}

fn track(
    id: &'static str,
    segments: impl IntoIterator<Item = Segment>,
    selected: usize,
    spread: Spread,
    pick: impl Fn(&usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> Tabs {
    let theme = cx.theme();
    let segments: Vec<Segment> = segments.into_iter().collect();
    let count = segments.len();
    let bright = theme.foreground;
    let quiet = theme.muted_foreground;
    let idle = fill::idle(cx);
    let hover = fill::hover(cx);
    let pressed = fill::pressed(cx);
    let focus = inner_ring(theme.ring);
    let pad = match spread {
        Spread::Content(pad) => pad,
        Spread::Lane => usual_pad(),
    };
    let marked = Marked::default();
    let ground = marked
        .clone()
        .ground(ElementId::from((ElementId::from(id), "ground")), selected);
    Tabs::new(id)
        .relative()
        .flex()
        .items_center()
        .h(size::ROW_SM)
        .mx(-pad)
        .gap(space::S1)
        .child(ground)
        .children(segments.into_iter().enumerate().map(|(at, segment)| {
            let pick = pick.clone();
            let focus = focus.clone();
            let missing = segment.missing.is_some();
            let chosen = at == selected;
            let figure = segment.figure(id);
            Tab::new(at)
                .selected(chosen)
                .disabled(missing)
                .set_position(at + 1, count)
                .accessibility_label(segment.spoken())
                .on_click(move |_, window, cx| pick(&at, window, cx))
                .when(spread == Spread::Lane, |tab| tab.flex_auto())
                .h_full()
                .relative()
                .px(pad)
                .rounded(radius::MD)
                .text_color(if missing { idle } else { quiet })
                .when(!missing, |tab| {
                    tab.hover(move |tab| {
                        let tab = tab.text_color(bright);
                        match chosen {
                            true => tab,
                            false => tab.bg(hover.opacity(HOVERED)),
                        }
                    })
                })
                .when(!missing && !chosen, |tab| {
                    tab.active(move |tab| tab.bg(pressed))
                })
                .focus_visible(move |tab| tab.shadow(focus.clone()))
                .styles(move |styles| styles.selected(move |tab| tab.text_color(bright)))
                .child(
                    h_flex()
                        .gap(space::S1)
                        .type_meta()
                        .whitespace_nowrap()
                        .font_medium()
                        .child(segment.label)
                        .children(segment.signs.into_iter().map(|sign| sign.mark(size::DOT)))
                        .children(segment.count.map(|(count, color)| {
                            div()
                                .tabular()
                                .font_normal()
                                .text_color(color)
                                .child(rolled(figure, count))
                        }))
                        .children(
                            segment
                                .missing
                                .map(|why| div().type_caption().font_normal().child(why)),
                        ),
                )
                .when(chosen, |tab| tab.child(marked.place()))
        }))
}
