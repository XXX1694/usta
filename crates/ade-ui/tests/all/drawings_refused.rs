use std::sync::Arc;

use ade_bridge::Asked;
use ade_core::{BusEvent, BusRecv, EventId, SessionId};
use ade_ui::hearing::{self, Ear, Heard, Hears};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::drawings::{drawing, is_large, kept_by_an_older_usta, label_of, later, show};
use crate::support::agent::settle;
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::stored::stand;
use crate::support::{feed, wait_until};

fn stands_on_the_feed(cx: &mut VisualTestContext) {
    press(cx, "cmd-l");
    for _ in 0..12 {
        if has_focus(cx, ids::FEED_KEYS) {
            break;
        }
        press(cx, "shift-tab");
    }
    settle(cx);
    assert!(has_focus(cx, ids::FEED_KEYS));
}

fn a_picture(svg: &str) -> Value {
    json!({
        "title": "Night", "says": "How the night goes.",
        "body": { "is": "picture", "svg": svg, "width": 90.0, "height": 40.0 },
    })
}

#[gpui_kit::test]
fn no_key_opens_a_picture_the_renderer_refuses(cx: &mut TestAppContext) {
    let (_, running, cx) = show(
        |of| vec![drawing(of.id, "night", kept_by_an_older_usta())],
        cx,
    );
    later(cx, 900);
    let plate = ids::drawing(EventId::derived(running.id, "night"));
    assert!(label_of(cx, ids::drawn(&plate, ids::NOT_DRAWN)).is_some());
    stands_on_the_feed(cx);
    for key in ["enter", "space", "right", "enter"] {
        press(cx, key);
        later(cx, 400);
        assert!(!is_large(cx), "{key} opened a picture that is not there");
    }
    let whole = bounds(cx, plate).unwrap();
    cx.simulate_click(whole.center(), Modifiers::default());
    assert!(!is_large(cx));
}

#[gpui_kit::test]
fn enter_opens_a_picture_the_renderer_drew(cx: &mut TestAppContext) {
    let good = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"40\" \
                viewBox=\"0 0 90 40\" fill=\"#ededed\"><rect width=\"80\" height=\"30\"/></svg>";
    let (_, running, cx) = show(|of| vec![drawing(of.id, "night", a_picture(good))], cx);
    later(cx, 900);
    let plate = ids::drawing(EventId::derived(running.id, "night"));
    assert_eq!(label_of(cx, ids::drawn(&plate, ids::NOT_DRAWN)), None);
    stands_on_the_feed(cx);
    press(cx, "enter");
    assert!(is_large(cx));
}

#[gpui_kit::test]
fn the_toolbox_the_window_settles_asks_the_renderer_of_the_window(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let home = stand.folder.path().to_path_buf();
    let ear = Ear::new(stand.runtime.handle(), stand.bus.clone(), home);
    let heard = Heard::default();
    let bridge = stand.runtime.block_on(ear.listen());
    cx.update(|_, cx| hearing::settle(&stand.cockpit, bridge.map(Hears::from), ear, &heard, cx));
    let toolbox = heard.borrow().1.clone().unwrap();
    let session = SessionId::new();
    let shapes = "<rect x=\"20\" y=\"20\" width=\"200\" height=\"90\"/><text x=\"20\" \
                  y=\"300\" font-size=\"40\">Night queue</text>";
    let draw = |root: &str, inside: &str| {
        let svg = format!("<svg viewBox=\"0 0 600 360\" {root}>{inside}</svg>");
        let asked = Asked {
            session,
            tool: "draw_picture".to_owned(),
            arguments: json!({ "id": "night", "title": "Night", "svg": svg }),
            tool_use: None,
        };
        let reply = toolbox.answer_now(&asked);
        (reply.failed, reply.text)
    };
    let (failed, said) = draw("fill=\"#9b9b9b\"", shapes);
    assert!(
        !failed && said.starts_with("Drawn: the user sees it now."),
        "{said}"
    );
    assert!(!said.contains("ink of the page"), "{said}");

    let outlined = "<rect x=\"40\" y=\"60\" width=\"200\" height=\"90\" rx=\"8\"/><path \
                    d=\"M240 105H360\"/><circle cx=\"300\" cy=\"250\" r=\"60\"/><text x=\"100\" \
                    y=\"112\" fill=\"#ededed\" stroke=\"none\" font-size=\"18\">Queue</text><path \
                    d=\"M60 300H560\" stroke=\"#1c1c1c\"/><path d=\"M60 320H560\" \
                    stroke=\"#1c1c1c\"/><path d=\"M60 340H560\" stroke=\"#111\"/>";
    for root in [
        "fill=\"none\" stroke=\"#ededed\" stroke-width=\"2\"",
        "fill=\"transparent\" stroke=\"#9b9b9b\" stroke-width=\"2\"",
        "fill=\"#050505\" stroke=\"#ededed\" stroke-width=\"2\"",
        "fill=\"#141414\" stroke=\"#4a4a4a\"",
        "fill=\"none\" stroke=\"#2ddcc8\" stroke-width=\"3\"",
    ] {
        let (failed, said) = draw(root, outlined);
        assert!(!failed, "{root}: {said}");
        assert!(
            !said.contains("ink of the page") && !said.contains("dark"),
            "{root}: {said}"
        );
    }

    for root in [
        "fill=\"#000\"",
        "fill=\"black\"",
        "fill=\"rgb(0,0,0)\"",
        "fill=\"currentColor\" color=\"#0a0a0a\"",
    ] {
        let (failed, said) = draw(root, shapes);
        assert!(!failed, "{root}: {said}");
        assert!(
            said.contains("drawn in the ink of the page"),
            "{root}: {said}"
        );
    }

    let cat = "<path d=\"M180 300 L180 140 L210 80 L250 130 L350 130 L390 80 L420 140 L420 300 \
               Z\"/><ellipse cx=\"255\" cy=\"190\" rx=\"22\" ry=\"14\" fill=\"#fff\"/><ellipse \
               cx=\"345\" cy=\"190\" rx=\"22\" ry=\"14\" fill=\"#fff\"/>";
    let (failed, said) = draw("fill=\"#000\"", cat);
    assert!(!failed, "{said}");
    assert!(
        said.contains("Part of it cannot be seen") && !said.contains("ink of the page"),
        "{said}"
    );

    let dark = shapes.replace("<rect", "<rect fill=\"#000\"");
    let dark = dark.replace("<text", "<text fill=\"#050505\"");
    let (failed, said) = draw("fill=\"#000\"", &dark);
    assert!(failed, "{said}");
    assert!(
        said.contains("nearly all of this picture is the colour of the page"),
        "{said}"
    );

    let aside = "<rect x=\"900\" width=\"80\" height=\"30\"/>";
    let (failed, said) = draw("", aside);
    assert!(
        failed && said.contains("nothing of this picture is painted"),
        "{said}"
    );
}

fn arrives(shell: &Entity<Shell>, cx: &mut VisualTestContext, of: SessionId, picture: Value) {
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    let told = BusEvent::Trace(Arc::new(drawing(of, "night", picture)));
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(vec![BusRecv::Event(told)], cx);
    });
}

fn is_large_now(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.try_find(ids::LARGE).is_some()
    })
}

#[gpui_kit::test]
fn enter_on_a_picture_not_yet_tried_opens_it_only_when_the_trial_says_yes(cx: &mut TestAppContext) {
    let shaped = |inside: &str| {
        a_picture(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"40\" viewBox=\"0 0 \
             90 40\" fill=\"#ededed\">{inside}</svg>"
        ))
    };
    let first = shaped("<rect width=\"80\" height=\"30\"/>");
    let (shell, running, cx) = show(|of| vec![drawing(of.id, "night", first)], cx);
    later(cx, 900);
    stands_on_the_feed(cx);

    arrives(&shell, cx, running.id, kept_by_an_older_usta());
    cx.update(|window, cx| window.press("enter", cx));
    assert!(!is_large_now(cx));
    assert!(!is_large(cx), "enter opened a picture the trial refused");
    later(cx, 400);
    assert!(!is_large(cx));
    let plate = ids::drawing(EventId::derived(running.id, "night"));
    assert!(label_of(cx, ids::drawn(&plate, ids::NOT_DRAWN)).is_some());

    arrives(
        &shell,
        cx,
        running.id,
        shaped("<circle cx=\"40\" cy=\"20\" r=\"12\"/>"),
    );
    cx.update(|window, cx| window.press("enter", cx));
    assert!(
        !is_large_now(cx),
        "the large view opened before the picture was tried"
    );
    assert!(is_large(cx), "enter did not open a picture the trial drew");
}

#[gpui_kit::test]
fn a_good_picture_beside_a_slow_one_waits_and_never_says_it_could_not_be_drawn(
    cx: &mut TestAppContext,
) {
    let veils = "<rect width=\"4000\" height=\"4000\" fill-opacity=\".5\"/>".repeat(1_500);
    let slow = json!({
        "title": "Slow", "says": "",
        "body": {
            "is": "picture", "width": 4000.0, "height": 4000.0,
            "svg": format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4000\" height=\"4000\" \
                 viewBox=\"0 0 4000 4000\" fill=\"#2ddcc8\">{veils}</svg>"
            ),
        },
    });
    let good = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"40\" \
                viewBox=\"0 0 90 40\" fill=\"#ededed\"><rect width=\"80\" height=\"30\"/></svg>";
    let (shell, running, cx) = show(|of| vec![drawing(of.id, "slow", slow)], cx);
    cx.executor().allow_parking();
    later(cx, 900);
    let arrived = drawing(running.id, "night", a_picture(good));
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(arrived))]);
    later(cx, 900);
    let plate = ids::drawing(EventId::derived(running.id, "night"));
    let line = ids::drawn(&plate, ids::NOT_DRAWN);
    assert_eq!(label_of(cx, line.clone()), None);
    wait_until(cx, "the good picture to be drawn", |cx| {
        assert_eq!(label_of(cx, line.clone()), None);
        let whole = bounds(cx, plate.clone()).unwrap();
        cx.simulate_click(whole.center(), Modifiers::default());
        is_large(cx)
    });
}
