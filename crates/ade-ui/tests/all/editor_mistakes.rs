use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, TraceKind, TracePayload};
use ade_lsp::{Mistake, Weight};
use gpui_kit::base::test_support::texts;
use gpui_kit::{TestAppContext, px, size};

use crate::editor_page::{Bench, bench};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, trace};

const LINES: usize = 600;
const LINE: &str = "let total = price;\n";
const WRONG: &str = "price";
const SAID: &str = "The basket shows the right total now";
const REST: Duration = Duration::from_millis(130);
const UNTIL_IT_HAS_ENTERED: usize = 90;

impl Bench<'_> {
    fn is_wrong_in_every_line(&mut self) {
        let text: Arc<str> = self.text().into();
        let found = text.match_indices(WRONG);
        let mistakes = found.map(|(at, word)| Mistake {
            place: at..at + word.len(),
            weight: Weight::Error,
            words: "no such name".to_owned(),
            source: None,
            code: None,
        });
        let mistakes = mistakes.collect();
        let front = self
            .page
            .read_with(self.cx, |page, _| page.front().cloned());
        front.unwrap().update(self.cx, |document, cx| {
            document.has_mistakes(Arc::clone(&text), mistakes, cx);
        });
        frame(self.cx);
    }

    fn marks(&self) -> Vec<Range<usize>> {
        self.page.read_with(self.cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            let field = front.field().unwrap().read(cx);
            let marks = field.diagnostics().unwrap().iter();
            marks.map(|mark| mark.range.clone()).collect()
        })
    }

    fn lies_on_its_words(&self) -> usize {
        let (text, marks) = (self.text(), self.marks());
        assert!(marks.iter().all(|place| text[place.clone()] == *WRONG));
        marks.len()
    }

    fn has_drawn_the_chat(&mut self) -> bool {
        let drawn = self.cx.update(|window, _| texts(window));
        drawn.iter().any(|text| text.text().contains(SAID))
    }

    fn is_quiet(&mut self) {
        self.cx.executor().advance_clock(REST);
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn a_letter_moves_the_marks_in_sight_at_once_and_the_far_ones_when_typing_rests(
    cx: &mut TestAppContext,
) {
    let (_shell, mut bench) = bench(cx);
    let path = bench.file("total.rs", &LINE.repeat(LINES));
    bench.opens(&path);
    bench.is_wrong_in_every_line();
    bench.is_quiet();
    assert_eq!(bench.lies_on_its_words(), LINES);
    for (key, line) in [("cmd-up", 0), ("cmd-down", LINES - 1)] {
        bench.presses(key);
        bench.is_quiet();
        bench.cx.simulate_input("ab");
        let near = bench.lies_on_its_words();
        assert!(near > 0 && near < LINES / 2, "{near} are laid at once");
        let text = bench.text();
        let seen = text.match_indices(WRONG).nth(line).unwrap().0;
        assert!(bench.marks().iter().any(|place| place.start == seen));
        bench.is_quiet();
        assert_eq!(bench.lies_on_its_words(), LINES, "the far ones came");
    }
}

#[gpui_kit::test]
fn the_chat_beside_the_code_rests_while_a_person_types(cx: &mut TestAppContext) {
    let (shell, mut bench) = bench(cx);
    bench.cx.simulate_resize(size(px(1440.), px(900.)));
    let path = bench.file("total.rs", LINE);
    bench.opens(&path);
    bench.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.open_at(path.clone(), None, cx);
    });
    let talked = bench
        .cockpit
        .read_with(bench.cx, |cockpit, _| cockpit.selected_session().cloned());
    let said = trace(&talked.unwrap(), TraceKind::Message, "Done")
        .with_payload(TracePayload::Text {
            text: SAID.to_owned(),
        })
        .finished();
    feed(&shell, bench.cx, vec![BusEvent::Trace(Arc::new(said))]);
    pass(UNTIL_IT_HAS_ENTERED, bench.cx);
    frame(bench.cx);
    assert!(bench.has_drawn_the_chat(), "a full redraw");
    bench.cx.simulate_input("a");
    bench.cx.simulate_input("b");
    assert_eq!(bench.text(), format!("ab{LINE}"));
    assert!(!bench.has_drawn_the_chat(), "it was replayed");
    let panel = shell.read_with(bench.cx, |shell, _| shell.panel().clone());
    panel.update(bench.cx, |_, cx| cx.notify());
    bench.cx.run_until_parked();
    assert!(bench.has_drawn_the_chat());
}
