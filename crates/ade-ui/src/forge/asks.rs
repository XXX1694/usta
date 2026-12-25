use ade_core::forge::{Kind, PrId};

fn called(pr: &PrId) -> String {
    match pr.repo.kind {
        Kind::GitHub => format!("PR {}", pr.number),
        Kind::GitLab => format!("MR {}", pr.number),
    }
}

pub(crate) fn about_conflicts(pr: &PrId, base: &str) -> String {
    format!(
        "{} conflicts with {base}. Fetch origin, merge origin/{base} into this branch, \
         resolve the conflicts, then commit and push.",
        called(pr)
    )
}
