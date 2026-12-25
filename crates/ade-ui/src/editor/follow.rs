use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, SessionId};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{ClickEvent, Context, Focusable as _, KeystrokeEvent, Task, Window};

use super::desk::How;
use super::page::CodePage;
use crate::cockpit::{CenterView, Edited, PanelTab};
use crate::motion::now;
use crate::shortcuts::FollowTheAgent;
use crate::{fill, ids};

const BETWEEN_JUMPS: Duration = Duration::from_millis(1_500);
const SAYS_IT_IS_DONE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Goes,
    LetGo,
    Done,
}

pub struct Following {
    session: SessionId,
    pace: Pace,
    before_the_end: Pace,
    name: Option<String>,
    seen: Option<(PathBuf, Instant)>,
    jumped: Option<Instant>,
    files: HashSet<PathBuf>,
    lit: Option<Instant>,
    waits: Option<Task<()>>,
}

impl Following {
    pub fn pace(&self) -> Pace {
        self.pace
    }
}

fn works(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
}

impl CodePage {
    pub fn following(&self) -> Option<&Following> {
        self.following.as_ref()
    }

    fn works_now(&self, session: SessionId, cx: &Context<Self>) -> bool {
        let session = self.cockpit.read(cx).state().session(session);
        session.is_some_and(|session| works(session.agent_status))
    }

    pub fn toggles_following(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pace = self.following.as_ref().map(Following::pace);
        cx.notify();
        if pace == Some(Pace::Goes) {
            self.following = None;
            return;
        }
        let session = self.cockpit.read(cx).selected_session().map(|it| it.id);
        let Some(session) = session.filter(|session| self.works_now(*session, cx)) else {
            return;
        };
        self.following = Some(Following {
            session,
            pace: Pace::Goes,
            before_the_end: Pace::Goes,
            name: None,
            seen: None,
            jumped: None,
            files: HashSet::new(),
            lit: None,
            waits: None,
        });
        self.goes_after_the_agent(window, cx);
    }

    pub(super) fn goes_after_the_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let front = self.place_of_the_agent(cx).map(Path::to_owned);
        let Some(session) = self.following.as_ref().map(|it| it.session) else {
            return;
        };
        let at = now(cx);
        let cockpit = self.cockpit.read(cx);
        let edited = cockpit.edit_to_follow(session, front.as_deref(), at);
        let is_here = cockpit.view() == CenterView::Code
            && cockpit.selected_session().map(|it| it.id) == Some(session);
        let is_working = self.works_now(session, cx);
        let Some(following) = &mut self.following else {
            return;
        };
        if let Some(edited) = &edited {
            following.files.insert(edited.path.clone());
        }
        if !is_working {
            return self.is_done_with_following(cx);
        }
        if following.pace == Pace::Done {
            following.pace = following.before_the_end;
            following.waits = None;
        }
        let Some(edited) = edited.filter(|_| following.pace == Pace::Goes && is_here) else {
            return;
        };
        let known = Some((edited.path.clone(), edited.at));
        if following.seen == known {
            return;
        }
        let since = following.jumped.map(|jumped| at - jumped);
        let left = since.map_or(Duration::ZERO, |since| BETWEEN_JUMPS.saturating_sub(since));
        if !left.is_zero() {
            if following.waits.is_none() {
                following.waits = Some(cx.spawn_in(window, async move |page, cx| {
                    cx.background_executor().timer(left).await;
                    cx.update(|window, cx| {
                        page.update(cx, |page, cx| {
                            if let Some(following) = &mut page.following {
                                following.waits = None;
                            }
                            page.goes_after_the_agent(window, cx);
                        })
                        .ok();
                    })
                    .ok();
                }));
            }
            return;
        }
        following.seen = known;
        following.jumped = Some(at);
        following.name = Some(edited.name.clone());
        self.jumps_to_the_edit(edited, window, cx);
    }

    fn jumps_to_the_edit(&mut self, edited: Edited, window: &mut Window, cx: &mut Context<Self>) {
        let is_edited = self
            .document(&edited.path)
            .is_some_and(|document| document.read(cx).is_edited());
        let how = match is_edited || self.is_left_unsaved(&edited.path) {
            true => How::ToStay,
            false => How::Preview,
        };
        if self.is_in_two(cx) {
            if self.path_in_front() == Some(&edited.path) {
                return;
            }
            self.shows_in_the_other(&edited.path, how, window, cx);
        } else if self.path_in_front() != Some(&edited.path) {
            let had_the_keyboard = self
                .front()
                .and_then(|front| front.read(cx).field())
                .is_some_and(|field| field.focus_handle(cx).is_focused(window));
            self.puts_in_front(&edited.path, how, window, cx);
            if had_the_keyboard {
                self.takes_the_keyboard(window, cx);
            }
        }
        if let Some(followed) = self.page_of_the_agent(cx).cloned() {
            followed.update(cx, |document, cx| {
                document.shows_where_it_is_edited(edited.place, cx);
            });
        }
        cx.notify();
    }

    fn is_done_with_following(&mut self, cx: &mut Context<Self>) {
        let Some(following) = &mut self.following else {
            return;
        };
        if following.pace == Pace::Done {
            return;
        }
        if following.files.is_empty() {
            self.following = None;
            return cx.notify();
        }
        following.before_the_end = following.pace;
        following.pace = Pace::Done;
        following.waits = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(SAYS_IT_IS_DONE).await;
            page.update(cx, |page, cx| {
                page.following = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    pub(super) fn hears_a_key(
        &mut self,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        const CHANGE_THE_TEXT: [&str; 3] = ["v", "x", "z"];
        let key = &event.keystroke;
        let is_a_command = key.modifiers.platform && !CHANGE_THE_TEXT.contains(&key.key.as_str());
        if self.following.is_none() || is_a_command {
            return;
        }
        let followed = self.page_of_the_agent(cx);
        let field = followed.and_then(|followed| followed.read(cx).field());
        if field.is_some_and(|field| field.focus_handle(cx).is_focused(window)) {
            self.lets_the_agent_go(cx);
        }
    }

    pub fn lets_the_agent_go(&mut self, cx: &mut Context<Self>) {
        let following = self.following.as_mut();
        if let Some(following) = following.filter(|it| it.pace == Pace::Goes) {
            following.pace = Pace::LetGo;
            following.waits = None;
            cx.notify();
        }
    }

    pub(super) fn looks_at_what_was_lit(&mut self, cx: &mut Context<Self>) {
        let Some(followed) = self.page_of_the_agent(cx).cloned() else {
            return;
        };
        let following = self.following.as_mut();
        let Some(following) = following.filter(|it| it.pace == Pace::Goes) else {
            return;
        };
        let lit = followed.read(cx).lit();
        let lit = lit.and_then(|lit| Some((lit.since, lit.places.first()?.clone())));
        let Some((since, place)) = lit.filter(|(since, _)| following.lit != Some(*since)) else {
            return;
        };
        following.lit = Some(since);
        followed.update(cx, |document, cx| document.shows_a_place(&place, cx));
    }

    pub(super) fn label_of_following(&self, cx: &Context<Self>) -> Option<Button> {
        let button = Button::new(ids::CODE_FOLLOW).ghost().xsmall();
        let session = self.cockpit.read(cx).selected_session();
        let agent = say::code::the_agent().to_owned();
        let toggles = cx.listener(|page: &mut Self, _: &ClickEvent, window, cx| {
            page.toggles_following(window, cx);
        });
        let Some(following) = &self.following else {
            session.filter(|session| works(session.agent_status))?;
            return Some(
                button
                    .icon(IconName::Eye)
                    .text_color(fill::idle(cx))
                    .accessibility_label(say::commands::follow_the_agent())
                    .tooltip_with_action(say::commands::follow_the_agent(), &FollowTheAgent, None)
                    .on_click(toggles),
            );
        };
        let name = following.name.clone().unwrap_or(agent);
        let button = match following.pace {
            Pace::Goes => button
                .label(say::code::with_the_agent(name))
                .text_color(cx.theme().primary),
            Pace::LetGo => button
                .label(say::code::back_to_the_agent(name))
                .text_color(fill::idle(cx)),
            Pace::Done => {
                let words = say::code::the_agent_is_done(following.files.len(), name);
                let button = button.label(words).text_color(fill::idle(cx));
                return Some(button.on_click(cx.listener(|page, _, _, cx| {
                    page.following = None;
                    page.cockpit.update(cx, |cockpit, cx| {
                        cockpit.show_panel(PanelTab::Changes, cx);
                    });
                    cx.notify();
                })));
            }
        };
        Some(button.on_click(toggles))
    }
}
