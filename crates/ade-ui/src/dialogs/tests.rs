use ade_core::TextSize;
use ade_words::{self as say, Tongue, here};
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, EmptyView, Pixels, TestAppContext, VisualTestContext, div, px, size,
};

use super::{Decision, Question, Weight, ask_with_another_way, decide};
use crate::theme::layout;
use crate::tokens::{press, space};
use crate::{ids, look, text_size};

type Label = fn() -> &'static str;

const BESIDE_CANCEL: [(Label, Label); 13] = [
    (say::fault::trust_the_folder, say::fault::open_without_git),
    (
        say::projects::choose_another_folder_dots,
        say::projects::add_it_anyway,
    ),
    (
        say::projects::it_is_same,
        say::projects::choose_another_folder_dots,
    ),
    (
        say::fault::open_system_settings,
        say::projects::choose_another_folder_dots,
    ),
    (
        say::fault::open_storage_settings,
        say::projects::choose_another_folder_dots,
    ),
    (
        say::fault::find_folder_dots,
        say::projects::choose_another_folder_dots,
    ),
    (
        say::fault::remove_project_dots,
        say::projects::choose_another_folder_dots,
    ),
    (
        say::fault::open_project,
        say::projects::choose_another_folder_dots,
    ),
    (
        say::common::show_in_finder,
        say::projects::choose_another_folder_dots,
    ),
    (say::update::when_they_finish, say::update::restart_now),
    (say::update::stop_the_download, say::update::later),
    (say::update::restart_now, say::update::later),
    (say::project::move_files_out, say::project::delete_files_too),
];

fn buttons_of(
    (answer, other): (&'static str, &'static str),
    cx: &mut TestAppContext,
) -> [Bounds<Pixels>; 3] {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let behind = cx.new(|_| EmptyView);
        Root::new(behind, window, cx)
    });
    cx.simulate_resize(size(px(880.), px(640.)));
    cx.update(|window, cx| {
        let question = Question {
            title: answer.into(),
            note: other.into(),
            answer,
            weight: Weight::Usual,
        };
        ask_with_another_way(question, other, window, cx, |_, _| {}, |_, _| {});
    });
    drawn(cx)
}

fn drawn(cx: &mut VisualTestContext) -> [Bounds<Pixels>; 3] {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        let row = [
            ids::QUESTION_ANSWER,
            ids::QUESTION_OTHER,
            ids::QUESTION_CANCEL,
        ];
        row.map(|id| window.find(id).bounds())
    })
}

#[gpui_kit::test]
fn three_buttons_stay_inside_their_dialog_whatever_they_say(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for percent in [100, 130] {
        cx.update(|cx| {
            text_size::follow(TextSize::nearest(percent), cx);
            look::wear(look::usual(), false, cx);
        });
        let room = layout::ALERT_WIDTH.px() - space::S6 * 2.;
        let left = (px(880.) - room) / 2.;
        for tongue in Tongue::ALL {
            let _here = here(tongue);
            for (answer, other) in BESIDE_CANCEL {
                let said = (answer(), other());
                let row = buttons_of(said, cx);
                let told = format!("{said:?} at {percent} %: {row:?}");
                for button in &row {
                    assert!(button.left() >= left - px(1.), "{told}");
                    assert!(
                        button.right() <= left + room + press::PAD.px() + px(1.),
                        "{told}"
                    );
                }
                let [answer, other, cancel] = &row;
                assert!(!answer.intersects(other), "{told}");
                assert!(!other.intersects(cancel), "{told}");
                assert!(!answer.intersects(cancel), "{told}");
            }
        }
    }
    cx.update(|cx| text_size::follow(TextSize::default(), cx));
}

fn quit_buttons(cx: &mut TestAppContext) -> [Bounds<Pixels>; 3] {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let behind = cx.new(|_| EmptyView);
        Root::new(behind, window, cx)
    });
    cx.simulate_resize(size(px(880.), px(640.)));
    cx.update(|window, cx| {
        let decision = Decision {
            title: say::leaving::go_on().into(),
            answer: say::leaving::leave_them_working(),
            grave: say::leaving::stop_all(),
        };
        decide(decision, |_| div(), window, cx, |_, _| {}, |_, _| {});
    });
    drawn(cx)
}

#[gpui_kit::test]
fn the_buttons_of_quitting_stand_in_one_row_in_every_tongue(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for percent in [100, 130] {
        cx.update(|cx| {
            text_size::follow(TextSize::nearest(percent), cx);
            look::wear(look::usual(), false, cx);
        });
        for tongue in Tongue::ALL {
            let _here = here(tongue);
            let [answer, other, cancel] = quit_buttons(cx);
            let told = format!("{tongue:?} at {percent} %: {answer:?} {other:?} {cancel:?}");
            assert_eq!(answer.top(), other.top(), "{told}");
            assert_eq!(answer.top(), cancel.top(), "{told}");
        }
    }
    cx.update(|cx| text_size::follow(TextSize::default(), cx));
}
