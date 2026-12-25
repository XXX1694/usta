use ade_words::{self as say, Tongue};
use gpui_kit::Action;
use gpui_kit::assets::IconName;

use super::*;
use crate::closed;

pub struct Command {
    pub label: &'static str,
    pub icon: IconName,
    said: fn() -> &'static str,
    nick: Option<fn() -> &'static str>,
    also: Option<fn() -> &'static str>,
    pub aside: Option<String>,
    pub action: fn() -> Box<dyn Action>,
}

pub(super) fn command(
    label: fn() -> &'static str,
    icon: IconName,
    also: fn() -> &'static str,
    action: fn() -> Box<dyn Action>,
) -> Command {
    Command {
        label: label(),
        icon,
        said: label,
        nick: None,
        also: Some(also),
        aside: None,
        action,
    }
}

impl Command {
    pub fn keywords(&self) -> Vec<&'static str> {
        let Some(also) = self.also else {
            return Vec::new();
        };
        let mut words: Vec<&'static str> = also().split(' ').collect();
        if say::tongue() != Tongue::English {
            words.extend(say::said_in(Tongue::English, also).split(' '));
        }
        words
    }

    pub(super) fn called(mut self, nick: fn() -> &'static str) -> Self {
        self.nick = Some(nick);
        self
    }

    pub fn other_names(&self) -> Vec<&'static str> {
        let english = say::said_in(Tongue::English, self.said);
        let nick = self.nick.map(|nick| nick());
        nick.into_iter().chain([english]).collect()
    }
}

pub fn the_palette() -> Command {
    Command {
        label: say::commands::command_palette(),
        icon: IconName::Search,
        said: say::commands::command_palette,
        nick: None,
        also: None,
        aside: None,
        action: || Box::new(OpenPalette),
    }
}

pub fn commands() -> Vec<Command> {
    let all = vec![
        command(
            say::commands::new_session,
            IconName::SquarePen,
            say::commands::new_session_also,
            || Box::new(NewSession),
        ),
        command(
            say::commands::next_needs_you,
            IconName::Bell,
            say::commands::next_needs_you_also,
            || Box::new(NextNeedsYou),
        ),
        command(
            say::commands::next_session,
            IconName::ArrowDown,
            say::commands::next_session_also,
            || Box::new(NextSession),
        ),
        command(
            say::commands::previous_session,
            IconName::ArrowUp,
            say::commands::previous_session_also,
            || Box::new(PreviousSession),
        ),
        command(
            say::commands::write_a_message,
            IconName::MessageSquare,
            say::commands::write_a_message_also,
            || Box::new(FocusComposer),
        ),
        command(
            say::commands::permissions,
            IconName::ShieldCheck,
            say::commands::permissions_also,
            || Box::new(CycleMode),
        ),
        command(
            say::commands::model,
            IconName::Cpu,
            say::commands::model_also,
            || Box::new(CycleModel),
        ),
        command(
            say::commands::effort,
            IconName::Gauge,
            say::commands::effort_also,
            || Box::new(OpenEffort),
        ),
        command(
            say::commands::stop_agent,
            IconName::Square,
            say::commands::stop_agent_also,
            || Box::new(StopAgent),
        ),
        command(
            say::commands::changes,
            IconName::GitBranch,
            say::commands::changes_also,
            || Box::new(ShowChanges),
        ),
        command(
            say::commands::preview,
            IconName::Smartphone,
            say::commands::preview_also,
            || Box::new(ShowPreview),
        ),
        command(
            say::commands::device_board,
            IconName::Columns3,
            say::commands::device_board_also,
            || Box::new(ShowBoard),
        ),
        command(
            say::commands::team,
            IconName::Users,
            say::commands::team_also,
            || Box::new(ShowTeam),
        ),
        command(
            say::commands::terminal,
            IconName::Terminal,
            say::commands::terminal_also,
            || Box::new(ToggleTerminal),
        ),
        command(
            say::commands::side_panel,
            IconName::PanelRightOpen,
            say::commands::side_panel_also,
            || Box::new(TogglePanel),
        ),
        command(
            say::commands::sidebar,
            IconName::PanelLeftOpen,
            say::commands::sidebar_also,
            || Box::new(ToggleSidebar),
        ),
        command(
            say::commands::commits,
            IconName::GitGraph,
            say::commands::commits_also,
            || Box::new(ToggleCommits),
        ),
        command(
            say::commands::home,
            IconName::House,
            say::commands::home_also,
            || Box::new(GoHome),
        ),
        command(
            say::commands::add_project,
            IconName::FolderPlus,
            say::commands::add_project_also,
            || Box::new(AddProject),
        ),
        command(
            say::commands::settings,
            IconName::Settings,
            say::commands::settings_also,
            || Box::new(OpenSettings),
        ),
        command(
            say::commands::report_a_problem,
            IconName::Bug,
            say::commands::report_a_problem_also,
            || Box::new(ShowAbout),
        ),
        command(
            say::commands::quit,
            IconName::X,
            say::commands::quit_also,
            || Box::new(Quit),
        ),
    ];
    closed::open_commands(all.into_iter().chain(ide::commands()))
}
