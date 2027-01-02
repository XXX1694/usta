use gpui_kit::Task;

use super::{Tracked, Watching};
use crate::cockpit::GitView;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::cockpit) struct Own {
    branch: String,
    base: String,
    head: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::cockpit) enum Work {
    #[default]
    Unknown,
    Waits(Own),
    Landed(Own),
}

impl Own {
    fn of(view: &GitView) -> Option<Self> {
        Some(Self {
            branch: view.snapshot.branch.clone()?,
            base: view.base.clone()?,
            head: view.snapshot.head.clone()?,
        })
        .filter(|own| own.branch != own.base)
    }

    fn is_on_the_same_branch(&self, other: &Self) -> bool {
        (&self.branch, &self.base) == (&other.branch, &other.base)
    }
}

impl Work {
    pub(in crate::cockpit) fn sees(self, view: &GitView) -> Self {
        let Some(now) = Own::of(view) else {
            return Self::Unknown;
        };
        if !view.is_counted {
            return self.kept_on(&now);
        }
        match self {
            _ if view.unmerged > 0 => Self::Waits(now),
            Self::Waits(own) if own == now => Self::Landed(own),
            Self::Landed(own) if own.is_on_the_same_branch(&now) => Self::Landed(own),
            _ => Self::Unknown,
        }
    }

    fn kept_on(self, now: &Own) -> Self {
        match &self {
            Self::Waits(own) | Self::Landed(own) if own.is_on_the_same_branch(now) => self,
            _ => Self::Unknown,
        }
    }

    pub(in crate::cockpit) fn has_landed(&self) -> bool {
        matches!(self, Self::Landed(_))
    }
}

impl Tracked {
    pub(in crate::cockpit) fn listening(listener: Task<()>) -> Self {
        Self {
            view: None,
            watch: Watching::Opening,
            loading: false,
            stale: false,
            missing: false,
            fault: None,
            first_head: None,
            work: Work::default(),
            _listener: listener,
        }
    }
}
