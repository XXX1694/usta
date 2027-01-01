use ade_core::{AgentStatus, TaskSession, TraceEvent, TraceKind};
use ade_ui::ids;
use ade_words::{self as say, Tongue, here};
use gpui_kit::base::test_support::texts;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::pages::{chat_of, spoken};
use crate::support::frame;
use crate::support::pointer::bounds;

const ASKED: usize = 7;

fn talk(of: &TaskSession) -> Vec<TraceEvent> {
    let turns = (0..ASKED).flat_map(|number| {
        [
            spoken(of, TraceKind::Prompt, format!("task {number}")),
            spoken(of, TraceKind::Message, format!("answer {number}")),
        ]
    });
    turns.collect()
}

fn said_in_the_head(cx: &mut VisualTestContext) -> Vec<String> {
    let head = ElementId::from(ids::SESSION_NAME);
    cx.update(|window, _| {
        let said = texts(window).into_iter();
        let said = said.filter(|text| text.path().contains(&head));
        said.map(|text| text.text().to_owned()).collect()
    })
}

#[gpui_kit::test]
fn the_head_of_a_chat_counts_the_requests_of_its_line_in_words(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, talk, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        chat.cockpit.update(cx, |_, cx| cx.notify());
        frame(cx);
        let counted = say::line::requests(ASKED);
        let said = said_in_the_head(cx);
        assert!(
            said.iter().any(|said| said.ends_with(&counted)),
            "{tongue:?}: {counted} is the last word under the name: {said:?}"
        );
    }
    let _here = here(Tongue::English);
    let line = chat.shell.read_with(cx, |shell, cx| {
        let line = shell.session().read(cx).line().clone();
        line.read(cx).places().len()
    });
    assert_eq!(line, ASKED, "as many signs as the word says");

    chat.cockpit.update(cx, |cockpit, cx| cockpit.show_code(cx));
    frame(cx);
    assert!(
        bounds(cx, ids::LINE).is_none(),
        "beside Code no line stands"
    );
    let said = said_in_the_head(cx);
    assert!(
        !said.iter().any(|said| said.contains("requests")),
        "and no word counts one: {said:?}"
    );
}
