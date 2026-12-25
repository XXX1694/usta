use ade_core::{Asked, EventId};
use gpui_kit::App;
use gpui_kit::base::text::TextViewState;
use gpui_kit::prelude::*;

use super::Held;
use super::body::markdown;
use super::notes::Notes;

impl Held {
    pub(super) fn is_drawn(&self, cx: &App) -> bool {
        let plan = self.plan.as_ref();
        plan.is_none_or(|plan| !plan.read(cx).is_parsing())
    }

    pub(crate) fn read_as_a_plan(&mut self, asked: &Asked, title: &str, cx: &mut App) {
        let text = markdown(asked);
        let text = without_its_title(&text, title).to_owned();
        let plan = self
            .plan
            .get_or_insert_with(|| {
                cx.new(|cx| TextViewState::markdown(&text, cx).hit_testable(true))
            })
            .clone();
        plan.update(cx, |plan, cx| plan.set_text(&text, cx));
    }

    pub(super) fn takes_notes(&mut self, card: EventId, asked: &Asked, title: &str, cx: &mut App) {
        let text = markdown(asked);
        let text = without_its_title(&text, title).to_owned();
        let reading = self.reading.clone();
        self.notes = self
            .plan
            .clone()
            .map(|plan| cx.new(|_| Notes::new(card, text, plan, reading)));
    }
}

fn without_its_title<'a>(text: &'a str, title: &str) -> &'a str {
    let told = text.trim_start();
    let (first, rest) = told.split_once('\n').unwrap_or((told, ""));
    let heading = first.trim_start_matches('#');
    let is_a_heading = heading.len() < first.len() && heading.starts_with(' ');
    let is_the_same = heading.trim().to_lowercase() == title.trim().to_lowercase();
    match is_a_heading && is_the_same && !rest.trim().is_empty() {
        true => rest.trim_start(),
        false => text,
    }
}

#[cfg(test)]
mod tests {
    use ade_core::AskedKind;
    use gpui_kit::TestAppContext;

    use super::*;

    #[gpui_kit::test]
    fn a_long_plan_is_not_ready_before_it_is_read(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let cx = cx.add_empty_window();
        let step = "Move one more screen to the new tokens.\n\n";
        let plan = Asked::new(AskedKind::Plan, &step.repeat(200));
        let mut held = cx.update(|window, cx| {
            let mut held = Held::new(true, window, cx);
            held.read_as_a_plan(&plan, "", cx);
            held
        });
        cx.update(|_, cx| assert!(!held.is_drawn(cx), "nothing of it can be read yet"));
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert!(held.is_drawn(cx));
            held.read_as_a_plan(&plan, "", cx);
            assert!(held.is_drawn(cx), "the same plan is not read again");
        });
    }

    #[test]
    fn a_plan_does_not_repeat_the_name_of_its_session() {
        let plan = "# Uneven splits\n\n1. Read\n2. Write";
        assert_eq!(
            without_its_title(plan, "uneven splits"),
            "1. Read\n2. Write"
        );
        for other in ["Receipts", ""] {
            assert_eq!(without_its_title(plan, other), plan);
        }
        assert_eq!(without_its_title("# Only this", "Only this"), "# Only this");
        assert_eq!(without_its_title("#tag\nmore", "tag"), "#tag\nmore");
    }
}
