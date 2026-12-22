use super::script::{PastSession, ProjectSpec};
use crate::model::Effort;
use crate::project::Surface;
use crate::session::AgentStatus;

pub(super) const PROJECT: ProjectSpec = ProjectSpec {
    name: "pulse-ios",
    stack: "SwiftUI",
    surfaces: &[Surface::IosSim],
    max_slots: 2,
    tracks: &[],
    past: Some(PastSession {
        title: "Widget timeline refreshes after a workout sync",
        prompt: "The Home Screen widget shows stale rings until the app is opened. Reload its timeline when a workout sync finishes.",
        branch: "fix/widget-timeline-refresh",
        model: "Opus 5.5",
        effort: Effort::High,
        ended: AgentStatus::Done,
        minutes_ago: 95,
        diff: (46, 9, 3),
    }),
};
