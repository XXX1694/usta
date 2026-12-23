use std::collections::HashSet;

use ade_core::{EventId, Picture};

use super::eye::Eye;
use super::plan::Plan;
use super::scale::Scale;
use super::who::Cast;

pub(super) struct Around<'a> {
    pub(super) picture: &'a Picture,
    pub(super) cast: &'a Cast,
    pub(super) marked: &'a HashSet<EventId>,
    pub(super) beside: &'a HashSet<EventId>,
    pub(super) found: Option<Option<EventId>>,
    pub(super) plan: &'a Plan<'a>,
    pub(super) scale: Scale,
    pub(super) eye: &'a Eye<'a>,
}
