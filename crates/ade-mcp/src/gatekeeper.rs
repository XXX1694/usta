use serde::{Deserialize, Serialize};

pub const FAILURE_CAPTURES: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    FailureCapture,
    FinalDesignReview,
}

impl Reason {
    pub const ALL: [Reason; 2] = [Reason::FailureCapture, Reason::FinalDesignReview];

    pub fn name(self) -> &'static str {
        match self {
            Reason::FailureCapture => "failure_capture",
            Reason::FinalDesignReview => "final_design_review",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    Idle,
    Navigating,
    FailureSeen,
    Passed,
    Closed,
}

impl Phase {
    pub const ALL: [Phase; 5] = [
        Phase::Idle,
        Phase::Navigating,
        Phase::FailureSeen,
        Phase::Passed,
        Phase::Closed,
    ];

    pub fn is_open(self) -> bool {
        matches!(self, Phase::Navigating | Phase::FailureSeen)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Signal {
    Begin,
    Look,
    Act,
    CheckPassed,
    CheckFailed,
    Crash,
    Finish,
}

impl Signal {
    pub const ALL: [Signal; 7] = [
        Signal::Begin,
        Signal::Look,
        Signal::Act,
        Signal::CheckPassed,
        Signal::CheckFailed,
        Signal::Crash,
        Signal::Finish,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    NoRun,
    Navigating,
    WrongReason { allowed: Reason },
    BudgetSpent { budget: u8 },
    ReviewTaken,
    RunFailed,
    NoChecks,
}

impl Refusal {
    pub fn advice(self) -> String {
        match self {
            Refusal::NoRun => "No verification run is open. Call verify_begin, read the screen \
                               with get_accessibility_tree and report each check with verify_check."
                .to_owned(),
            Refusal::Navigating => "Screenshots are not for navigation. Read the screen with \
                                    get_accessibility_tree. A screenshot is allowed right after a \
                                    failed check (reason failure_capture) and once after every \
                                    check passed (reason final_design_review)."
                .to_owned(),
            Refusal::WrongReason { allowed } => {
                format!("Only the reason {} is allowed now.", allowed.name())
            }
            Refusal::BudgetSpent { budget } => {
                format!("All {budget} failure captures of this run are used.")
            }
            Refusal::ReviewTaken => {
                "The final design review of this run was already captured.".to_owned()
            }
            Refusal::RunFailed => "The run ended with failed checks, so there is no final design \
                                   review. Fix the failures and start a new run with verify_begin."
                .to_owned(),
            Refusal::NoChecks => "The run ended without a single check, so there is nothing to \
                                  review. Start a new run and report checks with verify_check."
                .to_owned(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Gatekeeper {
    phase: Phase,
    budget: u8,
    captures: u8,
    passed: u32,
    failed: u32,
    reviewed: bool,
}

impl Default for Gatekeeper {
    fn default() -> Self {
        Self::new(FAILURE_CAPTURES)
    }
}

impl Gatekeeper {
    pub fn new(budget: u8) -> Self {
        Self {
            phase: Phase::Idle,
            budget,
            captures: 0,
            passed: 0,
            failed: 0,
            reviewed: false,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn captures_left(&self) -> u8 {
        self.budget.saturating_sub(self.captures)
    }

    pub fn passed(&self) -> u32 {
        self.passed
    }

    pub fn failed(&self) -> u32 {
        self.failed
    }

    pub fn signal(&mut self, signal: Signal) -> Result<(), Refusal> {
        match signal {
            Signal::Begin => {
                *self = Self::new(self.budget);
                self.phase = Phase::Navigating;
                Ok(())
            }
            Signal::Look => Ok(()),
            Signal::Act => {
                if self.phase == Phase::FailureSeen {
                    self.phase = Phase::Navigating;
                }
                Ok(())
            }
            Signal::Crash => {
                if self.phase.is_open() {
                    self.failed = self.failed.saturating_add(1);
                    self.phase = Phase::FailureSeen;
                }
                Ok(())
            }
            Signal::CheckPassed => self.in_a_run(|keeper| {
                keeper.passed = keeper.passed.saturating_add(1);
                keeper.phase = Phase::Navigating;
            }),
            Signal::CheckFailed => self.in_a_run(|keeper| {
                keeper.failed = keeper.failed.saturating_add(1);
                keeper.phase = Phase::FailureSeen;
            }),
            Signal::Finish => self.in_a_run(|keeper| {
                keeper.phase = if keeper.failed == 0 && keeper.passed > 0 {
                    Phase::Passed
                } else {
                    Phase::Closed
                };
            }),
        }
    }

    pub fn screenshot(&mut self, reason: Reason) -> Result<(), Refusal> {
        match (self.phase, reason) {
            (Phase::Idle, _) => Err(Refusal::NoRun),
            (Phase::Navigating, _) => Err(Refusal::Navigating),
            (Phase::FailureSeen, Reason::FinalDesignReview) => Err(Refusal::WrongReason {
                allowed: Reason::FailureCapture,
            }),
            (Phase::FailureSeen, Reason::FailureCapture) => {
                if self.captures >= self.budget {
                    return Err(Refusal::BudgetSpent {
                        budget: self.budget,
                    });
                }
                self.captures += 1;
                self.phase = Phase::Navigating;
                Ok(())
            }
            (Phase::Passed, Reason::FailureCapture) => Err(Refusal::WrongReason {
                allowed: Reason::FinalDesignReview,
            }),
            (Phase::Passed, Reason::FinalDesignReview) => {
                self.reviewed = true;
                self.phase = Phase::Closed;
                Ok(())
            }
            (Phase::Closed, _) if self.reviewed => Err(Refusal::ReviewTaken),
            (Phase::Closed, _) if self.failed > 0 => Err(Refusal::RunFailed),
            (Phase::Closed, _) => Err(Refusal::NoChecks),
        }
    }

    fn in_a_run(&mut self, change: impl FnOnce(&mut Self)) -> Result<(), Refusal> {
        if !self.phase.is_open() {
            return Err(Refusal::NoRun);
        }
        change(self);
        Ok(())
    }
}
