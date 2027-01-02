use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, Pixels, Role, SharedString, TestSupportExt, Window, div,
};

use super::Bar;
use super::cell::{Cell, Run, Sign, What, is_a_figure};
use super::fit::{Side, Wide};
use super::rooms::Drawn;
use crate::cockpit::CenterView;
use crate::figures::figures;
use crate::focus::Keyboard as _;
use crate::look::ActiveLook as _;
use crate::motion::{hover_fill, risen};
use crate::names::Script;
use crate::tokens::bar::{AFTER_A_SIGN, BETWEEN_RUNS, BETWEEN_WORDS, PAD};
use crate::tokens::{face, mix, size, width};
use crate::widgets::{dot, inline_icon, plain};
use crate::{fill, ids, release};
use ade_words as say;

const OF_THE_MACHINE: &str = "machine";

fn sign_takes(sign: Sign) -> Pixels {
    match sign {
        Sign::Waits => size::DOT,
        _ => size::ICON_SM.px(),
    }
}

fn run_takes(run: &Run, window: &Window, cx: &App) -> Pixels {
    let script = Script::words(face::META.px()).tabular();
    let parts = run.parts();
    let between = parts.len().saturating_sub(1) as f32;
    let words = parts
        .iter()
        .map(|part| script.reaches(part, window, cx).ceil())
        .fold(BETWEEN_WORDS * between, |all, part| all + part);
    let sign = run.sign.map_or(Pixels::ZERO, sign_takes);
    match run.sign.is_some() && !parts.is_empty() {
        true => sign + AFTER_A_SIGN + words,
        false => sign + words,
    }
}

pub(super) fn wide(cell: &Cell, window: &Window, cx: &App) -> Wide {
    let between = cell.runs.len().saturating_sub(1) as f32;
    let edges = PAD * 2. + BETWEEN_RUNS * between;
    let least = |run: &Run| match run.gives_way {
        true => {
            let sign = run.sign.map_or(Pixels::ZERO, sign_takes);
            sign + AFTER_A_SIGN + width::TAG
        }
        false => run_takes(run, window, cx),
    };
    let runs = cell.runs.iter();
    Wide {
        whole: runs
            .clone()
            .fold(edges, |all, run| all + run_takes(run, window, cx)),
        least: runs.fold(edges, |all, run| all + least(run)),
    }
}

fn drawn_sign(sign: Sign, cx: &App) -> AnyElement {
    match sign {
        Sign::Gear => inline_icon(IconName::Settings).into_any_element(),
        Sign::Branch => inline_icon(IconName::GitBranch).into_any_element(),
        Sign::Waits => dot(fill::waiting(cx)).into_any_element(),
        Sign::Failed => inline_icon(IconName::X)
            .text_color(cx.theme().danger)
            .into_any_element(),
        Sign::Fault(icon) => inline_icon(icon).into_any_element(),
        Sign::Offline => inline_icon(IconName::WifiOff).into_any_element(),
        Sign::Feather => {
            let is_here = release::has_its_sign(cx);
            let feather = is_here.then(|| release::sign(size::ICON_SM.px(), cx));
            div()
                .relative()
                .size(size::ICON_SM)
                .children(release::place_of_the_sign(cx))
                .children(feather.flatten())
                .into_any_element()
        }
    }
}

fn words(run: &Run, place: &str, cell: What, ink: Option<Hsla>) -> Div {
    let line = h_flex().when_some(ink, |line, ink| line.text_color(ink));
    if run.gives_way {
        let whole = SharedString::from(run.text.clone());
        let name = div().min_w_0().truncate().child(plain(whole));
        return line.min_w_0().child(name);
    }
    let parts = run.parts().into_iter().enumerate();
    let parts = parts.map(|(at, part)| match is_a_figure(part) {
        true => {
            let id = ids::bar_figure(cell.id(), &format!("{place}-{at}"));
            let shown = SharedString::from(part.to_owned());
            figures(id, shown.clone())
                .test_text(shown)
                .into_any_element()
        }
        false => plain(SharedString::from(part.to_owned())).into_any_element(),
    });
    line.flex_none().gap(BETWEEN_WORDS).children(parts)
}

impl Bar {
    fn run(&self, drawn: &Drawn, at: usize, cx: &App) -> Div {
        let run = &drawn.cell.runs[at];
        let theme = cx.theme();
        let ink = match (run.is_bright, drawn.lit > 0.0) {
            (true, _) => Some(theme.foreground),
            (false, true) => Some(mix(theme.muted_foreground, theme.foreground, drawn.lit)),
            (false, false) => None,
        };
        let scope = match drawn.side {
            Side::Left => self.facts.chat.as_ref().map(|chat| chat.id.to_string()),
            Side::Right => None,
        };
        let scope = scope.unwrap_or_else(|| OF_THE_MACHINE.to_owned());
        let has_a_feather = |run: &Run| run.sign == Some(Sign::Feather);
        let after_the_feather = match drawn.cell.runs.iter().any(has_a_feather) {
            true => release::words(cx),
            false => 1.0,
        };
        let told = (!run.text.is_empty()).then(|| {
            words(run, &format!("{scope}-{at}"), drawn.cell.what, ink).opacity(after_the_feather)
        });
        h_flex()
            .map(|line| match run.gives_way {
                true => line.min_w_0().flex_shrink(1.),
                false => line.flex_none(),
            })
            .gap(AFTER_A_SIGN)
            .children(run.sign.map(|sign| {
                div()
                    .flex_none()
                    .child(drawn_sign(sign, cx))
                    .when_some(ink, |sign, ink| sign.text_color(ink))
            }))
            .children(told)
    }

    pub(super) fn cell(
        &self,
        drawn: &Drawn,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let what = drawn.cell.what;
        let id = what.id();
        let (ground, track) = hover_fill(&id.into(), cx.look().glass.plate, window, cx);
        let bright = cx.theme().foreground;
        let runs = (0..drawn.cell.runs.len()).map(|at| self.run(drawn, at, cx));
        let runs: Vec<Div> = runs.collect();
        let line = h_flex()
            .h_full()
            .w(match what {
                What::Branch => drawn.width,
                _ => drawn.whole,
            })
            .flex_none()
            .px(PAD)
            .gap(BETWEEN_RUNS)
            .children(runs);
        let line = risen(line, drawn.comes).opacity(drawn.words * drawn.comes);
        let frame = h_flex()
            .flex_none()
            .h_full()
            .w(drawn.width)
            .overflow_hidden()
            .bg(ground)
            .when(drawn.side == Side::Right, |frame| frame.justify_end())
            .child(line);
        if drawn.is_leaving {
            return frame.into_any_element();
        }
        let is_new = what == What::Version && self.facts.offered.is_some();
        let tip = SharedString::from(drawn.cell.tip.join("\n"));
        let keys = self.key_of(what);
        let is_in_settings = self.cockpit.read(cx).view() == CenterView::Settings;
        let leads_there = match what {
            What::Settings | What::Plan => true,
            What::Version => !is_new,
            _ => false,
        };
        let is_open = self.open == Some(what)
            || (is_in_settings && leads_there)
            || window.has_active_dialog(cx);
        let frame = frame
            .id(id)
            .role(Role::Button)
            .aria_label(SharedString::from(drawn.cell.spoken.clone()))
            .cursor_pointer()
            .hover(move |cell| cell.text_color(bright))
            .on_hover(track)
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .on_click(cx.listener(move |bar, _, window, cx| {
                cx.stop_propagation();
                bar.walk.stand(what);
                bar.acts(what, window, cx);
                cx.notify();
            }))
            .when(!is_open, |frame| {
                frame.tooltip(move |window, cx| {
                    let tip = Tooltip::new(tip.clone());
                    match &keys {
                        Some(keys) => tip.action(&**keys, None),
                        None => tip,
                    }
                    .build(window, cx)
                })
            })
            .test_support();
        let cockpit = self.cockpit.clone();
        self.walk
            .stop(what, frame)
            .context_menu(move |menu, _, _| {
                let opener = cockpit.clone();
                let menu = match is_new {
                    true => menu
                        .item(PopupMenuItem::new(say::update::new_version()).on_click(
                            move |_, window, cx| {
                                release::tells_what_is_new(&opener, window, cx);
                            },
                        ))
                        .item(
                            PopupMenuItem::new(say::update::later())
                                .on_click(|_, _, cx| release::puts_off(cx)),
                        ),
                    false => menu,
                };
                menu.item(
                    PopupMenuItem::new(say::bar::hide())
                        .on_click(|_, _, cx| super::shows(false, cx)),
                )
            })
            .into_any_element()
    }
}
