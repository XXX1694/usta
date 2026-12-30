use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! define_id {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            pub fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            pub fn as_uuid(&self) -> Uuid {
                self.0
            }

            pub fn from_u128(value: u128) -> Self {
                Self(Uuid::from_u128(value))
            }

            pub fn as_u128(&self) -> u128 {
                self.0.as_u128()
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(text).map(Self)
            }
        }
    };
}

define_id!(SessionId);
define_id!(EventId);
define_id!(HandoffId);
define_id!(ProjectId);
define_id!(ActivityId);
define_id!(TerminalId);
define_id!(WindowId);
define_id!(QueueTaskId);
define_id!(VariantGroupId);
define_id!(RoutineId);
define_id!(SavedPromptId);

const SEEDS: [u64; 2] = [0xcbf2_9ce4_8422_2325, 0x6c62_272e_07bb_0142];
const PRIME: u64 = 0x0000_0100_0000_01b3;

impl EventId {
    pub fn derived(session: SessionId, name: &str) -> Self {
        let known = session.as_uuid();
        let half = |seed: u64| {
            let text = known.as_bytes().iter().chain(name.as_bytes());
            text.fold(seed, |mixed, byte| {
                (mixed ^ u64::from(*byte))
                    .wrapping_mul(PRIME)
                    .rotate_left(5)
            })
        };
        let [first, second] = SEEDS.map(half);
        let bytes = (u128::from(first) << 64 | u128::from(second)).to_be_bytes();
        Self(uuid::Builder::from_custom_bytes(bytes).into_uuid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_gives_one_id_in_a_session_and_another_in_the_next() {
        let (one, other) = (SessionId::new(), SessionId::new());
        assert_eq!(EventId::derived(one, "plan"), EventId::derived(one, "plan"));
        assert_ne!(
            EventId::derived(one, "plan"),
            EventId::derived(one, "plans")
        );
        assert_ne!(
            EventId::derived(one, "plan"),
            EventId::derived(other, "plan")
        );
    }
}
