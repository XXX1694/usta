use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, BusEvent, Project, SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_git::Met;
use ade_ui::cockpit::{Between, Cockpit, Collides, Collision};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::repo::{Repo, git, write};
use crate::support::{cockpit, feed, frame, later, open, session, trace, wait_until};

const THEME: &str = "lib/theme.dart";
const CART: &str = "lib/cart.dart";
const SOON: Duration = Duration::from_secs(5);
const A_FRAME: Duration = Duration::from_millis(16);

fn lines(marked: &[(usize, &str)]) -> String {
    let line = |at: usize| {
        let mark = marked.iter().find(|(known, _)| *known == at);
        mark.map_or(format!("line {at}\n"), |(_, words)| format!("{words}\n"))
    };
    (1..=60).map(line).collect()
}

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    _repo: Option<Repo>,
    project: Project,
    sessions: Vec<TaskSession>,
    cx: &'a mut VisualTestContext,
}

fn copy(repo: &Repo, name: &str) -> PathBuf {
    let path = repo.base.join(name);
    let place = path.to_str().unwrap();
    repo.git(&["worktree", "add", "--quiet", "-b", name, place]);
    path.canonicalize().unwrap()
}

fn stand<'a>(
    project: Project,
    sessions: Vec<TaskSession>,
    repo: Option<Repo>,
    cx: &'a mut TestAppContext,
) -> Desk<'a> {
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    let told = sessions
        .iter()
        .map(|it| BusEvent::Session(Arc::new(it.clone())));
    let project_told = BusEvent::Project(Arc::new(project.clone()));
    let events = std::iter::once(project_told).chain(told).collect();
    feed(&shell, cx, events);
    Desk {
        shell,
        cockpit,
        _repo: repo,
        project,
        sessions,
        cx,
    }
}

fn desk<'a>(names: &[&str], cx: &'a mut TestAppContext) -> Desk<'a> {
    let repo = Repo::new();
    repo.write(THEME, &lines(&[]));
    repo.commit_all("theme");
    let project = Project::new("harbor", &repo.root);
    let sessions = names.iter().map(|name| {
        let mut known = session(&project, name, AgentStatus::Working);
        known.project_root = copy(&repo, &format!("copy-{name}"));
        known
    });
    let sessions = sessions.collect();
    let desk = stand(project, sessions, Some(repo), cx);
    let known = desk.sessions.clone();
    wait_until(desk.cx, "every copy to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let is_read = |session: &TaskSession| cockpit.git_of(session).is_some();
            known.iter().all(is_read)
        })
    });
    desk
}

fn without_git<'a>(names: &[&str], cx: &'a mut TestAppContext) -> Desk<'a> {
    let project = Project::new("harbor", "/work/harbor");
    let sessions = names.iter().map(|name| {
        let mut known = session(&project, name, AgentStatus::Working);
        known.project_root = format!("/slots/{name}").into();
        known
    });
    let sessions = sessions.collect();
    stand(project, sessions, None, cx)
}

fn found(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> Vec<Collision> {
    cockpit.read_with(cx, |cockpit, _| cockpit.collisions())
}

fn places(collisions: &[Collision]) -> Vec<(String, u32)> {
    let files = collisions.iter().flat_map(|it| it.files.iter());
    files.map(|met| (met.path.clone(), met.places)).collect()
}

impl Desk<'_> {
    fn root(&self, at: usize) -> &Path {
        &self.sessions[at].project_root
    }

    fn id(&self, at: usize) -> SessionId {
        self.sessions[at].id
    }

    fn waits(&mut self, what: &str, done: impl Fn(&[Collision]) -> bool) -> Duration {
        let (begun, cockpit) = (Instant::now(), self.cockpit.clone());
        wait_until(self.cx, what, |cx| {
            later(cx);
            done(&found(&cockpit, cx))
        });
        begun.elapsed()
    }

    fn sees(&mut self, id: impl Into<gpui_kit::ElementId>) -> bool {
        let id = id.into();
        frame(self.cx);
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn lets_the_row_grow(&mut self) {
        frame(self.cx);
        later(self.cx);
        frame(self.cx);
    }

    fn told(&mut self) -> usize {
        found(&self.cockpit, self.cx).len()
    }

    fn shows(&mut self, files: &[(&str, u32)]) -> usize {
        let files = files.iter().map(|(path, places)| Met {
            path: (*path).to_owned(),
            places: *places,
        });
        let between = Between {
            roots: [self.root(0).to_owned(), self.root(1).to_owned()],
            files: files.collect(),
        };
        self.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.show_collisions(vec![between], cx);
        });
        self.told()
    }

    fn hears(&mut self, events: Vec<BusEvent>) {
        feed(&self.shell, self.cx, events);
    }
}

fn edit(session: &TaskSession, path: &Path) -> BusEvent {
    let path = path.to_str().unwrap().to_owned();
    let event: TraceEvent = trace(session, TraceKind::FileEdit, &path)
        .with_payload(TracePayload::FileEdit {
            path,
            added: 1,
            removed: 0,
            diff: String::new(),
        })
        .finished();
    BusEvent::Trace(Arc::new(event))
}

#[gpui_kit::test]
fn a_collision_is_seen_soon_after_the_second_edit_and_goes_when_it_is_taken_back(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(&["Pay", "Profile"], cx);
    let mine = lines(&[(5, "pay"), (40, "pay")]);
    write(desk.root(0), THEME, &mine);
    write(
        desk.root(1),
        THEME,
        &lines(&[(5, "profile"), (40, "profile")]),
    );
    let took = desk.waits("the collision", |all| !all.is_empty());
    assert!(took < SOON, "no tool told of these edits: {took:?}");
    let all = found(&desk.cockpit, desk.cx);
    assert_eq!(places(&all), [(THEME.to_owned(), 2)]);
    let both = all[0].both;
    assert_eq!(both, [desk.id(0), desk.id(1)]);
    assert!(desk.sees(ids::collision(both)));

    git(desk.root(1), &["checkout", "--quiet", "--", THEME]);
    let gone = desk.waits("the line to go", <[Collision]>::is_empty);
    assert!(gone < SOON, "{gone:?}");
}

#[gpui_kit::test]
fn what_is_merged_does_not_collide_any_more(cx: &mut TestAppContext) {
    let mut desk = desk(&["Pay", "Profile"], cx);
    let (pay, profile) = (desk.root(0).to_owned(), desk.root(1).to_owned());
    write(&pay, THEME, &lines(&[(5, "pay")]));
    write(&profile, THEME, &lines(&[(5, "profile")]));
    desk.waits("the collision", |all| !all.is_empty());

    git(&pay, &["commit", "--quiet", "-am", "Pay with a card"]);
    let branch = git(&pay, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(
        &desk.project.root,
        &["merge", "--quiet", "--ff-only", &branch],
    );
    write(&pay, "stir.txt", "something moves\n");
    std::fs::remove_file(pay.join("stir.txt")).unwrap();
    desk.waits("the merged one to be left out", <[Collision]>::is_empty);
}

#[gpui_kit::test]
fn other_places_of_one_file_stay_off_home_and_are_told_beside_the_file(cx: &mut TestAppContext) {
    let mut desk = desk(&["Pay", "Profile"], cx);
    write(desk.root(0), THEME, &lines(&[(5, "pay")]));
    write(desk.root(1), THEME, &lines(&[(50, "profile")]));
    let (cockpit, id) = (desk.cockpit.clone(), desk.id(0));
    wait_until(desk.cx, "the other to be known", |cx| {
        later(cx);
        cockpit.read_with(cx, |cockpit, _| cockpit.also_changes(id, THEME).is_some())
    });
    let (who, places) = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        let (who, places) = cockpit.also_changes(id, THEME).unwrap();
        (who.id, places)
    });
    assert_eq!((who, places), (desk.id(1), 0));
    assert_eq!(found(&desk.cockpit, desk.cx), []);
    assert!(!desk.sees(ids::collision([desk.id(0), desk.id(1)])));
    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.review_session(id, cx));
    assert!(desk.sees(ids::also_changes(THEME)));
    let fault = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.fault_of_sharing(id).is_some());
    assert!(!fault, "nothing stands in the way");
}

#[gpui_kit::test]
fn both_are_opened_and_warned_and_nothing_is_sent(cx: &mut TestAppContext) {
    let mut desk = desk(&["Pay", "Profile"], cx);
    write(desk.root(0), THEME, &lines(&[(5, "pay")]));
    write(desk.root(1), THEME, &lines(&[(5, "profile")]));
    desk.waits("the collision", |all| !all.is_empty());
    let both = found(&desk.cockpit, desk.cx)[0].both;
    desk.lets_the_row_grow();
    assert!(!desk.sees(ids::collision_warn(both)), "folded at first");
    desk.cx
        .update(|window, cx| window.click(ids::collision(both), cx));
    later(desk.cx);
    let is_open = desk.sees(ids::collision_file(both, THEME));
    let there = (desk.sees(ids::collision(both)), desk.told());
    assert!(is_open, "the row and the collisions: {there:?}");
    desk.cx
        .update(|window, cx| window.click(ids::collision_warn(both), cx));
    frame(desk.cx);
    let (front, beside) = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| (cockpit.selected(), cockpit.beside()));
    assert_eq!((front, beside), (Some(both[0]), Some(both[1])));
    let session = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.session().clone());
    let (written, kept) = session.read_with(desk.cx, |view, cx| {
        let written = view.composer().read(cx).value().to_string();
        (written, view.draft_of(both[1], cx).unwrap_or_default())
    });
    assert!(written.contains("“Profile”"), "{written}");
    assert!(written.contains("`lib/theme.dart` (1 place)"), "{written}");
    assert!(kept.contains("“Pay”"), "{kept}");
}

fn line_of(names: [&str; 2], cx: &mut TestAppContext) -> (Pixels, String) {
    let mut desk = without_git(&names, cx);
    desk.cx.simulate_resize(size(px(880.), px(640.)));
    assert_eq!(desk.shows(&[(THEME, 1)]), 1);
    desk.lets_the_row_grow();
    let both = found(&desk.cockpit, desk.cx)[0].both;
    desk.cx.update(|window, _| {
        let row = window.find(ids::collision(both));
        (row.bounds().size.height, row.label().unwrap().to_owned())
    })
}

#[gpui_kit::test]
fn two_long_names_take_a_second_line_and_stay_whole(cx: &mut TestAppContext) {
    let names = ["Uneven splits for shared", "Biometric unlock on sign-in"];
    let (height, said) = line_of(names, cx);
    assert_eq!(height, px(48.), "{said}");
    assert!(names.iter().all(|name| said.contains(name)), "{said}");
}

#[gpui_kit::test]
fn two_short_names_take_one_line(cx: &mut TestAppContext) {
    let (height, said) = line_of(["Pay", "Profile"], cx);
    assert_eq!(height, px(36.), "{said}");
}

#[gpui_kit::test]
fn what_was_put_away_comes_back_only_with_another_file(cx: &mut TestAppContext) {
    let mut desk = without_git(&["Pay", "Profile"], cx);
    assert_eq!(desk.shows(&[(THEME, 1)]), 1);
    let id = desk.id(0);
    let told = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        let fault = cockpit.fault_of_sharing(id).unwrap();
        (fault.headline(), fault.advice(), fault.answer())
    });
    let (headline, advice, answer) = told;
    assert_eq!(headline, "Will collide in theme.dart");
    assert_eq!(advice, "“Profile” changes the same lines.");
    assert_eq!(answer, Some("Open both"));
    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.dismiss_sharing(id, cx));
    assert_eq!(desk.told(), 0);
    assert_eq!(desk.shows(&[(THEME, 3)]), 0, "the same file");
    assert_eq!(desk.shows(&[(THEME, 3), ("lib/cart.dart", 1)]), 1);
}

#[gpui_kit::test]
fn two_at_work_in_one_folder_are_told_at_once(cx: &mut TestAppContext) {
    let mut desk = desk(&["Pay"], cx);
    let mut beside = session(&desk.project, "Profile", AgentStatus::Working);
    beside.project_root = desk.root(0).to_owned();
    desk.hears(vec![BusEvent::Session(Arc::new(beside.clone()))]);
    assert_eq!(found(&desk.cockpit, desk.cx), [], "nobody changed a thing");
    let pay = desk.sessions[0].clone();
    let theme = desk.root(0).join(THEME);
    write(desk.root(0), THEME, &lines(&[(5, "pay")]));
    desk.hears(vec![edit(&pay, &theme)]);
    let all = found(&desk.cockpit, desk.cx);
    assert_eq!(all.len(), 1);
    assert_eq!(
        (all[0].ground, all[0].files.len()),
        (Collides::OneFolder, 0)
    );
    desk.hears(vec![edit(&beside, &theme)]);
    desk.waits("the shared file", |all| {
        all.first().is_some_and(|it| it.files.len() == 1)
    });
    let cart = desk.root(0).join(CART);
    write(desk.root(0), CART, &lines(&[(5, "both")]));
    desk.hears(vec![edit(&pay, &cart), edit(&beside, &cart)]);
    desk.waits("a second shared file", |all| {
        all.first().is_some_and(|it| it.files.len() == 2)
    });
    write(desk.root(0), THEME, &lines(&[]));
    desk.hears(vec![edit(&pay, &theme)]);
    desk.waits("a file as it was is shared no longer", |all| {
        all.first()
            .is_some_and(|it| it.files.iter().map(|met| met.path.as_str()).eq([CART]))
    });
    beside.agent_status = AgentStatus::Done;
    desk.hears(vec![BusEvent::Session(Arc::new(beside))]);
    assert_eq!(found(&desk.cockpit, desk.cx), []);
}

#[gpui_kit::test]
fn six_sessions_in_one_file_do_not_fill_home(cx: &mut TestAppContext) {
    let names = ["Pay", "Profile", "Trips", "Search", "Sync", "Look"];
    let mut desk = desk(&names, cx);
    for (at, name) in names.iter().enumerate() {
        write(desk.root(at), THEME, &lines(&[(5, name)]));
    }
    let took = desk.waits("fifteen pairs", |all| all.len() == 15);
    assert!(took < SOON * 2, "{took:?}");
    let begun = Instant::now();
    let all = found(&desk.cockpit, desk.cx);
    let told = begun.elapsed();
    assert!(told < A_FRAME, "{told:?} for fifteen pairs");
    frame(desk.cx);
    later(desk.cx);
    let shown = all.iter().filter(|it| desk.sees(ids::collision(it.both)));
    assert_eq!(shown.count(), 2, "those that made room are gone");
    assert!(desk.sees(ids::home_more("collisions")));
}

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
