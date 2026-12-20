use gpui_kit::assets::IconName;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub label: &'static str,
    pub alias: &'static str,
}

pub const MODELS: [Model; 4] = [
    Model {
        label: "Fable",
        alias: "fable",
    },
    Model {
        label: "Opus",
        alias: "opus",
    },
    Model {
        label: "Sonnet",
        alias: "sonnet",
    },
    Model {
        label: "Haiku",
        alias: "haiku",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

impl Effort {
    pub const ALL: [Effort; 5] = [
        Effort::Low,
        Effort::Medium,
        Effort::High,
        Effort::Xhigh,
        Effort::Max,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Effort::Low => "Low",
            Effort::Medium => "Medium",
            Effort::High => "High",
            Effort::Xhigh => "Extra high",
            Effort::Max => "Max",
        }
    }

    pub fn level(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
        }
    }

    pub fn command(self) -> String {
        format!("/effort {}", self.level())
    }

    pub fn hint(self) -> &'static str {
        match self {
            Effort::Low => "Quick and light",
            Effort::Medium => "Everyday work",
            Effort::High => "Careful and thorough",
            Effort::Xhigh => "Deep, for hard problems",
            Effort::Max => "Everything it has",
        }
    }

    pub fn index(self) -> usize {
        Effort::ALL
            .iter()
            .position(|effort| *effort == self)
            .unwrap_or_default()
    }

    pub fn at(position: f32) -> Effort {
        let last = Effort::ALL.len() - 1;
        let index = if position.is_finite() {
            position.round().clamp(0.0, last as f32) as usize
        } else {
            0
        };
        Effort::ALL[index]
    }
}

const WITHOUT_XHIGH: [Effort; 4] = [Effort::Low, Effort::Medium, Effort::High, Effort::Max];
const XHIGH_MISSING_FAMILIES: [&str; 2] = ["opus", "sonnet"];
const XHIGH_MISSING_VERSIONS: [&str; 2] = ["4.6", "4-6"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale(&'static [Effort]);

impl Scale {
    pub const FULL: Scale = Scale(&Effort::ALL);
    pub const WITHOUT_XHIGH: Scale = Scale(&WITHOUT_XHIGH);

    pub fn of(reported: Option<&str>) -> Scale {
        let Some(reported) = reported.map(str::to_lowercase) else {
            return Scale::FULL;
        };
        let family = XHIGH_MISSING_FAMILIES
            .iter()
            .any(|family| reported.contains(family));
        let version = XHIGH_MISSING_VERSIONS
            .iter()
            .any(|version| reported.contains(version));
        if family && version {
            Scale::WITHOUT_XHIGH
        } else {
            Scale::FULL
        }
    }

    pub fn levels(self) -> &'static [Effort] {
        self.0
    }

    pub fn last(self) -> f32 {
        self.0.len().saturating_sub(1) as f32
    }

    pub fn position(self, effort: Effort) -> f32 {
        self.0
            .iter()
            .rposition(|level| level.index() <= effort.index())
            .unwrap_or_default() as f32
    }

    pub fn at(self, position: f32) -> Effort {
        let index = if position.is_finite() {
            position.round().clamp(0.0, self.last()) as usize
        } else {
            0
        };
        self.0.get(index).copied().unwrap_or(Effort::Low)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub label: &'static str,
    pub text: &'static str,
    pub icon: IconName,
}

pub const COMMANDS: [Command; 4] = [
    Command {
        label: "Compact the context",
        text: "/compact",
        icon: IconName::Layers,
    },
    Command {
        label: "Review the changes",
        text: "/review",
        icon: IconName::Eye,
    },
    Command {
        label: "Security review",
        text: "/security-review",
        icon: IconName::ShieldCheck,
    },
    Command {
        label: "Write CLAUDE.md",
        text: "/init",
        icon: IconName::FilePen,
    },
];

pub const CLEAR: Command = Command {
    label: "Clear the conversation",
    text: "/clear",
    icon: IconName::Trash,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Goal,
    Effort,
    Run(Command),
    Clear,
}

impl Pick {
    pub fn command(self) -> Command {
        match self {
            Pick::Goal => Command {
                label: "Work until it is done",
                text: "/goal",
                icon: IconName::Target,
            },
            Pick::Effort => Command {
                label: "Change the effort",
                text: "/effort",
                icon: IconName::Gauge,
            },
            Pick::Run(command) => command,
            Pick::Clear => CLEAR,
        }
    }
}

fn every() -> impl Iterator<Item = Pick> {
    [Pick::Goal, Pick::Effort]
        .into_iter()
        .chain(COMMANDS.into_iter().map(Pick::Run))
        .chain([Pick::Clear])
}

pub fn named(query: &str) -> bool {
    let query = query.trim().trim_start_matches('/').to_lowercase();
    every().any(|pick| pick.command().text[1..].starts_with(&query))
}

pub fn picks(query: &str) -> Vec<Pick> {
    let query = query.trim().trim_start_matches('/').to_lowercase();
    let named: Vec<Pick> = every()
        .filter(|pick| pick.command().text[1..].starts_with(&query))
        .collect();
    if !named.is_empty() {
        return named;
    }
    every()
        .filter(|pick| {
            pick.command()
                .label
                .to_lowercase()
                .split_whitespace()
                .any(|word| word.starts_with(&query))
        })
        .collect()
}

pub fn slash_query(written: &str) -> Option<&str> {
    let query = written.strip_prefix('/')?;
    (!query.contains(char::is_whitespace)).then_some(written)
}

pub fn model_command(model: Model) -> String {
    format!("/model {}", model.alias)
}

pub fn current_model(reported: Option<&str>) -> Option<Model> {
    let reported = reported?.to_lowercase();
    MODELS
        .into_iter()
        .find(|model| reported.contains(model.alias))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reported_model_is_matched_by_its_alias() {
        assert_eq!(current_model(Some("Opus 5.5")), Some(MODELS[1]));
        assert_eq!(current_model(Some("claude-haiku-5-5")), Some(MODELS[3]));
        assert_eq!(current_model(Some("gpt")), None);
        assert_eq!(current_model(None), None);
    }

    #[test]
    fn model_and_effort_become_claude_code_commands() {
        assert_eq!(model_command(MODELS[0]), "/model fable");
        assert_eq!(Effort::Xhigh.command(), "/effort xhigh");
    }

    #[test]
    fn a_slider_position_lands_on_the_nearest_level() {
        assert_eq!(Effort::at(0.0), Effort::Low);
        assert_eq!(Effort::at(2.4), Effort::High);
        assert_eq!(Effort::at(2.6), Effort::Xhigh);
        assert_eq!(Effort::at(9.0), Effort::Max);
        assert_eq!(Effort::at(-3.0), Effort::Low);
        assert_eq!(Effort::at(f32::NAN), Effort::Low);
        for effort in Effort::ALL {
            assert_eq!(Effort::at(effort.index() as f32), effort);
        }
    }

    #[test]
    fn models_without_xhigh_drop_it_from_the_scale() {
        for reported in ["Opus 4.6", "claude-sonnet-4-6", "claude-opus-4-6[1m]"] {
            assert_eq!(
                Scale::of(Some(reported)),
                Scale::WITHOUT_XHIGH,
                "{reported}"
            );
        }
        for reported in [
            "Opus 5.5",
            "claude-fable-5-2",
            "Opus 4.7",
            "claude-haiku-5-5",
        ] {
            assert_eq!(Scale::of(Some(reported)), Scale::FULL, "{reported}");
        }
        assert_eq!(Scale::of(None), Scale::FULL);
    }

    #[test]
    fn a_level_the_model_lacks_sits_on_the_highest_level_below_it() {
        let short = Scale::WITHOUT_XHIGH;
        assert_eq!(short.last(), 3.0);
        assert_eq!(short.position(Effort::Xhigh), short.position(Effort::High));
        assert_eq!(short.at(short.position(Effort::Xhigh)), Effort::High);
        assert_eq!(short.at(3.0), Effort::Max);
        assert_eq!(short.at(f32::NAN), Effort::Low);
        for effort in Effort::ALL {
            assert_eq!(Scale::FULL.at(Scale::FULL.position(effort)), effort);
        }
    }

    #[test]
    fn typing_a_slash_lists_the_commands_that_match() {
        assert_eq!(picks("/").len(), 7);
        assert_eq!(picks("/").last(), Some(&Pick::Clear));
        assert_eq!(picks("/co"), vec![Pick::Run(COMMANDS[0])]);
        assert_eq!(picks("/sec"), vec![Pick::Run(COMMANDS[2])]);
        assert_eq!(picks("/review"), vec![Pick::Run(COMMANDS[1])]);
        assert_eq!(picks("/go"), vec![Pick::Goal]);
        assert_eq!(picks("/conv"), vec![Pick::Clear]);
        assert!(picks("/zzz").is_empty());
        assert!(named("/rev"));
        assert!(!named("/context"));
        assert_eq!(picks("/context"), vec![Pick::Run(COMMANDS[0])]);
    }

    #[test]
    fn the_list_opens_only_for_a_bare_slash_word() {
        assert_eq!(slash_query("/"), Some("/"));
        assert_eq!(slash_query("/comp"), Some("/comp"));
        assert_eq!(slash_query("/goal ship it"), None);
        assert_eq!(slash_query("fix /tmp"), None);
        assert_eq!(slash_query(""), None);
    }
}
