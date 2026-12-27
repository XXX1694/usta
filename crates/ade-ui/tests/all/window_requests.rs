use std::sync::Arc;

use ade_core::{
    Asked, AskedKind, BusEvent, BusRecv, BusSubscription, EventBus, EventId, PermissionMode,
    SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::Shell;
use ade_ui::cockpit::{Cockpit, PanelTab, SendBlock};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::agent::{ready, settle};
use crate::support::wakeups::pass;
use crate::support::{agent_screen, feed, frame, open, trace, use_fake_agent};

const ARRIVED: usize = 40;

struct Stage {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    session: SessionId,
    card: EventId,
    replies: BusSubscription,
    _folder: tempfile::TempDir,
}

fn expired() -> (TraceKind, TracePayload) {
    let mut asked = Asked::new(AskedKind::Command, "rm -r build");
    asked.in_terminal = true;
    asked.always = vec!["allows every use of Bash".to_owned()];
    permission(asked)
}

fn permission(asked: Asked) -> (TraceKind, TracePayload) {
    let payload = TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "rm -r build".to_owned(),
        asked: Some(asked),
        decision: None,
        settled: None,
    };
    (TraceKind::Permission, payload)
}

fn question() -> (TraceKind, TracePayload) {
    let payload = TracePayload::Question {
        request_id: "question-1-0".to_owned(),
        question: "Which store?".to_owned(),
        options: Vec::new(),
        several: None,
        answer: None,
        about: Vec::new(),
        settled: None,
    };
    (TraceKind::Question, payload)
}

fn stage(
    cx: &mut TestAppContext,
    (kind, payload): (TraceKind, TracePayload),
) -> (Stage, &mut VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open(cx, Some(bus.clone()));
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, session) = ready(&shell, folder.path(), cx);
    let known: TaskSession = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(session).unwrap())
    });
    let card: TraceEvent = trace(&known, kind, "asks").with_payload(payload);
    let id = card.id;
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    pass(ARRIVED, cx);
    let stage = Stage {
        shell,
        cockpit,
        session,
        card: id,
        replies: bus.subscribe(),
        _folder: folder,
    };
    (stage, cx)
}

fn nobody_replied(stage: &mut Stage) {
    while let Some(heard) = stage.replies.try_recv() {
        assert!(!matches!(heard, BusRecv::Event(BusEvent::Reply(_))));
    }
}

fn opens_the_agents_tab(stage: &mut Stage, button: ElementId, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| {
            stage.cockpit.update(cx, |cockpit, cx| {
                cockpit.new_terminal(window, cx);
                cockpit.show_panel(PanelTab::Changes, cx);
            });
        });
        frame(cx);
        cx.update(|window, cx| window.click(button.clone(), cx));
        settle(cx);
        stage.cockpit.read_with(cx, |cockpit, cx| {
            assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
            let active = cockpit.terminals().read(cx).active(stage.session);
            assert!(active.is_some_and(|tab| tab.agent));
        });
        stage
            .cockpit
            .update(cx, |cockpit, cx| cockpit.show_chat(cx));
        frame(cx);
    }
    nobody_replied(stage);
}

#[gpui_kit::test]
fn an_expired_request_offers_the_terminal_and_no_allow(cx: &mut TestAppContext) {
    let (mut stage, cx) = stage(cx, expired());
    let action = |action| ids::permission_action(stage.card, action);
    let (terminal, note) = (action("terminal"), action("moved"));
    cx.update(|window, _| {
        for gone in ["allow", "always", "deny"] {
            assert!(window.try_find(action(gone)).is_none(), "{gone}");
        }
        assert!(
            window
                .try_find(ids::permission_reason(stage.card))
                .is_none()
        );
        assert!(window.try_find(action("lasting")).is_none());
        assert!(window.find(ids::permission_body(stage.card)).visible());
        assert!(window.find(note).visible());
    });
    opens_the_agents_tab(&mut stage, terminal, cx);
}

#[gpui_kit::test]
fn an_expired_question_offers_the_terminal_every_time(cx: &mut TestAppContext) {
    let (mut stage, cx) = stage(cx, question());
    let action = |action| ids::question_action(stage.card, action);
    let (terminal, note) = (action("skip"), action("moved"));
    cx.update(|window, _| {
        assert!(window.try_find(action("continue")).is_none());
        assert!(window.find(note).visible());
    });
    opens_the_agents_tab(&mut stage, terminal, cx);
}

#[gpui_kit::test]
fn nothing_is_typed_over_a_dialog_that_waits_in_the_terminal(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx, expired());
    let before = agent_screen(&stage.shell, stage.session, cx);
    let told = stage.cockpit.update(cx, |cockpit, cx| {
        let block = cockpit.send_block(cx);
        let sent = cockpit.send_prompt("go on", cx);
        cockpit.switch_mode(stage.session, PermissionMode::Plan, cx);
        (block, sent, cockpit.interrupt(stage.session, cx))
    });
    assert_eq!(told, (Some(SendBlock::CardOpen), false, false));
    settle(cx);
    assert_eq!(agent_screen(&stage.shell, stage.session, cx), before);
}

#[gpui_kit::test]
fn a_card_says_what_allow_always_will_do_under_that_button(cx: &mut TestAppContext) {
    let mut asked = Asked::new(AskedKind::Command, "npm run build");
    asked.always = vec![
        "accepts every edit without asking for the rest of the session".to_owned(),
        "lets the agent work in /tmp/notes for the rest of the session".to_owned(),
    ];
    let (stage, cx) = stage(cx, permission(asked));
    cx.update(|window, _| {
        let action = |action| window.find(ids::permission_action(stage.card, action));
        let lasting = action("lasting");
        assert!(lasting.visible());
        let always = action("always").bounds();
        assert!(lasting.bounds().top() >= always.bottom());
        assert!(lasting.bounds().top() - always.bottom() <= px(8.));
        let own_edge = lasting.bounds().left() - always.left();
        assert_eq!(own_edge, px(6.), "it stands under the words");
    });
}

#[gpui_kit::test]
fn a_short_rule_stands_on_the_button_and_is_read_out_whole(cx: &mut TestAppContext) {
    let whole = "allows commands that start with \"npm test\" without asking in this project";
    let mut asked = Asked::new(AskedKind::Command, "npm test");
    asked.always = vec![whole.to_owned()];
    asked.lasting = Some("\"npm test …\" in this project".to_owned());
    let (stage, cx) = stage(cx, permission(asked));
    cx.update(|window, _| {
        let action = |action| ids::permission_action(stage.card, action);
        let always = window.find(action("always"));
        let spoken = always.label().unwrap_or_default().to_owned();
        let expected = "Always allow “npm test …” in this project. Allows commands that start \
                        with “npm test” without asking in this project";
        assert_eq!(spoken, expected);
        assert!(window.try_find(action("lasting")).is_none());
    });
}

#[gpui_kit::test]
fn a_card_with_nothing_to_remember_does_not_offer_to_remember_it(cx: &mut TestAppContext) {
    let of_an_older_host = "allows this once, Claude Code offers nothing to remember here";
    for told in [None, Some(of_an_older_host)] {
        let mut asked = Asked::new(AskedKind::Command, "npm install --save-dev prettier");
        asked.always = told.into_iter().map(str::to_owned).collect();
        let (stage, cx) = stage(cx, permission(asked));
        cx.update(|window, _| {
            let action = |action| window.try_find(ids::permission_action(stage.card, action));
            for there in ["allow", "deny", "says"] {
                assert!(action(there).is_some(), "{there}");
            }
            for gone in ["always", "lasting"] {
                assert!(action(gone).is_none(), "{gone}, {told:?}");
            }
        });
    }
}

#[gpui_kit::test]
fn the_other_answers_stand_still_when_there_is_something_to_remember(cx: &mut TestAppContext) {
    let mut seen = Vec::new();
    for rules in [vec![], vec!["allows it without asking".to_owned()]] {
        let mut asked = Asked::new(AskedKind::Command, "npm install");
        asked.always = rules;
        let (stage, cx) = stage(cx, permission(asked));
        cx.simulate_resize(size(px(1440.), px(900.)));
        frame(cx);
        seen.push(cx.update(|window, _| {
            ["allow", "deny", "says"].map(|action| {
                let button = window.find(ids::permission_action(stage.card, action));
                (button.bounds().left(), button.bounds().right())
            })
        }));
    }
    assert_eq!(seen[0], seen[1]);
}

#[gpui_kit::test]
fn deny_stands_right_after_allow_whatever_allow_always_says(cx: &mut TestAppContext) {
    let long = "\"flutter pub add image_cropper image_picker …\" in this project";
    let mut seen = Vec::new();
    for lasting in [None, Some(long.to_owned())] {
        let mut asked = Asked::new(AskedKind::Command, "flutter pub add image_cropper");
        asked.always = vec!["allows it without asking".to_owned()];
        asked.lasting = lasting;
        let (stage, cx) = stage(cx, permission(asked));
        cx.simulate_resize(size(px(880.), px(640.)));
        frame(cx);
        seen.push(cx.update(|window, _| {
            let of = |action| {
                window
                    .find(ids::permission_action(stage.card, action))
                    .bounds()
            };
            let (allow, deny) = (of("allow"), of("deny"));
            assert_eq!(allow.center().y, deny.center().y);
            deny.left() - allow.right()
        }));
    }
    assert_eq!(seen[0], seen[1]);
}
