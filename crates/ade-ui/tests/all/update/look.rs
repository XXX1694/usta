use super::*;

#[gpui_kit::test]
fn the_row_comes_once_and_a_hidden_sidebar_keeps_the_feather_in_sight(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    let kept = |cx: &mut VisualTestContext| cx.update(|_, cx| layout_memory::current(cx));
    assert_eq!(kept(cx).release_flown.as_deref(), Some("v0.3.0-beta.41"));
    assert!(shows(cx, ids::SIDEBAR_RELEASE), "the feather has landed");
    let height = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::SIDEBAR_RELEASE).bounds().size.height)
    };
    let stood = height(cx);
    passes(2, cx);
    assert_eq!(height(cx), stood, "then it rests");
    assert!(!shows(cx, ids::TITLE_RELEASE));

    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    passes(2, cx);
    assert_eq!(label(ids::TITLE_RELEASE, cx), "Usta 0.3, New version");
    click(ids::TITLE_RELEASE, cx);
    passes(2, cx);
    assert!(shows(cx, ids::SIDEBAR_RELEASE));
    assert_eq!(stand.begun(), 0);
}

#[gpui_kit::test]
fn the_window_folds_before_it_leaves_and_opens_once_in_the_new_version(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::SIDEBAR_RELEASE_ACT, cx);
    assert!(!shows(cx, ids::RELEASE_FRAME));
    click(ids::SIDEBAR_RELEASE_ACT, cx);
    assert_eq!(stand.begun(), 1);
    assert!(shows(cx, ids::RELEASE_FRAME));
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert!(kept.release_folds_at.is_some(), "the new one opens there");
}
