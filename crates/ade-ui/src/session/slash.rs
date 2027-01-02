use ade_core::{Effort, ModelChoice};
use ade_words as say;
use gpui_kit::assets::IconName;

use crate::closed::Part;

const WITHOUT_XHIGH: [Effort; 4] = [Effort::Low, Effort::Medium, Effort::High, Effort::Max];
const XHIGH_MISSING_FAMILIES: [&str; 2] = ["opus", "sonnet"];
const XHIGH_MISSING_VERSIONS: [&str; 2] = ["4.6", "4-6"];

const COMPACT: &str = "/compact";
const REVIEW: &str = "/review";
const SECURITY: &str = "/security-review";
const INIT: &str = "/init";
const GOAL: &str = "/goal";
const EFFORT: &str = "/effort";
const BESIDE: &str = "/btw";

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
            .rposition(|level| *level <= effort)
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
    pub text: &'static str,
    pub icon: IconName,
}

pub const COMMANDS: [Command; 4] = [
    Command {
        text: COMPACT,
        icon: IconName::Layers,
    },
    Command {
        text: REVIEW,
        icon: IconName::Glasses,
    },
    Command {
        text: SECURITY,
        icon: IconName::ShieldCheck,
    },
    Command {
        text: INIT,
        icon: IconName::FilePen,
    },
];

pub const CLEAR: Command = Command {
    text: "/clear",
    icon: IconName::Trash,
};

impl Command {
    pub fn label(self) -> &'static str {
        match self.text {
            COMPACT => say::session::compact_context(),
            REVIEW => say::session::review_changes(),
            SECURITY => say::session::security_review(),
            INIT => say::session::write_claude_md(),
            GOAL => say::session::start_goal(),
            EFFORT => say::session::effort(),
            BESIDE => say::side_talk::ask(),
            _ => say::session::clear_it_all(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Goal,
    Effort,
    Beside,
    Run(Command),
    Clear,
}

impl Pick {
    pub fn command(self) -> Command {
        match self {
            Pick::Goal => Command {
                text: GOAL,
                icon: IconName::Target,
            },
            Pick::Effort => Command {
                text: EFFORT,
                icon: IconName::Gauge,
            },
            Pick::Beside => Command {
                text: BESIDE,
                icon: IconName::MessageCircleQuestionMark,
            },
            Pick::Run(command) => command,
            Pick::Clear => CLEAR,
        }
    }
}

fn every() -> impl Iterator<Item = Pick> {
    let beside = Part::SideTalk.is_open().then_some(Pick::Beside);
    [Pick::Goal, Pick::Effort]
        .into_iter()
        .chain(beside)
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
                .label()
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

pub fn model_command(model: ModelChoice) -> String {
    format!("/model {}", model.alias())
}

pub fn effort_command(effort: Effort) -> String {
    format!("/effort {}", effort.level())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_and_effort_become_claude_code_commands() {
        assert_eq!(model_command(ModelChoice::Fable), "/model fable");
        assert_eq!(effort_command(Effort::Xhigh), "/effort xhigh");
    }

    #[test]
    fn a_slider_position_lands_on_the_nearest_level() {
        let scale = Scale::FULL;
        assert_eq!(scale.at(0.0), Effort::Low);
        assert_eq!(scale.at(2.4), Effort::High);
        assert_eq!(scale.at(2.6), Effort::Xhigh);
        assert_eq!(scale.at(9.0), Effort::Max);
        assert_eq!(scale.at(-3.0), Effort::Low);
        assert_eq!(scale.at(f32::NAN), Effort::Low);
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
        assert_eq!(picks("/").len(), 8);
        assert_eq!(picks("/").last(), Some(&Pick::Clear));
        assert_eq!(picks("/co"), vec![Pick::Run(COMMANDS[0])]);
        assert_eq!(picks("/sec"), vec![Pick::Run(COMMANDS[2])]);
        assert_eq!(picks("/review"), vec![Pick::Run(COMMANDS[1])]);
        assert_eq!(picks("/go"), vec![Pick::Goal]);
        assert_eq!(picks("/btw"), vec![Pick::Beside]);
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
