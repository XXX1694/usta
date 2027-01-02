mod ground;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::{Tab, Tabs};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, App, Context, Div, ElementId, FontWeight, Hsla, Pixels, SharedString, TestSupportExt,
    Window, div, px,
};

use self::ground::Marked;
use crate::agent_look::Sign;
use crate::choice::menu_of;
use crate::figures::count as rolled;
use crate::fill;
use crate::ids;
use crate::team::measure::width_of;
use crate::tokens::{Type, face, inner_ring, radius, size, space, toc::HOVERED};

pub struct Segment {
    label: SharedString,
    shorter: Option<SharedString>,
    count: Option<(usize, Hsla)>,
    missing: Option<&'static str>,
    signs: Vec<Sign>,
    about: SharedString,
    is_put_away: bool,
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
            is_put_away: false,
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
) -> Div {
    let mut segments: Vec<Segment> = segments.into_iter().collect();
    let words = |segments: &[Segment]| {
        let words = segments.iter().map(|segment| segment.width(window, cx));
        words.fold(Pixels::ZERO, |sum, word| sum + word.ceil())
    };
    let mut pad = space::S1;
    let fits = |segments: &[Segment], pad: Pixels| {
        let air = air_between(segments.len(), pad) + pad + space::S1;
        words(segments) + air <= room
    };
    if !fits(&segments, pad) {
        segments.iter_mut().for_each(|segment| segment.count = None);
    }
    let names: Vec<SharedString> = segments.iter().map(|it| it.label.clone()).collect();
    if !fits(&segments, pad) {
        for segment in &mut segments {
            let shorter = segment.shorter.take();
            segment.label = shorter.unwrap_or_else(|| segment.label.clone());
        }
    }
    let mut away = Vec::new();
    if !fits(&segments, pad) {
        let widths: Vec<Pixels> = segments.iter().map(|it| it.width(window, cx)).collect();
        let beside = pad + space::S1 + size::ROW_SM.px();
        let shown = shown_of(&widths, selected, room - beside, pad);
        for (at, (segment, shown)) in segments.iter_mut().zip(shown).enumerate() {
            segment.is_put_away = !shown;
            if !shown {
                away.push((at, names[at].clone()));
            }
        }
    }
    if away.is_empty() {
        pad = widest_pad(words(&segments), segments.len(), room);
    }
    let more = (!away.is_empty()).then(|| put_away(away, pick.clone(), pad, cx));
    let row = track(id, segments, selected, Spread::Content(pad), pick, cx).flex_none();
    h_flex().flex_none().child(row).children(more)
}

fn widest_pad(words: Pixels, count: usize, room: Pixels) -> Pixels {
    let gaps = space::S1 * count as f32;
    let sides = (count * 2).saturating_sub(1).max(1) as f32;
    let spare = (room - words - gaps) / sides;
    spare.floor().max(space::S1).min(usual_pad())
}

fn shown_of(widths: &[Pixels], selected: usize, room: Pixels, pad: Pixels) -> Vec<bool> {
    let mut shown = vec![false; widths.len()];
    let mut taken = Pixels::ZERO;
    if let Some((kept, width)) = shown.get_mut(selected).zip(widths.get(selected)) {
        *kept = true;
        taken = *width;
    }
    for (at, width) in widths.iter().enumerate() {
        if at == selected {
            continue;
        }
        let wider = taken + pad * 2. + space::S1 + *width;
        if wider > room {
            break;
        }
        shown[at] = true;
        taken = wider;
    }
    shown
}

fn put_away(
    away: Vec<(usize, SharedString)>,
    pick: impl Fn(&usize, &mut Window, &mut App) + Clone + 'static,
    pad: Pixels,
    cx: &App,
) -> Div {
    let button = Button::new(ids::PANEL_TABS_MORE)
        .ghost()
        .flex_none()
        .w(size::ROW_SM)
        .h(size::ROW_SM)
        .icon(IconName::Ellipsis)
        .text_color(cx.theme().muted_foreground)
        .tooltip(say::next::more())
        .accessibility_label(say::next::more());
    let build = move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
        away.iter().fold(menu, |menu, (at, name)| {
            let (at, pick) = (*at, pick.clone());
            let item = PopupMenuItem::new(name.clone());
            menu.item(item.on_click(move |_, window, cx| pick(&at, window, cx)))
        })
    };
    let opens = menu_of(ids::PANEL_TABS_MORE, button, Anchor::TopRight, build);
    div().flex_none().ml(pad + space::S1).child(opens)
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
        .children(
            segments
                .into_iter()
                .enumerate()
                .filter(|(_, it)| !it.is_put_away)
                .map(|(at, segment)| {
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
                                .child(div().id((id, at)).child(segment.label).test_support())
                                .children(
                                    segment.signs.into_iter().map(|sign| sign.mark(size::DOT)),
                                )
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
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(selected: usize, room: f32) -> Vec<bool> {
        let widths = [px(40.), px(60.), px(50.), px(30.)];
        shown_of(&widths, selected, px(room), px(4.))
    }

    #[test]
    fn the_air_of_the_tabs_leaves_their_own_gap_before_the_button() {
        let pad = |room| widest_pad(px(282.), 6, px(room));
        assert_eq!(pad(460.), usual_pad());
        assert_eq!(pad(402.), px(8.));
        assert_eq!(pad(300.), space::S1);
    }

    #[test]
    fn what_does_not_fit_is_put_away_and_the_chosen_tab_never_is() {
        assert_eq!(shown(0, 220.), [true, true, true, true]);
        assert_eq!(shown(0, 180.), [true, true, true, false]);
        assert_eq!(shown(3, 180.), [true, true, false, true]);
        assert_eq!(shown(2, 60.), [false, false, true, false]);
    }
}
