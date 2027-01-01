use ade_words as say;
use serde::{Deserialize, Serialize};

use crate::asked::revealed;
use crate::deeds;
use crate::guard::foreign::{Touch, is_where_people_write, server_and_name, touch_of};

const TOOLS_OF_GEMINI_ITSELF: &str = "gemini";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abroad {
    server: String,
    touch: Touch,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_read_by_others: bool,
}

impl Abroad {
    pub fn of(tool: &str) -> Option<Self> {
        let (server, name) = server_and_name(tool)?;
        if deeds::is_our_server(server) || server == TOOLS_OF_GEMINI_ITSELF {
            return None;
        }
        let touch = touch_of(name);
        Some(Self {
            server: revealed(&deeds::server(server)).into_owned(),
            touch,
            is_read_by_others: touch != Touch::Reads && is_where_people_write(server),
        })
    }

    pub fn touch(&self) -> Touch {
        self.touch
    }

    pub fn is_read_by_others(&self) -> bool {
        self.is_read_by_others
    }

    pub fn said(&self) -> String {
        let what = match self.touch {
            Touch::Reads => say::wish::reads_from_a_server(&self.server),
            Touch::Changes => say::wish::changes_on_a_server(&self.server),
            Touch::Unsaid => say::wish::may_change_on_a_server(&self.server),
        };
        match self.is_read_by_others {
            true => format!("{what} {}", say::wish::others_can_read_it()),
            false => what,
        }
    }
}
