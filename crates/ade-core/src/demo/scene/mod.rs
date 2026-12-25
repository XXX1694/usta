mod beat;
mod board;
mod broke;
mod cast;
mod crew;
mod crowd;
mod drawings;
mod invoices;
mod long;
mod minute;
mod minute_steps;
mod moves;
mod offline;
mod opening;
mod others;
mod pair;
mod phones;
mod player;
mod queue;
mod receipts;
mod receipts_crew;
mod receipts_long;
mod receipts_steps;
mod receipts_talk;
mod rested;
mod returns;
mod sign_in;
mod splits;
mod splits_crew;
mod squad;
mod teller;
mod variants;
mod why;

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

pub use beat::{Call, Shows, Telling};
pub use minute::{MINUTE_TASK, minute};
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
    ChatSent,
    Home,
    HomeAway,
    Collide,
    Queue,
    Morning,
    Win,
    Rule,
    Permission,
    PermissionEdit,
    PermissionDelete,
    Guard,
    GuardServer,
    GuardText,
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
    Broke,
    BrokeSeeks,
    BrokeFound,
    BrokeUnsteady,
    Why,
    PrFailed,
    PrGreen,
    PrTalk,
    PrMerged,
    PrForm,
    PrMends,
    PrStopped,
    Road,
    Looks,
    Variants,
    VariantsHome,
    VariantsChosen,
}

pub struct Staged {
    pub events: Vec<BusEvent>,
    pub shown: Option<SessionId>,
    pub phone: Option<SessionId>,
    pub turns: Vec<(SessionId, Duration)>,
    pub left_at: Option<DateTime<Utc>>,
    pub player: Player,
    pub returns: Returns,
    pub task: Option<&'static str>,
}

impl Scene {
    pub const ALL: [Scene; 50] = [
        Scene::Chat,
        Scene::ChatStart,
        Scene::ChatSent,
        Scene::Home,
        Scene::HomeAway,
        Scene::Collide,
        Scene::Queue,
        Scene::Morning,
        Scene::Win,
        Scene::Rule,
        Scene::Permission,
        Scene::PermissionEdit,
        Scene::PermissionDelete,
        Scene::Guard,
        Scene::GuardServer,
        Scene::GuardText,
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
        Scene::Broke,
        Scene::BrokeSeeks,
        Scene::BrokeFound,
        Scene::BrokeUnsteady,
        Scene::Why,
        Scene::PrFailed,
        Scene::PrGreen,
        Scene::PrTalk,
        Scene::PrMerged,
        Scene::PrForm,
        Scene::PrMends,
        Scene::PrStopped,
        Scene::Road,
        Scene::Looks,
        Scene::Variants,
        Scene::VariantsHome,
        Scene::VariantsChosen,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Chat => "chat",
            Scene::ChatStart => "chat-start",
            Scene::ChatSent => "chat-sent",
            Scene::Home => "home",
            Scene::HomeAway => "home-away",
            Scene::Collide => "collide",
            Scene::Queue => "queue",
            Scene::Morning => "morning",
            Scene::Win => "win",
            Scene::Rule => "rule",
            Scene::Permission => "permission",
            Scene::PermissionEdit => "permission-edit",
            Scene::PermissionDelete => "permission-delete",
            Scene::Guard => "guard",
            Scene::GuardServer => "guard-server",
            Scene::GuardText => "guard-text",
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
            Scene::Broke => "broke",
            Scene::BrokeSeeks => "broke-seeks",
            Scene::BrokeFound => "broke-found",
            Scene::BrokeUnsteady => "broke-unsteady",
            Scene::Why => "why",
            Scene::PrFailed => "pr-failed",
            Scene::PrGreen => "pr-green",
            Scene::PrTalk => "pr-talk",
            Scene::PrMerged => "pr-merged",
            Scene::PrForm => "pr-form",
            Scene::PrMends => "pr-mends",
            Scene::PrStopped => "pr-stopped",
            Scene::Road => "road",
            Scene::Looks => "looks",
            Scene::Variants => "variants",
            Scene::VariantsHome => "variants-home",
            Scene::VariantsChosen => "variants-chosen",
        }
    }

    pub fn named(name: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|scene| scene.name() == name)
    }

    pub fn is_home(self) -> bool {
        matches!(
            self,
            Scene::Home
                | Scene::HomeAway
                | Scene::Collide
                | Scene::Queue
                | Scene::Morning
                | Scene::VariantsHome
        )
    }

    pub fn has_a_collision(self) -> bool {
        self == Scene::Collide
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

    pub fn is_after_an_absence(self) -> bool {
        matches!(self, Scene::HomeAway | Scene::Morning)
    }

    fn has_points(self) -> bool {
        matches!(self, Scene::Return | Scene::ReturnBusy)
    }

    pub fn seeks_when_it_broke(self) -> bool {
        matches!(
            self,
            Scene::Broke | Scene::BrokeSeeks | Scene::BrokeFound | Scene::BrokeUnsteady
        )
    }

    pub fn has_a_board(self) -> bool {
        matches!(self, Scene::Board | Scene::BoardReport)
    }

    pub fn has_a_pr(self) -> bool {
        matches!(
            self,
            Scene::PrFailed
                | Scene::PrGreen
                | Scene::PrTalk
                | Scene::PrMerged
                | Scene::PrForm
                | Scene::PrMends
                | Scene::PrStopped
                | Scene::Road
        )
    }

    pub fn held_at() -> DateTime<Utc> {
        DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(HELD_AT)
    }

    fn star(self) -> &'static Role {
        match self {
            Scene::Chat | Scene::Rule => &splits::ROLE,
            Scene::ChatStart => &others::JUST_STARTED,
            Scene::ChatSent => &others::GIVEN_AT_ONCE,
            Scene::Home | Scene::HomeAway | Scene::Collide => &others::PAYMENTS,
            Scene::Queue | Scene::Morning => &splits::ROLE,
            Scene::Variants | Scene::VariantsHome => &splits::ROLE,
            Scene::VariantsChosen => &rested::READY,
            Scene::Win => &rested::WINNING,
            Scene::Permission => &invoices::ROLE,
            Scene::PermissionEdit => &offline::EDITING,
            Scene::PermissionDelete => &offline::DELETING,
            Scene::Guard => &offline::MERGING,
            Scene::GuardServer => &offline::RESTARTING,
            Scene::GuardText => &offline::SEEDING,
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
            Scene::Road => &rested::ON_THE_ROAD,
            Scene::Broke | Scene::BrokeSeeks | Scene::BrokeFound | Scene::BrokeUnsteady => {
                &broke::ROLE
            }
            Scene::Why => &why::ROLE,
            Scene::PrFailed
            | Scene::PrGreen
            | Scene::PrTalk
            | Scene::PrMerged
            | Scene::PrForm
            | Scene::PrMends
            | Scene::PrStopped
            | Scene::Looks => &rested::SENT,
        }
    }

    pub fn set(self) -> Staged {
        let now = Self::held_at();
        let star = self.star();
        let lead = beat::session_id(star.key);
        let mut events = cast::projects(now);
        let mut tellers = Vec::new();
        let mut turns = Vec::new();
        let is_away = self.is_after_an_absence();
        let company = match self {
            Scene::HomeAway => cast::who_rested(star),
            Scene::Queue => queue::AT_WORK.to_vec(),
            Scene::Morning => queue::AFTER_THE_NIGHT.to_vec(),
            Scene::VariantsHome => variants::AT_WORK.to_vec(),
            _ => cast::company(star),
        };
        for role in company {
            let mut teller = Teller::telling(role, now);
            if is_away {
                teller.rested();
            }
            teller.proves();
            events.extend(teller.take_events());
            if role.turn > 0 {
                let turn = Duration::from_secs(u64::from(role.turn));
                turns.push((teller.session_id(), turn));
            }
            tellers.push(teller);
        }
        let shown = (!self.is_home()).then_some(lead);
        events.extend(match self {
            Scene::Queue => queue::evening(now),
            Scene::Morning => queue::morning(now),
            Scene::Variants => variants::ready(star, now),
            Scene::VariantsHome => variants::at_work(star, now),
            Scene::VariantsChosen => variants::chosen(star, now),
            _ => Vec::new(),
        });
        let left = match self {
            Scene::Morning => queue::NIGHT,
            _ => rested::LEFT,
        };
        let left = TimeDelta::seconds(i64::from(left));
        let returns = match self.has_points() {
            true => Returns::of(&events, lead),
            false => Returns::default(),
        };
        Staged {
            events,
            shown,
            phone: shown.filter(|_| self.has_a_phone()),
            turns,
            left_at: is_away.then(|| now - left),
            player: Player::new(tellers, lead, star.cues),
            returns,
            task: (self == Scene::ChatSent).then_some(star.prompt),
        }
    }
}
