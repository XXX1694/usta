use std::fs;
use std::path::Path;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Project, Store, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_project::{MadeIn, NewDecision, decide, decisions};
use ade_ui::Shell;
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use ade_ui::project::knowledge::{Act, Fold, Line};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::keys::{bind, press};
use crate::support::settings::click;
use crate::support::{cockpit, feed, frame, open, open_session, session, trace};

const ANSWER: &str = "One cart per user. A guest cart is merged at sign-in.";

struct Harbor {
    folder: TempDir,
    project: Project,
    session: TaskSession,
    answer: TraceEvent,
    shell: Entity<Shell>,
}

fn harbor(cx: &mut TestAppContext) -> (Harbor, &mut VisualTestContext) {
    let folder = TempDir::new().unwrap();
    let project = Project::new("harbor", folder.path());
    let session = session(&project, "Carts", AgentStatus::Done);
    let answer = trace(&session, TraceKind::Message, ANSWER).with_payload(TracePayload::Text {
        text: ANSWER.to_owned(),
    });
    let (shell, cx) = open(cx, None);
    let events = vec![
        BusEvent::Project(project.clone().into()),
        BusEvent::Session(session.clone().into()),
        BusEvent::Trace(answer.clone().into()),
    ];
    feed(&shell, cx, events);
    let harbor = Harbor {
        folder,
        project,
        session,
        answer,
        shell,
    };
    (harbor, cx)
}

impl Harbor {
    fn root(&self) -> &Path {
        self.folder.path()
    }

    fn lines(&self, cx: &mut VisualTestContext) -> Vec<Line> {
        frame(cx);
        let view = self.shell.read_with(cx, |shell, _| shell.project().clone());
        view.read_with(cx, |view, _| view.knowledge_lines().to_vec())
    }

    fn opens_knowledge(&self, cx: &mut VisualTestContext) {
        let project = self.project.id;
        cockpit(&self.shell, cx).update(cx, |cockpit, cx| {
            cockpit.look_at_decisions(cx);
            cockpit.open_project(project, cx);
        });
        frame(cx);
        let view = self.shell.read_with(cx, |shell, _| shell.project().clone());
        view.update(cx, |view, cx| {
            view.show(ProjectTab::Kit, cx);
            view.unfold_knowledge(Fold::Decisions, cx);
        });
        frame(cx);
    }

    fn decided(&self, session: &str) -> NewDecision {
        NewDecision {
            title: "Одна корзина".to_owned(),
            what: "Гостевая корзина вливается при входе.".to_owned(),
            why: "Две теряли товары.".to_owned(),
            date: "2026-12-25".to_owned(),
            made_in: Some(MadeIn {
                session: session.to_owned(),
                event: self.answer.id.to_string(),
            }),
            replaces: None,
        }
    }
}

#[gpui_kit::test]
fn an_answer_is_kept_as_a_decision_and_its_mark_stays(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    open_session(&harbor.shell, cx, harbor.session.id);
    let view = harbor
        .shell
        .read_with(cx, |shell, _| shell.session().clone());
    let event = harbor.answer.id;
    view.update_in(cx, |view, window, cx| view.keep_decision(event, window, cx));
    frame(cx);
    cx.update(|window, cx| {
        window.click(ids::DECISION_WHY, cx);
        window.input("two carts lost items", cx);
    });
    frame(cx);
    click(ids::DECISION_SAVE, cx);
    frame(cx);
    let kept = decisions(harbor.root()).remove(0);
    assert_eq!(kept.title, "One cart per user");
    assert_eq!(kept.what, ANSWER);
    assert_eq!(kept.why.as_deref(), Some("two carts lost items"));
    let made_in = kept.made_in.unwrap();
    assert_eq!(made_in.session, harbor.session.id.to_string());
    assert_eq!(made_in.event, event.to_string());
    cx.update(|window, _| {
        assert!(
            window.try_find(ids::DECISION_SAVE).is_none(),
            "the form went"
        );
    });
    let is_marked =
        cockpit(&harbor.shell, cx).read_with(cx, |cockpit, _| cockpit.decided_at(event).is_some());
    assert!(is_marked);
}

#[gpui_kit::test]
fn a_decision_is_found_by_a_russian_word_and_leads_to_its_place(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    let new = harbor.decided(&harbor.session.id.to_string());
    decide(harbor.root(), &new).unwrap();
    let cockpit = cockpit(&harbor.shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.look_at_decisions(cx));
    frame(cx);
    bind(&harbor.shell, cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("гостевая", cx));
    frame(cx);
    press(cx, "enter");
    frame(cx);
    let lines = harbor.lines(cx);
    let place = lines.iter().find(|line| matches!(line.act, Act::Place(..)));
    let place = place.expect("the decision is unfolded").clone();
    assert_eq!(place.name, "Where it was made");
    let rule = lines
        .iter()
        .find(|line| matches!(line.act, Act::AddRule(_)));
    let rule = ids::knowledge_row(&rule.unwrap().id);
    cx.update(|window, _| {
        let page = window.find(ids::PROJECT_SCROLL).bounds();
        let row = window.find(rule).bounds();
        assert!(
            row.bottom() <= page.bottom(),
            "all of it is in sight: {row:?} {page:?}"
        );
    });
    let is_unfolded = |cx: &mut VisualTestContext| {
        let lines = harbor.lines(cx);
        lines.iter().any(|line| line.is_long)
    };
    press(cx, "enter");
    assert!(!is_unfolded(cx), "Enter folds once");
    press(cx, "enter");
    assert!(is_unfolded(cx), "and unfolds once");
    click(ids::knowledge_row(&place.id), cx);
    frame(cx);
    let shown = cockpit.read_with(cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(shown, Some(harbor.session.id), "the chat it came from");
}

#[gpui_kit::test]
fn a_talk_that_only_the_store_remembers_is_still_a_place(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    let old = session(&harbor.project, "Long ago", AgentStatus::Done);
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.upsert_session(&old).unwrap();
    let new = harbor.decided(&old.id.to_string());
    decide(harbor.root(), &new).unwrap();
    let cockpit = cockpit(&harbor.shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    harbor.opens_knowledge(cx);
    let row = harbor.lines(cx);
    let row = row.iter().find(|line| line.name == new.title).unwrap();
    click(ids::knowledge_row(&row.id), cx);
    let lines = harbor.lines(cx);
    assert!(lines.iter().any(|line| matches!(line.act, Act::Place(..))));
}

#[gpui_kit::test]
fn a_decision_outlives_its_conversation(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    let new = harbor.decided("6020c294-1a2b-4c3d-8e9f-001122334455");
    let file = decide(harbor.root(), &new).unwrap().file;
    harbor.opens_knowledge(cx);
    let lines = harbor.lines(cx);
    let row = lines.iter().find(|line| line.name == new.title).unwrap();
    click(ids::knowledge_row(&row.id), cx);
    let lines = harbor.lines(cx);
    let told: Vec<&str> = lines.iter().map(|line| line.name.as_str()).collect();
    assert!(told.contains(&"The conversation is not on this Mac"));
    assert!(told.contains(&new.what.as_str()));
    let said: Vec<&Line> = lines.iter().filter(|line| line.is_said).collect();
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].name, new.what, "the decision itself is bright");

    let rule = lines
        .iter()
        .find(|line| matches!(line.act, Act::AddRule(_)));
    click(ids::knowledge_row(&rule.unwrap().id), cx);
    frame(cx);
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    let name = file.file_name().unwrap().to_string_lossy();
    let rules = fs::read_to_string(harbor.root().join("CLAUDE.md")).unwrap();
    assert_eq!(rules, format!("- Одна корзина (.ade/decisions/{name})\n"));
}

#[gpui_kit::test]
fn the_mark_of_a_decision_takes_no_room_in_the_chat(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    open_session(&harbor.shell, cx, harbor.session.id);
    let mark = ids::decision_mark(harbor.answer.id);
    cx.update(|window, cx| {
        assert!(window.try_find(mark.clone()).is_none(), "nobody points");
        window.hover(ids::timeline_event(harbor.answer.id), cx);
    });
    frame(cx);
    cx.update(|window, _| {
        let mark = window.find(mark);
        assert!(mark.visible(), "the pointer is on the answer");
        let mark = mark.bounds();
        let text = window.find(ids::timeline_event(harbor.answer.id)).bounds();
        assert!(mark.size.height <= text.size.height, "{mark:?} {text:?}");
        assert!(mark.top() >= text.top() && mark.bottom() <= text.bottom());
        assert!(mark.right() <= text.left(), "it stands in the margin");
    });
}

#[gpui_kit::test]
fn what_can_be_done_with_a_decision_stands_in_one_row_under_its_words(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    let new = harbor.decided("6020c294-1a2b-4c3d-8e9f-001122334455");
    decide(harbor.root(), &new).unwrap();
    let cockpit = cockpit(&harbor.shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.look_at_decisions(cx));
    frame(cx);
    bind(&harbor.shell, cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("гостевая", cx));
    frame(cx);
    press(cx, "enter");
    frame(cx);
    let lines = harbor.lines(cx);
    let words: Vec<_> = lines.iter().filter(|line| line.is_a_word).collect();
    assert!(matches!(words[0].act, Act::Open(_)) && matches!(words[1].act, Act::AddRule(_)));
    let said = lines.iter().rfind(|line| line.is_long).unwrap();
    cx.update(|window, _| {
        let place = |line: &Line| window.find(ids::knowledge_row(&line.id)).bounds();
        let (said, file, rule) = (place(said), place(words[0]), place(words[1]));
        assert!(said.bottom() <= file.top(), "{said:?} {file:?}");
        assert_eq!(file.top(), rule.top());
        assert!(file.right() <= rule.left(), "{file:?} {rule:?}");
        for line in lines.iter().filter(|line| line.is_open.is_some()) {
            let entry = window.find(ids::knowledge_entry(&line.id)).bounds();
            let row = place(line);
            assert!(row.bottom() <= entry.bottom(), "the ring is whole");
        }
    });
    press(cx, "down");
    press(cx, "right");
    press(cx, "enter");
    frame(cx);
    cx.update(|window, _| {
        let saves = window.try_find(ids::KNOWLEDGE_SAVE).is_some();
        assert!(saves, "past the words and on to the rule");
    });
}

#[gpui_kit::test]
fn what_a_decision_replaces_stands_in_the_lane_of_the_fields(cx: &mut TestAppContext) {
    let (harbor, cx) = harbor(cx);
    let of_another_day = NewDecision {
        made_in: None,
        ..harbor.decided("")
    };
    decide(harbor.root(), &of_another_day).unwrap();
    let cockpit = cockpit(&harbor.shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.look_at_decisions(cx));
    open_session(&harbor.shell, cx, harbor.session.id);
    let view = harbor
        .shell
        .read_with(cx, |shell, _| shell.session().clone());
    let event = harbor.answer.id;
    view.update_in(cx, |view, window, cx| view.keep_decision(event, window, cx));
    frame(cx);
    cx.update(|window, _| {
        let replaces = window.find(ids::DECISION_REPLACES).bounds();
        let save = window.find(ids::DECISION_SAVE).bounds();
        let what = window.find(ids::DECISION_WHAT).bounds();
        assert!(replaces.left() <= what.left(), "{replaces:?} {what:?}");
        assert!(save.left() < what.left(), "{save:?} {what:?}");
    });
}
