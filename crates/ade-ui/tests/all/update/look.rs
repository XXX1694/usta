use super::*;

#[gpui_kit::test]
fn the_feather_falls_into_its_cell_once_and_then_rests(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    let kept = |cx: &mut VisualTestContext| cx.update(|_, cx| layout_memory::current(cx));
    assert_eq!(kept(cx).release_flown.as_deref(), Some("v0.3.0-beta.41"));
    passes(2, cx);
    assert!(offers(cx), "the feather has landed");
    let width = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::BAR_VERSION).bounds().size.width)
    };
    let stood = width(cx);
    passes(2, cx);
    assert_eq!(width(cx), stood, "then it rests");
    assert_eq!(stand.begun(), 0);
}

#[gpui_kit::test]
fn a_hidden_bar_leaves_a_feather_on_the_door_of_home(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let _stand = Stand::with(Way::Itself, cx);
    passes(2, cx);
    assert!(
        offers(cx) && !shows(cx, ids::STRIP_NEWER),
        "one sign: the bar has it"
    );
    cx.update(|_, cx| ade_ui::bar::shows(false, cx));
    passes(2, cx);
    assert!(!shows(cx, ids::BAR));
    let (sign, home) = cx.update(|window, _| {
        let sign = window.find(ids::STRIP_NEWER).bounds();
        (sign, window.find(ids::STRIP_HOME).bounds())
    });
    assert!(
        home.contains(&sign.center()),
        "the feather sits on the door of Home: {sign:?} in {home:?}"
    );
    click(ids::STRIP_PROJECTS, cx);
    click(ids::SIDEBAR_SETTINGS, cx);
    assert_eq!(label(ids::SETTINGS_RELEASE, cx), "Update");
}

#[gpui_kit::test]
fn the_window_folds_before_it_leaves_and_opens_once_in_the_new_version(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    assert!(!shows(cx, ids::RELEASE_FRAME));
    click(ids::BAR_VERSION, cx);
    assert_eq!(stand.begun(), 1);
    assert!(shows(cx, ids::RELEASE_FRAME));
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert!(kept.release_folds_at.is_some(), "the new one opens there");
}
