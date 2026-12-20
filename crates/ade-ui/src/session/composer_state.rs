use std::collections::{HashMap, VecDeque};
use std::time::Instant;

use ade_core::SessionId;
use gpui_kit::component::slider::SliderState;
use gpui_kit::{Entity, FocusHandle, Task};

use super::goal::Goal;
use super::slash::Effort;

pub struct EffortState {
    pub applied: HashMap<SessionId, Effort>,
    pub slider: Entity<SliderState>,
    pub focus: FocusHandle,
    pub open: bool,
    pub preview: Option<Effort>,
    pub pointer: bool,
}

impl EffortState {
    pub fn new(slider: Entity<SliderState>, focus: FocusHandle) -> Self {
        Self {
            applied: HashMap::new(),
            slider,
            focus,
            open: false,
            preview: None,
            pointer: false,
        }
    }

    pub fn close(&mut self) {
        self.open = false;
        self.preview = None;
    }
}

#[derive(Default)]
pub struct SlashState {
    pub pick: usize,
    pub chosen: bool,
    pub closed: Option<String>,
}

impl SlashState {
    pub fn restart(&mut self) {
        self.pick = 0;
        self.chosen = false;
    }
}

#[derive(Default)]
pub struct GoalState {
    pub mode: bool,
    pub active: HashMap<SessionId, Goal>,
    pub clock: Option<Task<()>>,
}

#[derive(Default)]
pub struct QueueState {
    pub pending: HashMap<SessionId, VecDeque<String>>,
    pub awaiting: HashMap<SessionId, Instant>,
}
