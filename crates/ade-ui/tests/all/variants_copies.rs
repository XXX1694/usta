use std::sync::Arc;

use ade_core::{BusEvent, Folder, Kept, QueueStep, time};
use ade_git::{CommitId, Pool, Wanted};
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;

use crate::support::settings::click;
use crate::support::tried::Tried;
use crate::support::yard::desk;
use crate::support::{feed, frame, open, wait_until};

fn copies_of(tried: &Tried, desk: &crate::support::yard::Desk) {
    let pool = Pool::new(&desk.repo.root, &desk.pool(), 12).unwrap();
    let head = desk.repo.git(&["rev-parse", "HEAD"]);
    let wanted = tried.group.variants.iter().map(|variant| Wanted {
        holder: variant.session.to_string(),
        branch: format!("task/{}", variant.no),
    });
    let wanted: Vec<Wanted> = wanted.collect();
    let start = CommitId::parse(&head).unwrap();
    pool.acquire_together(&wanted, &start, &[]).unwrap();
}

#[gpui_kit::test]
fn copies_of_the_variants_not_taken_leave_the_person_theirs_and_may_go_at_once(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let mut tried = Tried::so_many(3);
    tried.goes(&[QueueStep::Done; 3]).is_judged();
    tried.group.project_id = desk.project;
    copies_of(&tried, &desk);
    tried.group.takes(Some(1), time::now());
    for variant in &mut tried.group.variants[1..] {
        variant.folder = Folder::Here;
        variant.kept = Some(Kept {
            point: "1".to_owned(),
            print: "tree".to_owned(),
            left_out: Vec::new(),
            branch: Some(format!("task/{}", variant.no)),
            made_its_branch: true,
            head: None,
            leaves_at: time::now(),
        });
    }
    feed(
        &shell,
        cx,
        vec![BusEvent::Variants(Arc::new(tried.group.clone()))],
    );
    assert!(desk.start("usta/mine", cx), "three copies lie there");
    let (_, slot) = desk.started(None, cx);
    assert!(slot.is_dir());

    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    let id = tried.group.id;
    wait_until(cx, "the copies to be listed", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::variants_let_go(id, 2)).is_some())
    });
    cx.update(|window, _| {
        assert!(window.try_find(ids::variants_let_go(id, 3)).is_some());
        assert!(window.try_find(ids::variants_let_go(id, 1)).is_none());
        assert!(window.try_find(ids::variants_kept(id, 2)).is_none());
    });
    click(ids::variants_let_go(id, 2), cx);
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}
