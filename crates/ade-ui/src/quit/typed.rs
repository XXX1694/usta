use std::rc::Rc;

use ade_words as say;
use gpui_kit::{App, Window};

use crate::dialogs::{
    Question, Weight, ask_with_another_way, ask_with_another_way_out_of_the_blue,
};
use crate::editor::page::leaving;

pub(super) fn asks_to_save(
    files: &[String],
    asking: Rc<()>,
    is_out_of_the_blue: bool,
    goes_on: impl Fn(&mut Window, &mut App) + Clone + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let title = match files {
        [name] => say::code::save_question(name),
        many => say::code::save_files_question(many.len()),
    };
    let question = Question {
        title: title.into(),
        note: say::code::lost_unless_saved().into(),
        answer: say::code::save(),
        weight: Weight::Usual,
    };
    let still_asking = Rc::clone(&asking);
    let once_saved = goes_on.clone();
    let saves = move |window: &mut Window, cx: &mut App| {
        let _open = &asking;
        let saved = leaving::saves_everything(window, cx);
        let goes_on = once_saved.clone();
        window
            .spawn(cx, async move |cx| {
                if saved.await {
                    cx.update(|window, cx| goes_on(window, cx)).ok();
                }
            })
            .detach();
    };
    let throws = move |window: &mut Window, cx: &mut App| {
        let _open = &still_asking;
        window.defer(cx, goes_on.clone());
    };
    let other = say::code::do_not_save();
    match is_out_of_the_blue {
        true => ask_with_another_way_out_of_the_blue(question, other, window, cx, saves, throws),
        false => ask_with_another_way(question, other, window, cx, saves, throws),
    }
}
