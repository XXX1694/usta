use std::fs;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, ToolStatus, TraceKind, TracePayload};
use ade_ui::editor::desk::How;
use ade_ui::editor::follow::Pace;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ScrollDelta, ScrollEvent, TestAppContext, point, px};

use crate::files_tree::{Yard, yard};
use crate::support::agent::status;
use crate::support::{feed, frame, trace};

const SHOP: [&str; 4] = ["lib/a.dart", "lib/b.dart", "lib/c.dart", "README.md"];

impl Yard<'_> {
    pub fn edits(&mut self, name: &str, line: usize) {
        let path = self.path(name).to_string_lossy().into_owned();
        let diff = format!("@@ -{line},1 +{line},1 @@\n-old\n+new");
        let event = trace(&self.session, TraceKind::FileEdit, "Edited a file")
            .with_payload(TracePayload::FileEdit {
                path,
                added: 1,
                removed: 1,
                diff,
            })
            .finished();
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        frame(self.cx);
        frame(self.cx);
    }

    fn begins_to_edit(&mut self, name: &str) {
        let path = self.path(name).to_string_lossy().into_owned();
        let input = serde_json::json!({ "file_path": path, "old_string": "line 9" });
        let event = trace(&self.session, TraceKind::ToolCall, "Edits a file").with_payload(
            TracePayload::Tool {
                tool: "Edit".to_owned(),
                input,
                output: None,
                status: ToolStatus::Running,
            },
        );
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        frame(self.cx);
        frame(self.cx);
    }

    fn waits(&mut self, millis: u64) {
        self.cx
            .executor()
            .advance_clock(Duration::from_millis(millis));
        frame(self.cx);
    }

    fn shown(&self) -> Option<String> {
        self.page.read_with(self.cx, |page, _| {
            let name = page.path_in_front()?.file_name()?;
            Some(name.to_string_lossy().into_owned())
        })
    }

    pub fn pace(&self) -> Option<Pace> {
        let following =
            |page: &ade_ui::editor::page::CodePage| page.following().map(|it| it.pace());
        self.page.read_with(self.cx, |page, _| following(page))
    }

    fn reads_a_file(&mut self, name: &str) {
        let path = self.path(name);
        let lines: String = (1..=60).map(|line| format!("line {line}\n")).collect();
        for name in SHOP {
            fs::write(self.path(name), &lines).unwrap();
        }
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    fn stands(&self) -> (String, usize) {
        let line = self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap().read(cx);
            let before = field.text().slice(0..field.cursor()).to_string();
            before.matches('\n').count() + 1
        });
        (self.shown().unwrap(), line)
    }
}

#[gpui_kit::test]
fn the_page_goes_after_the_agent_until_a_person_types(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("README.md");
    yard.edits("lib/a.dart", 5);
    assert_eq!(yard.shown().as_deref(), Some("README.md"), "nobody asked");
    yard.presses("cmd-alt-f");
    assert_eq!(yard.pace(), Some(Pace::Goes));
    assert_eq!(yard.shown().as_deref(), Some("a.dart"));
    yard.waits(1_600);
    yard.edits("lib/b.dart", 5);
    assert_eq!(yard.shown().as_deref(), Some("b.dart"));
    let tabs = yard
        .page
        .read_with(yard.cx, |page, _| page.desk().tabs().len());
    assert_eq!(tabs, 2, "files of the agent take one tab");
    yard.presses("down");
    assert_eq!(yard.pace(), Some(Pace::LetGo));
    yard.waits(1_600);
    yard.edits("lib/c.dart", 5);
    assert_eq!(yard.shown().as_deref(), Some("b.dart"));
    yard.presses("cmd-alt-f");
    assert_eq!(yard.shown().as_deref(), Some("c.dart"), "back to the agent");
    yard.presses("cmd-alt-f");
    assert_eq!(yard.pace(), None);
}

#[gpui_kit::test]
fn many_edits_in_a_row_are_few_jumps(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("README.md");
    yard.edits("lib/a.dart", 5);
    yard.presses("cmd-alt-f");
    for name in ["lib/b.dart", "lib/c.dart", "lib/b.dart", "lib/c.dart"] {
        yard.edits(name, 5);
        assert_eq!(yard.shown().as_deref(), Some("a.dart"));
        yard.waits(100);
    }
    yard.waits(1_500);
    assert_eq!(yard.shown().as_deref(), Some("c.dart"), "the last one");
}

#[gpui_kit::test]
fn the_end_of_the_turn_is_told_and_goes_away(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("README.md");
    yard.presses("cmd-alt-f");
    yard.edits("lib/a.dart", 5);
    status(
        &yard.shell,
        yard.session.id,
        AgentStatus::ReadyForReview,
        yard.cx,
    );
    frame(yard.cx);
    assert_eq!(yard.pace(), Some(Pace::Done));
    yard.waits(11_000);
    assert_eq!(yard.pace(), None);
}

#[gpui_kit::test]
fn the_way_leads_back_and_ahead(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("README.md");
    for _ in 0..20 {
        yard.presses("down");
    }
    yard.reads_a_file("lib/a.dart");
    yard.presses("down");
    yard.reads_a_file("lib/b.dart");
    yard.presses("ctrl--");
    frame(yard.cx);
    assert_eq!(yard.stands(), ("a.dart".to_owned(), 2));
    yard.presses("ctrl--");
    frame(yard.cx);
    assert_eq!(yard.stands(), ("README.md".to_owned(), 21));
    yard.presses("ctrl-shift--");
    frame(yard.cx);
    assert_eq!(yard.stands(), ("a.dart".to_owned(), 2));
}

#[gpui_kit::test]
fn an_edit_that_was_broken_off_does_not_hold_the_page(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("README.md");
    yard.presses("cmd-alt-f");
    yard.begins_to_edit("lib/a.dart");
    assert_eq!(yard.shown().as_deref(), Some("a.dart"));
    yard.waits(1_600);
    yard.edits("lib/b.dart", 5);
    assert_eq!(yard.shown().as_deref(), Some("b.dart"));
}

#[gpui_kit::test]
fn a_new_turn_right_after_the_last_one_is_followed_too(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("README.md");
    yard.edits("lib/a.dart", 5);
    yard.presses("cmd-alt-f");
    let session = yard.session.id;
    for (now, pace) in [
        (AgentStatus::ReadyForReview, Pace::Done),
        (AgentStatus::Working, Pace::Goes),
    ] {
        status(&yard.shell, session, now, yard.cx);
        frame(yard.cx);
        assert_eq!(yard.pace(), Some(pace));
    }
    yard.waits(11_000);
    yard.edits("lib/b.dart", 5);
    assert_eq!(yard.shown().as_deref(), Some("b.dart"));
}

#[gpui_kit::test]
fn a_paste_lets_the_agent_go(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("lib/a.dart");
    yard.edits("lib/a.dart", 5);
    yard.presses("cmd-alt-f");
    assert_eq!(yard.pace(), Some(Pace::Goes));
    yard.presses("cmd-c");
    assert_eq!(yard.pace(), Some(Pace::Goes), "a look changes nothing");
    yard.presses("cmd-z");
    assert_eq!(yard.pace(), Some(Pace::LetGo));
}

#[gpui_kit::test]
fn a_wheel_over_the_text_lets_the_agent_go(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("lib/a.dart");
    yard.edits("lib/a.dart", 5);
    yard.presses("cmd-alt-f");
    assert_eq!(yard.pace(), Some(Pace::Goes));
    let over_the_text = yard.page.read_with(yard.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).input_bounds().center()
    });
    yard.cx.simulate_event(ScrollEvent {
        position: over_the_text,
        delta: ScrollDelta::Pixels(point(px(0.), px(40.))),
        ..ScrollEvent::default()
    });
    assert_eq!(yard.pace(), Some(Pace::LetGo));
}

#[gpui_kit::test]
fn a_wheel_in_the_palette_that_lies_over_the_text_holds_the_agent(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.reads_a_file("lib/a.dart");
    yard.edits("lib/a.dart", 5);
    yard.presses("cmd-alt-f");
    let text = yard.page.read_with(yard.cx, |page, cx| {
        let field = page.front().unwrap().read(cx).field().unwrap();
        field.read(cx).input_bounds()
    });
    yard.cx
        .update(|window, cx| window.click(ids::SIDEBAR_SEARCH, cx));
    frame(yard.cx);
    frame(yard.cx);
    let palette = yard
        .cx
        .update(|window, _| window.find(ids::PALETTE).bounds());
    assert_eq!(yard.pace(), Some(Pace::Goes), "the palette is open");
    yard.cx.simulate_event(ScrollEvent {
        position: palette.intersect(&text).center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(40.))),
        ..ScrollEvent::default()
    });
    assert_eq!(
        yard.pace(),
        Some(Pace::Goes),
        "the wheel was not for the text"
    );
}
