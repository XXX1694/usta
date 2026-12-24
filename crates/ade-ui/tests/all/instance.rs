use ade_ui::ids;
use ade_ui::instance::{Refusal, claim, taken_message};
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, TestAppContext};

use crate::own_process::ran_in_its_own_process;
use crate::support::closing::closes_with_the_test;

#[test]
fn a_data_folder_belongs_to_one_usta_at_a_time() {
    if ran_in_its_own_process() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let first = claim(folder.path()).expect("nobody holds a new folder");

    assert!(claim(folder.path()).is_none());
    assert!(claim(other.path()).is_some());

    drop(first);
    assert!(claim(folder.path()).is_some());
}

#[gpui_kit::test]
fn a_second_usta_says_why_it_does_not_start_and_offers_to_quit(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let folder = std::path::Path::new("/work/usta-data");
    let (_, cx) = cx.add_window_view(|window, cx| {
        let refusal = cx.new(|_| Refusal::new(folder));
        Root::new(refusal, window, cx)
    });
    closes_with_the_test(cx);
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.find(ids::REFUSAL_QUIT);
    });

    assert!(taken_message(folder).contains("/work/usta-data"));
}
