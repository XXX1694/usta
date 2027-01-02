use ade_project::KitKind;
use gpui_kit::ElementId;

use super::scoped;

pub const PROJECT_TABS: &str = "project-tabs";
pub const PROJECT_RUN: &str = "project-run";
pub const PROJECT_NEW_SESSION: &str = "project-new-session";
pub const PROJECT_SCROLL: &str = "project-scroll";
pub const PROJECT_OWN_LINE: &str = "project-own-line";
pub const PROJECT_PROBLEM: &str = "project-problem";
pub const PROJECT_USTA_WROTE: &str = "project-usta-wrote";
pub const PROJECT_STAYS_OUT: &str = "project-stays-out";
pub const PROJECT_INSTALL_HOOKS: &str = "project-install-hooks";
pub const RUN_SETUP: &str = "run-setup";
pub const RUN_DEV: &str = "run-dev";
pub const RUN_PREVIEW: &str = "run-preview";
pub const RUN_WAITING: &str = "run-waiting";
pub const RUN_APPROVE: &str = "run-approve";
pub const RUN_SAVE: &str = "run-save";
pub const CHECKS_STANDING: &str = "checks-standing";
pub const CHECKS_STILL_RUNNING: &str = "checks-still-running";
pub const CHECKS_APPROVE: &str = "checks-approve";
pub const CHECKS_REVOKE: &str = "checks-revoke";
pub const CHECKS_USE_SUGGESTED: &str = "checks-use-suggested";
pub const CHECKS_RETRIES: &str = "checks-retries";
pub const CHECKS_TIME_LIMIT: &str = "checks-time-limit";
pub const CHECK_NAME: &str = "check-name";
pub const CHECK_COMMAND: &str = "check-command";
pub const CHECK_ADD: &str = "check-add";
pub const CHECK_FORM: &str = "check-form";
pub const KIT_IMPORT: &str = "kit-import";
pub const KIT_NAME: &str = "kit-name";
pub const KIT_DESCRIPTION: &str = "kit-description";
pub const KIT_BODY: &str = "kit-body";
pub const KIT_MODEL: &str = "kit-model";
pub const KIT_KEEP: &str = "kit-keep";
pub const KIT_SAVE: &str = "kit-save";
pub const KIT_CANCEL: &str = "kit-cancel";
pub const KIT_NOTE: &str = "kit-note";
pub const IMPORT_SAVE: &str = "import-save";
pub const IMPORT_CANCEL: &str = "import-cancel";

pub fn suggestion_use(field: &'static str) -> ElementId {
    scoped("suggestion-use", field.to_owned())
}

pub fn check_listed(scope: &'static str, name: &str) -> ElementId {
    scoped(scope, format!("check {name}"))
}

pub fn check_row(name: &str) -> ElementId {
    scoped("check-row", name.to_owned())
}

pub fn check_remove(name: &str) -> ElementId {
    scoped("check-remove", name.to_owned())
}

pub fn kit_new(kind: KitKind) -> &'static str {
    match kind {
        KitKind::Agent => "kit-new-agent",
        KitKind::Skill => "kit-new-skill",
    }
}

pub fn kit_add(kind: KitKind) -> &'static str {
    match kind {
        KitKind::Agent => "kit-add-agent",
        KitKind::Skill => "kit-add-skill",
    }
}

pub fn check_name(name: &str) -> ElementId {
    scoped("check-title", name.to_owned())
}

pub fn kit_row(kind: &'static str, name: &str) -> ElementId {
    ElementId::from((scoped("kit-row", name.to_owned()), kind))
}

pub fn kit_edit(kind: &'static str, name: &str) -> ElementId {
    ElementId::from((scoped("kit-edit", name.to_owned()), kind))
}

pub fn kit_remove(kind: &'static str, name: &str) -> ElementId {
    ElementId::from((scoped("kit-remove", name.to_owned()), kind))
}

pub fn import_row(source: &str) -> ElementId {
    scoped("import-row", source.to_owned())
}

pub fn import_include(source: &str) -> ElementId {
    scoped("import-include", source.to_owned())
}

pub fn import_name(source: &str) -> ElementId {
    scoped("import-name", source.to_owned())
}

pub fn import_description(source: &str) -> ElementId {
    scoped("import-description", source.to_owned())
}

pub fn check_command(name: &str) -> ElementId {
    scoped("check-command", name.to_owned())
}

pub fn run_command(label: &str) -> ElementId {
    scoped("run-command", label.to_owned())
}
