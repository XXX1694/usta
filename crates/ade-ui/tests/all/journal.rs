use ade_core::journal;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::own_process::ran_in_its_own_process;
use crate::support::{cockpit, frame, open};

#[gpui_kit::test]
fn settings_lead_to_the_log_when_there_is_one(cx: &mut TestAppContext) {
    if ran_in_its_own_process() {
        return;
    }
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SETTINGS_LOG).is_none()));

    let folder = tempfile::tempdir().unwrap();
    journal::begin(folder.path(), "Usta starts").unwrap();
    cockpit.update(cx, |_, cx| cx.notify());
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SETTINGS_LOG).is_some()));
}
