use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::beat::{Role, project_id, session_id};
use super::{others, rested, splits};
use crate::bus::BusEvent;
use crate::forecast::{Forecast, OfAWindow, Span};
use crate::ids::VariantGroupId;
use crate::model::{Effort, ModelChoice};
use crate::queue::{PlanWindow, QueueReason, QueueStep};
use crate::variants::{
    Folder, Kept, NoPicture, Size, Touched, VariantCheck, VariantChecks, VariantDraft,
    VariantGroup, VariantPicture, VariantProof, VariantsDraft,
};

const GROUP: u128 = 900;
const TEXT: &str = "Uneven splits for shared expenses";
const BASE: &str = "7c2e91a04b6d2f18c35e9a7d10b48e6fa2c7d931";
const KEPT_FOR: i64 = 7;

pub(super) const AT_WORK: [&Role; 3] = [&splits::ROLE, &others::PAYMENTS, &rested::READY];

fn drafts() -> [VariantDraft; 3] {
    let way = |model, effort, hint: &str| VariantDraft {
        model,
        effort,
        hint: hint.to_owned(),
    };
    [
        way(ModelChoice::Opus, Effort::High, ""),
        way(
            ModelChoice::Opus,
            Effort::High,
            "Keep the split inside the table, no new screen",
        ),
        way(ModelChoice::Fable, Effort::Medium, ""),
    ]
}

fn forecast() -> Forecast {
    Forecast {
        dollars: Some(Span { low: 3.3, high: 6. }),
        windows: vec![OfAWindow {
            window: PlanWindow::FiveHour,
            percent: Some(Span { low: 4.4, high: 8. }),
            used: Some(34),
        }],
        not_known: Vec::new(),
        is_from_everywhere: false,
        pays_by_key: false,
        reserve: 20,
    }
}

fn group(star: &Role, no: usize, now: DateTime<Utc>) -> VariantGroup {
    let project = project_id(u32::try_from(star.project).unwrap_or(0));
    let mut draft = VariantsDraft::new(project, TEXT, drafts());
    draft.expects = Some(forecast());
    let base = (BASE.to_owned(), Some("main".to_owned()));
    let id = VariantGroupId::from_uuid(Uuid::from_u128(GROUP));
    let began = now - TimeDelta::minutes(41);
    let (mut group, _) = VariantGroup::of(id, &draft, base, 0, began);
    let numbers = (GROUP + 1..).zip(&mut group.variants);
    for (number, variant) in numbers {
        variant.task = crate::ids::QueueTaskId::from_u128(number);
        variant.session = crate::ids::SessionId::from_u128(number);
    }
    group.variants[no].session = session_id(star.key);
    group.has_copies = true;
    group
}

fn goes(group: &mut VariantGroup, no: usize, steps: &[(QueueStep, i64)]) {
    let began = group.made_at;
    let own = &mut group.variants[no];
    for (step, minute) in steps {
        let at = began + TimeDelta::minutes(*minute);
        own.course = own.course.clone().goes(*step, at);
    }
}

fn ran(checks: &[(&str, bool)]) -> VariantChecks {
    let check = |(name, passed): &(&str, bool)| VariantCheck {
        name: (*name).to_owned(),
        passed: *passed,
        how: String::new(),
    };
    VariantChecks::Ran(checks.iter().map(check).collect())
}

fn sees(no: u8, now: DateTime<Utc>) -> VariantPicture {
    VariantPicture::Taken {
        file: format!("demo/variant-{no}.svg"),
        at: now,
    }
}

fn finishes(group: &mut VariantGroup, now: DateTime<Utc>) {
    use QueueStep as Step;
    goes(group, 0, &[(Step::Working, 0), (Step::Done, 24)]);
    let asked = [
        (Step::Working, 0),
        (Step::Asked, 9),
        (Step::Working, 15),
        (Step::Done, 22),
    ];
    goes(group, 1, &asked);
    goes(group, 2, &[(Step::Working, 0), (Step::Done, 31)]);
    let proofs = [
        VariantProof {
            said: Some("Each person has a share now, and the sheet shows who owes whom.".into()),
            checks: ran(&[("tests", true), ("analyze", true)]),
            size: Some(Size {
                files: 8,
                added: 99,
                removed: 10,
            }),
            picture: sees(1, now),
            dollars: Some(2.1),
            ..VariantProof::default()
        },
        VariantProof {
            said: Some("The split is a column of the table, no screen was added.".into()),
            checks: ran(&[("tests", true), ("analyze", true)]),
            size: Some(Size {
                files: 5,
                added: 61,
                removed: 22,
            }),
            picture: sees(2, now),
            dollars: Some(1.4),
            ..VariantProof::default()
        },
        VariantProof {
            said: Some("Shares can be typed in percent or in money.".into()),
            checks: ran(&[("tests", false), ("analyze", true)]),
            size: Some(Size {
                files: 12,
                added: 184,
                removed: 31,
            }),
            touched: Touched {
                tests: 1,
                ..Touched::default()
            },
            picture: VariantPicture::Missing(NoPicture::ServerDidNotStart(
                "port 42020 is taken".to_owned(),
            )),
            dollars: Some(3.6),
            ..VariantProof::default()
        },
    ];
    for (variant, proof) in group.variants.iter_mut().zip(proofs) {
        variant.proof = VariantProof {
            ended: Some(QueueStep::Done),
            ..proof
        };
    }
    (group.is_judged, group.came_to) = (true, Some(6));
    group.state = crate::variants::GroupState::Ready;
}

pub(super) fn ready(star: &Role, now: DateTime<Utc>) -> Vec<BusEvent> {
    let mut group = group(star, 0, now);
    finishes(&mut group, now);
    vec![BusEvent::Variants(group.into())]
}

pub(super) fn at_work(star: &Role, now: DateTime<Utc>) -> Vec<BusEvent> {
    use QueueStep as Step;
    let mut group = group(star, 1, now);
    goes(&mut group, 0, &[(Step::Working, 0), (Step::Done, 24)]);
    goes(&mut group, 1, &[(Step::Working, 0)]);
    goes(&mut group, 2, &[(Step::Working, 0), (Step::Failed, 12)]);
    group.variants[2].proof.reason = Some(QueueReason::Silent);
    vec![BusEvent::Variants(group.into())]
}

pub(super) fn chosen(star: &Role, now: DateTime<Utc>) -> Vec<BusEvent> {
    let mut group = group(star, 1, now);
    finishes(&mut group, now);
    group.takes(Some(2), now);
    let leaves_at = now + TimeDelta::days(KEPT_FOR);
    for (at, variant) in group.variants.iter_mut().enumerate() {
        if at != 1 {
            variant.folder = Folder::Here;
            variant.kept = Some(Kept {
                point: "1".to_owned(),
                print: "tree".to_owned(),
                left_out: Vec::new(),
                branch: Some(format!("task/dec-22-{at}a4f")),
                made_its_branch: true,
                head: Some(BASE.to_owned()),
                leaves_at,
            });
        }
    }
    vec![BusEvent::Variants(group.into())]
}
