use ade_core::{
    BusEvent, GateStatus, PermissionDecision, ProjectId, Proof, TraceKind, TracePayload,
};
use ade_project::{Approvals, Check, Gates};

use crate::support::Rig;

const FAILS_ONCE: &str =
    "test -f report.txt || { touch report.txt; echo 'report.txt is missing' >&2; exit 7; }";

fn proof_in(event: &BusEvent) -> Option<Proof> {
    match event {
        BusEvent::Proof(proof) => Some(Proof::clone(proof)),
        _ => None,
    }
}

fn verdicts(rig: &Rig) -> Vec<GateStatus> {
    let rows = rig.rows_of(TraceKind::GateCheck).into_iter();
    let verdicts = rows.filter_map(|row| match row.payload {
        TracePayload::Gate { status, .. } => Some(status),
        _ => None,
    });
    verdicts.collect()
}

#[tokio::test]
async fn the_checks_send_another_agent_back_and_its_proof_is_the_same() {
    let mut rig = Rig::stands().await;
    let gates = Gates::of([Check::new("report", FAILS_ONCE)]);
    let project = ProjectId::new();
    Approvals::at(rig.home.path())
        .approve(project, &gates)
        .unwrap();
    rig.belongs_to(project).await;
    let talk = rig.talks("polite");
    talk.says("Fix the rounding");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowOnce);
    let again = rig.card().await;
    rig.answers(&again, PermissionDecision::AllowOnce);
    let proof = rig.until("the proof", proof_in).await;
    assert_eq!(verdicts(&rig), [GateStatus::Failed, GateStatus::Passed]);
    let told = rig.heard_by_the_agent("session/prompt");
    let last = told.last().unwrap()["params"]["prompt"][0]["text"].clone();
    let last = last.as_str().unwrap().to_owned();
    assert!(last.starts_with("The project's checks failed."), "{last}");
    assert!(last.contains("report.txt is missing"), "{last}");
    assert_eq!(proof.asked, "Fix the rounding");
    let names: Vec<&str> = proof.checks.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["report"]);
}
