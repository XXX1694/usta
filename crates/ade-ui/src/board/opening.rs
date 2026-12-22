use ade_board::{RunIs, RunState};
use ade_core::SessionId;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, SharedString, TestSupportExt, div};

use super::desk::Place;
use super::page::BoardPage;
use super::words::{for_the_agent, headline, queue, queue_note, seconds};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::page::{Leaf, Opening, opening as opens};
use crate::tokens::{Type, leaf, press, space};
use crate::widgets::{Idle as _, inline_icon};
use crate::words::Words as _;

const STOP: &str = "Stop";
const STOP_NOTE: &str = "Stop every lane. The settings are put back first";
const GIVE: &str = "Give it to the agent";
const GIVE_NOTE: &str = "Puts the conclusion into the message field. You send it";
const NO_AGENT: &str = "Open a session first, then the agent can get it";
const AGAIN: &str = "New run";
const AS_A_PAGE: &str = "Open the report in the browser";
const BACK_HOME: &str = "Home";

fn session_of(run: &RunState, cockpit: &Cockpit) -> Option<SessionId> {
    let known = |id: &SessionId| cockpit.state().session(*id).is_some();
    let owner: Option<SessionId> = run.owner.parse().ok();
    owner
        .filter(known)
        .or_else(|| cockpit.selected_session().map(|session| session.id))
}

fn give(page: &BoardPage, run: &RunState, cx: &App) -> Button {
    let to = session_of(run, page.cockpit.read(cx));
    let (cockpit, text) = (page.cockpit.clone(), for_the_agent(run));
    let button = Button::new(ids::BOARD_GIVE).label(GIVE);
    let button = if run.is == RunIs::Failed {
        button.commit(to.is_none(), cx)
    } else {
        button
            .word(cx.theme().foreground, cx)
            .idle(cx, to.is_none())
    };
    button
        .tooltip(if to.is_some() { GIVE_NOTE } else { NO_AGENT })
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

fn actions(page: &BoardPage, run: &RunState, cx: &Context<BoardPage>) -> Div {
    let theme = cx.theme();
    let row = h_flex().flex_none().gap(space::S2);
    if run.is == RunIs::Going {
        let id = run.id.clone();
        return row.child(
            Button::new(ids::BOARD_STOP)
                .icon(inline_icon(IconName::Square))
                .label(STOP)
                .tooltip(STOP_NOTE)
                .word(theme.foreground, cx)
                .mr(-press::PAD)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.desk.update(cx, |desk, cx| desk.stop(&id, cx));
                })),
        );
    }
    let report = run.report.clone().map(|report| {
        Button::new(ids::BOARD_PAGE)
            .ghost()
            .icon(IconName::ExternalLink)
            .text_color(theme.muted_foreground)
            .accessibility_label(AS_A_PAGE)
            .tooltip(AS_A_PAGE)
            .on_click(move |_, _, cx| cx.open_with_system(&report))
    });
    let (cockpit, scenario) = (page.cockpit.clone(), run.scenario.clone());
    let again = Button::new(ids::BOARD_AGAIN)
        .label(AGAIN)
        .word(theme.foreground, cx)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.open_start(None, Some(scenario.clone()), cx);
            });
        });
    row.children(report).child(again).child(give(page, run, cx))
}

pub(super) fn opening(page: &BoardPage, run: &RunState, cx: &Context<BoardPage>) -> Div {
    let quiet = cx.theme().muted_foreground;
    let line = || div().type_body().text_color(quiet);
    let under = if run.is == RunIs::Going {
        queue(run).map(|says| {
            let note = queue_note(run, page.desk.read(cx).limit());
            h_flex()
                .child(
                    line()
                        .id(ids::BOARD_QUEUE)
                        .child(SharedString::from(says))
                        .tooltip(move |window, cx| Tooltip::new(note.clone()).build(window, cx))
                        .test_support(),
                )
                .into_any_element()
        })
    } else {
        let took = run.took.map(|took| format!("Took {}. ", seconds(took)));
        let told = format!("{}{}", took.unwrap_or_default(), run.conclusion);
        Some(
            v_flex()
                .max_w(leaf::PAGE)
                .pt(space::S1)
                .child(
                    line()
                        .id(ids::BOARD_CONCLUSION)
                        .child(SharedString::from(told))
                        .test_support(),
                )
                .into_any_element(),
        )
    };
    opens(
        Leaf::Plain,
        Opening {
            title: headline(run).into(),
            sign: None,
            under,
            actions: Some(actions(page, run, cx).into_any_element()),
        },
    )
}

pub fn way_back(cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let known = cockpit.read(cx);
    let label = known
        .selected_session()
        .map_or_else(|| BACK_HOME.to_owned(), |session| session.title.clone());
    let to = known.selected_session().map(|session| session.id);
    let cockpit = cockpit.clone();
    Button::new(ids::BOARD_BACK)
        .icon(inline_icon(IconName::ArrowLeft))
        .label(label.clone())
        .tooltip(format!("Back to {label}"))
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
