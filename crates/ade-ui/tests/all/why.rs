use std::sync::Arc;

use ade_core::{
    BusEvent, CheckpointNews, GateStatus, Moment, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_git::Checkpoints;
use ade_ui::cockpit::CenterView;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};

use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::click;
use crate::support::{feed, open, trace, wait_until};

struct Talk<'a> {
    desk: &'a Desk,
    shell: &'a Entity<Shell>,
    session: TaskSession,
}

fn sees(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

impl Talk<'_> {
    fn kept(&self) -> Checkpoints {
        Checkpoints::of(&self.desk.repo.root, &self.session.id.to_string()).unwrap()
    }

    fn tells(&self, event: TraceEvent, cx: &mut VisualTestContext) {
        feed(self.shell, cx, vec![BusEvent::Trace(Arc::new(event))]);
    }

    fn says(&self, kind: TraceKind, text: &str, cx: &mut VisualTestContext) {
        let words = TracePayload::Text {
            text: text.to_owned(),
        };
        let event = trace(&self.session, kind, text).with_payload(words);
        self.tells(event.finished(), cx);
    }

    fn turn(
        &self,
        message: &str,
        (line, new): (&str, &str),
        is_an_edit: bool,
        cx: &mut VisualTestContext,
    ) {
        let point = self.kept().take(message).unwrap();
        let news = Arc::new(CheckpointNews::Taken(point));
        let taken = BusEvent::Checkpoint(self.session.id, news);
        feed(self.shell, cx, vec![taken]);
        self.says(TraceKind::Prompt, message, cx);
        self.says(TraceKind::Message, "I begin with the notes.", cx);
        let before = self.desk.repo.read(FILE);
        let at = before.lines().position(|known| known == line).unwrap() + 1;
        let after = before.replacen(&format!("{line}\n"), &format!("{line}\n{new}\n"), 1);
        self.desk.repo.write(FILE, &after);
        if is_an_edit {
            let edit = TracePayload::FileEdit {
                path: self.desk.repo.root.join(FILE).display().to_string(),
                added: 1,
                removed: 0,
                diff: format!("@@ -{at},1 +{at},2 @@\n {line}\n+{new}"),
            };
            let event = trace(&self.session, TraceKind::FileEdit, "Edit").with_payload(edit);
            self.tells(event.finished(), cx);
        }
        let check = TracePayload::Gate {
            check: "tests".to_owned(),
            command: "cargo test".to_owned(),
            status: GateStatus::Passed,
            output: String::new(),
            ended: None,
        };
        let event = trace(&self.session, TraceKind::GateCheck, "tests").with_payload(check);
        self.tells(event.finished(), cx);
        self.kept().mark(Moment::After).unwrap();
    }

    fn opens(&self, text: &str, cx: &mut VisualTestContext) {
        let view = self.desk.wait_for(cx, "the edit to show", |view| {
            let hunks = view.files.iter().flat_map(|file| &file.hunks);
            hunks
                .flat_map(|hunk| &hunk.lines)
                .any(|line| line.text == text)
        });
        let hunks = view.files.iter().flat_map(|file| &file.hunks);
        let (hunk, at) = hunks
            .filter_map(|hunk| {
                let at = hunk.lines.iter().position(|line| line.text == text)?;
                Some((hunk.old_start, at))
            })
            .next()
            .unwrap();
        click(ids::diff_line(FILE, hunk, at), cx);
        wait_until(cx, "the facts", |cx| sees(ids::WHY, cx));
    }
}

fn talk<'a>(desk: &'a Desk, shell: &'a Entity<Shell>, cx: &mut VisualTestContext) -> Talk<'a> {
    let session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    Talk {
        desk,
        shell,
        session,
    }
}

#[gpui_kit::test]
fn a_line_tells_the_message_the_words_and_the_checks_and_leads_into_the_chat(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let talk = talk(&desk, &shell, cx);
    talk.turn("Add a coupon", ("line 5", "a coupon"), true, cx);
    talk.turn("Tidy it", ("line 20", "from a formatter"), false, cx);

    talk.opens("a coupon", cx);
    assert!(sees(ids::WHY_ASKED, cx) && sees(ids::WHY_SAID, cx));
    assert!(sees(ids::WHY_CHECKED, cx));
    assert!(!sees(ids::WHY_NOTE, cx));
    click(ids::WHY_ASKED, cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(desk.session));
    });

    click(ids::COMMENT_CANCEL, cx);
    talk.opens("from a formatter", cx);
    assert!(sees(ids::WHY_NOTE, cx), "no edit is blamed for it");
    assert!(sees(ids::WHY_ASKED, cx), "the turn is known");
    assert!(!sees(ids::WHY_SAID, cx));
}

#[gpui_kit::test]
fn the_changes_are_told_by_messages_and_by_files_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let talk = talk(&desk, &shell, cx);
    talk.turn("Add a coupon", ("line 5", "a coupon"), true, cx);
    assert!(!sees(ids::WHY_SWITCH, cx), "one message needs no switch");
    talk.turn("Add a total", ("line 20", "a total"), true, cx);
    wait_until(cx, "the switch", |cx| sees(ids::WHY_SWITCH, cx));
    let sorts = |by_messages: bool, cx: &mut VisualTestContext| {
        let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
        panel.update(cx, |panel, cx| {
            panel.sorts_changes(desk.session, by_messages, cx);
        });
    };
    sorts(true, cx);
    wait_until(cx, "both groups", |cx| {
        sees(ids::why_group(0), cx) && sees(ids::why_group(1), cx)
    });
    assert!(!sees(ids::CHANGES_SCROLL, cx));
    sorts(false, cx);
    wait_until(cx, "the files", |cx| sees(ids::CHANGES_SCROLL, cx));
}
