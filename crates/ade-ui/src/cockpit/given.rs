use std::io;
use std::path::PathBuf;

use ade_core::given::{self, Cleaned, Given};
use ade_core::strangers::Strangers;
use ade_core::veil::Values;
use ade_core::{SessionChange, SessionId, UserReply, time};
use gpui_kit::{App, AppContext as _, Context, Task};

use super::Cockpit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Log,
    Letter,
}

#[derive(Clone, Debug)]
pub struct Gift {
    pub kind: Kind,
    pub name: String,
    pub from: String,
    pub text: String,
    pub hold_secrets: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrapped {
    pub file: PathBuf,
    pub what: Cleaned,
}

impl Gift {
    fn wrapped(self, home: PathBuf, root: PathBuf, session: SessionId) -> io::Result<Wrapped> {
        let also = self.hold_secrets.iter();
        let also = also.filter_map(|file| std::fs::read_to_string(file).ok());
        let also = Values::written_in(also.map(|text| text.replace(['{', '}', ','], "\n")));
        let values = Values::together([&ade_git::secrets_of(&root), &also]);
        let what = match self.kind {
            Kind::Log => given::log(&self.text, &values),
            Kind::Letter => given::letter(&self.text, &values),
        };
        let told = Given {
            name: &self.name,
            from: &self.from,
            what: &what,
        };
        let file = given::write(&home, session, told)?;
        Ok(Wrapped { file, what })
    }
}

impl Cockpit {
    pub fn tell_of_strangers(
        &mut self,
        session: SessionId,
        strangers: Strangers,
        cx: &mut Context<Self>,
    ) {
        self.change(session, &SessionChange::Reads(strangers.clone()), cx);
        self.reply(UserReply::HasTextOf {
            session_id: session,
            strangers,
        });
    }

    pub fn wrap(
        &self,
        session: SessionId,
        gift: Gift,
        cx: &App,
    ) -> Option<Task<io::Result<Wrapped>>> {
        let home = self.home()?;
        let root = self.state.session(session)?.project_root.clone();
        Some(cx.background_spawn(async move { gift.wrapped(home, root, session) }))
    }

    pub(super) fn forget_what_was_given(&self, session: SessionId, cx: &App) {
        let Some(home) = self.home() else {
            return;
        };
        cx.background_spawn(async move {
            if given::forget(&home, session).is_err() {
                tracing::warn!("what was given to an agent stays on the disk");
            }
        })
        .detach();
    }

    pub(super) fn forget_what_was_given_long_ago(&self, cx: &App) {
        if let Some(home) = self.home() {
            let now = time::now().into();
            cx.background_spawn(async move { given::forget_the_old(&home, now) })
                .detach();
        }
    }
}
