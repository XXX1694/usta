use std::collections::HashMap;
use std::time::{Duration, Instant};

use ade_core::SessionId;
use ade_core::forge::{Check, Outcome, Pr};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, IntoElement, SharedString, TestSupportExt, Window, div,
};

use super::checks::key_of;
use crate::forge::name_of;
use crate::motion::{left, now};
use crate::panel::Panel;
use crate::pulse::in_time;
use crate::tokens::motion::{LEAVES, LIGHT, STANDS, WORDS_COME, lit};
use crate::tokens::{ease_out, home, mix, size, space};
use crate::{fill, ids};

const MOST: usize = 20;

#[derive(Clone, Copy)]
struct Over {
    at: Instant,
    stands: Duration,
}

impl Over {
    fn ends(self) -> Instant {
        self.at + self.stands + LEAVES
    }

    fn folded(self, now: Instant) -> f32 {
        let passed = now.saturating_duration_since(self.at + self.stands);
        left(passed)
    }
}

#[derive(Default)]
pub(in crate::panel::changes) struct Strip {
    filled: HashMap<String, Instant>,
    is_going: bool,
    over: Option<Over>,
}

impl Strip {
    fn sees(&mut self, pr: &Pr, now: Instant) {
        for check in &pr.checks {
            let key = key_of(check);
            match check.outcome.is_going() {
                true => {
                    self.filled.remove(&key);
                }
                false => {
                    self.filled.entry(key).or_insert(now);
                }
            }
        }
        let was_going = std::mem::replace(&mut self.is_going, pr.is_going());
        if self.is_going {
            self.over = None;
        } else if was_going {
            let has_passed = pr.checks.iter().all(|it| it.outcome == Outcome::Passed);
            let stands = if has_passed { STANDS } else { Duration::ZERO };
            self.over = Some(Over { at: now, stands });
        }
    }

    fn is_shown(&self, now: Instant, is_calm: bool) -> bool {
        let is_folding = |over: Over| !is_calm && now < over.ends();
        self.is_going || self.over.is_some_and(is_folding)
    }
}

fn ink_of(outcome: &Outcome, cx: &App) -> Hsla {
    let theme = cx.theme();
    match outcome {
        Outcome::Passed => theme.foreground,
        Outcome::Failed => theme.danger,
        _ => theme.muted_foreground,
    }
}

fn track(ink: Hsla) -> Div {
    div()
        .flex_none()
        .w(home::SEGMENT)
        .h(size::STRIPE)
        .rounded_full()
        .overflow_hidden()
        .bg(ink)
}

#[derive(IntoElement)]
struct Drawn {
    checks: Vec<(Outcome, Option<Instant>)>,
    over: Option<Over>,
    told: SharedString,
    is_lit: bool,
}

impl Drawn {
    fn segment(
        (outcome, since): &(Outcome, Option<Instant>),
        is_lit: bool,
        window: &mut Window,
        cx: &App,
    ) -> AnyElement {
        let (off, bright) = (fill::off(cx), cx.theme().muted_foreground);
        let Some(since) = since else {
            let goes = *outcome == Outcome::Runs && is_lit && !cx.reduce_motion();
            return match goes {
                true => in_time(LIGHT, move |at| {
                    let share = lit(at);
                    let glow = 1.0 - (share * 2.0 - 1.0).abs();
                    track(mix(off, bright, glow)).into_any_element()
                })
                .into_any_element(),
                false => track(off).into_any_element(),
            };
        };
        let passed = now(cx).saturating_duration_since(*since);
        let is_filled = passed >= WORDS_COME || cx.reduce_motion();
        let share = match is_filled {
            true => 1.0,
            false => ease_out(passed.as_secs_f32() / WORDS_COME.as_secs_f32()),
        };
        if !is_filled {
            window.request_animation_frame();
        }
        let filled = div().h_full().w(home::SEGMENT * share).rounded_full();
        track(off)
            .child(filled.bg(ink_of(outcome, cx)))
            .into_any_element()
    }
}

impl RenderOnce for Drawn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let folded = self.over.map_or(0.0, |over| over.folded(now(cx)));
        if self.over.is_some() {
            window.request_animation_frame();
        }
        let segments: Vec<AnyElement> = self
            .checks
            .iter()
            .map(|check| Self::segment(check, self.is_lit, window, cx))
            .collect();
        h_flex()
            .id(ids::PR_STRIP)
            .aria_label(self.told)
            .w_full()
            .h(size::CHECK * (1.0 - folded))
            .overflow_hidden()
            .gap(space::S1)
            .children(segments)
            .test_support()
    }
}

impl Panel {
    pub(in crate::panel) fn follow_the_checks(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.shown_session();
        let followed = session.and_then(|session| cockpit.pr_of(session).cloned());
        let seen = followed
            .as_ref()
            .and_then(|followed| followed.seen.as_ref());
        if let Some((session, pr)) = session.zip(seen) {
            let now = now(cx);
            let strips = &mut self.review.sheet.strips;
            strips.entry(session).or_default().sees(pr, now);
        }
    }
}

pub(super) fn strip(
    panel: &Panel,
    session: SessionId,
    pr: &Pr,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let strip = panel.review.sheet.strips.get(&session)?;
    let fits = (2..=MOST).contains(&pr.checks.len());
    if !fits || !strip.is_shown(now(cx), cx.reduce_motion()) {
        return None;
    }
    let tally = pr.tally();
    let known = panel.cockpit.read(cx).state().session(session);
    let works = known.is_some_and(|session| session.agent_status == ade_core::AgentStatus::Working);
    let segment = |check: &Check| {
        let since = strip.filled.get(&key_of(check)).copied();
        (check.outcome.clone(), since)
    };
    let drawn = Drawn {
        checks: pr.checks.iter().map(segment).collect(),
        over: strip.over.filter(|_| !strip.is_going),
        told: say::pr::checks_going(name_of(&pr.id), tally.done(), tally.all()).into(),
        is_lit: !works,
    };
    Some(drawn.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(outcomes: [Outcome; 2]) -> Pr {
        let checks = ["test", "lint"].iter().zip(outcomes);
        let checks = checks.map(|(name, outcome)| {
            let outcome = serde_json::to_value(outcome).unwrap();
            serde_json::json!({ "name": name, "group": "ci", "outcome": outcome })
        });
        let checks: Vec<serde_json::Value> = checks.collect();
        serde_json::from_value(serde_json::json!({
            "id": {
                "repo": { "kind": "github", "domain": "github.com", "path": "harbor/app" },
                "number": 42
            },
            "url": "", "title": "Uneven splits", "state": "open", "is_draft": false,
            "head": "a1b2c3d", "branch": "splits", "base": "main", "from_a_fork": false,
            "joins": "yes", "gate": "open", "review": "not_needed", "checks": checks,
            "changed_at": "2026-12-24T17:42:40Z"
        }))
        .unwrap()
    }

    #[test]
    fn it_stands_after_a_green_end_folds_at_once_after_a_red_one_and_is_never_seen_at_rest() {
        let begun = Instant::now();
        let mut rests = Strip::default();
        rests.sees(&pr([Outcome::Passed, Outcome::Passed]), begun);
        assert!(!rests.is_shown(begun, false), "nothing ran while it looked");
        for (last, stands) in [
            (Outcome::Passed, STANDS + LEAVES),
            (Outcome::Failed, LEAVES),
        ] {
            let mut strip = Strip::default();
            strip.sees(&pr([Outcome::Runs, Outcome::Passed]), begun);
            assert!(strip.is_shown(begun, true));
            strip.sees(&pr([last, Outcome::Passed]), begun);
            assert!(!strip.is_shown(begun, true), "without motion it is gone");
            let nearly = begun + stands - Duration::from_millis(1);
            assert!(strip.is_shown(nearly, false));
            assert!(!strip.is_shown(begun + stands, false));
        }
    }
}
