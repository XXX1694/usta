use std::rc::Rc;

use ade_core::SessionId;
use gpui_kit::{App, Context};

use super::Target;
use crate::panel::Panel;
use crate::voice::{Stays, joined};

impl Panel {
    pub(super) fn the_message_stays(&self, cx: &Context<Self>) -> Stays {
        let (said_for, panel) = (self.review.written_for, cx.weak_entity());
        Rc::new(move |heard, cx: &mut App| {
            let stays = panel.update(cx, |panel, _| panel.message_is_for(said_for, heard));
            stays.unwrap_or(false)
        })
    }

    pub(super) fn the_comment_stays(&self, cx: &Context<Self>) -> Stays {
        let (said_at, panel) = (self.review.target.clone(), cx.weak_entity());
        Rc::new(move |heard, cx: &mut App| {
            let stays = panel.update(cx, |panel, _| panel.comment_is_at(said_at.as_ref(), heard));
            stays.unwrap_or(false)
        })
    }

    fn message_is_for(&mut self, said_for: Option<SessionId>, heard: &str) -> bool {
        if self.review.written_for == said_for {
            return true;
        }
        if let Some(session) = said_for {
            let kept = self.review.drafts.entry(session).or_default();
            kept.message = joined(&kept.message, heard);
        }
        false
    }

    fn comment_is_at(&mut self, said_at: Option<&Target>, heard: &str) -> bool {
        let Some(target) = said_at else {
            return false;
        };
        if self.review.written_for == Some(target.session) {
            return self.review.target.as_ref() == Some(target);
        }
        let kept = self.review.drafts.entry(target.session).or_default();
        match &mut kept.comment {
            Some((place, written)) if place == target => *written = joined(written, heard),
            Some(_) => {}
            None => kept.comment = Some((target.clone(), heard.to_owned())),
        }
        false
    }
}
