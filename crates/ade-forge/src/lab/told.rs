use ade_core::forge::{
    Check, Commit, Gate, JobId, Joins, Merging, Outcome, Pr, PrId, PrState, Review, Rules, named,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;

const OPENED: &str = "opened";
const LAST_COMMITS: usize = 20;
const MAY_MERGE: u32 = 30;
const ALLOWED_TO_FAIL: &str = "allowed to fail";

#[derive(Deserialize)]
pub(super) struct Listed {
    pub(super) iid: u64,
    #[serde(default)]
    pub(super) sha: String,
    #[serde(default)]
    pub(super) updated_at: String,
    #[serde(default)]
    state: String,
    source_project_id: Option<u64>,
    target_project_id: Option<u64>,
}

impl Listed {
    pub(super) fn is_open(&self) -> bool {
        self.state == OPENED
    }

    pub(super) fn is_from_here(&self) -> bool {
        self.source_project_id == self.target_project_id
    }
}

#[derive(Deserialize)]
pub(super) struct Pipeline {
    pub(super) id: u64,
}

#[derive(Deserialize)]
pub(super) struct Whole {
    iid: u64,
    title: String,
    state: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    sha: Option<String>,
    source_branch: String,
    target_branch: String,
    source_project_id: Option<u64>,
    target_project_id: Option<u64>,
    #[serde(default)]
    has_conflicts: bool,
    #[serde(default)]
    detailed_merge_status: String,
    #[serde(default)]
    changes_count: Option<String>,
    updated_at: DateTime<Utc>,
    pub(super) head_pipeline: Option<Pipeline>,
    merge_commit_sha: Option<String>,
    squash_commit_sha: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct Job {
    id: u64,
    name: String,
    #[serde(default)]
    stage: String,
    status: String,
    #[serde(default)]
    allow_failure: bool,
    failure_reason: Option<String>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub(super) struct RawCommit {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    author_name: String,
}

#[derive(Deserialize)]
struct Access {
    access_level: u32,
}

#[derive(Deserialize)]
struct Permissions {
    project_access: Option<Access>,
    group_access: Option<Access>,
}

#[derive(Deserialize)]
pub(super) struct Project {
    #[serde(default)]
    merge_method: String,
    #[serde(default)]
    squash_option: String,
    default_branch: Option<String>,
    permissions: Option<Permissions>,
    #[serde(default)]
    remove_source_branch_after_merge: Option<bool>,
    forked_from_project: Option<serde_json::Value>,
}

fn state(word: &str) -> PrState {
    match word {
        "merged" => PrState::Merged,
        "closed" => PrState::Closed,
        _ => PrState::Open,
    }
}

fn joins(whole: &Whole) -> Joins {
    match whole.detailed_merge_status.as_str() {
        _ if whole.has_conflicts => Joins::Conflicts,
        "conflict" => Joins::Conflicts,
        "" | "checking" | "unchecked" | "preparing" => Joins::Unknown,
        _ => Joins::Yes,
    }
}

fn gate(word: &str) -> Gate {
    match word {
        "mergeable" => Gate::Open,
        "" | "ci_still_running" | "checking" | "unchecked" | "preparing" | "approvals_syncing" => {
            Gate::Unknown
        }
        "need_rebase" => Gate::Behind,
        _ => Gate::Blocked,
    }
}

fn review(word: &str) -> Review {
    match word {
        "not_approved" => Review::Awaited,
        "requested_changes" => Review::ChangesRequested,
        _ => Review::NotNeeded,
    }
}

fn outcome(job: &Job) -> Outcome {
    match job.status.as_str() {
        "success" => Outcome::Passed,
        "failed" => match job.failure_reason.as_deref() {
            Some("runner_system_failure" | "stuck_or_timeout_failure") => Outcome::NotRun,
            _ if job.allow_failure => Outcome::Unknown(ALLOWED_TO_FAIL.to_owned()),
            _ => Outcome::Failed,
        },
        "canceled" | "canceling" => Outcome::Cancelled,
        "skipped" => Outcome::Skipped,
        "running" => Outcome::Runs,
        "created" | "pending" | "waiting_for_resource" | "preparing" | "scheduled" => {
            Outcome::Waits
        }
        other => Outcome::Unknown(named(other)),
    }
}

pub(super) fn checks(jobs: Vec<Job>, pipeline: u64) -> Vec<Check> {
    let counted = jobs.into_iter().filter(|job| job.status != "manual");
    let check = |job: Job| Check {
        name: named(&job.name),
        group: named(&job.stage),
        outcome: outcome(&job),
        job: Some(JobId {
            run: pipeline,
            job: job.id,
        }),
        link: None,
        failed_step: None,
        began_at: job.started_at,
        ended_at: job.finished_at,
    };
    counted.map(check).collect()
}

impl Whole {
    pub(super) fn is_open(&self) -> bool {
        self.state == OPENED
    }

    pub(super) fn pr(self, id: &PrId, checks: Vec<Check>, commits: Vec<RawCommit>) -> Pr {
        let status = self.detailed_merge_status.as_str();
        let gate = gate(status);
        let held_by = (gate == Gate::Blocked).then(|| named(status));
        let count = self.changes_count.as_deref().unwrap_or_default();
        let count = count.trim_end_matches('+').parse().unwrap_or_default();
        let id = PrId {
            number: self.iid,
            ..id.clone()
        };
        Pr {
            url: id.page(),
            id,
            title: named(&self.title),
            state: state(&self.state),
            is_draft: self.draft || status == "draft_status",
            head: named(self.sha.as_deref().unwrap_or_default()),
            branch: named(&self.source_branch),
            base: named(&self.target_branch),
            from_a_fork: self.source_project_id != self.target_project_id,
            joins: joins(&self),
            gate,
            held_by,
            review: review(status),
            asked_by: Vec::new(),
            checks,
            open_threads: 0,
            closes: Vec::new(),
            merged_as: self.merge_commit_sha.or(self.squash_commit_sha),
            commit_count: commits.len(),
            commits: commits
                .into_iter()
                .take(LAST_COMMITS)
                .map(|commit| Commit {
                    sha: named(&commit.id),
                    title: named(&commit.title),
                    author: named(&commit.author_name),
                })
                .collect(),
            files: count,
            added: 0,
            removed: 0,
            changed_at: self.updated_at,
        }
    }
}

impl Project {
    pub(super) fn rules(self) -> Rules {
        let plain = match self.merge_method.as_str() {
            "ff" => Merging::Rebase,
            _ => Merging::Merge,
        };
        let ways = match self.squash_option.as_str() {
            "always" => vec![Merging::Squash],
            "never" => vec![plain],
            _ => vec![plain, Merging::Squash],
        };
        let usual = match self.squash_option.as_str() {
            "always" | "default_on" => Merging::Squash,
            _ => plain,
        };
        let level = |access: Option<&Access>| access.map_or(0, |access| access.access_level);
        let level = self.permissions.map_or(0, |known| {
            level(known.project_access.as_ref()).max(level(known.group_access.as_ref()))
        });
        Rules {
            ways,
            usual,
            may_merge: level >= MAY_MERGE,
            base: self
                .default_branch
                .map(|branch| named(&branch))
                .unwrap_or_default(),
            deletes_branch: self.remove_source_branch_after_merge.unwrap_or_default(),
            is_fork: self.forked_from_project.is_some(),
        }
    }
}
