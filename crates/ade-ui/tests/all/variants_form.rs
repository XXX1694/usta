use std::sync::Arc;

use ade_core::{Begins, GroupState, Project, QueueDo, Store, VariantGroup};
use ade_ui::ids;
use ade_ui::new_session::{self, NewSessionForm};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

use crate::support::keys::bind;
use crate::support::pointer::{bounds, click_on};
use crate::support::repo::Repo;
use crate::support::stored::{Stand, stand_at_a_host};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{frame, wait_until};

const TASK: &str = "Uneven splits";

struct Form {
    stand: Stand,
    repo: Repo,
    form: Entity<NewSessionForm>,
}

fn form(cx: &mut TestAppContext) -> (Form, &mut VisualTestContext) {
    let repo = Repo::new();
    let (stand, cx) = stand_at_a_host(cx);
    let shop = Project::new("shop", &repo.root);
    Store::open(&stand.file())
        .unwrap()
        .upsert_project(&shop)
        .unwrap();
    bind(&stand.shell, cx);
    stand.opens(cx);
    let host = Arc::clone(stand.host.as_ref().unwrap());
    let cockpit = stand.cockpit.clone();
    wait_until(cx, "the project to be shown", |cx| {
        cockpit.read_with(cx, |it, _| it.state().projects().len() == 1)
    });
    let worktrees = stand.folder.path().join("worktrees");
    cockpit.update(cx, |it, cx| {
        it.use_worktrees(Some(worktrees));
        it.queue_lives_at(host, cx);
        it.tells_the_queue(QueueDo::Pause, cx);
        it.review_worktrees(shop.id, false, cx);
    });
    wait_until(cx, "the repository to be known", |cx| {
        cockpit.read_with(cx, |it, _| {
            let known = it.worktrees(shop.id);
            it.state().queue().rules().paused && known.is_some_and(|known| known.has_commits)
        })
    });
    let form = cx.update(|window, cx| {
        cx.new(|cx| NewSessionForm::new(cockpit.clone(), Some(shop.id), window, cx))
    });
    cx.update(|window, cx| {
        new_session::show(form.clone(), window, cx);
    });
    frame(cx);
    cx.simulate_input(TASK);
    frame(cx);
    (Form { stand, repo, form }, cx)
}

fn click(cx: &mut VisualTestContext, id: impl Into<gpui_kit::ElementId>) {
    let at = bounds(cx, id).expect("it stands in the form").center();
    click_on(cx, at);
    pass(UNTIL_IT_STANDS, cx);
}

fn label(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn groups(form: &Form, cx: &mut VisualTestContext) -> Vec<Arc<VariantGroup>> {
    let cockpit = form.stand.cockpit.clone();
    cockpit.read_with(cx, |it, _| it.state().ways().groups().to_vec())
}

#[gpui_kit::test]
fn a_task_is_tried_in_three_ways_from_the_form(cx: &mut TestAppContext) {
    let (form, cx) = form(cx);
    click(cx, ids::TRY_SEVERAL);
    assert_eq!(label(cx, ids::NEW_SESSION_START), "Start 2 variants");
    click(cx, ids::VARIANTS_ADD);
    assert_eq!(label(cx, ids::NEW_SESSION_START), "Start 3 variants");
    cx.simulate_input("Keep the names");
    frame(cx);
    wait_until(cx, "what it takes to be known", |cx| {
        bounds(cx, ids::VARIANTS_FORECAST).is_some()
    });
    form.form.update_in(cx, |it, window, cx| {
        it.start_all(Begins::InLine, window, cx);
    });
    wait_until(cx, "the group to come back", |cx| {
        !groups(&form, cx).is_empty()
    });
    let group = groups(&form, cx).remove(0);
    assert_eq!((group.text.as_str(), group.begins), (TASK, Begins::InLine));
    let hints: Vec<&str> = group.variants.iter().map(|it| it.hint.as_str()).collect();
    assert_eq!(hints, ["", "", "Keep the names"]);
    assert_eq!(group.base, form.repo.git(&["rev-parse", "HEAD"]));
    assert_eq!(group.state, GroupState::Running);
    assert!(group.expects.is_some(), "what was thought is kept");
    wait_until(cx, "the form to close", |cx| {
        !cx.update(|window, cx| window.has_active_dialog(cx))
    });
}

#[gpui_kit::test]
fn what_is_not_committed_is_told_before_the_start(cx: &mut TestAppContext) {
    let (form, cx) = form(cx);
    form.repo.write("a.txt", "a\n");
    form.repo.write("b.txt", "b\n");
    click(cx, ids::TRY_SEVERAL);
    wait_until(cx, "the word about the files", |cx| {
        bounds(cx, ids::VARIANTS_IN_THE_WAY).is_some()
    });
    let can_start = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::NEW_SESSION_START).disabled() != Some(true))
    };
    assert!(!can_start(cx));
    click(cx, ids::VARIANTS_WITHOUT_THEM);
    assert!(can_start(cx));
    assert!(bounds(cx, ids::VARIANTS_IN_THE_WAY).is_none());
}

#[gpui_kit::test]
fn the_last_variant_left_makes_the_form_usual_again(cx: &mut TestAppContext) {
    let (_form, cx) = form(cx);
    click(cx, ids::TRY_SEVERAL);
    click(cx, ids::variant_out(2));
    assert_eq!(label(cx, ids::NEW_SESSION_START), "Start");
    assert!(bounds(cx, ids::variant_line(1)).is_none());
    assert!(
        bounds(cx, ids::TRY_SEVERAL).is_some(),
        "and may begin again"
    );
}
