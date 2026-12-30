use ade_core::{AgentStatus, EventBus, Scene, SessionId, time};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{Shell, ids, stage};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Background, Entity, TestAppContext, VisualTestContext};

use crate::support::agent::status;
use crate::support::newcomer::ground;
use crate::support::review::{FILE, desk};
use crate::support::settings::typed;
use crate::support::wakeups::let_cards_rest;
use crate::support::{cockpit, frame, open, open_on};

const TABS: [PanelTab; 3] = [PanelTab::Changes, PanelTab::Team, PanelTab::Preview];
const LEAST: f32 = 20.;

fn solid(cx: &mut VisualTestContext) -> Background {
    cx.update(|_, cx| cx.theme().primary.into())
}

fn filled(cx: &mut VisualTestContext) -> usize {
    let solid = solid(cx);
    cx.update(|window, _| {
        let least = LEAST * window.scale_factor();
        let painted = window.painted_quads().into_iter();
        let buttons = painted.filter(|quad| {
            let seen = quad.bounds.intersect(&quad.content_mask.bounds);
            quad.background == solid && seen.size.height.0 >= least && seen.size.width.0 >= least
        });
        buttons.count()
    })
}

fn writes(shell: &Entity<Shell>, text: &str, cx: &mut VisualTestContext) {
    let chat = shell.read_with(cx, |shell, _| shell.session().clone());
    cx.update(|window, cx| {
        let composer = chat.read(cx).composer().clone();
        composer.update(cx, |composer, cx| composer.set_value(text, window, cx));
        chat.update(cx, |_, cx| cx.notify());
    });
    frame(cx);
    frame(cx);
}

fn sessions(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> Vec<SessionId> {
    cockpit.read_with(cx, |cockpit, _| {
        let shown = cockpit.shown_session();
        let on_home = cockpit.state().on_home();
        let all = on_home.iter().map(|session| session.id);
        match shown {
            Some(shown) => vec![shown],
            None => all.collect(),
        }
    })
}

#[gpui_kit::test]
fn no_scene_has_two_filled_buttons(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut most = 0;
    for scene in Scene::ALL {
        if matches!(scene, Scene::Board | Scene::BoardReport | Scene::Phones) {
            continue;
        }
        time::hold(Scene::held_at());
        let bus = EventBus::new(1_024);
        let (shell, cx) = open_on(cx, &bus);
        cx.executor().allow_parking();
        cx.update(|_, cx| stage::set(scene, &shell, stage::scene_toolbox(), &bus, cx));
        frame(cx);
        let cockpit = cockpit(&shell, cx);
        for session in sessions(&cockpit, cx) {
            for tab in TABS {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.open_session(session, cx);
                    cockpit.show_panel(tab, cx);
                });
                let_cards_rest(cx);
                for text in ["", "And the tax"] {
                    writes(&shell, text, cx);
                    let count = filled(cx);
                    assert!(count <= 1, "{count}: {scene:?}, {tab:?}, {text:?}");
                    most = most.max(count);
                }
                writes(&shell, "", cx);
            }
        }
    }
    assert_eq!(most, 1, "a filled button is known when it is there");
}

#[gpui_kit::test]
fn commit_is_filled_only_while_nothing_else_leads(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    let solid = Some(solid(cx));
    assert_eq!(ground(ids::CHANGES_COMMIT, cx), solid);

    writes(&shell, "And the tax", cx);
    assert_ne!(ground(ids::CHANGES_COMMIT, cx), solid, "Send leads");
    writes(&shell, "", cx);
    assert_eq!(ground(ids::CHANGES_COMMIT, cx), solid);

    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
    cx.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.comment_on(desk.session, FILE.to_owned(), 2, false, window, cx);
        });
    });
    frame(cx);
    cx.update(|window, cx| window.input("why two?", cx));
    frame(cx);
    assert_eq!(ground(ids::COMMENT_SEND, cx), solid, "the remark leads");
    assert_ne!(ground(ids::CHANGES_COMMIT, cx), solid);
    writes(&shell, "And the tax", cx);
    assert_ne!(ground(ids::COMMENT_SEND, cx), solid, "Send leads again");
    writes(&shell, "", cx);
    panel.update(cx, |panel, cx| panel.cancel_comment(cx));
    frame(cx);
    assert_eq!(ground(ids::CHANGES_COMMIT, cx), solid);

    status(&shell, desk.session, AgentStatus::Working, cx);
    frame(cx);
    assert_ne!(ground(ids::CHANGES_COMMIT, cx), solid, "the agent works");
}
