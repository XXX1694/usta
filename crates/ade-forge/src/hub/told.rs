use ade_core::forge::{Commit, Gate, Joins, Pr, PrId, PrState, Review, named};
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::checks::{RawCheck, checks};
use ade_core::lack::Lack;

pub(super) const PR_FIELDS: &str = "number,url,title,state,isDraft,mergeable,mergeStateStatus,\
reviewDecision,latestReviews,headRefName,headRefOid,baseRefName,isCrossRepository,mergeCommit,\
closingIssuesReferences,statusCheckRollup,commits,changedFiles,additions,deletions,updatedAt";
const LAST_COMMITS: usize = 20;
const CHANGES_REQUESTED: &str = "CHANGES_REQUESTED";

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawAuthor {
    login: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCommit {
    oid: String,
    #[serde(default)]
    message_headline: String,
    #[serde(default)]
    authors: Vec<RawAuthor>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawReview {
    author: Option<RawAuthor>,
    state: String,
}

#[derive(Debug, Deserialize)]
struct Oid {
    oid: String,
}

#[derive(Debug, Deserialize)]
struct Numbered {
    number: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPr {
    url: String,
    title: String,
    state: String,
    #[serde(default)]
    is_draft: bool,
    #[serde(default)]
    mergeable: String,
    #[serde(default)]
    merge_state_status: String,
    #[serde(default)]
    review_decision: Option<String>,
    #[serde(default)]
    latest_reviews: Option<Vec<RawReview>>,
    head_ref_name: String,
    head_ref_oid: String,
    base_ref_name: String,
    #[serde(default)]
    is_cross_repository: bool,
    #[serde(default)]
    merge_commit: Option<Oid>,
    #[serde(default)]
    closing_issues_references: Option<Vec<Numbered>>,
    #[serde(default)]
    status_check_rollup: Option<Vec<RawCheck>>,
    #[serde(default)]
    commits: Option<Vec<RawCommit>>,
    #[serde(default)]
    changed_files: usize,
    #[serde(default)]
    additions: usize,
    #[serde(default)]
    deletions: usize,
    updated_at: DateTime<Utc>,
}

fn who(author: RawAuthor) -> Option<String> {
    let name = author.login.filter(|login| !login.is_empty());
    let name = named(name.or(author.name).as_deref().unwrap_or_default());
    (!name.is_empty()).then_some(name)
}

fn state(word: &str) -> Result<PrState, Lack> {
    match word {
        "OPEN" => Ok(PrState::Open),
        "MERGED" => Ok(PrState::Merged),
        "CLOSED" => Ok(PrState::Closed),
        other => Err(Lack::TooOld(format!("state {}", named(other)))),
    }
}

fn joins(mergeable: &str, status: &str) -> Joins {
    match (mergeable, status) {
        ("CONFLICTING", _) | (_, "DIRTY") => Joins::Conflicts,
        ("MERGEABLE", _) => Joins::Yes,
        _ => Joins::Unknown,
    }
}

fn gate(status: &str) -> Gate {
    match status {
        "CLEAN" | "HAS_HOOKS" => Gate::Open,
        "UNSTABLE" => Gate::OpenWithFailures,
        "BLOCKED" | "DRAFT" => Gate::Blocked,
        "BEHIND" => Gate::Behind,
        _ => Gate::Unknown,
    }
}

fn review(decision: &str, asked_by: &[String]) -> Review {
    match decision {
        CHANGES_REQUESTED => Review::ChangesRequested,
        "APPROVED" => Review::Approved,
        "REVIEW_REQUIRED" => Review::Awaited,
        _ if asked_by.is_empty() => Review::NotNeeded,
        _ => Review::ChangesRequested,
    }
}

pub(crate) fn not_understood(error: &serde_json::Error) -> Lack {
    Lack::TooOld(format!("the answer is not understood: {error}"))
}

pub(super) fn pr(said: &[u8], id: &PrId) -> Result<Pr, Lack> {
    let raw: RawPr = serde_json::from_slice(said).map_err(|error| not_understood(&error))?;
    let reviews = raw.latest_reviews.unwrap_or_default().into_iter();
    let asked_by: Vec<String> = reviews
        .filter(|review| review.state == CHANGES_REQUESTED)
        .filter_map(|review| review.author.and_then(who))
        .collect();
    let commits = raw.commits.unwrap_or_default();
    let commit_count = commits.len();
    let last = commits
        .into_iter()
        .skip(commit_count.saturating_sub(LAST_COMMITS));
    let commits = last.map(|commit| Commit {
        sha: named(&commit.oid),
        title: named(&commit.message_headline),
        author: commit
            .authors
            .into_iter()
            .next()
            .and_then(who)
            .unwrap_or_default(),
    });
    let closes = raw.closing_issues_references.unwrap_or_default();
    let url = Some(raw.url).filter(|url| id.repo.is_home_of(url));
    Ok(Pr {
        url: url.unwrap_or_else(|| id.page()),
        title: named(&raw.title),
        state: state(&raw.state)?,
        is_draft: raw.is_draft,
        head: named(&raw.head_ref_oid),
        branch: named(&raw.head_ref_name),
        base: named(&raw.base_ref_name),
        from_a_fork: raw.is_cross_repository,
        joins: joins(&raw.mergeable, &raw.merge_state_status),
        gate: gate(&raw.merge_state_status),
        held_by: None,
        review: review(
            raw.review_decision.as_deref().unwrap_or_default(),
            &asked_by,
        ),
        asked_by,
        checks: checks(raw.status_check_rollup.unwrap_or_default(), &id.repo),
        open_threads: 0,
        closes: closes.into_iter().map(|issue| issue.number).collect(),
        merged_as: raw.merge_commit.map(|commit| named(&commit.oid)),
        commits: commits.collect(),
        commit_count,
        files: raw.changed_files,
        added: raw.additions,
        removed: raw.deletions,
        changed_at: raw.updated_at,
        id: id.clone(),
    })
}
