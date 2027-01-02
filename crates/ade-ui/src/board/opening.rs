use ade_board::{RunIs, RunState};
use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FontWeight, Pixels, Role, SharedString, TestSupportExt,
    Window, div, px,
};

use super::desk::Place;
use super::page::BoardPage;
use super::words::{beside_the_failure, for_the_agent, headline, queue, queue_note, seconds};
use crate::cockpit::Cockpit;
use crate::team::measure::width_of;
use crate::tip;
use crate::tokens::{Type, face, kit, leaf, press, size, space};
use crate::widgets::{Idle as _, inline_icon};
use crate::words::Words as _;
use crate::{fill, ids};

fn session_of(run: &RunState, cockpit: &Cockpit) -> Option<SessionId> {
    let known = |id: &SessionId| cockpit.state().session(*id).is_some();
    let owner: Option<SessionId> = run.owner.parse().ok();
    owner
        .filter(known)
        .or_else(|| cockpit.selected_session().map(|session| session.id))
}

fn give(page: &BoardPage, run: &RunState, cx: &App) -> Button {
    let to = session_of(run, page.cockpit.read(cx));
    let written = page.desk.read(cx).run(&run.id);
    let text = written
        .as_deref()
        .map_or_else(|| for_the_agent(run), for_the_agent);
    let cockpit = page.cockpit.clone();
    let button = Button::new(ids::BOARD_GIVE).label(say::board::add_to_message());
    let button = if run.is == RunIs::Failed {
        button.commit(to.is_none(), cx)
    } else {
        button
            .word(cx.theme().foreground, cx)
            .idle(cx, to.is_none())
    };
    button
        .when(to.is_none(), |button| {
            button.tooltip(say::board::open_session_first())
        })
        .on_click(move |_, _, cx| {
            let Some(session) = to else {
                return;
            };
            cockpit.update(cx, |cockpit, cx| {
                cockpit.open_session(session, cx);
                cockpit.offer_draft(session, text.clone(), cx);
            });
        })
}

fn actions(
    page: &BoardPage,
    run: &RunState,
    beside: bool,
    cx: &Context<BoardPage>,
) -> Vec<AnyElement> {
    let theme = cx.theme();
    if run.is == RunIs::Going {
        let id = run.id.clone();
        let stop = Button::new(ids::BOARD_STOP)
            .icon(inline_icon(IconName::Square))
            .label(say::board::stop())
            .tooltip(say::board::stops_every_lane_puts())
            .word(theme.foreground, cx)
            .map(|stop| {
                if beside {
                    stop.mr(-press::PAD)
                } else {
                    stop.ml(-press::PAD)
                }
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.desk.update(cx, |desk, cx| desk.stop(&id, cx));
            }));
        return vec![stop.into_any_element()];
    }
    let report = run.report.clone().map(|report| {
        Button::new(ids::BOARD_PAGE)
            .ghost()
            .icon(IconName::ExternalLink)
            .text_color(theme.muted_foreground)
            .accessibility_label(say::board::open_report_in_browser())
            .tooltip(say::board::open_report_in_browser())
            .on_click(move |_, _, cx| cx.open_with_system(&report))
            .into_any_element()
    });
    let (cockpit, scenario) = (page.cockpit.clone(), run.scenario.clone());
    let again = Button::new(ids::BOARD_AGAIN)
        .label(say::board::new_run())
        .word(theme.foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.open_start(None, Some(scenario.clone()), cx);
            });
        });
    let give = give(page, run, cx).into_any_element();
    [Some(give), Some(again.into_any_element()), report]
        .into_iter()
        .flatten()
        .collect()
}

fn stands_in_a_line(run: &RunState, wide: Pixels, window: &Window, cx: &App) -> bool {
    let long = |word: &str, tall: Pixels, weight| px(width_of(word, tall, weight, window, cx));
    let button =
        |word: &str| long(word, face::BODY.px(), FontWeight::SEMIBOLD) + press::PAD.px() * 2.;
    let icon = kit::ICON_BUTTON.to_pixels(window.rem_size());
    let acts = button(say::board::add_to_message()) + button(say::board::new_run()) + icon;
    let title = long(&headline(run), face::DISPLAY.px(), FontWeight::SEMIBOLD);
    title + space::S4 + acts + space::S2 * 2. <= wide
}

pub(super) fn opening(
    page: &BoardPage,
    run: &RunState,
    wide: Pixels,
    window: &Window,
    cx: &Context<BoardPage>,
) -> Div {
    let roomy = wide + space::S8 * 2. >= leaf::ANNOTATED;
    let quiet = cx.theme().muted_foreground;
    let line = || div().type_body().text_color(quiet);
    let under = if run.is == RunIs::Going {
        queue(run).map(|says| {
            let note = queue_note(run, page.desk.read(cx).limit());
            h_flex()
                .child(
                    line()
                        .id(ids::BOARD_QUEUE)
                        .role(Role::Label)
                        .aria_label(says.clone())
                        .child(SharedString::from(says))
                        .tooltip(tip::shown(note))
                        .test_support(),
                )
                .into_any_element()
        })
    } else {
        let took = run.took.map(|took| say::board::took(seconds(took)));
        let rest = Some(beside_the_failure(run).to_owned()).filter(|rest| !rest.is_empty());
        let told: Vec<String> = took.into_iter().chain(rest).collect();
        let told = told.join(" ");
        Some(
            v_flex()
                .max_w(leaf::PAGE)
                .pt(space::S1)
                .child(
                    line()
                        .id(ids::BOARD_CONCLUSION)
                        .role(Role::Label)
                        .aria_label(told.clone())
                        .text_color(fill::soft(cx))
                        .child(SharedString::from(told))
                        .test_support(),
                )
                .into_any_element(),
        )
    };
    let title = div()
        .id(ids::PAGE_TITLE)
        .role(Role::Heading)
        .aria_label(headline(run))
        .w_full()
        .map(|title| {
            if roomy {
                title.type_display().line_clamp(2).text_ellipsis()
            } else {
                title.type_heading().line_clamp(2).text_ellipsis()
            }
        })
        .child(SharedString::from(headline(run)))
        .test_support();
    let words = v_flex().flex_1().min_w_0().child(title).children(under);
    let beside = run.is == RunIs::Going || (roomy && stands_in_a_line(run, wide, window, cx));
    let mut actions = actions(page, run, beside, cx);
    let row = h_flex().flex_none().gap(space::S2);
    if beside {
        actions.reverse();
        h_flex()
            .w_full()
            .items_start()
            .gap(space::S4)
            .child(words)
            .child(row.h(size::DISPLAY_LINE).children(actions))
    } else {
        v_flex()
            .w_full()
            .gap(space::S4)
            .child(words)
            .child(row.children(actions))
    }
}

pub fn way_back(cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let known = cockpit.read(cx);
    let label = known.selected_session().map_or_else(
        || say::board::home().to_owned(),
        |session| session.shown_title().to_owned(),
    );
    let to = known.selected_session().map(|session| session.id);
    let cockpit = cockpit.clone();
    Button::new(ids::BOARD_BACK)
        .icon(inline_icon(IconName::ArrowLeft))
        .label(label.clone())
        .tooltip(say::board::back_to(&label))
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| match to {
                Some(session) => cockpit.open_session(session, cx),
                None => cockpit.show_home(cx),
            });
        })
}

pub(super) fn open_run(cockpit: &Entity<Cockpit>, id: &str, cx: &mut App) {
    let place = Place::Run(id.to_owned());
    cockpit.update(cx, |cockpit, cx| cockpit.open_board_at(place, cx));
}
