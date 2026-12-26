use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Project, Store, TaskSession, Tone, TraceKind, TracePayload, time,
};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::same_folder::passed;
use crate::support::repo::Repo;
use crate::support::{cockpit, feed, frame, open, session, trace, wait_until};

const MENU: &str = "menu.js";

struct Morning<'a> {
    shell: Entity<Shell>,
    view: Entity<Cockpit>,
    repo: Repo,
    raf: TaskSession,
    cocoa: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn morning(cx: &mut TestAppContext) -> Morning<'_> {
    let repo = Repo::new();
    repo.write(MENU, "espresso\nraf\n");
    repo.commit_all("Add raf");
    repo.write(MENU, "espresso\nraf\ncocoa\n");
    let project = Project::new("harbor", &repo.root);
    let [raf, cocoa] =
        ["Add raf", "Add cocoa"].map(|title| session(&project, title, AgentStatus::ReadyForReview));
    let store = Store::open_in_memory().unwrap();
    store.upsert_project(&project).unwrap();
    let edits = [
        (&raf, TimeDelta::minutes(-10)),
        (&cocoa, TimeDelta::seconds(5)),
    ];
    for (session, since) in edits {
        let at = time::now() + since;
        let edit = trace(session, TraceKind::FileEdit, "Edited menu.js");
        let edit = edit.with_payload(TracePayload::FileEdit {
            path: repo.root.join(MENU).to_str().unwrap().to_owned(),
            added: 1,
            removed: 0,
            diff: String::new(),
        });
        store.upsert_session(session).unwrap();
        store
            .upsert_trace_event(&edit.with_timestamps(at, Some(at)))
            .unwrap();
    }
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let view = cockpit(&shell, cx);
    view.update(cx, |view, cx| view.use_store(Arc::new(store), cx));
    let sessions = [&raf, &cocoa].map(|it| BusEvent::Session(Arc::new(it.clone())));
    let project = BusEvent::Project(Arc::new(project));
    feed(
        &shell,
        cx,
        std::iter::once(project).chain(sessions).collect(),
    );
    Morning {
        shell,
        view,
        repo,
        raf,
        cocoa,
        cx,
    }
}

fn may_be_read(session: &TaskSession, cx: &mut VisualTestContext) -> bool {
    let id = ids::home_review(session.id);
    cx.update(|window, _| window.try_find(id).is_some())
}

#[gpui_kit::test]
fn in_the_morning_home_leads_to_the_change_that_is_not_committed(cx: &mut TestAppContext) {
    let morning = morning(cx);
    let cocoa = morning.cocoa.clone();
    wait_until(morning.cx, "the change of the evening", |cx| {
        may_be_read(&cocoa, cx)
    });
    assert!(!may_be_read(&morning.raf, morning.cx), "it is committed");
}

#[gpui_kit::test]
fn what_a_person_saves_ages_the_change_beside_it_and_not_a_commit(cx: &mut TestAppContext) {
    let morning = morning(cx);
    let (view, cx) = (morning.view.clone(), morning.cx);
    wait_until(cx, "git to be read", |cx| {
        view.read_with(cx, |view, _| {
            let git = view.git_of(&morning.raf);
            git.is_some_and(|git| git.files.len() == 1)
        })
    });
    for _ in 0..4 {
        frame(cx);
    }
    let proofs = [&morning.raf, &morning.cocoa].map(|session| {
        let proof = passed(session, &morning.repo, MENU);
        BusEvent::Proof(Arc::new(proof))
    });
    feed(&morning.shell, cx, proofs.into());

    let file = morning.repo.root.join(MENU);
    view.update(cx, |view, cx| view.open_at(file.clone(), None, cx));
    let page = morning.shell.read_with(cx, |shell, _| shell.code().clone());
    wait_until(cx, "the file to be read", |cx| {
        page.read_with(cx, |page, cx| {
            page.front()
                .is_some_and(|front| front.read(cx).field().is_some())
        })
    });
    frame(cx);
    cx.simulate_input("mine ");
    cx.update(|window, cx| page.update(cx, |page, cx| page.save_by_key(window, cx)));
    wait_until(cx, "the text to be saved", |cx| {
        let is_saved = morning.repo.read(MENU).contains("mine ");
        is_saved && view.read_with(cx, |view, _| view.unsaved_files().is_empty())
    });
    let tone = |session: &TaskSession, cx: &mut VisualTestContext| {
        let evidence = view.read_with(cx, |view, _| view.evidence_of(session));
        evidence.map(|evidence| evidence.tone)
    };
    assert_eq!(
        tone(&morning.raf, cx),
        Some(Tone::Proven),
        "it is in a commit"
    );
    assert_eq!(tone(&morning.cocoa, cx), Some(Tone::Open), "it lies beside");
}
