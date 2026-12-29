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
fn a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update(
    cx: &mut TestAppContext,
) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    passes(2, cx);
    assert!(
        offers(cx) && !shows(cx, ids::STRIP_NEWER),
        "one sign: the bar has it"
    );
    let in_the_bar = label(ids::BAR_VERSION, cx);
    cx.update(|_, cx| ade_ui::bar::shows(false, cx));
    passes(2, cx);
    assert!(!shows(cx, ids::BAR));
    let (sign, home, projects) = cx.update(|window, _| {
        let sign = window.find(ids::STRIP_NEWER).bounds();
        let home = window.find(ids::STRIP_HOME).bounds();
        (sign, home, window.find(ids::STRIP_PROJECTS).bounds())
    });
    assert!(
        sign.left() >= home.right() && sign.right() <= projects.left(),
        "a door of its own between the eagle and Projects: {sign:?}"
    );
    assert_eq!(
        label(ids::STRIP_NEWER, cx),
        in_the_bar,
        "it is named as the bar named it, not Home"
    );
    click(ids::STRIP_NEWER, cx);
    passes(2, cx);
    let after = label(ids::STRIP_NEWER, cx);
    assert_ne!(
        after, in_the_bar,
        "a click takes the update, as the cell of the bar did"
    );
    assert_eq!(stand.offered().len(), 1);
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
