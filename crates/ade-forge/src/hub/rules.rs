use ade_core::forge::{Merging, Rules, named};
use ade_core::lack::Lack;
use serde::Deserialize;

use super::told::not_understood;

pub(super) const FIELDS: &str = "squashMergeAllowed,mergeCommitAllowed,rebaseMergeAllowed,\
viewerDefaultMergeMethod,viewerPermission,defaultBranchRef,deleteBranchOnMerge,isFork";

#[derive(Debug, Deserialize)]
struct RawBranch {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRules {
    squash_merge_allowed: bool,
    merge_commit_allowed: bool,
    rebase_merge_allowed: bool,
    #[serde(default)]
    viewer_default_merge_method: String,
    #[serde(default)]
    viewer_permission: String,
    default_branch_ref: Option<RawBranch>,
    #[serde(default)]
    delete_branch_on_merge: bool,
    #[serde(default)]
    is_fork: bool,
}

pub(super) fn rules(said: &[u8]) -> Result<Rules, Lack> {
    let raw: RawRules = serde_json::from_slice(said).map_err(|error| not_understood(&error))?;
    let allowed = [
        (raw.squash_merge_allowed, Merging::Squash),
        (raw.merge_commit_allowed, Merging::Merge),
        (raw.rebase_merge_allowed, Merging::Rebase),
    ];
    let base = raw.default_branch_ref.map(|branch| named(&branch.name));
    Ok(Rules {
        ways: allowed
            .into_iter()
            .filter_map(|(is_allowed, way)| is_allowed.then_some(way))
            .collect(),
        usual: match raw.viewer_default_merge_method.as_str() {
            "SQUASH" => Merging::Squash,
            "REBASE" => Merging::Rebase,
            _ => Merging::Merge,
        },
        may_merge: matches!(
            raw.viewer_permission.as_str(),
            "ADMIN" | "MAINTAIN" | "WRITE"
        ),
        base: base.unwrap_or_default(),
        deletes_branch: raw.delete_branch_on_merge,
        is_fork: raw.is_fork,
    })
}
