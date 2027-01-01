use ade_bridge::Asked;
use ade_core::{EventId, SessionId};
use ade_ui::hearing::{self, Ear, Heard, Hears};
use ade_ui::ids;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::drawings::{drawing, is_large, kept_by_an_older_usta, label_of, later, show};
use crate::support::agent::settle;
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::stored::stand;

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
