use std::fs;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, TraceKind};
use ade_ui::cockpit::CenterView;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::yard;
use crate::support::wakeups::live_for;
use crate::support::{command_said, feed, frame, open_session, trace, wait_until};

const UNFOLDED: Duration = Duration::from_millis(400);
const TOLD: &str = "Compiling\nlib/total.dart:2:1: error: no tax\nlib/none.dart:3:1: gone";

#[gpui_kit::test]
fn a_file_in_the_output_of_a_command_opens_with_a_press(cx: &mut TestAppContext) {
    let yard = yard(cx, &["lib/total.dart"]);
    fs::write(yard.path("lib/total.dart"), "one\ntwo\nthree\n").unwrap();
    let prompt = trace(&yard.session, TraceKind::Prompt, "Test it").finished();
    let command = command_said(&yard.session, "flutter test", TOLD);
    let row = command.id;
    let told = [prompt, command].map(|event| BusEvent::Trace(Arc::new(event)));
    feed(&yard.shell, yard.cx, told.into());
    open_session(&yard.shell, yard.cx, yard.session.id);
    live_for(UNFOLDED, yard.cx);
    frame(yard.cx);
    yard.cx
        .update(|window, cx| window.click(ids::timeline_row(row), cx));
    live_for(UNFOLDED, yard.cx);
    frame(yard.cx);
    wait_until(yard.cx, "the line with the file", |cx| {
        cx.update(|window, _| window.try_find(ids::told_place(row, 2)).is_some())
    });
    for none in [0, 1, 3] {
        let place = ids::told_place(row, none);
        yard.cx
            .update(|window, _| assert!(window.try_find(place).is_none(), "{none}"));
    }
    yard.cx
        .update(|window, cx| window.click(ids::told_place(row, 2), cx));
    let (page, file) = (yard.page.clone(), yard.path("lib/total.dart"));
    let file = file.canonicalize().unwrap();
    wait_until(yard.cx, "the file", |cx| {
        page.read_with(cx, |page, _| page.path_in_front() == Some(file.as_path()))
    });
    let view = yard
        .shell
        .read_with(yard.cx, |shell, cx| shell.cockpit().read(cx).view());
    assert_eq!(view, CenterView::Code);
}
