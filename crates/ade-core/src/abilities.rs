use crate::guest::{Can, SettingKind};
use crate::session::{AgentKind, TaskSession};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ability {
    TalksInTheChat,
    TakesPictures,
    PicksAMode,
    PicksAModel,
    PicksAnEffort,
    Plans,
    TellsItsRoom,
    TellsItsPrice,
    TellsThePlanLeft,
    GoesOnAfterItsEnd,
    HasCommands,
    HasATerminal,
    LivesOnThePhone,
    TriesVariants,
    WorksInTheQueue,
    KeepsAGoal,
    HasHelpers,
    Compacts,
    AnswersBeside,
    GoesOnApart,
    KeepsRules,
}

use Ability::{
    AnswersBeside, Compacts, GoesOnAfterItsEnd, GoesOnApart, HasATerminal, HasCommands, HasHelpers,
    KeepsAGoal, KeepsRules, LivesOnThePhone, PicksAMode, PicksAModel, PicksAnEffort, Plans,
    TakesPictures, TalksInTheChat, TellsItsPrice, TellsItsRoom, TellsThePlanLeft, TriesVariants,
    WorksInTheQueue,
};

impl Ability {
    pub const ALL: [Ability; 21] = [
        TalksInTheChat,
        TakesPictures,
        PicksAMode,
        PicksAModel,
        PicksAnEffort,
        Plans,
        TellsItsRoom,
        TellsItsPrice,
        TellsThePlanLeft,
        GoesOnAfterItsEnd,
        HasCommands,
        HasATerminal,
        LivesOnThePhone,
        TriesVariants,
        WorksInTheQueue,
        KeepsAGoal,
        HasHelpers,
        Compacts,
        AnswersBeside,
        GoesOnApart,
        KeepsRules,
    ];

    fn is_of(self, can: &Can) -> bool {
        match self {
            TalksInTheChat => true,
            TakesPictures => can.takes_pictures,
            PicksAMode => can.setting(SettingKind::Mode).is_some(),
            PicksAModel => can.setting(SettingKind::Model).is_some(),
            PicksAnEffort => can.setting(SettingKind::Effort).is_some(),
            Plans => can.plans,
            TellsItsRoom => can.tells_its_room,
            TellsItsPrice => can.tells_its_price,
            GoesOnAfterItsEnd => can.goes_on,
            HasCommands => !can.commands.is_empty(),
            TellsThePlanLeft | HasATerminal | LivesOnThePhone | TriesVariants | WorksInTheQueue
            | KeepsAGoal | HasHelpers | Compacts | AnswersBeside | GoesOnApart | KeepsRules => {
                false
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Abilities<'a> {
    agent: AgentKind,
    can: Option<&'a Can>,
}

impl<'a> Abilities<'a> {
    pub fn of(session: &'a TaskSession) -> Self {
        Self {
            agent: session.agent,
            can: session.guest.as_ref().map(|guest| &guest.can),
        }
    }

    pub fn has(self, ability: Ability) -> bool {
        match (self.agent, self.can) {
            (AgentKind::Claude, _) => true,
            (AgentKind::Codex | AgentKind::Shell, _) => ability == HasATerminal,
            (AgentKind::Acp, Some(can)) => ability.is_of(can),
            (AgentKind::Acp, None) => ability == TalksInTheChat,
        }
    }
}

impl TaskSession {
    pub fn can(&self, ability: Ability) -> bool {
        Abilities::of(self).has(ability)
    }

    pub fn talks_in_the_chat(&self) -> bool {
        self.can(TalksInTheChat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guest::{Guest, GuestCommand, Setting, SettingChoice};

    fn session(can: Can) -> TaskSession {
        let guest = Guest {
            can,
            ..Guest::named("gemini", "Gemini CLI")
        };
        TaskSession::new("Cart", "", "/work/shop").with_guest(guest)
    }

    fn setting(kind: SettingKind, choices: usize) -> Setting {
        let choice = |number: usize| SettingChoice {
            value: format!("v{number}"),
            name: format!("V {number}"),
        };
        Setting {
            id: Some(format!("{kind:?}")),
            kind,
            now: "v0".to_owned(),
            choices: (0..choices).map(choice).collect(),
            ..Setting::default()
        }
    }

    fn abilities(session: &TaskSession) -> Vec<Ability> {
        let all = Ability::ALL.into_iter();
        all.filter(|ability| session.can(*ability)).collect()
    }

    #[test]
    fn an_agent_that_told_nothing_only_talks() {
        assert_eq!(abilities(&session(Can::default())), [TalksInTheChat]);
        let claude = TaskSession::new("Cart", "", "/work/shop");
        assert_eq!(abilities(&claude), Ability::ALL);
        let shell = claude.with_agent(AgentKind::Shell);
        assert_eq!(abilities(&shell), [HasATerminal]);
    }

    #[test]
    fn what_an_agent_told_once_stays() {
        let mut can = Can {
            plans: true,
            settings: vec![
                setting(SettingKind::Mode, 2),
                setting(SettingKind::Model, 1),
            ],
            ..Can::default()
        };
        can.learns(Can {
            commands: vec![GuestCommand {
                name: "init".to_owned(),
                about: String::new(),
            }],
            settings: vec![setting(SettingKind::Mode, 3)],
            ..Can::default()
        });
        can.learns(Can::default());
        assert_eq!(can.settings.len(), 2, "a setting is replaced by its name");
        let known = abilities(&session(can));
        assert_eq!(known, [TalksInTheChat, PicksAMode, Plans, HasCommands]);
    }

    #[test]
    fn nothing_that_only_claude_has_comes_from_another_agent() {
        let everything = Can {
            takes_pictures: true,
            goes_on: true,
            plans: true,
            tells_its_room: true,
            tells_its_price: true,
            settings: [SettingKind::Mode, SettingKind::Model, SettingKind::Effort]
                .map(|kind| setting(kind, 2))
                .to_vec(),
            commands: vec![GuestCommand {
                name: "init".to_owned(),
                about: String::new(),
            }],
        };
        let known = abilities(&session(everything));
        let of_claude = [
            TellsThePlanLeft,
            HasATerminal,
            LivesOnThePhone,
            TriesVariants,
            WorksInTheQueue,
            KeepsAGoal,
            HasHelpers,
            Compacts,
            AnswersBeside,
            GoesOnApart,
            KeepsRules,
        ];
        assert_eq!(known.len() + of_claude.len(), Ability::ALL.len());
        assert!(!known.iter().any(|ability| of_claude.contains(ability)));
    }
}
