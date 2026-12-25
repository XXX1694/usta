use super::stage::{Set, WIDE, set};
use ade_core::Scene;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, px};

fn list_height(set: &mut Set<'_>) -> Pixels {
    let last = ids::team_member(Some(set.key(3)));
    let first = ids::team_member(None);
    set.cx.update(|window, _| {
        let (first, last) = (window.find(first).bounds(), window.find(last).bounds());
        last.bottom() - first.top()
    })
}

#[gpui_kit::test]
fn a_question_opens_its_line_softly(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let calm = list_height(&mut set);
    set.cue(2);
    let just_come = list_height(&mut set);
    assert!(just_come < calm + px(12.), "it opens: {just_come:?}");
    set.rest();
    let asked = list_height(&mut set);
    assert!(
        asked > calm + px(20.),
        "{asked:?} is not more than {calm:?}"
    );
}

#[gpui_kit::test]
fn who_waits_for_the_person_is_marked_once_and_at_the_edge(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cue(2);
    set.rest();
    let asks = ids::team_asks(Some(set.key(1)));
    let place = |set: &mut Set<'_>| {
        let row = ids::team_member(None);
        set.cx.update(|window, _| {
            let dot = window.find(asks.clone()).bounds();
            (dot.center().x - window.find(row).bounds().left()) / px(1.)
        })
    };
    assert!(place(&mut set) > 200., "at the end of its row");
    for other in [0, 2, 3] {
        let other = ids::team_asks(Some(set.key(other)));
        assert!(!set.sees(other));
    }
}
