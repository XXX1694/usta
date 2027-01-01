use ade_core::wish::{self, Act};
use ade_core::{SessionId, TimelineItem, TracePayload};
use ade_words as say;
use chrono::{DateTime, Utc};

use crate::cockpit::Cockpit;

impl Cockpit {
    pub fn deeds_since(&self, session: SessionId, since: DateTime<Utc>) -> Vec<&'static str> {
        let items = self
            .state
            .timeline(session)
            .map(|timeline| timeline.items());
        let rows = items.into_iter().flatten().filter_map(|item| match item {
            TimelineItem::Row(row) => Some(row.events()),
            _ => None,
        });
        let commands = rows
            .flatten()
            .filter(|event| event.started_at >= since)
            .filter_map(|event| match &event.payload {
                TracePayload::Command { command, .. } => Some(command),
                _ => None,
            });
        let mut deeds = Vec::new();
        for command in commands {
            for deed in wish::of(command).acts().iter().filter_map(deed_of) {
                if !deeds.contains(&deed) {
                    deeds.push(deed);
                }
            }
        }
        deeds
    }
}

fn deed_of(act: &Act) -> Option<&'static str> {
    Some(match act {
        Act::Commit | Act::RewriteCommits => say::back::made_a_commit(),
        Act::BringChanges
        | Act::SwitchBranch
        | Act::CreateBranch
        | Act::DeleteBranch
        | Act::ReplaceBranch
        | Act::Tag
        | Act::DeleteTag => say::back::changed_branches(),
        Act::Push | Act::OverwriteBranch | Act::DeleteOnServer => say::back::sent_commits(),
        Act::AddPackage
        | Act::AddPackages(_)
        | Act::InstallDependencies
        | Act::RemovePackage
        | Act::UpdatePackages => say::back::changed_packages(),
        Act::StartContainers | Act::DeleteContainers => say::back::changed_containers(),
        Act::ChangeData | Act::DeleteData | Act::ChangeDatabase => say::back::changed_a_database(),
        Act::Publish => say::back::published(),
        Act::Deploy
        | Act::DeleteOnAServer
        | Act::AnotherComputer
        | Act::OpenPullRequest
        | Act::MergePullRequest
        | Act::ChangeGithub => say::back::changed_a_server(),
        Act::SendData => say::back::sent_data(),
        Act::InstallProgram | Act::RemoveProgram | Act::ChangeMac => say::back::changed_the_mac(),
        _ => return None,
    })
}
