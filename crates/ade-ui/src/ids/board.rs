use gpui_kit::ElementId;

use super::scoped;

pub const PAGE_TITLE: &str = "page-title";
pub const PAGE_EDGE: &str = "page-edge";
pub const BOARD_GONE: &str = "board-gone";
pub const BOARD_EMPTY: &str = "board-empty";
pub const BOARD_SCROLL: &str = "board-scroll";
pub const BOARD_NAMES: &str = "board-names";
pub const BOARD_BACK: &str = "board-back";
pub const BOARD_QUEUE: &str = "board-queue";
pub const BOARD_STOP: &str = "board-stop";
pub const BOARD_GIVE: &str = "board-give";
pub const BOARD_AGAIN: &str = "board-again";
pub const BOARD_PAGE: &str = "board-page";
pub const BOARD_CONCLUSION: &str = "board-conclusion";
pub const BOARD_EARLIER_ALL: &str = "board-earlier-all";
pub const BOARD_START: &str = "board-start";
pub const BOARD_START_TROUBLE: &str = "board-start-trouble";
pub const BOARD_SCENARIO: &str = "board-scenario";
pub const BOARD_ADD_VARIANT: &str = "board-add-variant";
pub const BOARD_NEW_SCENARIO: &str = "board-new-scenario";
pub const BOARD_TOTAL: &str = "board-total";
pub const PREVIEW_BOARD: &str = "preview-board";
pub const SCENARIOS: &str = "scenarios";
pub const SCENARIOS_NONE: &str = "scenarios-none";
pub const SCENARIOS_PROBLEM: &str = "scenarios-problem";

pub fn board_lane(lane: usize) -> ElementId {
    scoped("board-lane", lane.to_string())
}

pub fn board_lane_tool(lane: usize, tool: &str) -> ElementId {
    scoped("board-lane", format!("{lane}-{tool}"))
}

pub fn board_step(step: usize) -> ElementId {
    scoped("board-step", step.to_string())
}

pub fn board_step_detail(step: usize) -> ElementId {
    scoped("board-step-detail", step.to_string())
}

pub fn board_cell(step: usize, lane: usize) -> ElementId {
    scoped("board-cell", format!("{step}-{lane}"))
}

pub fn board_still(step: usize, lane: usize) -> ElementId {
    scoped("board-still", format!("{step}-{lane}"))
}

pub fn board_sideways(row: &str) -> ElementId {
    scoped("board-sideways", row.to_owned())
}

pub fn board_evidence(lane: usize) -> ElementId {
    scoped("board-evidence", lane.to_string())
}

pub fn board_film(lane: usize) -> ElementId {
    scoped("board-film", lane.to_string())
}

pub fn board_difference(at: usize) -> ElementId {
    scoped("board-difference", at.to_string())
}

pub fn board_earlier(run: &str) -> ElementId {
    scoped("board-earlier", run.to_owned())
}

pub fn board_earlier_entry(run: &str) -> ElementId {
    scoped("board-earlier-entry", run.to_owned())
}

pub fn board_device(device: &str) -> ElementId {
    scoped("board-device", device.to_owned())
}

pub fn board_device_row(device: &str) -> ElementId {
    scoped("board-device-row", device.to_owned())
}

pub fn board_variant(variant: usize, part: &str) -> ElementId {
    scoped("board-variant", format!("{variant}-{part}"))
}

pub fn board_secret(name: &str) -> ElementId {
    scoped("board-secret", name.to_owned())
}

pub fn scenario(file: &str) -> ElementId {
    scoped("scenario", file.to_owned())
}

pub fn scenario_run(file: &str) -> ElementId {
    scoped("scenario-run", file.to_owned())
}
