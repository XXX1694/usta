use ade_words as say;
use serde::{Deserialize, Serialize};

use crate::asked::revealed;
use crate::deeds;
use crate::guard::foreign::{Touch, is_where_people_write, touch_of};

const TOOLS_OF_GEMINI_ITSELF: &str = "gemini";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abroad {
    server: String,
    touch: Touch,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_read_by_others: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    looks_like_ours: bool,
}

impl Abroad {
    pub fn of(tool: &str) -> Option<Self> {
        let (server, name) = deeds::of_a_server(tool)?;
        if deeds::is_ours(tool) || server == TOOLS_OF_GEMINI_ITSELF {
            return None;
        }
        let touch = touch_of(server, name);
        Some(Self {
            server: revealed(&deeds::server(server)).into_owned(),
            touch,
            is_read_by_others: touch != Touch::Reads && is_where_people_write(server),
            looks_like_ours: deeds::looks_like_ours(server),
        })
    }

    pub fn touch(&self) -> Touch {
        self.touch
    }

    pub fn is_read_by_others(&self) -> bool {
        self.is_read_by_others
    }

    pub fn looks_like_ours(&self) -> bool {
        self.looks_like_ours
    }

    pub fn said(&self) -> String {
        let what = match self.touch {
            Touch::Reads => say::wish::reads_from_a_server(&self.server),
            Touch::Changes => say::wish::changes_on_a_server(&self.server),
            Touch::Unsaid => say::wish::may_change_on_a_server(&self.server),
        };
        let by_others = self.is_read_by_others.then(say::wish::others_can_read_it);
        let not_ours = self.looks_like_ours.then(say::wish::not_our_own_server);
        let more = by_others.into_iter().chain(not_ours);
        more.fold(what, |told, more| format!("{told} {more}"))
    }
}
