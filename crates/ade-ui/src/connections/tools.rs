use std::sync::LazyLock;

use ade_core::deeds::{self, Tense};
use ade_core::guard::foreign::{Touch, touch_of};
use ade_mcp::catalog;
use ade_project::knowledge::tokens;
use ade_services::{McpServer, Standing};

use super::Weighed;

static OF_USTA: LazyLock<Vec<(&'static str, usize)>> = LazyLock::new(|| {
    let names = catalog::entries().into_iter().map(|entry| entry.name);
    let weights = catalog::as_sent().into_iter().map(|tool| tokens(&tool));
    names.zip(weights).collect()
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ToolTold {
    pub(super) name: String,
    pub(super) about: Option<String>,
    pub(super) touch: Option<Touch>,
    pub(super) tokens: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Tools {
    #[default]
    Unasked,
    Listed(Vec<ToolTold>),
    Empty,
    Unavailable,
}

pub(crate) fn weight_of_usta() -> usize {
    OF_USTA.iter().map(|(_, tokens)| tokens).sum()
}

pub(super) fn of_usta() -> Tools {
    let told = OF_USTA.iter().map(|(name, tokens)| {
        let named = format!("mcp__{}__{name}", catalog::SERVER);
        ToolTold {
            name: (*name).to_owned(),
            about: Some(deeds::say(&named, Tense::Asked, None)),
            touch: None,
            tokens: Some(*tokens),
        }
    });
    Tools::Listed(told.collect())
}

pub(super) fn of_a_server(server: &McpServer, weighed: Option<&Weighed>) -> (Tools, Option<usize>) {
    let Some(weighed) = weighed else {
        return (Tools::Unasked, None);
    };
    let Ok(counted) = &weighed.told else {
        return (Tools::Unavailable, None);
    };
    let told: Vec<ToolTold> = counted
        .tools_of(&server.name)
        .map(|tool| ToolTold {
            name: tool.name.clone(),
            about: None,
            touch: Some(touch_of(&server.name, &tool.name)),
            tokens: tool.tokens,
        })
        .collect();
    let tools = match (told.is_empty(), server.standing) {
        (false, _) => Tools::Listed(told),
        (true, Standing::Connected) => Tools::Empty,
        (true, _) => Tools::Unavailable,
    };
    (tools, counted.weight_of(&server.name))
}
