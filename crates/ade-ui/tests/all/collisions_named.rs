use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, TaskSession};
use gpui_kit::TestAppContext;

use crate::collisions::{Desk, THEME, copy, edit, found, lines, stand};
use crate::support::repo::{Repo, git, write};
use crate::support::{session, wait_until};

#[gpui_kit::test]
fn a_collision_names_the_session_whose_change_is_not_committed(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write(THEME, &lines(&[]));
    repo.commit_all("theme");
    let project = Project::new("harbor", &repo.root);
    let [raf, cocoa, mut cappuccino] = ["Raf", "Cocoa", "Cappuccino"]
        .map(|name| session(&project, name, AgentStatus::ReadyForReview));
    cappuccino.project_root = copy(&repo, "copy-cappuccino");
    let sessions = vec![raf.clone(), cocoa.clone(), cappuccino.clone()];
    let mut desk = stand(project, sessions, Some(repo), cx);
    let has = |desk: &mut Desk<'_>, files: usize| {
        let (cockpit, session) = (desk.cockpit.clone(), raf.clone());
        wait_until(desk.cx, "git to be read", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                let git = cockpit.git_of(&session);
                git.is_some_and(|git| git.files.len() == files)
            })
        });
    };
    let theme = raf.project_root.join(THEME);
    has(&mut desk, 0);
    write(&raf.project_root, THEME, &lines(&[(5, "raf")]));
    desk.hears(vec![edit(&raf, &theme)]);
    has(&mut desk, 1);
    git(&raf.project_root, &["commit", "--quiet", "-am", "Raf"]);
    has(&mut desk, 0);
    write(
        &raf.project_root,
        THEME,
        &lines(&[(5, "raf"), (30, "cocoa")]),
    );
    desk.hears(vec![edit(&cocoa, &theme)]);
    write(
        &cappuccino.project_root,
        THEME,
        &lines(&[(30, "cappuccino")]),
    );
    desk.waits("the collision", |all| !all.is_empty());
    let mut heard_last = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        let known = cockpit.state().session(raf.id).unwrap();
        TaskSession::clone(known)
    });
    heard_last.updated_at += chrono::TimeDelta::minutes(5);
    desk.hears(vec![BusEvent::Session(Arc::new(heard_last))]);
    let both = found(&desk.cockpit, desk.cx)[0].both;
    assert_eq!(both, [cocoa.id, cappuccino.id], "raf is committed");
}

#[gpui_kit::test]
fn two_committed_in_one_folder_name_the_later_one_whoever_was_heard_last(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write(THEME, &lines(&[]));
    repo.commit_all("theme");
    let project = Project::new("harbor", &repo.root);
    let [cocoa, raf, mut americano] = ["Cocoa", "Raf", "Americano"]
        .map(|name| session(&project, name, AgentStatus::ReadyForReview));
    assert!(cocoa.created_at <= raf.created_at, "Cocoa began first");
    let folder = raf.project_root.clone();
    let theme = folder.join(THEME);
    write(&folder, THEME, &lines(&[(5, "raf")]));
    git(&folder, &["commit", "--quiet", "-am", "Raf"]);
    americano.project_root = copy(&repo, "copy-americano");
    let sessions = vec![raf.clone(), cocoa.clone(), americano.clone()];
    let mut desk = stand(project, sessions, Some(repo), cx);
    let has = |desk: &mut Desk<'_>, files: usize| {
        let (cockpit, session) = (desk.cockpit.clone(), raf.clone());
        wait_until(desk.cx, "git to be read", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                let git = cockpit.git_of(&session);
                git.is_some_and(|git| git.files.len() == files)
            })
        });
    };
    has(&mut desk, 0);
    desk.hears(vec![edit(&raf, &theme)]);
    write(&folder, THEME, &lines(&[(5, "raf"), (30, "cocoa")]));
    desk.hears(vec![edit(&cocoa, &theme)]);
    has(&mut desk, 1);
    git(&folder, &["commit", "--quiet", "-am", "Cocoa"]);
    has(&mut desk, 0);
    write(
        &americano.project_root,
        THEME,
        &lines(&[(5, "raf"), (30, "americano")]),
    );
    desk.waits("the collision", |all| !all.is_empty());
    let named = |desk: &mut Desk<'_>| found(&desk.cockpit, desk.cx)[0].both;
    assert_eq!(named(&mut desk), [cocoa.id, americano.id]);
    for heard in [&raf, &cocoa, &raf] {
        let mut heard_last = desk.cockpit.read_with(desk.cx, |cockpit, _| {
            let known = cockpit.state().session(heard.id).unwrap();
            TaskSession::clone(known)
        });
        heard_last.updated_at += chrono::TimeDelta::minutes(5);
        desk.hears(vec![BusEvent::Session(Arc::new(heard_last))]);
        let both = named(&mut desk);
        assert_eq!(both, [cocoa.id, americano.id], "the branch has Raf");
    }
}
