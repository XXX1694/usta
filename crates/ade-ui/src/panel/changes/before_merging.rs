use ade_core::SessionId;
use ade_core::forge::Pr;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, SharedString, TestSupportExt, div};

use super::unsaved::not_saved;
use crate::cockpit::{GitAction, SentNowhere};
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, press, space};
use crate::widgets::plain;
use crate::words::Words as _;

fn left_out<'a>(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &'a App,
) -> Option<&'a SentNowhere> {
    let cockpit = panel.cockpit.read(cx);
    let project = cockpit.state().session(session)?.project_id?;
    let found = cockpit.sent_nowhere(project)?;
    (found.base == pr.base).then_some(found)
}

fn still_open(panel: &Panel, pr: &Pr, cx: &App) -> usize {
    let read = panel.cockpit.read(cx).threads_of(&pr.id).len();
    read.max(pr.open_threads as usize)
}

impl Panel {
    fn adds_mine(&mut self, session: SessionId, base: String, cx: &mut Context<Self>) {
        self.forgets_the_question();
        self.act(session, GitAction::MergeHere(base), cx);
        cx.notify();
    }
}

pub(super) fn before_merging(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &Context<Panel>,
) -> Option<Div> {
    let comments = still_open(panel, pr, cx);
    let comments = (comments > 0).then(|| {
        let told = SharedString::from(say::pr::comments_are_open(comments));
        div()
            .id(ids::PR_STILL_OPEN)
            .aria_label(told.clone())
            .child(plain(told))
            .test_support()
    });
    let unsaved = not_saved(panel, session, cx).map(|(told, saves)| {
        h_flex()
            .id(ids::CHANGES_UNSAVED)
            .aria_label(told.clone())
            .gap(space::S3)
            .child(div().flex_1().min_w_0().child(plain(told)))
            .child(saves)
            .test_support()
    });
    let mine = left_out(panel, session, pr, cx).map(|found| {
        let told = say::pr::mine_is_not_in_it(found.commits, &found.base);
        let told = SharedString::from(told);
        let base = found.base.clone();
        let adds = Button::new(ids::PR_ADD_MINE)
            .label(say::panel::take_it_along())
            .accessibility_label(say::pr::add_mine())
            .word(cx.theme().foreground, cx)
            .flex_none()
            .mr(-press::PAD)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.adds_mine(session, base.clone(), cx);
            }));
        h_flex()
            .id(ids::PR_WITHOUT_MINE)
            .aria_label(told.clone())
            .gap(space::S3)
            .child(div().flex_1().min_w_0().child(plain(told)))
            .child(adds)
            .test_support()
    });
    let has_any = comments.is_some() || unsaved.is_some() || mine.is_some();
    has_any.then(|| {
        v_flex()
            .gap(space::S1)
            .type_body()
            .children(comments)
            .children(unsaved)
            .children(mine)
    })
}
