use ade_core::{Ability, TaskSession};
use ade_words::{self as say, Tongue};
use gpui_kit::Action;
use gpui_kit::assets::IconName;

use super::*;
use crate::closed::{self, FOR_EVERYBODY, Part};

pub struct Command {
    pub part: Option<Part>,
    pub label: &'static str,
    pub icon: IconName,
    said: fn() -> &'static str,
    nick: Option<fn() -> &'static str>,
    also: Option<fn() -> &'static str>,
    pub aside: Option<String>,
    pub needs: Option<Ability>,
    pub action: fn() -> Box<dyn Action>,
}

pub(super) fn command(
    part: Option<Part>,
    label: fn() -> &'static str,
    icon: IconName,
    also: fn() -> &'static str,
    action: fn() -> Box<dyn Action>,
) -> Command {
    Command {
        part,
        label: label(),
        icon,
        said: label,
        nick: None,
        also: Some(also),
        aside: None,
        needs: None,
        action,
    }
}

impl Command {
    pub fn needs_a_file(&self) -> bool {
        code::NEED_A_FILE.contains(&(self.action)().name())
    }

    pub fn needs_a_linked_phone(&self) -> bool {
        (self.action)().partial_eq(&DisconnectPhone)
    }

    pub fn name(&self) -> &'static str {
        own::name_of(&*(self.action)())
    }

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

    pub(super) fn needing(mut self, ability: Ability) -> Self {
        self.needs = Some(ability);
        self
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
        part: FOR_EVERYBODY,
        label: say::commands::command_palette(),
        icon: IconName::Search,
        said: say::commands::command_palette,
        nick: None,
        also: None,
        aside: None,
        needs: None,
        action: || Box::new(OpenPalette),
    }
}

pub fn titled(name: &str) -> &'static str {
    let mut all = [the_palette()].into_iter().chain(every_command());
    let named = all.find(|command| command.name() == name);
    named.map_or("", |command| command.label)
}

pub fn commands() -> Vec<Command> {
    closed::open_commands(every_command())
}

pub fn commands_for(session: Option<&TaskSession>) -> Vec<Command> {
    let can = |command: &Command| {
        let needs = command.needs.zip(session);
        needs.is_none_or(|(ability, session)| session.can(ability))
    };
    commands().into_iter().filter(can).collect()
}

pub fn every_command() -> Vec<Command> {
    let all = vec![
        command(
            FOR_EVERYBODY,
            say::commands::new_session,
            IconName::SquarePen,
            say::commands::new_session_also,
            || Box::new(NewSession),
        ),
        command(
            FOR_EVERYBODY,
            say::queue::new_task,
            IconName::ListPlus,
            say::queue::new_task_also,
            || Box::new(NewTask),
        ),
        command(
            Some(Part::Variants),
            say::variants::compare_variants,
            IconName::Columns2,
            say::variants::find_compare,
            || Box::new(CompareVariants),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::copy_the_morning,
            IconName::Copy,
            say::commands::copy_the_morning_also,
            || Box::new(CopyMorning),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::copy_the_night_picture,
            IconName::Image,
            say::commands::copy_the_night_picture_also,
            || Box::new(CopyNightPicture),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::next_needs_you,
            IconName::Bell,
            say::commands::next_needs_you_also,
            || Box::new(NextNeedsYou),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::next_session,
            IconName::ArrowDown,
            say::commands::next_session_also,
            || Box::new(NextSession),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::previous_session,
            IconName::ArrowUp,
            say::commands::previous_session_also,
            || Box::new(PreviousSession),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::write_a_message,
            IconName::MessageSquare,
            say::commands::write_a_message_also,
            || Box::new(FocusComposer),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::permissions,
            IconName::ShieldCheck,
            say::commands::permissions_also,
            || Box::new(CycleMode),
        )
        .needing(Ability::PicksAMode),
        command(
            FOR_EVERYBODY,
            say::commands::model,
            IconName::Cpu,
            say::commands::model_also,
            || Box::new(CycleModel),
        )
        .needing(Ability::PicksAModel),
        command(
            FOR_EVERYBODY,
            say::commands::effort,
            IconName::Gauge,
            say::commands::effort_also,
            || Box::new(OpenEffort),
        )
        .needing(Ability::PicksAnEffort),
        command(
            FOR_EVERYBODY,
            say::commands::stop_agent,
            IconName::Square,
            say::commands::stop_agent_also,
            || Box::new(StopAgent),
        ),
        command(
            Some(Part::Phone),
            say::phone::send,
            IconName::Smartphone,
            say::phone::send_also,
            || Box::new(SendToPhone),
        )
        .needing(Ability::LivesOnThePhone),
        command(
            Some(Part::Phone),
            say::phone::disconnect_command,
            IconName::Smartphone,
            say::phone::disconnect_also,
            || Box::new(DisconnectPhone),
        )
        .needing(Ability::LivesOnThePhone),
        command(
            FOR_EVERYBODY,
            say::knowledge::save_a_decision,
            IconName::Bookmark,
            say::knowledge::save_a_decision_also,
            || Box::new(SaveDecision),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::changes,
            IconName::GitBranch,
            say::commands::changes_also,
            || Box::new(ShowChanges),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::preview,
            IconName::Smartphone,
            say::commands::preview_also,
            || Box::new(ShowPreview),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::device_board,
            IconName::Columns3,
            say::commands::device_board_also,
            || Box::new(ShowBoard),
        ),
        command(
            Some(Part::Point),
            say::point::point_at_an_element,
            IconName::SquareDashedMousePointer,
            say::point::point_also,
            || Box::new(PointAtElement),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::team,
            IconName::Users,
            say::commands::team_also,
            || Box::new(ShowTeam),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::terminal,
            IconName::Terminal,
            say::commands::terminal_also,
            || Box::new(ToggleTerminal),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::side_panel,
            IconName::PanelRightOpen,
            say::commands::side_panel_also,
            || Box::new(TogglePanel),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::projects,
            IconName::PanelLeftOpen,
            say::commands::sidebar_also,
            || Box::new(ToggleSidebar),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::commits,
            IconName::GitGraph,
            say::commands::commits_also,
            || Box::new(ToggleCommits),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::home,
            IconName::House,
            say::commands::home_also,
            || Box::new(GoHome),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::add_project,
            IconName::FolderPlus,
            say::commands::add_project_also,
            || Box::new(AddProject),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::settings,
            IconName::Settings,
            say::commands::settings_also,
            || Box::new(OpenSettings),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::update_usta,
            IconName::Download,
            say::commands::update_usta_also,
            || Box::new(LookForUpdate),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::sounds,
            IconName::Bell,
            say::commands::sounds_also,
            || Box::new(ToggleSounds),
        ),
        command(
            FOR_EVERYBODY,
            say::menu::about,
            IconName::Info,
            say::commands::about_also,
            || Box::new(ShowVersions),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::report_a_problem,
            IconName::Bug,
            say::commands::report_a_problem_also,
            || Box::new(ShowAbout),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::quit,
            IconName::X,
            say::commands::quit_also,
            || Box::new(Quit),
        ),
    ];
    let more = ide::commands()
        .into_iter()
        .chain(code::commands())
        .chain(lines::commands())
        .chain(areas::commands())
        .chain(text::commands())
        .chain(talk::commands())
        .chain(find::commands())
        .chain(requests::commands());
    let more = beside::commands().into_iter().chain(more);
    let more = bar::commands().into_iter().chain(more);
    all.into_iter().chain(more).collect()
}
