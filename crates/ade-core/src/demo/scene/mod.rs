mod beat;
mod board;
mod cast;
mod crew;
mod crowd;
mod drawings;
mod invoices;
mod long;
mod moves;
mod offline;
mod others;
mod pair;
mod phones;
mod player;
mod receipts;
mod receipts_crew;
mod receipts_long;
mod receipts_steps;
mod receipts_talk;
mod returns;
mod sign_in;
mod splits;
mod splits_crew;
mod squad;
mod teller;

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

pub use beat::Call;
pub use player::{Called, Played, Player};
pub use returns::Returns;

use crate::bus::BusEvent;
use crate::ids::SessionId;
use beat::Role;
use teller::Teller;

const HELD_AT: i64 = 1_797_935_076;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Chat,
    ChatStart,
    Home,
    Permission,
    PermissionEdit,
    PermissionDelete,
    Plan,
    Question,
    Preview,
    PreviewPair,
    Asking,
    Long,
    Board,
    BoardReport,
    Drawings,
    Phones,
    Team,
    TeamOne,
    TeamNamed,
    TeamLong,
    TeamCrowd,
    Return,
    ReturnBusy,
}

pub struct Staged {
    pub events: Vec<BusEvent>,
    pub shown: Option<SessionId>,
    pub phone: Option<SessionId>,
    pub turns: Vec<(SessionId, Duration)>,
    pub player: Player,
    pub returns: Returns,
}

impl Scene {
    pub const ALL: [Scene; 23] = [
        Scene::Chat,
        Scene::ChatStart,
        Scene::Home,
        Scene::Permission,
        Scene::PermissionEdit,
        Scene::PermissionDelete,
        Scene::Plan,
        Scene::Question,
        Scene::Preview,
        Scene::PreviewPair,
        Scene::Asking,
        Scene::Long,
        Scene::Board,
        Scene::BoardReport,
        Scene::Drawings,
        Scene::Phones,
        Scene::Team,
        Scene::TeamOne,
        Scene::TeamNamed,
        Scene::TeamLong,
        Scene::TeamCrowd,
        Scene::Return,
        Scene::ReturnBusy,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Chat => "chat",
            Scene::ChatStart => "chat-start",
            Scene::Home => "home",
            Scene::Permission => "permission",
            Scene::PermissionEdit => "permission-edit",
            Scene::PermissionDelete => "permission-delete",
            Scene::Plan => "plan",
            Scene::Question => "question",
            Scene::Preview => "preview",
            Scene::PreviewPair => "preview-pair",
            Scene::Asking => "asking",
            Scene::Long => "long",
            Scene::Board => "board",
            Scene::BoardReport => "board-report",
            Scene::Drawings => "drawings",
            Scene::Phones => "phones",
            Scene::Team => "team",
            Scene::TeamOne => "team-one",
            Scene::TeamNamed => "team-named",
            Scene::TeamLong => "team-long",
            Scene::TeamCrowd => "team-crowd",
            Scene::Return => "return",
            Scene::ReturnBusy => "return-busy",
        }
    }

    pub fn named(name: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|scene| scene.name() == name)
    }

    pub fn has_a_phone(self) -> bool {
        matches!(self, Scene::Preview | Scene::PreviewPair | Scene::Phones)
    }

    pub fn has_a_team(self) -> bool {
        matches!(
            self,
            Scene::Team | Scene::TeamOne | Scene::TeamNamed | Scene::TeamLong | Scene::TeamCrowd
        )
    }

    fn has_points(self) -> bool {
        matches!(self, Scene::Return | Scene::ReturnBusy)
    }

    pub fn has_a_board(self) -> bool {
        matches!(self, Scene::Board | Scene::BoardReport)
    }

    pub fn held_at() -> DateTime<Utc> {
        DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(HELD_AT)
    }

    fn star(self) -> &'static Role {
        match self {
            Scene::Chat => &splits::ROLE,
            Scene::ChatStart => &others::JUST_STARTED,
            Scene::Home => &others::PAYMENTS,
            Scene::Permission => &invoices::ROLE,
            Scene::PermissionEdit => &offline::EDITING,
            Scene::PermissionDelete => &offline::DELETING,
            Scene::Plan => &offline::PLANNING,
            Scene::Question => &sign_in::ASKING,
            Scene::Preview => &sign_in::CHECKING,
            Scene::PreviewPair => &pair::ROLE,
            Scene::Asking => &invoices::BEFORE_ASKING,
            Scene::Long => &long::ROLE,
            Scene::Board => &board::GOING,
            Scene::BoardReport => &board::OVER,
            Scene::Drawings => &drawings::ROLE,
            Scene::Phones => &phones::ROLE,
            Scene::Team => &receipts::ROLE,
            Scene::TeamOne => &crowd::ALONE,
            Scene::TeamNamed => &receipts::NAMED,
            Scene::TeamLong => &receipts::LONG,
            Scene::TeamCrowd => &crowd::ROLE,
            Scene::Return => &returns::ROLE,
            Scene::ReturnBusy => &returns::BUSY,
        }
    }

    pub fn set(self) -> Staged {
        let now = Self::held_at();
        let star = self.star();
        let lead = beat::session_id(star.key);
        let mut events = cast::projects(now);
        let mut tellers = Vec::new();
        let mut turns = Vec::new();
        for role in cast::company(star) {
            let mut teller = Teller::telling(role, now);
            events.extend(teller.take_events());
            if role.turn > 0 {
                let turn = Duration::from_secs(u64::from(role.turn));
                turns.push((teller.session_id(), turn));
            }
            tellers.push(teller);
        }
        let shown = (self != Scene::Home).then_some(lead);
        let returns = match self.has_points() {
            true => Returns::of(&events, lead),
            false => Returns::default(),
        };
        Staged {
            events,
            shown,
            phone: shown.filter(|_| self.has_a_phone()),
            turns,
            player: Player::new(tellers, lead, star.cues),
            returns,
        }
    }
}
