use std::path::Path;

use gpui_kit::ElementId;

use super::scoped;

pub const REFUSAL_QUIT: &str = "refusal-quit";
pub const REFUSAL_MARK: &str = "refusal-mark";
pub const ABOUT_WING: &str = "about-wing";
pub const ABOUT_REPORT: &str = "about-report";
pub const REPORT: &str = "report";
pub const REPORT_KIND: &str = "report-kind";
pub const REPORT_WORDS: &str = "report-words";
pub const REPORT_KEY: &str = "report-key";
pub const REPORT_TOLD: &str = "report-told";
pub const REPORT_GOES_ON: &str = "report-goes-on";
pub const REPORT_PUT_BACK: &str = "report-put-back";
pub const REPORT_OPEN: &str = "report-open";
pub const REPORT_COPY: &str = "report-copy";
pub const REPORT_CANCEL: &str = "report-cancel";
pub const REPORT_COPIED: &str = "report-copied";

pub fn report_group(name: &str) -> ElementId {
    scoped("report-group", name.to_owned())
}

pub fn report_drop(name: &str) -> ElementId {
    scoped("report-drop", name.to_owned())
}

pub const ABOUT_DONE: &str = "about-done";
pub const NEWS: &str = "news";
pub const NEWS_MORE: &str = "news-more";
pub const NEWS_REST: &str = "news-rest";
pub const NEWS_DONE: &str = "news-done";
pub const RELEASE_FRAME: &str = "release-frame";
pub const RELEASE_NEWS: &str = "release-news";
pub const QUESTION_NOTE: &str = "question-note";
pub const QUESTION_TOLD: &str = "question-told";
pub const QUESTION_ANSWER: &str = "question-answer";
pub const QUESTION_CANCEL: &str = "question-cancel";
pub const QUESTION_OTHER: &str = "question-other";
pub const QUESTION_NAME: &str = "question-name";

pub const NEW_SESSION_FORM: &str = "new-session-form";
pub const NEW_SESSION_TASK: &str = "new-session-task";
pub const NEW_SESSION_PROJECT: &str = "new-session-project";
pub const NEW_SESSION_AGENT: &str = "new-session-agent";
pub const NEW_SESSION_AGENTS: &str = "new-session-agents";
pub const NEW_SESSION_OWN: &str = "new-session-own";
pub const NEW_SESSION_OWN_REMOVE: &str = "new-session-own-remove";
pub const NEW_SESSION_OWN_NAME: &str = "new-session-own-name";
pub const NEW_SESSION_OWN_LINE: &str = "new-session-own-line";
pub const NEW_SESSION_LOOK_AGAIN: &str = "new-session-look-again";
pub const NEW_SESSION_MODE: &str = "new-session-mode";
pub const NEW_SESSION_MODEL: &str = "new-session-model";
pub const NEW_SESSION_EFFORT: &str = "new-session-effort";
pub const NEW_SESSION_ORCHESTRATOR: &str = "new-session-orchestrator";
pub const NEW_SESSION_CHOICES: &str = "new-session-choices";
pub const NEW_SESSION_FEWER: &str = "new-session-fewer";
pub const NEW_SESSION_IN_THE_WAY: &str = "new-session-in-the-way";
pub const NEW_SESSION_MEND: &str = "new-session-mend";
pub const NEW_SESSION_CONSOLE: &str = "new-session-console";
pub const NEW_SESSION_START: &str = "new-session-start";
pub const NEW_SESSION_PLACE: &str = "new-session-place";
pub const NEW_SESSION_PLACE_TABS: &str = "new-session-place-tabs";
pub const NEW_SESSION_BRANCH: &str = "new-session-branch";
pub const NEW_SESSION_SETUP: &str = "new-session-setup";
pub const NEW_SESSION_FAULT: &str = "new-session";
pub const NEW_SESSION_CANCEL: &str = "new-session-cancel";
pub const NEW_SESSION_REMARK: &str = "new-session-remark";
pub const NEW_SESSION_FROM_ISSUE: &str = "new-session-from-issue";
pub const NEW_SESSION_PICKS: &str = "new-session-picks";
pub const NEW_SESSION_PICKS_LIST: &str = "new-session-picks-list";
pub const NEW_SESSION_PICKS_FIND: &str = "new-session-picks-find";
pub const NEW_SESSION_PICKS_ALL: &str = "new-session-picks-all";
pub const NEW_SESSION_PICKS_BACK: &str = "new-session-picks-back";
pub const NEW_SESSION_PICKS_TOLD: &str = "new-session-picks-told";
pub const NEW_SESSION_ISSUE: &str = "new-session-issue";
pub const NEW_SESSION_ISSUE_TEXT: &str = "new-session-issue-text";
pub const NEW_SESSION_ISSUE_TOLD: &str = "new-session-issue-told";
pub const NEW_SESSION_ISSUE_WHOLE: &str = "new-session-issue-whole";
pub const NEW_SESSION_ISSUE_AWAY: &str = "new-session-issue-away";
pub const NEW_SESSION_ISSUE_MEND: &str = "new-session-issue-mend";

pub const SETTINGS: &str = "settings";

pub fn trusted_folder(folder: &Path) -> ElementId {
    scoped("trusted-folder", folder.to_string_lossy().into_owned())
}

pub fn trusted_forget(folder: &Path) -> ElementId {
    scoped("trusted-forget", folder.to_string_lossy().into_owned())
}

pub fn setting(title: &str) -> ElementId {
    scoped("setting", title.to_owned())
}

pub fn setting_name(title: &str) -> ElementId {
    scoped("setting-name", title.to_owned())
}

pub const SETTINGS_SCROLL: &str = "settings-scroll";
pub const SETTINGS_LEAVE: &str = "settings-leave";
pub const SETTINGS_NO_LINES: &str = "settings-no-lines";
pub const SETTINGS_LID_MORE: &str = "settings-lid-more";
pub const SETTINGS_LID_POPOVER: &str = "settings-lid-popover";
pub const SETTINGS_LID_TOLD: &str = "settings-lid-told";
pub const SETTINGS_LID_GOES_ON: &str = "settings-lid-goes-on";
pub const SETTINGS_RESET_SEARCH: &str = "settings-reset-search";
pub const SETTINGS_INSTALL_AGAIN: &str = "settings-install-again";
pub const SETTINGS_TRUSTED: &str = "settings-trusted";
pub const SETTINGS_TRUSTED_LIST: &str = "settings-trusted-list";
pub const SETTINGS_COUNT: &str = "settings-count";
pub const SETTINGS_HOW_MANY: &str = "settings-how-many";
pub const COUNT_TOLD: &str = "count-told";
pub const SETTINGS_SOUNDS: &str = "settings-sounds";
pub const SETTINGS_LISTEN: &str = "settings-listen";
pub const SETTINGS_MAC_NOTES: &str = "settings-mac-notes";
pub const SETTINGS_FAULT: &str = "settings";
pub const SETTINGS_VERSION: &str = "settings-version";
pub const SETTINGS_RELEASE: &str = "settings-release";
pub const SETTINGS_HISTORY: &str = "settings-history";
pub const SETTINGS_LOG: &str = "settings-log";
pub const SETTINGS_RELEASES: &str = "settings-releases";
pub const SETTINGS_UPDATES_ITSELF: &str = "settings-updates-itself";
pub const SETTINGS_MODE: &str = "settings-mode";
pub const SETTINGS_MODEL: &str = "settings-model";
pub const SETTINGS_EFFORT: &str = "settings-effort";
pub const SETTINGS_SMALL: &str = "settings-small";
pub const SETTINGS_SMALL_MODEL: &str = "settings-small-model";
pub const SETTINGS_SMALL_TOLD: &str = "settings-small-told";
pub const SETTINGS_ORCHESTRATOR: &str = "settings-orchestrator";
pub const SETTINGS_DEVICE_TOOLS: &str = "settings-device-tools";
pub const SETTINGS_ASKS_BEFORE_FINAL: &str = "settings-asks-before-final";
pub const SETTINGS_OPTION_META: &str = "settings-option-meta";
pub const SETTINGS_VIM: &str = "settings-vim";
pub const SETTINGS_REDUCE_MOTION: &str = "settings-reduce-motion";
pub const SETTINGS_MOTION_SYSTEM: &str = "settings-motion-system";
pub const SETTINGS_SYSTEM_NOTES: &str = "settings-system-notes";
pub const SETTINGS_LID_CLOSED: &str = "settings-lid-closed";
pub const SETTINGS_MENU_BAR: &str = "settings-menu-bar";
pub const SETTINGS_THEME: &str = "settings-theme";
pub const SETTINGS_BY_DAY: &str = "settings-by-day";
pub const SETTINGS_BY_NIGHT: &str = "settings-by-night";
pub const SETTINGS_FOLLOWS_MACOS: &str = "settings-follows-macos";
pub const SETTINGS_TEXT_SIZE: &str = "settings-text-size";
pub const SETTINGS_TONGUE: &str = "settings-tongue";
pub const SETTINGS_ACCENT: &str = "settings-accent";
pub const SETTINGS_FONT: &str = "settings-font";
pub const SETTINGS_ADD_THEME: &str = "settings-add-theme";
pub const SETTINGS_SAVE_THEME: &str = "settings-save-theme";
pub const SETTINGS_COMMUNITY_THEMES: &str = "settings-community-themes";
pub const SETTINGS_DENSITY: &str = "settings-density";
pub const SETTINGS_GLASS: &str = "settings-glass";
pub const SETTINGS_TEXT_SMALLER: &str = "settings-text-smaller";
pub const SETTINGS_TEXT_LARGER: &str = "settings-text-larger";
pub const SETTINGS_FONT_SIZE: &str = "settings-font-size";
pub const SETTINGS_FONT_SMALLER: &str = "settings-font-smaller";
pub const SETTINGS_FONT_LARGER: &str = "settings-font-larger";

pub fn news_film(name: &'static str) -> ElementId {
    scoped(NEWS, name.to_owned())
}
