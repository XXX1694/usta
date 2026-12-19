#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_mcp::gatekeeper::{FAILURE_CAPTURES, Gatekeeper, Phase, Reason, Refusal, Signal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    Signal(Signal),
    Shot(Reason),
}

fn inputs() -> Vec<Input> {
    Signal::ALL
        .into_iter()
        .map(Input::Signal)
        .chain(Reason::ALL.into_iter().map(Input::Shot))
        .collect()
}

fn reach(phase: Phase) -> Gatekeeper {
    let mut keeper = Gatekeeper::default();
    let path: &[Signal] = match phase {
        Phase::Idle => &[],
        Phase::Navigating => &[Signal::Begin],
        Phase::FailureSeen => &[Signal::Begin, Signal::CheckFailed],
        Phase::Passed => &[Signal::Begin, Signal::CheckPassed, Signal::Finish],
        Phase::Closed => &[Signal::Begin, Signal::Finish],
    };
    for signal in path {
        keeper.signal(*signal).unwrap();
    }
    assert_eq!(keeper.phase(), phase);
    keeper
}

#[test]
fn every_signal_moves_every_phase_as_the_table_says() {
    use Phase::{Closed, FailureSeen, Idle, Navigating, Passed};
    use Signal::{Act, Begin, CheckFailed, CheckPassed, Crash, Finish, Look};
    let no_run = Err(Refusal::NoRun);
    let table = [
        (Idle, Begin, Ok(()), Navigating),
        (Idle, Look, Ok(()), Idle),
        (Idle, Act, Ok(()), Idle),
        (Idle, CheckPassed, no_run, Idle),
        (Idle, CheckFailed, no_run, Idle),
        (Idle, Crash, Ok(()), Idle),
        (Idle, Finish, no_run, Idle),
        (Navigating, Begin, Ok(()), Navigating),
        (Navigating, Look, Ok(()), Navigating),
        (Navigating, Act, Ok(()), Navigating),
        (Navigating, CheckPassed, Ok(()), Navigating),
        (Navigating, CheckFailed, Ok(()), FailureSeen),
        (Navigating, Crash, Ok(()), FailureSeen),
        (Navigating, Finish, Ok(()), Closed),
        (FailureSeen, Begin, Ok(()), Navigating),
        (FailureSeen, Look, Ok(()), FailureSeen),
        (FailureSeen, Act, Ok(()), Navigating),
        (FailureSeen, CheckPassed, Ok(()), Navigating),
        (FailureSeen, CheckFailed, Ok(()), FailureSeen),
        (FailureSeen, Crash, Ok(()), FailureSeen),
        (FailureSeen, Finish, Ok(()), Closed),
        (Passed, Begin, Ok(()), Navigating),
        (Passed, Look, Ok(()), Passed),
        (Passed, Act, Ok(()), Passed),
        (Passed, CheckPassed, no_run, Passed),
        (Passed, CheckFailed, no_run, Passed),
        (Passed, Crash, Ok(()), Passed),
        (Passed, Finish, no_run, Passed),
        (Closed, Begin, Ok(()), Navigating),
        (Closed, Look, Ok(()), Closed),
        (Closed, Act, Ok(()), Closed),
        (Closed, CheckPassed, no_run, Closed),
        (Closed, CheckFailed, no_run, Closed),
        (Closed, Crash, Ok(()), Closed),
        (Closed, Finish, no_run, Closed),
    ];
    assert_eq!(table.len(), Phase::ALL.len() * Signal::ALL.len());
    for (from, signal, answer, to) in table {
        let mut keeper = reach(from);
        assert_eq!(keeper.signal(signal), answer, "{from:?} on {signal:?}");
        assert_eq!(keeper.phase(), to, "{from:?} on {signal:?}");
    }
}

#[test]
fn a_screenshot_is_answered_in_every_phase_as_the_table_says() {
    use Phase::{Closed, FailureSeen, Idle, Navigating, Passed};
    use Reason::{FailureCapture, FinalDesignReview};
    let table = [
        (Idle, FailureCapture, Err(Refusal::NoRun), Idle),
        (Idle, FinalDesignReview, Err(Refusal::NoRun), Idle),
        (
            Navigating,
            FailureCapture,
            Err(Refusal::Navigating),
            Navigating,
        ),
        (
            Navigating,
            FinalDesignReview,
            Err(Refusal::Navigating),
            Navigating,
        ),
        (FailureSeen, FailureCapture, Ok(()), Navigating),
        (
            FailureSeen,
            FinalDesignReview,
            Err(Refusal::WrongReason {
                allowed: FailureCapture,
            }),
            FailureSeen,
        ),
        (
            Passed,
            FailureCapture,
            Err(Refusal::WrongReason {
                allowed: FinalDesignReview,
            }),
            Passed,
        ),
        (Passed, FinalDesignReview, Ok(()), Closed),
        (Closed, FailureCapture, Err(Refusal::NoChecks), Closed),
        (Closed, FinalDesignReview, Err(Refusal::NoChecks), Closed),
    ];
    assert_eq!(table.len(), Phase::ALL.len() * Reason::ALL.len());
    for (from, reason, answer, to) in table {
        let mut keeper = reach(from);
        assert_eq!(keeper.screenshot(reason), answer, "{from:?} for {reason:?}");
        assert_eq!(keeper.phase(), to, "{from:?} for {reason:?}");
    }
}

#[test]
fn a_closed_run_says_why_it_has_no_review() {
    let mut failed = Gatekeeper::default();
    for signal in [Signal::Begin, Signal::CheckPassed, Signal::CheckFailed] {
        failed.signal(signal).unwrap();
    }
    failed.signal(Signal::Finish).unwrap();
    assert_eq!(
        failed.screenshot(Reason::FinalDesignReview),
        Err(Refusal::RunFailed)
    );

    let mut reviewed = reach(Phase::Passed);
    reviewed.screenshot(Reason::FinalDesignReview).unwrap();
    for reason in Reason::ALL {
        assert_eq!(reviewed.screenshot(reason), Err(Refusal::ReviewTaken));
    }
}

#[test]
fn the_failure_captures_of_a_run_are_counted_and_a_new_run_starts_fresh() {
    let mut keeper = Gatekeeper::default();
    keeper.signal(Signal::Begin).unwrap();
    for left in (0..FAILURE_CAPTURES).rev() {
        keeper.signal(Signal::CheckFailed).unwrap();
        keeper.screenshot(Reason::FailureCapture).unwrap();
        assert_eq!(keeper.captures_left(), left);
    }
    keeper.signal(Signal::CheckFailed).unwrap();
    assert_eq!(
        keeper.screenshot(Reason::FailureCapture),
        Err(Refusal::BudgetSpent {
            budget: FAILURE_CAPTURES
        })
    );
    assert_eq!(keeper.failed(), u32::from(FAILURE_CAPTURES) + 1);

    keeper.signal(Signal::Begin).unwrap();
    assert_eq!(keeper.captures_left(), FAILURE_CAPTURES);
    assert_eq!((keeper.passed(), keeper.failed()), (0, 0));
}

#[derive(Default)]
struct Told {
    open: bool,
    finished_clean: bool,
    passed: u32,
    failed: u32,
    captures: u8,
    reviewed: bool,
    failure_is_fresh: bool,
}

impl Told {
    fn hear(&mut self, signal: Signal) {
        match signal {
            Signal::Begin => {
                *self = Told {
                    open: true,
                    ..Told::default()
                };
            }
            Signal::Look => {}
            Signal::Act => self.failure_is_fresh = false,
            Signal::CheckPassed if self.open => {
                self.passed += 1;
                self.failure_is_fresh = false;
            }
            Signal::CheckFailed | Signal::Crash if self.open => {
                self.failed += 1;
                self.failure_is_fresh = true;
            }
            Signal::Finish if self.open => {
                self.open = false;
                self.failure_is_fresh = false;
                self.finished_clean = self.failed == 0 && self.passed > 0;
            }
            _ => {}
        }
    }

    fn may_capture(&self, reason: Reason, budget: u8) -> bool {
        match reason {
            Reason::FailureCapture => self.open && self.failure_is_fresh && self.captures < budget,
            Reason::FinalDesignReview => self.finished_clean && !self.reviewed,
        }
    }

    fn captured(&mut self, reason: Reason) {
        match reason {
            Reason::FailureCapture => {
                self.captures += 1;
                self.failure_is_fresh = false;
            }
            Reason::FinalDesignReview => self.reviewed = true,
        }
    }
}

fn walk(keeper: Gatekeeper, told: &Told, trail: &mut Vec<Input>, depth: usize, budget: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut walked = 0;
    for input in inputs() {
        let mut next = keeper;
        let mut heard = Told {
            open: told.open,
            finished_clean: told.finished_clean,
            passed: told.passed,
            failed: told.failed,
            captures: told.captures,
            reviewed: told.reviewed,
            failure_is_fresh: told.failure_is_fresh,
        };
        trail.push(input);
        match input {
            Input::Signal(signal) => {
                let _ = next.signal(signal);
                heard.hear(signal);
            }
            Input::Shot(reason) => {
                let expected = heard.may_capture(reason, budget);
                let allowed = next.screenshot(reason).is_ok();
                assert_eq!(allowed, expected, "after {trail:?}");
                if allowed {
                    heard.captured(reason);
                }
            }
        }
        assert!(heard.captures <= budget, "after {trail:?}");
        walked += walk(next, &heard, trail, depth - 1, budget);
        trail.pop();
    }
    walked
}

#[test]
fn no_sequence_of_six_steps_gets_a_screenshot_the_rules_do_not_allow() {
    let budget = 2;
    let walked = walk(
        Gatekeeper::new(budget),
        &Told::default(),
        &mut Vec::new(),
        6,
        budget,
    );
    assert_eq!(walked, 9_u64.pow(6));
}

#[test]
fn every_refusal_tells_the_agent_what_to_do_instead() {
    let refusals = [
        Refusal::NoRun,
        Refusal::Navigating,
        Refusal::WrongReason {
            allowed: Reason::FailureCapture,
        },
        Refusal::BudgetSpent { budget: 3 },
        Refusal::ReviewTaken,
        Refusal::RunFailed,
        Refusal::NoChecks,
    ];
    for refusal in refusals {
        let advice = refusal.advice();
        assert!(advice.ends_with('.'), "{advice}");
        assert!(!advice.contains("  "), "{advice}");
    }
    assert!(
        Refusal::Navigating
            .advice()
            .contains("get_accessibility_tree")
    );
    assert!(
        Refusal::WrongReason {
            allowed: Reason::FinalDesignReview
        }
        .advice()
        .contains("final_design_review")
    );
}
