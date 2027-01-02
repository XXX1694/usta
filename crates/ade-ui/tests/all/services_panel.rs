use std::sync::Arc;

use ade_core::{AgentStatus, Surface, TextSize};
use ade_services::{Condition, Service};
use ade_ui::{ServicesView, text_size};
use ade_words::{self as say, Tongue, here};
use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext, px, size};

use crate::services_acts::{nothing, yard};
use crate::support::frame;
use crate::support::heard::Heard;
use crate::support::services::{desk, port, service, shown};

#[gpui_kit::test]
fn a_pinned_panel_asks_about_everybody_but_its_own_session(cx: &mut TestAppContext) {
    let others = [("Trip export", AgentStatus::Working)];
    let (yard, cx) = yard(cx, nothing, &others);
    let named = |cx: &mut VisualTestContext| {
        yard.cockpit
            .read_with(cx, |cockpit, _| cockpit.who_shares_services(yard.project))
    };
    assert_eq!(named(cx), ["Trip export"]);
    yard.cockpit.update(cx, |cockpit, cx| {
        let here = cockpit.selected();
        let sessions = cockpit.state().sessions().iter();
        let mut other = sessions.filter(|session| Some(session.id) != here);
        let other = other.next().map(|session| session.id).unwrap();
        cockpit.panel_stands_apart(true, cx);
        cockpit.keep_the_panel_with(here, cx);
        cockpit.open_session(other, cx);
    });
    assert_eq!(
        named(cx),
        ["Trip export"],
        "the panel is still of the first"
    );
}

#[gpui_kit::test]
fn only_the_panel_that_is_seen_asks_docker(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    let watches =
        |cx: &mut VisualTestContext| yard.view.read_with(cx, |view, _| view.is_watching());
    assert!(watches(cx));
    for (is_apart, is_asked) in [(true, false), (false, true)] {
        yard.cockpit
            .update(cx, |cockpit, cx| cockpit.panel_stands_apart(is_apart, cx));
        frame(cx);
        assert_eq!(watches(cx), is_asked);
    }
}

#[gpui_kit::test]
fn the_window_of_the_panel_knows_its_services_at_once(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    yard.cockpit
        .update(cx, |cockpit, cx| cockpit.panel_stands_apart(true, cx));
    frame(cx);
    let chat = yard.view.read_with(cx, |view, _| view.session().clone());
    let new = cx.update(|_, cx| {
        let new = cx.new(|cx| ServicesView::new(yard.cockpit.clone(), chat, cx));
        new.update(cx, |new, cx| new.stands_apart(cx));
        new
    });
    assert!(new.read_with(cx, |new, _| new.is_watching()));
}

#[test]
fn the_state_of_a_service_is_never_cut() {
    let heard = Arc::new(Heard::default());
    let mut cx = heard.context();
    let (desk, cx) = desk(&mut cx, &[Surface::IosSim], &[]);
    let of = |name: &str, condition: Condition| Service {
        ports: vec![port(5433, 5432, false)],
        ..service(name, condition)
    };
    let services = vec![
        of("a-service-with-a-long-name", Condition::Failed(137)),
        of("db", Condition::Unhealthy),
        of("api", Condition::Restarting),
        of("storage", Condition::Stopped),
    ];
    desk.pretends(shown(services), cx);
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        let states = [
            say::services::failed(137),
            say::services::unhealthy().to_owned(),
            say::services::restarting().to_owned(),
            say::services::stopped().to_owned(),
        ];
        for percent in [100, 130] {
            cx.update(|window, cx| {
                text_size::follow(TextSize::nearest(percent), cx);
                window.refresh();
            });
            for wide in [1_440., 1_000., 880.] {
                cx.simulate_resize(size(px(wide), px(684.)));
                frame(cx);
                heard.told();
                cx.update(|window, _| window.refresh());
                frame(cx);
                let told = heard.told();
                for state in &states {
                    let is_cut = told.iter().filter_map(|line| line.strip_suffix('…'));
                    let mut is_cut = is_cut.filter(|stem| !stem.is_empty());
                    assert!(
                        !is_cut.any(|stem| state.starts_with(stem)),
                        "{tongue:?}, {percent} %, {wide}: {state} is cut"
                    );
                }
            }
        }
    }
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}
