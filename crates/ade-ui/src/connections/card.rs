use ade_core::asked::revealed;
use ade_core::deeds;
use ade_project::knowledge::Owner;
use ade_services::{Known, McpServer, Standing, Transport};
use ade_words as say;
use gpui_kit::assets::IconName;

use super::ground::{Ground, OWN_CARD, OWN_SERVER, Origin, warning_of};
use super::row::{Way, stands};
use super::tools::{self, Tools};
use super::{Checked, Weighed, weight_of_usta};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Well,
    Waits,
    Wrong,
    Away,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Card {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) icon: IconName,
    pub(super) tone: Tone,
    pub(super) state: &'static str,
    pub(super) way: Option<Way>,
    pub(super) warning: Option<&'static str>,
    pub(super) facts: Vec<String>,
    pub(super) detail: Option<String>,
    pub(super) tools: Tools,
    pub(super) tokens: Option<usize>,
}

fn sign(standing: Standing) -> (IconName, Tone) {
    match standing {
        Standing::Connected => (IconName::Plug, Tone::Well),
        Standing::NeedsSignIn => (IconName::KeyRound, Tone::Waits),
        Standing::DoesNotAnswer => (IconName::Unplug, Tone::Wrong),
        Standing::WaitsForApproval => (IconName::Hourglass, Tone::Waits),
        Standing::IsNotTrusted => (IconName::ShieldQuestionMark, Tone::Waits),
        Standing::IsOff => (IconName::PowerOff, Tone::Away),
        Standing::IsBlocked => (IconName::Ban, Tone::Away),
        Standing::HasNoAddress => (IconName::CircleDashed, Tone::Away),
    }
}

fn wire(transport: Transport) -> &'static str {
    match transport {
        Transport::Http => "HTTP",
        Transport::Sse => "SSE",
        Transport::WebSocket => "WebSocket",
        Transport::Stdio => "stdio",
    }
}

fn from(origin: &Origin) -> Option<String> {
    Some(match origin {
        Origin::Written(Owner::Project) => say::connections::from_the_project().to_owned(),
        Origin::Written(Owner::Mine) => say::connections::mine().to_owned(),
        Origin::Written(Owner::MineHere) => say::connections::mine_in_this_project().to_owned(),
        Origin::Written(Owner::Plugin(name)) => say::connections::from_a_plugin(name),
        Origin::Written(Owner::Organization) => {
            say::connections::from_the_organization().to_owned()
        }
        Origin::Written(Owner::Usta) => say::connections::of_usta_itself().to_owned(),
        Origin::Connector => say::connections::a_connector().to_owned(),
        Origin::Unknown => return None,
    })
}

fn shown(told: &str) -> String {
    revealed(told).into_owned()
}

impl Card {
    pub(super) fn of(
        server: &McpServer,
        known: Option<Known>,
        ground: Option<&Ground>,
        weighed: Option<&Weighed>,
    ) -> Self {
        let (state, way) = stands(server);
        let (icon, tone) = sign(server.standing);
        let origin = ground.map_or(Origin::Unknown, |ground| ground.origin_of(&server.name));
        let place = Some(server.place.clone()).filter(|place| !place.is_empty());
        let wire = server.transport.map(|transport| wire(transport).to_owned());
        let (tools, tokens) = tools::of_a_server(server, weighed);
        let warning = warning_of(&server.name);
        let known = known.filter(|_| warning.is_none());
        let facts = [from(&origin), wire, place].into_iter().flatten();
        Self {
            key: match known {
                Some(known) => known.name().to_owned(),
                None => format!("mcp-{}", server.name),
            },
            name: match known {
                Some(known) => known.name().to_owned(),
                None if warning.is_some() => deeds::spelled_out(&server.name),
                None => shown(&server.name),
            },
            icon,
            tone,
            state,
            way,
            warning,
            facts: facts.map(|fact| shown(&fact)).collect(),
            detail: server.detail.as_deref().map(shown),
            tools,
            tokens,
        }
    }

    pub(super) fn of_usta() -> Self {
        Self {
            key: OWN_CARD.to_owned(),
            name: OWN_SERVER.to_owned(),
            icon: IconName::Plug,
            tone: Tone::Well,
            state: say::connections::built_in(),
            way: None,
            warning: None,
            facts: vec![
                say::connections::of_usta_itself().to_owned(),
                wire(Transport::Stdio).to_owned(),
            ],
            detail: None,
            tools: tools::of_usta(),
            tokens: Some(weight_of_usta()),
        }
    }

    pub(super) fn spoken(&self) -> String {
        let tools = match &self.tools {
            Tools::Unasked => None,
            Tools::Listed(tools) => Some(say::connections::so_many_tools(tools.len())),
            Tools::Empty => Some(say::connections::no_tools().to_owned()),
            Tools::Unavailable => Some(say::connections::tools_are_not_available().to_owned()),
        };
        let facts = self.facts.iter().map(String::as_str);
        let said = [self.name.as_str(), self.state].into_iter();
        let said = said.chain(self.warning).chain(self.detail.as_deref());
        let said = said.chain(facts);
        let said = said.chain(tools.as_deref());
        said.collect::<Vec<_>>().join(", ")
    }
}

pub(super) fn cards(checked: Option<&Checked>, weighed: Option<&Weighed>) -> Vec<Card> {
    let servers = checked.and_then(|checked| checked.servers.as_ref().ok());
    let ground = checked.and_then(|checked| checked.ground.as_deref());
    let listed = servers.map_or(&[][..], |servers| &servers.servers);
    let stands_for_its_kind = |server: &McpServer| {
        let known = server.known?;
        let first = servers.and_then(|servers| servers.of_the(known))?;
        std::ptr::eq(first, server).then_some(known)
    };
    let mut cards: Vec<Card> = listed
        .iter()
        .map(|server| Card::of(server, stands_for_its_kind(server), ground, weighed))
        .collect();
    let mut seen = Vec::new();
    cards.retain(|card| {
        let is_new = !seen.contains(&card.key);
        seen.push(card.key.clone());
        is_new
    });
    cards.push(Card::of_usta());
    cards
}
