use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, Ended, GateStatus, Project, Proof, ProvenChange, TaskSession, Tone,
    TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::cockpit::{Cockpit, GitAction, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};

use crate::support::repo::Repo;
use crate::support::wakeups::live_for;
use crate::support::{cockpit, feed, frame, open, open_session, session, trace, wait_until};

const MENU: &str = "menu.js";
const UNFOLDED: Duration = Duration::from_millis(600);

struct Desk<'a> {
    shell: Entity<Shell>,
    view: Entity<Cockpit>,
    repo: Repo,
    project: Project,
    sessions: [TaskSession; 2],
    cx: &'a mut VisualTestContext,
}

pub fn passed(session: &TaskSession, repo: &Repo, file: &str) -> Proof {
    let mut proof = Proof::begins(session.id, "Add raf", time::now());
    proof.changes.push(ProvenChange {
        path: file.to_owned(),
        added: 1,
        removed: 0,
    });
    let passed = trace(session, TraceKind::GateCheck, "tests").with_payload(TracePayload::Gate {
        check: "tests".to_owned(),
        command: "npm test".to_owned(),
        status: GateStatus::Passed,
        output: String::new(),
        ended: Some(Ended::Passed),
    });
    proof.hear(&passed.finished());
    proof.head = Some(repo.git(&["rev-parse", "HEAD"]).trim().to_owned());
    proof
}

fn label(cx: &mut VisualTestContext, id: &'static str) -> Option<String> {
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

fn proof_over_the_files(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx);
    let heading = label(cx, ids::CHANGES_REVIEW);
    assert_eq!(heading.as_deref(), Some("Ready to commit"));
    label(cx, ids::CHANGES_PROOF)
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let repo = Repo::new();
    repo.write(MENU, "espresso\nlatte\n");
    repo.commit_all("The first page");
    let project = Project::new("harbor", &repo.root);
    let sessions = ["Add raf", "Raise the latte"]
        .map(|title| session(&project, title, AgentStatus::ReadyForReview));
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let view = cockpit(&shell, cx);
    let told = sessions.clone().map(|it| BusEvent::Session(Arc::new(it)));
    let project_told = BusEvent::Project(Arc::new(project.clone()));
    feed(
        &shell,
        cx,
        std::iter::once(project_told).chain(told).collect(),
    );
    let mut desk = Desk {
        shell,
        view,
        repo,
        project,
        sessions,
        cx,
    };
    desk.sees_files(0);
    desk
}

impl Desk<'_> {
    fn sees_files(&mut self, count: usize) {
        let (view, id) = (self.view.clone(), self.sessions[0].id);
        wait_until(self.cx, "git to be read", |cx| {
            view.read_with(cx, |view, _| {
                let session = view.state().session(id).unwrap();
                let git = view.git_of(session);
                git.is_some_and(|git| git.files.len() == count)
            })
        });
        frame(self.cx);
    }

    fn edits(&mut self, who: usize, text: &str) {
        self.repo.write(MENU, text);
        let path = self.repo.root.join(MENU);
        let edit: TraceEvent = trace(&self.sessions[who], TraceKind::FileEdit, "Edited menu.js")
            .with_payload(TracePayload::FileEdit {
                path: path.to_str().unwrap().to_owned(),
                added: 1,
                removed: 0,
                diff: String::new(),
            });
        let told = BusEvent::Trace(Arc::new(edit.finished()));
        feed(&self.shell, self.cx, vec![told]);
        self.sees_files(1);
    }

    fn is_mixed(&mut self, who: usize) -> bool {
        let id = self.sessions[who].id;
        self.view
            .read_with(self.cx, |view, _| view.fault_of_sharing(id).is_some())
    }

    fn checks(&mut self, who: usize) -> Proof {
        let proof = passed(&self.sessions[who], &self.repo, MENU);
        let told = BusEvent::Proof(Arc::new(proof.clone()));
        feed(&self.shell, self.cx, vec![told]);
        proof
    }

    fn opens_the_changes(&mut self, who: usize) {
        open_session(&self.shell, self.cx, self.sessions[who].id);
        self.view
            .update(self.cx, |view, cx| view.show_panel(PanelTab::Changes, cx));
        live_for(UNFOLDED, self.cx);
    }

    fn commits_from_the_panel(&mut self, message: &str) {
        let (view, id) = (self.view.clone(), self.sessions[0].id);
        self.view.update(self.cx, |view, cx| {
            assert!(view.git_act(id, GitAction::Commit(message.to_owned()), cx));
        });
        wait_until(self.cx, "the commit", |cx| {
            view.read_with(cx, |view, _| {
                let git = view.git_of(view.state().session(id).unwrap());
                let newest = git.and_then(|git| git.made.first());
                newest.is_some_and(|made| made.subject == message)
            })
        });
        live_for(UNFOLDED, self.cx);
    }

    fn hands_in_and_goes_on_by_hand(&mut self) {
        self.edits(0, "espresso\nlatte\nraf\n");
        self.checks(0);
        self.opens_the_changes(0);
        self.commits_from_the_panel("Add raf");
        let told = label(self.cx, ids::CHANGES_PROOF);
        assert_eq!(told.as_deref(), Some("Tests passed."));
        self.repo.write(MENU, "espresso\nlatte\nraf by hand\n");
        self.sees_files(1);
        self.commits_from_the_panel("Raise the raf by hand");
    }

    fn neighbour(&mut self) -> Option<String> {
        self.view.read_with(self.cx, |view, _| {
            view.agent_in(self.project.id).map(|it| it.title.clone())
        })
    }
}

#[gpui_kit::test]
fn who_has_finished_and_committed_mixes_with_nobody(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(0, "espresso\nlatte\nraf\n");
    desk.repo.commit_all("Add raf");
    desk.sees_files(0);
    desk.edits(1, "espresso\nlatte 1500\nraf\n");
    assert!(!desk.is_mixed(0) && !desk.is_mixed(1), "raf is committed");
    assert_eq!(desk.neighbour(), None, "nobody works there now");

    let mut works = desk.sessions[1].clone();
    works.agent_status = AgentStatus::Working;
    works.touch();
    let told = BusEvent::Session(Arc::new(works));
    feed(&desk.shell, desk.cx, vec![told]);
    assert_eq!(desk.neighbour().as_deref(), Some("Raise the latte"));
}

#[gpui_kit::test]
fn two_changes_of_one_file_that_wait_for_a_commit_are_mixed(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(0, "espresso\nlatte\nraf\n");
    desk.edits(1, "espresso\nlatte 1500\nraf\n");
    assert!(desk.is_mixed(0) && desk.is_mixed(1));
}

#[gpui_kit::test]
fn what_came_after_the_commit_is_not_said_to_be_checked(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(0, "espresso\nlatte\nraf\n");
    desk.checks(0);
    desk.opens_the_changes(0);
    let own = proof_over_the_files(desk.cx);
    assert!(own.is_some_and(|line| line.starts_with("Tests passed")));

    desk.repo.commit_all("Add raf");
    desk.sees_files(0);
    desk.repo.write(MENU, "espresso\nlatte\nraf by hand\n");
    desk.sees_files(1);
    live_for(UNFOLDED, desk.cx);
    assert_eq!(proof_over_the_files(desk.cx), None, "nobody checked it");

    let id = desk.sessions[0].id;
    let of_the_session = desk.view.read_with(desk.cx, |view, _| {
        view.evidence_of(view.state().session(id).unwrap())
    });
    let of_the_session = of_the_session.unwrap();
    assert_eq!(of_the_session.tone, Tone::Proven, "its own work is checked");
    assert_eq!(of_the_session.line, "Tests passed.");
}

#[gpui_kit::test]
fn a_commit_of_a_person_takes_no_word_from_the_session(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.hands_in_and_goes_on_by_hand();
    assert!(label(desk.cx, ids::CHANGES_REVIEW).is_some());
    assert_eq!(
        label(desk.cx, ids::CHANGES_PROOF),
        None,
        "nobody checked it"
    );
}

#[gpui_kit::test]
fn the_word_about_the_tests_stands_at_the_commit_of_the_session(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.repo.git(&["switch", "--quiet", "-c", "raf"]);
    desk.hands_in_and_goes_on_by_hand();
    let short = |at: &str, desk: &Desk<'_>| {
        let hash = desk.repo.git(&["rev-parse", at]);
        hash[..7].to_owned()
    };
    let (by_hand, own) = (short("HEAD", &desk), short("HEAD~1", &desk));
    let tops = desk.cx.update(|window, _| {
        let top = |id: ElementId| window.find(id).bounds().top();
        [
            top(ids::commit_made(&by_hand)),
            top(ids::CHANGES_PROOF.into()),
            top(ids::commit_made(&own)),
        ]
    });
    assert!(tops.is_sorted(), "{tops:?}");
}

fn keeps(home: &Path, proof: &Proof) {
    let pages = home.join("proofs").join(proof.session_id.to_string());
    fs::create_dir_all(&pages).unwrap();
    let page = serde_json::to_vec(proof).unwrap();
    fs::write(pages.join("20270101T000000000.json"), page).unwrap();
}

#[gpui_kit::test]
fn who_changes_files_by_commands_only_does_not_vouch_for_what_came_after(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let mut desk = desk(cx);
    let place = home.path().to_path_buf();
    desk.view
        .update(desk.cx, |view, cx| view.use_home(place, cx));
    desk.repo.write(MENU, "espresso\nlatte\nraf\n");
    desk.sees_files(1);
    let proof = desk.checks(0);
    keeps(home.path(), &proof);
    desk.opens_the_changes(0);
    assert!(proof_over_the_files(desk.cx).is_some());

    desk.repo.commit_all("Add raf");
    desk.sees_files(0);
    desk.repo.write(MENU, "espresso\nlatte\nraf by hand\n");
    desk.sees_files(1);
    live_for(UNFOLDED, desk.cx);
    wait_until(
        desk.cx,
        "the proof to be known as one of its commit",
        |cx| proof_over_the_files(cx).is_none(),
    );
}

#[gpui_kit::test]
fn over_a_text_that_is_not_saved_nothing_is_said_to_be_checked(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(0, "espresso\nlatte\nraf\n");
    desk.checks(0);
    desk.opens_the_changes(0);
    assert!(proof_over_the_files(desk.cx).is_some());

    let file = desk.repo.root.join(MENU);
    desk.view
        .update(desk.cx, |view, cx| view.open_at(file, None, cx));
    let page = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.code().clone());
    wait_until(desk.cx, "the file to be read", |cx| {
        page.read_with(cx, |page, cx| {
            page.front()
                .is_some_and(|front| front.read(cx).field().is_some())
        })
    });
    frame(desk.cx);
    desk.cx.simulate_input("mine ");
    desk.view
        .update(desk.cx, |view, cx| view.show_panel(PanelTab::Changes, cx));
    live_for(UNFOLDED, desk.cx);
    assert_eq!(proof_over_the_files(desk.cx), None);
}
