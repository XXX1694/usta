use ade_words as say;

use crate::ids;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chapter {
    NewSessions,
    ClaudeCode,
    Connections,
    LocalModel,
    Look,
    Editor,
    Terminal,
    System,
    Projects,
    Usage,
    Usta,
    Here,
    Shortcuts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    To(Chapter),
    Search,
}

impl Chapter {
    pub const ALL: [Chapter; 13] = [
        Chapter::NewSessions,
        Chapter::ClaudeCode,
        Chapter::Connections,
        Chapter::LocalModel,
        Chapter::Look,
        Chapter::Editor,
        Chapter::Terminal,
        Chapter::System,
        Chapter::Projects,
        Chapter::Usage,
        Chapter::Usta,
        Chapter::Here,
        Chapter::Shortcuts,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Chapter::NewSessions => say::settings::new_sessions(),
            Chapter::ClaudeCode => say::settings::claude_code(),
            Chapter::Connections => say::connections::connections(),
            Chapter::LocalModel => say::settings::the_local_model(),
            Chapter::Look => say::settings::look(),
            Chapter::Editor => say::vim::editor(),
            Chapter::Terminal => say::settings::terminal(),
            Chapter::System => say::settings::system(),
            Chapter::Projects => say::settings::projects(),
            Chapter::Usage => say::usage::usage(),
            Chapter::Here => say::week::here(),
            Chapter::Usta => say::settings::usta(),
            Chapter::Shortcuts => say::settings::shortcuts(),
        }
    }

    pub fn island(self) -> &'static str {
        match self {
            Chapter::NewSessions => ids::SETTINGS_NEW_SESSIONS_CHAPTER,
            Chapter::ClaudeCode => ids::SETTINGS_CLAUDE_CODE_CHAPTER,
            Chapter::Connections => ids::SETTINGS_CONNECTIONS_CHAPTER,
            Chapter::LocalModel => ids::SETTINGS_LOCAL_MODEL_CHAPTER,
            Chapter::Look => ids::SETTINGS_LOOK_CHAPTER,
            Chapter::Editor => ids::SETTINGS_EDITOR_CHAPTER,
            Chapter::Terminal => ids::SETTINGS_TERMINAL_CHAPTER,
            Chapter::System => ids::SETTINGS_SYSTEM_CHAPTER,
            Chapter::Projects => ids::SETTINGS_PROJECTS_CHAPTER,
            Chapter::Usage => ids::SETTINGS_USAGE_CHAPTER,
            Chapter::Here => ids::SETTINGS_HERE_CHAPTER,
            Chapter::Usta => ids::SETTINGS_USTA_CHAPTER,
            Chapter::Shortcuts => ids::SETTINGS_SHORTCUTS_CHAPTER,
        }
    }

    pub fn way(self) -> &'static str {
        match self {
            Chapter::NewSessions => ids::SETTINGS_TO_NEW_SESSIONS,
            Chapter::ClaudeCode => ids::SETTINGS_TO_CLAUDE_CODE,
            Chapter::Connections => ids::SETTINGS_TO_CONNECTIONS,
            Chapter::LocalModel => ids::SETTINGS_TO_LOCAL_MODEL,
            Chapter::Look => ids::SETTINGS_TO_LOOK,
            Chapter::Editor => ids::SETTINGS_TO_EDITOR,
            Chapter::Terminal => ids::SETTINGS_TO_TERMINAL,
            Chapter::System => ids::SETTINGS_TO_SYSTEM,
            Chapter::Projects => ids::SETTINGS_TO_PROJECTS,
            Chapter::Usage => ids::SETTINGS_TO_USAGE,
            Chapter::Here => ids::SETTINGS_TO_HERE,
            Chapter::Usta => ids::SETTINGS_TO_USTA,
            Chapter::Shortcuts => ids::SETTINGS_TO_SHORTCUTS,
        }
    }
}
