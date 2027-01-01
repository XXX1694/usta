use ade_core::SessionId;
use ade_core::forge::IssueLink;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClipboardItem, Context, Div, Entity, Focusable as _, TestSupportExt, Window};

use crate::cockpit::{Cockpit, NotWritten};
use crate::dialogs;
use crate::folio::lines;
use crate::forge::comment_about;
use crate::panel::Panel;
use crate::toasts::{self, Toast};
use crate::tokens::space;
use crate::words::Words as _;
use crate::{ids, page};

const FEWEST_LINES: usize = 6;
const MOST_LINES: usize = 14;
const KEY: &str = "issue-note";

struct IssueNote {
    cockpit: Entity<Cockpit>,
    session: SessionId,
    link: IssueLink,
    text: Entity<TextareaState>,
    unsent: Option<NotWritten>,
    is_sending: bool,
}

impl IssueNote {
    fn server(&self) -> &'static str {
        self.link.id.repo.kind.name()
    }

    fn written(&self, cx: &App) -> String {
        self.text.read(cx).value().trim().to_owned()
    }

    fn told(&self) -> String {
        match &self.unsent {
            None => say::issue::everyone_reads_it().to_owned(),
            Some(NotWritten::HoldsAKey) => say::issue::comment_has_a_key().to_owned(),
            Some(NotWritten::NoWayIn) => say::issue::copy_it_instead(self.server()),
            Some(NotWritten::Unclear) => say::issue::comment_may_be_there(self.server()),
        }
    }

    fn copies(&self, window: &mut Window, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.written(cx)));
        window.close_dialog(cx);
        let told = Toast::info(say::issue::comment_is_copied());
        toasts::push(told.key(KEY), window, cx);
    }

    fn sends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.written(cx);
        if self.is_sending || text.is_empty() {
            return;
        }
        self.is_sending = true;
        let session = self.session;
        let sending = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.writes_to_the_issue(session, text, cx)
        });
        cx.spawn_in(window, async move |this, cx| {
            let sent = sending.await;
            this.update_in(cx, |this, window, cx| {
                this.is_sending = false;
                this.unsent = sent.err();
                if this.unsent.is_none() {
                    window.close_dialog(cx);
                    let told = say::issue::comment_is_there(this.link.id.number);
                    toasts::push(Toast::info(told).key(KEY), window, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn answers(&self, cx: &Context<Self>) -> Div {
        let ink = cx.theme().foreground;
        let only_copies = self.unsent == Some(NotWritten::NoWayIn);
        let copy = Button::new(ids::ISSUE_NOTE_COPY)
            .label(say::issue::copies_the_comment())
            .on_click(cx.listener(|note, _, window, cx| note.copies(window, cx)));
        let copy = match only_copies {
            true => copy.commit(false, cx),
            false => copy.word(ink, cx),
        };
        let rests = self.is_sending || self.written(cx).is_empty();
        let send = (!only_copies).then(|| {
            Button::new(ids::ISSUE_NOTE_SEND)
                .label(say::issue::sends())
                .commit(rests, cx)
                .on_click(cx.listener(|note, _, window, cx| note.sends(window, cx)))
        });
        let cancel = Button::new(ids::ISSUE_NOTE_CANCEL)
            .label(say::common::cancel())
            .word(ink, cx)
            .on_click(|_, window, cx| window.close_dialog(cx));
        h_flex()
            .w_full()
            .flex_wrap()
            .gap(space::S1)
            .children(send)
            .child(copy)
            .child(cancel)
    }
}

impl Render for IssueNote {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = say::issue::comment_in(self.link.id.number, self.server());
        v_flex()
            .w_full()
            .gap(space::S3)
            .child(lines(ids::ISSUE_NOTE, &self.text, title))
            .child(
                page::hint(self.told(), cx)
                    .id(ids::ISSUE_NOTE_TOLD)
                    .aria_label(self.told())
                    .test_support(),
            )
            .child(self.answers(cx))
    }
}

impl Panel {
    pub(super) fn drafts_a_comment(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.read(cx);
        let seen = cockpit.pr_of(session).and_then(|known| known.seen.as_ref());
        let Some((pr, link)) = seen.zip(cockpit.issue_of(session).cloned()) else {
            return;
        };
        let draft = comment_about(pr);
        let title = say::issue::comment_in(link.id.number, link.id.repo.kind.name());
        let has_no_way_in = cockpit.has_no_way_in(session, link.id.repo.kind);
        let cockpit = self.cockpit.clone();
        window.defer(cx, move |window, cx| {
            let text = cx.new(|cx| {
                let mut state = TextareaState::new(window, cx).auto_grow(FEWEST_LINES, MOST_LINES);
                state.set_value(draft, window, cx);
                state
            });
            let field = text.clone();
            let note = cx.new(|cx| {
                cx.observe(&text, |_, _, cx| cx.notify()).detach();
                IssueNote {
                    cockpit,
                    session,
                    link,
                    text,
                    unsent: has_no_way_in.then_some(NotWritten::NoWayIn),
                    is_sending: false,
                }
            });
            window.open_dialog(cx, move |dialog, window, cx| {
                dialogs::form(dialog, title.clone(), window, cx)
                    .on_ok(|_, _, _| false)
                    .child(note.clone())
            });
            field.focus_handle(cx).focus(window, cx);
        });
    }
}
