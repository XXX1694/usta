use ade_core::forge::IssueLink;
use ade_core::{SessionId, time};
use ade_words as say;
use chrono::Local;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogId;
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
use crate::trouble::when::until;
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
    shown_as: Option<DialogId>,
}

fn why_not(why: &NotWritten, server: &str) -> String {
    match why {
        NotWritten::HoldsAKey => say::issue::comment_has_a_key().to_owned(),
        NotWritten::NoWayIn => say::issue::copy_it_instead(server),
        NotWritten::Refused(words) => say::issue::comment_refused(server, words),
        NotWritten::Offline => say::issue::comment_offline(server),
        NotWritten::Limited => say::issue::comment_limited(server),
        NotWritten::Unclear(words) if !words.is_empty() => say::issue::comment_said(server, words),
        NotWritten::Unclear(_) => say::issue::comment_may_be_there(server),
    }
}

pub(super) fn when_a_comment_went(cockpit: &Cockpit, session: SessionId) -> Option<String> {
    let at = cockpit.wrote_to_the_issue_at(session)?;
    Some(until(at, time::now(), &Local))
}

fn outcome(sent: &Result<(), NotWritten>, link: &IssueLink) -> Toast {
    let told = match sent {
        Ok(()) => Toast::info(say::issue::comment_is_there(link.id.number)),
        Err(why) => Toast::warning(why_not(why, link.id.repo.kind.name())),
    };
    told.key(KEY)
}

impl IssueNote {
    fn server(&self) -> &'static str {
        self.link.id.repo.kind.name()
    }

    fn written(&self, cx: &App) -> String {
        self.text.read(cx).value().trim().to_owned()
    }

    fn is_under_way(&self, cx: &App) -> bool {
        self.cockpit.read(cx).is_writing_to_the_issue(self.session)
    }

    fn told(&self, cx: &App) -> String {
        let went = when_a_comment_went(self.cockpit.read(cx), self.session);
        match (&self.unsent, went) {
            (Some(why), _) => why_not(why, self.server()),
            (None, Some(when)) => say::issue::one_went_already(when),
            (None, None) => say::issue::everyone_reads_it().to_owned(),
        }
    }

    fn puts_away(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(shown) = self.shown_as.take() {
            window.close_dialog_by_id(shown, cx);
        }
    }

    fn copies(&mut self, window: &mut Window, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.written(cx)));
        self.puts_away(window, cx);
        let told = Toast::info(say::issue::comment_is_copied());
        toasts::push(told.key(KEY), window, cx);
    }

    fn sends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (session, text) = (self.session, self.written(cx));
        if text.is_empty() {
            return;
        }
        let sending = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.writes_to_the_issue(session, text, cx)
        });
        let Some(sending) = sending else {
            return;
        };
        let link = self.link.clone();
        cx.spawn_in(window, async move |this, cx| {
            let sent = sending.await;
            let heard = sent.clone();
            let shown = this.update_in(cx, |this, window, cx| this.hears(heard, window, cx));
            if !shown.unwrap_or(false) {
                cx.update(|window, cx| toasts::push(outcome(&sent, &link), window, cx))
                    .ok();
            }
        })
        .detach();
        cx.notify();
    }

    fn hears(
        &mut self,
        sent: Result<(), NotWritten>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match sent {
            Ok(()) => self.puts_away(window, cx),
            Err(why) => self.unsent = Some(why),
        }
        cx.notify();
        self.shown_as.is_some()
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
        let rests = self.is_under_way(cx) || self.written(cx).is_empty();
        let send = (!only_copies).then(|| {
            Button::new(ids::ISSUE_NOTE_SEND)
                .label(say::issue::sends())
                .commit(rests, cx)
                .on_click(cx.listener(|note, _, window, cx| note.sends(window, cx)))
        });
        let cancel = Button::new(ids::ISSUE_NOTE_CANCEL)
            .label(say::common::cancel())
            .word(ink, cx)
            .on_click(cx.listener(|note, _, window, cx| note.puts_away(window, cx)));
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
                page::hint(self.told(cx), cx)
                    .id(ids::ISSUE_NOTE_TOLD)
                    .aria_label(self.told(cx))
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
                cx.observe(&cockpit, |_, _, cx| cx.notify()).detach();
                IssueNote {
                    cockpit,
                    session,
                    link,
                    text,
                    unsent: has_no_way_in.then_some(NotWritten::NoWayIn),
                    shown_as: None,
                }
            });
            let (shown, left) = (note.clone(), note.downgrade());
            let dialog = window.open_dialog(cx, move |dialog, window, cx| {
                let left = left.clone();
                dialogs::form(dialog, title.clone(), window, cx)
                    .on_ok(|_, _, _| false)
                    .on_cancel(move |_, _, cx| {
                        left.update(cx, |note, _| note.shown_as = None).ok();
                        true
                    })
                    .child(shown.clone())
            });
            note.update(cx, |note, _| note.shown_as = Some(dialog));
            field.focus_handle(cx).focus(window, cx);
        });
    }
}
