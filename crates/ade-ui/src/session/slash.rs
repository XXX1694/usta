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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub label: &'static str,
    pub text: &'static str,
    pub icon: IconName,
}

pub const COMMANDS: [Command; 6] = [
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
    Command {
        label: "Stop the goal",
        text: "/goal clear",
        icon: IconName::CircleX,
    },
    Command {
        label: "Clear the conversation",
        text: "/clear",
        icon: IconName::Trash,
    },
];

pub fn model_command(model: Model) -> String {
    format!("/model {}", model.alias)
}

pub fn current_model(reported: Option<&str>) -> Option<Model> {
    let reported = reported?.to_lowercase();
    MODELS
        .into_iter()
        .find(|model| reported.contains(model.alias))
}

pub fn goal_command(text: &str) -> Option<String> {
    let condition = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!condition.is_empty()).then(|| format!("/goal {condition}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_goal_is_the_written_text_on_one_line() {
        assert_eq!(
            goal_command("  make the tests pass\nand push  "),
            Some("/goal make the tests pass and push".to_owned())
        );
        assert_eq!(goal_command(" \n\t "), None);
    }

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
}
